use chrono::NaiveDate;
use rusqlite_orm::{database::DatabasePool, rusqlite::Connection};

use crate::{
    dao::body::{health::Health, nutrition::Nutrition},
    dto::{
        body::NutritionItem,
        foods::{FoodDay, FoodNutrients, FoodPortion},
    },
    garmin::connect::{
        client::{DailySummaries, NutritionLog, QuickAddItem},
        nutrition::{
            DownloadedNutrition,
            foods::{
                barcode, copy_request, food_day, is_log_after, is_log_after_quick_add, meal_time,
                parse_favorites, parse_foods, parse_suggestions, set_last_portions, updated_item,
            },
            merge_nutrition,
        },
    },
    logic::garmin::{
        check_quick_add,
        helpers::connect::{foods::store_logged_totals, nutrition::store_nutrition},
    },
    tests::common::test_db,
    utils::time::date_midnight,
};

fn midnight(date: &str) -> u32 {
    date_midnight(NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap()).unwrap()
}

// Trimmed answers of Connect
const SUMMARIES: &str = r#"{"data":[{"calendarDate":"2026-12-21",
    "calories":{"burnedResting":2099,"burnedActive":615,"burnedTotal":2714,"consumedValue":2522}},
    {"calendarDate":"2026-12-22"}]}"#;

fn merged(log: &str) -> Vec<DownloadedNutrition> {
    let summaries: DailySummaries = serde_json::from_str(SUMMARIES).unwrap();
    let log: NutritionLog = serde_json::from_str(log).unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    merge_nutrition(&summaries.data, &[log], today)
}

