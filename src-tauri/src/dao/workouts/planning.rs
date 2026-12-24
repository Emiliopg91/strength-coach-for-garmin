use std::collections::{HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

use crate::dao::workouts::{self, Workout, WorkoutRepository};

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
    /// Deleted, but with its schedule still to be removed from Connect
    pub deleted: bool,

    #[allow(dead_code)]
    #[relationship((workout, workouts::entity::columns::ID))]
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
                Where::Eq(entity::columns::DELETED, false.into()),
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
                Where::Eq(entity::columns::DELETED, false.into()),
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
                workouts::entity::columns::ID,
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
        WorkoutPlanningRepository::select()
            .where_(Where::Eq(entity::columns::DELETED, false.into()))
            .fetch_in(conn)
            .await
    }

    /// Every plan of `workout`, done or not.
    pub async fn get_by_workout(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Vec<WorkoutPlanning>> {
        WorkoutPlanningRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::WORKOUT, workout.into()),
                Where::Eq(entity::columns::DELETED, false.into()),
            ]))
            .fetch_in(conn)
            .await
    }

    /// The plan of `workout` on `date`, `None` if there is none.
    pub async fn get(
        conn: &Connection,
        date: u32,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Option<WorkoutPlanning>> {
        Ok(
            WorkoutPlanningRepository::select_by_id_in(conn, date, workout)
                .await?
                .filter(|plan| !plan.deleted),
        )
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
                Where::Eq(entity::columns::DELETED, false.into()),
            ]))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .fetch_one_in(conn)
            .await
    }

    /// Plans `workout` on `date`, unless it is already planned that day. Returns whether it was
    /// added. One deleted with its schedule still in Connect is taken back with it.
    pub async fn insert_or_ignore(
        conn: &Connection,
        date: u32,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<bool> {
        let restored = WorkoutPlanningRepository::update()
            .set(entity::columns::DELETED, false.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DATE, date.into()),
                Where::Eq(entity::columns::WORKOUT, workout.into()),
                Where::Eq(entity::columns::DELETED, true.into()),
            ]))
            .execute_in(conn)
            .await?;
        if restored > 0 {
            return Ok(true);
        }

        let mut item = WorkoutPlanning {
            date,
            workout,
            workout_obj: None,
            activity: None,
            connect_id: None,
            deleted: false,
        };

        WorkoutPlanningRepository::insert()
            .or_ignore()
            .item(&mut item)
            .execute_in(conn)
            .await
            .map(|rows| rows > 0)
    }

    /// Deletes the plan. If it is scheduled in Connect it's just flagged, which leaves it out of the
    /// other queries, until [`WorkoutPlanning::forget_schedule`].
    pub async fn remove(&self, conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        Self::remove_where(
            conn,
            vec![
                Where::Eq(entity::columns::DATE, self.date.into()),
                Where::Eq(entity::columns::WORKOUT, self.workout.into()),
            ],
        )
        .await
    }

    /// Deletes every plan of `workout`, as [`WorkoutPlanning::remove`] does.
    pub async fn remove_by_workout(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<()> {
        Self::remove_where(
            conn,
            vec![Where::Eq(entity::columns::WORKOUT, workout.into())],
        )
        .await
    }

    /// Deletes the plans matching `conditions` without a Connect schedule and flags the rest.
    async fn remove_where(
        conn: &Connection,
        conditions: Vec<Where<WorkoutPlanning>>,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutPlanningRepository::update()
            .set(entity::columns::DELETED, true.into())
            .where_(Where::And(conditions))
            .execute_in(conn)
            .await?;
        WorkoutPlanningRepository::delete()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DELETED, true.into()),
                Where::Null(entity::columns::CONNECT_ID),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Connect ids of the schedules of deleted plans, still to be removed from Connect.
    pub async fn get_deleted_schedules(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(WorkoutPlanningRepository::select()
            .where_(Where::Eq(entity::columns::DELETED, true.into()))
            .order_by(OrderBy::Asc(entity::columns::DATE))
            .order_by(OrderBy::Asc(entity::columns::WORKOUT))
            .fetch_in(conn)
            .await?
            .into_iter()
            .filter_map(|plan| plan.connect_id)
            .collect())
    }

    /// Deletes for good the deleted plan with the Connect schedule `connect_id`, already removed. If
    /// it was planned again meanwhile, it's left as not scheduled.
    pub async fn forget_schedule(
        conn: &Connection,
        connect_id: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutPlanningRepository::update()
            .set(entity::columns::CONNECT_ID, Option::<String>::None.into())
            .where_(Where::Eq(entity::columns::CONNECT_ID, connect_id.into()))
            .execute_in(conn)
            .await?;
        WorkoutPlanningRepository::delete()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DELETED, true.into()),
                Where::Null(entity::columns::CONNECT_ID),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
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
