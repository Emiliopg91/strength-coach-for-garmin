use std::collections::{HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

use crate::dao::workout::{self, Workout, WorkoutRepository};

#[derive(Entity)]
#[entity("workout_planning")]
#[primary_key(date, workout)]
#[index("date", (date))]
#[index("activity", (activity))]
pub struct WorkoutPlanning {
    pub date: u32,
    pub workout: u16,
    /// Activity that fulfilled this plan; set to NULL by the DB if that activity is deleted
    pub activity: Option<u32>,
    pub connect_id: Option<String>,

    #[allow(dead_code)]
    #[relationship((workout, workout::entity::columns::ID))]
    pub workout_obj: Option<Workout>,
}

impl WorkoutPlanning {
    /// Plans from `from` on, not done yet, that still have to be uploaded to Connect.
    pub async fn get_pending_connect(
        conn: &rusqlite_orm::rusqlite::Connection,
        from: u32,
    ) -> rusqlite_orm::errors::Result<Vec<(u32, u16)>> {
        Ok(WorkoutPlanningRepository::select()
            .where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Null(entity::columns::ACTIVITY),
                Where::Null(entity::columns::CONNECT_ID),
            ]))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .order_by(OrderBy::Asc(entity::columns::WORKOUT))
            .fetch_in(conn)
            .await?
            .into_iter()
            .map(|e| (e.date, e.workout))
            .collect())
    }

    /// Plans dated in `[from, to)`, by date and workout, with their workout loaded.
    pub async fn get_between(
        conn: &rusqlite_orm::rusqlite::Connection,
        from: u32,
        to: u32,
    ) -> rusqlite_orm::errors::Result<Vec<WorkoutPlanning>> {
        let mut plans = WorkoutPlanningRepository::select()
            .where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Lt(entity::columns::DATE, to.into()),
            ]))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .order_by(OrderBy::Asc(entity::columns::WORKOUT))
            .fetch_in(conn)
            .await?;
        if plans.is_empty() {
            return Ok(plans);
        }

        // Their workouts in a single query, instead of one per plan as the relationship fetcher would
        let ids: HashSet<u16> = plans.iter().map(|plan| plan.workout).collect();
        let workouts: HashMap<u16, Workout> = WorkoutRepository::select()
            .where_(Where::In(
                workout::entity::columns::ID,
                ids.into_iter().map(Into::into).collect(),
            ))
            .fetch_in(conn)
            .await?
            .into_iter()
            .map(|workout| (workout.id, workout))
            .collect();
        for plan in &mut plans {
            plan.workout_obj = workouts.get(&plan.workout).cloned();
        }
        Ok(plans)
    }

    /// Every plan.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<WorkoutPlanning>> {
        WorkoutPlanningRepository::select().fetch_in(conn).await
    }

    /// Every plan of `workout`, done or not.
    pub async fn get_by_workout(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Vec<WorkoutPlanning>> {
        WorkoutPlanningRepository::select()
            .where_(Where::Eq(entity::columns::WORKOUT, workout.into()))
            .fetch_in(conn)
            .await
    }

    /// The plan of `workout` on `date`, `None` if there is none.
    pub async fn get(
        conn: &Connection,
        date: u32,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Option<WorkoutPlanning>> {
        WorkoutPlanningRepository::select_by_id_in(conn, date, workout).await
    }

    /// The earliest plan not done yet from `from` on.
    pub async fn get_next(
        conn: &Connection,
        from: Option<u32>,
    ) -> rusqlite_orm::errors::Result<Option<WorkoutPlanning>> {
        WorkoutPlanningRepository::select()
            .where_(Where::And(vec![
                Where::Gte(entity::columns::DATE, from.into()),
                Where::Null(entity::columns::ACTIVITY),
            ]))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .fetch_one_in(conn)
            .await
    }

    /// Plans `workout` on `date`, unless it is already planned that day. Returns whether it was
    /// added.
    pub async fn insert_or_ignore(
        conn: &Connection,
        date: u32,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<bool> {
        let mut item = WorkoutPlanning {
            date,
            workout,
            workout_obj: None,
            activity: None,
            connect_id: None,
        };

        WorkoutPlanningRepository::insert()
            .or_ignore()
            .item(&mut item)
            .execute_in(conn)
            .await
            .map(|rows| rows > 0)
    }

    /// Stores the Connect schedule id of the plan of `workout` on `date`.
    pub async fn set_schedule_id(
        conn: &Connection,
        date: u32,
        workout: u16,
        schedule_id: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutPlanningRepository::update()
            .set(entity::columns::CONNECT_ID, schedule_id.to_string().into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DATE, date.into()),
                Where::Eq(entity::columns::WORKOUT, workout.into()),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
    }
}
