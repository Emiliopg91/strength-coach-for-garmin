use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;
pub mod commands;
pub mod helpers;

use std::{collections::BTreeSet, time::Duration};

use chrono::{Datelike, Local, TimeZone, Timelike};
use rusqlite_orm::{database::DatabasePool, errors::DatabaseError};
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{activities::pending::ActivityPending, devices::Device, workouts::device::DeviceStatus},
    dto::{
        devices::DeviceListItem,
        foods::{
            CustomFood, CustomFoodValues, CustomMeal, CustomMealSummary, Favorites, Food, FoodDay,
            FoodLibrary, FoodNutrients, FoodPage, FoodPortion, Recipe, RecipeIngredient,
            RecipeSummary, UsualFoods,
        },
    },
    garmin::{
        DownloadedFiles,
        connect::{client::NutritionLog, errors::ConnectError, nutrition::foods::food_day},
    },
    logic::{
        activities::helpers::import::{finish_activity_import, import_pending_activities},
        fit_settings,
        garmin::helpers::{
            connect::{
                activities::{activities_to_download, spawn_activity_uploads},
                foods::{day_at, store_logged_totals},
                health::{REFRESHED_DAYS, SYNCED_DAYS, fetch_health, store_health},
                nutrition::{fetch_nutrition, store_nutrition},
                pending::up_to_date_connect,
                profile::fill_user_data_from_connect,
                weight::{fetch_weight, store_weight},
                workouts::queue_workout_on_connect,
            },
            deliveries::{
                notify_workout_pending, notify_workout_sent, register_workout_on_device,
                set_workout_on_device, workout_name,
            },
            devices::get_devices_from_connect,
            mtp::transfer::send_workout_to_device,
        },
        report_error, settings_language,
    },
    utils::constants,
    utils::events::{ActivitiesAdded, BodyCompositionAdded, HealthAdded, NutritionAdded},
};

/// Most calories, or grams of a macronutrient, that can be added without a food, as in the app.
const MAX_QUICK_ADD: f64 = 10_000.0;
/// Characters Connect allows in the name of what is added without a food.
const MAX_QUICK_ADD_NAME: usize = 100;
/// Characters allowed in the name and the brand of a food of the user.
const MAX_FOOD_NAME: usize = 100;
/// Most units, calories or grams of a serving of a food of the user, as in the app.
const MAX_SERVING: f64 = 10_000.0;
/// As [`MAX_SERVING`], for what is measured in milligrams or micrograms.
const MAX_SERVING_MG: f64 = 1_000_000.0;

/// Time between the refreshes from Connect in the background.
const REFRESH_INTERVAL: Duration = Duration::from_mins(5);

/// Held while storing what was imported, so the refresh in the background and what the user imports
/// don't write at once: SQLite fails a transaction that writes after reading if another one
/// committed in between.
static STORE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub async fn connect_logged_user(connect: &ConnectHandle) -> Result<Option<String>, String> {
    Ok(connect.logged_user())
}

/// Logs into Connect through the frontend prompts; once logged in, syncs the Connect devices and
/// retries the pending uploads. Returns the logged user, `None` if cancelled.
pub async fn connect_login<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    app: &AppHandle<R>,
) -> Result<Option<String>, String> {
    connect.prompt_login().await.map_err(|e| e.to_string())?;
    let user = connect.logged_user();

    if user.is_some() {
        get_devices_from_connect(pool, connect, app).await;
        up_to_date_connect(pool, settings, connect).await;
    }

    Ok(user)
}

pub async fn connect_logout(connect: &ConnectHandle) -> Result<(), String> {
    connect.disconnect().await.map_err(|e| e.to_string())
}

pub async fn get_registered_devices(pool: &DatabasePool) -> Result<Vec<DeviceListItem>, String> {
    Ok(pool
        .run_in_connection(async move |conn| Ok(Device::get_all(conn).await?))
        .await
        .map_err(|e| e.to_string())?
        .iter()
        .filter_map(|d| {
            if d.serial != constants::CONNECT_DEVICE_SERIAL {
                Some(DeviceListItem::from(d))
            } else {
                None
            }
        })
        .collect())
}

