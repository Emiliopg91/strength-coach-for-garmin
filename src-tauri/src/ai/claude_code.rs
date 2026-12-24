//! Claude through Claude Code, the `claude` command installed on the computer: it answers with the
//! sign-in of that command (such as a Claude subscription), and reads the data of the profile
//! through the MCP server the app serves ([`crate::mcp`]). It can go out to the web with the tools
//! of Claude Code, which asks that server for the permission of the user each time.
//!
//! A conversation is one `claude -p` process, kept open between questions and fed in stream-json,
//! so it holds the conversation in memory, tool results included, and nothing is saved to disk.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};

use serde_json::{Value, json};
use tauri_plugin_log::log::{debug, warn};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::{Mutex, OwnedMutexGuard},
};

use crate::{
    ai::{
        LlmProvider, TextFuture, TurnFuture,
        types::{
            AiError, ChatRequest, Effort, Part, ProviderId, Role, StopReason, StreamEvent, Turn,
        },
    },
    mcp::{
        self,
        tools::web::{APPROVE_TOOL, WEB_TOOLS},
    },
    utils::constants,
};

pub struct ClaudeCodeProvider {
    program: PathBuf,
    session: Arc<Mutex<Option<Session>>>,
}

/// An open `claude` process and what it was started with.
struct Session {
    /// Killed when dropped
    _child: Child,
    stdin: ChildStdin,
    stdout: Lines<BufReader<ChildStdout>>,
    /// Model, effort and instructions, fixed for the life of the process
    config: (String, Effort, String),
    /// Messages of the conversation the process has seen
    seen: usize,
}

impl ClaudeCodeProvider {
    /// The provider, `None` if Claude Code is not installed.
    pub fn find() -> Option<Self> {
        program().map(|program| Self {
            program,
            session: Arc::default(),
        })
    }

    /// The `claude` command with what every use of it shares: isolated from the user's setup, and
    /// only the `tools` of Claude Code given, besides those of the MCP config added to it, if any.
    fn command(&self, model: &str, effort: Effort, system: &str, tools: &[&str]) -> Command {
        let effort = match effort {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        };
        let mut command = Command::new(&self.program);
        command
            .args(["-p", "--no-session-persistence"])
            .args(["--model", model, "--effort", effort])
            .args(["--system-prompt", system])
            // Never the shell or files
            .args(["--tools", &tools.join(",")])
            .arg("--strict-mcp-config")
            // Neither the user's settings (hooks, plugins…) nor commands apply here
            .args(["--setting-sources", ""])
            .arg("--disable-slash-commands")
            // Nor the connectors of the claude.ai account (Garmin and others)
            .env("ENABLE_CLAUDEAI_MCP_SERVERS", "false")
            // Away from any project, whose CLAUDE.md it would read
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        command
    }

    /// Starts a `claude` process for `request`.
    fn spawn(&self, request: &ChatRequest) -> Result<Session, AiError> {
        // A file, so the token in it isn't in the command line other users can see
        let mcp = mcp::config_file()
            .ok_or_else(|| AiError::Other("The data of the profile can't be served".into()))?;
        let system = format!("{}\n\n{}", request.system, request.context);

        debug!(
            "Starting Claude Code ({}) with {}",
            self.program.display(),
            request.model
        );
        let mut child = self
            .command(&request.model, request.effort, &system, &WEB_TOOLS)
            .arg("--verbose")
            .args([
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
            ])
            .arg("--include-partial-messages")
            .arg("--mcp-config")
            .arg(mcp)
            .args(["--allowedTools", &format!("mcp__{}", mcp::SERVER_NAME)])
            // The rest, the web, is asked to the user through the MCP server
            .args(["--permission-mode", "default"])
            .args([
                "--permission-prompt-tool",
                &format!("mcp__{}__{APPROVE_TOOL}", mcp::SERVER_NAME),
            ])
            // Without this rule Claude Code opens the pages of some sites without asking
            .arg("--settings")
            .arg(json!({"permissions": {"ask": WEB_TOOLS}}).to_string())
            // Tells the MCP server which conversation its calls come from
            .env(mcp::CONVERSATION_ENV, request.conversation.to_string())
            .spawn()
            .map_err(|e| AiError::Connection(format!("Can't run Claude Code: {e}")))?;

        let stdin = child.stdin.take().expect("Piped stdin");
        let stdout = BufReader::new(child.stdout.take().expect("Piped stdout")).lines();
        let mut stderr = BufReader::new(child.stderr.take().expect("Piped stderr")).lines();
        tokio::spawn(async move {
            while let Ok(Some(line)) = stderr.next_line().await {
                warn!("Claude Code: {line}");
            }
        });
        Ok(Session {
            _child: child,
            stdin,
            stdout,
            config: (request.model.clone(), request.effort, system),
            seen: 0,
        })
    }
}

