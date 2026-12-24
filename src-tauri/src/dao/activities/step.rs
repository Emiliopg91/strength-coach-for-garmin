use std::{
    borrow::Borrow,
    collections::{HashMap, HashSet},
};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{column_name::ColumnName, order_by::OrderBy, value::Value, where_clause::Where},
};
use serde::{Deserialize, Serialize};

use crate::dao::{
    activities::{ActivityRepository, entity::columns as activity_cols},
    exercises::{self, Exercise},
    workouts::step::{ONE_RM_WINDOW_WEEKS, StepType},
};
use crate::utils::{strength::estimate_1rm, weight::to_kg};

#[derive(Entity, Clone, Serialize, Deserialize)]
#[entity("activity_step")]
#[primary_key(activity, idx)]
#[index("activity", (activity))]
#[index("personal_records", (pr))]
#[index("activity_pr", (activity, pr))]
#[index("exercise", (ex_cat, ex_id))]
#[unique("exercise_personal_record", (ex_cat, ex_id), (pr=true))]
pub struct ActivityStep {
    pub activity: u32,
    pub idx: u8,
    #[column("exercise_category")]
    pub ex_cat: Option<u16>,
    #[column("exercise_id")]
    pub ex_id: Option<u16>,
    pub reps: Option<u16>,
    pub reps_ref: Option<u16>,
    /// In tenths of a kg
    #[serde(with = "crate::utils::weight::kg_opt")]
    pub weight: Option<u16>,
    /// In tenths of a kg
    #[serde(with = "crate::utils::weight::kg_opt")]
    pub weight_ref: Option<u16>,
    /// Whether it is the current personal record of its exercise
    pub pr: bool,
    /// Whether it was the personal record of its exercise as of its activity, even if beaten later
    pub was_pr: bool,
    /// Weight as a percentage of the estimated 1RM of its exercise as of the activity, `None`
    /// without one
    pub intensity: Option<u16>,
    /// 1RM estimated from the set as a percentage of the one of its exercise as of the activity
    pub performance: Option<u16>,
    pub duration: Option<u32>,
    pub duration_ref: Option<u32>,
    /// Seconds since the start of the activity the set started at, `None` in activities imported
    /// before it was stored
    pub start_offset: Option<u32>,
    pub kind: StepType,

    #[relationship((ex_cat, exercises::entity::columns::CATEGORY),(ex_id, exercises::entity::columns::ID))]
    #[allow(dead_code)]
    pub exercise: Option<Exercise>,
}

/// Seconds per repetition of the exercises never performed and the sets without exercise. The same as
/// in the estimate of the workouts (`WorkoutUtils.tsx`).
const DEFAULT_TIME_PER_REP: f32 = 4.5;

/// Personal records among the sets of an activity.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RecordFlags {
    /// Any is the current record of its exercise
    pub current: bool,
    /// Any was the record of its exercise when performed, even if beaten since
    pub past: bool,
}

/// Intensities of the sets of an activity summed, with how many sets have one, and the same of the
/// best performance of each of its exercises, to average them over any period.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PercentageTotals {
    pub intensity_sum: u32,
    pub intensity_sets: u32,
    pub performance_sum: u32,
    pub performance_exercises: u32,
}

/// Percentages of a set over the estimated 1RM of its exercise.
struct SetPercentages {
    activity: u32,
    idx: u8,
    intensity: u16,
    /// `None` without reps
    performance: Option<u16>,
}

/// Time and reps of an exercise up to an activity, included.
struct RepTimeTotal {
    activity: u32,
    time: u32,
    reps: u32,
}

/// Running totals of the timed sets of every exercise, oldest activity first.
#[derive(Default)]
pub struct RepTimes(HashMap<(u16, u16), Vec<RepTimeTotal>>);

impl RepTimes {
    /// Adds a set. They have to come by activity, oldest first.
    fn push(&mut self, exercise: (u16, u16), activity: u32, time: u32, reps: u32) {
        let totals = self.0.entry(exercise).or_default();
        match totals.last_mut() {
            Some(last) if last.activity == activity => {
                last.time += time;
                last.reps += reps;
            }
            last => {
                let (prev_time, prev_reps) = last.map_or((0, 0), |l| (l.time, l.reps));
                totals.push(RepTimeTotal {
                    activity,
                    time: prev_time + time,
                    reps: prev_reps + reps,
                });
            }
        }
    }