/// Renames the device `serial`; a blank name gives it back its model. Resolves to the stored name.
pub async fn set_device_name(
    pool: &DatabasePool,
    settings: &SettingsLock,
    serial: &str,
    name: &str,
) -> Result<String, String> {
    let report = |e: &dyn std::fmt::Display| {
        report_error(
            e,
            settings,
            "error_updating_device",
            "Error renaming device",
        )
    };
    let (owned_serial, name) = (serial.to_string(), name.to_string());
    let stored = pool
        .run_in_transaction(async move |tx| Ok(Device::set_name(tx, &owned_serial, &name).await?))
        .await
        .map_err(|e| report(&e))?;
    stored
        .inspect(|_| info!("Renamed device"))
        .ok_or_else(|| report(&format!("Unknown device {serial}")))
}

pub async fn import_from_connect<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) -> Result<usize, String> {
    let fetched = fetch_activities(pool, connect, &mut BTreeSet::new()).await;
    let imported = store_activities(pool, settings, connect, mtp, app, fetched).await;
    // After the activities, which may have filled some of it already
    let (pool, connect, app) = (pool.clone(), connect.clone(), app.clone());
    tauri::async_runtime::spawn(async move {
        fill_user_data_from_connect(&pool, &connect, &app).await;
    });
    imported
}

/// Activities downloaded from Connect, with the Connect pseudo-device they are imported as.
type FetchedActivities = (Device, DownloadedFiles);

/// Downloads the recent Connect activities not stored yet, and those whose download failed before,
/// but for those in `downloaded`, where the ones it downloads are added.
async fn fetch_activities(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    downloaded: &mut BTreeSet<u64>,
) -> Result<FetchedActivities, String> {
    let ((device, stored), not_downloaded) = pool
        .run_in_connection(async |conn| {
            Ok((
                Device::get_connect_import_state(conn).await?,
                ActivityPending::get(conn, constants::CONNECT_DEVICE_SERIAL).await?,
            ))
        })
        .await
        .map_err(|e| e.to_string())?;

    let recent = connect
        .list_recent_activities()
        .await
        .map_err(|e| e.to_string())?;

    let mut pending = activities_to_download(&recent, &not_downloaded, &stored);
    pending.retain(|id| !downloaded.contains(id));

    let files = connect
        .download_activities(&pending)
        .await
        .map_err(|e| e.to_string())?;
    downloaded.extend(
        pending
            .iter()
            .filter(|id| !files.failed.contains(&id.to_string())),
    );

    Ok((device, files))
}

/// Imports the `fetched` activities and notifies how it went. Returns how many were imported.
async fn store_activities<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    fetched: Result<FetchedActivities, String>,
) -> Result<usize, String> {
    let res = match fetched {
        // The mark only follows what Connect has listed, so activities uploaded late are not
        // missed. Their places are looked up once finished, with the rest of activities pending it.
        Ok((mut device, downloaded)) => {
            let _storing = STORE_LOCK.lock().await;
            import_pending_activities(pool, connect, downloaded, &mut device, None)
                .await
                .map_err(|e: DatabaseError| e.to_string())
        }
        Err(e) => Err(e),
    };

    finish_activity_import(pool, settings, connect, mtp, app, res)
}

pub async fn import_weight_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<usize, String> {
    let fetched = fetch_weight(pool, connect).await;
    let _storing = STORE_LOCK.lock().await;
    store_weight(pool, settings, fetched).await
}

/// Downloads the daily health metrics the profile lacks, those of the days that weren't over and
/// those of the last week again, notifying a failure, as the user asked for it.
pub async fn import_health_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<usize, String> {
    let fetched = fetch_health(pool, connect, SYNCED_DAYS).await;
    let _storing = STORE_LOCK.lock().await;
    store_health(pool, fetched).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_importing_health",
            "Error importing the daily health metrics",
        )
    })
}

/// Downloads the daily nutrition the profile lacks, that of the days that weren't over and that of the
/// last week again, apart from the health metrics, notifying a failure, as the user asked for it.
pub async fn import_nutrition_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<usize, String> {
    let fetched = fetch_nutrition(pool, connect, SYNCED_DAYS).await;
    let _storing = STORE_LOCK.lock().await;
    store_nutrition(pool, fetched).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_importing_nutrition",
            "Error importing the daily nutrition",
        )
    })
}

