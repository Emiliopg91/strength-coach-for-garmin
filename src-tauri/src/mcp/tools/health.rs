//! The tools on the daily health metrics from Garmin Connect.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, tool,
    tool_router,
};

use crate::{
    dao::body::daily_health::DailyHealth,
    mcp::{
        output::DailyHealthOut,
        server::{CoachServer, internal, json},
        tools::{RangeParams, range},
    },
};

#[tool_router(router = health_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Daily health metrics from Garmin Connect in a range of days, oldest first, \
                       to judge the recovery and fatigue of the user. The HRV and the sleep are \
                       those of the night ending that morning, with the minutes of each stage and awake, and \
                       the times of falling asleep and waking up: hrvMs is its average, to compare \
                       with the balanced baseline of the user (hrvBaselineLowMs to \
                       hrvBaselineHighMs) rather than with fixed values. Stress levels go from 0 \
                       to 100; bodyBatteryAtWake is the Body Battery on waking up. A pending day \
                       wasn't over when downloaded, so its totals (steps, stress, Body Battery, \
                       intensity minutes, calories) are partial. stepsGoal is the goal of steps of \
                       that day. caloriesConsumedKcal is what the \
                       user logged eating in Connect, caloriesTotalKcal all burned that day, \
                       caloriesActiveKcal included: don't add them up. Values Connect lacks are left out. Defaults \
                       to the last 30 days."
    )]
    async fn get_daily_health(
        &self,
        Parameters(params): Parameters<RangeParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = range(&params.from, &params.to, 30)?;
        let mut days = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(DailyHealth::get_by_range(conn, Some((from, to))).await?)
            })
            .await
            .map_err(internal)?;
        days.reverse();
        json(&days.iter().map(DailyHealthOut::from).collect::<Vec<_>>())
    }
}
