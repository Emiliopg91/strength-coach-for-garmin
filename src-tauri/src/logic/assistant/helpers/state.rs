use std::sync::{Arc, Mutex};

use tokio::sync::watch;

use crate::{
    ai::{
        LlmProvider, registry,
        types::{Message, ProviderId},
    },
    dao::assistant_memory::AssistantMemory,
};

/// The assistant of the app: its conversation lives in memory, until it's reset or the app closes.
#[derive(Default)]
pub struct Assistant {
    /// Messages of the conversation, as the model sees them. Held for the whole of a question, so
    /// questions go one at a time
    pub(in crate::logic::assistant) conversation: tokio::sync::Mutex<Vec<Message>>,
    /// The memories of the user as the conversation started: those saved since are in the
    /// conversation, and changing the instructions would restart the model
    pub(in crate::logic::assistant) memories: Mutex<Vec<AssistantMemory>>,
    /// Client of the provider last used, built again when the provider changes
    provider: Mutex<Option<Arc<dyn LlmProvider>>>,
    /// Cancels the question being answered
    cancel: Mutex<Option<watch::Sender<bool>>>,
}

impl Assistant {
    /// Client of `id`, `None` while it can't be used.
    pub(in crate::logic::assistant) fn provider(
        &self,
        id: ProviderId,
    ) -> Option<Arc<dyn LlmProvider>> {
        if let Some(provider) = self.provider.lock().unwrap().as_ref()
            && provider.id() == id
        {
            return Some(provider.clone());
        }
        let provider = registry::build(id);
        self.provider.lock().unwrap().clone_from(&provider);
        provider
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
