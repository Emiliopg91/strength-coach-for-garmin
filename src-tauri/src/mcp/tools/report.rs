//! The tool that generates the progression report as a PDF, as the report button of the app does.

use chrono::{Local, Months, NaiveDate};
use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;

use crate::{
    mcp::{
        output::parse_date,
        server::{CoachServer, invalid, json},
        tools::DAY,
    },
    utils::ui::open_window,
};

/// How far back the report goes by default, as the app proposes.
const DEFAULT_MONTHS: u32 = 3;

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ReportParams {
    /// First day, as YYYY-MM-DD. Defaults to 3 months before the last day
    from: Option<String>,
    /// Last day, as YYYY-MM-DD, included. Defaults to today
    to: Option<String>,
}

#[tool_router(router = report_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        description = "Generates the progression report of a range of days as a PDF, as the \
                       report button of the app does: a cover, the body composition, the activities \
                       and the history of every exercise trained. The app asks the user where to \
                       save it and opens it once saved; the tool returns as soon as it starts, \
                       so it doesn't know whether they saved it.",
        annotations(read_only_hint = true)
    )]
    async fn generate_report(
        &self,
        Parameters(params): Parameters<ReportParams>,
    ) -> Result<CallToolResult, McpError> {
        let to = match &params.to {
            Some(day) => parse_day(day)?,
            None => Local::now().date_naive(),
        };
        let from = match &params.from {
            Some(day) => parse_day(day)?,
            None => to
                .checked_sub_months(Months::new(DEFAULT_MONTHS))
                .unwrap_or(to),
        };
        if from > to {
            return Err(invalid(format!(
                "The first day {from} is after the last one {to}"
            )));
        }
        let first = parse_date(&from.to_string()).map_err(invalid)?;
        let last = parse_date(&to.to_string()).map_err(invalid)? + DAY - 1;

        open_window(
            &self.app,
            "report",
            Some(&format!("from={first}&to={last}")),
        )
        .map_err(|e| McpError::internal_error(format!("Can't open the report: {e}"), None))?;
        json(&value!({
            "started": true,
            "from": from.to_string(),
            "to": to.to_string(),
        }))
    }
}

fn parse_day(day: &str) -> Result<NaiveDate, McpError> {
    NaiveDate::parse_from_str(day.trim(), "%Y-%m-%d")
        .map_err(|_| invalid(format!("Invalid date '{day}', expected YYYY-MM-DD")))
}
