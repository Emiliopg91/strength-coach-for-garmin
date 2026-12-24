use rusqlite_orm::database::DatabasePool;
use tauri_plugin_log::log::{error, info};

use crate::{
    ConnectHandle, SettingsLock,
    dao::{
        workout_device::{DeviceStatus, WorkoutDevice},
        workout_planning::WorkoutPlanning,
    },
    logic::garmin::helpers::connect::{
        activities::push_pending_activities_connect,
        plans::{delete_pending_plans_from_connect, push_plan_to_connect},
        workouts::{
            align_workouts_connect, delete_pending_workouts_from_connect, mark_connect_status,
            upload_status, upload_workout_connect,
        },
    },
    utils::{constants, time::today_local_midnight},
};

/// Retries the upload of the workouts and plans (new and deleted) and activity edits left pending
/// for Connect, if a user is logged in.
/// Failures are only logged, as they stay pending for the next attempt.
pub(crate) async fn up_to_date_connect(
    pool: &DatabasePool,
    settings: &SettingsLock,
    connect: &ConnectHandle,
) {
    if connect.logged_user().is_none() {
        return;
    }

    delete_pending_plans_from_connect(pool, connect).await;
    if let Err(e) = delete_pending_workouts_from_connect(pool, connect).await {
        error!("Error removing deleted workouts from Connect: {e}");
    }

    align_workouts_connect(pool, connect).await;

    let today = today_local_midnight().unwrap_or_default();
    let (pending_workouts, pending_plans) = match pool
        .run_in_connection(async move |conn| {
            let wkts = WorkoutDevice::get_by_status(
                conn,
                constants::CONNECT_DEVICE_SERIAL,
                DeviceStatus::PendingUpload,
            )
            .await?;
            let plans = WorkoutPlanning::get_pending_connect(conn, today).await?;
            Ok((wkts, plans))
        })
        .await
    {
        Ok((pending_workouts, pending_plans)) => (pending_workouts, pending_plans),
        Err(e) => {
            error!("Error fetching workouts pending of upload to Connect: {e}");
            return;
        }
    };

    if !pending_workouts.is_empty() {
        info!(
            "Uploading {} pending workouts to Connect",
            pending_workouts.len()
        );
        for (id, workout) in pending_workouts {
            let res = upload_workout_connect(pool, settings, connect, id).await;
            if let Err(e) = &res {
                error!("Error uploading pending workout '{workout}' to Connect: {e}");
            }
            mark_connect_status(pool, &[id], upload_status(&res)).await;
        }
    }

    if !pending_plans.is_empty() {
        info!("Uploading {} pending plans to Connect", pending_plans.len());
        for (date, workout) in pending_plans {
            push_plan_to_connect(pool, settings, connect, date, workout).await;
        }
    }

    push_pending_activities_connect(pool, connect).await;
}
