use std::sync::RwLock;

use rusqlite_orm::database::DatabasePool;
use rustyfit::profile::typedef::Intensity;

use crate::{
    ConnectHandle, MtpLock, SettingsLock,
    dao::{
        equipment::{Equipment, EquipmentKind, weight::EquipmentWeight},
        workouts::{
            Workout,
            device::{DeviceStatus, WorkoutDevice},
            step::{StepType, WorkoutStep},
        },
    },
    dto::{app::Settings, equipment::ExerciseLoading, exercises::ProgressionSuggestion},
    logic::{equipment, exercises, workouts},
    tests::common,
    utils::{constants, weight::from_kg},
};

pub const SQUAT: (u16, u16) = (28, 6);
const CALF_RAISE: (u16, u16) = (1, 20);
pub const HAMMER_CURL: (u16, u16) = (7, 16);
pub const TRICEPS: (u16, u16) = (30, 15);
pub const CRUNCH: (u16, u16) = (6, 79);
pub const INCLINE_PRESS: (u16, u16) = (0, 9);
pub const AB_WHEEL: (u16, u16) = (5, 19);
pub const DEADLIFT: (u16, u16) = (8, 0);

pub struct App {
    pub pool: DatabasePool,
    pub settings: SettingsLock,
    pub connect: ConnectHandle,
    pub mtp: MtpLock,
    pub bar: u16,
    pub dumbbell: u16,
    pub vest: u16,
    pub zone: u16,
}

impl App {
    /// A gym with a 6 kg bar, three 2 kg dumbbells, plates and a vest of 16 ingots of 1.25 kg.
    pub async fn new() -> Self {
        let pool = common::test_db().await;
        let settings = SettingsLock::new(RwLock::new(Settings::load(&pool).await));
        let zone = common::add_zone(&pool, "Home").await;
        let [bar, dumbbell, vest] = pool
            .run_in_transaction(async move |tx| {
                for (weight, count) in [(2000, 2), (1000, 4), (500, 4), (200, 8), (100, 10)] {
                    add(tx, zone, EquipmentKind::Plate, "", weight, count).await?;
                }
                Ok([
                    add(tx, zone, EquipmentKind::Barbell, "Bar", 600, 1).await?,
                    add(tx, zone, EquipmentKind::Dumbbell, "Dumbbell", 200, 3).await?,
                    add(tx, zone, EquipmentKind::Ballast, "Vest", 125, 16).await?,
                ])
            })
            .await
            .unwrap();
        Self {
            pool,
            settings,
            connect: common::offline_connect(),
            mtp: MtpLock::default(),
            bar,
            dumbbell,
            vest,
            zone,
        }
    }

    /// Loads the exercise with the equipment, without touching its automatic notes.
    pub async fn load(
        &self,
        exercise: (u16, u16),
        bar: Option<u16>,
        ballast: Option<u16>,
        dumbbells: Option<u8>,
    ) {
        let loading = ExerciseLoading {
            bar,
            ballast,
            dumbbells,
            bands: false,
            plates: false,
        };
        equipment::set_exercise_loading(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            exercise,
            self.zone,
            Some(loading),
        )
        .await
        .unwrap();
    }

    /// Loads the exercise with plates held without a bar, and the ballast if given.
    pub async fn load_plates(&self, exercise: (u16, u16), ballast: Option<u16>) {
        equipment::set_exercise_loading(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            exercise,
            self.zone,
            Some(ExerciseLoading {
                bar: None,
                ballast,
                dumbbells: None,
                bands: false,
                plates: true,
            }),
        )
        .await
        .unwrap();
    }

    /// Adds a pair of adjustable dumbbells with those `weights`, in hundredths of a kg, and returns
    /// its id.
    pub async fn add_adjustable(&self, weights: &[u16]) -> u16 {
        let (weights, zone) = (weights.to_vec(), self.zone);
        self.pool
            .run_in_transaction(async move |tx| {
                let heaviest = weights.iter().copied().max().unwrap_or_default();
                let kind = EquipmentKind::AdjustableDumbbell;
                let id = add(tx, zone, kind, "Adjustable", heaviest, 2).await?;
                EquipmentWeight::replace(tx, id, &weights).await?;
                Ok(id)
            })
            .await
            .unwrap()
    }

