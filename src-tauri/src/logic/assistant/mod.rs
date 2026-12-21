pub mod commands;
pub mod helpers;

use std::{future::pending, pin::pin};

use futures_util::future::{Either, select};
use tauri::{AppHandle, Runtime};
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    SettingsLock,
    ai::{
        registry,
        types::{
            AiError, ChatRequest, Message, Origin, Part, ProviderId, Role, StopReason, StreamEvent,
        },
    },
    dto::assistant::{AiProviderInfo, AssistantReply, AssistantReplyEnd},
    logic::{
        assistant::helpers::{context, state::Assistant},
        report_error,
    },
    utils::events::AssistantDelta,
};

/// The providers the assistant can use, and whether the profile has an API key for each.
pub async fn get_ai_providers(settings: &SettingsLock) -> Result<Vec<AiProviderInfo>, String> {
    let mut providers = Vec::new();
    for id in ProviderId::ALL {
        let has_key = registry::api_key(id)
            .await
            .map_err(|e| report_error(e, settings, "error_assistant", "Error reading the API key"))?
            .is_some();
        providers.push(AiProviderInfo {
            id,
            models: id.models().iter().map(|m| m.to_string()).collect(),
            has_key,
        });
    }
    Ok(providers)
}

/// Stores `key` as the API key of `provider` for the profile, or deletes it if empty.
pub async fn set_ai_api_key(
    assistant: &Assistant,
    settings: &SettingsLock,
    provider: ProviderId,
    key: String,
) -> Result<(), String> {
    registry::set_api_key(provider, key)
        .await
        .map_err(|e| report_error(e, settings, "error_assistant", "Error storing the API key"))?;
    assistant.forget_provider();
    Ok(())
}

/// Asks `question` to the assistant, in the conversation so far, sending the reply to the
/// frontend of `app` while it arrives. The question and its reply join the conversation only if
/// the reply is complete or truncated.
pub async fn ask_assistant<R: Runtime>(
    assistant: &Assistant,
    settings: &SettingsLock,
    app: &AppHandle<R>,
    question: String,
) -> Result<AssistantReply, String> {
    let res = ask(assistant, settings, app, question).await;
    res.map_err(|e| report_error(e, settings, "error_assistant", "Error asking the assistant"))
}

async fn ask<R: Runtime>(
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
        .await?
        .ok_or_else(|| AiError::Other(format!("There is no API key for {id}")))?;

    // Taken before the conversation, so a question waiting for another one can be cancelled
    let mut cancelled = assistant.start();
    let mut conversation = assistant.conversation.lock().await;
    let mut messages = conversation.clone();
    messages.push(Message::user(vec![Part::Text(question)]));
    let request = ChatRequest {
        model: id.model_or_default(&settings.ai_model).to_string(),
        system: context::system_prompt(&settings),
        context: context::context(),
        messages,
        effort: settings.ai_effort,
    };

    let sink = |event| match event {
        StreamEvent::TextDelta(text) => {
            let _ = AssistantDelta(text).emit(app);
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
            origin: Some(Origin {
                provider: id,
                state: turn.state,
            }),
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
