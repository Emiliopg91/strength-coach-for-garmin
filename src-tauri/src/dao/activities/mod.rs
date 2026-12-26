pub mod data;
pub mod device;
pub mod lap;
pub mod pending;
pub mod step;

use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{order_by::OrderBy, value::Value, where_clause::Where},
};
use serde::{Deserialize, Serialize};

use crate::{
    dao::{
        activities::{
            data::{ActivityData, ActivityDataRepository},
            lap::{ActivityLap, ActivityLapRepository},
            step::{ActivityStep, ActivityStepRepository},
        },
        devices::{self, Device},
        sports::sub_sport::{self, SubSport},
        workouts::{
            self, Workout, WorkoutRepository,
            entity::columns as workout_cols,
            planning::{WorkoutPlanningRepository, entity::columns as workout_planning_cols},
            step::{WorkoutStep, WorkoutStepRepository},
        },
    },
    dto::user::UserData,
    utils::time::local_midnight,
};

#[derive(Entity, Clone, Serialize, Deserialize)]
#[primary_key(date)]
#[index("name", (name))]
pub struct Activity {
    pub date: u32,
    pub name: String,
    pub total_elapsed_time: u32,
    /// Time the activity timer ran, without the pauses; the elapsed time for activities imported
    /// before it was kept
    pub timer_time: u32,
    pub active_time: u32,
    pub active_calories: u16,
    /// Calories burnt at rest during the activity; `None` for activities imported before it was kept
    pub metabolic_calories: Option<u16>,
    pub training_load: f32,
    /// Aerobic Training Effect (0-5); `None` for activities imported before it was kept
    pub aerobic_effect: Option<f32>,
    /// Anaerobic Training Effect (0-5); `None` for activities imported before it was kept
    pub anaerobic_effect: Option<f32>,
    /// Body Battery (5-100) as the activity started; `None` if the device didn't record it, if it was at
    /// its minimum all along, and for activities imported before it was kept
    pub body_battery_start: Option<u8>,
    /// Body Battery as the activity ended, known whenever the one at the start is
    pub body_battery_end: Option<u8>,
    pub device: Option<String>,
    pub workout: Option<u16>,
    pub sport: u8,
    pub sub_sport: u8,
    pub connect_id: Option<String>,
    pub feeling: Option<u8>,
    pub rpe: Option<u8>,
    pub distance: Option<f64>,
    pub notes: Option<String>,
    /// Kept and viewable, but left out of the strength stats
    pub hide_stats: bool,
    /// Kept and viewable, but left out of the progression report
    pub hide_report: bool,

    #[relationship((date, step::entity::columns::ACTIVITY))]
    pub steps: Vec<ActivityStep>,

    #[relationship((date, lap::entity::columns::ACTIVITY))]
    pub laps: Vec<ActivityLap>,

    #[relationship((device, devices::entity::columns::SERIAL))]
    pub device_obj: Option<Device>,

    #[relationship((date, data::entity::columns::ACTIVITY))]
    pub data: Option<ActivityData>,

    #[relationship((sport, sub_sport::entity::columns::SPORT),(sub_sport, sub_sport::entity::columns::ID))]
    pub sub_sport_obj: Option<SubSport>,

    #[relationship((workout, workouts::entity::columns::ID))]
    pub workout_obj: Option<Workout>,

    /// What its file tells of the user, to fill the profile with. Not stored
    #[transient]
    #[serde(skip)]
    pub user_data: UserData,
}

/// What tells the stored activities apart from new ones.
#[derive(Debug, Default)]
pub struct StoredActivities {
    pub dates: BTreeSet<u32>,
    /// Ids of those linked to Connect.
    pub connect_ids: BTreeSet<u64>,
}

impl Activity {
    /// Dates and Connect ids of every stored activity.
    pub async fn get_stored(conn: &Connection) -> rusqlite_orm::errors::Result<StoredActivities> {
        let mut stored = StoredActivities::default();
        for row in ActivityRepository::select()
            .columns(&[entity::columns::DATE, entity::columns::CONNECT_ID])
            .fetch_in(conn)
            .await?
        {
            stored
                .dates
                .insert(row.get_u32(entity::columns::DATE.as_ref()));
            stored.connect_ids.extend(
                row.get_text_nullable(entity::columns::CONNECT_ID.as_ref())
                    .and_then(|id| id.parse::<u64>().ok()),
            );
        }
        Ok(stored)
    }

