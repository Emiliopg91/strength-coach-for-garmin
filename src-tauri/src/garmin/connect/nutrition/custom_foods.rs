//! The foods the user created in Connect. Their answers aren't documented, so they are read leniently, and
//! those not understood are logged.

use reqwest::Method;
use serde_json::{Map, Value, json};
use tauri_plugin_log::log::warn;

use super::foods::{encode, foods_error, parse_food};
use crate::{
    dto::foods::{CustomFood, CustomFoodValues, Food},
    garmin::connect::{ConnectClient, FoodLocale, client::GarminError, errors::Result},
};

const CUSTOM_FOODS_PATH: &str = "/nutrition-service/customFood";
const UNITS_PATH: &str = "/nutrition-service/metadata/customFoodServingUnits";
const CUSTOM_FOODS_PER_PAGE: usize = 20;
/// Database of the foods of the user.
const SOURCE: &str = "GARMIN";
/// Units to offer when those of Connect aren't understood.
const DEFAULT_UNITS: [&str; 2] = ["g", "ml"];

impl ConnectClient {
    /// The foods the user created, by name.
    pub async fn custom_foods(&self) -> Result<Vec<CustomFood>> {
        let items = self
            .get_all_foods(
                &format!("{CUSTOM_FOODS_PATH}?includeContent=true&"),
                "customFoods",
                CUSTOM_FOODS_PER_PAGE,
            )
            .await?;
        let mut foods: Vec<CustomFood> = items
            .iter()
            .filter_map(|item| {
                let food = parse_custom_food(item);
                if food.is_none() {
                    warn!("Custom food not understood: {item}");
                }
                food
            })
            .collect();
        foods.sort_by_key(|f| f.food.name.to_lowercase());
        Ok(foods)
    }

    /// Units the serving of a custom food can be measured in.
    pub async fn custom_food_units(&self) -> Result<Vec<String>> {
        let answer = self.get_foods(UNITS_PATH).await?;
        let units = parse_units(&answer);
        if units.is_empty() {
            warn!("Units of the custom foods not understood: {answer}");
            return Ok(DEFAULT_UNITS.map(str::to_string).into());
        }
        Ok(units)
    }

    /// Creates `food`, or changes it if it has an id. Returns it as a food to log, `None` if Connect
    /// doesn't tell it. Not retried: an attempt without an answer may have been applied, and it would
    /// be created twice.
    pub async fn save_custom_food(&self, food: &CustomFoodValues) -> Result<Option<Food>> {
        const ERROR: &str = "Error saving a custom food";
        let body = match &food.id {
            None => new_custom_food(food, &self.food_locale().await?),
            Some(id) => {
                // Sent whole, with what the app doesn't show
                let path = format!("{CUSTOM_FOODS_PATH}?customFoodUuid={}", encode(id));
                let answer = self.get_foods(&path).await?;
                find_food(&answer, id)
                    .and_then(|stored| changed_custom_food(stored, food))
                    .ok_or_else(|| {
                        foods_error(ERROR)(GarminError::invalid_response("Unknown food"))
                    })?
            }
        };
        let answer: Option<Value> = self
            .api_client()
            .await?
            .change_json(Method::PUT, CUSTOM_FOODS_PATH, &body)
            .await
            .map_err(foods_error(ERROR))?;
        Ok(answer.and_then(|a| Some(parse_custom_food(&a)?.food)))
    }

    /// Deletes the custom food `id`.
    pub async fn delete_custom_food(&self, id: &str) -> Result<()> {
        self.api_client()
            .await?
            .delete(&format!("{CUSTOM_FOODS_PATH}/{}", encode(id)))
            .await
            .map_err(foods_error("Error deleting a custom food"))
    }
}

/// Position of the serving shown of a food, the first one it can be logged with.
fn shown_serving(contents: &Value) -> Option<usize> {
    contents
        .as_array()?
        .iter()
        .position(|c| c["servingId"].is_string())
}

