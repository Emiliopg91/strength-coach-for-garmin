use rusqlite_orm::{dao::Repository, database::DatabasePool, types::where_clause::Where};

use crate::{
    dao::{
        activities::{Activity, ActivityRepository},
        devices::{Device, DeviceRepository},
        user::{Gender, User, UserKey},
        workouts::{Workout, WorkoutRepository, entity},
    },
    dto::user::UserData,
    fit::{FitFile, parser::FitParser},
    logic::activities::helpers::import::{
        ParsedFiles, import_device_files, import_file_list, parse_files,
    },
    tests::common,
    utils::constants,
};

/// Serial of the watch that recorded the fixtures, `3000000001` in hexadecimal.
const FIXTURE_SERIAL: &str = "0000b2d05e01";

fn fixture_path(name: &str) -> String {
    format!(
        "{}/src/tests/fixtures/{name}.fit",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn parse_fixture(name: &str) -> Activity {
    FitParser::from_file(fixture_path(name))
        .and_then(Activity::try_from)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

async fn register_device(db: &DatabasePool, serial: &str) {
    let serial = serial.to_string();
    db.run_in_transaction(async move |tx| {
        DeviceRepository::insert()
            .item(&mut Device {
                serial: serial.clone(),
                model: "MODEL".to_string(),
                name: "MODEL".to_string(),
                last_activity_sync: None,
                last_body_composition_sync: None,
                usb: true,
                connect: false,
                strength_workout: true,
            })
            .execute_in(tx)
            .await?;
        Ok(())
    })
    .await
    .unwrap();
}

/// Imports the fixture and returns the device stored in its activity.
async fn import(db: &DatabasePool, fixture: &str) -> Option<String> {
    let files = [FitFile::read(fixture_path(fixture)).unwrap()];
    let imported = db
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parse_files(&files)).await?))
        .await
        .unwrap();
    assert_eq!(imported.activities.len(), 1);

    ActivityRepository::select_by_id(db, imported.activities[0])
        .await
        .unwrap()
        .unwrap()
        .device
}

#[test]
fn parser_reads_the_serial_of_the_creator_device() {
    // In these files the last device_info messages belong to sensors with serial 0
    for fixture in ["strength_1", "walk_oslo", "indoor_biking"] {
        assert_eq!(
            parse_fixture(fixture).device.as_deref(),
            Some(FIXTURE_SERIAL),
            "{fixture}"
        );
    }
}

#[tokio::test]
async fn registered_device_is_kept() {
    let db = common::test_db().await;
    register_device(&db, FIXTURE_SERIAL).await;

    assert_eq!(
        import(&db, "strength_1").await.as_deref(),
        Some(FIXTURE_SERIAL)
    );
}

#[tokio::test]
async fn unknown_device_is_cleared() {
    let db = common::test_db().await;
    register_device(&db, "another").await;

    assert_eq!(import(&db, "strength_1").await, None);
}

/// Imports the given files and returns the Connect id stored in the single activity created.
async fn import_connect_id(db: &DatabasePool, file: FitFile) -> Option<String> {
    let files = [file];
    let imported = db
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parse_files(&files)).await?))
        .await
        .unwrap();
    assert_eq!(imported.activities.len(), 1);

    ActivityRepository::select_by_id(db, imported.activities[0])
        .await
        .unwrap()
        .unwrap()
        .connect_id
}

#[tokio::test]
async fn connect_activity_id_is_stored() {
    let db = common::test_db().await;
    let file = FitFile::read(fixture_path("strength_1"))
        .unwrap()
        .with_activity_id(25017923159);

    assert_eq!(
        import_connect_id(&db, file).await.as_deref(),
        Some("25017923159")
    );
}

#[tokio::test]
async fn local_file_has_no_connect_id() {
    let db = common::test_db().await;
    let file = FitFile::read(fixture_path("strength_1")).unwrap();

    assert_eq!(import_connect_id(&db, file).await, None);
}

fn activity_of_workout(date: u32, notes: &str) -> Activity {
    let mut activity = common::activity(date);
    activity.workout_obj = Some(Workout {
        id: 0,
        name: "Legs".to_string(),
        enabled: true,
        notes: Some(notes.to_string()),
        steps: Vec::new(),
        connect_id: None,
        connect_created_time: None,
        progression: true,
        auto_notes: true,
        deleted: false,
    });
    activity
}

#[tokio::test]
async fn workout_keeps_the_notes_of_its_latest_activity() {
    let db = common::test_db().await;
    // Oldest first, as `parse_files` hands them
    let parsed = ParsedFiles {
        activities: vec![
            activity_of_workout(1, "Oldest"),
            activity_of_workout(2, "Middle"),
            activity_of_workout(3, "Latest"),
        ],
        ..Default::default()
    };

    let imported = db
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parsed).await?))
        .await
        .unwrap();

    assert_eq!(imported.activities, [1, 2, 3]);
    let workout = WorkoutRepository::select()
        .where_(Where::Eq(entity::columns::NAME, "Legs".into()))
        .fetch_one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(workout.notes.as_deref(), Some("Latest"));

    // Every activity links to the single workout stored
    let activities = ActivityRepository::select().fetch(&db).await.unwrap();
    assert_eq!(activities.len(), 3);
    assert!(activities.iter().all(|s| s.workout == Some(workout.id)));
}

