use std::sync::{Arc, Mutex};

use tokio::sync::watch;

use crate::ai::{
    LlmProvider, registry,
    types::{AiError, Message, ProviderId},
};

/// The assistant of the app: its conversation lives in memory, until it's reset or the app closes.
#[derive(Default)]
pub struct Assistant {
    /// Messages of the conversation, as the model sees them. Held for the whole of a question, so
    /// questions go one at a time
    pub(in crate::logic::assistant) conversation: tokio::sync::Mutex<Vec<Message>>,
    /// Client of the provider last used, built again when the provider or its key change
    provider: Mutex<Option<Arc<dyn LlmProvider>>>,
    /// Cancels the question being answered
    cancel: Mutex<Option<watch::Sender<bool>>>,
}

impl Assistant {
    /// Client of `id`, `None` while the profile has no API key for it.
    pub(in crate::logic::assistant) async fn provider(
        &self,
        id: ProviderId,
    ) -> Result<Option<Arc<dyn LlmProvider>>, AiError> {
        if let Some(provider) = self.provider.lock().unwrap().as_ref()
            && provider.id() == id
        {
            return Ok(Some(provider.clone()));
        }
        let provider = registry::build(id).await?;
        self.provider.lock().unwrap().clone_from(&provider);
        Ok(provider)
    }

    /// Forgets the client built, so the next question reads the API key again.
    pub(in crate::logic::assistant) fn forget_provider(&self) {
        *self.provider.lock().unwrap() = None;
    }

    /// Takes the question that starts as the one [`cancel`](Self::cancel) stops, returning what
    /// tells it to stop.
    pub(in crate::logic::assistant) fn start(&self) -> watch::Receiver<bool> {
        let (tx, rx) = watch::channel(false);
        *self.cancel.lock().unwrap() = Some(tx);
        rx
    }

    /// Stops the question being answered, if any.
    pub(in crate::logic::assistant) fn cancel(&self) {
        if let Some(tx) = self.cancel.lock().unwrap().take() {
            let _ = tx.send(true);
        }
    }
}
