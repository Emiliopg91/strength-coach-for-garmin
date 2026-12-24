use chrono::{Local, NaiveDate, TimeZone};
use serde::Serialize;
use tauri_plugin_log::log::{info, warn};

use super::{ConnectClient, log_error, with_retry};
use crate::garmin::connect::{
    client::{
        DeviceMessage, DeviceSummary, GarminClient, GarminError, WorkoutSchedule,
        WorkoutScheduleExport, WorkoutSummary,
    },
    errors::{ConnectError, Result},
};

const WORKOUT_LIST_STEP: u8 = 100;

/// Start of the schedule window that follows `window`, or `None` when `window` holds no workouts
/// (the schedule is assumed to end there) or does not move forward.
pub fn next_schedule_window(window: &WorkoutScheduleExport) -> Option<NaiveDate> {
    if window.workout_schedules.is_empty() || window.end_calendar_date < window.start_calendar_date
    {
        return None;
    }
    window.end_calendar_date.succ_opt()
}

impl ConnectClient {
    /// Lists every device registered to the Connect account.
    pub async fn list_devices(&self) -> Result<Vec<DeviceSummary>> {
        info!("Listing devices...");

        let client = self.api_client().await?;

        let devices = with_retry(|| client.list_devices())
            .await
            .map_err(|e| log_error("Error fetching devices", ConnectError::FetchDevices(e)))?;
        info!("Listed {} devices.", devices.len());

        Ok(devices)
    }

    /// Lists the workouts scheduled from today on. Connect serves the schedule in windows of a
    /// month, which are walked forward until one comes back empty.
    pub async fn list_scheduled_workouts(&self) -> Result<Vec<WorkoutSchedule>> {
        let today = Local::now().date_naive();
        info!("Listing workouts scheduled from {}...", today);

        let client = self.api_client().await?;

        let mut schedules = Vec::new();
        let mut start = Some(today);
        while let Some(from) = start {
            let window = with_retry(|| client.list_workout_schedules(from))
                .await
                .map_err(|e| {
                    log_error(
                        "Error fetching workout schedules",
                        ConnectError::FetchWorkoutSchedules(e),
                    )
                })?;

            start = next_schedule_window(&window);
            schedules.extend(window.workout_schedules);
        }
        info!("Listed {} scheduled workouts.", schedules.len());

        Ok(schedules)
    }

    /// Schedules the Connect workout `workout_id` on the local day of `timestamp`, a UTC
    /// timestamp in seconds, returning the id of the schedule.
    pub async fn schedule_workout(&self, workout_id: u64, timestamp: u32) -> Result<u64> {
        let date = Local
            .timestamp_opt(i64::from(timestamp), 0)
            .single()
            .ok_or_else(|| {
                log_error(
                    "Error parsing schedule timestamp",
                    ConnectError::InvalidTimestamp(timestamp),
                )
            })?
            .date_naive();
        info!("Scheduling workout {} on {}...", workout_id, date);

        let client = self.api_client().await?;
        // Not retried: a request that timed out after reaching Connect would schedule it twice
        let schedule = client
            .schedule_workout(workout_id, date)
            .await
            .map_err(|e| {
                log_error(
                    "Error scheduling workout",
                    ConnectError::ScheduleWorkout(workout_id, date, e),
                )
            })?;
        info!(
            "Scheduled workout {} on {} with schedule id {}.",
            workout_id, schedule.calendar_date, schedule.workout_schedule_id
        );

        Ok(schedule.workout_schedule_id)
    }

    /// Deletes the workout schedule `schedule_id`. A schedule already gone counts as deleted.
    pub async fn delete_workout_schedule(&self, schedule_id: u64) -> Result<()> {
        info!("Deleting workout schedule {}...", schedule_id);

        let client = self.api_client().await?;
        // Retried: a retry after a delete that did reach Connect just finds it gone
        match with_retry(|| client.delete_workout_schedule(schedule_id)).await {
            Ok(()) => info!("Deleted workout schedule {}.", schedule_id),
            Err(GarminError::NotFound(_)) => {
                warn!(
                    "Workout schedule {} not found, already deleted",
                    schedule_id
                )
            }
            Err(e) => {
                return Err(log_error(
                    "Error deleting workout schedule",
                    ConnectError::DeleteWorkoutSchedule(schedule_id, e),
                ));
            }
        }

        Ok(())
    }

