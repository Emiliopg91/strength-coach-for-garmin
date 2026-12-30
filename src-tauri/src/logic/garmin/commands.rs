use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, State};

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dto::{
        devices::DeviceListItem,
        foods::{
            CustomFood, CustomFoodValues, CustomMeal, CustomMealSummary, Favorites, Food, FoodDay,
            FoodLibrary, FoodNutrients, FoodPage, FoodPortion, Recipe, RecipeIngredient,
            RecipeSummary,
        },
    },
    logic::garmin,
};

/// Email of the user logged into Connect, `null` if none.
#[tauri_rs_ts_ipc::command]
pub async fn connect_logged_user(
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    garmin::connect_logged_user(&connect).await
}

/// Asks for the Connect credentials (and MFA code, if required) through the frontend prompts until
/// the login succeeds or the user cancels. On success, syncs the Connect devices and sends them the
/// pending workouts. Resolves to the logged user, `null` if cancelled.
#[tauri_rs_ts_ipc::command]
pub async fn connect_login(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Option<String>, String> {
    garmin::connect_login(&pool, &settings, &connect, &app).await
}

/// Logs out of Connect, discarding the stored session.
#[tauri_rs_ts_ipc::command]
pub async fn connect_logout(connect: State<'_, ConnectHandle>) -> Result<(), String> {
    garmin::connect_logout(&connect).await
}

/// Every registered device, leaving out the Connect pseudo-device.
#[tauri_rs_ts_ipc::command]
pub async fn get_registered_devices(
    pool: State<'_, DatabasePool>,
) -> Result<Vec<DeviceListItem>, String> {
    garmin::get_registered_devices(&pool).await
}

/// Renames the device `serial`; a blank `name` gives it back its model. Resolves to the stored
/// name. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_device_name(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    serial: &str,
    name: &str,
) -> Result<String, String> {
    garmin::set_device_name(&pool, &settings, serial, name).await
}

/// Downloads and imports the Connect activities of the last 15 days not stored yet. Files that fail
/// to parse are kept as pending; new activities are geocoded in the background. Resolves to the
/// number of activities imported. On failure, shows a persistent error notification and rejects with
/// the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_from_connect(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
) -> Result<usize, String> {
    garmin::import_from_connect(&pool, &settings, &connect, &mtp, &app).await
}

/// Imports the Connect weight entries logged since the newest stored entry, skipping dates
/// already stored. Notifies how many were added, if any, and resolves to that number. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_weight_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_weight_from_connect(&pool, &settings, &connect).await
}

/// Downloads the daily health metrics from Connect: those of the days not stored yet, of the
/// days that weren't over when downloaded and of the last week again. Resolves to the number of days stored. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_health_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_health_from_connect(&pool, &settings, &connect).await
}

/// Downloads the daily nutrition from Connect, apart from the health metrics: that of the days not
/// stored yet, of the days that weren't over when downloaded and of the last week again. Resolves to
/// the number of days stored. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn import_nutrition_from_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<usize, String> {
    garmin::import_nutrition_from_connect(&pool, &settings, &connect).await
}

/// The goals and the meals of the day at `date` (Unix seconds) with the food logged in Connect, `null` if they
/// can't be known: no session, no network or no Connect+. Updates the totals stored of the day.
#[tauri_rs_ts_ipc::command]
pub async fn get_food_day(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    connect: State<'_, ConnectHandle>,
    date: u32,
) -> Result<Option<FoodDay>, String> {
    garmin::get_food_day(&pool, &connect, &app, date).await
}

/// Searches `query` in the food database of Connect, skipping the first `start` foods. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn search_foods(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    query: &str,
    start: u32,
) -> Result<FoodPage, String> {
    garmin::search_foods(&settings, &connect, query, start).await
}

/// Searches Connect suggests for the partly typed `query`; none on failure.
#[tauri_rs_ts_ipc::command]
pub async fn suggest_foods(
    connect: State<'_, ConnectHandle>,
    query: &str,
) -> Result<Vec<String>, String> {
    garmin::suggest_foods(&connect, query).await
}

/// Foods logged lately in each of the `meals`, up to the day at `date` (Unix seconds), with the portion last
/// logged of each one if known; none on failure.
#[tauri_rs_ts_ipc::command]
pub async fn get_recent_foods(
    connect: State<'_, ConnectHandle>,
    date: u32,
    meals: Vec<u64>,
) -> Result<Vec<Vec<Food>>, String> {
    garmin::get_recent_foods(&connect, date, &meals).await
}

