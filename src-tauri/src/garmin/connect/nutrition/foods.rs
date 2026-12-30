use std::ops::RangeInclusive;

use chrono::{Days, Local, NaiveDate, SecondsFormat, Utc};
use futures_util::{StreamExt, stream};
use reqwest::Method;
use serde::Serialize;
use serde_json::Value;
use tauri_plugin_log::log::{debug, warn};

use super::{custom_meals::parse_meal_summary, recipes::PARALLEL_REQUESTS};
use crate::{
    dto::foods::{
        CustomMealSummary, Favorites, Food, FoodDay, FoodMeal, FoodNutrients, FoodPage,
        FoodPortion, FoodServing, LoggedFood, RecipeIngredient,
    },
    garmin::connect::{
        ConnectClient, FoodLocale,
        client::{
            FavoriteFoodRequest, FoodContent, FoodCopyItem, FoodCopyRequest, FoodLogItem,
            FoodLogRequest, FoodMetaData, GarminError, LoggedFoodEntry, NutritionContent,
            NutritionGoals, NutritionLog, NutritionMeal, NutritionSettings, QuickAddItem,
            QuickAddRequest,
        },
        errors::{ConnectError, Result},
        log_error, with_retry,
    },
};

const FOOD_LOGS_PATH: &str = "/nutrition-service/food/logs";
const FAVORITES_PATH: &str = "/nutrition-service/favorite";
const FOODS_PER_PAGE: u32 = 20;
/// Digits of a barcode, from the short UPC-E and EAN-8 to the GTIN-14 of a box.
const BARCODE_DIGITS: RangeInclusive<usize> = 6..=14;
/// Days the last portion of the recent foods is looked for in, each one a request.
const PORTION_DAYS: u64 = 7;
const FAVORITES_PER_PAGE: usize = 50;
/// Most items of the lists asked whole.
const MAX_LISTED: usize = 500;

pub(super) fn foods_error(line: &str) -> impl Fn(GarminError) -> ConnectError {
    move |e| log_error(line, ConnectError::Foods(e))
}