#[test]
fn the_food_log_prevails_over_the_summary() {
    let from_summary = Nutrition {
        date: midnight("2026-12-21"),
        calories_consumed: Some(2522),
        calories_active: Some(615),
        calories_total: Some(2714),
        pending: Some(false),
        ..Default::default()
    };
    let with_log = |day| DownloadedNutrition {
        day,
        food_log: true,
    };

    assert_eq!(
        merged(
            r#"{"mealDate":"2026-12-21","dailyNutritionContent":{"calories":2848,"carbs":261,"fat":78,"protein":103}}"#
        ),
        vec![
            with_log(Nutrition {
                calories_consumed: Some(2848),
                logged_protein: Some(103),
                logged_carbs: Some(261),
                logged_fat: Some(78),
                ..from_summary.clone()
            }),
            // Today
            DownloadedNutrition {
                day: Nutrition {
                    date: midnight("2026-12-22"),
                    pending: Some(true),
                    ..Default::default()
                },
                food_log: false,
            },
        ]
    );
    // Nothing logged
    for log in [
        r#"{"mealDate":"2026-12-21"}"#,
        r#"{"mealDate":"2026-12-21","dailyNutritionContent":null}"#,
    ] {
        assert_eq!(merged(log)[0], with_log(from_summary.clone()));
    }
    // From MyFitnessPal, without macros
    assert_eq!(
        merged(r#"{"mealDate":"2026-12-21","dailyNutritionContent":{"calories":3086}}"#)[0],
        with_log(Nutrition {
            calories_consumed: Some(3086),
            ..from_summary.clone()
        })
    );
    // No answer
    assert_eq!(
        merged("{}")[0],
        DownloadedNutrition {
            day: from_summary,
            food_log: false
        }
    );
}

/// A day as downloaded, with the calories and macros of its food log.
fn logged(date: &str) -> Nutrition {
    Nutrition {
        date: midnight(date),
        logged_protein: Some(103),
        logged_carbs: Some(261),
        logged_fat: Some(78),
        calories_consumed: Some(2848),
        calories_total: Some(2714),
        pending: Some(false),
        ..Default::default()
    }
}

async fn download(db: &DatabasePool, day: Nutrition, food_log: bool) {
    store_nutrition(db, Ok(vec![DownloadedNutrition { day, food_log }]))
        .await
        .unwrap();
}

async fn enter(db: &DatabasePool, date: &str, [protein, carbs, fat]: [Option<u16>; 3]) {
    let date = midnight(date);
    db.run_in_transaction(async move |tx| {
        Ok(Nutrition::set_macros(tx, date, protein, carbs, fat).await?)
    })
    .await
    .unwrap();
}

async fn stored(db: &DatabasePool) -> Vec<Nutrition> {
    db.run_in_connection(async |conn| Ok(Nutrition::get_by_range(conn, None).await?))
        .await
        .unwrap()
}

#[tokio::test]
async fn the_macros_entered_prevail_over_those_of_connect_until_removed() {
    let db = test_db().await;
    let day = logged("2026-12-20");
    download(&db, day.clone(), true).await;
    assert_eq!(day.macros(), [Some(103), Some(261), Some(78)]);
    assert_eq!(day.calories_eaten(), Some(2848));

    enter(&db, "2026-12-20", [Some(160), Some(200), Some(70)]).await;
    // Kept by the next download
    download(&db, day.clone(), true).await;
    let entered = stored(&db).await.remove(0);
    assert_eq!(entered.macros(), [Some(160), Some(200), Some(70)]);
    // Those of the macros
    assert_eq!(entered.calories_eaten(), Some(2070));
    assert!(NutritionItem::from(&entered).macros_entered);

    // Not given all of them, the calories are those of Connect
    enter(&db, "2026-12-20", [Some(160), None, None]).await;
    let partial = stored(&db).await.remove(0);
    assert_eq!(partial.macros(), [Some(160), None, None]);
    assert_eq!(partial.calories_eaten(), Some(2848));

    enter(&db, "2026-12-20", [None; 3]).await;
    assert_eq!(stored(&db).await, vec![day]);
}

#[tokio::test]
async fn the_days_entered_are_not_taken_for_downloaded() {
    let db = test_db().await;
    let resume = async || {
        db.run_in_connection(async |conn| {
            Ok((
                Nutrition::oldest_pending(conn).await?,
                Nutrition::last_downloaded(conn).await?,
            ))
        })
        .await
        .unwrap()
    };
    enter(&db, "2026-12-21", [Some(100), Some(100), Some(0)]).await;
    assert_eq!(resume().await, (None, None));

    let pending = Nutrition {
        pending: Some(true),
        ..logged("2026-12-20")
    };
    download(&db, pending, true).await;
    let day = Some(midnight("2026-12-20"));
    assert_eq!(resume().await, (day, day));

    // Without anything left, it's gone
    enter(&db, "2026-12-21", [None; 3]).await;
    assert_eq!(stored(&db).await.len(), 1);
}

#[tokio::test]
async fn keeps_the_food_logged_only_while_its_log_is_not_downloaded() {
    let db = test_db().await;
    let day = logged("2026-12-20");
    let without_food = Nutrition {
        logged_protein: None,
        logged_carbs: None,
        logged_fat: None,
        calories_consumed: Some(668),
        ..day.clone()
    };
    download(&db, day.clone(), true).await;
    download(&db, without_food.clone(), false).await;
    assert_eq!(stored(&db).await, vec![day]);

    // Deleted in Connect
    download(&db, without_food.clone(), true).await;
    assert_eq!(stored(&db).await, vec![without_food]);
}

#[tokio::test]
async fn is_downloaded_apart_from_the_health_metrics() {
    let db = test_db().await;
    download(&db, logged("2026-12-20"), true).await;
    let last = db
        .run_in_connection(async |conn| Ok(Health::last_date(conn).await?))
        .await
        .unwrap();
    assert_eq!(last, None);
}

#[test]
fn moves_the_nutrition_out_of_the_health_metrics() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE DAILY_HEALTH (date INTEGER PRIMARY KEY, calories_consumed INTEGER,
             calories_active INTEGER, calories_total INTEGER, pending BOOLEAN NOT NULL,
             protein INTEGER, carbs INTEGER, fat INTEGER);
         CREATE TABLE USER (name TEXT PRIMARY KEY, value TEXT);
         INSERT INTO DAILY_HEALTH VALUES (1, 2500, 600, 2700, 0, 160, NULL, 0), (2, NULL, 5, 900, 1, NULL, NULL, NULL);",
    )
    .unwrap();
    conn.execute_batch(include_str!("../../../resources/ddl/020_nutrition.sql"))
        .unwrap();

    let count = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, u32>(0)).unwrap();
    assert_eq!(
        count(
            "SELECT COUNT(*) FROM NUTRITION WHERE date = 1 AND protein = 160 AND carbs IS NULL
             AND fat = 0 AND logged_protein IS NULL AND calories_consumed = 2500
             AND calories_total = 2700 AND NOT pending"
        ),
        1
    );
    assert_eq!(
        count("SELECT COUNT(*) FROM NUTRITION WHERE date = 2 AND protein IS NULL AND pending"),
        1
    );
    assert_eq!(count("SELECT COUNT(*) FROM HEALTH"), 2);
}