impl LlmProvider for ClaudeCodeProvider {
    fn id(&self) -> ProviderId {
        ProviderId::ClaudeCode
    }

    fn stream_turn<'a>(
        &'a self,
        request: &'a ChatRequest,
        sink: &'a (dyn Fn(StreamEvent) + Sync),
    ) -> TurnFuture<'a> {
        Box::pin(async move {
            let mut slot = SessionSlot::new(self.session.clone().lock_owned().await);
            let config = (
                request.model.clone(),
                request.effort,
                format!("{}\n\n{}", request.system, request.context),
            );
            let previous = request.messages.len().saturating_sub(1);
            // The process goes on with the conversation if it has seen just the messages before
            // the question, with the same settings; else another one starts.
            let reuse = slot
                .session()
                .is_some_and(|s| s.config == config && s.seen == previous);
            let prompt = if reuse {
                question(request)
            } else {
                slot.set(self.spawn(request)?);
                with_history(request)
            };

            let session = slot.session().expect("Session just set");
            let line = json!({"type": "user", "message": {"role": "user", "content": prompt}});
            write_line(&mut session.stdin, &line).await?;
            let turn = read_turn(&mut session.stdout, sink).await?;
            session.seen = request.messages.len() + 1;
            slot.finish();
            Ok(turn)
        })
    }

    fn answer_once<'a>(&'a self, model: &'a str, system: &'a str, text: &'a str) -> TextFuture<'a> {
        Box::pin(async move {
            let mut child = self
                .command(model, Effort::Low, system, &[])
                .args(["--output-format", "json"])
                .spawn()
                .map_err(|e| AiError::Connection(format!("Can't run Claude Code: {e}")))?;
            let mut stdin = child.stdin.take().expect("Piped stdin");
            stdin
                .write_all(text.as_bytes())
                .await
                .map_err(|e| AiError::Connection(format!("Claude Code closed: {e}")))?;
            // Closed, so it answers
            drop(stdin);
            // The answer is a line. The process takes a while to end after it: it's killed instead,
            // when dropped
            let mut stdout = BufReader::new(child.stdout.take().expect("Piped stdout")).lines();
            let line = stdout
                .next_line()
                .await
                .map_err(|e| AiError::Connection(format!("Can't read Claude Code: {e}")))?;
            let Some(message) = line.and_then(|line| serde_json::from_str(&line).ok()) else {
                let mut error = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = stderr.read_to_string(&mut error).await;
                }
                return Err(AiError::Other(format!("Claude Code: {}", error.trim())));
            };
            let turn = result(&message, String::new())?;
            Ok(turn
                .parts
                .into_iter()
                .map(|Part::Text(text)| text)
                .collect())
        })
    }
}

/// The session while a question is answered: if the answer doesn't finish, as when it's
/// cancelled, the process is left mid-answer, so it's killed.
struct SessionSlot {
    guard: OwnedMutexGuard<Option<Session>>,
    finished: bool,
}

impl SessionSlot {
    fn new(guard: OwnedMutexGuard<Option<Session>>) -> Self {
        Self {
            guard,
            finished: false,
        }
    }

    fn session(&mut self) -> Option<&mut Session> {
        self.guard.as_mut()
    }

    fn set(&mut self, session: Session) {
        *self.guard = Some(session);
    }

    fn finish(&mut self) {
        self.finished = true;
    }
}