    /// Adds bands of each resistance, in kg, and loads the exercise with them.
    pub async fn load_bands(&self, exercise: (u16, u16), bands: &[(f32, u8)]) {
        let zone = self.zone;
        let bands: Vec<(u16, u8)> = bands
            .iter()
            .map(|&(kg, count)| (from_kg(kg) * 10, count))
            .collect();
        self.pool
            .run_in_transaction(async move |tx| {
                for &(weight, count) in &bands {
                    add(tx, zone, EquipmentKind::Band, "", weight, count).await?;
                }
                Ok(())
            })
            .await
            .unwrap();
        equipment::set_exercise_loading(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            exercise,
            self.zone,
            Some(ExerciseLoading {
                bar: None,
                ballast: None,
                dumbbells: None,
                bands: true,
                plates: false,
            }),
        )
        .await
        .unwrap();
    }

    async fn auto(&self, workout: u16, value: bool) {
        let mut workout = self
            .pool
            .run_in_connection(async move |conn| Ok(Workout::get_with_steps(conn, workout).await?))
            .await
            .unwrap()
            .unwrap();
        workout.zone = value.then_some(self.zone);
        workouts::save_workout(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            true,
            workout,
        )
        .await
        .unwrap();
    }

    /// Saves a workout with each superset in its own loop, along with a rest. Returns its id.
    pub async fn program(&self, supersets: &[&[((u16, u16), f32)]]) -> u16 {
        self.program_as("Workout", supersets).await
    }

    /// Like `program`, with that name, as they are unique.
    pub async fn program_as(&self, name: &str, supersets: &[&[((u16, u16), f32)]]) -> u16 {
        let mut steps = Vec::new();
        for superset in supersets {
            let begin = steps.len() as u16;
            for &(exercise, weight) in *superset {
                steps.push(step(
                    steps.len() as u16,
                    StepType::Exercise,
                    Some(exercise),
                    weight,
                ));
            }
            steps.push(step(steps.len() as u16, StepType::Rest, None, 0.0));
            let mut repeat = step(steps.len() as u16, StepType::Repeat, None, 0.0);
            repeat.begin_idx = Some(begin);
            steps.push(repeat);
        }
        let workout = Workout {
            id: 0,
            name: name.to_string(),
            enabled: true,
            notes: None,
            connect_id: None,
            connect_created_time: None,
            steps,
            progression: true,
            zone: Some(self.zone),
            deleted: false,
        };
        workouts::save_workout(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            false,
            workout,
        )
        .await
        .unwrap();
        common::workout_id_in(&self.pool, name).await
    }

    /// Notes of the exercise steps of the workout, in order.
    async fn notes(&self, workout: u16) -> Vec<Option<String>> {
        self.pool
            .run_in_connection(async move |conn| Ok(Workout::get_with_steps(conn, workout).await?))
            .await
            .unwrap()
            .unwrap()
            .steps
            .into_iter()
            .filter(|s| s.kind == StepType::Exercise)
            .map(|s| s.notes)
            .collect()
    }

    /// Notes of the workout itself.
    async fn workout_notes(&self, workout: u16) -> Option<String> {
        self.pool
            .run_in_connection(async move |conn| Ok(Workout::get(conn, workout).await?))
            .await
            .unwrap()
            .unwrap()
            .notes
    }

    async fn set_note(&self, workout: u16, idx: u16, notes: &str) {
        let notes = notes.to_string();
        self.pool
            .run_in_connection(async move |conn| {
                Ok(WorkoutStep::set_notes(conn, workout, idx, Some(notes.clone())).await?)
            })
            .await
            .unwrap();
    }

    pub async fn set_status(&self, workout: u16, enabled: bool) {
        workouts::set_workout_status(
            &self.pool,
            &self.settings,
            &self.connect,
            &self.mtp,
            workout,
            enabled,
        )
        .await
        .unwrap();
    }
}