/// Trimmed food log of Connect, with a food, some calories without one and a meal of the user.
const FOOD_LOG: &str = r#"{"mealDate":"2026-12-20","dailyNutritionContent":{"calories":267,"protein":13},
    "dailyNutritionGoals":{"calories":2800,"adjustedCalories":3223,"protein":150},
    "mealDetails":[
      {"meal":{"mealId":1,"mealName":"BREAKFAST","startTime":"07:00:00","endTime":"08:59:00"},
       "mealNutritionContent":{"calories":267,"protein":13},
       "mealNutritionGoals":{"calories":1026,"adjustedCalories":1026,"fat":28.4,"adjustedFat":28.4},
       "loggedFoods":[
        {"logId":"a","logTimestamp":"2026-12-20T17:30:30.945Z","logCategory":"REGULAR_LOG","servingQty":0.6,
         "foodMetaData":{"foodId":"66","foodName":"Pechuga","source":"FATSECRET","regionCode":"ES","languageCode":"es"},
         "nutritionContent":{"servingId":"64","servingUnit":"g","numberOfUnits":100,"calories":111,"protein":22},
         "mealTime":"18:30:13"},
        {"logId":"b","name":"Extra","nutritionContent":{"calories":200}}]},
      {"meal":{"mealId":2,"mealName":"Merienda"},"mealNutritionContent":null,"loggedFoods":null}]}"#;

fn food_log() -> NutritionLog {
    serde_json::from_str(FOOD_LOG).unwrap()
}

#[test]
fn lists_the_food_of_each_meal() {
    let FoodDay { goals, meals } = food_day(food_log());
    // Adjusted to the activity, if they are
    assert_eq!(
        goals,
        FoodNutrients {
            calories: Some(3223.0),
            protein: Some(150.0),
            ..Default::default()
        }
    );
    assert_eq!(meals[0].goals.fat, Some(28.4));
    assert_eq!(meals[1].goals, FoodNutrients::default());
    let names: Vec<_> = meals.iter().map(|m| (m.id, m.name.as_str())).collect();
    assert_eq!(names, [(1, "BREAKFAST"), (2, "Merienda")]);
    assert!(meals[1].foods.is_empty());

    let [food, quick] = &meals[0].foods[..] else {
        panic!("Two foods expected");
    };
    assert_eq!(food.serving.as_ref().unwrap().units, 100.0);
    assert!((food.nutrients.calories.unwrap() - 66.6).abs() < 1e-9);
    assert_eq!((quick.name.as_str(), &quick.serving), ("Extra", &None));
    assert_eq!(quick.nutrients.calories, Some(200.0));
}

