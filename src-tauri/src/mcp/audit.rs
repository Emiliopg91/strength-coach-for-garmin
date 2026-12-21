//! Audit trail of the MCP server in the log: every tool call, with a line as it starts (tool and
//! arguments) and another as it ends (OK or KO, time and the answer), and how the user answered each change asked to confirm. All of it goes to the
//! [`TARGET`] target, at info level, so it can be told apart from the rest of the log.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use rmcp::{
    ErrorData as McpError,
    model::{CallToolResponse, CallToolResult},
};
use tauri_plugin_log::log::info;

/// Log target of the audit lines.
pub(crate) const TARGET: &str = "mcp_audit";

/// Longest arguments or answer logged, in characters; the rest is cut.
const MAX_LOGGED: usize = 2_000;

/// Number of the last call, which tells apart the lines of calls running at once.
static LAST_CALL: AtomicU64 = AtomicU64::new(0);

/// Number of a new call, for both of its lines.
pub(crate) fn next_call() -> u64 {
    LAST_CALL.fetch_add(1, Ordering::Relaxed) + 1
}

/// How the user answered a change a tool asked to confirm.
pub(crate) enum Approval {
    Approved,
    /// Without asking, as they had accepted every change of the question
    ApprovedWithAll,
    Declined,
    /// Without asking, as they had declined every change of the question
    DeclinedWithAll,
}

/// Logs the call `id` of `tool` with `arguments` (JSON) as it starts.
pub(crate) fn tool_started(id: u64, tool: &str, arguments: &str) {
    info!(
        target: TARGET,
        "#{id} call {tool} {}",
        cut(if arguments.is_empty() { "{}" } else { arguments }),
    );
}

/// Logs the call `id` of `tool` as it ends after `elapsed` in `result`: OK or KO, with what it
/// answered.
pub(crate) fn tool_finished(
    id: u64,
    tool: &str,
    result: &Result<CallToolResponse, McpError>,
    elapsed: Duration,
) {
    let (ok, body) = match result {
        Ok(CallToolResponse::Complete(result)) => (result.is_error != Some(true), text_of(result)),
        Ok(CallToolResponse::InputRequired(_)) => (true, "<input required>".to_string()),
        Ok(CallToolResponse::Task(_)) => (true, "<task created>".to_string()),
        // Kinds of answer later versions of the protocol may add
        Ok(_) => (true, "<other answer>".to_string()),
        Err(e) => (false, e.message.to_string()),
    };
    info!(
        target: TARGET,
        "#{id} {} {tool} ({} ms) {}",
        if ok { "OK" } else { "KO" },
        elapsed.as_millis(),
        cut(&body),
    );
}

/// Logs how the user answered the change `detail` describes.
pub(crate) fn confirmation(approval: Approval, detail: &str) {
    let answer = match approval {
        Approval::Approved => "approved by the user",
        Approval::ApprovedWithAll => "approved with every change of the question",
        Approval::Declined => "declined by the user",
        Approval::DeclinedWithAll => "declined with every change of the question",
    };
    // The detail is Markdown over several lines: one line in the log
    info!(
        target: TARGET,
        "Change {answer}: {}",
        cut(&detail.lines().collect::<Vec<_>>().join(" "))
    );
}

/// The text a tool answered with.
fn text_of(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `text` up to [`MAX_LOGGED`] characters.
fn cut(text: &str) -> String {
    match text.char_indices().nth(MAX_LOGGED) {
        Some((end, _)) => format!("{}… (cut)", &text[..end]),
        None => text.to_string(),
    }
}
