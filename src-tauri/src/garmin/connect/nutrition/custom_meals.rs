//! The meals the user has in Connect: some foods with a name, to log them at once. They have nothing to do
//! with the meals of a day, whose slots `CUSTOM_MEAL_1` to `3` are named alike. As with the recipes, one
//! with a food not understood isn't opened, as it's saved whole and the food would be lost.

use chrono::NaiveDate;
use futures_util::{StreamExt, stream};
use reqwest::Method;
use serde_json::{Value, json};
use tauri_plugin_log::log::warn;

use super::{
    foods::foods_error,
    recipes::{PARALLEL_REQUESTS, merge_ingredients, parse_ingredient},
};
use crate::{
    dto::foods::{CustomMeal, CustomMealSummary, RecipeIngredient},
    garmin::connect::{
        ConnectClient, FoodLocale,
        client::{GarminError, NutritionLog},
        errors::Result,
    },
};

const CUSTOM_MEALS_PATH: &str = "/nutrition-service/customMeal";
const CUSTOM_MEALS_PER_PAGE: usize = 20;

impl ConnectClient {
    /// The meals of the user, by name.
    pub async fn custom_meals(&self) -> Result<Vec<CustomMealSummary>> {
        let items = self
            .get_all_foods(
                &format!("{CUSTOM_MEALS_PATH}?includeContent=true&"),
                "customMeals",
                CUSTOM_MEALS_PER_PAGE,
            )
            .await?;
        let mut meals = self
            .with_foods(items.iter().filter_map(parse_meal_summary).collect())
            .await;
        meals.sort_by_key(|m| m.name.to_lowercase());
        Ok(meals)
    }

    /// `meals` with the foods and the name each list didn't tell, asked one by one. Those left without a
    /// name are taken out.
    pub(super) async fn with_foods(&self, meals: Vec<CustomMealSummary>) -> Vec<CustomMealSummary> {
        stream::iter(meals)
            .map(async |mut meal| {
                if (meal.foods.is_none() || meal.name.is_empty())
                    && let Ok(whole) = self.custom_meal(meal.id).await
                {
                    meal.name = whole.name;
                    meal.foods = Some(whole.foods);
                }
                meal
            })
            .buffered(PARALLEL_REQUESTS)
            .filter(|meal| std::future::ready(!meal.name.is_empty()))
            .collect()
            .await
    }

    /// The meal `id` of the user, with its foods.
    pub async fn custom_meal(&self, id: u64) -> Result<CustomMeal> {
        let answer = self.custom_meal_answer(id).await?;
        find_meal(&answer, id)
            .and_then(parse_custom_meal)
            .ok_or_else(|| {
                warn!("Custom meal not understood: {answer}");
                foods_error("Error reading a custom meal")(GarminError::invalid_response(
                    "Unknown meal",
                ))
            })
    }

    async fn custom_meal_answer(&self, id: u64) -> Result<Value> {
        self.get_foods(&format!("{CUSTOM_MEALS_PATH}?customMealId={id}"))
            .await
    }

    /// Creates `meal`, or changes it if it has an id. Not retried: an attempt without an answer may have
    /// been applied, and it would be created twice.
    pub async fn save_custom_meal(&self, meal: &CustomMeal) -> Result<()> {
        const ERROR: &str = "Error saving a custom meal";
        let locale = self.food_locale().await?;
        let body = match meal.id {
            None => new_custom_meal(meal, &locale),
            Some(id) => {
                let answer = self.custom_meal_answer(id).await?;
                find_meal(&answer, id)
                    .and_then(|stored| changed_custom_meal(stored, meal, &locale))
                    .ok_or_else(|| {
                        foods_error(ERROR)(GarminError::invalid_response("Unknown meal"))
                    })?
            }
        };
        self.api_client()
            .await?
            .change_json::<_, Value>(
                Method::PUT,
                CUSTOM_MEALS_PATH,
                &json!({ "customMeal": body }),
            )
            .await
            .map_err(foods_error(ERROR))?;
        Ok(())
    }