    /// Connect activity id of the activity started at `date`, `None` if it isn't linked to one (or
    /// the stored id isn't a valid one).
    pub async fn get_connect_id(
        conn: &Connection,
        date: u32,
    ) -> rusqlite_orm::errors::Result<Option<u64>> {
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::CONNECT_ID])
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .fetch_one_in(conn)
            .await?
            .and_then(|row| row.get_text_nullable(entity::columns::CONNECT_ID.as_ref()))
            .and_then(|id| id.parse().ok()))
    }

    /// Perceived effort (1-10) of the activity at `date`, `None` if unset or there is no such activity.
    pub async fn get_rpe(conn: &Connection, date: u32) -> rusqlite_orm::errors::Result<Option<u8>> {
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::RPE])
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .fetch_one_in(conn)
            .await?
            .and_then(|row| row.get_u8_nullable(entity::columns::RPE.as_ref())))
    }

    /// Feeling (0-4) of the activity at `date`, `None` if unset or there is no such activity.
    pub async fn get_feeling(
        conn: &Connection,
        date: u32,
    ) -> rusqlite_orm::errors::Result<Option<u8>> {
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::FEELING])
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .fetch_one_in(conn)
            .await?
            .and_then(|row| row.get_u8_nullable(entity::columns::FEELING.as_ref())))
    }

    /// Whether the activity at `date` is left out of the stats, `None` if there is no such activity.
    pub async fn get_hide_stats(
        conn: &Connection,
        date: u32,
    ) -> rusqlite_orm::errors::Result<Option<bool>> {
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::HIDE_STATS])
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .fetch_one_in(conn)
            .await?
            .map(|row| row.get_bool(entity::columns::HIDE_STATS.as_ref())))
    }

    /// Activities newest first, filtered by the bounds and sport given.
    pub async fn get_activities(
        conn: &Connection,
        from: Option<i64>,
        to: Option<i64>,
        sport: Option<u8>,
        sub_sport: Option<u8>,
    ) -> rusqlite_orm::errors::Result<Vec<Activity>> {
        let mut select_builder =
            ActivityRepository::select().order_by(OrderBy::Desc(entity::columns::DATE));

        let mut conditions = Vec::new();
        if let Some(min_date) = from {
            conditions.push(Where::Gte(entity::columns::DATE, min_date.into()))
        }
        if let Some(max_date) = to {
            conditions.push(Where::Lte(entity::columns::DATE, max_date.into()))
        }
        if let Some(sport) = sport {
            conditions.push(Where::Eq(entity::columns::SPORT, sport.into()))
        }
        if let Some(sub_sport) = sub_sport {
            conditions.push(Where::Eq(entity::columns::SUB_SPORT, sub_sport.into()))
        }
        if !conditions.is_empty() {
            select_builder = select_builder.where_(Where::And(conditions))
        }

        select_builder.fetch_in(conn).await
    }

    /// Activities started at any of `dates`, unordered.
    pub async fn get_by_dates(
        conn: &Connection,
        dates: &[Value],
    ) -> rusqlite_orm::errors::Result<Vec<Activity>> {
        ActivityRepository::select()
            .where_(Where::In(entity::columns::DATE, dates.to_vec()))
            .fetch_in(conn)
            .await
    }

    /// Which of `dates` already have an activity.
    pub async fn get_existing_dates(
        conn: &Connection,
        dates: &[u32],
    ) -> rusqlite_orm::errors::Result<HashSet<u32>> {
        if dates.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::DATE])
            .where_(Where::In(
                entity::columns::DATE,
                dates.iter().map(|d| (*d).into()).collect(),
            ))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|row| row.get_u32(entity::columns::DATE.as_ref()))
            .collect())
    }

    /// Names of the activities started at any of `dates`, by date, within `from_to` if given.
    pub async fn get_names_by_dates(
        conn: &Connection,
        dates: &HashSet<u32>,
        from_to: Option<(u32, u32)>,
    ) -> rusqlite_orm::errors::Result<HashMap<u32, String>> {
        let mut conditions = vec![Where::In(
            entity::columns::DATE,
            dates.iter().map(|d| (*d).into()).collect(),
        )];
        if let Some((from, to)) = from_to {
            conditions.push(Where::Gte(entity::columns::DATE, from.into()));
            conditions.push(Where::Lte(entity::columns::DATE, to.into()));
        }

        Ok(ActivityRepository::select()
            .columns(&[entity::columns::DATE, entity::columns::NAME])
            .where_(Where::And(conditions))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|s| {
                (
                    s.get_u32(entity::columns::DATE.as_ref()),
                    s.get_text(entity::columns::NAME.as_ref()),
                )
            })
            .collect())
    }

    /// Activities recorded following a workout, newest first.
    pub async fn get_workout_activities(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<Activity>> {
        ActivityRepository::select()
            .where_(Where::NotNull(entity::columns::WORKOUT))
            .order_by(OrderBy::Desc(entity::columns::DATE))
            .fetch_in(conn)
            .await
    }

    /// Activities recorded following the workout `workout`, newest first.
    pub async fn get_by_workout(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Vec<Activity>> {
        ActivityRepository::select()
            .where_(Where::Eq(entity::columns::WORKOUT, workout.into()))
            .order_by(OrderBy::Desc(entity::columns::DATE))
            .fetch_in(conn)
            .await
    }

    /// The activity with its sets, laps, additional data and workout, `None` if it doesn't exist.
    pub async fn get_full(
        conn: &Connection,
        timestamp: u32,
    ) -> rusqlite_orm::errors::Result<Option<Activity>> {
        let Some(mut activity) = ActivityRepository::select_by_id_in(conn, timestamp).await? else {
            return Ok(None);
        };
        activity.fetch_steps_relationship_in(conn).await?;
        activity.fetch_laps_relationship_in(conn).await?;
        activity.fetch_data_relationship_in(conn).await?;
        if activity.workout.is_some() {
            activity.fetch_workout_obj_relationship_in(conn).await?;
        }
        Ok(Some(activity))
    }

    /// Name of the activity, `None` if it doesn't exist.
    pub async fn get_name(
        conn: &Connection,
        timestamp: u32,
    ) -> rusqlite_orm::errors::Result<Option<String>> {
        Ok(ActivityRepository::select_by_id_in(conn, timestamp)
            .await?
            .map(|activity| activity.name))
    }

    /// Deletes the activity started at `date` with its sets, laps and additional data; the plan it
    /// fulfilled is left pending again. Returns the number of activities deleted.
    pub async fn delete(conn: &Connection, date: u32) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::delete()
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .execute_in(conn)
            .await
    }

    /// Links the activity to its Garmin Connect activity.
    pub async fn set_connect_id(
        conn: &Connection,
        timestamp: u32,
        id: u64,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::update()
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .set(entity::columns::CONNECT_ID, id.into())
            .execute_in(conn)
            .await
    }

    /// Renames every activity of `activities` to `name`; returns the number of rows changed.
    pub async fn set_name(
        conn: &Connection,
        activities: &[u32],
        name: &str,
    ) -> rusqlite_orm::errors::Result<usize> {
        if activities.is_empty() {
            return Ok(0);
        }
        ActivityRepository::update()
            .set(entity::columns::NAME, name.into())
            .where_(Where::In(
                entity::columns::DATE,
                activities.iter().map(|s| (*s).into()).collect(),
            ))
            .execute_in(conn)
            .await
    }

    /// Inserts an activity with its sets, laps and additional data, creating its workout (and
    /// steps, if missing) when it carries one in `workout_obj`, whose id it then takes, and links
    /// it to the plan it fulfils. An activity without `workout_obj` keeps its `workout` as is. The
    /// workout is only stored if not in `handled_workouts` (ids by name) yet, so a batch must be
    /// inserted newest first. Child collections are restored on the activity after insertion.
    pub async fn insert_full(
        tx: &Transaction<'_>,
        activity: &mut Activity,
        handled_workouts: &mut HashMap<String, u16>,
    ) -> rusqlite_orm::errors::Result<()> {
        let mut series = std::mem::take(&mut activity.steps);
        let mut laps = std::mem::take(&mut activity.laps);
        let mut add_data = activity.data.take();

        // Once per batch: the caller hands the activities newest first, so the notes of the latest
        // activity of each workout win without updating them again for every older one
        if let Some(workout) = &activity.workout_obj {
            let id = match handled_workouts.get(&workout.name) {
                Some(id) => *id,
                None => {
                    let id = Self::store_workout(tx, workout).await?;
                    handled_workouts.insert(workout.name.clone(), id);
                    id
                }
            };
            activity.workout = Some(id);
        }

        ActivityRepository::insert()
            .item(activity)
            .execute_in(tx)
            .await?;

        if !series.is_empty() {
            let mut insert = ActivityStepRepository::insert();
            for serie in &mut series {
                insert = insert.item(serie);
            }
            insert.execute_in(tx).await?;
        }

        if let Some(additional_data) = &mut add_data {
            ActivityDataRepository::insert()
                .item(additional_data)
                .execute_in(tx)
                .await?;
        }

        if !laps.is_empty() {
            let mut insert = ActivityLapRepository::insert();
            for lap in &mut laps {
                insert = insert.item(lap)
            }
            insert.execute_in(tx).await?;
        }

        if let Some(workout) = activity.workout
            && let Some(plan_date) = local_midnight(activity.date as i64)
        {
            WorkoutPlanningRepository::update()
                .set(workout_planning_cols::ACTIVITY, activity.date.into())
                .where_(Where::And(vec![
                    Where::Eq(workout_planning_cols::DATE, plan_date.into()),
                    Where::Eq(workout_planning_cols::WORKOUT, workout.into()),
                    Where::Null(workout_planning_cols::ACTIVITY),
                    Where::Eq(workout_planning_cols::DELETED, false.into()),
                ]))
                .execute_in(tx)
                .await?;
        }

        activity.steps = series;
        activity.laps = laps;
        activity.data = add_data;

        Ok(())
    }

    /// Stores the workout recorded with an activity: updates the notes of the stored one with its
    /// name, if it has any, or creates it, and stores its steps if it has none yet. Only workouts read
    /// with their steps carry notes. Returns its id.
    async fn store_workout(
        tx: &Transaction<'_>,
        workout: &Workout,
    ) -> rusqlite_orm::errors::Result<u16> {
        let id = match Workout::get_id(tx, &workout.name).await? {
            Some(id) => {
                // Files written by the app carry no notes, which must not clear the stored ones
                if !workout.steps.is_empty() && workout.notes.is_some() {
                    WorkoutRepository::update()
                        .set(workout_cols::NOTES, workout.notes.clone().into())
                        .where_(Where::Eq(workout_cols::ID, id.into()))
                        .execute_in(tx)
                        .await?;
                }
                id
            }
            None => {
                let mut item = Workout {
                    id: 0,
                    name: workout.name.clone(),
                    enabled: workout.enabled,
                    notes: workout.notes.clone(),
                    steps: Vec::new(),
                    connect_id: None,
                    connect_created_time: None,
                    progression: true,
                    zone: None,
                    deleted: false,
                };
                WorkoutRepository::insert()
                    .item(&mut item)
                    .execute_in(tx)
                    .await?;
                item.id
            }
        };

        if !workout.steps.is_empty()
            && WorkoutStepRepository::count_by_workout_in(tx, id).await? == 0
        {
            let mut steps = workout.steps.clone();
            for step in &mut steps {
                step.workout = id;
            }
            WorkoutStep::insert_all(tx, &mut steps).await?;
        }

        Ok(id)
    }

    /// Notes of the activity at `date`, `None` if it has none or there is no such activity.
    pub async fn get_notes(
        conn: &Connection,
        date: u32,
    ) -> rusqlite_orm::errors::Result<Option<String>> {
        Ok(ActivityRepository::select()
            .columns(&[entity::columns::NOTES])
            .where_(Where::Eq(entity::columns::DATE, date.into()))
            .fetch_one_in(conn)
            .await?
            .and_then(|row| row.get_text_nullable(entity::columns::NOTES.as_ref())))
    }

    /// Stores the notes of a single activity. Blank notes are stored as `NULL`.
    pub async fn update_notes(
        conn: &Connection,
        timestamp: u32,
        notes: Option<&str>,
    ) -> rusqlite_orm::errors::Result<usize> {
        let notes = notes.filter(|n| !n.trim().is_empty()).map(str::to_string);
        ActivityRepository::update()
            .set(entity::columns::NOTES, notes.into())
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .execute_in(conn)
            .await
    }

    /// Sets the perceived effort (1-10) of the activity at `timestamp`; returns the number of rows changed.
    pub async fn set_rpe(
        conn: &Connection,
        timestamp: u32,
        rpe: Option<u8>,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::update()
            .set(entity::columns::RPE, rpe.into())
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .execute_in(conn)
            .await
    }

    /// Sets whether the activity at `timestamp` is left out of the stats; returns the number of
    /// rows changed.
    pub async fn set_hide_stats(
        conn: &Connection,
        timestamp: u32,
        hide: bool,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::update()
            .set(entity::columns::HIDE_STATS, hide.into())
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .execute_in(conn)
            .await
    }

    /// Sets whether the activity at `timestamp` is left out of the progression report; returns the
    /// number of rows changed.
    pub async fn set_hide_report(
        conn: &Connection,
        timestamp: u32,
        hide: bool,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::update()
            .set(entity::columns::HIDE_REPORT, hide.into())
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .execute_in(conn)
            .await
    }

    /// Sets the feeling (0-4) of the activity at `timestamp`; returns the number of rows changed.
    pub async fn set_feeling(
        conn: &Connection,
        timestamp: u32,
        feeling: Option<u8>,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityRepository::update()
            .set(entity::columns::FEELING, feeling.into())
            .where_(Where::Eq(entity::columns::DATE, timestamp.into()))
            .execute_in(conn)
            .await
    }
}