#[test]
fn reads_what_was_logged_with_a_food_without_id() {
    for (meta, name, expected) in [
        (r#"{"foodName":"Tapas"}"#, "null", "Tapas"),
        (
            r#"{"foodId":null,"foodName":null,"source":null}"#,
            r#""Tapas""#,
            "Tapas",
        ),
        ("{}", "null", ""),
    ] {
        let log: NutritionLog = serde_json::from_str(&FOOD_LOG.replace(
            r#""name":"Extra""#,
            &format!(r#""foodMetaData":{meta},"name":{name}"#),
        ))
        .unwrap();
        assert!(updated_item(&log, "b", 1.5).is_none());

        let meals = food_day(log).meals;
        assert_eq!(meals[0].foods.len(), 2);
        let quick = &meals[0].foods[1];
        assert_eq!((quick.name.as_str(), &quick.serving), (expected, &None));
        assert_eq!(quick.nutrients.calories, Some(200.0));
    }
}

#[test]
fn changes_only_the_quantity_of_a_logged_food() {
    let item = updated_item(&food_log(), "a", 1.5).unwrap();
    assert_eq!(
        serde_json::to_value(&item).unwrap(),
        serde_json::json!({
            "logId": "a", "logTimestamp": "2026-12-20T17:30:30.945Z", "logSource": "GCW",
            "logCategory": "REGULAR_LOG", "mealTime": "18:30:13", "action": "UPDATE", "mealId": 1,
            "foodId": "66", "servingId": "64", "source": "FATSECRET", "regionCode": "ES",
            "languageCode": "es", "servingQty": 1.5, "customMealId": null
        })
    );
    // Without a food, and not logged
    assert!(updated_item(&food_log(), "b", 1.5).is_none());
    assert!(updated_item(&food_log(), "c", 1.5).is_none());
}

#[test]
fn takes_an_answer_for_the_food_log_only_if_whole_and_changed() {
    let before = food_log();
    let update = updated_item(&before, "a", 1.5).unwrap();
    assert!(!is_log_after(
        &before,
        &before,
        std::slice::from_ref(&update)
    ));
    assert!(!is_log_after(
        &NutritionLog::default(),
        &before,
        std::slice::from_ref(&update)
    ));

    let mut after = food_log();
    after.meal_details[0].logged_foods[0].serving_qty = Some(1.5);
    assert!(is_log_after(&after, &before, std::slice::from_ref(&update)));

    // Without the other meal, or the other food
    let mut partial = after.clone();
    partial.meal_details.pop();
    assert!(!is_log_after(
        &partial,
        &before,
        std::slice::from_ref(&update)
    ));
    let mut partial = after.clone();
    partial.meal_details[0].logged_foods.pop();
    assert!(!is_log_after(
        &partial,
        &before,
        std::slice::from_ref(&update)
    ));

    // The same food again, in the same amount as the one already logged
    let mut add = updated_item(&before, "a", 0.6).unwrap();
    add.log_id = None;
    assert!(!is_log_after(&before, &before, std::slice::from_ref(&add)));
    let mut after = food_log();
    let mut entry = after.meal_details[0].logged_foods[0].clone();
    entry.log_id = "c".into();
    after.meal_details[0].logged_foods.push(entry);
    assert!(is_log_after(&after, &before, std::slice::from_ref(&add)));

    // Several at once, as the foods of a meal of the user: all of them have to be there
    let mut other = updated_item(&before, "a", 2.0).unwrap();
    other.log_id = None;
    let items = [add, other];
    assert!(!is_log_after(&after, &before, &items));
    let mut entry = after.meal_details[0].logged_foods[0].clone();
    entry.log_id = "d".into();
    entry.serving_qty = Some(2.0);
    after.meal_details[0].logged_foods.push(entry);
    assert!(is_log_after(&after, &before, &items));
}

#[test]
fn takes_an_answer_for_the_food_log_only_with_the_calories_added() {
    let item = QuickAddItem {
        name: Some("Tapas".into()),
        log_id: None,
        log_timestamp: "2026-12-20T17:30:30.945Z".into(),
        log_source: "GCW",
        log_category: "QUICK_ADD",
        meal_time: "07:00:00".into(),
        meal_id: 1,
        action: "ADD",
        calories: 200,
        carbs: None,
        protein: Some(4.5),
        fat: None,
    };
    let before = food_log();
    // Those of before have the same calories
    assert!(!is_log_after_quick_add(&before, &before, &item));

    let mut after = food_log();
    let mut entry = after.meal_details[0].logged_foods[1].clone();
    entry.log_id = "c".into();
    after.meal_details[0].logged_foods.push(entry);
    assert!(is_log_after_quick_add(&after, &before, &item));

    let mut partial = after.clone();
    partial.meal_details[0].logged_foods.remove(0);
    assert!(!is_log_after_quick_add(&partial, &before, &item));

    after.meal_details[0].logged_foods[2]
        .nutrition_content
        .nutrients
        .calories = Some(150.0);
    assert!(!is_log_after_quick_add(&after, &before, &item));
}

#[test]
fn adds_without_a_food_only_valid_calories_and_macros() {
    let check = |calories, protein| {
        check_quick_add(&FoodNutrients {
            calories,
            protein,
            ..Default::default()
        })
    };
    assert_eq!(check(Some(350.4), None), Ok(350));
    assert_eq!(check(Some(350.0), Some(0.0)), Ok(350));
    for (calories, protein) in [
        (None, Some(10.0)),
        (Some(0.0), None),
        (Some(-5.0), None),
        (Some(f64::NAN), None),
        (Some(20_000.0), None),
        (Some(350.0), Some(-1.0)),
        (Some(350.0), Some(f64::INFINITY)),
    ] {
        assert!(check(calories, protein).is_err());
    }
}

#[test]
fn logs_the_food_within_the_hours_of_its_meal() {
    let log = food_log();
    let time = |meal: usize, now| meal_time(&log.meal_details[meal].meal, now);
    assert_eq!(time(0, "08:10:00"), "08:10:00");
    assert_eq!(time(0, "18:30:00"), "07:00:00");
    assert_eq!(time(1, "18:30:00"), "18:30:00");
}

#[test]
fn copies_only_the_food_chosen() {
    let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
    let copy = |ids: &[&str]| {
        let ids: Vec<_> = ids.iter().map(|id| id.to_string()).collect();
        copy_request(&food_log(), (day(20), &ids), (day(21), 2), "18:30:00")
    };
    let mut body = serde_json::to_value(copy(&["b"])).unwrap();
    assert!(body["foodLogItems"][0]["logTimestamp"].take().is_string());
    assert_eq!(
        body,
        serde_json::json!({
            "action": "COPY", "from": "2026-12-20", "to": ["2026-12-21"], "targetMealId": 2,
            "targetMealTime": "18:30:00",
            "foodLogItems": [
                {"logId": "b", "logTimestamp": null, "logSource": "GCW",
                 "logCategory": "QUICK_ADD", "mealTime": "18:30:00"}
            ]
        })
    );
    let both = copy(&["a", "b"]).unwrap().food_log_items;
    let categories: Vec<_> = both.iter().map(|i| i.log_category.as_str()).collect();
    assert_eq!(categories, ["REGULAR_LOG", "QUICK_ADD"]);
    // Nothing chosen, and something no longer logged
    assert!(copy(&[]).is_none());
    assert!(copy(&["a", "c"]).is_none());
}

#[test]
fn finds_the_foods_however_they_are_wrapped() {
    let food = serde_json::json!({
        "foodMetaData": {"foodId": "66", "foodName": "Pechuga", "source": "FATSECRET"},
        "nutritionContents": [{"servingId": "64", "servingUnit": "g", "numberOfUnits": 100, "calories": 111}]
    });
    let logged = serde_json::json!({
        "foodMetaData": {"foodId": "67", "foodName": "Arroz", "source": "FATSECRET"},
        "nutritionContent": {"servingId": "65", "servingUnit": "100g", "numberOfUnits": 1}
    });
    let without_serving = serde_json::json!({
        "foodMetaData": {"foodId": "68", "foodName": "Nada", "source": "FATSECRET"}
    });
    let ids = |answer| {
        parse_foods(&answer)
            .into_iter()
            .map(|f| f.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(serde_json::json!({"results": [food, without_serving]})),
        ["66"]
    );
    assert_eq!(
        ids(
            serde_json::json!({"consumables": [{"customMealId": 1}, {"food": logged}, food, food]})
        ),
        ["67", "66"]
    );
    assert!(ids(serde_json::Value::Null).is_empty());

    // The foods of a favorite meal aren't favorites themselves
    let favorites = [
        serde_json::json!({"customMealId": 1, "foods": [logged]}),
        serde_json::json!({"customMealId": null, "food": food}),
    ];
    let favorites: Vec<_> = parse_favorites(&favorites)
        .into_iter()
        .map(|f| f.id)
        .collect();
    assert_eq!(favorites, ["66"]);
}

#[test]
fn reads_the_portion_to_suggest_of_a_favorite() {
    let last = |serving: serde_json::Value, quantity: serde_json::Value| {
        let favorite = serde_json::json!({
            "type": "FOOD",
            "isFavorite": true,
            "foodMetaData": {"foodId": "66", "foodName": "Pechuga", "source": "FATSECRET"},
            "nutritionContents": [
                {"servingId": "64", "servingUnit": "g", "numberOfUnits": 100},
                {"servingId": "65", "servingUnit": "filete", "numberOfUnits": 1}
            ],
            "selectedNutritionContent": {"servingId": serving},
            "servingQty": quantity
        });
        parse_favorites(&[favorite]).remove(0).last
    };
    assert_eq!(
        last("65".into(), 1.5.into()),
        Some(FoodPortion {
            serving: "65".into(),
            quantity: 1.5
        })
    );
    let noisy = last("64".into(), 0.8700000047683716.into());
    assert_eq!(noisy.map(|p| p.quantity), Some(0.87));
    assert_eq!(last("65".into(), 0.into()), None);
    assert_eq!(last("65".into(), serde_json::Value::Null), None);
    assert_eq!(last("99".into(), 1.into()), None);
    assert_eq!(last(serde_json::Value::Null, 1.into()), None);
}

#[test]
fn recent_foods_take_the_portion_last_logged() {
    let log = |foods: &[(&str, &str, &str, f64)]| -> NutritionLog {
        let foods: Vec<_> = foods
            .iter()
            .map(|(id, time, serving, quantity)| {
                serde_json::json!({
                    "logTimestamp": time, "servingQty": quantity,
                    "foodMetaData": {"foodId": id}, "nutritionContent": {"servingId": serving}
                })
            })
            .collect();
        serde_json::from_value(serde_json::json!({"mealDetails": [{"loggedFoods": foods}]}))
            .unwrap()
    };
    let food = |id: &str| {
        serde_json::json!({
            "foodMetaData": {"foodId": id, "foodName": id, "source": "FATSECRET"},
            "nutritionContents": [{"servingId": "g", "servingUnit": "g", "numberOfUnits": 100}]
        })
    };
    let mut foods = parse_foods(&serde_json::json!([food("a"), food("b"), food("c")]));
    let logs = [
        log(&[
            ("a", "2026-12-20T20:00:00Z", "g", 0.8700000047683716),
            ("a", "2026-12-20T08:00:00Z", "g", 2.0),
            ("b", "2026-12-20T08:00:00Z", "unknown", 3.0),
        ]),
        log(&[
            ("a", "2026-12-19T20:00:00Z", "g", 4.0),
            ("b", "2026-12-19T08:00:00Z", "g", 1.5),
        ]),
    ];
    set_last_portions(&mut foods, &logs);
    let quantities: Vec<_> = foods
        .iter()
        .map(|f| f.last.as_ref().map(|p| p.quantity))
        .collect();
    assert_eq!(quantities, [Some(0.87), Some(1.5), None]);
}

#[test]
fn reads_the_suggestions_plain_or_wrapped() {
    let answer = serde_json::json!({"suggestions": ["pollo", {"text": "pavo"}, "pollo", 3]});
    assert_eq!(parse_suggestions(&answer), ["pollo", "pavo"]);
    assert!(parse_suggestions(&serde_json::Value::Null).is_empty());
}

#[tokio::test]
async fn updates_the_totals_only_of_the_days_downloaded() {
    let db = test_db().await;
    let day = logged("2026-12-20");
    let log = food_log();
    assert!(!store_logged_totals(&db, day.date, &log).await.unwrap());
    enter(&db, "2026-12-20", [Some(160), None, None]).await;
    assert!(!store_logged_totals(&db, day.date, &log).await.unwrap());

    download(&db, day.clone(), true).await;
    assert!(store_logged_totals(&db, day.date, &log).await.unwrap());
    assert!(!store_logged_totals(&db, day.date, &log).await.unwrap());
    assert_eq!(
        stored(&db).await,
        vec![Nutrition {
            protein: Some(160),
            calories_consumed: Some(267),
            logged_protein: Some(13),
            logged_carbs: None,
            logged_fat: None,
            ..day
        }]
    );
}

#[test]
fn a_search_of_only_digits_is_a_barcode() {
    for (query, code) in [
        ("5000112686333", "5000112686333"),
        // As printed, and with a leading zero
        (" 8 480000 123456 ", "8480000123456"),
        ("01234565", "01234565"),
    ] {
        assert_eq!(barcode(query).as_deref(), Some(code));
    }
    for query in [
        "",
        "12345",
        "123456789012345",
        "50001x2686333",
        "arroz 1000000",
        "５０００１１２",
    ] {
        assert_eq!(barcode(query), None, "{query}");
    }
}