pub(super) fn encode(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

fn day_path(date: NaiveDate) -> String {
    format!("{FOOD_LOGS_PATH}/{date}")
}

impl ConnectClient {
    /// The food logged on `date`.
    pub async fn food_log(&self, date: NaiveDate) -> Result<NutritionLog> {
        let client = self.api_client().await?;
        let path = day_path(date);
        let log: NutritionLog = with_retry(|| client.get_json_or_default(&path))
            .await
            .map_err(foods_error("Error fetching the food log"))?;
        self.keep_food_log(date, &log);
        Ok(log)
    }

    fn keep_food_log(&self, date: NaiveDate, log: &NutritionLog) {
        self.session.write().unwrap().food_log = Some((date, log.clone()));
    }

    /// The food log of `date` if it's the last one known.
    fn known_food_log(&self, date: NaiveDate) -> Option<NutritionLog> {
        let session = self.session.read().unwrap();
        let (day, log) = session.food_log.as_ref()?;
        (*day == date).then(|| log.clone())
    }

    /// What `find` finds in the food log of `date`: in the last one known, or else in the current one.
    /// Returned with the log it was found in.
    async fn find_in_food_log<T>(
        &self,
        date: NaiveDate,
        find: impl Fn(&NutritionLog) -> Option<T>,
    ) -> Result<Option<(NutritionLog, T)>> {
        if let Some(log) = self.known_food_log(date)
            && let Some(found) = find(&log)
        {
            return Ok(Some((log, found)));
        }
        let log = self.food_log(date).await?;
        Ok(find(&log).map(|found| (log, found)))
    }

    /// Page of the foods that match `query`, from the one at `start` on, or those with that barcode
    /// if it's one.
    pub async fn search_foods(&self, query: &str, start: u32) -> Result<FoodPage> {
        if let Some(code) = barcode(query) {
            return self.foods_by_barcode(&code).await;
        }
        let path = format!(
            "/nutrition-service/food/search?searchExpression={}{}&start={start}&limit={FOODS_PER_PAGE}",
            encode(query),
            self.food_locale_params().await?
        );
        let page = self.get_foods(&path).await?;
        Ok(FoodPage {
            foods: parse_foods(&page),
            count: page["results"].as_array().map_or(0, |r| r.len() as u32),
            more: page["moreDataAvailable"].as_bool().unwrap_or(false),
        })
    }

    /// The foods with the barcode `code`, in a single page: none if Connect doesn't know it.
    async fn foods_by_barcode(&self, code: &str) -> Result<FoodPage> {
        let path = format!(
            "/nutrition-service/food/search/barCode?barCode={code}{}",
            self.food_locale_params().await?
        );
        let client = self.api_client().await?;
        let answer = match with_retry(|| client.get_json_or_default(&path)).await {
            Err(GarminError::NotFound(_)) => Value::Null,
            answer => answer.map_err(foods_error("Error looking up a barcode"))?,
        };
        let foods = parse_foods(&answer);
        // Its shape isn't documented
        if foods.is_empty() && !answer.is_null() {
            warn!("No food in the answer to a barcode: {answer}");
        }
        Ok(FoodPage {
            count: foods.len() as u32,
            foods,
            more: false,
        })
    }

    /// Searches suggested for the partly typed `query`, none for a barcode.
    pub async fn suggest_foods(&self, query: &str) -> Result<Vec<String>> {
        if barcode(query).is_some() {
            return Ok(Vec::new());
        }
        let path = format!(
            "/nutrition-service/food/search/autocomplete?searchExpression={}{}",
            encode(query),
            self.food_locale_params().await?
        );
        Ok(parse_suggestions(&self.get_foods(&path).await?))
    }

    /// Foods logged lately in the meal `meal`, up to `date`.
    pub async fn recent_foods(&self, date: NaiveDate, meal: u64) -> Result<Vec<Food>> {
        let path = format!(
            "/nutrition-service/food/recent/{date}?mealId={meal}&start=0&limit={FOODS_PER_PAGE}&sort=TIME_DESC"
        );
        Ok(parse_foods(&self.get_foods(&path).await?))
    }

    /// Foods logged lately in each of the `meals`, up to `date`, with the portion last logged of each one in the
    /// last days. Empty for a meal that can't be known.
    pub async fn recent_foods_of_meals(&self, date: NaiveDate, meals: &[u64]) -> Vec<Vec<Food>> {
        let recent = stream::iter(meals.to_vec())
            .map(async |meal| self.recent_foods(date, meal).await.unwrap_or_default())
            .buffered(PARALLEL_REQUESTS)
            .collect::<Vec<_>>();
        let (mut recent, logs) = futures_util::join!(recent, self.last_food_logs(date));
        for foods in &mut recent {
            set_last_portions(foods, &logs);
        }
        recent
    }

    /// The food logs of the last days up to `date`, from the latest, without those that can't be known.
    async fn last_food_logs(&self, date: NaiveDate) -> Vec<NutritionLog> {
        let Ok(client) = self.api_client().await else {
            return Vec::new();
        };
        let client = &client;
        let days = (0..PORTION_DAYS).filter_map(|n| date.checked_sub_days(Days::new(n)));
        stream::iter(days)
            .map(async |day| match self.known_food_log(day) {
                Some(log) => log,
                // Not with `food_log`, which would keep it as the last one known
                None => client
                    .get_json_or_default(&day_path(day))
                    .await
                    .unwrap_or_default(),
            })
            .buffered(PARALLEL_REQUESTS)
            .collect()
            .await
    }

    /// Foods and meals the user marked as favorites.
    pub async fn favorites(&self) -> Result<Favorites> {
        let items = {
            let _favorites = self.favorites.lock().await;
            self.fetch_favorites().await?
        };
        Ok(Favorites {
            foods: parse_favorites(&items),
            meals: self.with_foods(parse_favorite_meals(&items)).await,
        })
    }

    async fn fetch_favorites(&self) -> Result<Vec<Value>> {
        let path = format!("{FAVORITES_PATH}?includeContent=true&");
        self.get_all_foods(&path, "consumables", FAVORITES_PER_PAGE)
            .await
    }

    /// Marks the meal `id` of the user as a favorite, or takes it out of them.
    pub async fn set_favorite_meal(&self, id: u64, favorite: bool) -> Result<()> {
        let _favorites = self.favorites.lock().await;
        self.api_client()
            .await?
            .put_json(
                &format!("{FAVORITES_PATH}/meal"),
                &serde_json::json!({ "customMealId": id, "isFavorite": favorite }),
            )
            .await
            .map_err(foods_error("Error changing a favorite meal"))
    }

    /// Marks `food` as a favorite, with `portion` as the one to suggest.
    pub async fn add_favorite_food(&self, food: &Food, portion: &FoodPortion) -> Result<()> {
        let _favorites = self.favorites.lock().await;
        let locale = self.food_locale().await?;
        self.api_client()
            .await?
            .put_json(
                &format!("{FAVORITES_PATH}/food"),
                &favorite_request(food, portion, locale),
            )
            .await
            .map_err(foods_error("Error adding a favorite food"))
    }

    /// Takes the food `id` out of the favorites.
    pub async fn remove_favorite_food(&self, id: &str) -> Result<()> {
        let _favorites = self.favorites.lock().await;
        self.api_client()
            .await?
            .delete(&favorite_path(id))
            .await
            .map_err(foods_error("Error removing a favorite food"))
    }

    /// Leaves `portion` as the one to suggest of the food `id`, if it's a favorite. Connect rejects
    /// changing a favorite, so it's taken out and added again. Only fails if that loses it: any other
    /// failure is just logged.
    pub async fn update_favorite_portion(&self, id: &str, portion: &FoodPortion) -> Result<()> {
        let _favorites = self.favorites.lock().await;
        // All that is needed is asked before taking it out
        let (Ok(favorites), Ok(locale), Ok(client)) = (
            self.fetch_favorites().await,
            self.food_locale().await,
            self.api_client().await,
        ) else {
            return Ok(());
        };
        let Some(favorite) = parse_favorites(&favorites).into_iter().find(|f| f.id == id) else {
            return Ok(());
        };
        if favorite.last.as_ref() == Some(portion)
            || !favorite.servings.iter().any(|s| s.id == portion.serving)
        {
            return Ok(());
        }

        let path = favorite_path(id);
        if let Err(e) = with_retry(|| client.delete(&path)).await {
            // It may have been applied, so it's added anyway: Connect rejects it if it's still there
            warn!("Error taking out a favorite food to change it: {e}");
        }
        let path = format!("{FAVORITES_PATH}/food");
        let add = async |portion: &FoodPortion| {
            let body = favorite_request(&favorite, portion, locale.clone());
            match with_retry(|| client.put_json(&path, &body)).await {
                Err(e) if is_already_favorite(&e) => Ok(()),
                res => res,
            }
        };
        let Err(e) = add(portion).await else {
            return Ok(());
        };
        warn!("Error changing a favorite food, leaving it as it was: {e}");
        let before = favorite.last.clone().unwrap_or_else(|| FoodPortion {
            serving: favorite.servings[0].id.clone(),
            quantity: 1.0,
        });
        add(&before)
            .await
            .map_err(foods_error("Error adding back a favorite food"))
    }

    /// Logs `quantity` servings of `food` in the meal `meal` of `date`. Returns the food log it
    /// leaves, `None` if Connect doesn't tell it.
    pub async fn log_food(
        &self,
        date: NaiveDate,
        meal: u64,
        food: &Food,
        serving: &str,
        quantity: f64,
    ) -> Result<Option<NutritionLog>> {
        let eaten = RecipeIngredient {
            food: food.clone(),
            serving: serving.to_string(),
            quantity,
        };
        self.log_foods(date, meal, &[eaten], None, &FoodLocale::default())
            .await
    }

    /// As [`Self::log_food`], with several foods at once: those of the meal `custom_meal` of the user, if
    /// any. `locale` is for those that don't tell theirs.
    pub(super) async fn log_foods(
        &self,
        date: NaiveDate,
        meal: u64,
        foods: &[RecipeIngredient],
        custom_meal: Option<u64>,
        locale: &FoodLocale,
    ) -> Result<Option<NutritionLog>> {
        let (log, time) = self.time_to_log(date, meal).await?;
        let items = foods
            .iter()
            .map(|eaten| FoodLogItem {
                log_id: None,
                log_timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                log_source: "GCW",
                log_category: "REGULAR_LOG".into(),
                meal_time: Some(time.clone()),
                action: "ADD",
                meal_id: meal,
                food_id: eaten.food.id.clone(),
                serving_id: eaten.serving.clone(),
                source: eaten.food.source.clone(),
                region_code: eaten.food.region.clone().or(locale.region.clone()),
                language_code: eaten.food.language.clone().or(locale.language.clone()),
                serving_qty: eaten.quantity,
                custom_meal_id: custom_meal.map(Value::from),
            })
            .collect();
        self.put_foods(date, &log, items).await
    }

    /// Logs `calories` without a food in the meal `meal` of `date`, with the macronutrients of
    /// `nutrients` and a name if given. Returns the food log it leaves, `None` if Connect doesn't tell it.
    pub async fn quick_add_food(
        &self,
        date: NaiveDate,
        meal: u64,
        name: Option<String>,
        calories: u32,
        nutrients: &FoodNutrients,
    ) -> Result<Option<NutritionLog>> {
        let (before, time) = self.time_to_log(date, meal).await?;
        let body = QuickAddRequest {
            meal_date: date,
            quick_add_items: [QuickAddItem {
                name,
                log_id: None,
                log_timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                log_source: "GCW",
                log_category: "QUICK_ADD",
                meal_time: time,
                meal_id: meal,
                action: "ADD",
                calories,
                carbs: nutrients.carbs,
                protein: nutrients.protein,
                fat: nutrients.fat,
            }],
        };
        let [item] = &body.quick_add_items;
        self.put_log(date, &format!("{FOOD_LOGS_PATH}/quickAdd"), &body, |log| {
            is_log_after_quick_add(log, &before, item)
        })
        .await
    }

    /// The food log of `date` and the time to log food at in its meal `meal`.
    async fn time_to_log(&self, date: NaiveDate, meal: u64) -> Result<(NutritionLog, String)> {
        let now = Local::now().format("%H:%M:%S").to_string();
        self.find_in_food_log(date, |log| {
            let details = log.meal_details.iter().find(|m| m.meal.meal_id == meal)?;
            Some(meal_time(&details.meal, &now))
        })
        .await?
        .ok_or_else(|| {
            foods_error("Error logging food")(GarminError::invalid_response("Unknown meal"))
        })
    }

    /// Changes to `quantity` the servings of the food logged as `log_id` on `date`. Returns the food
    /// log it leaves, `None` if Connect doesn't tell it.
    pub async fn update_logged_food(
        &self,
        date: NaiveDate,
        log_id: &str,
        quantity: f64,
    ) -> Result<Option<NutritionLog>> {
        // The item is sent whole
        let (log, item) = self
            .find_in_food_log(date, |log| updated_item(log, log_id, quantity))
            .await?
            .ok_or_else(|| {
                foods_error("Error changing logged food")(GarminError::invalid_response(
                    "The food is no longer logged",
                ))
            })?;
        self.put_foods(date, &log, vec![item]).await
    }

    /// Deletes what was logged as `log_id` on `date`.
    pub async fn delete_logged_food(&self, date: NaiveDate, log_id: &str) -> Result<()> {
        let body = serde_json::json!({ "logIds": [log_id] });
        self.api_client()
            .await?
            .change_json::<_, Value>(Method::DELETE, &day_path(date), &body)
            .await
            .map_err(foods_error("Error deleting logged food"))?;
        Ok(())
    }

    /// Logs again in the meal `meal` of `to` what is logged as `log_ids` on `from`. Not retried, as
    /// [`Self::put_log`]. What it answers isn't documented, so the food log has to be asked.
    pub async fn copy_logged_foods(
        &self,
        from: NaiveDate,
        log_ids: &[String],
        to: NaiveDate,
        meal: u64,
    ) -> Result<()> {
        let (_, time) = self.time_to_log(to, meal).await?;
        let (_, body) = self
            .find_in_food_log(from, |log| {
                copy_request(log, (from, log_ids), (to, meal), &time)
            })
            .await?
            .ok_or_else(|| {
                foods_error("Error copying food")(GarminError::invalid_response(
                    "The food is no longer logged",
                ))
            })?;
        let client = self.api_client().await?;
        // Whatever comes back, the log known may be an old one
        self.session.write().unwrap().food_log = None;
        client
            .change_json::<_, Value>(Method::PUT, &format!("{FOOD_LOGS_PATH}/bulk"), &body)
            .await
            .map_err(foods_error("Error copying food"))?;
        Ok(())
    }

    async fn put_foods(
        &self,
        date: NaiveDate,
        before: &NutritionLog,
        items: Vec<FoodLogItem>,
    ) -> Result<Option<NutritionLog>> {
        let body = FoodLogRequest {
            meal_date: date,
            food_log_items: items,
        };
        self.put_log(date, FOOD_LOGS_PATH, &body, |log| {
            is_log_after(log, before, &body.food_log_items)
        })
        .await
    }

    /// Sends to `path` a change to the food log of `date`, and returns the log it leaves if `is_after`
    /// takes the answer for it. Not retried: an attempt without an answer may have been applied, and it
    /// would be logged twice.
    async fn put_log<B: Serialize>(
        &self,
        date: NaiveDate,
        path: &str,
        body: &B,
        is_after: impl Fn(&NutritionLog) -> bool,
    ) -> Result<Option<NutritionLog>> {
        let answer: Option<NutritionLog> = self
            .api_client()
            .await?
            .change_json(Method::PUT, path, body)
            .await
            .map_err(foods_error("Error logging food"))?;
        let log = answer.filter(is_after);
        match &log {
            Some(log) => self.keep_food_log(date, log),
            None => debug!("The answer doesn't tell the food log: it has to be asked"),
        }
        Ok(log)
    }

    /// The items `key` of all the pages of `per_page` of the list at `path`, which ends where its
    /// parameters go on.
    pub(super) async fn get_all_foods(
        &self,
        path: &str,
        key: &str,
        per_page: usize,
    ) -> Result<Vec<Value>> {
        let mut items = Vec::new();
        for start in (0..MAX_LISTED).step_by(per_page) {
            let mut page = self
                .get_foods(&format!("{path}start={start}&limit={per_page}"))
                .await?;
            let Some(found) = page[key].as_array_mut() else {
                break;
            };
            let last = found.len() < per_page;
            items.append(found);
            if last {
                break;
            }
        }
        Ok(items)
    }

    pub(super) async fn get_foods(&self, path: &str) -> Result<Value> {
        let client = self.api_client().await?;
        with_retry(|| client.get_json_or_default(path))
            .await
            .map_err(foods_error("Error fetching foods"))
    }

    /// Region and language of the food database the user chose in Connect, asked once per session.
    pub(super) async fn food_locale(&self) -> Result<FoodLocale> {
        let cached = self.session.read().unwrap().food_locale.clone();
        match cached {
            Some(locale) => Ok(locale),
            None => {
                let client = self.api_client().await?;
                let path = format!("/nutrition-service/settings/{}", Local::now().date_naive());
                let settings: NutritionSettings = with_retry(|| client.get_json_or_default(&path))
                    .await
                    .map_err(foods_error("Error fetching the nutrition settings"))?;
                let locale = FoodLocale {
                    region: settings.region_code,
                    language: settings.language_code,
                };
                self.session.write().unwrap().food_locale = Some(locale.clone());
                Ok(locale)
            }
        }
    }

    /// Query parameters with the region and language of the food database.
    async fn food_locale_params(&self) -> Result<String> {
        let locale = self.food_locale().await?;
        let param = |name: &str, value: Option<String>| {
            value.map_or_else(String::new, |v| format!("&{name}={}", encode(&v)))
        };
        Ok(param("regionCode", locale.region) + &param("languageCode", locale.language))
    }
}

fn favorite_path(id: &str) -> String {
    format!("{FAVORITES_PATH}/food/{}", encode(id))
}

fn favorite_request(food: &Food, portion: &FoodPortion, locale: FoodLocale) -> FavoriteFoodRequest {
    FavoriteFoodRequest {
        food_id: food.id.clone(),
        serving_id: portion.serving.clone(),
        source: food.source.clone(),
        serving_qty: portion.quantity,
        region_code: food.region.clone().or(locale.region),
        language_code: food.language.clone().or(locale.language),
    }
}

/// Whether Connect rejected adding a favorite food because it's one already.
fn is_already_favorite(error: &GarminError) -> bool {
    matches!(error, GarminError::Api { status: 400, .. })
        && error.to_string().contains("already in your favorites")
}

/// Time to log food at in `meal`: `now` (`HH:MM:SS`) if it falls within it or it has no hours of its
/// own, or else when it starts, as Connect rejects some meals at the time of others.
pub fn meal_time(meal: &NutritionMeal, now: &str) -> String {
    match (&meal.start_time, &meal.end_time) {
        (Some(start), Some(end)) if !(start.as_str()..=end.as_str()).contains(&now) => {
            start.clone()
        }
        _ => now.to_string(),
    }
}

/// What to send to copy what is logged as `log_ids` on the day `from`, that of `log`, to the meal `meal`
/// of the day `to` at `time`. `None` if any of it isn't in `log`, or there is nothing to copy.
pub fn copy_request(
    log: &NutritionLog,
    (from, log_ids): (NaiveDate, &[String]),
    (to, meal): (NaiveDate, u64),
    time: &str,
) -> Option<FoodCopyRequest> {
    let items: Vec<_> = log
        .meal_details
        .iter()
        .flat_map(|m| &m.logged_foods)
        .filter(|entry| log_ids.contains(&entry.log_id))
        .map(|entry| FoodCopyItem {
            log_id: entry.log_id.clone(),
            log_timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            log_source: "GCW",
            log_category: entry.log_category.clone().unwrap_or_else(|| {
                if entry.food().is_some() {
                    "REGULAR_LOG".into()
                } else {
                    "QUICK_ADD".into()
                }
            }),
            meal_time: time.to_string(),
        })
        .collect();
    (!items.is_empty() && items.len() == log_ids.len()).then(|| FoodCopyRequest {
        action: "COPY",
        from,
        to: [to],
        food_log_items: items,
        target_meal_id: meal,
        target_meal_time: time.to_string(),
    })
}

/// What to send to leave what was logged as `log_id` in `quantity` servings, `None` if it isn't in
/// `log` or isn't a food.
pub fn updated_item(log: &NutritionLog, log_id: &str, quantity: f64) -> Option<FoodLogItem> {
    let (meal, entry) = log.meal_details.iter().find_map(|m| {
        let entry = m.logged_foods.iter().find(|f| f.log_id == log_id)?;
        Some((m.meal.meal_id, entry))
    })?;
    let food = entry.food()?;
    Some(FoodLogItem {
        log_id: Some(entry.log_id.clone()),
        log_timestamp: entry
            .log_timestamp
            .clone()
            .unwrap_or_else(|| Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)),
        log_source: "GCW",
        log_category: entry
            .log_category
            .clone()
            .unwrap_or_else(|| "REGULAR_LOG".into()),
        meal_time: entry.meal_time.clone(),
        action: "UPDATE",
        meal_id: meal,
        food_id: food.food_id.clone(),
        serving_id: entry.nutrition_content.serving_id.clone()?,
        source: food.source.clone(),
        region_code: food.region_code.clone(),
        language_code: food.language_code.clone(),
        serving_qty: quantity,
        custom_meal_id: entry.custom_meal_id.clone(),
    })
}