/// The goals and the meals of the day at `date` with the food logged in Connect, `None` if they can't be known: no
/// session, no network or no meals set up, as without Connect+. The totals stored of the day are
/// updated, letting the frontend know if they changed.
pub async fn get_food_day<R: Runtime>(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    app: &AppHandle<R>,
    date: u32,
) -> Result<Option<FoodDay>, String> {
    let day = day_at(date)?;
    if !connect.is_available() {
        return Ok(None);
    }
    // Already logged
    let Ok(log) = connect.food_log(day).await else {
        return Ok(None);
    };
    if log.meal_details.is_empty() {
        return Ok(None);
    }
    Ok(Some(show_food_log(pool, app, date, log).await))
}

/// The goals and the meals of `log`, the food log of the day at `date`. The totals stored of the day
/// are updated, letting the frontend know if they changed.
pub async fn show_food_log<R: Runtime>(
    pool: &DatabasePool,
    app: &AppHandle<R>,
    date: u32,
    log: NutritionLog,
) -> FoodDay {
    match store_logged_totals(pool, date, &log).await {
        Ok(true) => {
            let _ = NutritionAdded.emit(app);
        }
        Ok(false) => {}
        Err(e) => error!("Error storing the totals of the food log: {e}"),
    }
    food_day(log)
}

/// Foods of Connect that match `query`, from the one at `start` on.
pub async fn search_foods(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    query: &str,
    start: u32,
) -> Result<FoodPage, String> {
    connect.search_foods(query, start).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_searching_foods",
            "Error searching foods",
        )
    })
}

/// Searches suggested while typing `query`; none if they can't be known.
pub async fn suggest_foods(connect: &ConnectHandle, query: &str) -> Result<Vec<String>, String> {
    Ok(connect.suggest_foods(query).await.unwrap_or_default())
}

/// Foods logged lately in the meal `meal` and favorites, each empty if it can't be known.
pub async fn get_usual_foods(
    connect: &ConnectHandle,
    date: u32,
    meal: u64,
) -> Result<UsualFoods, String> {
    let (recent, favorites) = futures_util::join!(
        connect.recent_foods(day_at(date)?, meal),
        connect.favorites()
    );
    Ok(UsualFoods {
        recent: recent.unwrap_or_default(),
        favorites: favorites.unwrap_or_default(),
    })
}

/// Foods logged lately in each of the `meals`, with the portion last logged of each one, empty for a meal that
/// can't be known.
pub async fn get_recent_foods(
    connect: &ConnectHandle,
    date: u32,
    meals: &[u64],
) -> Result<Vec<Vec<Food>>, String> {
    Ok(connect.recent_foods_of_meals(day_at(date)?, meals).await)
}

/// The favorite foods and meals of the user in Connect, notifying a failure.
pub async fn get_favorites(
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<Favorites, String> {
    connect.favorites().await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_favorites",
            "Error getting the favorites",
        )
    })
}

/// The same as [`get_favorites`] in the background: a failure isn't notified, and gives `None`.
pub async fn preload_favorites(connect: &ConnectHandle) -> Result<Option<Favorites>, String> {
    Ok(connect.favorites().await.ok())
}

/// The foods, meals and recipes of the user in Connect, in the background: a failure isn't notified.
pub async fn preload_food_library(connect: &ConnectHandle) -> Result<FoodLibrary, String> {
    let (custom, meals, recipes) = futures_util::join!(
        connect.custom_foods(),
        connect.custom_meals(),
        connect.recipes()
    );
    Ok(FoodLibrary {
        custom: custom
            .ok()
            .map(|foods| foods.into_iter().map(|f| f.food).collect()),
        meals: meals.ok(),
        recipes: recipes
            .ok()
            .map(|recipes| recipes.into_iter().filter_map(|r| r.food).collect()),
    })
}

