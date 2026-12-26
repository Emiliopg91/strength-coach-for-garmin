//! Builds the provider the settings choose, and tells the models it offers.

use std::sync::Arc;

use tauri_plugin_log::log::warn;
use tokio::sync::Mutex;

use crate::ai::{
    LlmProvider,
    providers::{claude_code::ClaudeCodeProvider, codex::CodexProvider, copilot::CopilotProvider},
    types::ProviderId,
};

/// Models of the providers asked for them so far, while the app runs.
static MODELS: Mutex<Vec<(ProviderId, Vec<String>)>> = Mutex::const_new(Vec::new());

/// Client of `provider`, `None` while it can't be used, as when it's not installed.
pub fn build(provider: ProviderId) -> Option<Arc<dyn LlmProvider>> {
    match provider {
        ProviderId::ClaudeCode => {
            ClaudeCodeProvider::find().map(|p| Arc::new(p) as Arc<dyn LlmProvider>)
        }
        ProviderId::Codex => CodexProvider::find().map(|p| Arc::new(p) as Arc<dyn LlmProvider>),
        ProviderId::Copilot => CopilotProvider::find().map(|p| Arc::new(p) as Arc<dyn LlmProvider>),
    }
}

/// Whether `provider` can be used.
pub fn is_ready(provider: ProviderId) -> bool {
    build(provider).is_some()
}

/// Models `provider` offers, the default one first. Asked to it once: none, to ask again the next
/// time, if it can't tell.
pub async fn models(provider: ProviderId) -> Vec<String> {
    let mut known = MODELS.lock().await;
    if let Some((_, models)) = known.iter().find(|(id, _)| *id == provider) {
        return models.clone();
    }
    let Some(client) = build(provider) else {
        return Vec::new();
    };
    match client.models().await {
        Ok(models) => {
            if !models.is_empty() {
                known.push((provider, models.clone()));
            }
            models
        }
        Err(e) => {
            warn!("Could not get the models of {}: {e}", provider.name());
            Vec::new()
        }
    }
}

/// The model to use of the `offered` ones: the `chosen` one, or the default one if it isn't offered.
/// Without knowing what is offered, the chosen one, empty to leave it to the provider.
pub fn model_or_default(offered: &[String], chosen: Option<&str>) -> String {
    let chosen = chosen.unwrap_or_default();
    match offered.first() {
        Some(default) if !offered.iter().any(|m| m == chosen) => default.clone(),
        _ => chosen.to_string(),
    }
}