/// Whether `answer`, the one of Connect to `items`, is the whole food log of the day with them applied,
/// `before` being the log until then. What it answers isn't documented, so nothing is taken for granted.
pub fn is_log_after(answer: &NutritionLog, before: &NutritionLog, items: &[FoodLogItem]) -> bool {
    let known = entries(before);
    let added = items.iter().filter(|item| item.log_id.is_none()).count();
    let is_applied = |item: &FoodLogItem| {
        foods_of(answer, item.meal_id).any(|f| {
            let same = match &item.log_id {
                Some(id) => f.log_id == *id,
                None => {
                    !known.contains(&(item.meal_id, f.log_id.as_str()))
                        && f.food().is_some_and(|food| food.food_id == item.food_id)
                }
            };
            same && f
                .serving_qty
                .is_some_and(|quantity| (quantity - item.serving_qty).abs() < 0.01)
        })
    };
    keeps_log(answer, before)
        && entries(answer).len() >= known.len() + added
        && items.iter().all(is_applied)
}

/// As [`is_log_after`], for some calories added without a food.
pub fn is_log_after_quick_add(
    answer: &NutritionLog,
    before: &NutritionLog,
    item: &QuickAddItem,
) -> bool {
    let known = entries(before);
    keeps_log(answer, before)
        && foods_of(answer, item.meal_id).any(|f| {
            let calories = f.nutrition_content.nutrients.calories;
            !known.contains(&(item.meal_id, f.log_id.as_str()))
                && f.food().is_none()
                && calories.is_some_and(|c| {
                    (c * f.serving_qty.unwrap_or(1.0) - f64::from(item.calories)).abs() < 0.5
                })
        })
}

