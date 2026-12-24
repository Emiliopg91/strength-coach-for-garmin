use std::collections::{HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{
        Connection, ToSql,
        types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef},
    },
    types::{order_by::OrderBy, value::Value, where_clause::Where},
};

use crate::{
    dao::{
        devices::{DeviceRepository, entity::columns as device_cols},
        workouts::{WorkoutRepository, entity::columns as workout_cols},
    },
    utils::constants,
};

/// What is left to do with the copy of a workout on a device or in Connect. Stored as its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceStatus {
    /// Nothing: it's up to date or, if the workout is disabled, already deleted
    Ok = 0,
    PendingUpload = 1,
    PendingDelete = 2,
}

impl ToSql for DeviceStatus {
    fn to_sql(&self) -> rusqlite_orm::rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(*self as i64))
    }
}

impl FromSql for DeviceStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            0 => Ok(DeviceStatus::Ok),
            1 => Ok(DeviceStatus::PendingUpload),
            2 => Ok(DeviceStatus::PendingDelete),
            other => Err(FromSqlError::OutOfRange(other)),
        }
    }
}

impl From<DeviceStatus> for Value {
    fn from(value: DeviceStatus) -> Self {
        Value::Int64(value as i64)
    }
}

#[derive(Entity)]
#[entity("workout_device")]
#[primary_key(workout, device)]
#[index("device",(device))]
pub struct WorkoutDevice {
    pub workout: u16,
    pub device: String,
    pub status: DeviceStatus,
    /// Name the workout had when last sent to the device, if renamed since: its file there is
    /// still named after it and has to be deleted before the next push
    pub previous_name: Option<String>,
}

impl WorkoutDevice {
    pub fn new(workout: u16, device: &str, status: DeviceStatus) -> Self {
        Self {
            workout,
            device: device.to_string(),
            status,
            previous_name: None,
        }
    }

    /// Records in `workout_device` the status of each of `workouts` in Connect.
    /// The upserts are idempotent, so a partial run (several statements for a huge list) is harmless.
    pub async fn set_connect_status(
        conn: &rusqlite_orm::rusqlite::Connection,
        workouts: &[u16],
        status: DeviceStatus,
    ) -> rusqlite_orm::errors::Result<()> {
        if workouts.is_empty() {
            return Ok(());
        }
        let mut insert = WorkoutDeviceRepository::insert().or_replace();
        let mut entries: Vec<WorkoutDevice> = workouts
            .iter()
            .map(|workout| WorkoutDevice::new(*workout, constants::CONNECT_DEVICE_SERIAL, status))
            .collect();
        for entry in &mut entries {
            insert = insert.item(entry);
        }
        insert.execute_in(conn).await?;
        Ok(())
    }