/// The recipes of the user in Connect, by name.
pub async fn get_recipes(
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<Vec<RecipeSummary>, String> {
    connect.recipes().await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_recipes",
            "Error getting the recipes",
        )
    })
}

/// The recipe `id` of the user in Connect, with its ingredients.
pub async fn get_recipe(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: &str,
) -> Result<Recipe, String> {
    connect.recipe(id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_recipes",
            "Error getting a recipe",
        )
    })
}

/// Creates `recipe` in Connect, or changes it if it has an id.
pub async fn save_recipe(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mut recipe: Recipe,
) -> Result<(), String> {
    let res = async {
        recipe.name = recipe.name.trim().to_string();
        recipe.notes = recipe
            .notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());
        if recipe.name.is_empty() || recipe.ingredients.is_empty() {
            return Err("A recipe needs a name and ingredients".to_string());
        }
        check_quantity(recipe.servings)?;
        for ingredient in &recipe.ingredients {
            check_quantity(ingredient.quantity)?;
        }
        connect
            .save_recipe(&recipe)
            .await
            .map_err(|e| e.to_string())
    };
    res.await
        .map_err(|e| report_error(e, settings, "error_saving_recipe", "Error saving a recipe"))
}

/// Deletes the recipe `id` from Connect.
pub async fn delete_recipe(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: &str,
) -> Result<(), String> {
    connect.delete_recipe(id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_recipe",
            "Error deleting a recipe",
        )
    })
}

/// The foods the user created in Connect, by name.
pub async fn get_custom_foods(
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<Vec<CustomFood>, String> {
    connect.custom_foods().await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_custom_foods",
            "Error getting the custom foods",
        )
    })
}

/// Units the serving of a food created by the user can be measured in.
pub async fn get_custom_food_units(
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<Vec<String>, String> {
    connect.custom_food_units().await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_custom_foods",
            "Error getting the units of the custom foods",
        )
    })
}

/// Creates `food` in Connect, or changes it if it has an id. Returns it as a food to log, `None` if
/// Connect doesn't tell it.
pub async fn save_custom_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    food: CustomFoodValues,
) -> Result<Option<Food>, String> {
    let res = async {
        connect
            .save_custom_food(&check_custom_food(food)?)
            .await
            .map_err(|e| e.to_string())
    };
    res.await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_saving_custom_food",
            "Error saving a custom food",
        )
    })
}

/// `food` with its texts trimmed, if what it has is valid.
pub(crate) fn check_custom_food(mut food: CustomFoodValues) -> Result<CustomFoodValues, String> {
    food.name = food.name.trim().to_string();
    food.brand = food
        .brand
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty());
    let fits = |text: &str| text.chars().count() <= MAX_FOOD_NAME;
    if food.name.is_empty() || !fits(&food.name) || !food.brand.as_deref().is_none_or(fits) {
        return Err(format!(
            "A food needs a name, and it and the brand can have up to {MAX_FOOD_NAME} characters"
        ));
    }
    if food.unit.trim().is_empty() || !(food.units > 0.0 && food.units <= MAX_SERVING) {
        return Err("Invalid serving".into());
    }
    let FoodNutrients {
        calories,
        protein,
        carbs,
        fat,
    } = food.nutrients;
    if calories.is_none() {
        return Err("A food needs its calories".into());
    }
    let valid = |value: Option<f64>, max: f64| value.is_none_or(|v| (0.0..=max).contains(&v));
    let main = [calories, protein, carbs, fat];
    if main.into_iter().all(|v| valid(v, MAX_SERVING))
        && food.other.values().into_iter().all(|(_, unit, value)| {
            let max = if unit == "g" {
                MAX_SERVING
            } else {
                MAX_SERVING_MG
            };
            valid(value, max)
        })
    {
        Ok(food)
    } else {
        Err("Invalid nutrients".into())
    }
}

/// Deletes from Connect the food `id` created by the user.
pub async fn delete_custom_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: &str,
) -> Result<(), String> {
    connect.delete_custom_food(id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_custom_food",
            "Error deleting a custom food",
        )
    })
}

