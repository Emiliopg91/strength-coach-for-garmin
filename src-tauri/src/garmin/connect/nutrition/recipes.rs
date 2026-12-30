//! The recipes the user has in Connect. Their answers aren't documented, so they are read leniently, but
//! for the ingredients: a recipe is saved whole, and one not understood would be lost.

use futures_util::{StreamExt, stream};
use reqwest::Method;
use serde_json::{Value, json};

use super::foods::{encode, foods_error, parse_food};
use crate::{
    dto::foods::{Food, Recipe, RecipeIngredient, RecipeSummary},
    garmin::connect::{
        ConnectClient, FoodLocale,
        client::{GarminError, RecipeIngredientItem, RecipeRequest},
        errors::Result,
    },
};

const RECIPES_PATH: &str = "/nutrition-service/recipes";
/// The most Connect allows.
const RECIPES_PER_PAGE: usize = 20;
/// Unit of the servings of a recipe, as the web of Connect creates them.
const SERVING_UNIT: &str = "SERVING";
/// Recipes, or meals of the user, asked at a time.
pub(super) const PARALLEL_REQUESTS: usize = 4;

/// Of the recipe with the food id `id`.
fn recipe_path(id: &str) -> String {
    format!("{RECIPES_PATH}/{}", encode(id))
}

impl ConnectClient {
    /// The recipes of the user, by name.
    pub async fn recipes(&self) -> Result<Vec<RecipeSummary>> {
        let items = self
            .get_all_foods(&format!("{RECIPES_PATH}?"), "recipes", RECIPES_PER_PAGE)
            .await?;
        let mut recipes: Vec<RecipeSummary> = stream::iter(items.iter().filter_map(parse_summary))
            .map(async |mut recipe| {
                // The list may not tell what they have
                if recipe.food.is_none()
                    && let Ok(whole) = self.recipe_answer(&recipe.id).await
                {
                    recipe.food = recipe_food(&whole);
                }
                recipe
            })
            .buffered(PARALLEL_REQUESTS)
            .collect()
            .await;
        recipes.sort_by_key(|r| r.name.to_lowercase());
        Ok(recipes)
    }

    /// The recipe `id`, with its ingredients.
    pub async fn recipe(&self, id: &str) -> Result<Recipe> {
        let answer = self.recipe_answer(id).await?;
        parse_recipe(&answer).ok_or_else(|| {
            foods_error("Error reading a recipe")(GarminError::invalid_response("Unknown recipe"))
        })
    }

    async fn recipe_answer(&self, id: &str) -> Result<Value> {
        self.get_foods(&format!("{}?includeInactive=true", recipe_path(id)))
            .await
    }

    /// Creates `recipe`, or changes it if it has an id. Not retried: an attempt without an answer may
    /// have been applied, and it would be created twice.
    pub async fn save_recipe(&self, recipe: &Recipe) -> Result<()> {
        const ERROR: &str = "Error saving a recipe";
        let locale = self.food_locale().await?;
        let (method, path, body) = match &recipe.id {
            None => (
                Method::POST,
                RECIPES_PATH.to_string(),
                new_recipe(recipe, &locale),
            ),
            Some(id) => {
                // Sent whole, with what the app doesn't show and the ingredients to take out
                let stored = self.recipe_answer(id).await?;
                let body = changed_recipe(&stored, recipe, &locale).ok_or_else(|| {
                    foods_error(ERROR)(GarminError::invalid_response("Unknown recipe"))
                })?;
                (Method::PATCH, recipe_path(id), body)
            }
        };
        self.api_client()
            .await?
            .change_json::<_, Value>(method, &path, &body)
            .await
            .map_err(foods_error(ERROR))?;
        Ok(())
    }

    /// Deletes the recipe `id`.
    pub async fn delete_recipe(&self, id: &str) -> Result<()> {
        self.api_client()
            .await?
            .delete(&recipe_path(id))
            .await
            .map_err(foods_error("Error deleting a recipe"))
    }
}