/// Whether `answer` is a whole food log with all that `before` has.
fn keeps_log(answer: &NutritionLog, before: &NutritionLog) -> bool {
    let answered = entries(answer);
    let has_goals = |log: &NutritionLog| goals(&log.daily_nutrition_goals).calories.is_some();
    answer.daily_nutrition_content.calories.is_some()
        && (has_goals(answer) || !has_goals(before))
        && entries(before).iter().all(|entry| answered.contains(entry))
        && before.meal_details.iter().all(|m| {
            answer
                .meal_details
                .iter()
                .any(|a| a.meal.meal_id == m.meal.meal_id)
        })
}

/// What is logged, by the id of its meal and its own.
fn entries(log: &NutritionLog) -> Vec<(u64, &str)> {
    log.meal_details
        .iter()
        .flat_map(|m| {
            m.logged_foods
                .iter()
                .map(|f| (m.meal.meal_id, f.log_id.as_str()))
        })
        .collect()
}

fn foods_of(log: &NutritionLog, meal: u64) -> impl Iterator<Item = &LoggedFoodEntry> {
    log.meal_details
        .iter()
        .filter(move |m| m.meal.meal_id == meal)
        .flat_map(|m| &m.logged_foods)
}

/// The goals and the meals of `log` with their food, in the order of Connect.
pub fn food_day(log: NutritionLog) -> FoodDay {
    FoodDay {
        goals: goals(&log.daily_nutrition_goals),
        meals: log
            .meal_details
            .into_iter()
            .map(|details| FoodMeal {
                id: details.meal.meal_id,
                name: details.meal.meal_name,
                nutrients: nutrients(&details.meal_nutrition_content),
                goals: goals(&details.meal_nutrition_goals),
                foods: details.logged_foods.into_iter().map(logged_food).collect(),
            })
            .collect(),
    }
}

