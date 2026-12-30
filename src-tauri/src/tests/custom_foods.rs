use serde_json::{Value, json};

use crate::{
    dto::foods::{CustomFoodValues, FoodNutrients, OtherNutrients},
    garmin::connect::{
        FoodLocale,
        nutrition::custom_foods::{
            changed_custom_food, new_custom_food, parse_custom_food, parse_units,
        },
    },
    logic::garmin::check_custom_food,
};

fn values() -> CustomFoodValues {
    CustomFoodValues {
        id: None,
        name: "Granola".into(),
        brand: None,
        unit: "g".into(),
        units: 100.0,
        nutrients: FoodNutrients {
            calories: Some(450.0),
            protein: Some(10.5),
            carbs: None,
            fat: None,
        },
        other: OtherNutrients {
            fiber: Some(7.0),
            ..Default::default()
        },
    }
}

fn stored() -> Value {
    json!({
        "foodMetaData": {
            "foodId": "abc", "foodName": "Muesli", "brandName": "Casa", "foodType": "BRAND",
            "regionCode": "PT", "imageUrl": "photo"
        },
        "nutritionContents": [
            {
                "servingId": "s1", "servingUnit": "g", "numberOfUnits": 50, "calories": 200, "fat": 5,
                "vitaminC": 3, "carbs": null, "unknown": 1
            },
            {"servingId": "s2", "servingUnit": "taza", "numberOfUnits": 1, "calories": 400}
        ],
        "createdBy": "user"
    })
}

#[test]
fn reads_a_custom_food() {
    let custom = parse_custom_food(&stored()).unwrap();
    assert_eq!(custom.food.id, "abc");
    // To log it
    assert_eq!(custom.food.source, "GARMIN");
    assert_eq!(custom.food.servings.len(), 2);
    assert_eq!(custom.food.servings[0].nutrients.calories, Some(200.0));
    assert_eq!(custom.other.vitamin_c, Some(3.0));
    assert_eq!(custom.other.fiber, None);

    let mut without_servings = stored();
    without_servings["nutritionContents"] = json!([]);
    assert!(parse_custom_food(&without_servings).is_none());
    assert!(parse_custom_food(&Value::Null).is_none());
}

#[test]
fn creates_a_custom_food_with_only_what_is_known() {
    let locale = FoodLocale {
        region: Some("ES".into()),
        language: Some("es".into()),
    };
    assert_eq!(
        new_custom_food(&values(), &locale),
        json!({
            "foodMetaData": {
                "foodName": "Granola", "foodType": "GENERIC", "regionCode": "ES", "languageCode": "es"
            },
            "nutritionContents": [{
                "servingUnit": "g", "numberOfUnits": 100.0, "calories": 450.0, "protein": 10.5, "fiber": 7.0
            }]
        })
    );
}

#[test]
fn changes_a_custom_food_keeping_what_is_not_shown() {
    let food = CustomFoodValues {
        id: Some("abc".into()),
        ..values()
    };
    let mut expected = stored();
    expected["foodMetaData"]["foodName"] = json!("Granola");
    expected["foodMetaData"]["brandName"] = Value::Null;
    expected["foodMetaData"]["foodType"] = json!("GENERIC");
    expected["nutritionContents"][0] = json!({
        "servingId": "s1", "servingUnit": "g", "numberOfUnits": 100.0, "calories": 450.0, "protein": 10.5,
        // Emptied
        "fat": null, "vitaminC": null,
        "carbs": null, "fiber": 7.0, "unknown": 1
    });
    assert_eq!(changed_custom_food(&stored(), &food), Some(expected));

    // Without its id, another one would be created
    assert_eq!(changed_custom_food(&stored(), &values()), None);
    assert_eq!(changed_custom_food(&Value::Null, &food), None);
}

#[test]
fn reads_the_units_however_they_are_listed() {
    let units = ["g", "ml"];
    assert_eq!(parse_units(&json!(["g", "ml", "g"])), units);
    assert_eq!(parse_units(&json!({"servingUnits": ["g", "ml"]})), units);
    assert_eq!(
        parse_units(&json!([{"id": 1, "name": "g"}, {"id": 2, "name": "ml"}])),
        units
    );
    assert!(parse_units(&Value::Null).is_empty());
}

#[test]
fn checks_a_custom_food_before_sending_it() {
    let checked = check_custom_food(CustomFoodValues {
        name: " Granola ".into(),
        brand: Some("  ".into()),
        ..values()
    });
    assert_eq!(checked, Ok(values()));

    // As water has
    let mut empty = values();
    empty.nutrients.calories = Some(0.0);
    assert!(check_custom_food(empty).is_ok());

    let invalid: [fn(&mut CustomFoodValues); 6] = [
        |f| f.name = " ".into(),
        |f| f.name = "a".repeat(101),
        |f| f.units = 0.0,
        |f| f.nutrients.calories = None,
        |f| f.nutrients.fat = Some(-1.0),
        |f| f.other.sodium = Some(f64::NAN),
    ];
    for (i, change) in invalid.iter().enumerate() {
        let mut food = values();
        change(&mut food);
        assert!(check_custom_food(food).is_err(), "{i}");
    }
}
