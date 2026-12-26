pub mod commands;
pub mod helpers;

use std::{future::pending, pin::pin};

use futures_util::future::{Either, select};
use tauri::ipc::Channel;
use tauri_plugin_log::log::warn;

use rusqlite_orm::database::DatabasePool;

use crate::{
    SettingsLock,
    ai::{
        registry,
        types::{
            AiError, ChatRequest, Effort, Message, Part, ProviderId, Role, StopReason, StreamEvent,
        },
    },
    dto::{
        assistant::{
            AiProviderInfo, AssistantExchange, AssistantMemoryItem, AssistantReply,
            AssistantReplyEnd, AssistantStreamEvent,
        },
        notifications::{NotificationDefinition, NotificationKind},
    },
    logic::{
        assistant::helpers::{
            context, memory, providers,
            state::{Assistant, Conversation, MemoryChange},
            title,
        },
        report_error, settings_language,
    },
    utils::{
        notifications::show_notification,
        translations::{translate, translate_and_replace},
    },
};

/// The providers the assistant can use, what the user chose for each and whether it's ready.
pub async fn get_ai_providers(
    pool: &DatabasePool,
    settings: &SettingsLock,
) -> Result<Vec<AiProviderInfo>, String> {
    let stored = providers::providers(pool).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_assistant",
            "Error reading the AI providers",
        )
    })?;
    let mut infos = Vec::with_capacity(stored.len());
    for p in stored {
        let id = p.provider;
        // Asking starts the provider: only the one in use
        let models = if p.active {
            registry::models(id).await
        } else {
            Vec::new()
        };
        infos.push(AiProviderInfo {
            id,
            name: id.name().to_string(),
            model: registry::model_or_default(&models, p.model.as_deref()),
            models,
            effort: p.effort,
            active: p.active,
            ready: registry::is_ready(id),
        });
    }
    Ok(infos)
}

/// Makes the assistant use `provider`, or turns it off if `None`. What was chosen for each
/// provider is kept.
pub async fn select_ai_provider(
    pool: &DatabasePool,
    settings: &SettingsLock,
    provider: Option<ProviderId>,
) -> Result<(), String> {
    notify_saved(providers::select(pool, provider).await, settings)
}

/// Stores the `model` and `effort` of `provider`. The conversation so far is kept.
pub async fn update_ai_provider(
    pool: &DatabasePool,
    settings: &SettingsLock,
    provider: ProviderId,
    model: String,
    effort: Effort,
) -> Result<(), String> {
    notify_saved(
        providers::update(pool, provider, model, effort).await,
        settings,
    )
}

/// Notifies how saving the settings of the assistant went.
fn notify_saved(res: Result<(), String>, settings: &SettingsLock) -> Result<(), String> {
    res.map_err(|e| {
        report_error(
            e,
            settings,
            "error_update_settings",
            "Error updating the AI provider",
        )
    })?;
    let lang = settings.read().unwrap().language;
    show_notification(NotificationDefinition {
        title: translate("ok_update_settings", lang),
        body: String::new(),
        kind: NotificationKind::Temporal,
    });
    Ok(())
}

/// Asks `question` to the assistant in the conversation `id`, which starts if it isn't open,
/// sending the reply through `channel` while it arrives. The question and its reply join the conversation only if the reply
/// is complete or truncated.
pub async fn ask_assistant(
    pool: &DatabasePool,
    assistant: &Assistant,
    settings: &SettingsLock,
    channel: Channel<AssistantStreamEvent>,
    id: u32,
    question: String,
) -> Result<AssistantReply, String> {
    let conversation = assistant.open(id);
    let res = ask(pool, &conversation, settings, &channel, id, question).await;
    conversation.finish(&channel);
    res.map_err(|e| {
        let lang = settings_language(settings);
        let reason = match e {
            AiError::SignedOut(name) => translate_and_replace("ai_signed_out", &[name], lang),
            AiError::Outdated(name) => translate_and_replace("ai_outdated", &[name], lang),
            e => e.to_string(),
        };
        report_error(
            reason,
            settings,
            "error_assistant",
            "Error asking the assistant",
        )
    })
}

