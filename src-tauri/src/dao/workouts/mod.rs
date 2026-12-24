pub mod device;
pub mod planning;
pub mod step;

use std::collections::{HashMap, HashSet};

use rusqlite_orm::{
    Entity,
    dao::Repository,
    rusqlite::{Connection, Transaction},
    types::where_clause::Where,
};

use crate::dao::{
    activities::{ActivityRepository, entity::columns as activity_cols},
    exercises::Exercise,
    workouts::{
        device::{
            DeviceStatus, WorkoutDevice, WorkoutDeviceRepository,
            entity::columns as workout_device_cols,
        },
        planning::{
            WorkoutPlanning, WorkoutPlanningRepository, entity::columns as workout_planning_cols,
        },
        step::{WorkoutStep, WorkoutStepRepository, entity::columns as workout_step_cols},
    },
};
use crate::utils::constants;

#[tauri_rs_ts_ipc::model]
#[derive(Entity, Clone)]
#[primary_key(id)]
#[serde(rename_all = "camelCase")]
pub struct Workout {
    /// Assigned by the database on insert; 0 until then
    #[autoincrement]
    pub id: u16,
    pub name: String,
    pub enabled: bool,
    pub notes: Option<String>,
    pub connect_id: Option<String>,
    /// Creation time of the workout in Connect, UTC timestamp in seconds
    pub connect_created_time: Option<u32>,
    pub progression: bool,
    /// Zone it is done at, whose equipment the notes of its steps and its own are generated for. `None`
    /// to have no generated notes
    pub zone: Option<u16>,
    /// Deleted, but with copies still to be removed from Connect or the devices
    #[serde(skip)]
    pub deleted: bool,

    #[relationship((id, step::entity::columns::WORKOUT))]
    pub steps: Vec<WorkoutStep>,
}

impl Workout {
    pub fn get_workout_file_name(&self) -> String {
        Self::file_name_for(&self.name)
    }

    /// Device file name for the workout called `name`, truncated to 31 bytes like the device expects.
    pub fn file_name_for(name: &str) -> String {
        let name = &name[..name.floor_char_boundary(31)];
        format!("{}_workout.fit", name.replace(' ', "_"))
    }