/// The goals adjusted to the activity, or else as set up.
fn goals(goals: &NutritionGoals) -> FoodNutrients {
    FoodNutrients {
        calories: goals.adjusted_calories.or(goals.base.calories),
        protein: goals.adjusted_protein.or(goals.base.protein),
        carbs: goals.adjusted_carbs.or(goals.base.carbs),
        fat: goals.adjusted_fat.or(goals.base.fat),
    }
}

fn nutrients(content: &NutritionContent) -> FoodNutrients {
    FoodNutrients {
        calories: content.calories,
        protein: content.protein,
        carbs: content.carbs,
        fat: content.fat,
    }
}

fn logged_food(entry: LoggedFoodEntry) -> LoggedFood {
    let content = &entry.nutrition_content;
    let quantity = entry.serving_qty.unwrap_or(1.0);
    let total = |value: Option<f64>| value.map(|v| v * quantity);
    let of_serving = nutrients(&content.nutrients);
    let meta = entry.food_meta_data.as_ref();
    let name = meta
        .map(|food| food.food_name.clone())
        .filter(|name| !name.is_empty())
        .or_else(|| entry.name.clone());
    LoggedFood {
        name: name.unwrap_or_default(),
        brand: meta.and_then(|food| food.brand_name.clone()),
        quantity,
        nutrients: FoodNutrients {
            calories: total(of_serving.calories),
            protein: total(of_serving.protein),
            carbs: total(of_serving.carbs),
            fat: total(of_serving.fat),
        },
        serving: entry.food().and(serving(content)),
        food: entry
            .food()
            .filter(|food| !food.source.is_empty())
            .and_then(|food| logged_as(food, content)),
        log_id: entry.log_id,
    }
}

