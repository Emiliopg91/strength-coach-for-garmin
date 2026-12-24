use crate::{
    dto::{
        equipment::{LoadedExercise, LoadingIssue, LoadingIssueKind, WorkoutLoadingIssues},
        exercises::ProgressionSuggestion,
    },
    logic::{exercises, workouts},
    tests::plate_notes::{
        AB_WHEEL, App, CRUNCH, DEADLIFT, HAMMER_CURL, INCLINE_PRESS, SQUAT, TRICEPS,
    },
    utils::weight::from_kg,
};

impl App {
    async fn issues(&self, workout: u16) -> Vec<LoadingIssue> {
        workouts::get_workout_details(&self.pool, &self.settings, workout)
            .await
            .unwrap()
            .loading_issues
    }
}

fn keys(exercises: &[(u16, u16)]) -> Vec<LoadedExercise> {
    exercises
        .iter()
        .map(|&(ex_cat, ex_id)| LoadedExercise { ex_cat, ex_id })
        .collect()
}

fn weight_issue(
    exercise: (u16, u16),
    weight: f32,
    dumbbells: Option<u8>,
    nearest: &[f32],
    steps: &[u16],
) -> LoadingIssue {
    LoadingIssue {
        kind: LoadingIssueKind::Weight,
        exercises: keys(&[exercise]),
        weight: Some(weight),
        dumbbells,
        nearest: nearest.to_vec(),
        steps: steps.to_vec(),
    }
}

#[tokio::test]
async fn the_exercise_of_a_superset_that_cannot_be_loaded_is_told() {
    let app = App::new().await;
    for exercise in [HAMMER_CURL, TRICEPS] {
        app.load(exercise, Some(app.dumbbell), None, Some(1)).await;
    }
    app.load(CRUNCH, Some(app.dumbbell), None, Some(2)).await;
    let workout = app
        .program(&[&[(HAMMER_CURL, 18.0), (TRICEPS, 17.0), (CRUNCH, 17.0)]])
        .await;
    assert_eq!(
        app.issues(workout).await,
        [weight_issue(CRUNCH, 17.0, Some(2), &[16.0, 18.0], &[2])]
    );

    app.load(CRUNCH, Some(app.dumbbell), None, Some(1)).await;
    assert_eq!(app.issues(workout).await, []);
}

#[tokio::test]
async fn weights_out_of_reach_tell_the_closest_one_once_with_every_step() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    let workout = app
        .program(&[
            &[(DEADLIFT, 47.0)],
            &[(DEADLIFT, 47.0)],
            &[(DEADLIFT, 500.0)],
            &[(DEADLIFT, 4.0)],
            &[(AB_WHEEL, 25.0)],
            &[(AB_WHEEL, 0.4)],
            // Without weight there is nothing to load
            &[(DEADLIFT, 0.0), (AB_WHEEL, 0.0)],
        ])
        .await;
    assert_eq!(
        app.issues(workout).await,
        [
            weight_issue(DEADLIFT, 47.0, None, &[46.0, 48.0], &[0, 3]),
            // The bar with every plate on
            weight_issue(DEADLIFT, 500.0, None, &[132.0], &[6]),
            weight_issue(DEADLIFT, 4.0, None, &[6.0], &[9]),
            weight_issue(AB_WHEEL, 25.0, None, &[20.0], &[12]),
            weight_issue(AB_WHEEL, 0.4, None, &[1.2], &[15]),
        ]
    );
}

#[tokio::test]
async fn supersets_short_of_bars_or_plates_are_told() {
    let app = App::new().await;
    for exercise in [SQUAT, DEADLIFT] {
        app.load(exercise, Some(app.bar), None, None).await;
    }
    app.load(INCLINE_PRESS, Some(app.dumbbell), None, Some(2))
        .await;
    let workout = app
        .program(&[
            // Two loads for the only bar
            &[(SQUAT, 46.0), (DEADLIFT, 48.0)],
            // Every plate is already on the bar
            &[(DEADLIFT, 132.0), (INCLINE_PRESS, 44.0)],
        ])
        .await;
    assert_eq!(
        app.issues(workout).await,
        [
            LoadingIssue::of_superset(LoadingIssueKind::Bars, keys(&[SQUAT, DEADLIFT]), vec![0, 1]),
            LoadingIssue::of_superset(
                LoadingIssueKind::Plates,
                keys(&[DEADLIFT, INCLINE_PRESS]),
                vec![4, 5]
            ),
        ]
    );
}

#[tokio::test]
async fn steps_being_edited_are_checked_without_storing_them() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    let workout = app.program(&[&[(DEADLIFT, 46.0)]]).await;

    let mut steps = workouts::get_workout_details(&app.pool, &app.settings, workout)
        .await
        .unwrap()
        .steps;
    steps[0].weight = Some(470);
    assert_eq!(
        workouts::get_loading_issues(&app.pool, Some(app.zone), steps)
            .await
            .unwrap(),
        [weight_issue(DEADLIFT, 47.0, None, &[46.0, 48.0], &[0])]
    );
    assert_eq!(app.issues(workout).await, []);
}

