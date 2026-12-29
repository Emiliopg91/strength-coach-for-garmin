use std::sync::RwLock;

use rusqlite_orm::dao::Repository;
use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    dao::user::{
        DailyActivity, DistanceUnit, Gender, User, UserKey, UserRepository, WeightGoal, WeightUnit,
        parse_birth_date, parse_height,
    },
    dto::{app::Settings, user::UserData},
    logic::user::update_user_value,
    tests::common,
    utils::translations::Languages,
};

#[test]
fn units_parse_and_display_roundtrip() {
    for unit in [DistanceUnit::Kilometers, DistanceUnit::Miles] {
        let parsed = unit.to_string().parse::<DistanceUnit>().unwrap();
        assert_eq!(parsed.to_string(), unit.to_string());
    }
    for unit in [WeightUnit::Kilograms, WeightUnit::Pounds] {
        let parsed = unit.to_string().parse::<WeightUnit>().unwrap();
        assert_eq!(parsed.to_string(), unit.to_string());
    }

    for gender in [Gender::Male, Gender::Female] {
        let parsed = gender.to_string().parse::<Gender>().unwrap();
        assert_eq!(parsed.to_string(), gender.to_string());
    }

    assert_eq!(parse_birth_date(""), Ok(None));
    assert_eq!(
        parse_birth_date("1990-5-7"),
        Ok(Some("1990-05-07".to_string()))
    );
    assert!(parse_birth_date("1990-02-30").is_err());
    assert_eq!(parse_height(""), Ok(None));
    assert_eq!(parse_height("175"), Ok(Some(175)));
    assert!(parse_height("1.75").is_err());
    assert!(parse_height("300").is_err());
    assert!(parse_height("tall").is_err());

    assert!("Parsecs".parse::<DistanceUnit>().is_err());
    assert!("kilograms".parse::<WeightUnit>().is_err());
}

#[tokio::test]
async fn seeded_defaults() {
    let db = common::test_db().await;

    let settings = Settings::load(&db).await;
    assert!(!settings.sync_on_start);
    assert!(settings.auto_sync);
    assert!(matches!(settings.weight_unit, WeightUnit::Kilograms));
    assert!(matches!(settings.distance_unit, DistanceUnit::Kilometers));
    assert_eq!(User::get(&db).await, UserData::default());
}

#[tokio::test]
async fn settings_and_user_data_share_the_table() {
    let db = common::test_db().await;

    for (key, value) in [
        (UserKey::SyncOnStart, "true"),
        (UserKey::AutoSync, "false"),
        (UserKey::WeightUnit, "Pounds"),
        (UserKey::DistanceUnit, "Miles"),
        (UserKey::Language, "es"),
        (UserKey::Height, "175"),
    ] {
        set_user_value(&db, key, value).await;
    }

    let settings = Settings::load(&db).await;
    assert!(settings.sync_on_start);
    assert!(!settings.auto_sync);
    assert!(matches!(settings.weight_unit, WeightUnit::Pounds));
    assert!(matches!(settings.distance_unit, DistanceUnit::Miles));
    assert!(matches!(settings.language, Languages::Spanish));
    assert_eq!(
        User::get(&db).await,
        UserData {
            height: Some(175),
            ..Default::default()
        }
    );
}

#[tokio::test]
async fn invalid_stored_settings_fall_back_to_defaults() {
    let db = common::test_db().await;
    set_user_value(&db, UserKey::WeightUnit, "Stones").await;
    set_user_value(&db, UserKey::DistanceUnit, "Leagues").await;

    let settings = Settings::load(&db).await;
    assert!(matches!(settings.weight_unit, WeightUnit::Kilograms));
    assert!(matches!(settings.distance_unit, DistanceUnit::Kilometers));
}

#[tokio::test]
async fn the_daily_activity_is_light_until_chosen() {
    let db = common::test_db().await;
    assert_eq!(User::get(&db).await.daily_activity, DailyActivity::Light);

    set_user_value(&db, UserKey::DailyActivity, "Active").await;
    assert_eq!(User::get(&db).await.daily_activity, DailyActivity::Active);
}

#[tokio::test]
async fn the_weight_goal_is_stored_and_maintains_by_default() {
    let db = common::test_db().await;
    assert_eq!(User::get(&db).await.weight_goal, WeightGoal::Maintain);

    set_user_value(&db, UserKey::WeightGoal, "LoseQuarter").await;
    assert_eq!(User::get(&db).await.weight_goal, WeightGoal::LoseQuarter);
}

#[tokio::test]
async fn updating_a_setting_persists_that_one_alone() {
    let db = common::test_db().await;
    let mut in_memory = Settings::load(&db).await;
    // Not saved
    in_memory.distance_unit = DistanceUnit::Miles;
    let settings = SettingsLock::new(RwLock::new(in_memory));

    update_user_value(&db, &settings, UserKey::WeightUnit, "Pounds")
        .await
        .unwrap();
    assert!(
        update_user_value(&db, &settings, UserKey::WeightUnit, "Stones")
            .await
            .is_err()
    );

    assert!(matches!(
        settings.read().unwrap().weight_unit,
        WeightUnit::Pounds
    ));
    let loaded = Settings::load(&db).await;
    assert!(matches!(loaded.weight_unit, WeightUnit::Pounds));
    assert!(matches!(loaded.distance_unit, DistanceUnit::Kilometers));
}

async fn set_user_value(db: &DatabasePool, key: UserKey, value: &str) {
    let value = value.to_string();
    db.run_in_transaction(async move |tx| Ok(User::set(tx, key, value).await?))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_user_value_is_stored_alone_and_cleared_with_an_empty_one() {
    let db = common::test_db().await;

    set_user_value(&db, UserKey::Height, "175").await;
    let stored = User::get(&db).await;
    assert_eq!(stored.height, Some(175));
    assert_eq!(stored.gender, None);

    set_user_value(&db, UserKey::Height, "").await;
    assert_eq!(User::get(&db).await.height, None);
}

#[tokio::test]
async fn the_user_data_fills_only_what_is_unset() {
    let db = common::test_db().await;
    set_user_value(&db, UserKey::Height, "170").await;

    let data = UserData {
        daily_activity: Default::default(),
        weight_goal: Default::default(),
        gender: Some(Gender::Male),
        height: Some(178),
        birth_date: Some("1991-08-27".to_string()),
    };
    let filled = db
        .run_in_transaction(async move |tx| Ok(User::fill(tx, &data).await?))
        .await
        .unwrap();

    assert_eq!(
        filled,
        UserData {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: Some(Gender::Male),
            height: None,
            birth_date: Some("1991-08-27".to_string()),
        }
    );
    let loaded = User::get(&db).await;
    assert_eq!(loaded.gender, Some(Gender::Male));
    assert_eq!(loaded.height, Some(170));
    assert_eq!(loaded.birth_date.as_deref(), Some("1991-08-27"));
}

#[tokio::test]
async fn invalid_stored_user_data_counts_as_unset() {
    let db = common::test_db().await;

    for (name, value) in [
        (UserKey::Gender, "Other"),
        (UserKey::BirthDate, "yesterday"),
        (UserKey::Height, "3"),
    ] {
        UserRepository::insert()
            .or_replace()
            .item(&mut User {
                name,
                value: value.to_string(),
            })
            .execute(&db)
            .await
            .unwrap();
    }

    assert_eq!(User::get(&db).await, UserData::default());
}
