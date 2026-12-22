pub mod commands;
pub mod helpers;

use std::{future::pending, pin::pin};

use futures_util::future::{Either, select};
use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    ai::{
        registry,
        types::{AiError, ChatRequest, Message, Part, ProviderId, Role, StopReason, StreamEvent},
    },
    dto::assistant::{
        AiProviderInfo, AssistantExchange, AssistantMemoryItem, AssistantReply, AssistantReplyEnd,
    },
    logic::{
        assistant::helpers::{context, memory, state::Assistant},
        report_error,
    },
    mcp::status,
    utils::{
        events::{AssistantActivity, AssistantDelta},
        translations::translate,
    },
};

/// The providers the assistant can use, and whether each is ready.
pub fn get_ai_providers() -> Vec<AiProviderInfo> {
    ProviderId::ALL
        .into_iter()
        .map(|id| AiProviderInfo {
            id,
            name: id.name().to_string(),
            models: id.models().iter().map(|m| m.to_string()).collect(),
            ready: registry::is_ready(id),
        })
        .collect()
}

/// Asks `question` to the assistant, in the conversation so far, sending the reply to the
/// frontend of `app` while it arrives. The question and its reply join the conversation only if
/// the reply is complete or truncated.
pub async fn ask_assistant<R: Runtime>(
    pool: &DatabasePool,
    assistant: &Assistant,
    settings: &SettingsLock,
    app: &AppHandle<R>,
    question: String,
) -> Result<AssistantReply, String> {
    let res = ask(pool, assistant, settings, app, question).await;
    res.map_err(|e| report_error(e, settings, "error_assistant", "Error asking the assistant"))
}

async fn ask<R: Runtime>(
    pool: &DatabasePool,
    assistant: &Assistant,
    settings: &SettingsLock,
    app: &AppHandle<R>,
    question: String,
) -> Result<AssistantReply, AiError> {
    let settings = settings.read().unwrap().clone();
    let id = settings
        .ai_provider
        .ok_or_else(|| AiError::Other("The assistant is off".into()))?;
    let provider = assistant
        .provider(id)
        .ok_or_else(|| AiError::Other(format!("{} can't be used", id.name())))?;

    // Taken before the conversation, so a question waiting for another one can be cancelled
    let mut cancelled = assistant.start();
    let mut conversation = assistant.conversation.lock().await;
    if conversation.is_empty() {
        *assistant.memories.lock().unwrap() =
            memory::memories(pool).await.map_err(AiError::Other)?;
    }
    let system = context::system_prompt(&settings, &assistant.memories.lock().unwrap());
    let mut messages = conversation.clone();
    messages.push(Message::user(vec![Part::Text(question)]));
    let request = ChatRequest {
        model: id.model_or_default(&settings.ai_model).to_string(),
        system,
        context: context::context(),
        messages,
        effort: settings.ai_effort,
    };

    let lang = settings.language;
    let sink = |event| {
        // Replaces the status of a tool ended, so it doesn't turn into thinking later
        status::superseded();
        match event {
            StreamEvent::TextDelta(text) => {
                let _ = AssistantDelta(text).emit(app);
            }
            // Until the tool tells what it does, if it does
            StreamEvent::ToolUse => {
                let _ = AssistantActivity(translate("assistant_thinking", lang)).emit(app);
            }
        }
    };
    let cancel = async {
        // A dropped sender means the question was replaced, not cancelled
        if cancelled.wait_for(|&c| c).await.is_err() {
            pending::<()>().await;
        }
    };
    let turn = match select(pin!(provider.stream_turn(&request, &sink)), pin!(cancel)).await {
        Either::Left((turn, _)) => turn?,
        Either::Right(_) => {
            return Ok(AssistantReply {
                text: String::new(),
                end: AssistantReplyEnd::Cancelled,
            });
        }
    };

    let text = turn
        .parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => text.as_str(),
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let end = match turn.stop {
        StopReason::Refusal => AssistantReplyEnd::Refused,
        StopReason::MaxTokens => AssistantReplyEnd::Truncated,
        StopReason::EndTurn | StopReason::Other => AssistantReplyEnd::Complete,
    };
    if !matches!(end, AssistantReplyEnd::Refused) && !turn.parts.is_empty() {
        let mut messages = request.messages;
        messages.push(Message {
            role: Role::Assistant,
            parts: turn.parts,
        });
        *conversation = messages;
    }
    Ok(AssistantReply { text, end })
}

/// Stops the question being answered, if any.
pub fn cancel_assistant(assistant: &Assistant) {
    assistant.cancel();
}

/// Starts a new conversation, forgetting the current one.
pub async fn reset_assistant(assistant: &Assistant) {
    assistant.cancel();
    assistant.conversation.lock().await.clear();
}

/// Keeps `exchanges` as the conversation to export, until another one is.
pub fn set_assistant_export(assistant: &Assistant, exchanges: Vec<AssistantExchange>) {
    *assistant.export.lock().unwrap() = exchanges;
}

/// The conversation last exported. It is kept, as the window printing it may ask again.
pub fn get_assistant_export(assistant: &Assistant) -> Vec<AssistantExchange> {
    assistant.export.lock().unwrap().clone()
}

/// What the assistant remembers about the user, the oldest first.
pub async fn get_assistant_memories(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<AssistantMemoryItem>, String> {
    let memories = memory::memories(pool).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_assistant_memory",
            "Error reading the assistant memories",
        )
    })?;
    Ok(memories
        .into_iter()
        .map(|m| AssistantMemoryItem {
            id: m.id,
            text: m.text,
            created: m.created,
        })
        .collect())
}

/// Makes the assistant forget the memory `id`, from its next conversation on.
pub async fn delete_assistant_memory(
    pool: &DatabasePool,
    settings: &SettingsLock,
    id: u32,
) -> Result<(), String> {
    memory::forget(pool, id).await.map(|_| ()).map_err(|e| {
        report_error(
            e,
            settings,
            "error_assistant_memory",
            "Error deleting an assistant memory",
        )
    })
}
