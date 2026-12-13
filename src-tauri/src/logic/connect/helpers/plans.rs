use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};
use tokio::sync::Mutex;

use crate::{
    ConnectHandle, SettingsLock,
    dao::{
        workout::Workout, workout_planning::WorkoutPlanning,
        workout_planning_deleted::WorkoutPlanningDeleted,
    },
    logic::report_error,
};

use crate::logic::connect::helpers::workout_sync::send_workout_connect;

/// Held while scheduling a plan: Connect would schedule it twice if a new plan was sent at once by
/// the command adding it and by the retry of the pending ones.
static SCHEDULE_LOCK: Mutex<()> = Mutex::const_new(());

/// Schedules in Connect the `workout` planned on `date` and stores the schedule id, uploading the
/// workout first if Connect doesn't have it. Does nothing without a logged user, or if the plan is
/// already scheduled or was deleted meanwhile.
pub async fn push_plan_to_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    date: u32,
    workout: u16,
) {
    if connect.logged_user().is_some() {
        let _guard = SCHEDULE_LOCK.lock().await;

        let workout_id = match pool
            .run_in_connection(async move |conn| {
                let plan = WorkoutPlanning::get(conn, date, workout).await?;
                if plan.is_none_or(|plan| plan.connect_id.is_some()) {
                    return Ok(None);
                }
                Ok(Some(Workout::get(conn, workout).await?))
            })
            .await
        {
            Err(e) => {
                error!("Could not get workout entry {}: {}", workout, e);
                None
            }
            Ok(None) => return,
            Ok(Some(None)) => None,
            Ok(Some(Some(workout))) => {
                if workout.connect_id.is_none() {
                    send_workout_connect(pool, settings, connect, workout.id)
                        .await
                        .ok()
                } else {
                    workout.connect_id.clone()
                }
            }
        };

        let Some(workout_id) = workout_id else {
            error!("Could not push workout to Garmin Connect");
            return;
        };

        let workout_id = match parse_connect_id(&workout_id) {
            Ok(id) => id,
            Err(e) => {
                report_error(
                    e,
                    settings,
                    "error_workout_schedule_connect",
                    "Could not schedule workout in Garmin Connect",
                );
                return;
            }
        };

        match connect.schedule_workout(workout_id, date).await {
            Ok(schedule_id) => {
                let res = pool
                    .run_in_connection(async move |conn| {
                        Ok(WorkoutPlanning::set_schedule_id(
                            conn,
                            date,
                            workout,
                            &schedule_id.to_string(),
                        )
                        .await?)
                    })
                    .await;

                if let Err(e) = res {
                    report_error(
                        e,
                        settings,
                        "error_workout_schedule_connect",
                        "Could not store Garmin Connect schedule id",
                    );
                } else {
                    info!("Planning sent to Connect")
                }
            }
            Err(e) => {
                report_error(
                    e,
                    settings,
                    "error_workout_schedule_connect",
                    "Could not schedule workout in Garmin Connect",
                );
            }
        }
    }
}

fn parse_connect_id(id: &str) -> Result<u64, String> {
    id.parse()
        .map_err(|e| format!("Invalid Connect id '{id}': {e}"))
}

/// Removes the queued schedule `schedule_id` of a deleted plan from Connect, notifying a failure.
/// It stays queued for the next retry if it fails or no user is logged in.
pub async fn delete_plan_from_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
    schedule_id: &str,
) {
    if connect.logged_user().is_none() {
        return;
    }
    if let Err(e) = delete_schedule(pool, connect, schedule_id).await {
        report_error(
            e,
            settings,
            "error_workout_unschedule_connect",
            "Could not remove scheduled workout from Garmin Connect",
        );
    }
}

/// Retries the removal from Connect of the schedules of deleted plans that are still queued.
/// Failures are only logged.
pub(super) async fn delete_pending_plans_from_connect(
    pool: &DatabasePool,
    connect: &ConnectHandle,
) {
    let pending = match pool
        .run_in_connection(async |conn| Ok(WorkoutPlanningDeleted::get_ids(conn).await?))
        .await
    {
        Ok(pending) => pending,
        Err(e) => {
            error!("Error fetching plans pending of removal from Connect: {e}");
            return;
        }
    };
    if pending.is_empty() {
        return;
    }

    info!("Removing {} deleted plans from Connect", pending.len());
    for id in pending {
        if let Err(e) = delete_schedule(pool, connect, &id).await {
            error!("Error removing schedule '{id}' from Connect: {e}");
        }
    }
}

/// Removes the schedule `schedule_id` from Connect and then from the queue.
async fn delete_schedule(
    pool: &DatabasePool,
    connect: &ConnectHandle,
    schedule_id: &str,
) -> Result<(), String> {
    connect
        .delete_workout_schedule(parse_connect_id(schedule_id)?)
        .await
        .map_err(|e| e.to_string())?;

    let schedule_id = schedule_id.to_string();
    pool.run_in_connection(async move |conn| {
        Ok(WorkoutPlanningDeleted::remove(conn, &schedule_id).await?)
    })
    .await
    .map_err(|e| e.to_string())
}