async fn ask(
    pool: &DatabasePool,
    conversation: &Conversation,
    settings: &SettingsLock,
    channel: &Channel<AssistantStreamEvent>,
    conversation_id: u32,
    question: String,
) -> Result<AssistantReply, AiError> {
    // Taken before anything else, so a question waiting for another one can be cancelled
    let mut cancelled = conversation.start(channel.clone());
    let settings = settings.read().unwrap().clone();
    let chosen = providers::active(pool)
        .await
        .map_err(AiError::Other)?
        .ok_or_else(|| AiError::Other("The assistant is off".into()))?;
    let id = chosen.provider;
    let provider = conversation
        .provider(id)
        .ok_or_else(|| AiError::Other(format!("{} can't be used", id.name())))?;

    let mut history = conversation.messages.lock().await;
    let mut changes = conversation.memory_changes();
    if history.is_empty() {
        // Already in the memories read now
        conversation.memory_changes_told(changes.len());
        changes.clear();
        *conversation.memories.lock().unwrap() =
            memory::memories(pool).await.map_err(AiError::Other)?;
    }
    let system = context::system_prompt(&settings, &conversation.memories.lock().unwrap());
    let mut messages = history.clone();
    let question = match context::memory_changes(&changes) {
        Some(note) => format!("{note}\n\n{question}"),
        None => question,
    };
    messages.push(Message::user(vec![Part::Text(question)]));
    let request = ChatRequest {
        conversation: conversation_id,
        model: providers::model(pool, id).await.map_err(AiError::Other)?,
        system,
        context: context::context(),
        messages,
        effort: chosen.effort,
    };

    let lang = settings.language;
    let sink = |event| {
        // Replaces the status of a tool ended, so it doesn't turn into thinking later
        conversation.progress.superseded();
        conversation.send(match event {
            StreamEvent::TextDelta(text) => AssistantStreamEvent::Delta(text),
            // Until the tool tells what it does, if it does
            StreamEvent::ToolUse => {
                AssistantStreamEvent::Activity(translate("assistant_thinking", lang))
            }
        });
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

    let text = turn.text();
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
        *history = messages;
        // Only now: a question cancelled or failed is left out, with the changes it told
        conversation.memory_changes_told(changes.len());
    }
    Ok(AssistantReply { text, end })
}

/// A title for the conversation that starts with `question`, about `subject` if any, suggested by
/// the model in use. `None` if it can't be had, which is only logged: the user didn't ask for it.
pub async fn suggest_assistant_title(
    pool: &DatabasePool,
    settings: &SettingsLock,
    question: String,
    subject: Option<String>,
) -> Option<String> {
    title::suggest(pool, settings, &question, subject.as_deref())
        .await
        .inspect_err(|e| warn!("No title for the conversation: {e}"))
        .ok()
}

/// Stops the question being answered in the conversation `id`, if any.
pub fn cancel_assistant(assistant: &Assistant, id: u32) {
    if let Some(conversation) = assistant.conversation(id) {
        conversation.cancel();
    }
}

/// Forgets the conversation `id`, stopping the question being answered in it, if any.
pub fn close_assistant_conversation(assistant: &Assistant, id: u32) {
    assistant.close(id);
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

/// Makes the assistant forget the memory `id`, from the next question of each conversation on.
pub async fn delete_assistant_memory(
    pool: &DatabasePool,
    assistant: &Assistant,
    settings: &SettingsLock,
    id: u32,
) -> Result<(), String> {
    memory::forget(pool, id).await.map_err(|e| {
        report_error(
            e,
            settings,
            "error_assistant_memory",
            "Error deleting an assistant memory",
        )
    })?;
    assistant.memory_changed(&MemoryChange::Forgotten(id), None);
    Ok(())
}