/// The first of `values` that isn't null.
fn first<'a>(values: impl IntoIterator<Item = &'a Value>) -> &'a Value {
    values
        .into_iter()
        .find(|v| !v.is_null())
        .unwrap_or(&Value::Null)
}

/// `value`, a recipe or an ingredient, with the data that identifies its food where the rest of foods have it.
fn with_food_data(value: &Value, name: &Value, source: &Value) -> Option<Value> {
    let mut value = value.as_object()?.clone();
    let meta = value.get("foodMetaData").cloned().unwrap_or_default();
    let field = |key: &str| value.get(key).cloned().unwrap_or_default();
    let data = json!({
        "foodId": first([&field("foodId"), &meta["foodId"]]),
        "foodName": first([name, &meta["foodName"], &json!("")]),
        "brandName": first([&field("brandName"), &meta["brandName"]]),
        "source": first([&field("foodSource"), &meta["source"], source]),
        "regionCode": first([&field("regionCode"), &meta["regionCode"]]),
        "languageCode": first([&field("languageCode"), &meta["languageCode"]]),
    });
    value.insert("foodMetaData".into(), data);
    Some(Value::Object(value))
}

/// The recipe as a food to log, `None` if `recipe` doesn't tell what a serving has.
fn recipe_food(recipe: &Value) -> Option<Food> {
    parse_food(&with_food_data(
        recipe,
        &recipe["recipeName"],
        &json!("GARMIN"),
    )?)
}

fn recipe_id(recipe: &Value) -> Option<String> {
    first([&recipe["foodId"], &recipe["foodMetaData"]["foodId"]])
        .as_str()
        .map(str::to_string)
}

