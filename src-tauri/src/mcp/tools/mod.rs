//! The tools of the MCP server, one file per domain, each with its router. Those that only read the
//! data are annotated `read_only_hint`; those that change it ask the user to confirm the change in
//! the app, then make it through the same logic as the UI, so the affected workouts are synced to
//! the watches, and tell the views to reload.

pub(crate) mod activities;
mod body;
mod connect;
pub(crate) mod equipment;
pub(crate) mod exercises;
pub(crate) mod foods;
mod health;
mod memory;
mod profile;
mod report;
pub(crate) mod web;
pub(crate) mod workouts;

use rmcp::{ErrorData as McpError, handler::server::router::tool::ToolRouter, schemars};
use serde::Deserialize;

use crate::{
    mcp::{
        more_changes,
        output::parse_date,
        server::{CoachServer, invalid},
        status,
    },
    utils::time::now,
};

pub(super) const DAY: u32 = 24 * 60 * 60;

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct RangeParams {
    /// First day, as YYYY-MM-DD. Defaults to 30 days ago
    from: Option<String>,
    /// Last day, as YYYY-MM-DD, included. Defaults to today
    to: Option<String>,
}

impl CoachServer {
    /// The router of every tool, each taking the `status` of [`status`] too, and those that change
    /// something the `moreChanges` of [`more_changes`].
    pub(crate) fn tools() -> ToolRouter<Self> {
        let mut router = Self::activities_router()
            + Self::body_router()
            + Self::connect_router()
            + Self::equipment_router()
            + Self::exercises_router()
            + Self::foods_router()
            + Self::health_router()
            + Self::memory_router()
            + Self::profile_router()
            + Self::report_router()
            + Self::web_router()
            + Self::workouts_router();
        status::add_status_argument(&mut router);
        more_changes::add_more_changes_argument(&mut router);
        router
    }
}

/// The bounds of the days `from` to `to`, both included, the last `default_days` by default.
pub(super) fn range(
    from: &Option<String>,
    to: &Option<String>,
    default_days: u32,
) -> Result<(u32, u32), McpError> {
    let to = match to {
        Some(day) => parse_date(day).map_err(invalid)? + DAY - 1,
        None => now(),
    };
    let from = match from {
        Some(day) => parse_date(day).map_err(invalid)?,
        None => to.saturating_sub(default_days * DAY),
    };
    Ok((from, to))
}

pub(super) fn parse_exercise_id(id: &str) -> Result<(u16, u16), McpError> {
    id.split_once(':')
        .and_then(|(c, i)| Some((c.trim().parse().ok()?, i.trim().parse().ok()?)))
        .ok_or_else(|| {
            McpError::invalid_params(
                format!("Invalid exercise id '{id}', expected \"4:21\""),
                None,
            )
        })
}
