use chrono::TimeZone;
use rustyfit::profile::{
    mesgdef,
    typedef::{self, Bool, Intensity, Manufacturer, MesgNum},
};

use crate::{
    dao::{
        activities::Activity,
        exercises::GENERIC_EXERCISE_ID,
        user::WeightUnit,
        workouts::{
            Workout,
            planning::WorkoutPlanning,
            step::{StepType, WorkoutStep},
        },
    },
    fit::{
        parser::FitParser,
        writer::{FitWriter, ToFitMessages},
    },
    utils::translations::Languages,
};

fn written_intensity(kind: Intensity) -> Intensity {
    let workout = Workout {
        id: 0,
        name: "Push".to_string(),
        enabled: true,
        notes: None,
        connect_id: None,
        connect_created_time: None,
        steps: vec![WorkoutStep::active(
            0,
            0,
            kind,
            Some((0, 1)),
            600,
            Some(10),
            None,
            None,
        )],
        progression: true,
        zone: None,
        deleted: false,
    };

    let messages = workout
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let step = messages
        .into_iter()
        .find(|msg| msg.num == MesgNum::WORKOUT_STEP)
        .unwrap();

    mesgdef::WorkoutStep::from(&step).intensity
}

#[test]
fn step_kinds_survive_a_fit_round_trip() {
    let kinds = [
        (Intensity::ACTIVE, StepType::Exercise),
        (Intensity::WARMUP, StepType::Warmup),
        (Intensity::COOLDOWN, StepType::Cooldown),
        (Intensity::RECOVERY, StepType::Recovery),
        (Intensity::OTHER, StepType::Other),
    ];
    for (intensity, kind) in kinds {
        let written = written_intensity(intensity);

        assert_eq!(written, intensity);
        assert_eq!(StepType::from(written), kind);
    }
}

#[test]
fn step_without_exercise_writes_no_exercise_category() {
    let workout = Workout {
        id: 0,
        name: "Push".to_string(),
        enabled: true,
        notes: None,
        connect_id: None,
        connect_created_time: None,
        steps: vec![WorkoutStep::active(
            0,
            0,
            Intensity::WARMUP,
            None,
            0,
            None,
            None,
            None,
        )],
        progression: true,
        zone: None,
        deleted: false,
    };

    let messages = workout
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let step = messages
        .iter()
        .find(|msg| msg.num == MesgNum::WORKOUT_STEP)
        .unwrap();

    assert_eq!(
        mesgdef::WorkoutStep::from(step).exercise_category.0,
        u16::MAX
    );
}

fn parse_file(path: &std::path::Path) -> Activity {
    FitParser::from_file(path)
        .and_then(Activity::try_from)
        .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()))
}

fn parse_fixture(name: &str) -> Activity {
    parse_file(std::path::Path::new(&format!(
        "{}/src/tests/fixtures/{name}.fit",
        env!("CARGO_MANIFEST_DIR")
    )))
}

