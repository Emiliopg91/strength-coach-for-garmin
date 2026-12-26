//! What the providers that run a command installed on the computer share: finding it, keeping its
//! process open between questions and writing to it.

use std::path::{Path, PathBuf};

use serde_json::Value;
use tokio::{io::AsyncWriteExt, process::ChildStdin, sync::OwnedMutexGuard};

use crate::ai::types::{AiError, ChatRequest, Message, Part, Role, StopReason, StreamEvent, Turn};

/// The session while a question is answered: if the answer doesn't finish, as when it's
/// cancelled, the process is left mid-answer, so it's killed.
pub(super) struct SessionSlot<S> {
    guard: OwnedMutexGuard<Option<S>>,
    finished: bool,
}

impl<S> SessionSlot<S> {
    pub(super) fn new(guard: OwnedMutexGuard<Option<S>>) -> Self {
        Self {
            guard,
            finished: false,
        }
    }

    pub(super) fn session(&mut self) -> Option<&mut S> {
        self.guard.as_mut()
    }

    pub(super) fn set(&mut self, session: S) {
        *self.guard = Some(session);
    }

    pub(super) fn finish(&mut self) {
        self.finished = true;
    }
}

impl<S> Drop for SessionSlot<S> {
    fn drop(&mut self) {
        if !self.finished {
            *self.guard = None;
        }
    }
}

/// Text of the last message of `request`, the question.
pub(super) fn question(request: &ChatRequest) -> String {
    request.messages.last().map(text).unwrap_or_default()
}

/// The question, after the messages before it, for a process that hasn't seen them.
pub(super) fn with_history(request: &ChatRequest) -> String {
    let Some((last, previous)) = request.messages.split_last() else {
        return String::new();
    };
    if previous.is_empty() {
        return text(last);
    }
    let history = previous
        .iter()
        .map(|m| {
            let who = match m.role {
                Role::User => "User",
                Role::Assistant => "Assistant",
            };
            format!("{who}: {}", text(m))
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    format!(
        "Earlier in this conversation:\n\n{history}\n\nThe user now says:\n\n{}",
        text(last)
    )
}

fn text(message: &Message) -> String {
    message
        .parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => text.as_str(),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Writes `value` as a line to the process of the provider `name`.
pub(super) async fn write_line(
    stdin: &mut ChildStdin,
    value: &Value,
    name: &str,
) -> Result<(), AiError> {
    let mut line = value.to_string();
    line.push('\n');
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|e| AiError::Connection(format!("{name} closed: {e}")))?;
    stdin
        .flush()
        .await
        .map_err(|e| AiError::Connection(format!("{name} closed: {e}")))
}

/// Path of the command `name`: in the `PATH`, or in one of the `known` folders its installers put it
/// in, as an app opened from the desktop may not have the `PATH` of the shell.
pub(super) fn find_program(name: &str, known: &[PathBuf]) -> Option<PathBuf> {
    // On Windows, npm installs a script instead of a program
    let files: &[String] = if cfg!(windows) {
        &[format!("{name}.exe"), format!("{name}.cmd")]
    } else {
        &[name.to_string()]
    };
    let in_path = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    in_path
        .iter()
        .chain(known)
        .flat_map(|dir| files.iter().map(|file| dir.join(file)))
        .find(|p| is_file(p))
}

fn is_file(path: &Path) -> bool {
    path.metadata().is_ok_and(|m| m.is_file())
}

/// The reply of a turn while it arrives: the text after the last tool call.
#[derive(Default)]
pub(super) struct Reply(String);

impl Reply {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What was written so far only led to what comes next: it's left out.
    pub(super) fn preamble(&mut self, sink: &(dyn Fn(StreamEvent) + Sync)) {
        self.0.clear();
        sink(StreamEvent::ToolUse);
    }

    pub(super) fn push(&mut self, text: &str, sink: &(dyn Fn(StreamEvent) + Sync)) {
        self.0.push_str(text);
        sink(StreamEvent::TextDelta(text.to_string()));
    }

    /// The turn it makes, which ended for `stop`.
    pub(super) fn turn(&mut self, stop: StopReason) -> Turn {
        let text = std::mem::take(&mut self.0);
        let parts = if text.trim().is_empty() {
            Vec::new()
        } else {
            vec![Part::Text(text)]
        };
        Turn { parts, stop }
    }
}