fn recipe_name(recipe: &Value) -> String {
    first([&recipe["recipeName"], &recipe["foodMetaData"]["foodName"]])
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// A recipe of the list, `None` without an id to ask for it.
pub fn parse_summary(recipe: &Value) -> Option<RecipeSummary> {
    Some(RecipeSummary {
        id: recipe_id(recipe)?,
        name: recipe_name(recipe),
        food: recipe_food(recipe),
    })
}

/// The recipe Connect answers, `None` if it isn't one or has an ingredient that isn't understood.
pub fn parse_recipe(answer: &Value) -> Option<Recipe> {
    Some(Recipe {
        id: Some(recipe_id(answer)?),
        name: recipe_name(answer),
        servings: answer["yield"].as_f64().filter(|s| *s > 0.0).unwrap_or(1.0),
        notes: answer["notes"].as_str().map(str::to_string),
        ingredients: parse_ingredients(answer)?,
    })
}

/// The ingredients of the recipe, without those taken out of it, which Connect still tells.
fn parse_ingredients(recipe: &Value) -> Option<Vec<RecipeIngredient>> {
    let is = |ingredient: &Value, flag: &str| ingredient[flag].as_bool().unwrap_or(false);
    recipe["ingredients"]
        .as_array()?
        .iter()
        .filter(|i| !is(i, "isInactive") && !is(i, "deleteIngredient"))
        .map(parse_ingredient)
        .collect()
}

/// A food of a recipe, or of a meal of the user.
pub(super) fn parse_ingredient(value: &Value) -> Option<RecipeIngredient> {
    let selected = first([
        &value["selectedNutritionContent"],
        &value["nutritionContent"],
        // Nothing to choose from
        match value["nutritionContents"].as_array().map(Vec::as_slice) {
            Some([only]) => only,
            _ => &Value::Null,
        },
    ]);
    let chosen = first([&value["servingId"], &selected["servingId"]]).as_str()?;
    let mut whole = with_food_data(value, &Value::Null, &Value::Null)?;
    // The serving chosen is one to choose from too
    let mut contents = value["nutritionContents"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if !contents.iter().any(|c| c["servingId"] == *chosen) {
        contents.push(selected.clone());
    }
    whole["nutritionContents"] = Value::Array(contents);
    let food = parse_food(&whole)?;
    food.servings
        .iter()
        .any(|s| s.id == chosen)
        .then(|| RecipeIngredient {
            serving: chosen.to_string(),
            quantity: value["servingQty"].as_f64().unwrap_or(1.0),
            food,
        })
}

/// `ingredients` with each food once per serving, as Connect rejects it twice in a recipe.
pub(super) fn merge_ingredients(ingredients: &[RecipeIngredient]) -> Vec<RecipeIngredient> {
    let mut merged: Vec<RecipeIngredient> = Vec::new();
    for ingredient in ingredients {
        match merged
            .iter_mut()
            .find(|i| i.food.id == ingredient.food.id && i.serving == ingredient.serving)
        {
            Some(known) => known.quantity += ingredient.quantity,
            None => merged.push(ingredient.clone()),
        }
    }
    merged
}

/// The ingredients to send.
fn ingredient_items(
    ingredients: &[RecipeIngredient],
    locale: &FoodLocale,
) -> Vec<RecipeIngredientItem> {
    merge_ingredients(ingredients)
        .into_iter()
        .map(
            |RecipeIngredient {
                 food,
                 serving,
                 quantity,
             }| RecipeIngredientItem {
                food_id: food.id,
                serving_id: serving,
                serving_qty: quantity,
                food_source: food.source,
                region_code: food.region.or(locale.region.clone()),
                language_code: food.language.or(locale.language.clone()),
                delete_ingredient: false,
            },
        )
        .collect()
}

/// What to send to create `recipe`.
pub(crate) fn new_recipe(recipe: &Recipe, locale: &FoodLocale) -> RecipeRequest {
    RecipeRequest {
        recipe_id: None,
        food_id: None,
        recipe_name: recipe.name.clone(),
        servings: recipe.servings,
        serving_unit: SERVING_UNIT.into(),
        brand_name: None,
        notes: recipe.notes.clone().map(Value::String),
        region_code: locale.region.clone(),
        language_code: locale.language.clone(),
        ingredients: ingredient_items(&recipe.ingredients, locale),
    }
}

/// What to send to leave the recipe `stored`, as Connect tells it, as `recipe`: the ingredients it no
/// longer has are marked to be deleted. `None` if `stored` isn't understood.
pub(crate) fn changed_recipe(
    stored: &Value,
    recipe: &Recipe,
    locale: &FoodLocale,
) -> Option<RecipeRequest> {
    let meta = &stored["foodMetaData"];
    let text = |value: &Value| value.as_str().map(str::to_string);
    let mut ingredients = ingredient_items(&recipe.ingredients, locale);
    for old in ingredient_items(&parse_ingredients(stored)?, locale) {
        if !ingredients
            .iter()
            .any(|i| i.food_id == old.food_id && i.serving_id == old.serving_id)
        {
            ingredients.push(RecipeIngredientItem {
                delete_ingredient: true,
                ..old
            });
        }
    }
    Some(RecipeRequest {
        recipe_id: Some(stored["recipeId"].clone()).filter(|id| !id.is_null()),
        food_id: Some(recipe_id(stored)?),
        serving_unit: text(first([
            &stored["servingUnit"],
            &stored["nutritionContent"]["servingUnit"],
        ]))
        .unwrap_or_else(|| SERVING_UNIT.into()),
        // Null if it was removed, whatever the food data says
        brand_name: Some(
            stored
                .get("brandName")
                .unwrap_or(&meta["brandName"])
                .clone(),
        ),
        notes: Some(recipe.notes.clone().map_or(Value::Null, Value::String)),
        region_code: text(first([&stored["regionCode"], &meta["regionCode"]]))
            .or(locale.region.clone()),
        language_code: text(first([&stored["languageCode"], &meta["languageCode"]]))
            .or(locale.language.clone()),
        recipe_name: recipe.name.clone(),
        servings: recipe.servings,
        ingredients,
    })
}
