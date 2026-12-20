use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::where_clause::Where,
};

use crate::dao::{
    activity_step::{
        ActivityStepRepository, entity::columns as activity_step_cols, exercise_key_values,
    },
    exercise_category::{self, ExerciseCategory},
    muscle_exercise::{
        self, MuscleExercise, MuscleExerciseRepository, entity::columns as muscle_exercise_cols,
    },
    workout::{WorkoutRepository, entity::columns as workout_cols},
    workout_device::{WorkoutDeviceRepository, entity::columns as workout_device_cols},
    workout_step::{StepType, WorkoutStepRepository, entity::columns as workout_step_cols},
};

/// Id of the generic exercise of each category: what FIT files carry as an invalid exercise name.
pub const GENERIC_EXERCISE_ID: u16 = u16::MAX;

#[tauri_rs_ts_ipc::model]
#[derive(Clone, Entity)]
#[entity(hashable = true, comparable = true)]
#[primary_key(category, id)]
#[serde(rename_all = "camelCase")]
pub struct Exercise {
    pub category: u16,
    pub id: u16,
    pub unilateral: bool,
    pub progression: bool,
    pub reps: String,
    /// Progression increment, in tenths of a kg; crosses the IPC in kg
    #[serde(with = "crate::utils::weight::kg")]
    pub weight: u16,
    pub notes: Option<String>,
    pub name: String,
    /// Latest activity of the exercise when its progression suggestion was dismissed
    pub dismissed_progression: Option<u32>,

    #[relationship((category, exercise_category::entity::columns::ID))]
    pub exercise_category: Option<ExerciseCategory>,

    #[relationship((category, muscle_exercise::entity::columns::EX_CAT),(id, muscle_exercise::entity::columns::EX_ID))]
    pub muscles: Vec<MuscleExercise>,
}