    /// The workout with its steps in order, `None` if it doesn't exist.
    pub async fn get_with_steps(
        conn: &Connection,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<Workout>> {
        let Some(mut workout) = Workout::get(conn, id).await? else {
            return Ok(None);
        };
        workout.fetch_steps_relationship_in(conn).await?;
        workout.steps.sort_by_key(|s| s.idx);
        Ok(Some(workout))
    }

    /// The workout with its steps in order and their exercises, `None` if it doesn't exist.
    pub async fn get_with_exercises(
        conn: &Connection,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<Workout>> {
        let Some(mut workout) = Workout::get_with_steps(conn, id).await? else {
            return Ok(None);
        };
        WorkoutStep::fill_exercises(conn, &mut workout.steps).await?;
        Ok(Some(workout))
    }

    /// The workout with its steps in order, those without notes of their own inheriting the
    /// exercise notes when the workout has progression, `None` if it doesn't exist.
    pub async fn get_for_device(
        conn: &Connection,
        id: u16,
    ) -> rusqlite_orm::errors::Result<Option<Workout>> {
        let Some(mut wk) = Workout::get_with_steps(conn, id).await? else {
            return Ok(None);
        };

        // Exercise notes only reach workouts with progression
        if !wk.progression {
            return Ok(Some(wk));
        }

        // Exercise steps without their own notes inherit the exercise notes
        let pending: Vec<(usize, (u16, u16))> = wk
            .steps
            .iter()
            .enumerate()
            .filter_map(|(idx, step)| {
                if step.notes.as_deref().is_none_or(str::is_empty)
                    && let Some(id) = step.ex_id
                    && let Some(cat) = step.ex_cat
                {
                    Some((idx, (cat, id)))
                } else {
                    None
                }
            })
            .collect();

        if !pending.is_empty() {
            let pks: HashSet<(u16, u16)> = pending.iter().map(|(_, pk)| *pk).collect();
            let notes = Exercise::get_notes(conn, &pks).await?;
            for (idx, pk) in pending {
                if let Some(note) = notes.get(&pk) {
                    wk.steps[idx].notes = Some(note.clone());
                }
            }
        }

        Ok(Some(wk))
    }

    /// Stores the notes and steps of a workout downloaded from a device on the stored workout with
    /// its name, if any.
    pub async fn store_steps(
        tx: &Transaction<'_>,
        workout: &mut Workout,
    ) -> rusqlite_orm::errors::Result<()> {
        let Some(id) = Workout::get_id(tx, &workout.name).await? else {
            return Ok(());
        };
        workout.id = id;

        WorkoutRepository::update()
            .set(entity::columns::NOTES, workout.notes.clone().into())
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(tx)
            .await?;

        for step in &mut workout.steps {
            step.workout = id;
        }
        WorkoutStep::insert_all(tx, &mut workout.steps).await?;

        Ok(())
    }

    /// Id of the workout called `name`, `None` if there is none.
    pub async fn get_id(
        conn: &Connection,
        name: &str,
    ) -> rusqlite_orm::errors::Result<Option<u16>> {
        Ok(WorkoutRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::NAME, name.into()),
                Where::Eq(entity::columns::DELETED, false.into()),
            ]))
            .fetch_one_in(conn)
            .await?
            .map(|workout| workout.id))
    }

    /// Workouts recorded in activities of the device `serial` that have no steps stored yet.
    pub async fn get_without_steps(
        conn: &Connection,
        serial: &str,
    ) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(WorkoutRepository::select()
            .columns(&[entity::columns::NAME])
            .where_(Where::And(vec![
                Where::NotInSub(
                    entity::columns::ID,
                    WorkoutStepRepository::select()
                        .distinct(&[workout_step_cols::WORKOUT])
                        .to_subquery(),
                ),
                Where::InSub(
                    entity::columns::ID,
                    ActivityRepository::select()
                        .distinct(&[activity_cols::WORKOUT])
                        .where_(Where::Eq(activity_cols::DEVICE, serial.into()))
                        .to_subquery(),
                ),
            ]))
            .fetch_in(conn)
            .await?
            .iter()
            .map(|r| r.get_text(entity::columns::NAME.as_ref()))
            .collect())
    }

    /// Stores the Connect creation time of each `(connect id, created time)` on the workout with that
    /// Connect id, skipping the ones already up to date, and queues the changed workouts again for
    /// their devices. Returns how many workouts changed.
    pub async fn set_connect_created_times(
        tx: &Transaction<'_>,
        created_times: &[(String, u32)],
    ) -> rusqlite_orm::errors::Result<usize> {
        if created_times.is_empty() {
            return Ok(0);
        }
        let created_by_id: HashMap<&str, u32> = created_times
            .iter()
            .map(|(connect_id, created)| (connect_id.as_str(), *created))
            .collect();

        // A single query: most listed workouts are not in the database
        let linked = WorkoutRepository::select()
            .where_(Where::In(
                entity::columns::CONNECT_ID,
                created_by_id.keys().map(|id| (*id).into()).collect(),
            ))
            .fetch_in(tx)
            .await?;

        let mut changed = Vec::new();
        for mut workout in linked {
            let created = workout
                .connect_id
                .as_deref()
                .and_then(|id| created_by_id.get(id))
                .copied();
            if created.is_none() || workout.connect_created_time == created {
                continue;
            }
            workout.connect_created_time = created;
            workout.update_by_id_in(tx).await?;
            changed.push(workout.id);
        }
        WorkoutDevice::requeue_on_devices(tx, &changed).await?;
        Ok(changed.len())
    }

    /// Saves the new Connect id and creation time of the workout and queues it again for its devices.
    pub async fn set_connect_keys(&self, tx: &Transaction<'_>) -> rusqlite_orm::errors::Result<()> {
        self.update_by_id_in(tx).await?;
        WorkoutDevice::requeue_on_devices(tx, &[self.id]).await
    }

    /// Every workout, without its steps.
    pub async fn get_all(conn: &Connection) -> rusqlite_orm::errors::Result<Vec<Workout>> {
        WorkoutRepository::select()
            .where_(Where::Eq(entity::columns::DELETED, false.into()))
            .fetch_in(conn)
            .await
    }

    /// The workout, without its steps, `None` if it doesn't exist.
    pub async fn get(conn: &Connection, id: u16) -> rusqlite_orm::errors::Result<Option<Workout>> {
        Ok(WorkoutRepository::select_by_id_in(conn, id)
            .await?
            .filter(|workout| !workout.deleted))
    }

    /// Flags the workout as deleted, which leaves it out of every other query, and queues it for removal
    /// from the devices that have it. Its steps and plans are deleted and its activities are left without
    /// workout. [`Workout::purge_deleted`] deletes it for good.
    pub async fn mark_deleted(tx: &Transaction<'_>, id: u16) -> rusqlite_orm::errors::Result<()> {
        ActivityRepository::update()
            .set(activity_cols::WORKOUT, Option::<u16>::None.into())
            .where_(Where::Eq(activity_cols::WORKOUT, id.into()))
            .execute_in(tx)
            .await?;
        WorkoutStepRepository::delete()
            .where_(Where::Eq(workout_step_cols::WORKOUT, id.into()))
            .execute_in(tx)
            .await?;
        WorkoutPlanning::remove_by_workout(tx, id).await?;
        // Disabled too, so nothing looking for enabled workouts finds it
        WorkoutRepository::update()
            .set(entity::columns::DELETED, true.into())
            .set(entity::columns::ENABLED, false.into())
            .where_(Where::Eq(entity::columns::ID, id.into()))
            .execute_in(tx)
            .await?;
        WorkoutDevice::queue_removal_from_devices(tx, id).await
    }

    /// Connect ids of the deleted workouts still to be removed from Connect.
    pub async fn get_deleted_connect_ids(
        conn: &Connection,
    ) -> rusqlite_orm::errors::Result<Vec<String>> {
        Ok(WorkoutRepository::select()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DELETED, true.into()),
                Where::NotNull(entity::columns::CONNECT_ID),
            ]))
            .fetch_in(conn)
            .await?
            .into_iter()
            .filter_map(|workout| workout.connect_id)
            .collect())
    }

    /// Stores the Connect id of the workout `id`, deleted while it was being uploaded.
    pub async fn set_deleted_connect_id(
        conn: &Connection,
        id: u16,
        connect_id: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::update()
            .set(entity::columns::CONNECT_ID, connect_id.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::ID, id.into()),
                Where::Eq(entity::columns::DELETED, true.into()),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Forgets the Connect id of the deleted workout that had it, once removed from Connect.
    pub async fn clear_deleted_connect_id(
        conn: &Connection,
        connect_id: &str,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::update()
            .set(entity::columns::CONNECT_ID, Option::<String>::None.into())
            .where_(Where::And(vec![
                Where::Eq(entity::columns::CONNECT_ID, connect_id.into()),
                Where::Eq(entity::columns::DELETED, true.into()),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Deletes for good the deleted workouts without copies nor schedules left in Connect nor on any
    /// device.
    pub async fn purge_deleted(conn: &Connection) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::delete()
            .where_(Where::And(vec![
                Where::Eq(entity::columns::DELETED, true.into()),
                Where::Null(entity::columns::CONNECT_ID),
                Where::NotInSub(
                    entity::columns::ID,
                    WorkoutDeviceRepository::select()
                        .distinct(&[workout_device_cols::WORKOUT])
                        .where_(Where::NotEq(
                            workout_device_cols::DEVICE,
                            constants::CONNECT_DEVICE_SERIAL.into(),
                        ))
                        .to_subquery(),
                ),
                // The schedules of its plans go with it
                Where::NotInSub(
                    entity::columns::ID,
                    WorkoutPlanningRepository::select()
                        .distinct(&[workout_planning_cols::WORKOUT])
                        .to_subquery(),
                ),
            ]))
            .execute_in(conn)
            .await
            .map(|_| ())
    }

    /// Stores the notes of the workout, empty ones as NULL.
    pub async fn set_notes(
        conn: &Connection,
        workout: u16,
        notes: Option<String>,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::update()
            .where_(Where::Eq(entity::columns::ID, workout.into()))
            .set(
                entity::columns::NOTES,
                notes.filter(|notes| !notes.is_empty()).into(),
            )
            .execute_in(conn)
            .await?;
        Ok(())
    }

    /// Enables or disables the workout and queues the change for the devices that have it.
    pub async fn set_enabled(
        tx: &Transaction<'_>,
        workout: u16,
        status: bool,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::update()
            .where_(Where::Eq(entity::columns::ID, workout.into()))
            .set(entity::columns::ENABLED, status.into())
            .execute_in(tx)
            .await?;

        // The enabled flag only exists on devices, so Connect is left as it was
        if status {
            WorkoutDevice::requeue_on_devices(tx, &[workout]).await
        } else {
            WorkoutDevice::queue_removal_from_devices(tx, workout).await
        }
    }

    /// Inserts the workout, or replaces the name, notes, progression flag, zone and steps of the existing
    /// one with its id when editing, and queues it for the devices that already have it. Returns
    /// the id of the workout.
    pub async fn store(
        tx: &Transaction<'_>,
        workout: &Workout,
        edit: bool,
    ) -> rusqlite_orm::errors::Result<u16> {
        let stored = if edit {
            WorkoutRepository::select_by_id_in(tx, workout.id).await?
        } else {
            None
        };
        let id = if let Some(stored) = stored {
            let id = workout.id;
            if stored.name != workout.name {
                // Device files are named after the workout, so the old one is deleted on next push
                WorkoutDevice::set_previous_name(tx, id, &stored.name).await?;
            }
            WorkoutRepository::update()
                .set(entity::columns::NAME, workout.name.clone().into())
                .set(
                    entity::columns::NOTES,
                    (if let Some(note) = workout.notes.clone()
                        && !note.is_empty()
                    {
                        Some(note)
                    } else {
                        None
                    })
                    .into(),
                )
                .set(entity::columns::PROGRESSION, workout.progression.into())
                .set(entity::columns::ZONE, workout.zone.into())
                .where_(Where::Eq(entity::columns::ID, id.into()))
                .execute_in(tx)
                .await?;

            WorkoutStepRepository::delete()
                .where_(Where::Eq(workout_step_cols::WORKOUT, id.into()))
                .execute_in(tx)
                .await?;

            // Re-send the edited workout to every device that already has it, and to Connect
            WorkoutDevice::requeue_on_devices(tx, &[id]).await?;
            WorkoutDevice::set_connect_status(tx, &[id], DeviceStatus::PendingUpload).await?;
            id
        } else {
            let mut item = workout.clone();
            WorkoutRepository::insert()
                .item(&mut item)
                .execute_in(tx)
                .await?;
            item.id
        };

        let mut steps = workout.steps.clone();
        for step in &mut steps {
            step.workout = id;
            // Empty notes are stored as NULL so the exercise notes fallback applies on upload
            if step.notes.as_deref().is_some_and(str::is_empty) {
                step.notes = None;
            }
        }
        WorkoutStep::insert_all(tx, &mut steps).await?;

        Ok(id)
    }

    /// Enables or disables progression for the workout: suggestions for its exercises and their
    /// notes inherited by its steps. As the inherited notes change, an enabled workout is queued
    /// again for the devices that have it.
    pub async fn set_progression(
        tx: &Transaction<'_>,
        workout: u16,
        value: bool,
    ) -> rusqlite_orm::errors::Result<()> {
        WorkoutRepository::update()
            .set(entity::columns::PROGRESSION, value.into())
            .where_(Where::Eq(entity::columns::ID, workout.into()))
            .execute_in(tx)
            .await?;

        WorkoutDevice::requeue_on_devices(tx, &[workout]).await
    }
}
