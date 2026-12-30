use serde_json::{Value, json};

use crate::garmin::connect::{
    FoodLocale,
    nutrition::recipes::{changed_recipe, new_recipe, parse_recipe, parse_summary},
};

fn locale() -> FoodLocale {
    FoodLocale {
        region: Some("ES".into()),
        language: Some("es".into()),
    }
}

fn ingredient(id: &str, serving: &str) -> Value {
    json!({
        "foodMetaData": {"foodId": id, "foodName": "Avena", "source": "FATSECRET", "regionCode": "PT"},
        "selectedNutritionContent":
            {"servingId": serving, "servingUnit": "g", "numberOfUnits": 100, "calories": 370},
        "nutritionContents": [{"servingId": "other", "servingUnit": "taza", "numberOfUnits": 1}],
        "servingQty": 2.0
    })
}

fn stored() -> Value {
    let mut removed = ingredient("9", "9");
    removed["isInactive"] = json!(true);
    json!({
        "recipeId": 28490,
        "foodId": "r1",
        "recipeName": "Tortitas",
        "yield": 4.0,
        "notes": "Sin sal",
        "regionCode": "PT",
        "foodMetaData": {"foodId": "r1", "brandName": "Casa"},
        "nutritionContent": {"servingId": "x", "servingUnit": "SERVING", "calories": 185},
        "ingredients": [ingredient("1", "a"), ingredient("2", "b"), removed]
    })
}

#[test]
fn reads_a_recipe_without_the_ingredients_taken_out() {
    let recipe = parse_recipe(&stored()).unwrap();
    assert_eq!(recipe.id.as_deref(), Some("r1"));
    assert_eq!((recipe.name.as_str(), recipe.servings), ("Tortitas", 4.0));
    let ingredients: Vec<_> = recipe
        .ingredients
        .iter()
        .map(|i| {
            (
                i.food.id.as_str(),
                i.serving.as_str(),
                i.food.servings.len(),
            )
        })
        .collect();
    assert_eq!(ingredients, [("1", "a", 2), ("2", "b", 2)]);

    // It would be lost on saving the recipe
    let mut unknown = stored();
    unknown["ingredients"][0]["foodMetaData"] = Value::Null;
    assert!(parse_recipe(&unknown).is_none());
    assert!(parse_recipe(&Value::Null).is_none());
}

#[test]
fn lists_the_recipes_as_foods_to_log_if_their_content_is_known() {
    let food = parse_summary(&stored()).unwrap().food.unwrap();
    assert_eq!(
        (food.id.as_str(), food.name.as_str(), food.source.as_str()),
        ("r1", "Tortitas", "GARMIN")
    );
    assert_eq!(food.servings[0].nutrients.calories, Some(185.0));

    let plain = parse_summary(&json!({"foodId": "r2", "recipeName": "Crema"})).unwrap();
    assert_eq!((plain.name.as_str(), plain.food), ("Crema", None));
    assert!(parse_summary(&json!({"recipeName": "Crema"})).is_none());
}

#[test]
fn changes_a_recipe_keeping_what_is_not_shown() {
    let mut recipe = parse_recipe(&stored()).unwrap();
    recipe.name = "Crepes".into();
    recipe.notes = None;
    recipe.ingredients.remove(1);
    recipe.ingredients[0].quantity = 3.0;
    let sent =
        serde_json::to_value(changed_recipe(&stored(), &recipe, &locale()).unwrap()).unwrap();
    let item = |id: &str, serving: &str, quantity: f64, delete: bool| {
        json!({
            "foodId": id, "servingId": serving, "servingQty": quantity, "foodSource": "FATSECRET",
            "regionCode": "PT", "languageCode": "es", "deleteIngredient": delete
        })
    };
    assert_eq!(
        sent,
        json!({
            "recipeId": 28490,
            "foodId": "r1",
            "recipeName": "Crepes",
            "yield": 4.0,
            "servingUnit": "SERVING",
            "brandName": "Casa",
            "notes": null,
            "regionCode": "PT",
            "languageCode": "es",
            "ingredients": [item("1", "a", 3.0, false), item("2", "b", 2.0, true)]
        })
    );
}

#[test]
fn creates_a_recipe_with_each_ingredient_once() {
    let mut recipe = parse_recipe(&stored()).unwrap();
    recipe.id = None;
    recipe.notes = None;
    recipe.ingredients[1] = recipe.ingredients[0].clone();
    let sent = serde_json::to_value(new_recipe(&recipe, &locale())).unwrap();
    for key in ["recipeId", "foodId", "brandName", "notes"] {
        assert!(sent.get(key).is_none(), "{key}");
    }
    assert_eq!(sent["regionCode"], "ES");
    let ingredients = sent["ingredients"].as_array().unwrap();
    assert_eq!(ingredients.len(), 1);
    assert_eq!(ingredients[0]["servingQty"], 4.0);
}
