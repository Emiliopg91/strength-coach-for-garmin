use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU8, Ordering},
};

use tauri::ipc::Channel;
use tauri_plugin_log::log::warn;
use tokio::sync::watch;

use crate::{
    ai::{
        LlmProvider, registry,
        types::{Message, ProviderId},
    },
    dao::assistant_memory::AssistantMemory,
    dto::assistant::{AssistantExchange, AssistantStreamEvent},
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
    /// Where what the assistant does while it answers goes, while it answers
    channel: Mutex<Option<Channel<AssistantStreamEvent>>>,
    /// Whether the user approved or declined every change of the question being answered, so
    /// they aren't asked to confirm each one: one of the `ANSWER_*` values
    answer_all: AtomicU8,
    /// The conversation last exported, for the window that prints it
    pub(in crate::logic::assistant) export: Mutex<Vec<AssistantExchange>>,
}

const ANSWER_EACH: u8 = 0;
const ANSWER_APPROVE_ALL: u8 = 1;
const ANSWER_DECLINE_ALL: u8 = 2;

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

    /// Takes the question that starts as the one [`cancel`](Self::cancel) stops and
    /// [`send`](Self::send) sends to through `channel`, returning what tells it to stop.
    pub(in crate::logic::assistant) fn start(
        &self,
        channel: Channel<AssistantStreamEvent>,
    ) -> watch::Receiver<bool> {
        let (tx, rx) = watch::channel(false);
        *self.cancel.lock().unwrap() = Some(tx);
        *self.channel.lock().unwrap() = Some(channel);
        // Each question asks again
        self.answer_all.store(ANSWER_EACH, Ordering::Relaxed);
        rx
    }

    /// The question sent through `channel` ended: nothing more is sent through it.
    pub(in crate::logic::assistant) fn finish(&self, channel: &Channel<AssistantStreamEvent>) {
        let mut current = self.channel.lock().unwrap();
        if current.as_ref().is_some_and(|c| c.id() == channel.id()) {
            *current = None;
        }
    }

    /// Sends `event` to the question being answered, if any.
    pub(crate) fn send(&self, event: AssistantStreamEvent) {
        if let Some(channel) = self.channel.lock().unwrap().as_ref()
            && let Err(e) = channel.send(event)
        {
            warn!("Error sending to the assistant panel: {e}");
        }
    }

    /// How the user answered every change of the question being answered: `Some(true)` if they
    /// approved them all, `Some(false)` if they declined them all, `None` if they answer each.
    pub(crate) fn answer_all(&self) -> Option<bool> {
        match self.answer_all.load(Ordering::Relaxed) {
            ANSWER_APPROVE_ALL => Some(true),
            ANSWER_DECLINE_ALL => Some(false),
            _ => None,
        }
    }

    /// Approves, or declines, every change the question being answered still asks for.
    pub(crate) fn set_answer_all(&self, approve: bool) {
        let answer = if approve {
            ANSWER_APPROVE_ALL
        } else {
            ANSWER_DECLINE_ALL
        };
        self.answer_all.store(answer, Ordering::Relaxed);
    }

    /// Stops the question being answered, if any.
    pub(in crate::logic::assistant) fn cancel(&self) {
        if let Some(tx) = self.cancel.lock().unwrap().take() {
            let _ = tx.send(true);
        }
    }
}