/// Favorite foods and meals of the user in Connect.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_favorites(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Favorites, String> {
    garmin::get_favorites(&settings, &connect).await
}

/// Favorite foods and meals of the user in Connect, to have them ready: `null` on failure, without a
/// notification.
#[tauri_rs_ts_ipc::command]
pub async fn preload_favorites(
    connect: State<'_, ConnectHandle>,
) -> Result<Option<Favorites>, String> {
    garmin::preload_favorites(&connect).await
}

/// Foods, meals and recipes of the user in Connect, to have them ready: each `null` on failure, without a
/// notification.
#[tauri_rs_ts_ipc::command]
pub async fn preload_food_library(
    connect: State<'_, ConnectHandle>,
) -> Result<FoodLibrary, String> {
    garmin::preload_food_library(&connect).await
}

/// Recipes of the user in Connect, by name.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_recipes(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Vec<RecipeSummary>, String> {
    garmin::get_recipes(&settings, &connect).await
}

/// The recipe `id` of the user in Connect, with its ingredients.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_recipe(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: &str,
) -> Result<Recipe, String> {
    garmin::get_recipe(&settings, &connect, id).await
}

/// Creates `recipe` in Connect, or changes it if it has an id.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_recipe(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    recipe: Recipe,
) -> Result<(), String> {
    garmin::save_recipe(&settings, &connect, recipe).await
}

/// Deletes the recipe `id` from Connect.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_recipe(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: &str,
) -> Result<(), String> {
    garmin::delete_recipe(&settings, &connect, id).await
}

/// The foods the user created in Connect, by name.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_custom_foods(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Vec<CustomFood>, String> {
    garmin::get_custom_foods(&settings, &connect).await
}

/// Units the serving of a food created by the user can be measured in.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_custom_food_units(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Vec<String>, String> {
    garmin::get_custom_food_units(&settings, &connect).await
}

/// Creates `food` in Connect, or changes it if it has an id. Resolves to the food to log, `null` if Connect
/// doesn't tell it. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_custom_food(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    food: CustomFoodValues,
) -> Result<Option<Food>, String> {
    garmin::save_custom_food(&settings, &connect, food).await
}

/// Deletes from Connect the food `id` created by the user.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_custom_food(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: &str,
) -> Result<(), String> {
    garmin::delete_custom_food(&settings, &connect, id).await
}

/// The meals of the user in Connect, by name.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_custom_meals(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
) -> Result<Vec<CustomMealSummary>, String> {
    garmin::get_custom_meals(&settings, &connect).await
}

/// The meal `id` of the user in Connect, with its foods.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_custom_meal(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: u64,
) -> Result<CustomMeal, String> {
    garmin::get_custom_meal(&settings, &connect, id).await
}

/// Creates `meal` in Connect, or changes it if it has an id.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn save_custom_meal(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    meal: CustomMeal,
) -> Result<(), String> {
    garmin::save_custom_meal(&settings, &connect, meal).await
}

/// Deletes the meal `id` of the user from Connect.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_custom_meal(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: u64,
) -> Result<(), String> {
    garmin::delete_custom_meal(&settings, &connect, id).await
}

/// Marks `food` as a favorite of the user in Connect, suggesting `portion`, or takes it out of
/// them. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_favorite_food(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    food: Food,
    portion: FoodPortion,
    favorite: bool,
) -> Result<(), String> {
    garmin::set_favorite_food(&settings, &connect, &food, &portion, favorite).await
}

/// Marks the meal `id` of the user in Connect as a favorite, or takes it out of them. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn set_favorite_meal(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    id: u64,
    favorite: bool,
) -> Result<(), String> {
    garmin::set_favorite_meal(&settings, &connect, id, favorite).await
}

/// Logs in Connect `quantity` servings of `food`, of its serving `serving`, in the meal `meal` of the
/// day at `date` (Unix seconds). Returns the day as it is left, `null` if it has to be asked. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
#[allow(clippy::too_many_arguments)]
pub async fn log_food(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    date: u32,
    meal: u64,
    food: Food,
    serving: &str,
    quantity: f64,
) -> Result<Option<FoodDay>, String> {
    let log = garmin::log_food(&settings, &connect, date, meal, &food, serving, quantity).await?;
    Ok(match log {
        Some(log) => Some(garmin::show_food_log(&pool, &app, date, log).await),
        None => None,
    })
}

