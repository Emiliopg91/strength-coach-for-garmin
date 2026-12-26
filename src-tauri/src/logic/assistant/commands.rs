use rusqlite_orm::database::DatabasePool;
use tauri::{AppHandle, Manager, State, WebviewWindow, ipc::Channel};
use tauri_plugin_log::log::info;

use crate::{
    SettingsLock,
    ai::types::{Effort, ProviderId},
    dto::assistant::{
        AiProviderInfo, AssistantExchange, AssistantMemoryItem, AssistantReply,
        AssistantStreamEvent,
    },
    logic::{
        assistant::{self, helpers::state::Assistant},
        settings_language,
    },
    utils::{
        translations::translate,
        ui::{open_window, print_to_pdf},
    },
};

/// The AI providers the assistant can use, with their models, what the user chose for each and
/// whether it's ready. On failure, shows a persistent error notification and rejects with the
/// message.
#[tauri_rs_ts_ipc::command]
pub async fn get_ai_providers(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<AiProviderInfo>, String> {
    assistant::get_ai_providers(&pool, &settings).await
}

/// Makes the assistant use `provider`, or turns it off without one, and notifies it. On failure,
/// shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn select_ai_provider(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    provider: Option<ProviderId>,
) -> Result<(), String> {
    assistant::select_ai_provider(&pool, &settings, provider).await
}

/// Stores the `model` and `effort` of `provider`, and notifies it. On failure, shows a persistent
/// error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn update_ai_provider(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    provider: ProviderId,
    model: String,
    effort: Effort,
) -> Result<(), String> {
    assistant::update_ai_provider(&pool, &settings, provider, model, effort).await
}

/// Asks `question` to the assistant in `conversation`, an id the panel gives, which starts if it
/// isn't open, with the provider in use, its model and effort. The reply, and what the assistant
/// does meanwhile, arrive through `on_event`. The questions of a conversation go one at a time,
/// while those of different ones are answered at once. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn ask_assistant(
    pool: State<'_, DatabasePool>,
    assistant: State<'_, Assistant>,
    settings: State<'_, SettingsLock>,
    conversation: u32,
    question: String,
    on_event: Channel<AssistantStreamEvent>,
) -> Result<AssistantReply, String> {
    assistant::ask_assistant(
        &pool,
        &assistant,
        &settings,
        on_event,
        conversation,
        question,
    )
    .await
}

/// Suggests a title for the conversation that starts with `question`, about `subject` (its name) if
/// any, with the model in use. It is apart from the conversation, so it can be asked for while the
/// question is answered. `None` if it can't be had.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn suggest_assistant_title(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
    question: String,
    subject: Option<String>,
) -> Result<Option<String>, String> {
    Ok(assistant::suggest_assistant_title(&pool, &settings, question, subject).await)
}

/// Stops the question being answered in `conversation`, whose reply ends as cancelled.
#[tauri_rs_ts_ipc::command]
pub async fn cancel_assistant(
    assistant: State<'_, Assistant>,
    conversation: u32,
) -> Result<(), String> {
    assistant::cancel_assistant(&assistant, conversation);
    Ok(())
}

/// Forgets `conversation`, stopping the question being answered in it, if any.
#[tauri_rs_ts_ipc::command]
pub async fn close_assistant_conversation(
    assistant: State<'_, Assistant>,
    conversation: u32,
) -> Result<(), String> {
    assistant::close_assistant_conversation(&assistant, conversation);
    Ok(())
}

/// What the assistant remembers about the user between conversations, the oldest first. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn get_assistant_memories(
    pool: State<'_, DatabasePool>,
    settings: State<'_, SettingsLock>,
) -> Result<Vec<AssistantMemoryItem>, String> {
    assistant::get_assistant_memories(&pool, &settings).await
}

/// Makes the assistant forget the memory `id`, from the next question of each conversation on. On
/// failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command]
pub async fn delete_assistant_memory(
    pool: State<'_, DatabasePool>,
    assistant: State<'_, Assistant>,
    settings: State<'_, SettingsLock>,
    id: u32,
) -> Result<(), String> {
    assistant::delete_assistant_memory(&pool, &assistant, &settings, id).await
}

/// Opens the hidden window that prints the conversation `exchanges` to PDF, once it calls
/// `assistant_export_ready`.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn export_assistant_conversation(
    app: AppHandle,
    assistant: State<'_, Assistant>,
    exchanges: Vec<AssistantExchange>,
) -> Result<(), String> {
    assistant::set_assistant_export(&assistant, exchanges);
    open_window(&app, "conversation", None)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The conversation the export window prints.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn get_assistant_export(
    assistant: State<'_, Assistant>,
) -> Result<Vec<AssistantExchange>, String> {
    Ok(assistant::get_assistant_export(&assistant))
}

/// Called by the export window once rendered: asks where to save the PDF (defaulting to the
/// downloads dir), prints it there and opens it. The window is closed when done, on cancel or on
/// error.
#[tauri_rs_ts_ipc::command]
pub async fn assistant_export_ready(window: WebviewWindow) -> Result<(), String> {
    info!("Assistant conversation ready, printing");
    let lang = settings_language(&window.state::<SettingsLock>());
    print_to_pdf(window, &translate("assistant_conversation", lang)).await
}