impl Exercise {
    /// The exercises with the given `(category, id)` keys, with their category filled, by key, in
    /// two queries.
    pub async fn get_by_keys_with_category<'a>(
        conn: &Connection,
        keys: impl IntoIterator<Item = &'a (u16, u16)>,
    ) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), Exercise>> {
        let mut exercises: HashMap<(u16, u16), Exercise> = Exercise::get_by_keys(conn, keys)
            .await?
            .into_iter()
            .map(|e| ((e.category, e.id), e))
            .collect();

        let category_ids: BTreeSet<u16> = exercises.keys().map(|(cat, _)| *cat).collect();
        let categories: HashMap<u16, ExerciseCategory> =
            ExerciseCategory::get_by_ids(conn, &category_ids)
                .await?
                .into_iter()
                .map(|c| (c.id, c))
                .collect();
        for exercise in exercises.values_mut() {
            exercise.exercise_category = categories.get(&exercise.category).cloned();
        }
        Ok(exercises)
    }

    /// Keys of the exercises named by `(category name, exercise name)` pairs, such as
    /// `("BENCH_PRESS", "BARBELL_BENCH_PRESS")`, by pair, in two queries. The generic exercise of a
    /// category goes by an empty name. Pairs not in the catalog are left out.
    pub async fn get_keys_by_names<'a>(
        conn: &Connection,
        pairs: impl IntoIterator<Item = &'a (String, String)>,
    ) -> rusqlite_orm::errors::Result<HashMap<(String, String), (u16, u16)>> {
        let pairs: BTreeSet<&(String, String)> = pairs.into_iter().collect();
        let category_names: BTreeSet<&str> = pairs.iter().map(|(c, _)| c.as_str()).collect();
        let categories: HashMap<u16, String> =
            ExerciseCategory::get_by_names(conn, &category_names)
                .await?
                .into_iter()
                .map(|c| (c.id, c.name))
                .collect();
        if categories.is_empty() {
            return Ok(HashMap::new());
        }

        let names: BTreeSet<&str> = pairs.iter().map(|(_, n)| n.as_str()).collect();
        let exercises = ExerciseRepository::select()
            .where_(Where::And(vec![
                Where::In(
                    entity::columns::CATEGORY,
                    categories.keys().map(|id| (*id).into()).collect(),
                ),
                Where::In(
                    entity::columns::NAME,
                    names.iter().map(|name| (*name).into()).collect(),
                ),
            ]))
            .fetch_in(conn)
            .await?;

        Ok(exercises
            .into_iter()
            .filter_map(|e| {
                let pair = (categories.get(&e.category)?.clone(), e.name);
                pairs.contains(&&pair).then_some((pair, (e.category, e.id)))
            })
            .collect())
    }

    /// Notes of the exercises with the given `(category, id)` keys, for those that have any.
    pub async fn get_notes<'a>(
        conn: &Connection,
        keys: impl IntoIterator<Item = &'a (u16, u16)>,
    ) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), String>> {
        Ok(Exercise::get_by_keys(conn, keys)
            .await?
            .into_iter()
            .filter_map(|e| Some(((e.category, e.id), e.notes?)))
            .collect())
    }

    /// The exercise, `None` if it isn't in the catalog.
    pub async fn get(
        conn: &Connection,
        category: u16,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<Exercise>> {
        ExerciseRepository::select_by_id_in(conn, category, id).await
    }

    /// The exercise with its muscles.
    ///
    /// # Panics
    /// If the exercise isn't in the catalog.
    pub async fn get_with_muscles(
        conn: &Connection,
        category: u16,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Exercise> {
        let mut exercise = ExerciseRepository::select_by_id_in(conn, category, id)
            .await?
            .unwrap();
        exercise.fetch_muscles_relationship_in(conn).await?;
        Ok(exercise)
    }

    /// Every exercise in the catalog.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<Exercise>> {
        ExerciseRepository::select().fetch_in(conn).await
    }

    /// The exercises with the given `(category, id)` keys, unordered.
    pub async fn get_by_keys<'a>(
        conn: &Connection,
        keys: impl IntoIterator<Item = &'a (u16, u16)>,
    ) -> rusqlite_orm::errors::Result<Vec<Exercise>> {
        let keys = exercise_key_values(keys);
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        ExerciseRepository::select()
            .where_(Where::InMultiple(
                vec![entity::columns::CATEGORY, entity::columns::ID],
                keys,
            ))
            .fetch_in(conn)
            .await
    }

    /// The exercises programmed in the steps of the workout `name`.
    pub async fn get_by_workout(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Vec<Exercise>> {
        ExerciseRepository::select()
            .where_(Where::InMultipleSub(
                vec![entity::columns::CATEGORY, entity::columns::ID],
                WorkoutStepRepository::select()
                    .distinct(&[workout_step_cols::EX_CAT, workout_step_cols::EX_ID])
                    .where_(Where::Eq(workout_step_cols::WORKOUT, workout.into()))
                    .to_subquery(),
            ))
            .fetch_in(conn)
            .await
    }

    /// Fills the muscles of every exercise in a single query, instead of one per exercise as the
    /// relationship fetcher would.
    pub async fn fill_muscles(
        conn: &Connection,
        exercises: &mut [Exercise],
    ) -> rusqlite_orm::errors::Result<()> {
        if exercises.is_empty() {
            return Ok(());
        }

        let muscles = MuscleExerciseRepository::select()
            .where_(Where::InMultiple(
                vec![muscle_exercise_cols::EX_CAT, muscle_exercise_cols::EX_ID],
                exercise_key_values(exercises.iter().map(|e| (e.category, e.id))),
            ))
            .fetch_in(conn)
            .await?;
        Self::assign_muscles(exercises, muscles);
        Ok(())
    }

    /// Like `fill_muscles`, reading the muscles of every exercise: for the whole catalog, that is
    /// far cheaper than filtering by all of its keys.
    pub async fn fill_all_muscles(
        conn: &Connection,
        exercises: &mut [Exercise],
    ) -> rusqlite_orm::errors::Result<()> {
        let muscles = MuscleExerciseRepository::select().fetch_in(conn).await?;
        Self::assign_muscles(exercises, muscles);
        Ok(())
    }

    fn assign_muscles(exercises: &mut [Exercise], muscles: Vec<MuscleExercise>) {
        let mut by_exercise: HashMap<(u16, u16), Vec<MuscleExercise>> = HashMap::new();
        for muscle in muscles {
            by_exercise
                .entry((muscle.ex_cat, muscle.ex_id))
                .or_default()
                .push(muscle);
        }

        for exercise in exercises {
            exercise.muscles = by_exercise
                .remove(&(exercise.category, exercise.id))
                .unwrap_or_default();
        }
    }

    /// Exercises with progression enabled that could have a suggestion: performed at least once
    /// and programmed in an enabled workout with progression. Prunes the catalog in SQL so the per-exercise checks
    /// only run for the handful of exercises actually in use.
    pub async fn get_progression_candidates(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<Exercise>> {
        let performed = ActivityStepRepository::select()
            .distinct(&[activity_step_cols::EX_CAT, activity_step_cols::EX_ID])
            .where_(Where::Eq(
                activity_step_cols::KIND,
                StepType::Exercise.into(),
            ))
            .to_subquery();
        let programmed = WorkoutStepRepository::select()
            .distinct(&[workout_step_cols::EX_CAT, workout_step_cols::EX_ID])
            .where_(Where::And(vec![
                Where::Eq(workout_step_cols::KIND, StepType::Exercise.into()),
                Where::InSub(
                    workout_step_cols::WORKOUT,
                    WorkoutRepository::select()
                        .columns(&[workout_cols::ID])
                        .where_(Where::And(vec![
                            Where::Eq(workout_cols::ENABLED, true.into()),
                            Where::Eq(workout_cols::PROGRESSION, true.into()),
                        ]))
                        .to_subquery(),
                ),
            ]))
            .to_subquery();
        let key = || vec![entity::columns::CATEGORY, entity::columns::ID];
        ExerciseRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::PROGRESSION, true.into()),
                Where::InMultipleSub(key(), performed),
                Where::InMultipleSub(key(), programmed),
            ]))
            .fetch_in(conn)
            .await
    }

    /// Keys of the exercises performed one side at a time. Reads only the columns it needs, as the
    /// migrations computing intensities run before later ones add theirs.
    pub async fn get_unilateral_keys(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<HashSet<(u16, u16)>> {
        Ok(ExerciseRepository::select()
            .columns(&[entity::columns::CATEGORY, entity::columns::ID])
            .where_(Where::Eq(entity::columns::UNILATERAL, true.into()))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| {
                (
                    row.get_u16(entity::columns::CATEGORY.as_ref()),
                    row.get_u16(entity::columns::ID.as_ref()),
                )
            })
            .collect())
    }

    /// Marks the exercise as performed one side at a time, or not.
    pub async fn set_unilateral(
        conn: &Connection,
        category: u16,
        id: u16,
        value: bool,
    ) -> rusqlite_orm::errors::Result<()> {
        ExerciseRepository::update()
            .set(entity::columns::UNILATERAL, value.into())
            .where_(by_key(category, id))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Enables or disables progression suggestions for the exercise.
    pub async fn set_progression(
        conn: &Connection,
        category: u16,
        id: u16,
        value: bool,
    ) -> rusqlite_orm::errors::Result<()> {
        ExerciseRepository::update()
            .set(entity::columns::PROGRESSION, value.into())
            .where_(by_key(category, id))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Hides the progression suggestion of the exercise until it has an activity newer than
    /// `activity`, or shows it again with `None`.
    pub async fn set_dismissed_progression(
        conn: &Connection,
        category: u16,
        id: u16,
        activity: Option<u32>,
    ) -> rusqlite_orm::errors::Result<()> {
        ExerciseRepository::update()
            .set(entity::columns::DISMISSED_PROGRESSION, activity.into())
            .where_(by_key(category, id))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Stores the rep range (e.g. `8-10-12`) and weight increment used to suggest progressions.
    /// The suggestion they change is no longer dismissed.
    pub async fn set_progression_parameters(
        conn: &Connection,
        category: u16,
        id: u16,
        reps: String,
        weight: u16,
    ) -> rusqlite_orm::errors::Result<()> {
        ExerciseRepository::update()
            .set(entity::columns::REPS, reps.into())
            .set(entity::columns::WEIGHT, weight.into())
            .set(entity::columns::DISMISSED_PROGRESSION, None::<u32>.into())
            .where_(by_key(category, id))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Stores the exercise notes and queues for upload the workouts inheriting them, those with
    /// progression. Returns every workout inheriting the notes.
    pub async fn update_notes(
        tx: &Transaction<'_>,
        category: u16,
        id: u16,
        notes: Option<String>,
    ) -> rusqlite_orm::errors::Result<Vec<u16>> {
        ExerciseRepository::update()
            .set(entity::columns::NOTES, notes.into())
            .where_(by_key(category, id))
            .execute_in(tx)
            .await?;

        let workouts: Vec<u16> = WorkoutStepRepository::select()
            .distinct(&[workout_step_cols::WORKOUT])
            .where_(Where::And(vec![
                Where::Eq(workout_step_cols::EX_CAT, category.into()),
                Where::Eq(workout_step_cols::EX_ID, id.into()),
                Where::Or(vec![
                    Where::Null(workout_step_cols::NOTES),
                    Where::Eq(workout_step_cols::NOTES, "".into()),
                ]),
                Where::InSub(
                    workout_step_cols::WORKOUT,
                    WorkoutRepository::select()
                        .columns(&[workout_cols::ID])
                        .where_(Where::Eq(workout_cols::PROGRESSION, true.into()))
                        .to_subquery(),
                ),
            ]))
            .fetch_in(tx)
            .await?
            .iter()
            .map(|r| r.get_u16(workout_step_cols::WORKOUT.as_ref()))
            .collect();

        if !workouts.is_empty() {
            // On a disabled workout `pending` means deletion from the device; enabling it queues
            // the upload
            WorkoutDeviceRepository::update()
                .set(workout_device_cols::PENDING, true.into())
                .where_(Where::And(vec![
                    Where::In(
                        workout_device_cols::WORKOUT,
                        workouts.iter().map(|w| (*w).into()).collect(),
                    ),
                    Where::InSub(
                        workout_device_cols::WORKOUT,
                        WorkoutRepository::select()
                            .distinct(&[workout_cols::ID])
                            .where_(Where::Eq(workout_cols::ENABLED, true.into()))
                            .to_subquery(),
                    ),
                ]))
                .execute_in(tx)
                .await?;
        }

        Ok(workouts)
    }
}

/// Condition matching the exercise with that key.
fn by_key(category: u16, id: u16) -> Where<Exercise> {
    Where::And(vec![
        Where::Eq(entity::columns::CATEGORY, category.into()),
        Where::Eq(entity::columns::ID, id.into()),
    ])
}