/// Logs in Connect `foods`, those eaten of the meal `id` of the user, in the meal `meal` of the day at
/// `date` (Unix seconds). Returns the day as it is left, `null` if it has to be asked. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
#[allow(clippy::too_many_arguments)]
pub async fn log_custom_meal(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    date: u32,
    meal: u64,
    id: u64,
    foods: Vec<RecipeIngredient>,
) -> Result<Option<FoodDay>, String> {
    let log = garmin::log_custom_meal(&settings, &connect, date, meal, id, &foods).await?;
    Ok(match log {
        Some(log) => Some(garmin::show_food_log(&pool, &app, date, log).await),
        None => None,
    })
}

/// Logs in Connect the calories of `nutrients`, with its macronutrients if any, in the meal `meal` of
/// the day at `date` (Unix seconds) without a food, `name` telling what they are. Returns the day as it
/// is left, `null` if it has to be asked. On failure, shows a persistent error notification and rejects
/// with the message.
#[tauri_rs_ts_ipc::command]
#[allow(clippy::too_many_arguments)]
pub async fn quick_add_food(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    date: u32,
    meal: u64,
    name: Option<&str>,
    nutrients: FoodNutrients,
) -> Result<Option<FoodDay>, String> {
    let log = garmin::quick_add_food(&settings, &connect, date, meal, name, &nutrients).await?;
    Ok(match log {
        Some(log) => Some(garmin::show_food_log(&pool, &app, date, log).await),
        None => None,
    })
}

/// Changes in Connect to `quantity` the servings of the food logged as `log_id` on the day at `date`
/// (Unix seconds). Returns the day as it is left, `null` if it has to be asked. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn update_logged_food(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    date: u32,
    log_id: &str,
    quantity: f64,
) -> Result<Option<FoodDay>, String> {
    let log = garmin::update_logged_food(&settings, &connect, date, log_id, quantity).await?;
    Ok(match log {
        Some(log) => Some(garmin::show_food_log(&pool, &app, date, log).await),
        None => None,
    })
}

/// Logs again in Connect what was logged as `log_ids` on the day at `from` (Unix seconds), in the meal
/// `meal` of the day at `to`, after what it has. Returns the day at `to` as it is left, `null` if it can't
/// be known. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
#[allow(clippy::too_many_arguments)]
pub async fn copy_logged_foods(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    from: u32,
    log_ids: Vec<String>,
    to: u32,
    meal: u64,
) -> Result<Option<FoodDay>, String> {
    garmin::copy_logged_foods(&settings, &connect, from, &log_ids, to, meal).await?;
    garmin::get_food_day(&pool, &connect, &app, to).await
}

/// Deletes from Connect what was logged as `log_id` on the day at `date` (Unix seconds). On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_logged_food(
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    date: u32,
    log_id: &str,
) -> Result<(), String> {
    garmin::delete_logged_food(&settings, &connect, date, log_id).await
}

/// Downloads over USB the activities recorded by the device `serial` since its last sync and
/// imports them, moving the sync mark. Files that fail to parse are kept as pending; new activities
/// are geocoded in the background. Resolves to the number of activities imported. On failure, shows a
/// persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn import_from_device(
    app: AppHandle,
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    mtp: State<'_, MtpLock>,
    serial: &str,
) -> Result<usize, String> {
    garmin::import_from_device(&pool, &settings, &connect, &mtp, &app, serial).await
}

/// Queues `workout` in Connect for delivery to the device `serial`, uploading it first if Connect
/// doesn't have it yet, and registers the pair so later changes are re-sent. Notifies on success.
/// On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn send_to_connect(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    connect: State<'_, ConnectHandle>,
    workout: u16,
    serial: &str,
) -> Result<(), String> {
    garmin::send_to_connect(&pool, &settings, &connect, workout, serial).await
}

/// Sends `workout` over USB to the device `serial` if it's connected; otherwise queues it to be
/// sent the next time it's plugged in. Either way the pair is registered so later changes are
/// re-sent, and the outcome is notified. On failure, shows a persistent error notification and
/// rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn send_to_device(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    mtp: State<'_, MtpLock>,
    workout: u16,
    serial: &str,
) -> Result<(), String> {
    garmin::send_to_device(&pool, &settings, &mtp, workout, serial).await
}