/// `None` without an id or a serving to log it with.
pub fn parse_custom_food(item: &Value) -> Option<CustomFood> {
    let contents = &item["nutritionContents"];
    let content = &contents[shown_serving(contents)?];
    let mut food = parse_food(item)?;
    if food.source.is_empty() {
        food.source = SOURCE.into();
    }
    Some(CustomFood {
        food,
        other: serde_json::from_value(content.clone()).unwrap_or_default(),
    })
}

/// The food `id` in `answer`, wherever it is.
fn find_food<'a>(answer: &'a Value, id: &str) -> Option<&'a Value> {
    if answer["foodMetaData"]["foodId"] == *id {
        return Some(answer);
    }
    match answer {
        Value::Array(items) => items.iter().find_map(|v| find_food(v, id)),
        Value::Object(fields) => fields.values().find_map(|v| find_food(v, id)),
        _ => None,
    }
}

/// The names of the units, in a list of texts or of objects with one, wherever it is.
pub fn parse_units(answer: &Value) -> Vec<String> {
    fn collect(value: &Value, units: &mut Vec<String>) {
        match value {
            Value::Array(items) => {
                for item in items {
                    let name = match item {
                        Value::Object(fields) => ["servingUnit", "unit", "name", "key"]
                            .iter()
                            .find_map(|key| fields.get(*key)?.as_str())
                            .or_else(|| fields.values().find_map(Value::as_str)),
                        item => item.as_str(),
                    };
                    match name.map(str::to_string) {
                        Some(name) if !units.contains(&name) => units.push(name),
                        Some(_) => {}
                        None => collect(item, units),
                    }
                }
            }
            Value::Object(fields) => fields.values().for_each(|v| collect(v, units)),
            _ => {}
        }
    }
    let mut units = Vec::new();
    collect(answer, &mut units);
    units
}

fn food_type(food: &CustomFoodValues) -> &'static str {
    if food.brand.is_some() {
        "BRAND"
    } else {
        "GENERIC"
    }
}

/// Leaves in `content`, a serving, that of `food`. What `food` lacks is null if it was there.
fn set_serving(content: &mut Map<String, Value>, food: &CustomFoodValues) {
    content.insert("servingUnit".into(), json!(food.unit));
    content.insert("numberOfUnits".into(), json!(food.units));
    // Named as in Connect
    for nutrients in [json!(food.nutrients), json!(food.other)] {
        let Value::Object(nutrients) = nutrients else {
            continue;
        };
        for (key, value) in nutrients {
            if !value.is_null() || content.get(&key).is_some_and(Value::is_number) {
                content.insert(key, value);
            }
        }
    }
}

/// What to send to create `food`.
pub(crate) fn new_custom_food(food: &CustomFoodValues, locale: &FoodLocale) -> Value {
    let mut meta = json!({
        "foodName": food.name,
        "foodType": food_type(food),
        "regionCode": locale.region,
        "languageCode": locale.language,
    });
    if let Some(brand) = &food.brand {
        meta["brandName"] = json!(brand);
    }
    let mut serving = Map::new();
    set_serving(&mut serving, food);
    json!({ "foodMetaData": meta, "nutritionContents": [serving] })
}

/// What to send to leave the food `stored`, as Connect tells it, as `food`: only the serving shown
/// changes. `None` if `stored` isn't understood.
pub(crate) fn changed_custom_food(stored: &Value, food: &CustomFoodValues) -> Option<Value> {
    let shown = shown_serving(&stored["nutritionContents"])?;
    let mut changed = stored.clone();
    let meta = changed["foodMetaData"].as_object_mut()?;
    // Without its id, another one would be created
    meta.insert("foodId".into(), json!(food.id.as_ref()?));
    meta.insert("foodName".into(), json!(food.name));
    meta.insert("brandName".into(), json!(food.brand));
    meta.insert("foodType".into(), json!(food_type(food)));
    set_serving(changed["nutritionContents"][shown].as_object_mut()?, food);
    Some(changed)
}
