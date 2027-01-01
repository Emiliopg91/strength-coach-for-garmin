use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, Ordering},
    },
};

use rusqlite_orm::database::DatabasePool;
use tauri::ipc::Channel;
use tauri_plugin_log::log::warn;
use tokio::sync::watch;

use crate::{
    ai::{
        LlmProvider, registry,
        types::{Message, ProviderId},
    },
    dao::assistant::memory::AssistantMemory,
    dto::{
        assistant::{AssistantExchange, AssistantStreamEvent},
        foods::Food,
    },
    logic::assistant::helpers::providers,
    mcp::status::Progress,
};

/// The assistant of the app: its conversations live in memory, until they're closed or the app is.
#[derive(Default)]
pub struct Assistant {
    /// The open conversations, by the id the panel gives them
    conversations: Mutex<HashMap<u32, Arc<Conversation>>>,
    /// The conversation last exported, for the window that prints it
    pub(in crate::logic::assistant) export: Mutex<Vec<AssistantExchange>>,
}

impl Assistant {
    /// The conversation `id`, a new one if it isn't open.
    pub(crate) fn open(&self, id: u32) -> Arc<Conversation> {
        self.conversations
            .lock()
            .unwrap()
            .entry(id)
            .or_default()
            .clone()
    }

    /// The conversation `id`, if it's open.
    pub(crate) fn conversation(&self, id: u32) -> Option<Arc<Conversation>> {
        self.conversations.lock().unwrap().get(&id).cloned()
    }

    /// Leaves `change` to tell in the next question of every open conversation but `except`, the
    /// one that made it, if any.
    pub(crate) fn memory_changed(&self, change: &MemoryChange, except: Option<u32>) {
        for (id, conversation) in self.conversations.lock().unwrap().iter() {
            if Some(*id) != except {
                conversation
                    .memory_changes
                    .lock()
                    .unwrap()
                    .push(change.clone());
            }
        }
    }

    /// Forgets the conversation `id`, stopping the question being answered in it, if any.
    pub(crate) fn close(&self, id: u32) {
        let closed = self.conversations.lock().unwrap().remove(&id);
        if let Some(conversation) = closed {
            conversation.cancel();
        }
    }
}

/// A change in the memories of the user, made after a conversation read them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MemoryChange {
    Saved { id: u32, text: String },
    Forgotten(u32),
}

/// A conversation with the assistant. Each has its own client of the provider, so they are
/// answered at the same time.
#[derive(Default)]
pub(crate) struct Conversation {
    /// Messages of the conversation, as the model sees them. Held for the whole of a question, so
    /// the questions of a conversation go one at a time
    pub(in crate::logic::assistant) messages: tokio::sync::Mutex<Vec<Message>>,
    /// The memories of the user as the conversation started. Later changes are told with the
    /// questions, as changing the instructions would restart the model
    pub(in crate::logic::assistant) memories: Mutex<Vec<AssistantMemory>>,
    /// Changes in the memories the model hasn't been told yet, in order
    memory_changes: Mutex<Vec<MemoryChange>>,
    /// Client of the provider last used, built again when the provider changes
    provider: Mutex<Option<Arc<dyn LlmProvider>>>,
    /// Cancels the question being answered
    cancel: Mutex<Option<watch::Sender<bool>>>,
    /// Where what the assistant does while it answers goes, while it answers
    channel: Mutex<Option<Channel<AssistantStreamEvent>>>,
    /// Whether the user approved or declined every change of the question being answered, so
    /// they aren't asked to confirm each one: one of the `ANSWER_*` values
    answer_all: AtomicU8,
    /// Whether it can go out to the web to answer the current question
    web_access: Mutex<Arc<WebAccess>>,
    /// Foods of Connect its tools found, by id: the only ones it can log. Kept here as the MCP server
    /// may be a new one in each call
    foods: Mutex<HashMap<String, Food>>,
    /// What the panel shows the assistant does in it
    pub(crate) progress: Arc<Progress>,
}

/// Permission of the user to go out to the web while a question is answered, asked once.
#[derive(Default)]
pub(crate) struct WebAccess(tokio::sync::Mutex<Option<bool>>);

impl WebAccess {
    /// What the user answered, given by `ask` the first time. Accesses requested meanwhile wait for
    /// that answer.
    pub(crate) async fn get_or_ask(&self, ask: impl Future<Output = bool>) -> bool {
        let mut answer = self.0.lock().await;
        match *answer {
            Some(approved) => approved,
            None => *answer.insert(ask.await),
        }
    }
}

const ANSWER_EACH: u8 = 0;
const ANSWER_APPROVE_ALL: u8 = 1;
const ANSWER_DECLINE_ALL: u8 = 2;

impl Conversation {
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

    /// What the provider answering finds in the web for `query`.
    pub(crate) async fn search_web(
        &self,
        pool: &DatabasePool,
        query: &str,
    ) -> Result<String, String> {
        let provider = self.provider.lock().unwrap().clone();
        let provider = provider.ok_or("Nothing is being answered")?;
        let model = providers::model(pool, provider.id()).await?;
        provider
            .search_web(&model, query)
            .await
            .map_err(|e| e.to_string())
    }

    /// The changes in the memories the model hasn't been told yet, in order.
    pub(crate) fn memory_changes(&self) -> Vec<MemoryChange> {
        self.memory_changes.lock().unwrap().clone()
    }

    /// The model knows the first `count` changes in the memories: they aren't told again.
    pub(crate) fn memory_changes_told(&self, count: usize) {
        self.memory_changes.lock().unwrap().drain(..count);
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
        // A new one: a prompt left open by the previous question must not answer for this one
        *self.web_access.lock().unwrap() = Arc::default();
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

    /// Remembers `foods`, found by the tools, to log them later.
    pub(crate) fn remember_foods(&self, foods: Vec<Food>) {
        self.foods
            .lock()
            .unwrap()
            .extend(foods.into_iter().map(|food| (food.id.clone(), food)));
    }

    /// The food `id`, if the tools found it.
    pub(crate) fn food(&self, id: &str) -> Option<Food> {
        self.foods.lock().unwrap().get(id).cloned()
    }

    /// The permission to go out to the web for the question being answered.
    pub(crate) fn web_access(&self) -> Arc<WebAccess> {
        self.web_access.lock().unwrap().clone()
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
