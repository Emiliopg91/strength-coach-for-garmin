use tauri::{AppHandle, State};

use crate::{
    SettingsLock,
    ai::types::ProviderId,
    dto::assistant::{AiProviderInfo, AssistantReply},
    logic::assistant::{self, helpers::state::Assistant},
};

/// The AI providers the assistant can use, with their models and whether the profile has an API
/// key for each.
#[tauri_rs_ts_ipc::command]
pub async fn get_ai_providers(
    settings: State<'_, SettingsLock>,
) -> Result<Vec<AiProviderInfo>, String> {
    assistant::get_ai_providers(&settings).await
}

/// Stores `key` as the API key of `provider` for the profile, in the system keyring, or deletes
/// it if empty.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn set_ai_api_key(
    assistant: State<'_, Assistant>,
    settings: State<'_, SettingsLock>,
    provider: ProviderId,
    key: String,
) -> Result<(), String> {
    assistant::set_ai_api_key(&assistant, &settings, provider, key).await
}

/// Asks `question` to the assistant, with the provider, model and effort of the settings. The
/// reply arrives meanwhile as `assistant_delta` events. Questions go one at a time: another one
/// waits for this. On failure, shows a persistent error notification and rejects with the message.
#[tauri_rs_ts_ipc::command(log_payload = false)]
pub async fn ask_assistant(
    app: AppHandle,
    assistant: State<'_, Assistant>,
    settings: State<'_, SettingsLock>,
    question: String,
) -> Result<AssistantReply, String> {
    assistant::ask_assistant(&assistant, &settings, &app, question).await
}

/// Stops the question being answered, whose reply ends as cancelled.
#[tauri_rs_ts_ipc::command]
pub async fn cancel_assistant(assistant: State<'_, Assistant>) -> Result<(), String> {
    assistant::cancel_assistant(&assistant);
    Ok(())
}

/// Starts a new conversation with the assistant, forgetting the current one.
#[tauri_rs_ts_ipc::command]
pub async fn reset_assistant(assistant: State<'_, Assistant>) -> Result<(), String> {
    assistant::reset_assistant(&assistant).await;
    Ok(())
}
