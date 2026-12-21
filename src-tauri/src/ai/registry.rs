//! Builds the provider the settings choose, with the API key of the profile.

use std::sync::Arc;

use crate::{
    ai::{
        LlmProvider,
        claude::ClaudeProvider,
        types::{AiError, ProviderId},
    },
    garmin::connect::credentials::Credential,
    utils::constants,
};

/// Client of `provider`, `None` while the profile has no API key for it.
pub async fn build(provider: ProviderId) -> Result<Option<Arc<dyn LlmProvider>>, AiError> {
    let Some(key) = api_key(provider).await? else {
        return Ok(None);
    };
    Ok(Some(match provider {
        ProviderId::Claude => Arc::new(ClaudeProvider::new(&key)?),
    }))
}

/// API key of `provider` for the profile, `None` if there is none.
pub async fn api_key(provider: ProviderId) -> Result<Option<String>, AiError> {
    keyring(
        move |entry| match entry.get() {
            Ok(key) => Ok(Some(key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e),
        },
        provider,
    )
    .await
}

/// Stores `key` as the API key of `provider` for the profile, or deletes it if empty.
pub async fn set_api_key(provider: ProviderId, key: String) -> Result<(), AiError> {
    keyring(
        move |entry| {
            let key = key.trim();
            if key.is_empty() {
                entry.delete_if_present()
            } else {
                entry.set(key)
            }
        },
        provider,
    )
    .await
}

/// Runs `op` on the keyring entry of `provider` for the profile, out of the async runtime as the
/// keyring blocks.
async fn keyring<T: Send + 'static>(
    op: impl FnOnce(&Credential) -> keyring::Result<T> + Send + 'static,
    provider: ProviderId,
) -> Result<T, AiError> {
    let entry = Credential::new(format!("{}:ai.{provider}", *constants::PROFILE_NAME));
    tokio::task::spawn_blocking(move || op(&entry))
        .await
        .expect("Keyring task panicked")
        .map_err(|e| AiError::Other(format!("Keyring error: {e}")))
}