async fn add(
    conn: &rusqlite_orm::rusqlite::Connection,
    zone: u16,
    kind: EquipmentKind,
    name: &str,
    weight: u16,
    count: u8,
) -> rusqlite_orm::errors::Result<u16> {
    let mut equipment = Equipment {
        id: 0,
        zone,
        kind,
        name: name.to_string(),
        weight,
        count,
    };
    equipment.insert(conn).await?;
    Ok(equipment.id)
}

fn step(idx: u16, kind: StepType, exercise: Option<(u16, u16)>, weight: f32) -> WorkoutStep {
    let mut step = WorkoutStep::active(
        0,
        idx,
        Intensity::ACTIVE,
        exercise,
        from_kg(weight),
        Some(10),
        None,
        None,
    );
    step.kind = kind;
    step
}

fn texts(notes: &[&str]) -> Vec<Option<String>> {
    notes
        .iter()
        .map(|n| Some(n.to_string()).filter(|n| !n.is_empty()))
        .collect()
}

#[tokio::test]
async fn saved_workouts_get_the_notes_of_each_superset() {
    let app = App::new().await;
    for exercise in [SQUAT, CALF_RAISE] {
        app.load(exercise, Some(app.bar), Some(app.vest), None)
            .await;
    }
    // In the catalog the curl and the extension are unilateral or not: the number is explicit here
    for exercise in [HAMMER_CURL, TRICEPS, CRUNCH] {
        app.load(exercise, Some(app.dumbbell), None, Some(1)).await;
    }
    app.load(INCLINE_PRESS, Some(app.dumbbell), None, Some(2))
        .await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    let workout = app
        .program(&[
            &[(SQUAT, 88.0), (CALF_RAISE, 88.0)],
            &[(INCLINE_PRESS, 44.0), (DEADLIFT, 60.0)],
            &[(HAMMER_CURL, 18.0), (TRICEPS, 17.0), (CRUNCH, 17.0)],
            &[(AB_WHEEL, 15.0)],
        ])
        .await;
    assert_eq!(
        app.notes(workout).await,
        texts(&[
            "Vest + (1+10+20)---(20+10+1)",
            "Vest + (1+10+20)---(20+10+1)",
            "(10)---(10) (10)---(10)",
            // Without equipment
            "",
            "(1+2+5)---(5+2+1)",
            "(2+5)---(5+2+1)",
            // Shares the dumbbell with the previous one
            "(2+5)---(5+2+1)",
            "Vest 12",
        ])
    );
    // The most of each needed at once
    assert_eq!(
        app.workout_notes(workout).await.as_deref(),
        Some("Bar · 2×Dumbbell · 2×20 4×10 4×5 4×2 3×1 · Vest")
    );
}

#[tokio::test]
async fn ballast_on_its_own_rounds_to_the_closest_ingot() {
    let app = App::new().await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    // An ingot weighs 1.2 kg, rounded down
    let workout = app
        .program(&[
            &[(AB_WHEEL, 1.2)],
            &[(AB_WHEEL, 14.2)],
            &[(AB_WHEEL, 20.0)],
            &[(AB_WHEEL, 25.0)],
            &[(AB_WHEEL, 0.0)],
        ])
        .await;
    assert_eq!(
        app.notes(workout).await,
        texts(&["Vest 1", "Vest 11", "Vest", "", ""])
    );
}

#[tokio::test]
async fn a_superset_that_cannot_be_loaded_loses_its_notes() {
    let app = App::new().await;
    for exercise in [HAMMER_CURL, CRUNCH, TRICEPS] {
        app.load(exercise, Some(app.dumbbell), None, Some(1)).await;
    }
    let workout = app
        .program(&[&[(HAMMER_CURL, 18.0), (CRUNCH, 17.0)], &[(TRICEPS, 17.0)]])
        .await;
    assert!(app.notes(workout).await.iter().all(Option::is_some));

    // Two dumbbells of 8.5 kg: no plates for that
    app.load(CRUNCH, Some(app.dumbbell), None, Some(2)).await;
    let notes = app.notes(workout).await;
    assert_eq!(notes[..2], [None, None]);
    assert!(notes[2].is_some());
}

