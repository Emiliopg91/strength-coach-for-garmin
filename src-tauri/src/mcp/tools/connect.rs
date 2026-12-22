//! The tool that imports what is new in Garmin Connect.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;
use tauri::Manager;
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    ConnectHandle, MtpLock,
    logic::garmin,
    mcp::server::{CoachServer, invalid, json},
    utils::events::{
        ActivitiesAdded, BodyMetricsAdded, DailyHealthAdded, FinishLoading, StartLoading,
    },
};

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SyncParams {
    /// Whether to import the activities. Defaults to true
    activities: Option<bool>,
    /// Whether to import the body measures. Defaults to true
    body_metrics: Option<bool>,
    /// Whether to import the daily health metrics (sleep, HRV, stress...). Defaults to true
    health: Option<bool>,
}

#[tool_router(router = connect_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        description = "Imports from Garmin Connect the recent activities, the body measures and the \
                       daily health metrics not stored yet, as the sync buttons of the app do. It only adds what is new, so \
                       it doesn't ask the user to confirm. Needs the user logged in to Connect in \
                       the app."
    )]
    async fn sync_from_connect(
        &self,
        Parameters(params): Parameters<SyncParams>,
    ) -> Result<CallToolResult, McpError> {
        let (activities, body_metrics, health) = (
            params.activities.unwrap_or(true),
            params.body_metrics.unwrap_or(true),
            params.health.unwrap_or(true),
        );
        if !activities && !body_metrics && !health {
            return Err(invalid("Nothing to sync".into()));
        }
        let connect = self.app.state::<ConnectHandle>();
        if connect.logged_user().is_none() {
            return Err(invalid(
                "The user is not logged in to Garmin Connect: they log in from their profile in \
                 the app"
                    .into(),
            ));
        }

        let app = &self.app;
        let _ = StartLoading.emit(app);
        let imported_activities = if activities {
            Some(
                garmin::import_from_connect(
                    &self.pool,
                    &self.settings,
                    &connect,
                    &app.state::<MtpLock>(),
                    app,
                )
                .await,
            )
        } else {
            None
        };
        let imported_metrics = if body_metrics {
            Some(garmin::import_weight_from_connect(&self.pool, &self.settings, &connect).await)
        } else {
            None
        };
        let imported_health = if health {
            Some(garmin::import_health_from_connect(&self.pool, &self.settings, &connect).await)
        } else {
            None
        };
        let _ = FinishLoading.emit(app);

        if let Some(Ok(1..)) = imported_activities {
            let _ = ActivitiesAdded.emit(app);
        }
        if let Some(Ok(1..)) = imported_metrics {
            let _ = BodyMetricsAdded.emit(app);
        }
        if let Some(Ok(1..)) = imported_health {
            let _ = DailyHealthAdded.emit(app);
        }
        self.changed(app).await;
        // Each import failed on its own, which the app notified
        let outcome = |res: Option<Result<usize, String>>| match res {
            None => value!(null),
            Some(Ok(count)) => value!({ "imported": count }),
            Some(Err(e)) => value!({ "error": e }),
        };
        json(&value!({
            "activities": outcome(imported_activities),
            "bodyMetrics": outcome(imported_metrics),
            "health": outcome(imported_health),
        }))
    }
}