    /// Average time per repetition in whole seconds (at least one) over every activity, `None` if
    /// the exercise was never performed.
    pub fn average(&self, exercise: (u16, u16)) -> Option<u32> {
        Self::rep_time(self.0.get(&exercise)?.last())
    }

    /// Like `average`, only over the activities before `activity`.
    fn average_before(&self, exercise: (u16, u16), activity: u32) -> Option<u32> {
        let totals = self.0.get(&exercise)?;
        let previous = totals.partition_point(|t| t.activity < activity);
        Self::rep_time(totals[..previous].last())
    }

    fn rep_time(total: Option<&RepTimeTotal>) -> Option<u32> {
        total.map(|t| ((t.time as f32 / t.reps as f32).round() as u32).max(1))
    }
}

/// Sums of the sets of one activity, done and planned.
#[derive(Default, Clone, Copy)]
pub struct ActivityTotals {
    /// In kg
    pub volume: f32,
    /// In kg
    pub volume_ref: f32,
    pub reps: u32,
    pub reps_ref: u32,
    /// Estimated time, in seconds
    pub time_ref: f32,
}

/// Values of `(category, id)` keys, for a `Where::InMultiple` over the exercise columns.
/// A set competing for an exercise's personal record.
struct PrCandidate {
    weight: Option<u16>,
    reps: Option<u16>,
    activity: u32,
    idx: u8,
}

impl PrCandidate {
    /// Whether it beats `other` as a record: heavier, then more reps, then earlier (activity, then
    /// index). A missing weight or reps loses to any value, as in SQL's ordering.
    fn beats(&self, other: &Self) -> bool {
        self.weight
            .partial_cmp(&other.weight)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(self.reps.cmp(&other.reps))
            .then((other.activity, other.idx).cmp(&(self.activity, self.idx)))
            .is_gt()
    }
}

pub(crate) fn exercise_key_values(
    keys: impl IntoIterator<Item = impl Borrow<(u16, u16)>>,
) -> Vec<Vec<Value>> {
    keys.into_iter()
        .map(|key| {
            let (cat, id) = *key.borrow();
            vec![cat.into(), id.into()]
        })
        .collect()
}

/// Steps of the exercises.
fn of_exercises(exercises: &HashSet<(u16, u16)>) -> Where<ActivityStep> {
    Where::InMultiple(
        vec![entity::columns::EX_CAT, entity::columns::EX_ID],
        exercise_key_values(exercises),
    )
}

/// Steps of the activities that count for the stats (not hidden from them).
fn in_counted_activities() -> Where<ActivityStep> {
    Where::InSub(
        entity::columns::ACTIVITY,
        ActivityRepository::select()
            .columns(&[activity_cols::DATE])
            .where_(Where::Eq(activity_cols::HIDE_STATS, false.into()))
            .to_subquery(),
    )
}

/// Conditions of the steps of the activities within `[min_date, max_date]`, each bound optional.
fn in_dates(min_date: Option<i32>, max_date: Option<i32>) -> Vec<Where<ActivityStep>> {
    let min = min_date.map(|date| Where::Gte(entity::columns::ACTIVITY, date.into()));
    let max = max_date.map(|date| Where::Lte(entity::columns::ACTIVITY, date.into()));
    min.into_iter().chain(max).collect()
}