    /// Queues `workouts` again for every device that has them, Connect aside, leaving out the
    /// disabled ones, which aren't kept on devices: enabling them queues their upload.
    pub async fn requeue_on_devices(
        conn: &rusqlite_orm::rusqlite::Connection,
        workouts: &[u16],
    ) -> rusqlite_orm::errors::Result<()> {
        if workouts.is_empty() {
            return Ok(());
        }
        WorkoutDeviceRepository::update()
            .set(entity::columns::STATUS, DeviceStatus::PendingUpload.into())
            .where_(Where::And(vec![
                Where::In(
                    entity::columns::WORKOUT,
                    workouts.iter().map(|w| (*w).into()).collect(),
                ),
                Where::InSub(
                    entity::columns::WORKOUT,
                    WorkoutRepository::select()
                        .columns(&[workout_cols::ID])
                        .where_(Where::Eq(workout_cols::ENABLED, true.into()))
                        .to_subquery(),
                ),
                Where::NotEq(
                    entity::columns::DEVICE,
                    constants::CONNECT_DEVICE_SERIAL.into(),
                ),
            ]))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Queues the removal of `workout` from every device that has it, Connect aside.
    pub async fn queue_removal_from_devices(
        conn: &Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutDeviceRepository::update()
            .set(entity::columns::STATUS, DeviceStatus::PendingDelete.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::WORKOUT, workout.into()),
                Where::NotEq(
                    entity::columns::DEVICE,
                    constants::CONNECT_DEVICE_SERIAL.into(),
                ),
            ]))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Deleted workouts whose files are still on the device `serial`, as `(id, name, previous name)`.
    pub async fn get_deleted(
        conn: &Connection,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<Vec<(u16, String, Option<String>)>> {
        let mut previous: HashMap<u16, Option<String>> = WorkoutDeviceRepository::select()
            .where_(Where::Eq(entity::columns::DEVICE, serial.into()))
            .fetch_in(conn)
            .await?
            .into_iter()
            .map(|entry| (entry.workout, entry.previous_name))
            .collect();
        Ok(WorkoutRepository::select()
            .where_(Where::Eq(workout_cols::DELETED, true.into()))
            .order_by(OrderBy::Asc(workout_cols::ID))
            .fetch_in(conn)
            .await?
            .into_iter()
            .filter_map(|workout| {
                let previous = previous.remove(&workout.id)?;
                Some((workout.id, workout.name, previous))
            })
            .collect())
    }

    /// Forgets that the device `serial` has the workout, once its file is gone.
    pub async fn remove(
        conn: &Connection,
        workout: u16,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutDeviceRepository::delete()
            .where_(by_key(workout, serial))
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Devices linked to the Connect account `workout` still has to be uploaded to.
    pub async fn get_pending_connect_devices(
        conn: &rusqlite_orm::rusqlite::Connection,
        workout: u16,
    ) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(WorkoutDeviceRepository::select()
            .columns(&[entity::columns::DEVICE])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::WORKOUT, workout.into()),
                Where::Eq(entity::columns::STATUS, DeviceStatus::PendingUpload.into()),
                Where::InSub(
                    entity::columns::DEVICE,
                    DeviceRepository::select()
                        .distinct(&[device_cols::SERIAL])
                        .where_(Where::Eq(device_cols::CONNECT, true.into()))
                        .to_subquery(),
                ),
            ]))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|r| r.get_text(entity::columns::DEVICE.as_ref()))
            .collect())
    }

    /// Records that the device has the workout, keeping the entry if it was already there.
    pub async fn insert_or_ignore(
        conn: &Connection,
        workout: u16,
        device: &str,
    ) -> rusqlite_orm::errors::Result<usize> {
        WorkoutDeviceRepository::insert()
            .or_ignore()
            .item(&mut WorkoutDevice::new(workout, device, DeviceStatus::Ok))
            .execute_in(conn)
            .await
    }

    /// Records the workout for the device, replacing the status of the entry if any. The
    /// previous name of an existing entry is kept, as its file is still on the device.
    pub async fn insert_or_replace(
        conn: &Connection,
        workout: u16,
        device: &str,
        status: DeviceStatus,
    ) -> rusqlite_orm::errors::Result<usize> {
        let updated = WorkoutDeviceRepository::update()
            .set(entity::columns::STATUS, status.into())
            .where_(by_key(workout, device))
            .execute_in(conn)
            .await?;
        if updated > 0 {
            return Ok(updated);
        }
        WorkoutDeviceRepository::insert()
            .item(&mut WorkoutDevice::new(workout, device, status))
            .execute_in(conn)
            .await
    }

    /// Records `old_name` as the name the renamed `workout` still has on every device holding it,
    /// Connect aside. A name already recorded is kept: it is the one of the file on the device.
    pub async fn set_previous_name(
        conn: &Connection,
        workout: u16,
        old_name: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutDeviceRepository::update()
            .set(entity::columns::PREVIOUS_NAME, old_name.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::WORKOUT, workout.into()),
                Where::NotEq(
                    entity::columns::DEVICE,
                    constants::CONNECT_DEVICE_SERIAL.into(),
                ),
                Where::Null(entity::columns::PREVIOUS_NAME),
            ]))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Name the workout still has on the device `serial`, `None` if it wasn't renamed since sent.
    pub async fn get_previous_name(
        conn: &Connection,
        workout: u16,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<Option<String>> {
        Ok(
            WorkoutDeviceRepository::select_by_id_in(conn, workout, serial)
                .await?
                .and_then(|entry| entry.previous_name),
        )
    }

    /// Forgets the previous name of the workout on the device `serial`, once its file is gone.
    pub async fn clear_previous_name(
        conn: &Connection,
        workout: u16,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutDeviceRepository::update()
            .set(
                entity::columns::PREVIOUS_NAME,
                Option::<String>::None.into(),
            )
            .where_(by_key(workout, serial))
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Workouts with `status` on the device `serial`, as `(id, name)` by name. The deleted ones are
    /// left out: see [`WorkoutDevice::get_deleted`].
    pub async fn get_by_status(
        conn: &Connection,
        serial: &str,
        status: DeviceStatus,
    ) -> rusqlite_orm::errors::Result<Vec<(u16, String)>> {
        let on_device = Where::InSub(
            workout_cols::ID,
            WorkoutDeviceRepository::select()
                .columns(&[entity::columns::WORKOUT])
                .where_(Where::And(vec![
                    Where::Eq(entity::columns::DEVICE, serial.into()),
                    Where::Eq(entity::columns::STATUS, status.into()),
                ]))
                .to_subquery(),
        );
        Ok(WorkoutRepository::select()
            .columns(&[workout_cols::ID, workout_cols::NAME])
            .where_(Where::And(vec![
                on_device,
                Where::Eq(workout_cols::DELETED, false.into()),
            ]))
            .order_by(OrderBy::Asc(workout_cols::NAME))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|r| {
                (
                    r.get_u16(workout_cols::ID.as_ref()),
                    r.get_text(workout_cols::NAME.as_ref()),
                )
            })
            .collect())
    }

    /// Ids of the workouts already sent to the device `serial`, those with an entry not pending.
    pub async fn get_sent(
        conn: &Connection,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<HashSet<u16>> {
        WorkoutDeviceRepository::select()
            .columns(&[entity::columns::WORKOUT])
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DEVICE, serial.into()),
                Where::Eq(entity::columns::STATUS, DeviceStatus::Ok.into()),
            ]))
            .fetch_in(conn)
            .await
            .map(|rows| {
                rows.iter()
                    .map(|r| r.get_u16(entity::columns::WORKOUT.as_ref()))
                    .collect()
            })
    }

    /// Takes the workout off the queue of the device.
    pub async fn clear_pending(
        conn: &Connection,
        workout: u16,
        device: &str,
    ) -> rusqlite_orm::errors::Result<usize> {
        WorkoutDeviceRepository::update()
            .set(entity::columns::STATUS, DeviceStatus::Ok.into())
            .where_(by_key(workout, device))
            .execute_in(conn)
            .await
    }
}

/// Condition matching the entry of `workout` on `device`.
fn by_key(workout: u16, device: &str) -> Where<WorkoutDevice> {
    Where::And(vec![
        Where::Eq(entity::columns::WORKOUT, workout.into()),
        Where::Eq(entity::columns::DEVICE, device.into()),
    ])
}