impl Drop for SessionSlot {
    fn drop(&mut self) {
        if !self.finished {
            *self.guard = None;
        }
    }
}

/// Text of the last message of `request`, the question.
fn question(request: &ChatRequest) -> String {
    request.messages.last().map(text).unwrap_or_default()
}

/// The question, after the messages before it, for a process that hasn't seen them.
fn with_history(request: &ChatRequest) -> String {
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

fn text(message: &crate::ai::types::Message) -> String {
    message
        .parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => text.as_str(),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

async fn write_line(stdin: &mut ChildStdin, value: &Value) -> Result<(), AiError> {
    let mut line = value.to_string();
    line.push('\n');
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|e| AiError::Connection(format!("Claude Code closed: {e}")))?;
    stdin
        .flush()
        .await
        .map_err(|e| AiError::Connection(format!("Claude Code closed: {e}")))
}

/// Reads the output of the process until the answer ends, passing `sink` its text as it arrives.
/// The answer is the text after the last tool call: the text before a call is left out.
async fn read_turn(
    stdout: &mut Lines<BufReader<ChildStdout>>,
    sink: &(dyn Fn(StreamEvent) + Sync),
) -> Result<Turn, AiError> {
    let mut text = String::new();
    loop {
        let line = stdout
            .next_line()
            .await
            .map_err(|e| AiError::Connection(format!("Can't read Claude Code: {e}")))?
            .ok_or_else(|| {
                AiError::Connection("Claude Code stopped, see the log for why".into())
            })?;
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match message["type"].as_str() {
            Some("stream_event") => {
                let event = &message["event"];
                match event["type"].as_str() {
                    // Blocks of text apart, like paragraphs
                    // The text so far only led to the call: the reply is what comes after
                    Some("content_block_start") if event["content_block"]["type"] == "tool_use" => {
                        text.clear();
                        sink(StreamEvent::ToolUse);
                    }
                    Some("content_block_start")
                        if event["content_block"]["type"] == "text" && !text.is_empty() =>
                    {
                        text.push_str("\n\n");
                        sink(StreamEvent::TextDelta("\n\n".into()));
                    }
                    Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
                        if let Some(delta) = event["delta"]["text"].as_str() {
                            text.push_str(delta);
                            sink(StreamEvent::TextDelta(delta.to_string()));
                        }
                    }
                    _ => {}
                }
            }
            Some("result") => return result(&message, text),
            _ => {}
        }
    }
}

/// The turn a `result` message ends, with the `text` read.
fn result(message: &Value, text: String) -> Result<Turn, AiError> {
    if message["is_error"].as_bool().unwrap_or(false) || message["subtype"] != "success" {
        let reason = message["result"]
            .as_str()
            .map(str::to_string)
            .or_else(|| message["errors"].as_array().map(|e| format!("{e:?}")))
            .unwrap_or_else(|| format!("{}", message["subtype"]));
        return Err(AiError::Other(format!("Claude Code: {reason}")));
    }
    let stop = match message["stop_reason"].as_str() {
        Some("end_turn") => StopReason::EndTurn,
        Some("max_tokens") => StopReason::MaxTokens,
        Some("refusal") => StopReason::Refusal,
        _ => StopReason::Other,
    };
    let text = if text.trim().is_empty() {
        message["result"].as_str().unwrap_or_default().to_string()
    } else {
        text
    };
    let parts = if text.trim().is_empty() {
        Vec::new()
    } else {
        vec![Part::Text(text)]
    };
    Ok(Turn { parts, stop })
}

/// Path of the `claude` command: in the `PATH`, or where its installer puts it, as an app opened
/// from the desktop may not have the `PATH` of the shell.
fn program() -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "claude.exe"
    } else {
        "claude"
    };
    let in_path = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    let home = &*constants::HOME_DIR;
    let known = [
        home.join(".local").join("bin"),
        home.join(".claude").join("local"),
    ];
    in_path
        .into_iter()
        .chain(known)
        .map(|dir| dir.join(name))
        .find(|p| is_file(p))
}

fn is_file(path: &Path) -> bool {
    path.metadata().is_ok_and(|m| m.is_file())
}