/// The meals of the user in Connect, by name.
pub async fn get_custom_meals(
    settings: &SettingsLock,
    connect: &ConnectHandle,
) -> Result<Vec<CustomMealSummary>, String> {
    connect.custom_meals().await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_custom_meals",
            "Error getting the custom meals",
        )
    })
}

/// The meal `id` of the user in Connect, with its foods.
pub async fn get_custom_meal(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u64,
) -> Result<CustomMeal, String> {
    connect.custom_meal(id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_getting_custom_meals",
            "Error getting a custom meal",
        )
    })
}

/// Creates `meal` in Connect, or changes it if it has an id.
pub async fn save_custom_meal(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    meal: CustomMeal,
) -> Result<(), String> {
    let res = async {
        connect
            .save_custom_meal(&check_custom_meal(meal)?)
            .await
            .map_err(|e| e.to_string())
    };
    res.await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_saving_custom_meal",
            "Error saving a custom meal",
        )
    })
}

/// `meal` with its name trimmed, if what it has is valid.
pub(crate) fn check_custom_meal(mut meal: CustomMeal) -> Result<CustomMeal, String> {
    meal.name = meal.name.trim().to_string();
    if meal.name.is_empty() || meal.name.chars().count() > MAX_FOOD_NAME {
        return Err(format!(
            "A meal needs a name of up to {MAX_FOOD_NAME} characters"
        ));
    }
    check_foods(&meal.foods)?;
    Ok(meal)
}

fn check_foods(foods: &[RecipeIngredient]) -> Result<(), String> {
    if foods.is_empty() {
        return Err("A meal needs foods".into());
    }
    foods.iter().try_for_each(|f| check_quantity(f.quantity))
}

/// Deletes the meal `id` of the user from Connect.
pub async fn delete_custom_meal(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u64,
) -> Result<(), String> {
    connect.delete_custom_meal(id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_custom_meal",
            "Error deleting a custom meal",
        )
    })
}

/// Logs in Connect `foods`, those eaten of the meal `id` of the user, in the meal `meal` of the day at
/// `date`. Returns the food log it leaves, `None` if Connect doesn't tell it.
pub async fn log_custom_meal(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    meal: u64,
    id: u64,
    foods: &[RecipeIngredient],
) -> Result<Option<NutritionLog>, String> {
    let res = async {
        check_foods(foods)?;
        connect
            .log_custom_meal(day_at(date)?, meal, id, foods)
            .await
            .map_err(|e| e.to_string())
    };
    res.await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_logging_food",
            "Error logging a custom meal",
        )
    })
}

/// Marks `food` in Connect as a favorite, suggesting `portion`, or takes it out of them.
pub async fn set_favorite_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    food: &Food,
    portion: &FoodPortion,
    favorite: bool,
) -> Result<(), String> {
    let res = if favorite {
        connect.add_favorite_food(food, portion).await
    } else {
        connect.remove_favorite_food(&food.id).await
    };
    res.map_err(|e| {
        report_error(
            e,
            settings,
            "error_favorite_food",
            "Error changing a favorite food",
        )
    })
}

/// Marks the meal `id` of the user in Connect as a favorite, or takes it out of them.
pub async fn set_favorite_meal(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u64,
    favorite: bool,
) -> Result<(), String> {
    connect.set_favorite_meal(id, favorite).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_favorite_food",
            "Error changing a favorite meal",
        )
    })
}

/// Logs in Connect `quantity` servings of `food` in the meal `meal` of the day at `date`.
/// Returns the food log it leaves, `None` if Connect doesn't tell it.
pub async fn log_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    meal: u64,
    food: &Food,
    serving: &str,
    quantity: f64,
) -> Result<Option<NutritionLog>, String> {
    let res = async {
        check_quantity(quantity)?;
        connect
            .log_food(day_at(date)?, meal, food, serving, quantity)
            .await
            .map_err(|e| e.to_string())
    };
    let log = res
        .await
        .map_err(|e| report_error(e, settings, "error_logging_food", "Error logging food"))?;
    let portion = FoodPortion {
        serving: serving.to_string(),
        quantity,
    };
    spawn_favorite_update(settings, connect, food, portion);
    Ok(log)
}

