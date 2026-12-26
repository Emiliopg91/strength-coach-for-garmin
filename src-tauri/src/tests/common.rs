use std::sync::Arc;

use rusqlite_orm::{
    dao::Repository,
    database::{DatabasePool, builder::DatabaseConnectionBuilder},
    rusqlite::Transaction,
};
use tokio::sync::OnceCell;

use tauri::{AppHandle, test::MockRuntime};

use crate::{
    ConnectHandle,
    dao::{
        activities::{
            Activity, ActivityRepository,
            data::{ActivityData, ActivityDataRepository},
            lap::{ActivityLap, ActivityLapRepository},
            step::{ActivityStep, ActivityStepRepository},
        },
        equipment::zone::EquipmentZone,
        workouts::{Workout, step::StepType},
    },
    garmin::connect::ConnectClient,
    logic::prompts::helpers::requests::{AppPrompter, Prompts},
    schema_ddls,
    utils::weight::from_kg,
};

/// Strength training sport/sub-sport pair, present in the base schema seed data.
pub const STRENGTH_SPORT: u8 = 10;
pub const STRENGTH_SUB_SPORT: u8 = 20;

/// The database with the full schema applied, serialized: built once per run, as applying every
/// migration takes far longer than copying it.
static TEMPLATE: OnceCell<Arc<[u8]>> = OnceCell::const_new();

/// Builds an in-memory database with the full schema applied, mirroring `initialize()` in `lib.rs`.
pub async fn test_db() -> DatabasePool {
    let template = TEMPLATE
        .get_or_init(async || {
            let database = DatabaseConnectionBuilder::default()
                .enable_foreign_keys()
                .build("template")
                .expect("in-memory database");
            database
                .create_schema(&schema_ddls())
                .await
                .expect("schema creation");
            database
                .serialize()
                .await
                .expect("schema serialization")
                .into()
        })
        .await;

    DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .contents(template.clone())
        .build("test")
        .expect("in-memory database")
}

/// Handle of a mock app, whose events go nowhere unless listened to.
pub fn mock_handle() -> AppHandle<MockRuntime> {
    tauri::test::mock_app().handle().clone()
}

/// Connect client without a logged user, which never reaches the network.
pub fn offline_connect() -> ConnectHandle {
    let prompter = AppPrompter::new(Prompts::default(), mock_handle());
    ConnectHandle::new(ConnectClient::new(|_| {}, prompter))
}

pub fn activity(date: u32) -> Activity {
    Activity {
        date,
        name: format!("Activity {date}"),
        total_elapsed_time: 3600,
        timer_time: 3600,
        active_time: 3000,
        active_calories: 100,
        metabolic_calories: None,
        training_load: 80.0,
        aerobic_effect: None,
        anaerobic_effect: None,
        body_battery_start: None,
        body_battery_end: None,
        device: None,
        workout: None,
        sport: STRENGTH_SPORT,
        sub_sport: STRENGTH_SUB_SPORT,
        steps: Vec::new(),
        laps: Vec::new(),
        device_obj: None,
        data: None,
        sub_sport_obj: None,
        workout_obj: None,
        connect_id: None,
        feeling: None,
        rpe: None,
        distance: None,
        notes: None,
        hide_stats: false,
        hide_report: false,
        user_data: Default::default(),
    }
}

pub fn set(activity: u32, idx: u8, exercise: (u16, u16), reps: u16, weight: f32) -> ActivityStep {
    ActivityStep {
        activity,
        idx,
        ex_cat: Some(exercise.0),
        ex_id: Some(exercise.1),
        reps: Some(reps),
        reps_ref: None,
        weight: Some(from_kg(weight)),
        weight_ref: None,
        pr: false,
        was_pr: false,
        intensity: None,
        performance: None,
        exercise: None,
        duration: Some(0),
        duration_ref: None,
        start_offset: None,
        kind: StepType::Exercise,
    }
}

pub fn additional_data(activity: u32) -> ActivityData {
    ActivityData {
        activity,
        heart_rates: None,
        coordinates: None,
        speeds: None,
        hr_zones: None,
        record_times: None,
    }
}

pub async fn insert_activity(tx: &Transaction<'_>, mut activity: Activity) {
    let mut sets = std::mem::take(&mut activity.steps);
    let mut laps = std::mem::take(&mut activity.laps);
    let additional_data = activity.data.take();

    ActivityRepository::insert()
        .item(&mut activity)
        .execute_in(tx)
        .await
        .expect("activity insert");

    if !sets.is_empty() {
        let mut insert = ActivityStepRepository::insert();
        for set in &mut sets {
            insert = insert.item(set);
        }
        insert.execute_in(tx).await.expect("sets insert");
    }

    if !laps.is_empty() {
        let mut insert = ActivityLapRepository::insert();
        for lap in &mut laps {
            insert = insert.item(lap);
        }
        insert.execute_in(tx).await.expect("laps insert");
    }

    if let Some(mut additional_data) = additional_data {
        ActivityDataRepository::insert()
            .item(&mut additional_data)
            .execute_in(tx)
            .await
            .expect("additional data insert");
    }
}

pub fn lap(activity: u32, idx: u16, position: Option<(i32, i32)>) -> ActivityLap {
    ActivityLap {
        activity,
        idx,
        start_latitude: position.map(|p| p.0),
        start_longitude: position.map(|p| p.1),
        start_offset: None,
        timer_offset: None,
    }
}

/// Id of the stored workout called `name`; panics if there is none.
pub async fn workout_id(conn: &rusqlite_orm::rusqlite::Connection, name: &str) -> u16 {
    Workout::get_id(conn, name)
        .await
        .expect("workout lookup")
        .unwrap_or_else(|| panic!("workout {name} not stored"))
}

/// [`workout_id`] through the pool.
pub async fn workout_id_in(db: &DatabasePool, name: &str) -> u16 {
    let name = name.to_string();
    db.run_in_connection(async move |conn| Ok(workout_id(conn, &name).await))
        .await
        .unwrap()
}

/// Adds a training zone and returns its id.
pub async fn add_zone(pool: &DatabasePool, name: &str) -> u16 {
    let name = name.to_string();
    pool.run_in_transaction(async move |tx| {
        let mut zone = EquipmentZone {
            id: 0,
            name: name.clone(),
        };
        zone.insert(tx).await?;
        Ok(zone.id)
    })
    .await
    .unwrap()
}
