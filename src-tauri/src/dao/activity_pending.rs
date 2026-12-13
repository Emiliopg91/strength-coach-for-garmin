use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::{order_by::OrderBy, where_clause::Where},
};

/// Activity whose download failed, to ask for it again on the next import from its origin.
#[derive(Entity)]
#[entity("activity_pending")]
#[primary_key(device, activity)]
pub struct ActivityPending {
    /// Origin: serial of the watch plugged in by USB, or of the Connect pseudo-device.
    pub device: String,
    /// File name on the watch, or activity id on Connect.
    pub activity: String,
}

impl ActivityPending {
    /// Activities pending of download from the device `serial`.
    pub async fn get(conn: &Connection, serial: &str) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(ActivityPendingRepository::select()
            .columns(&[entity::columns::ACTIVITY])
            .where_(Where::Eq(entity::columns::DEVICE, serial.into()))
            .order_by(OrderBy::Asc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|r| r.get_text(entity::columns::ACTIVITY.as_ref()))
            .collect())
    }

    /// Leaves `activities` as the only ones pending of download from the device `serial`.
    pub async fn replace(
        tx: &Transaction<'_>,
        serial: &str,
        activities: &[String],
    ) -> rusqlite_orm::errors::Result<()> {
        ActivityPendingRepository::delete()
            .where_(Where::Eq(entity::columns::DEVICE, serial.into()))
            .execute_in(tx)
            .await?;
        if activities.is_empty() {
            return Ok(());
        }

        let mut entries: Vec<ActivityPending> = activities
            .iter()
            .map(|activity| ActivityPending {
                device: serial.to_string(),
                activity: activity.clone(),
            })
            .collect();
        let mut insert = ActivityPendingRepository::insert().or_replace();
        for entry in &mut entries {
            insert = insert.item(entry);
        }
        insert.execute_in(tx).await?;
        Ok(())
    }
}