    /// Deletes the meal `id` of the user.
    pub async fn delete_custom_meal(&self, id: u64) -> Result<()> {
        self.api_client()
            .await?
            .delete(&format!("{CUSTOM_MEALS_PATH}/{id}"))
            .await
            .map_err(foods_error("Error deleting a custom meal"))
    }

    /// Logs `foods`, those eaten of the meal `id` of the user, in the meal `meal` of `date`, all at once.
    /// Returns the food log it leaves, `None` if Connect doesn't tell it.
    pub async fn log_custom_meal(
        &self,
        date: NaiveDate,
        meal: u64,
        id: u64,
        foods: &[RecipeIngredient],
    ) -> Result<Option<NutritionLog>> {
        let locale = self.food_locale().await?;
        let foods = merge_ingredients(foods);
        self.log_foods(date, meal, &foods, Some(id), &locale).await
    }
}

fn meal_id(meal: &Value) -> Option<u64> {
    let id = &meal["customMealId"];
    id.as_u64().or_else(|| id.as_str()?.parse().ok())
}

/// The meal `id` in `answer`, wherever it is.
fn find_meal(answer: &Value, id: u64) -> Option<&Value> {
    if meal_id(answer) == Some(id) {
        return Some(answer);
    }
    match answer {
        Value::Array(items) => items.iter().find_map(|v| find_meal(v, id)),
        Value::Object(fields) => fields.values().find_map(|v| find_meal(v, id)),
        _ => None,
    }
}

fn meal_name(meal: &Value) -> String {
    meal["name"].as_str().unwrap_or_default().to_string()
}

/// The foods of `meal`, `None` if any isn't understood or can't be logged.
fn parse_meal_foods(meal: &Value) -> Option<Vec<RecipeIngredient>> {
    meal["foods"]
        .as_array()?
        .iter()
        .map(|food| parse_ingredient(food).filter(|f| !f.food.source.is_empty()))
        .collect()
}

/// A meal of the list, `None` without an id to ask for it.
pub fn parse_meal_summary(meal: &Value) -> Option<CustomMealSummary> {
    Some(CustomMealSummary {
        id: meal_id(meal)?,
        name: meal_name(meal),
        foods: parse_meal_foods(meal),
    })
}

/// `None` if it isn't a meal or has a food that isn't understood.
pub fn parse_custom_meal(meal: &Value) -> Option<CustomMeal> {
    Some(CustomMeal {
        id: Some(meal_id(meal)?),
        name: meal_name(meal),
        foods: parse_meal_foods(meal)?,
    })
}

/// What to send to create `meal`.
pub(crate) fn new_custom_meal(meal: &CustomMeal, locale: &FoodLocale) -> Value {
    let foods: Vec<_> = merge_ingredients(&meal.foods)
        .into_iter()
        .map(|item| {
            let food = item.food;
            json!({
                "foodMetaData": {
                    "foodId": food.id,
                    "source": food.source,
                    "regionCode": food.region.or(locale.region.clone()),
                    "languageCode": food.language.or(locale.language.clone()),
                },
                "nutritionContent": { "servingId": item.serving },
                "servingQty": item.quantity,
            })
        })
        .collect();
    json!({ "name": meal.name, "foods": foods })
}

/// What to send to leave the meal `stored`, as Connect tells it, as `meal`. `None` if `stored` isn't
/// understood.
pub(crate) fn changed_custom_meal(
    stored: &Value,
    meal: &CustomMeal,
    locale: &FoodLocale,
) -> Option<Value> {
    parse_custom_meal(stored)?;
    let mut changed = stored.clone();
    let mut sent = new_custom_meal(meal, locale);
    for key in ["name", "foods"] {
        changed[key] = sent[key].take();
    }
    Some(changed)
}
