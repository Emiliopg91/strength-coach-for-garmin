use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::Connection,
    types::{order_by::OrderBy, where_clause::Where},
};

/// Edit of an activity to be sent to a device: Connect gets its sets, notes, perceived effort and
/// feeling, the device that recorded it a regenerated `.fit` file.
#[derive(Entity)]
#[entity("activity_device")]
#[primary_key(activity, device)]
#[index("device",(device))]
pub struct ActivityDevice {
    pub activity: u32,
    pub device: String,
    pub pending: bool,
}

impl ActivityDevice {
    /// Queues the activity for each of `devices`, replacing their entries if any.
    pub async fn set_pending(
        conn: &Connection,
        activity: u32,
        devices: &[String],
    ) -> rusqlite_orm::errors::Result<()> {
        if devices.is_empty() {
            return Ok(());
        }
        let mut entries: Vec<ActivityDevice> = devices
            .iter()
            .map(|device| ActivityDevice {
                activity,
                device: device.clone(),
                pending: true,
            })
            .collect();
        let mut insert = ActivityDeviceRepository::insert().or_replace();
        for entry in &mut entries {
            insert = insert.item(entry);
        }
        insert.execute_in(conn).await?;
        Ok(())
    }

    /// Activities queued for the device `serial`, oldest first.
    pub async fn get_pending(
        conn: &Connection,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<Vec<u32>> {
        Ok(ActivityDeviceRepository::select()
            .columns(&[entity::columns::ACTIVITY])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DEVICE, serial.into()),
                Where::Eq(entity::columns::PENDING, true.into()),
            ]))
            .order_by(OrderBy::Asc(entity::columns::ACTIVITY))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|r| r.get_u32(entity::columns::ACTIVITY.as_ref()))
            .collect())
    }

    /// Takes the activity off the queue of the device.
    pub async fn clear_pending(
        conn: &Connection,
        activity: u32,
        device: &str,
    ) -> rusqlite_orm::errors::Result<usize> {
        ActivityDeviceRepository::update()
            .set(entity::columns::PENDING, false.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::ACTIVITY, activity.into()),
                Where::Eq(entity::columns::DEVICE, device.into()),
            ]))
            .execute_in(conn)
            .await
    }
}