/// The food logged, only with the serving it was logged with.
fn logged_as(food: &FoodMetaData, content: &FoodContent) -> Option<Food> {
    Some(Food {
        id: food.food_id.clone(),
        name: food.food_name.clone(),
        brand: food.brand_name.clone(),
        source: food.source.clone(),
        region: food.region_code.clone(),
        language: food.language_code.clone(),
        servings: vec![serving(content)?],
        last: None,
    })
}

fn serving(content: &FoodContent) -> Option<FoodServing> {
    Some(FoodServing {
        id: content.serving_id.clone()?,
        unit: content.serving_unit.clone().unwrap_or_default(),
        units: content.number_of_units.filter(|u| *u > 0.0).unwrap_or(1.0),
        nutrients: nutrients(&content.nutrients),
    })
}

/// The barcode in `query`, without the spaces it may be printed with; `None` if it isn't one.
pub fn barcode(query: &str) -> Option<String> {
    let code: String = query.split_whitespace().collect();
    (BARCODE_DIGITS.contains(&code.len()) && code.bytes().all(|b| b.is_ascii_digit()))
        .then_some(code)
}

/// The foods of an answer of Connect, wherever they are, each once: the search, the recent foods and
/// the favorites wrap them differently, and the last two mix them with meals of the user.
pub fn parse_foods(answer: &Value) -> Vec<Food> {
    let mut foods = Vec::new();
    collect_foods(answer, &mut foods);
    foods
}