impl ActivityStep {
    /// Sets of the exercise in the activities counted for the stats, newest activity first and in
    /// order within each activity.
    pub async fn get_by_exercise(
        conn: &Connection,
        category: u16,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Vec<ActivityStep>> {
        ActivityStepRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::EX_CAT, category.into()),
                Where::Eq(entity::columns::EX_ID, id.into()),
                in_counted_activities(),
            ]))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .order_by(OrderBy::Asc(entity::columns::IDX))
            .fetch_in(conn)
            .await
    }

    /// Steps of every activity in `dates`, unordered.
    pub async fn get_by_activities(
        conn: &Connection,
        dates: &[Value],
    ) -> rusqlite_orm::errors::Result<Vec<ActivityStep>> {
        ActivityStepRepository::select()
            .where_(Where::In(entity::columns::ACTIVITY, dates.to_vec()))
            .fetch_in(conn)
            .await
    }

    /// The personal record set of every exercise that has one.
    pub async fn get_personal_records(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<ActivityStep>> {
        // Only exercise sets can hold a record; filtering by exercise lets SQLite scan the
        // partial ACTIVITY_STEP_EXERCISE_PR index, which holds just the records
        ActivityStepRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::PR, true.into()),
                Where::NotNull(entity::columns::EX_CAT),
                Where::NotNull(entity::columns::EX_ID),
            ]))
            .fetch_in(conn)
            .await
    }

    /// Keys of every exercise with some recorded set.
    pub async fn get_performed_exercises(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<HashSet<(u16, u16)>> {
        Ok(ActivityStepRepository::select()
            .distinct(&[entity::columns::EX_CAT, entity::columns::EX_ID])
            .fetch_in(conn)
            .await?
            .iter()
            .filter_map(|r| {
                r.get_u16_nullable(entity::columns::EX_CAT.as_ref())
                    .zip(r.get_u16_nullable(entity::columns::EX_ID.as_ref()))
            })
            .collect())
    }

    /// Exercises of the steps `idxs` of the activity; rest steps, without exercise, are skipped.
    pub async fn get_step_exercises(
        conn: &Connection,
        activity: u32,
        idxs: &[u8],
    ) -> rusqlite_orm::errors::Result<HashSet<(u16, u16)>> {
        Ok(ActivityStepRepository::select()
            .columns(&[entity::columns::EX_CAT, entity::columns::EX_ID])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::ACTIVITY, activity.into()),
                Where::In(
                    entity::columns::IDX,
                    idxs.iter().map(|idx| (*idx).into()).collect(),
                ),
            ]))
            .fetch_in(conn)
            .await?
            .iter()
            .filter_map(|row| {
                row.get_u16_nullable(entity::columns::EX_CAT.as_ref())
                    .zip(row.get_u16_nullable(entity::columns::EX_ID.as_ref()))
            })
            .collect())
    }

    /// Overwrites the exercise, reps and weight, done and targeted, of the step `idx` of the
    /// activity. Its intensity and performance are cleared until `update_percentages` computes
    /// the new ones, and its record flags until `update_prs` does: a record moved to another
    /// exercise would clash with the record of that one (`ACTIVITY_STEP_EXERCISE_PR`).
    pub async fn update_set(
        tx: &Transaction<'_>,
        activity: u32,
        idx: u8,
        exercise: (Option<u16>, Option<u16>),
        (reps, reps_ref): (Option<u16>, Option<u16>),
        (weight, weight_ref): (Option<u16>, Option<u16>),
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityStepRepository::update()
            .set(entity::columns::REPS, reps.into())
            .set(entity::columns::REPS_REF, reps_ref.into())
            .set(entity::columns::WEIGHT, weight.into())
            .set(entity::columns::WEIGHT_REF, weight_ref.into())
            .set(entity::columns::EX_CAT, exercise.0.into())
            .set(entity::columns::EX_ID, exercise.1.into())
            .set(entity::columns::INTENSITY, None::<u16>.into())
            .set(entity::columns::PERFORMANCE, None::<u16>.into())
            .set(entity::columns::PR, false.into())
            .set(entity::columns::WAS_PR, false.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::ACTIVITY, activity.into()),
                Where::Eq(entity::columns::IDX, idx.into()),
            ]))
            .execute_in(tx)
            .await
    }

    /// Maps every activity that has sets (within `[min_date, max_date]`, each bound optional) to
    /// whether any of them is a current personal record and whether any was one when performed.
    pub async fn get_set_flags(
        conn: &Connection,
        min_date: Option<i32>,
        max_date: Option<i32>,
    ) -> rusqlite_orm::errors::Result<HashMap<u32, RecordFlags>> {
        let mut select_builder = ActivityStepRepository::select().distinct(&[
            entity::columns::ACTIVITY,
            entity::columns::PR,
            entity::columns::WAS_PR,
        ]);

        // `where_` replaces the previous condition, so bounds must be combined in a single `And`
        let conditions = in_dates(min_date, max_date);
        if !conditions.is_empty() {
            select_builder = select_builder.where_(Where::And(conditions));
        }

        let mut flags: HashMap<u32, RecordFlags> = HashMap::new();
        for row in select_builder.fetch_in(conn).await? {
            let activity = row.get_u32(entity::columns::ACTIVITY.as_ref());
            let flags = flags.entry(activity).or_default();
            flags.current |= row.get_bool(entity::columns::PR.as_ref());
            flags.past |= row.get_bool(entity::columns::WAS_PR.as_ref());
        }
        Ok(flags)
    }

    /// Totals of the intensity of the sets and of the best performance of each exercise of every
    /// activity (within `[min_date, max_date]`, each bound optional), only of the activities with
    /// any. Only the best set of each exercise counts for the performance, so the fatigue of the
    /// sets after it doesn't lower it.
    pub async fn get_percentage_totals(
        conn: &Connection,
        min_date: Option<i32>,
        max_date: Option<i32>,
    ) -> rusqlite_orm::errors::Result<HashMap<u32, PercentageTotals>> {
        let mut conditions = in_dates(min_date, max_date);
        // Every set with performance has intensity too
        conditions.push(Where::NotNull(entity::columns::INTENSITY));

        let mut totals: HashMap<u32, PercentageTotals> = HashMap::new();
        let mut best_performances: HashMap<(u32, u16, u16), u16> = HashMap::new();
        for row in ActivityStepRepository::select()
            .columns(&[
                entity::columns::ACTIVITY,
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::INTENSITY,
                entity::columns::PERFORMANCE,
            ])
            .where_(Where::And(conditions))
            .fetch_in(conn)
            .await?
        {
            let activity = row.get_u32(entity::columns::ACTIVITY.as_ref());
            let totals = totals.entry(activity).or_default();
            totals.intensity_sum += u32::from(row.get_u16(entity::columns::INTENSITY.as_ref()));
            totals.intensity_sets += 1;
            if let Some(performance) = row.get_u16_nullable(entity::columns::PERFORMANCE.as_ref()) {
                // Sets with intensity always have an exercise
                let exercise = (
                    activity,
                    row.get_u16(entity::columns::EX_CAT.as_ref()),
                    row.get_u16(entity::columns::EX_ID.as_ref()),
                );
                let best = best_performances.entry(exercise).or_default();
                *best = (*best).max(performance);
            }
        }
        for ((activity, ..), performance) in best_performances {
            let totals = totals.entry(activity).or_default();
            totals.performance_sum += u32::from(performance);
            totals.performance_exercises += 1;
        }
        Ok(totals)
    }

    /// Number of current personal records, and of those already beaten, of every activity from `since`
    /// on that holds any.
    pub async fn get_pr_counts_since(
        conn: &Connection,
        since: i64,
    ) -> rusqlite_orm::errors::Result<HashMap<u32, (u16, u16)>> {
        let mut pr_counts: HashMap<u32, (u16, u16)> = HashMap::new();
        // Every current record was one when performed too
        for set in ActivityStepRepository::select()
            .columns(&[entity::columns::ACTIVITY, entity::columns::PR])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::WAS_PR, true.into()),
                Where::Gte(entity::columns::ACTIVITY, since.into()),
            ]))
            .fetch_in(conn)
            .await?
        {
            let (current, beaten) = pr_counts
                .entry(set.get_u32(entity::columns::ACTIVITY.as_ref()))
                .or_default();
            if set.get_bool(entity::columns::PR.as_ref()) {
                *current += 1;
            } else {
                *beaten += 1;
            }
        }
        Ok(pr_counts)
    }

    /// Number of exercise sets of every exercise performed in each activity from `since` on, among
    /// those counted for the stats, by exercise and then by activity.
    pub async fn get_exercise_set_counts_since(
        conn: &Connection,
        since: u32,
    ) -> rusqlite_orm::errors::Result<HashMap<(u16, u16), HashMap<u32, u32>>> {
        let mut counts: HashMap<(u16, u16), HashMap<u32, u32>> = HashMap::new();
        for set in ActivityStepRepository::select()
            .columns(&[
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::ACTIVITY,
            ])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
                Where::Gte(entity::columns::ACTIVITY, since.into()),
                Where::NotNull(entity::columns::EX_CAT),
                Where::NotNull(entity::columns::EX_ID),
                in_counted_activities(),
            ]))
            .fetch_in(conn)
            .await?
        {
            *counts
                .entry((
                    set.get_u16(entity::columns::EX_CAT.as_ref()),
                    set.get_u16(entity::columns::EX_ID.as_ref()),
                ))
                .or_default()
                .entry(set.get_u32(entity::columns::ACTIVITY.as_ref()))
                .or_default() += 1;
        }
        Ok(counts)
    }

    /// Exercise sets of the latest `n` activities counted for the stats of each exercise in `keys`,
    /// newest activity first and in order within each activity.
    pub async fn get_latest_exercise_sets(
        conn: &Connection,
        keys: &HashSet<(u16, u16)>,
        n: u8,
    ) -> rusqlite_orm::errors::Result<Vec<ActivityStep>> {
        if keys.is_empty() || n == 0 {
            return Ok(Vec::new());
        }

        // Activities of each exercise, newest first, keeping the first `n` of each: a per-exercise
        // limit would take a window function, which the query builder doesn't have
        let mut taken: HashMap<(u16, u16), u8> = HashMap::new();
        let latest: Vec<Vec<Value>> = ActivityStepRepository::select()
            .distinct(&[
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::ACTIVITY,
            ])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
                Where::InMultiple(
                    vec![entity::columns::EX_CAT, entity::columns::EX_ID],
                    exercise_key_values(keys),
                ),
                in_counted_activities(),
            ]))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
            .iter()
            .filter_map(|row| {
                let key = (
                    row.get_u16(entity::columns::EX_CAT.as_ref()),
                    row.get_u16(entity::columns::EX_ID.as_ref()),
                );
                let count = taken.entry(key).or_default();
                (*count < n).then(|| {
                    *count += 1;
                    let activity = row.get_u32(entity::columns::ACTIVITY.as_ref());
                    vec![key.0.into(), key.1.into(), activity.into()]
                })
            })
            .collect();
        if latest.is_empty() {
            return Ok(Vec::new());
        }

        ActivityStepRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
                Where::InMultiple(
                    vec![
                        entity::columns::EX_CAT,
                        entity::columns::EX_ID,
                        entity::columns::ACTIVITY,
                    ],
                    latest,
                ),
            ]))
            .order_by(OrderBy::Desc(entity::columns::ACTIVITY))
            .order_by(OrderBy::Asc(entity::columns::IDX))
            .fetch_in(conn)
            .await
    }

    /// Exercise sets of the exercises in `keys`, or of every exercise with `None`, performed in
    /// activities counted for the stats from `since` on, as `(exercise, weight, reps)`, a missing
    /// weight or reps counting as 0.
    pub async fn get_sets_since(
        conn: &Connection,
        keys: Option<&HashSet<(u16, u16)>>,
        since: u32,
    ) -> rusqlite_orm::errors::Result<Vec<((u16, u16), u16, u16)>> {
        let mut conditions = vec![
            Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
            Where::Gte(entity::columns::ACTIVITY, since.into()),
            Where::NotNull(entity::columns::EX_CAT),
            Where::NotNull(entity::columns::EX_ID),
            in_counted_activities(),
        ];
        if let Some(keys) = keys {
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            conditions.push(Where::InMultiple(
                vec![entity::columns::EX_CAT, entity::columns::EX_ID],
                exercise_key_values(keys),
            ));
        }

        Ok(ActivityStepRepository::select()
            .columns(&[
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::WEIGHT,
                entity::columns::REPS,
            ])
            .where_(Where::And(conditions))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| {
                (
                    (
                        row.get_u16(entity::columns::EX_CAT.as_ref()),
                        row.get_u16(entity::columns::EX_ID.as_ref()),
                    ),
                    row.get_u16_nullable(entity::columns::WEIGHT.as_ref())
                        .unwrap_or_default(),
                    row.get_u16_nullable(entity::columns::REPS.as_ref())
                        .unwrap_or_default(),
                )
            })
            .collect())
    }

    /// Pace over time of `exercises`, or of every exercise without them, from their timed sets in
    /// the activities counted for the stats.
    pub async fn get_rep_times(
        conn: &Connection,
        exercises: Option<&HashSet<(u16, u16)>>,
    ) -> rusqlite_orm::errors::Result<RepTimes> {
        let mut rep_times = RepTimes::default();
        if exercises.is_some_and(HashSet::is_empty) {
            return Ok(rep_times);
        }
        let mut conditions = vec![
            Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
            Where::NotNull(entity::columns::EX_CAT),
            Where::NotNull(entity::columns::EX_ID),
            Where::Gt(entity::columns::REPS, 0_u16.into()),
            Where::Gt(entity::columns::DURATION, 0_u32.into()),
            in_counted_activities(),
        ];
        if let Some(exercises) = exercises {
            conditions.push(Where::InMultiple(
                vec![entity::columns::EX_CAT, entity::columns::EX_ID],
                exercise_key_values(exercises),
            ));
        }
        for row in ActivityStepRepository::select()
            .columns(&[
                entity::columns::ACTIVITY,
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::REPS,
                entity::columns::DURATION,
            ])
            .where_(Where::And(conditions))
            .order_by(OrderBy::Asc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
        {
            rep_times.push(
                (
                    row.get_u16(entity::columns::EX_CAT.as_ref()),
                    row.get_u16(entity::columns::EX_ID.as_ref()),
                ),
                row.get_u32(entity::columns::ACTIVITY.as_ref()),
                row.get_u32(entity::columns::DURATION.as_ref()),
                u32::from(row.get_u16(entity::columns::REPS.as_ref())),
            );
        }
        Ok(rep_times)
    }

    /// Volume (reps by weight) and reps, done and planned, in every activity of the workout
    /// `workout` that has sets, with its estimated time: the planned times, and the planned reps at
    /// the pace their exercise had before the activity. What wasn't planned counts as it was done.
    pub async fn get_totals_by_activity(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<HashMap<u32, ActivityTotals>> {
        let series = ActivityStepRepository::select()
            .columns(&[
                entity::columns::ACTIVITY,
                entity::columns::REPS,
                entity::columns::WEIGHT,
                entity::columns::REPS_REF,
                entity::columns::WEIGHT_REF,
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::DURATION,
                entity::columns::DURATION_REF,
                entity::columns::KIND,
            ])
            .where_(Where::InSub(
                entity::columns::ACTIVITY,
                ActivityRepository::select()
                    .columns(&[activity_cols::DATE])
                    .where_(Where::Eq(activity_cols::WORKOUT, workout.into()))
                    .to_subquery(),
            ))
            .fetch_in(conn)
            .await?;

        // Only the history of the exercises done in them is needed
        let exercises: HashSet<(u16, u16)> = series
            .iter()
            .filter_map(|serie| {
                serie
                    .get_u16_nullable(entity::columns::EX_CAT.as_ref())
                    .zip(serie.get_u16_nullable(entity::columns::EX_ID.as_ref()))
            })
            .collect();
        let rep_times = Self::get_rep_times(conn, Some(&exercises)).await?;

        let mut totals_by_activity: HashMap<u32, ActivityTotals> = HashMap::new();
        for serie in &series {
            let activity = serie.get_u32(entity::columns::ACTIVITY.as_ref());
            let reps = serie
                .get_u16_nullable(entity::columns::REPS.as_ref())
                .unwrap_or_default();
            let reps_ref = serie
                .get_u16_nullable(entity::columns::REPS_REF.as_ref())
                .unwrap_or_default();
            let weight = to_kg(
                serie
                    .get_u16_nullable(entity::columns::WEIGHT.as_ref())
                    .unwrap_or_default(),
            );
            let weight_ref = to_kg(
                serie
                    .get_u16_nullable(entity::columns::WEIGHT_REF.as_ref())
                    .unwrap_or_default(),
            );

            let duration_ref = serie
                .get_int_nullable(entity::columns::DURATION_REF.as_ref())
                .filter(|d| *d > 0);
            let time_ref = if let Some(duration_ref) = duration_ref {
                duration_ref as f32
            } else if serie.get_text(entity::columns::KIND.as_ref()) == StepType::Rest.as_str() {
                serie
                    .get_int_nullable(entity::columns::DURATION.as_ref())
                    .unwrap_or_default() as f32
            } else {
                let rep_time = serie
                    .get_u16_nullable(entity::columns::EX_CAT.as_ref())
                    .zip(serie.get_u16_nullable(entity::columns::EX_ID.as_ref()))
                    .and_then(|exercise| rep_times.average_before(exercise, activity))
                    .map_or(DEFAULT_TIME_PER_REP, |t| t as f32);
                f32::from(if reps_ref > 0 { reps_ref } else { reps }) * rep_time
            };

            let totals = totals_by_activity.entry(activity).or_default();
            totals.volume += reps as f32 * weight;
            totals.volume_ref += reps_ref as f32 * weight_ref;
            totals.reps += reps as u32;
            totals.reps_ref += reps_ref as u32;
            totals.time_ref += time_ref;
        }
        Ok(totals_by_activity)
    }

    /// Recomputes the `pr` and `was_pr` flags of each affected exercise, going through its
    /// activities from the oldest to the newest. Only exercise sets of activities counted for the
    /// stats can hold a record: warmup, cooldown and other steps never do. Returns whether any of
    /// `activities` holds a new record.
    pub async fn update_prs(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
        activities: &[u32],
    ) -> rusqlite_orm::errors::Result<bool> {
        if exercises.is_empty() {
            return Ok(false);
        }

        // A single query for every set of the exercises; the records of each are picked here
        // (heaviest, then most reps, then earliest), as one query per exercise would
        let conditions = vec![
            Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
            Where::InMultiple(
                vec![entity::columns::EX_CAT, entity::columns::EX_ID],
                exercise_key_values(exercises),
            ),
            in_counted_activities(),
        ];
        // Successive records of each exercise, oldest first and one per activity at most: the last
        // one is the current record
        let mut records: HashMap<(u16, u16), Vec<PrCandidate>> = HashMap::new();
        for row in ActivityStepRepository::select()
            .columns(&[
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::WEIGHT,
                entity::columns::REPS,
                entity::columns::ACTIVITY,
                entity::columns::IDX,
            ])
            .where_(Where::And(conditions))
            .order_by(OrderBy::Asc(entity::columns::ACTIVITY))
            .order_by(OrderBy::Asc(entity::columns::IDX))
            .fetch_in(tx)
            .await?
        {
            let key = (
                row.get_u16(entity::columns::EX_CAT.as_ref()),
                row.get_u16(entity::columns::EX_ID.as_ref()),
            );
            let set = PrCandidate {
                weight: row.get_u16_nullable(entity::columns::WEIGHT.as_ref()),
                reps: row.get_u16_nullable(entity::columns::REPS.as_ref()),
                activity: row.get_u32(entity::columns::ACTIVITY.as_ref()),
                idx: row.get_u8(entity::columns::IDX.as_ref()),
            };
            let records = records.entry(key).or_default();
            match records.last_mut() {
                Some(last) if !set.beats(last) => {}
                // Beaten within the same activity, which only keeps its best set
                Some(last) if last.activity == set.activity => *last = set,
                _ => records.push(set),
            }
        }

        let step_key = |set: &PrCandidate| vec![set.activity.into(), set.idx.into()];
        let current: Vec<&PrCandidate> = records.values().filter_map(|r| r.last()).collect();
        let new_prs = current.iter().any(|pr| activities.contains(&pr.activity));
        let update_false_conditions = exercise_key_values(exercises);
        let current_keys: Vec<Vec<Value>> = current.into_iter().map(step_key).collect();
        let record_keys: Vec<Vec<Value>> = records.values().flatten().map(step_key).collect();

        // Cleared even when no exercise set is left, so a record never stays on another step kind
        ActivityStepRepository::update()
            .set(entity::columns::PR, false.into())
            .set(entity::columns::WAS_PR, false.into())
            .where_(Where::And(vec![
                Where::InMultiple(
                    vec![entity::columns::EX_CAT, entity::columns::EX_ID],
                    update_false_conditions,
                ),
                Where::Or(vec![
                    Where::Eq(entity::columns::PR, true.into()),
                    Where::Eq(entity::columns::WAS_PR, true.into()),
                ]),
            ]))
            .execute_in(tx)
            .await?;
        for (column, keys) in [
            (entity::columns::WAS_PR, record_keys),
            (entity::columns::PR, current_keys),
        ] {
            if !keys.is_empty() {
                ActivityStepRepository::update()
                    .set(column, true.into())
                    .where_(Where::InMultiple(
                        vec![entity::columns::ACTIVITY, entity::columns::IDX],
                        keys,
                    ))
                    .execute_in(tx)
                    .await?;
            }
        }

        Ok(new_prs)
    }

    /// Recomputes the intensity and the performance of every set of each affected exercise.
    pub async fn update_percentages(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
    ) -> rusqlite_orm::errors::Result<()> {
        let sets = Self::one_rm_percentages(tx, exercises).await?;
        Self::store_intensities(tx, exercises, &sets).await?;
        Self::store_performances(tx, exercises, &sets).await
    }

    /// Recomputes only the intensity, for the migration that added it: the performance came later.
    pub async fn update_intensities(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
    ) -> rusqlite_orm::errors::Result<()> {
        let sets = Self::one_rm_percentages(tx, exercises).await?;
        Self::store_intensities(tx, exercises, &sets).await
    }

    /// Recomputes only the performance, for the migration that added it.
    pub async fn update_performances(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
    ) -> rusqlite_orm::errors::Result<()> {
        let sets = Self::one_rm_percentages(tx, exercises).await?;
        Self::store_performances(tx, exercises, &sets).await
    }

    /// Weight (intensity) and estimated 1RM (performance) of every set of the exercises, as a
    /// percentage of the best 1RM estimated from its own activity and those of the
    /// `ONE_RM_WINDOW_WEEKS` before. Only exercise sets with weight of activities counted for the
    /// stats have them, and only those with reps have performance.
    async fn one_rm_percentages(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
    ) -> rusqlite_orm::errors::Result<Vec<SetPercentages>> {
        const WINDOW: u32 = ONE_RM_WINDOW_WEEKS * 7 * 24 * 3600;

        if exercises.is_empty() {
            return Ok(Vec::new());
        }
        let unilateral = Exercise::get_unilateral_keys(tx).await?;

        // Best estimated 1RM of each activity of each exercise, oldest first
        let mut one_rms: HashMap<(u16, u16), Vec<(u32, f32)>> = HashMap::new();
        let mut sets = Vec::new();
        for row in ActivityStepRepository::select()
            .columns(&[
                entity::columns::EX_CAT,
                entity::columns::EX_ID,
                entity::columns::WEIGHT,
                entity::columns::REPS,
                entity::columns::ACTIVITY,
                entity::columns::IDX,
            ])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::KIND, StepType::Exercise.into()),
                Where::Gt(entity::columns::WEIGHT, 0.into()),
                of_exercises(exercises),
                in_counted_activities(),
            ]))
            .order_by(OrderBy::Asc(entity::columns::ACTIVITY))
            .order_by(OrderBy::Asc(entity::columns::IDX))
            .fetch_in(tx)
            .await?
        {
            let key = (
                row.get_u16(entity::columns::EX_CAT.as_ref()),
                row.get_u16(entity::columns::EX_ID.as_ref()),
            );
            let weight = to_kg(row.get_u16(entity::columns::WEIGHT.as_ref()));
            let activity = row.get_u32(entity::columns::ACTIVITY.as_ref());
            let reps = row
                .get_u16_nullable(entity::columns::REPS.as_ref())
                .unwrap_or_default();
            let estimate =
                (reps > 0).then(|| estimate_1rm(weight, reps, unilateral.contains(&key)));
            if let Some(estimate) = estimate {
                let one_rms = one_rms.entry(key).or_default();
                match one_rms.last_mut() {
                    Some((date, best)) if *date == activity => *best = best.max(estimate),
                    _ => one_rms.push((activity, estimate)),
                }
            }
            sets.push((
                key,
                weight,
                estimate,
                activity,
                row.get_u8(entity::columns::IDX.as_ref()),
            ));
        }

        let mut percentages = Vec::new();
        for (key, weight, estimate, activity, idx) in sets {
            let since = activity.saturating_sub(WINDOW);
            let one_rm = one_rms
                .get(&key)
                .into_iter()
                .flatten()
                .filter(|(date, _)| (since..=activity).contains(date))
                .map(|(_, one_rm)| *one_rm)
                .fold(0.0, f32::max);
            if one_rm > 0.0 {
                let percentage = |kg: f32| (kg / one_rm * 100.0).round() as u16;
                percentages.push(SetPercentages {
                    activity,
                    idx,
                    intensity: percentage(weight),
                    performance: estimate.map(percentage),
                });
            }
        }
        Ok(percentages)
    }

    async fn store_intensities(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
        sets: &[SetPercentages],
    ) -> rusqlite_orm::errors::Result<()> {
        Self::store_percentages(tx, exercises, entity::columns::INTENSITY, sets, |s| {
            Some(s.intensity)
        })
        .await
    }

    async fn store_performances(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
        sets: &[SetPercentages],
    ) -> rusqlite_orm::errors::Result<()> {
        Self::store_percentages(tx, exercises, entity::columns::PERFORMANCE, sets, |s| {
            s.performance
        })
        .await
    }

    /// Replaces the percentage kept in `column` of every set of the exercises.
    async fn store_percentages(
        tx: &Transaction<'_>,
        exercises: &HashSet<(u16, u16)>,
        column: ColumnName<ActivityStep>,
        sets: &[SetPercentages],
        percentage: impl Fn(&SetPercentages) -> Option<u16>,
    ) -> rusqlite_orm::errors::Result<()> {
        if exercises.is_empty() {
            return Ok(());
        }

        // Cleared even when no exercise set is left, as the records
        ActivityStepRepository::update()
            .set(column, None::<u16>.into())
            .where_(Where::And(vec![
                of_exercises(exercises),
                Where::NotNull(column),
            ]))
            .execute_in(tx)
            .await?;

        // Sets by their percentage, to update each value at once
        let mut steps: HashMap<u16, Vec<Vec<Value>>> = HashMap::new();
        for set in sets {
            if let Some(percentage) = percentage(set) {
                steps
                    .entry(percentage)
                    .or_default()
                    .push(vec![set.activity.into(), set.idx.into()]);
            }
        }
        for (percentage, keys) in steps {
            ActivityStepRepository::update()
                .set(column, percentage.into())
                .where_(Where::InMultiple(
                    vec![entity::columns::ACTIVITY, entity::columns::IDX],
                    keys,
                ))
                .execute_in(tx)
                .await?;
        }
        Ok(())
    }
}