fn round_trip(activity: &Activity, name: &str) -> Activity {
    let path = std::env::temp_dir().join(format!(
        "gtrs-test-activity-writer-{name}-{}.fit",
        std::process::id()
    ));
    FitWriter::from(activity)
        .write(&path, Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let written = parse_file(&path);
    let _ = std::fs::remove_file(&path);
    written
}

fn step_summary(activity: &Activity) -> Vec<StepSummary> {
    activity
        .steps
        .iter()
        .map(|s| {
            (
                s.idx,
                s.ex_cat,
                s.ex_id,
                s.reps,
                s.reps_ref,
                s.weight,
                s.weight_ref,
                s.duration,
                s.duration_ref,
                s.kind.clone(),
            )
        })
        .collect()
}

type StepSummary = (
    u8,
    Option<u16>,
    Option<u16>,
    Option<u16>,
    Option<u16>,
    Option<u16>,
    Option<u16>,
    Option<u32>,
    Option<u32>,
    StepType,
);

#[test]
fn activity_survives_a_fit_round_trip() {
    for name in [
        "strength_1",
        "strength_2",
        "strength_3",
        "strength_4",
        "strength_5",
        "strength_6",
        "walk_buenos_aires",
        "walk_kyoto",
        "walk_oslo",
        "indoor_biking",
    ] {
        let activity = parse_fixture(name);
        let written = round_trip(&activity, name);

        assert_eq!(written.date, activity.date, "{name}");
        assert_eq!(written.name, activity.name, "{name}");
        assert_eq!(written.device, activity.device, "{name}");
        assert_eq!(written.sport, activity.sport, "{name}");
        assert_eq!(written.sub_sport, activity.sub_sport, "{name}");
        assert_eq!(
            written.total_elapsed_time, activity.total_elapsed_time,
            "{name}"
        );
        assert_eq!(written.timer_time, activity.timer_time, "{name}");
        assert_eq!(written.active_time, activity.active_time, "{name}");
        assert_eq!(written.active_calories, activity.active_calories, "{name}");
        assert_eq!(
            written.metabolic_calories, activity.metabolic_calories,
            "{name}"
        );
        assert_eq!(written.training_load, activity.training_load, "{name}");
        assert_eq!(step_summary(&written), step_summary(&activity), "{name}");

        let laps = |s: &Activity| -> Vec<_> {
            s.laps
                .iter()
                .map(|l| {
                    (
                        l.idx,
                        l.start_latitude,
                        l.start_longitude,
                        l.start_offset,
                        l.timer_offset,
                    )
                })
                .collect()
        };
        assert_eq!(laps(&written), laps(&activity), "{name}");
        let starts = |s: &Activity| -> Vec<_> { s.steps.iter().map(|s| s.start_offset).collect() };
        assert_eq!(starts(&written), starts(&activity), "{name}");

        let data = activity.data.as_ref().unwrap();
        let written_data = written.data.as_ref().unwrap();
        assert_eq!(written_data.heart_rates, data.heart_rates, "{name}");
        assert_eq!(written_data.coordinates, data.coordinates, "{name}");
        assert_eq!(written_data.speeds, data.speeds, "{name}");
        assert_eq!(written_data.record_times, data.record_times, "{name}");
        assert_eq!(written.distance, activity.distance, "{name}");
        assert_eq!(written_data.hr_zones, data.hr_zones, "{name}");
        assert_eq!(written.aerobic_effect, activity.aerobic_effect, "{name}");
        assert_eq!(
            written.anaerobic_effect, activity.anaerobic_effect,
            "{name}"
        );
        assert_eq!(
            (written.body_battery_start, written.body_battery_end),
            (activity.body_battery_start, activity.body_battery_end),
            "{name}"
        );
    }
}

#[test]
fn activity_without_times_spreads_them_as_before() {
    let mut activity = parse_fixture("walk_kyoto");
    let data = activity.data.as_mut().unwrap();
    data.record_times = None;
    let count = data.get_heart_rates().unwrap().len();
    for lap in &mut activity.laps {
        lap.start_offset = None;
        lap.timer_offset = None;
    }
    let elapsed = activity.total_elapsed_time;
    let laps = activity.laps.len() + 1;

    let written = round_trip(&activity, "no_times");

    let times = written.data.unwrap().get_record_times().unwrap();
    assert_eq!(times.len(), count);
    assert_eq!(times[1], elapsed / count as u32);
    let starts: Vec<_> = written.laps.iter().map(|l| l.start_offset).collect();
    let expected: Vec<_> = (1..laps)
        .map(|idx| Some((idx as u64 * elapsed as u64 / laps as u64) as u32))
        .collect();
    assert_eq!(starts, expected);
}

#[test]
fn activity_set_without_start_follows_the_previous_one() {
    let mut activity = parse_fixture("strength_1");
    activity.steps.sort_by_key(|s| s.idx);
    let (first, second) = (&activity.steps[0], &activity.steps[1]);
    let expected = first.start_offset.unwrap() + first.duration.unwrap();
    assert_ne!(second.start_offset, Some(expected));
    activity.steps[1].start_offset = None;

    let written = round_trip(&activity, "no_set_start");

    let second = written.steps.iter().find(|s| s.idx == 1).unwrap();
    assert_eq!(second.start_offset, Some(expected));
}

#[test]
fn activity_sets_do_not_depend_on_its_current_workout() {
    let mut activity = parse_fixture("strength_1");
    let expected = step_summary(&activity);
    activity.workout_obj = None;

    assert_eq!(step_summary(&round_trip(&activity, "no_workout")), expected);
}

#[test]
fn activity_without_device_uses_its_date_as_file_key() {
    let mut activity = parse_fixture("strength_1");
    activity.device = None;
    activity.device_obj = None;

    assert_eq!(activity.file_key(), activity.date);
    assert!(round_trip(&activity, "no_device").device.is_none());
}

#[test]
fn activity_set_with_both_targets_keeps_the_reps_one() {
    let mut activity = parse_fixture("strength_1");
    let idx = activity
        .steps
        .iter()
        .position(|s| s.kind == StepType::Exercise)
        .unwrap();
    activity.steps[idx].reps_ref = Some(12);
    activity.steps[idx].duration_ref = Some(80);

    let written = round_trip(&activity, "both_targets");

    assert_eq!(written.steps[idx].reps_ref, Some(12));
    assert_eq!(written.steps[idx].duration_ref, None);
}

#[test]
fn activity_references_its_workout_like_a_device_recording() {
    let activity = parse_fixture("strength_1");
    let messages = activity
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let position = |num| messages.iter().position(|msg| msg.num == num).unwrap();

    assert!(position(MesgNum::SPORT) < position(MesgNum::WORKOUT));
    assert_eq!(
        position(MesgNum::TRAINING_FILE) + 1,
        position(MesgNum::WORKOUT)
    );
    assert!(position(MesgNum::WORKOUT) < position(MesgNum::RECORD));
}

#[test]
fn activity_set_without_duration_keeps_it_empty() {
    let mut activity = parse_fixture("strength_1");
    activity.steps[0].duration = None;

    let written = round_trip(&activity, "no_duration");

    assert_eq!(written.steps[0].duration, None);
    assert!(written.steps[1].duration.is_some());
}

#[test]
fn step_time_is_in_milliseconds_only_inside_the_fit_file() {
    let workout = Workout {
        id: 0,
        name: "Push".to_string(),
        enabled: true,
        notes: None,
        connect_id: None,
        connect_created_time: None,
        steps: vec![WorkoutStep::rest(0, 0, Some(90), None)],
        progression: true,
        zone: None,
        deleted: false,
    };
    let messages = workout
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let step = messages
        .iter()
        .find(|msg| msg.num == MesgNum::WORKOUT_STEP)
        .unwrap();

    assert_eq!(mesgdef::WorkoutStep::from(step).duration_value, 90_000);
}

#[test]
fn activity_duration_target_stays_in_seconds_after_a_round_trip() {
    let mut activity = parse_fixture("strength_1");
    let idx = activity
        .steps
        .iter()
        .position(|s| s.kind == StepType::Rest)
        .unwrap();
    activity.steps[idx].duration_ref = Some(90);

    assert_eq!(
        round_trip(&activity, "duration_ref").steps[idx].duration_ref,
        Some(90)
    );
}

#[test]
fn generic_exercise_survives_a_fit_round_trip() {
    let mut activity = parse_fixture("strength_1");
    let step = activity
        .steps
        .iter_mut()
        .find(|s| s.ex_cat.is_some())
        .unwrap();
    step.ex_cat = Some(13);
    step.ex_id = Some(GENERIC_EXERCISE_ID);
    let idx = step.idx;

    let written = round_trip(&activity, "generic");
    let step = written.steps.iter().find(|s| s.idx == idx).unwrap();

    assert_eq!(
        (step.ex_cat, step.ex_id),
        (Some(13), Some(GENERIC_EXERCISE_ID))
    );
}

fn workout_created(connect_created_time: Option<u32>) -> i64 {
    let workout = Workout {
        id: 0,
        name: "Push".to_string(),
        enabled: true,
        notes: None,
        connect_id: Some("1746212841".to_string()),
        connect_created_time,
        steps: vec![],
        progression: true,
        zone: None,
        deleted: false,
    };

    let id = FitWriter::from(&workout).file_id();
    mesgdef::FileId::from(&id)
        .time_created
        .unix_timestamp()
        .unwrap()
}

#[test]
fn workout_file_id_takes_the_connect_creation_time() {
    assert_eq!(workout_created(Some(1793401668)), 1793401668);
}

#[test]
fn workout_file_id_without_connect_creation_time_takes_now() {
    let before = chrono::Utc::now().timestamp();
    let created = workout_created(None);

    assert!((before..=chrono::Utc::now().timestamp()).contains(&created));
}

/// UTC timestamp of the local midnight of `day`, as plans store their date
fn plan_date(year: i32, month: u32, day: u32) -> u32 {
    let midnight = chrono::NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    chrono::Local
        .from_local_datetime(&midnight)
        .earliest()
        .unwrap()
        .timestamp() as u32
}

fn plan(
    date: u32,
    connect_id: Option<&str>,
    created: Option<u32>,
    activity: Option<u32>,
) -> WorkoutPlanning {
    WorkoutPlanning {
        date,
        workout: 1,
        activity,
        connect_id: None,
        deleted: false,
        workout_obj: Some(Workout {
            id: 1,
            name: "Progresion 2 - Torso".to_string(),
            enabled: true,
            notes: None,
            connect_id: connect_id.map(str::to_string),
            connect_created_time: created,
            steps: vec![],
            progression: true,
            zone: None,
            deleted: false,
        }),
    }
}

fn written_schedules(plans: Vec<WorkoutPlanning>) -> Vec<mesgdef::Schedule> {
    plans
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap()
        .iter()
        .map(mesgdef::Schedule::from)
        .collect()
}

#[test]
fn schedule_is_written_as_connect_does() {
    // Values of the Schedule.fit a device got from Connect for this plan
    let plans = vec![plan(
        plan_date(2026, 11, 16),
        Some("1746212841"),
        Some(1793401668),
        None,
    )];

    let schedules = written_schedules(plans);

    assert_eq!(schedules.len(), 1);
    let schedule = &schedules[0];
    assert_eq!(schedule.manufacturer, Manufacturer::GARMIN);
    assert_eq!(schedule.product, 65534);
    assert_eq!(schedule.serial_number, 1746212841);
    assert_eq!(schedule.time_created.0, 1162336068);
    assert_eq!(schedule.scheduled_time.0, 1163764800);
    assert_eq!(schedule.completed, Bool::FALSE);
    assert_eq!(schedule.r#type, typedef::Schedule::WORKOUT);
}

#[test]
fn fulfilled_plan_is_written_as_completed() {
    let date = plan_date(2026, 11, 16);
    let plans = vec![plan(
        date,
        Some("1746212841"),
        Some(1793401668),
        Some(date + 3600),
    )];

    assert_eq!(written_schedules(plans)[0].completed, Bool::TRUE);
}

#[test]
fn plan_without_connect_creation_time_is_left_out() {
    let date = plan_date(2026, 11, 16);
    let plans = vec![
        plan(date, None, None, None),
        plan(date, Some("1746212841"), None, None),
    ];

    assert!(written_schedules(plans).is_empty());
}

#[test]
fn schedule_file_key_follows_its_content() {
    let monday = vec![plan(plan_date(2026, 11, 16), Some("1"), Some(1), None)];
    let tuesday = vec![plan(plan_date(2026, 11, 17), Some("1"), Some(1), None)];

    assert_eq!(monday.file_type(), typedef::File::SCHEDULES);
    assert_ne!(monday.file_key(), tuesday.file_key());
    assert_ne!(Vec::<WorkoutPlanning>::new().file_key(), 0);
}

fn written_training_file(connect_created_time: Option<u32>) -> (Activity, mesgdef::TrainingFile) {
    let mut activity = parse_fixture("strength_1");
    activity.workout_obj = Some(Workout {
        id: 0,
        name: activity.name.clone(),
        enabled: true,
        notes: None,
        connect_id: Some("1746212841".to_string()),
        connect_created_time,
        steps: vec![],
        progression: true,
        zone: None,
        deleted: false,
    });
    let messages = activity
        .to_fit_messages(Languages::English, WeightUnit::Kilograms)
        .unwrap();
    let msg = messages
        .iter()
        .find(|msg| msg.num == MesgNum::TRAINING_FILE)
        .unwrap();
    let training_file = mesgdef::TrainingFile::from(msg);
    (activity, training_file)
}

#[test]
fn activity_points_to_the_workout_file_by_its_keys() {
    let (_, training_file) = written_training_file(Some(1793401668));

    assert_eq!(training_file.r#type, typedef::File::WORKOUT);
    assert_eq!(training_file.manufacturer, Manufacturer::GARMIN);
    assert_eq!(training_file.product, 65534);
    assert_eq!(training_file.serial_number, 1746212841);
    assert_eq!(training_file.time_created.0, 1162336068);
}

#[test]
fn activity_without_connect_creation_time_points_to_its_date() {
    let (activity, training_file) = written_training_file(None);

    assert_eq!(training_file.time_created.0, activity.date - 631_065_600);
}