/// Leaves `portion` in the background as the one to suggest of `food`, if it's a favorite in Connect.
fn spawn_favorite_update(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    food: &Food,
    portion: FoodPortion,
) {
    let (settings, connect) = (settings.clone(), connect.clone());
    let (id, name) = (food.id.clone(), food.name.clone());
    tauri::async_runtime::spawn(async move {
        if let Err(e) = connect.update_favorite_portion(&id, &portion).await {
            report_error(
                format!("{name}: {e}"),
                &settings,
                "error_favorite_lost",
                "Favorite food lost",
            );
        }
    });
}

/// Logs in Connect the calories of `nutrients`, with its macronutrients if any, in the meal `meal` of
/// the day at `date` without a food, `name` telling what they are. Returns the food log it leaves, `None`
/// if Connect doesn't tell it.
pub async fn quick_add_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    meal: u64,
    name: Option<&str>,
    nutrients: &FoodNutrients,
) -> Result<Option<NutritionLog>, String> {
    let res = async {
        let calories = check_quick_add(nutrients)?;
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        connect
            .quick_add_food(
                day_at(date)?,
                meal,
                name.map(|name| name.chars().take(MAX_QUICK_ADD_NAME).collect()),
                calories,
                nutrients,
            )
            .await
            .map_err(|e| e.to_string())
    };
    res.await
        .map_err(|e| report_error(e, settings, "error_logging_food", "Error adding calories"))
}

/// The calories of `nutrients`, whole as Connect wants them, if what it has can be logged.
pub(crate) fn check_quick_add(nutrients: &FoodNutrients) -> Result<u32, String> {
    let FoodNutrients {
        calories,
        protein,
        carbs,
        fat,
    } = nutrients;
    let valid = |value: f64| (0.0..=MAX_QUICK_ADD).contains(&value);
    let calories = calories
        .map(f64::round)
        .filter(|c| *c > 0.0 && valid(*c))
        .ok_or("Invalid calories")?;
    if [protein, carbs, fat]
        .into_iter()
        .flatten()
        .all(|v| valid(*v))
    {
        Ok(calories as u32)
    } else {
        Err("Invalid macronutrients".into())
    }
}

/// Changes in Connect the servings of the food logged as `log_id` on the day at `date`.
/// Returns the food log it leaves, `None` if Connect doesn't tell it.
pub async fn update_logged_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    log_id: &str,
    quantity: f64,
) -> Result<Option<NutritionLog>, String> {
    let res = async {
        check_quantity(quantity)?;
        connect
            .update_logged_food(day_at(date)?, log_id, quantity)
            .await
            .map_err(|e| e.to_string())
    };
    res.await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_logging_food",
            "Error changing logged food",
        )
    })
}

/// Logs again in Connect what was logged as `log_ids` on the day at `from`, in the meal `meal` of the day
/// at `to`.
pub async fn copy_logged_foods(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    from: u32,
    log_ids: &[String],
    to: u32,
    meal: u64,
) -> Result<(), String> {
    let res = async {
        connect
            .copy_logged_foods(day_at(from)?, log_ids, day_at(to)?, meal)
            .await
            .map_err(|e| e.to_string())
    };
    res.await
        .map_err(|e| report_error(e, settings, "error_copying_food", "Error copying food"))
}

/// Deletes from Connect what was logged as `log_id` on the day at `date`.
pub async fn delete_logged_food(
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    log_id: &str,
) -> Result<(), String> {
    let res = async {
        connect
            .delete_logged_food(day_at(date)?, log_id)
            .await
            .map_err(|e| e.to_string())
    };
    res.await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_deleting_food",
            "Error deleting logged food",
        )
    })
}

fn check_quantity(quantity: f64) -> Result<(), String> {
    if quantity.is_finite() && quantity > 0.0 {
        Ok(())
    } else {
        Err(format!("Invalid quantity: {quantity}"))
    }
}

/// Whether Connect has to be imported when the app starts: the user enabled it and is logged in.
pub fn imports_on_start(settings: &SettingsLock, connect: &ConnectHandle) -> bool {
    settings.read().unwrap().sync_on_start && connect.logged_user().is_some()
}

