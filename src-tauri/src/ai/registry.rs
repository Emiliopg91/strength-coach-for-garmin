//! Builds the provider the settings choose.

use std::sync::Arc;

use crate::ai::{LlmProvider, claude_code::ClaudeCodeProvider, types::ProviderId};

/// Client of `provider`, `None` while it can't be used, as when it's not installed.
pub fn build(provider: ProviderId) -> Option<Arc<dyn LlmProvider>> {
    match provider {
        ProviderId::ClaudeCode => {
            ClaudeCodeProvider::find().map(|p| Arc::new(p) as Arc<dyn LlmProvider>)
        }
    }
}

/// Whether `provider` can be used.
pub fn is_ready(provider: ProviderId) -> bool {
    match provider {
        ProviderId::ClaudeCode => ClaudeCodeProvider::find().is_some(),
    }
}
