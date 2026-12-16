use rusqlite_orm::dao::Repository;
use semver::Version;

use crate::{
    dao::settings::{
        DistanceUnit, Gender, Settings, SettingsRepository, UserData, WeightUnit, parse_birth_date,
        parse_height, settings_keys,
    },
    dto::app,
    tests::common,
    utils::translations::Languages,
};

#[test]
fn units_parse_and_display_roundtrip() {
    for unit in [DistanceUnit::Kilometers, DistanceUnit::Miles] {
        let parsed = DistanceUnit::try_from(unit.to_string().as_str()).unwrap();
        assert_eq!(parsed.to_string(), unit.to_string());
    }
    for unit in [WeightUnit::Kilograms, WeightUnit::Pounds] {
        let parsed = WeightUnit::try_from(unit.to_string().as_str()).unwrap();
        assert_eq!(parsed.to_string(), unit.to_string());
    }

    for gender in [Gender::Male, Gender::Female] {
        let parsed = Gender::try_from(gender.to_string().as_str()).unwrap();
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

    assert!(DistanceUnit::try_from("Parsecs").is_err());
    assert!(WeightUnit::try_from("kilograms").is_err());
}

#[tokio::test]
async fn seeded_defaults() {
    let db = common::test_db().await;

    assert!(!Settings::get_start_on_boot(&db).await);
    assert!(!Settings::get_sync_on_start(&db).await);
    assert!(matches!(
        Settings::get_weight_unit(&db).await,
        WeightUnit::Kilograms
    ));
    assert!(matches!(
        Settings::get_distance_unit(&db).await,
        DistanceUnit::Kilometers
    ));
    assert_eq!(Settings::get_gender(&db).await, None);
    assert_eq!(Settings::get_birth_date(&db).await, None);
    assert_eq!(Settings::get_height(&db).await, None);
    assert_eq!(Settings::get_version(&db).await, Version::new(0, 1, 0));
}

#[tokio::test]
async fn setters_roundtrip() {
    let db = common::test_db().await;

    for (name, value) in [
        (settings_keys::START_ON_BOOT, "true".to_string()),
        (settings_keys::WEIGHT_UNIT, WeightUnit::Pounds.to_string()),
        (
            settings_keys::DISTANCE_UNIT,
            DistanceUnit::Miles.to_string(),
        ),
        (settings_keys::LANGUAGE, Languages::Spanish.to_string()),
        (settings_keys::GENDER, Gender::Female.to_string()),
        (settings_keys::BIRTH_DATE, "1990-05-07".to_string()),
        (settings_keys::HEIGHT, "175".to_string()),
        (settings_keys::VERSION, Version::new(2, 5, 0).to_string()),
    ] {
        Settings::set(&db, name, value).await.unwrap();
    }

    assert!(Settings::get_start_on_boot(&db).await);
    assert!(matches!(
        Settings::get_weight_unit(&db).await,
        WeightUnit::Pounds
    ));
    assert!(matches!(
        Settings::get_distance_unit(&db).await,
        DistanceUnit::Miles
    ));
    assert!(matches!(
        Settings::get_language(&db).await,
        Languages::Spanish
    ));
    assert_eq!(Settings::get_version(&db).await, Version::new(2, 5, 0));

    let settings = app::Settings::load(&db).await;
    assert!(settings.start_boot);
    assert!(matches!(settings.weight_unit, WeightUnit::Pounds));
    assert!(matches!(settings.distance_unit, DistanceUnit::Miles));
    assert!(matches!(settings.language, Languages::Spanish));
    assert_eq!(settings.gender, Some(Gender::Female));
    assert_eq!(settings.birth_date.as_deref(), Some("1990-05-07"));
    assert_eq!(settings.height, Some(175));
}

#[tokio::test]
async fn invalid_stored_values_fall_back_to_defaults() {
    let db = common::test_db().await;

    for (name, value) in [
        (settings_keys::WEIGHT_UNIT, "Stones"),
        (settings_keys::DISTANCE_UNIT, "Leagues"),
        (settings_keys::GENDER, "Other"),
        (settings_keys::BIRTH_DATE, "yesterday"),
        (settings_keys::HEIGHT, "3"),
        (settings_keys::VERSION, "not-a-version"),
    ] {
        SettingsRepository::insert()
            .or_replace()
            .item(&mut Settings {
                name: name.to_string(),
                value: value.to_string(),
            })
            .execute(&db)
            .await
            .unwrap();
    }

    assert!(matches!(
        Settings::get_weight_unit(&db).await,
        WeightUnit::Kilograms
    ));
    assert!(matches!(
        Settings::get_distance_unit(&db).await,
        DistanceUnit::Kilometers
    ));
    assert_eq!(Settings::get_gender(&db).await, None);
    assert_eq!(Settings::get_birth_date(&db).await, None);
    assert_eq!(Settings::get_height(&db).await, None);
    assert_eq!(Settings::get_version(&db).await, Version::new(0, 1, 0));
}

#[tokio::test]
async fn save_persists_every_setting() {
    let db = common::test_db().await;

    let mut settings = app::Settings::load(&db).await;
    settings.start_boot = true;
    settings.sync_on_start = true;
    settings.weight_unit = WeightUnit::Pounds;
    settings.distance_unit = DistanceUnit::Miles;
    settings.language = Languages::Spanish;
    settings.gender = Some(Gender::Female);
    settings.birth_date = Some("1990-05-07".to_string());
    settings.height = Some(175);
    settings.save(&db).await.unwrap();

    let loaded = app::Settings::load(&db).await;
    assert!(loaded.start_boot);
    assert!(loaded.sync_on_start);
    assert!(matches!(loaded.weight_unit, WeightUnit::Pounds));
    assert!(matches!(loaded.distance_unit, DistanceUnit::Miles));
    assert!(matches!(loaded.language, Languages::Spanish));
    assert_eq!(loaded.gender, Some(Gender::Female));
    assert_eq!(loaded.birth_date.as_deref(), Some("1990-05-07"));
    assert_eq!(loaded.height, Some(175));

    // And cleared again
    let mut cleared = loaded;
    cleared.birth_date = None;
    cleared.gender = None;
    cleared.height = None;
    cleared.save(&db).await.unwrap();
    let cleared = app::Settings::load(&db).await;
    assert_eq!(cleared.birth_date, None);
    assert_eq!(cleared.gender, None);
    assert_eq!(cleared.height, None);
}

#[tokio::test]
async fn the_user_data_fills_only_what_is_unset() {
    let db = common::test_db().await;
    let mut settings = app::Settings::load(&db).await;
    settings.height = Some(170);
    // Saving stores the unset ones empty, which still count as unset
    settings.save(&db).await.unwrap();

    let data = UserData {
        gender: Some(Gender::Male),
        height: Some(178),
        birth_date: Some("1991-08-27".to_string()),
    };
    let filled = db
        .run_in_transaction(async move |tx| Ok(Settings::fill_user_data(tx, &data).await?))
        .await
        .unwrap();

    assert_eq!(
        filled,
        UserData {
            gender: Some(Gender::Male),
            height: None,
            birth_date: Some("1991-08-27".to_string()),
        }
    );
    let loaded = app::Settings::load(&db).await;
    assert_eq!(loaded.gender, Some(Gender::Male));
    assert_eq!(loaded.height, Some(170));
    assert_eq!(loaded.birth_date.as_deref(), Some("1991-08-27"));
}
