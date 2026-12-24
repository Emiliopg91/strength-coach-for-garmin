//! What the assistant is doing while it answers. Every tool takes a `status` argument, a few words
//! the model writes in the language of the user, which the panel of the assistant shows while the
//! tool runs. When the last tool running ends and the assistant does nothing new for a while, the
//! panel says it is thinking again.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

use rmcp::{handler::server::router::tool::ToolRouter, model::JsonObject};
use serde_json::{Value, json};

/// Name of the argument.
pub(crate) const STATUS_ARG: &str = "status";

/// How long the status of a tool stays after it ends, if nothing new comes.
const THINKING_AFTER: Duration = Duration::from_secs(2);

/// What the panel shows the assistant does in a conversation.
#[derive(Default)]
pub(crate) struct Progress {
    /// Tools running, to tell when the last one ends
    running: AtomicUsize,
    /// Bumped by whatever the assistant shows it does next: a tool starting, or text of its reply
    shown: AtomicU64,
}

impl Progress {
    /// The panel shows something new the assistant does, replacing the status of a tool ended.
    pub(crate) fn superseded(&self) {
        self.shown.fetch_add(1, Ordering::SeqCst);
    }

    /// Calls `thinking` after [`THINKING_AFTER`] unless something new is shown in the meantime.
    pub(crate) fn thinking_unless_superseded(
        self: Arc<Self>,
        thinking: impl FnOnce() + Send + 'static,
    ) {
        let shown = self.shown.load(Ordering::SeqCst);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(THINKING_AFTER).await;
            if self.shown.load(Ordering::SeqCst) == shown
                && self.running.load(Ordering::SeqCst) == 0
            {
                thinking();
            }
        });
    }
}

/// A tool running, counted until it ends or its call is dropped.
pub(crate) struct Running(Arc<Progress>);

impl Running {
    pub(crate) fn start(progress: Arc<Progress>) -> Self {
        progress.superseded();
        progress.running.fetch_add(1, Ordering::SeqCst);
        Self(progress)
    }

    /// The tool ended: whether it was the last one running.
    pub(crate) fn finish(self) -> bool {
        let progress = self.0.clone();
        drop(self);
        progress.running.load(Ordering::SeqCst) == 0
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.running.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Longest status shown, in characters.
const MAX_CHARS: usize = 80;

const DESCRIPTION: &str = "What you are doing with this call, shown to the user while it runs: a \
    few words in the language of the conversation, e.g. \"Reading the history of the bench press\"";

/// Adds the `status` argument, required, to the schema of every tool of `router`.
pub(crate) fn add_status_argument<S>(router: &mut ToolRouter<S>) {
    for route in router.map.values_mut() {
        let schema = Arc::make_mut(&mut route.attr.input_schema);
        schema.entry("type").or_insert_with(|| "object".into());
        if let Some(properties) = schema
            .entry("properties")
            .or_insert_with(|| json!({}))
            .as_object_mut()
        {
            properties.insert(
                STATUS_ARG.into(),
                json!({ "type": "string", "description": DESCRIPTION }),
            );
        }
        if let Some(required) = schema
            .entry("required")
            .or_insert_with(|| json!([]))
            .as_array_mut()
        {
            required.push(STATUS_ARG.into());
        }
    }
}

/// The status of a call with `arguments`, `None` without one.
pub(crate) fn status(arguments: Option<&JsonObject>) -> Option<String> {
    let text = arguments?.get(STATUS_ARG).and_then(Value::as_str)?.trim();
    (!text.is_empty()).then(|| shorten(text))
}

/// `text` up to the longest status shown.
pub(crate) fn shorten(text: &str) -> String {
    let mut short: String = text.chars().take(MAX_CHARS).collect();
    if text.chars().count() > MAX_CHARS {
        short.push('…');
    }
    short
}