/// Imports the fixtures as downloaded from Connect, the way `import_from_connect` does.
async fn import_from_connect(db: &DatabasePool, fixtures: &[&str]) {
    let files: Vec<_> = fixtures
        .iter()
        .map(|f| FitFile::read(fixture_path(f)).unwrap())
        .collect();
    let mut connect = DeviceRepository::select_by_id(db, constants::CONNECT_DEVICE_SERIAL)
        .await
        .unwrap()
        .unwrap();
    db.run_in_transaction(async move |tx| {
        Ok(import_device_files(tx, parse_files(&files), &mut connect, None).await?)
    })
    .await
    .unwrap();
}

async fn last_activity_sync(db: &DatabasePool, serial: &str) -> Option<u32> {
    DeviceRepository::select_by_id(db, serial)
        .await
        .unwrap()
        .unwrap()
        .last_activity_sync
}

async fn set_last_activity_sync(db: &DatabasePool, serial: &'static str, mark: u32) {
    db.run_in_transaction(async move |tx| {
        Ok(Device::advance_activity_sync(tx, serial, mark).await?)
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn connect_import_moves_the_mark_of_the_recording_device_to_its_latest_activity() {
    let db = common::test_db().await;
    register_device(&db, FIXTURE_SERIAL).await;

    import_from_connect(&db, &["strength_2", "strength_1"]).await;

    let latest = parse_fixture("strength_2").date;
    assert_eq!(last_activity_sync(&db, FIXTURE_SERIAL).await, Some(latest));
    // The pseudo-device follows what Connect lists, not a date
    assert_eq!(
        last_activity_sync(&db, constants::CONNECT_DEVICE_SERIAL).await,
        None
    );
}

#[tokio::test]
async fn connect_import_never_moves_the_mark_back() {
    let db = common::test_db().await;
    register_device(&db, FIXTURE_SERIAL).await;
    let later = parse_fixture("strength_2").date + 1;
    set_last_activity_sync(&db, FIXTURE_SERIAL, later).await;

    import_from_connect(&db, &["strength_1"]).await;

    assert_eq!(last_activity_sync(&db, FIXTURE_SERIAL).await, Some(later));
}

#[tokio::test]
async fn connect_import_leaves_other_devices_alone() {
    let db = common::test_db().await;
    register_device(&db, FIXTURE_SERIAL).await;
    register_device(&db, "another").await;

    import_from_connect(&db, &["strength_1"]).await;

    assert_eq!(last_activity_sync(&db, "another").await, None);
}

#[tokio::test]
async fn usb_import_moves_the_mark_without_undoing_changes_made_meanwhile() {
    let db = common::test_db().await;
    register_device(&db, FIXTURE_SERIAL).await;
    let mut read_before = DeviceRepository::select_by_id(&db, FIXTURE_SERIAL)
        .await
        .unwrap()
        .unwrap();

    db.run_in_transaction(async move |tx| {
        Device::set_name(tx, FIXTURE_SERIAL, "Gym watch").await?;
        Ok(import_device_files(tx, parse_files(&[]), &mut read_before, Some(1234)).await?)
    })
    .await
    .unwrap();

    let stored = DeviceRepository::select_by_id(&db, FIXTURE_SERIAL)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.name, "Gym watch");
    assert_eq!(stored.last_activity_sync, Some(1234));
}

#[test]
fn the_activity_carries_the_gender_and_height_of_its_file() {
    assert_eq!(
        parse_fixture("strength_1").user_data,
        UserData {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: Some(Gender::Male),
            height: Some(175),
            birth_date: None,
        }
    );
}

#[tokio::test]
async fn an_import_fills_the_gender_and_height_the_profile_lacks() {
    let db = common::test_db().await;
    db.run_in_transaction(async move |tx| {
        Ok(User::set(tx, UserKey::Gender, Gender::Female.to_string()).await?)
    })
    .await
    .unwrap();

    let files = [FitFile::read(fixture_path("strength_1")).unwrap()];
    let imported = db
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parse_files(&files)).await?))
        .await
        .unwrap();

    // The gender was set already, so only the height is taken
    assert_eq!(
        imported.user_data,
        UserData {
            daily_activity: Default::default(),
            weight_goal: Default::default(),
            gender: None,
            height: Some(175),
            birth_date: None,
        }
    );
    let stored = User::get(&db).await;
    assert_eq!(stored.gender, Some(Gender::Female));
    assert_eq!(stored.height, Some(175));
}

#[tokio::test]
async fn activities_not_linked_to_connect_are_returned_with_their_file() {
    let db = common::test_db().await;
    let files = [
        FitFile::read(fixture_path("strength_1")).unwrap(),
        FitFile::read(fixture_path("strength_2"))
            .unwrap()
            .with_activity_id(42),
    ];
    let names: Vec<String> = files.iter().map(|f| f.name.clone()).collect();
    let imported = db
        .run_in_transaction(async move |tx| Ok(import_file_list(tx, parse_files(&files)).await?))
        .await
        .unwrap();

    assert_eq!(imported.activities.len(), 2);
    assert_eq!(imported.unlinked.len(), 1);
    assert_eq!(imported.unlinked[0].1.name, names[0]);
    assert!(imported.activities.contains(&imported.unlinked[0].0));
}