#[tokio::test]
async fn workouts_without_automatic_notes_keep_theirs() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    app.load(HAMMER_CURL, Some(app.dumbbell), None, Some(1))
        .await;
    let workout = app
        .program(&[&[(DEADLIFT, 86.0), (HAMMER_CURL, 42.0)]])
        .await;
    // The dumbbell picks its plates before the bar, so it takes both 20 kg plates
    let notes = app.notes(workout).await;
    let curl = notes[1].clone().unwrap();
    assert_eq!(curl, "(20)---(20)");
    let summary = app.workout_notes(workout).await;
    assert!(summary.is_some());

    // Turned off, the last notes stay as if typed
    app.auto(workout, false).await;
    app.set_note(workout, 0, "mine").await;
    app.load(HAMMER_CURL, Some(app.dumbbell), None, Some(2))
        .await;
    let mut kept = notes.clone();
    kept[0] = Some("mine".to_string());
    assert_eq!(app.notes(workout).await, kept);
    assert_eq!(app.workout_notes(workout).await, summary);

    // And turned on again they are generated
    app.auto(workout, true).await;
    assert_ne!(app.notes(workout).await[0].as_deref(), Some("mine"));
}

#[tokio::test]
async fn notes_follow_the_progression_and_queue_the_workout() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;
    assert_eq!(app.notes(workout).await, texts(&["(20)---(20)"]));

    exercises::apply_progression_suggestion(
        &app.pool,
        &app.settings,
        &app.connect,
        &app.mtp,
        DEADLIFT.0,
        DEADLIFT.1,
        ProgressionSuggestion {
            weight: from_kg(48.0),
            reps: 10,
            stall: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(app.notes(workout).await, texts(&["(1+20)---(20+1)"]));
}

#[tokio::test]
async fn only_workouts_whose_notes_change_are_queued() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;

    let refresh = async || {
        app.pool
            .run_in_transaction(async move |tx| {
                WorkoutDevice::set_connect_status(tx, &[workout], DeviceStatus::Ok).await?;
                let changed =
                    workouts::helpers::plate_notes::refresh_plate_notes(tx, Vec::new()).await?;
                let pending = WorkoutDevice::get_by_status(
                    tx,
                    constants::CONNECT_DEVICE_SERIAL,
                    DeviceStatus::PendingUpload,
                )
                .await?;
                Ok((changed, !pending.is_empty()))
            })
            .await
            .unwrap()
    };
    assert_eq!(refresh().await, (vec![], false));

    app.set_note(workout, 0, "stale").await;
    assert_eq!(refresh().await, (vec![workout], true));
}

#[tokio::test]
async fn disabled_workouts_get_their_notes_when_enabled() {
    let app = App::new().await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;
    app.set_status(workout, false).await;

    app.load(DEADLIFT, Some(app.bar), None, None).await;
    assert_eq!(app.notes(workout).await, [None]);

    app.set_status(workout, true).await;
    assert_eq!(app.notes(workout).await, texts(&["(20)---(20)"]));
}

#[tokio::test]
async fn exercises_without_equipment_keep_their_notes() {
    let app = App::new().await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;
    app.set_note(workout, 0, "mine").await;
    app.load(SQUAT, Some(app.bar), None, None).await;
    assert_eq!(app.notes(workout).await, texts(&["mine"]));
}

#[tokio::test]
async fn the_notes_of_a_single_workout_are_recalculated_even_if_disabled() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)], &[(SQUAT, 60.0)]]).await;
    app.set_status(workout, false).await;
    app.set_note(workout, 0, "stale").await;
    // The squat has no equipment, so its note stays
    app.set_note(workout, 3, "mine").await;

    workouts::recalculate_workout_notes(&app.pool, &app.settings, &app.connect, &app.mtp, workout)
        .await
        .unwrap();
    assert_eq!(app.notes(workout).await, texts(&["(20)---(20)", "mine"]));
}