/// Syncs the Connect devices and imports the activities, the user data the profile lacks, the body
/// metrics, the daily health metrics and the daily nutrition, letting the frontend know what was added. Everything is
/// downloaded at once, but stored in order: the devices first, as the import drops those it doesn't
/// know from the activities, and the body and health metrics and the nutrition last, as SQLite fails a transaction
/// that writes after reading if another one committed in between. Each import notifies its own
/// errors, except when both the activities and the body composition fail, like being offline, which is
/// only reported once; those of the health metrics and the nutrition are only logged.
pub async fn import_on_start<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) {
    info!("Importing from Connect on start...");
    let mut downloaded = BTreeSet::new();
    let ((), activities, weight, health, nutrition) = futures_util::join!(
        get_devices_from_connect(pool, connect, app),
        fetch_activities(pool, connect, &mut downloaded),
        fetch_weight(pool, connect),
        fetch_health(pool, connect, SYNCED_DAYS),
        fetch_nutrition(pool, connect, SYNCED_DAYS)
    );
    let activities = store_activities(pool, settings, connect, mtp, app, activities).await;
    if let Ok(1..) = activities {
        let _ = ActivitiesAdded.emit(app);
    }

    if let (Err(_), Err(e)) = (&activities, &weight) {
        error!("Error adding the body composition: {e}");
        return;
    }
    let storing = STORE_LOCK.lock().await;
    if let Ok(1..) = store_weight(pool, settings, weight).await {
        let _ = BodyCompositionAdded.emit(app);
    }
    if let Ok(1..) = store_health(pool, health).await {
        let _ = HealthAdded.emit(app);
    }
    if let Ok(1..) = store_nutrition(pool, nutrition).await {
        let _ = NutritionAdded.emit(app);
    }
    drop(storing);
    fill_user_data_from_connect(pool, connect, app).await;
}

/// Refreshes the data from Connect every [`REFRESH_INTERVAL`], while enabled, a user is logged in and
/// Connect is reachable. Never ends.
pub async fn keep_refreshed<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
) {
    // Tried once per run: those that can't be imported would be downloaded, and notified, every time
    let mut downloaded = BTreeSet::new();
    // The session was rejected and the user didn't log in: not asked again, but waited for
    let mut rejected = false;
    loop {
        tokio::time::sleep(REFRESH_INTERVAL).await;
        let enabled = settings.read().unwrap().auto_sync;
        if !enabled || !connect.is_available() || (rejected && !connect.has_fresh_session()) {
            continue;
        }
        // Before the requests, made at once, as each would ask to log in
        let session = connect.renew_session().await;
        rejected = matches!(session, Err(ConnectError::LoginRequired(..)));
        if session.is_ok() {
            refresh_from_connect(pool, settings, connect, mtp, app, &mut downloaded).await;
        }
    }
}

/// Imports what is new in Connect: the activities, but for those already `downloaded`, the body
/// metrics and the daily health metrics and nutrition of today, letting the frontend know. As the
/// user didn't ask for it, failures to download are only logged.
async fn refresh_from_connect<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    downloaded: &mut BTreeSet<u64>,
) {
    let (activities, weight, health, nutrition) = futures_util::join!(
        fetch_activities(pool, connect, downloaded),
        fetch_weight(pool, connect),
        fetch_health(pool, connect, REFRESHED_DAYS),
        fetch_nutrition(pool, connect, REFRESHED_DAYS)
    );
    if let Ok((_, files)) = &activities
        && !files.files.is_empty()
        && let Ok(1..) = store_activities(pool, settings, connect, mtp, app, activities).await
    {
        let _ = ActivitiesAdded.emit(app);
    }

    let _storing = STORE_LOCK.lock().await;
    if weight.is_ok()
        && let Ok(1..) = store_weight(pool, settings, weight).await
    {
        let _ = BodyCompositionAdded.emit(app);
    }
    if let Ok(1..) = store_health(pool, health).await {
        let _ = HealthAdded.emit(app);
    }
    if let Ok(1..) = store_nutrition(pool, nutrition).await {
        let _ = NutritionAdded.emit(app);
    }
}