/// The foods of the `favorites` with the portion to suggest, without those of the meals of the user,
/// which are favorites too.
pub fn parse_favorites(favorites: &[Value]) -> Vec<Food> {
    let mut foods = Vec::new();
    for favorite in favorites {
        if favorite_meal(favorite).is_none() {
            let known = foods.len();
            collect_foods(favorite, &mut foods);
            for food in &mut foods[known..] {
                food.last = favorite_portion(favorite, food);
            }
        }
    }
    foods
}

/// The meals of the user among the `favorites`. Without a name, or without foods, if they don't tell it.
pub fn parse_favorite_meals(favorites: &[Value]) -> Vec<CustomMealSummary> {
    favorites
        .iter()
        .filter_map(|favorite| parse_meal_summary(favorite_meal(favorite)?))
        .collect()
}

/// The meal of the user `favorite` is, itself or in it; `None` if it's a food.
fn favorite_meal(favorite: &Value) -> Option<&Value> {
    let inner = &favorite["customMeal"];
    if !inner["customMealId"].is_null() {
        Some(inner)
    } else {
        (!favorite["customMealId"].is_null()).then_some(favorite)
    }
}

/// The portion of `favorite` to suggest, `None` if it isn't one of `food`.
fn favorite_portion(favorite: &Value, food: &Food) -> Option<FoodPortion> {
    let serving = favorite["selectedNutritionContent"]["servingId"].as_str()?;
    portion_of(food, serving, favorite["servingQty"].as_f64()?)
}