#[tokio::test]
async fn the_catalog_tells_the_exercises_with_equipment() {
    let app = App::new().await;
    app.load(SQUAT, Some(app.bar), None, None).await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;

    let zone = app.zone;
    let catalog = exercises::get_exercises_catalog(&app.pool).await.unwrap();
    let mut equipped: Vec<(u16, u16)> = catalog
        .iter()
        .flat_map(|(&category, exercises)| {
            exercises
                .iter()
                .filter(|e| e.zones == [zone])
                .map(move |e| (category, e.id))
        })
        .collect();
    equipped.sort_unstable();
    assert_eq!(equipped, [AB_WHEEL, SQUAT]);
}

#[tokio::test]
async fn bands_add_up_to_the_weight_with_the_fewest() {
    let app = App::new().await;
    app.load_bands(AB_WHEEL, &[(25.0, 1), (15.0, 2), (10.0, 1), (5.0, 1)])
        .await;
    let workout = app
        .program(&[
            &[(AB_WHEEL, 25.0)],
            &[(AB_WHEEL, 30.0)],
            &[(AB_WHEEL, 40.0)],
            &[(AB_WHEEL, 12.0)],
        ])
        .await;
    assert_eq!(
        app.notes(workout).await,
        texts(&["25", "25+5", "25+15", ""])
    );
    assert_eq!(app.workout_notes(workout).await.as_deref(), Some("25+15+5"));
}

#[tokio::test]
async fn plates_without_a_bar_take_the_fewest_left_free_by_the_superset() {
    let app = App::new().await;
    app.load(SQUAT, Some(app.bar), None, None).await;
    app.load_plates(AB_WHEEL, None).await;
    app.load_plates(CRUNCH, Some(app.vest)).await;
    let workout = app
        .program(&[
            &[(AB_WHEEL, 25.0)],
            // Both 20 kg plates are on the bar
            &[(SQUAT, 46.0), (AB_WHEEL, 20.0)],
            // The vest, worn full, weighs 20 kg
            &[(CRUNCH, 30.0)],
        ])
        .await;
    assert_eq!(
        app.notes(workout).await,
        texts(&["20+5", "(20)---(20)", "10+10", "Vest + 10"])
    );
}

#[tokio::test]
async fn notes_are_those_of_the_zone_of_the_workout() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;
    assert_eq!(app.notes(workout).await, texts(&["(20)---(20)"]));

    let gym = common::add_zone(&app.pool, "Gym").await;
    let olympic = app
        .pool
        .run_in_transaction(async move |tx| {
            add(tx, gym, EquipmentKind::Plate, "", 1300, 2).await?;
            Ok(add(tx, gym, EquipmentKind::Barbell, "Olympic", 2000, 1).await?)
        })
        .await
        .unwrap();
    let app_zone = app.zone;
    let there = App { zone: gym, ..app };
    there.load(DEADLIFT, Some(olympic), None, None).await;
    // Nothing changes for the workouts at another zone
    assert_eq!(there.notes(workout).await, texts(&["(20)---(20)"]));
    there.auto(workout, true).await;
    assert_eq!(there.notes(workout).await, texts(&["(13)---(13)"]));

    // The generated notes go with the zone, also from the disabled workouts, but not the user's
    let squat = there
        .program_as("Squat", &[&[(DEADLIFT, 46.0), (SQUAT, 60.0)]])
        .await;
    there.set_note(squat, 1, "mine").await;
    there.set_status(squat, false).await;
    let home = App {
        zone: app_zone,
        ..there
    };
    let at_home = home.program_as("Home", &[&[(DEADLIFT, 46.0)]]).await;
    equipment::delete_equipment_zone(&home.pool, &home.settings, &home.connect, &home.mtp, gym)
        .await
        .unwrap();
    assert_eq!(home.notes(workout).await, texts(&[""]));
    assert_eq!(home.workout_notes(workout).await, None);
    assert_eq!(home.notes(squat).await, texts(&["", "mine"]));
    assert_eq!(home.workout_notes(squat).await, None);
    assert_eq!(home.notes(at_home).await, texts(&["(20)---(20)"]));
    let zone = workouts::get_workout_details(&home.pool, &home.settings, workout)
        .await
        .unwrap()
        .zone;
    assert_eq!(zone, None);
}
