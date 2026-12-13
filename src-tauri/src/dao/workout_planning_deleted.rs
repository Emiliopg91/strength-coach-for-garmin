use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

/// Schedule of a deleted plan that still has to be removed from Connect.
#[derive(Entity)]
#[entity("workout_planning_deleted")]
#[primary_key(connect_id)]
pub struct WorkoutPlanningDeleted {
    /// Connect schedule id the plan had.
    pub connect_id: String,
}

impl WorkoutPlanningDeleted {
    /// Ids of the schedules pending of removal.
    pub async fn get_ids(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(WorkoutPlanningDeletedRepository::select()
            .order_by(OrderBy::Asc(entity::columns::CONNECT_ID))
            .fetch_in(conn)
            .await?
            .into_iter()
            .map(|entry| entry.connect_id)
            .collect())
    }

    /// Queues the removal of the schedule `connect_id`.
    pub async fn add(conn: &Connection, connect_id: &str) -> rusqlite_orm::errors::Result<()> {
        WorkoutPlanningDeletedRepository::insert()
            .or_replace()
            .item(&mut WorkoutPlanningDeleted {
                connect_id: connect_id.to_string(),
            })
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Takes the schedule `connect_id`, already removed, off the queue.
    pub async fn remove(conn: &Connection, connect_id: &str) -> rusqlite_orm::errors::Result<()> {
        WorkoutPlanningDeletedRepository::delete()
            .where_(Where::Eq(entity::columns::CONNECT_ID, connect_id.into()))
            .execute_in(conn)
            .await
            .map(|_| ())
    }
}