#[tokio::test]
async fn suggestions_that_cannot_be_loaded_are_told_with_their_workout() {
    let app = App::new().await;
    app.load(DEADLIFT, Some(app.bar), None, None).await;
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    // The wheel can't be loaded either, but the suggestion isn't for it
    let workout = app
        .program(&[&[(DEADLIFT, 46.0)], &[(AB_WHEEL, 25.0)]])
        .await;

    let issues = async |weight, stall| {
        let suggestion = ProgressionSuggestion {
            weight: from_kg(weight),
            reps: 8,
            stall,
        };
        exercises::get_suggestion_loading_issues(&app.pool, DEADLIFT.0, DEADLIFT.1, suggestion)
            .await
            .unwrap()
    };
    let told = |issue| {
        vec![WorkoutLoadingIssues {
            workout: "Workout".to_string(),
            issues: vec![issue],
        }]
    };
    let nearest = [46.0, 48.0];
    assert_eq!(
        issues(47.0, false).await,
        told(weight_issue(DEADLIFT, 47.0, None, &nearest, &[0]))
    );
    assert_eq!(issues(48.0, false).await, []);
    // Already above it, so it wouldn't be changed
    assert_eq!(issues(45.0, false).await, []);
    assert_eq!(
        issues(45.0, true).await,
        told(weight_issue(DEADLIFT, 45.0, None, &[44.0, 46.0], &[0]))
    );

    app.set_status(workout, false).await;
    assert_eq!(issues(47.0, false).await, []);
}

#[tokio::test]
async fn bands_out_of_reach_tell_the_closest_totals() {
    let app = App::new().await;
    app.load_bands(AB_WHEEL, &[(25.0, 1), (15.0, 1)]).await;
    let workout = app
        .program(&[
            &[(AB_WHEEL, 20.0)],
            &[(AB_WHEEL, 50.0)],
            &[(AB_WHEEL, 40.0)],
        ])
        .await;
    assert_eq!(
        app.issues(workout).await,
        [
            weight_issue(AB_WHEEL, 20.0, None, &[15.0, 25.0], &[0]),
            weight_issue(AB_WHEEL, 50.0, None, &[40.0], &[3]),
        ]
    );
}

#[tokio::test]
async fn plates_without_a_bar_out_of_reach_tell_the_closest_weights() {
    let app = App::new().await;
    app.load_plates(AB_WHEEL, None).await;
    let workout = app
        .program(&[&[(AB_WHEEL, 250.0)], &[(AB_WHEEL, 0.5)]])
        .await;
    assert_eq!(
        app.issues(workout).await,
        [
            // Every plate there is
            weight_issue(AB_WHEEL, 250.0, None, &[126.0], &[0]),
            weight_issue(AB_WHEEL, 0.5, None, &[1.0], &[3]),
        ]
    );
}

#[tokio::test]
async fn adjustable_dumbbells_tell_the_closest_weights_that_can_be_selected() {
    let app = App::new().await;
    let adjustable = app.add_adjustable(&[500, 725, 1000]).await;
    app.load(CRUNCH, Some(adjustable), None, Some(2)).await;
    app.load(TRICEPS, Some(adjustable), None, Some(1)).await;
    let workout = app
        .program(&[
            &[(CRUNCH, 16.0)],
            &[(CRUNCH, 30.0)],
            // A single one of 7.25 kg isn't a weight an exercise can have
            &[(TRICEPS, 7.0)],
            // Two of 5 kg and then one of 10 kg, setting it again
            &[(CRUNCH, 10.0), (TRICEPS, 10.0)],
        ])
        .await;
    let issues = app.issues(workout).await;
    assert_eq!(issues[0].nearest, [14.5, 20.0]);
    assert_eq!(issues[0].dumbbells, Some(2));
    assert_eq!(issues[1].nearest, [20.0]);
    assert_eq!(issues[2].nearest, [5.0, 10.0]);
    assert_eq!(issues.len(), 3);
}

#[tokio::test]
async fn only_enabled_workouts_that_cannot_be_loaded_are_marked() {
    let app = App::new().await;
    let unloadable = async || workouts::get_unloadable_workouts(&app.pool).await.unwrap();
    for exercise in [SQUAT, DEADLIFT] {
        app.load(exercise, Some(app.bar), None, None).await;
    }
    app.load(AB_WHEEL, None, Some(app.vest), None).await;
    app.program_as("Loadable", &[&[(DEADLIFT, 46.0)], &[(AB_WHEEL, 20.0)]])
        .await;
    let weight = app.program_as("Weight", &[&[(DEADLIFT, 47.0)]]).await;
    // Each can be loaded on its own, but not both on the only bar
    let superset = app
        .program_as("Superset", &[&[(SQUAT, 46.0), (DEADLIFT, 48.0)]])
        .await;
    let ballast = app.program_as("Ballast", &[&[(AB_WHEEL, 25.0)]]).await;
    assert_eq!(unloadable().await, [weight, superset, ballast]);

    app.set_status(weight, false).await;
    assert_eq!(unloadable().await, [superset, ballast]);
}
