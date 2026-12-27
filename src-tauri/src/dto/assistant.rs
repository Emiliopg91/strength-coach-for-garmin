use crate::ai::types::{Effort, ProviderId};

/// An AI provider the assistant can use.
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderInfo {
    pub id: ProviderId,
    /// Name shown to the user
    pub name: String,
    /// Models it offers, the default one first. Empty while they aren't known, as when it isn't active
    pub models: Vec<String>,
    /// The one of `models` the user chose, or the default one. Empty to leave it to the provider
    pub model: String,
    pub effort: Effort,
    /// Whether the assistant uses it: one at most, none while the assistant is off
    pub active: bool,
    /// Whether it can be used, as it's installed
    pub ready: bool,
}

/// How the reply of the assistant ended.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy)]
pub enum AssistantReplyEnd {
    Complete,
    /// The model declined to answer; the question is left out of the conversation
    Refused,
    /// The reply reached its length limit
    Truncated,
    /// The user cancelled it; the question is left out of the conversation
    Cancelled,
}

/// What the assistant sends while it answers a question, through the channel given with it.
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(tag = "kind", content = "text", rename_all = "camelCase")]
pub enum AssistantStreamEvent {
    /// More text of the reply. If the provider retries with another model, or the text led to a
    /// tool call (`Activity` or `Thinking`), the final reply doesn't contain the text sent before.
    Delta(String),
    /// What the assistant is doing, such as the data it reads, in the language of the user. The
    /// text sent before only led to it: the panel keeps it apart from the reply. Sent when a
    /// tool of the MCP server starts.
    Activity(String),
    /// It does nothing it tells about, so the panel shows a verb of its own. As with `Activity`, the
    /// text sent before only led to it. Sent when the model calls a tool, until it tells what it
    /// does, and a while after the last one ends.
    Thinking,
}

/// The reply of the assistant to a question.
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantReply {
    pub text: String,
    pub end: AssistantReplyEnd,
}

/// A fact about the user the assistant remembers between conversations.
#[tauri_rs_ts_ipc::model(serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantMemoryItem {
    pub id: u32,
    pub text: String,
    /// UTC timestamp in seconds
    pub created: u32,
}

/// A question of the conversation with the assistant and its reply, as the panel shows them, to
/// export the conversation.
#[tauri_rs_ts_ipc::model]
#[serde(rename_all = "camelCase")]
#[derive(Clone)]
pub struct AssistantExchange {
    pub question: String,
    /// What the question is about, as the user sees it, if anything
    pub subject: Option<String>,
    /// The reply, in Markdown
    pub answer: String,
    pub end: AssistantReplyEnd,
}