    /// Lists every workout stored in Connect.
    pub async fn list_workouts(&self) -> Result<Vec<WorkoutSummary>> {
        info!("Listing workouts...");

        let client = self.api_client().await?;

        let workouts = Self::fetch_workouts(&client).await?;
        info!("Listed {} workouts.", workouts.len());

        Ok(workouts)
    }

    /// Creates `workout` in Connect, returning the entry assigned to it.
    pub async fn create_workout<T: Serialize>(&self, workout: &T) -> Result<WorkoutSummary> {
        info!("Creating workout...");

        let client = self.api_client().await?;

        // Not retried: a request that timed out after reaching Connect would duplicate the workout
        let created: WorkoutSummary = client
            .post_json("/workout-service/workout", workout)
            .await
            .map_err(|e| log_error("Error creating workout", ConnectError::CreateWorkout(e)))?;
        info!(
            "Created workout '{}' with id {}.",
            created.workout_name, created.workout_id
        );

        Ok(created)
    }

    /// Replaces the Connect workout `id` with `workout`, whose `workoutId` is set to `id`.
    pub async fn update_workout<T: Serialize>(&self, id: u64, workout: &T) -> Result<()> {
        info!("Updating workout {}...", id);

        let mut body = serde_json::to_value(workout)?;
        if let Some(fields) = body.as_object_mut() {
            fields.insert("workoutId".to_string(), id.into());
        }

        let client = self.api_client().await?;

        let path = format!("/workout-service/workout/{}", id);
        with_retry(|| client.put_json(&path, &body))
            .await
            .map_err(|e| log_error("Error updating workout", ConnectError::UpdateWorkout(id, e)))?;
        info!("Updated workout {}.", id);

        Ok(())
    }

    /// Deletes the Connect workout `id`. A workout already gone counts as deleted.
    pub async fn delete_workout(&self, id: u64) -> Result<()> {
        info!("Deleting workout {}...", id);

        let client = self.api_client().await?;
        // Retried: a retry after a delete that did reach Connect just finds it gone
        match with_retry(|| client.delete_workout(id)).await {
            Ok(()) => info!("Deleted workout {}.", id),
            Err(GarminError::NotFound(_)) => warn!("Workout {} not found, already deleted", id),
            Err(e) => {
                return Err(log_error(
                    "Error deleting workout",
                    ConnectError::DeleteWorkout(id, e),
                ));
            }
        }

        Ok(())
    }

    /// Queues the Connect workout `workout_id`, named `name`, for delivery to the device `unit_id`
    /// on its next sync.
    pub async fn send_workout_to_device(
        &self,
        workout_id: u64,
        name: &str,
        unit_id: u64,
    ) -> Result<()> {
        info!("Sending workout {} to device {}...", workout_id, unit_id);

        let client = self.api_client().await?;

        let message = [DeviceMessage {
            device_id: unit_id,
            message_url: format!("workout-service/workout/FIT/{}", workout_id),
            message_type: "workouts",
            message_name: name,
            group_name: None,
            priority: 1,
            file_type: "FIT",
            meta_data_id: workout_id,
        }];

        // Not retried: a request that timed out after reaching Connect would queue the workout twice
        client
            .post_json::<_, serde_json::Value>("/device-service/devicemessage/messages", &message)
            .await
            .map_err(|e| {
                log_error(
                    "Error sending workout",
                    ConnectError::SendWorkout(workout_id, unit_id, e),
                )
            })?;
        info!("Sent workout {} to device {}.", workout_id, unit_id);

        Ok(())
    }

    async fn fetch_workouts(client: &GarminClient) -> Result<Vec<WorkoutSummary>> {
        let mut workouts = Vec::new();
        loop {
            let path = format!(
                "/workout-service/workouts?start={}&limit={}",
                workouts.len(),
                WORKOUT_LIST_STEP
            );
            let result: Vec<WorkoutSummary> =
                with_retry(|| client.get_json(&path)).await.map_err(|e| {
                    log_error(
                        "Error fetching workout page",
                        ConnectError::FetchWorkouts(e),
                    )
                })?;
            let page_len = result.len();
            workouts.extend(result);

            if page_len < WORKOUT_LIST_STEP as usize {
                break;
            }
        }

        Ok(workouts)
    }
}
