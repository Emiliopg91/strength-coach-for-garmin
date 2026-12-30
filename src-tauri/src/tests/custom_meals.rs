use serde_json::{Value, json};

use crate::{
    garmin::connect::{
        FoodLocale,
        nutrition::{
            custom_meals::{
                changed_custom_meal, new_custom_meal, parse_custom_meal, parse_meal_summary,
            },
            foods::{parse_favorite_meals, parse_favorites},
        },
    },
    logic::garmin::check_custom_meal,
};

fn locale() -> FoodLocale {
    FoodLocale {
        region: Some("ES".into()),
        language: Some("es".into()),
    }
}

fn stored() -> Value {
    json!({
        "customMealId": 303246,
        "name": "Desayuno",
        "imageUrl": "photo",
        "foods": [
            {
                "foodMetaData": {"foodId": "5388", "foodName": "Avena", "source": "FATSECRET", "regionCode": "PT"},
                "selectedNutritionContent": {"servingId": "9", "servingUnit": "g", "numberOfUnits": 100},
                "nutritionContents": [{"servingId": "8", "servingUnit": "taza"}],
                "servingQty": 0.5
            },
            {
                "foodMetaData": {"foodId": "abc", "foodName": "Granola", "source": "GARMIN"},
                "nutritionContents": [{"servingId": "s1", "servingUnit": "g", "calories": 200}]
            }
        ]
    })
}

fn sent_food(id: &str, source: &str, region: &str, serving: &str, quantity: f64) -> Value {
    json!({
        "foodMetaData":
            {"foodId": id, "source": source, "regionCode": region, "languageCode": "es"},
        "nutritionContent": {"servingId": serving},
        "servingQty": quantity
    })
}

#[test]
fn reads_a_custom_meal() {
    let meal = parse_custom_meal(&stored()).unwrap();
    assert_eq!((meal.id, meal.name.as_str()), (Some(303246), "Desayuno"));
    let foods: Vec<_> = meal
        .foods
        .iter()
        .map(|f| (f.food.id.as_str(), f.serving.as_str(), f.quantity))
        .collect();
    // The only serving is the one chosen
    assert_eq!(foods, [("5388", "9", 0.5), ("abc", "s1", 1.0)]);
}

#[test]
fn a_meal_with_a_food_not_understood_is_listed_but_not_opened() {
    let without = |change: fn(&mut Value)| {
        let mut meal = stored();
        change(&mut meal["foods"][1]);
        meal
    };
    for meal in [
        without(|f| f["foodMetaData"] = Value::Null),
        // It couldn't be logged
        without(|f| f["foodMetaData"]["source"] = Value::Null),
        // Not known which one
        without(|f| f["nutritionContents"] = json!([{"servingId": "a"}, {"servingId": "b"}])),
    ] {
        assert_eq!(parse_custom_meal(&meal), None);
        let summary = parse_meal_summary(&meal).unwrap();
        assert_eq!((summary.id, summary.foods), (303246, None));
        // It would be lost
        let edited = parse_custom_meal(&stored()).unwrap();
        assert_eq!(changed_custom_meal(&meal, &edited, &locale()), None);
    }
    assert_eq!(parse_meal_summary(&json!({"name": "Cena"})), None);
}

#[test]
fn creates_a_custom_meal_with_each_food_once() {
    let mut meal = parse_custom_meal(&stored()).unwrap();
    meal.foods.push(meal.foods[0].clone());
    assert_eq!(
        new_custom_meal(&meal, &locale()),
        json!({
            "name": "Desayuno",
            "foods": [
                sent_food("5388", "FATSECRET", "PT", "9", 1.0),
                sent_food("abc", "GARMIN", "ES", "s1", 1.0)
            ]
        })
    );
}

#[test]
fn changes_a_custom_meal_keeping_what_is_not_shown() {
    let mut meal = parse_custom_meal(&stored()).unwrap();
    meal.name = "Brunch".into();
    meal.foods.remove(0);
    assert_eq!(
        changed_custom_meal(&stored(), &meal, &locale()),
        Some(json!({
            "customMealId": 303246,
            "name": "Brunch",
            "imageUrl": "photo",
            "foods": [sent_food("abc", "GARMIN", "ES", "s1", 1.0)]
        }))
    );
}

#[test]
fn checks_a_custom_meal_before_sending_it() {
    let mut meal = parse_custom_meal(&stored()).unwrap();
    meal.name = " Desayuno ".into();
    assert_eq!(check_custom_meal(meal.clone()).unwrap().name, "Desayuno");

    let mut unnamed = meal.clone();
    unnamed.name = " ".into();
    assert!(check_custom_meal(unnamed).is_err());
    let mut nothing = meal.clone();
    nothing.foods[0].quantity = 0.0;
    assert!(check_custom_meal(nothing).is_err());
    meal.foods.clear();
    assert!(check_custom_meal(meal).is_err());
}

#[test]
fn tells_apart_the_favorite_meals_and_foods() {
    let favorites = [
        stored(),
        json!({"isFavorite": true, "customMeal": stored()}),
        json!({"customMealId": 7}),
        json!({
            "customMealId": null,
            "foodMetaData": {"foodId": "66", "foodName": "Pechuga", "source": "FATSECRET"},
            "nutritionContents": [{"servingId": "64", "servingUnit": "g"}]
        }),
    ];
    let meals = parse_favorite_meals(&favorites);
    let found: Vec<_> = meals
        .iter()
        .map(|m| (m.id, m.name.as_str(), m.foods.as_ref().map(Vec::len)))
        .collect();
    // What the last one lacks is asked for
    assert_eq!(
        found,
        [
            (303246, "Desayuno", Some(2)),
            (303246, "Desayuno", Some(2)),
            (7, "", None)
        ]
    );
    // Without the foods of the meals
    let foods: Vec<_> = parse_favorites(&favorites)
        .into_iter()
        .map(|f| f.id)
        .collect();
    assert_eq!(foods, ["66"]);
}