/// Downloads the activity files of the given device newer than its last sync, or left pending by a
/// failed download, and imports them.
pub async fn import_from_device<R: Runtime>(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    mtp: &MtpLock,
    app: &AppHandle<R>,
    serial: &str,
) -> Result<usize, String> {
    info!("Starting import from device with S/N {}", serial);
    let mut latest_date = "1970-01-01-00-00-00".to_string();
    let serial_str = serial.to_string();
    let (device, pending) = pool
        .run_in_connection(async move |conn| {
            Ok((
                Device::get(conn, &serial_str).await?,
                ActivityPending::get(conn, &serial_str).await?,
            ))
        })
        .await
        .map_err(|e| e.to_string())?;
    let mut device = device.ok_or_else(|| format!("Device {serial} is not registered"))?;

    if let Some(latest) = device.last_activity_sync {
        let latest = Local.timestamp_opt(latest as i64, 0).unwrap();
        latest_date = format!(
            "{:04}-{:02}-{:02}-{:02}-{:02}-{:02}",
            latest.year(),
            latest.month(),
            latest.day(),
            latest.hour(),
            latest.minute(),
            latest.second(),
        );
    }

    info!(
        "Fetching from device activity files after {}...",
        latest_date
    );
    let downloaded = mtp
        .lock()
        .await
        .download_activities_since(serial, latest_date, &pending)
        .await;

    let res = match downloaded {
        Ok(downloaded) => {
            let _storing = STORE_LOCK.lock().await;
            let now = Local::now().timestamp() as u32;
            import_pending_activities(pool, connect, downloaded, &mut device, Some(now))
                .await
                .map(|mut imported| {
                    // Those Connect didn't have when they were linked on parsing
                    spawn_activity_uploads(pool, connect, std::mem::take(&mut imported.unlinked));
                    imported
                })
                .map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    };

    finish_activity_import(pool, settings, connect, mtp, app, res)
}

pub async fn send_to_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    id: u16,
    serial: &str,
) -> Result<(), String> {
    let res: Result<_, Box<dyn std::error::Error>> = async {
        queue_workout_on_connect(pool, settings, connect, id, serial).await?;

        // Register the pair so later changes (e.g. progressions) get re-sent once plugged by USB
        set_workout_on_device(pool, id, serial, DeviceStatus::Ok)
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
    .await;

    let lang = settings_language(settings);

    // The error isn't Send: turned into a string so the name can be awaited while matching
    let res = res.map_err(|e| e.to_string());
    match res {
        Ok(()) => {
            notify_workout_sent(&workout_name(pool, id).await, serial, lang);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_workout_send",
            "Error sending workout to device",
        )),
    }
}

/// Sends the workout `id` over USB to the device `serial` if it's plugged in, otherwise queues it
/// for its next plug, and notifies which.
pub async fn send_to_device(
    pool: &DatabasePool,
    settings: &SettingsLock,
    mtp: &MtpLock,
    id: u16,
    serial: &str,
) -> Result<(), String> {
    let (lang, weight_unit) = fit_settings(settings);
    let workout = &workout_name(pool, id).await;

    let connected = mtp
        .lock()
        .await
        .is_device_connected(serial)
        .await
        .map_err(|e| e.to_string())?;

    let res: Result<bool, String> = if connected {
        match send_workout_to_device(pool, mtp, lang, weight_unit, id, serial).await {
            Ok(_) => {
                // Register the pair so later changes (e.g. progressions) get re-sent to this device
                if let Err(e) = register_workout_on_device(pool, id, serial).await {
                    error!("Error registering workout '{workout}' for device {serial}: {e}");
                }

                Ok(true)
            }
            Err(e) => Err(e),
        }
    } else {
        set_workout_on_device(pool, id, serial, DeviceStatus::PendingUpload)
            .await
            .map_err(|e| e.to_string())?;

        Ok(false)
    };

    match res {
        Ok(true) => {
            notify_workout_sent(workout, serial, lang);
            Ok(())
        }
        Ok(false) => {
            notify_workout_pending(workout, serial, lang);
            Ok(())
        }
        Err(e) => Err(report_error(
            e,
            settings,
            "error_workout_send",
            "Error sending workout to device",
        )),
    }
}