/// `quantity` of the serving `serving`, `None` if it isn't one of `food`.
fn portion_of(food: &Food, serving: &str, quantity: f64) -> Option<FoodPortion> {
    // Without the noise of the decimals (0.8700000047683716), or it would differ from the one logged
    let quantity = (quantity * 10_000.0).round() / 10_000.0;
    (quantity > 0.0 && food.servings.iter().any(|s| s.id == serving)).then(|| FoodPortion {
        serving: serving.to_string(),
        quantity,
    })
}

/// Leaves in each of the `foods` the portion last logged of it in `logs`, those of some days from the latest.
pub fn set_last_portions(foods: &mut [Food], logs: &[NutritionLog]) {
    for food in foods {
        food.last = logs.iter().find_map(|log| {
            log.meal_details
                .iter()
                .flat_map(|meal| &meal.logged_foods)
                .filter(|entry| entry.food().is_some_and(|f| f.food_id == food.id))
                .filter_map(|entry| {
                    let serving = entry.nutrition_content.serving_id.as_deref()?;
                    let portion = portion_of(food, serving, entry.serving_qty?)?;
                    Some((&entry.log_timestamp, portion))
                })
                .max_by_key(|(time, _)| *time)
                .map(|(_, portion)| portion)
        });
    }
}

fn collect_foods(value: &Value, foods: &mut Vec<Food>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| collect_foods(item, foods)),
        Value::Object(fields) if fields.contains_key("foodMetaData") => {
            if let Some(food) = parse_food(value)
                && !foods.iter().any(|f| f.id == food.id)
            {
                foods.push(food);
            }
        }
        Value::Object(fields) => fields.values().for_each(|v| collect_foods(v, foods)),
        _ => {}
    }
}

/// `None` without an id or a serving to log it with.
pub(super) fn parse_food(value: &Value) -> Option<Food> {
    let meta: FoodMetaData = serde_json::from_value(value["foodMetaData"].clone()).ok()?;
    let contents = match &value["nutritionContents"] {
        Value::Array(contents) => contents.clone(),
        _ => vec![value["nutritionContent"].clone()],
    };
    let servings: Vec<FoodServing> = contents
        .into_iter()
        .filter_map(|c| serving(&serde_json::from_value(c).ok()?))
        .collect();
    (!servings.is_empty() && !meta.food_id.is_empty()).then_some(Food {
        id: meta.food_id,
        name: meta.food_name,
        brand: meta.brand_name,
        source: meta.source,
        region: meta.region_code,
        language: meta.language_code,
        servings,
        last: None,
    })
}

/// The texts suggested, plain or as the first text of an object.
pub fn parse_suggestions(answer: &Value) -> Vec<String> {
    let text = |value: &Value| match value {
        Value::Object(fields) => fields.values().find_map(Value::as_str).map(str::to_string),
        value => value.as_str().map(str::to_string),
    };
    let mut suggestions: Vec<String> = Vec::new();
    for suggestion in answer["suggestions"].as_array().into_iter().flatten() {
        // The field shows each option by its text
        if let Some(text) = text(suggestion)
            && !suggestions.contains(&text)
        {
            suggestions.push(text);
        }
    }
    suggestions
}
