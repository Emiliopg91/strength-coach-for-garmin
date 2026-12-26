//! The models of GitHub Copilot through its CLI, the `copilot` command installed on the computer,
//! with the sign-in of that command.
//!
//! A conversation is a session of a `copilot --acp` process (Agent Client Protocol) kept open
//! between questions, which connects to the MCP server of the app and gets no other tool.
//!
//! Copilot saves its sessions, and applies the setup of the user (instructions, MCP servers, hooks).
//! So each process gets a [`Home`] of its own instead of `~/.copilot`, removed with it.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use serde_json::{Value, json};
use tauri_plugin_log::log::{debug, warn};
use tokio::{process::Command, sync::Mutex, time::timeout};

use crate::{
    ai::{
        LlmProvider, ModelsFuture, SEARCH_INSTRUCTIONS, TextFuture, TurnFuture,
        json_rpc::{Incoming, JsonRpc},
        process::{Reply, SessionSlot, find_program, question, with_history},
        types::{AiError, ChatRequest, Effort, ProviderId, StopReason, StreamEvent, Turn},
    },
    mcp::{self, server::CoachServer, tools::web::APPROVE_TOOL},
    utils::constants,
};

const NAME: &str = "GitHub Copilot";

/// Name of the agent whose instructions are those of the app.
const AGENT: &str = "coach";

/// Before the instructions of the app: those of Copilot, about writing code, can't be taken out.
const NOT_CODING: &str = "This is not a coding session: there is no code, repository, files or \
    task to complete, whatever was said before. You are only what follows, and you never mention \
    being anything else.";

/// How long Copilot is waited for to start a session.
const START_TIMEOUT: Duration = Duration::from_secs(30);

/// Longest a tool can take, in milliseconds: some wait for the user to confirm a change.
const TOOL_TIMEOUT: u32 = 60 * 60 * 1000;

/// What a process is for, which decides its tools.
enum Use {
    /// Answering in a conversation, with the tools of the app
    Conversation(u32),
    /// Searching the web, with nothing of the user
    Search,
    /// Anything that needs no tools
    Plain,
}

pub struct CopilotProvider {
    program: PathBuf,
    session: Arc<Mutex<Option<Session>>>,
}

/// An open session.
struct Session {
    // Before the home, so the process ends first
    rpc: JsonRpc,
    _home: Home,
    id: String,
    /// What the session lets choose, with its models
    options: Value,
    /// Model and effort last chosen
    chosen: Option<(String, Effort)>,
    /// Instructions, fixed for the life of the process
    system: String,
    /// Messages of the conversation the session has seen
    seen: usize,
}

impl CopilotProvider {
    /// The provider, `None` if Copilot CLI is not installed.
    pub fn find() -> Option<Self> {
        let home = &*constants::HOME_DIR;
        let known = [
            home.join(".local").join("bin"),
            home.join(".npm-global").join("bin"),
        ];
        find_program("copilot", &known).map(|program| Self {
            program,
            session: Arc::default(),
        })
    }

    /// Starts a process for `purpose` with the instructions `system`, and a session in it.
    async fn open(&self, purpose: Use, system: String) -> Result<Session, AiError> {
        debug!("Starting Copilot ({})", self.program.display());
        let conversation = match purpose {
            Use::Conversation(id) => Some(id),
            _ => None,
        };
        let home = Home::create(&system, conversation)
            .map_err(|e| AiError::Other(format!("Can't prepare {NAME}: {e}")))?;
        let work = home.0.join("work");
        let mut command = Command::new(&self.program);
        command
            .arg("--acp")
            .args(["--agent", AGENT])
            .args([
                "--no-custom-instructions",
                "--no-ask-user",
                "--no-auto-update",
                "--disallow-temp-dir",
                // It uploads the conversations to the GitHub account otherwise
                "--sync-session=off",
            ])
            .args(tool_args(&purpose))
            .env("COPILOT_HOME", &home.0)
            .env("COPILOT_PLUGIN_DIR_ONLY", "true")
            .env_remove("COPILOT_ALLOW_ALL")
            .env_remove("COPILOT_CUSTOM_INSTRUCTIONS_DIRS")
            .env_remove("COPILOT_SKILLS_DIRS")
            .current_dir(&work);
        let mut rpc = JsonRpc::start(command, NAME)?;
        let start = async {
            let client = json!({ "protocolVersion": 1, "clientCapabilities": {} });
            rpc.request("initialize", client).await?;
            rpc.request("session/new", json!({ "cwd": work, "mcpServers": [] }))
                .await
        };
        let started = timeout(START_TIMEOUT, start)
            .await
            .map_err(|_| AiError::Connection(format!("{NAME} took too long to start")))?
            .map_err(signed_out)?;
        let id = started["sessionId"]
            .as_str()
            .ok_or_else(|| AiError::Other(format!("{NAME} didn't start the conversation")))?
            .to_string();
        Ok(Session {
            rpc,
            _home: home,
            id,
            options: started,
            chosen: None,
            system,
            seen: 0,
        })
    }

    /// Asks `text` to a process apart from any conversation.
    async fn ask_once(
        &self,
        purpose: Use,
        model: &str,
        system: &str,
        text: &str,
    ) -> Result<String, AiError> {
        let mut session = self.open(purpose, system.to_string()).await?;
        session.choose(model, Effort::Low).await?;
        let turn = run_prompt(&mut session.rpc, &session.id, text, &|_| {}).await?;
        Ok(turn.text())
    }
}

impl Session {
    /// Chooses the model and effort of the next questions, those the session offers.
    async fn choose(&mut self, model: &str, effort: Effort) -> Result<(), AiError> {
        if self
            .chosen
            .as_ref()
            .is_some_and(|c| c.0 == model && c.1 == effort)
        {
            return Ok(());
        }
        let level = match effort {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        };
        // The model first: each one has its efforts, if any
        for (option, value) in [("model", model), ("reasoning_effort", level)] {
            if !offers(&self.options, option, value) {
                continue;
            }
            let params = json!({ "sessionId": self.id, "configId": option, "value": value });
            self.options = self
                .rpc
                .request("session/set_config_option", params)
                .await?;
        }
        self.chosen = Some((model.to_string(), effort));
        Ok(())
    }
}

impl LlmProvider for CopilotProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Copilot
    }

    fn models(&self) -> ModelsFuture<'_> {
        Box::pin(async move {
            let session = self.open(Use::Plain, String::new()).await?;
            Ok(model_names(&session.options))
        })
    }

    fn stream_turn<'a>(
        &'a self,
        request: &'a ChatRequest,
        sink: &'a (dyn Fn(StreamEvent) + Sync),
    ) -> TurnFuture<'a> {
        Box::pin(async move {
            let mut slot = SessionSlot::new(self.session.clone().lock_owned().await);
            let system = format!("{}\n\n{}", request.system, request.context);
            let previous = request.messages.len().saturating_sub(1);
            // The session goes on if it has seen just the messages before the question, with the
            // same instructions; else another one starts.
            let reuse = slot
                .session()
                .is_some_and(|s| s.system == system && s.seen == previous);
            let prompt = if reuse {
                question(request)
            } else {
                let purpose = Use::Conversation(request.conversation);
                slot.set(self.open(purpose, system).await?);
                with_history(request)
            };

            let session = slot.session().expect("Session just set");
            session.choose(&request.model, request.effort).await?;
            let turn = run_prompt(&mut session.rpc, &session.id, &prompt, sink).await?;
            session.seen = request.messages.len() + 1;
            slot.finish();
            Ok(turn)
        })
    }

    fn answer_once<'a>(&'a self, model: &'a str, system: &'a str, text: &'a str) -> TextFuture<'a> {
        Box::pin(self.ask_once(Use::Plain, model, system, text))
    }

    /// Searches with a process apart, which has the web but neither the conversation nor the tools
    /// of the app, so a page can't reach the data.
    fn search_web<'a>(&'a self, model: &'a str, query: &'a str) -> TextFuture<'a> {
        Box::pin(self.ask_once(Use::Search, model, SEARCH_INSTRUCTIONS, query))
    }
}

/// Tells apart that the user isn't signed in.
fn signed_out(error: AiError) -> AiError {
    match error {
        AiError::Other(e) if e.contains("Authentication required") => AiError::SignedOut(NAME),
        error => error,
    }
}

/// The arguments that leave a process just the tools of its `purpose`, allowed without asking.
fn tool_args(purpose: &Use) -> Vec<String> {
    let args: &[&str] = match purpose {
        Use::Conversation(_) => {
            let tools = CoachServer::tools()
                .list_all()
                .iter()
                // Only Claude Code asks for permission through it
                .filter(|tool| tool.name != APPROVE_TOOL)
                .map(|tool| format!("{}-{}", mcp::SERVER_NAME, tool.name))
                .collect::<Vec<_>>()
                .join(",");
            return [
                "--disable-builtin-mcps",
                "--available-tools",
                &tools,
                "--allow-tool",
                mcp::SERVER_NAME,
            ]
            .map(str::to_string)
            .to_vec();
        }
        Use::Search => &[
            "--available-tools",
            "web_fetch,github-mcp-server-web_search",
            "--allow-tool",
            "github-mcp-server(web_search)",
            "--allow-all-urls",
            // Not what this computer serves
            "--deny-url",
            "localhost",
            "--deny-url",
            "127.0.0.1",
        ],
        // A name no tool has, so none is offered
        Use::Plain => &["--disable-builtin-mcps", "--available-tools", "none"],
    };
    args.iter().map(|arg| arg.to_string()).collect()
}

/// Whether the session with `options` lets choose `value` for `option`.
pub(crate) fn offers(options: &Value, option: &str, value: &str) -> bool {
    options["configOptions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["id"] == option)
        .filter_map(|o| o["options"].as_array())
        .flatten()
        .any(|o| o["value"] == value)
}

/// Names of the models the session with `options` offers, the default one first: Copilot starts with
/// the one that picks another for each question.
pub(crate) fn model_names(options: &Value) -> Vec<String> {
    options["models"]["availableModels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|model| model["modelId"].as_str().map(str::to_string))
        .collect()
}

/// Asks `text` in `session` until the reply ends, passing `sink` its text as it arrives. Copilot runs
/// the tools; whatever it asks for is declined.
pub(crate) async fn run_prompt(
    rpc: &mut JsonRpc,
    session: &str,
    text: &str,
    sink: &(dyn Fn(StreamEvent) + Sync),
) -> Result<Turn, AiError> {
    // A slash would make it a command of Copilot
    let text = if text.trim_start().starts_with('/') {
        format!("The user says:\n\n{text}")
    } else {
        text.to_string()
    };
    let prompt = json!([{ "type": "text", "text": text }]);
    let params = json!({ "sessionId": session, "prompt": prompt });
    let asked = rpc.send("session/prompt", params).await?;
    let mut reply = Reply::default();
    // Message the last text belongs to
    let mut message = Value::Null;
    let mut failure = None;
    loop {
        match rpc.next().await? {
            Incoming::Notification { params, .. } => {
                let update = &params["update"];
                match update["sessionUpdate"].as_str() {
                    Some("tool_call") => reply.preamble(sink),
                    Some("agent_message_chunk") => {
                        let text = update["content"]["text"].as_str().unwrap_or_default();
                        let id = &update["messageId"];
                        if id.is_null() {
                            // Not of the model: a notice of Copilot, or why it failed
                            debug!("{NAME}: {text}");
                            if let Some(error) = text.strip_prefix("Error: ") {
                                failure = Some(error.to_string());
                            }
                            continue;
                        }
                        if *id != message && !reply.is_empty() {
                            reply.push("\n\n", sink);
                        }
                        message = id.clone();
                        reply.push(text, sink);
                    }
                    _ => {}
                }
            }
            Incoming::Request { id, method, .. } => rpc.decline(id, &method).await?,
            Incoming::Response { id, result } if id == asked => {
                let result =
                    result.map_err(|e| signed_out(AiError::Other(format!("{NAME}: {e}"))))?;
                if let Some(error) = failure.filter(|_| reply.is_empty()) {
                    return Err(AiError::Other(format!("{NAME}: {error}")));
                }
                return Ok(reply.turn(match result["stopReason"].as_str() {
                    Some("end_turn") => StopReason::EndTurn,
                    Some("max_tokens") => StopReason::MaxTokens,
                    Some("refusal") => StopReason::Refusal,
                    _ => StopReason::Other,
                }));
            }
            Incoming::Response { .. } => {}
        }
    }
}

/// Folder a process keeps its files in, instead of `~/.copilot`: it only has the account of the user
/// and what the app sets. Removed when dropped.
struct Home(PathBuf);

impl Home {
    /// A home with the instructions `system`, and the MCP server of the app for `conversation`.
    fn create(system: &str, conversation: Option<u32>) -> std::io::Result<Self> {
        let path = homes().join(format!("{:016x}", rand::random::<u64>()));
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        // It has the token of the server, and may have that of the user
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&path)?;
        let home = Self(path);
        let path = &home.0;

        std::fs::create_dir(path.join("work"))?;
        std::fs::create_dir(path.join("agents"))?;
        std::fs::write(
            path.join("agents").join(format!("{AGENT}.agent.md")),
            format!(
                "---\nname: {AGENT}\ndescription: {AGENT}\ninclude-custom-instructions: false\n\
                 ---\n{NOT_CODING}\n\n{system}\n"
            ),
        )?;
        let settings = json!({
            "remoteExport": false,
            "memory": false,
            "disableAllHooks": true,
            "customAgents": { "defaultLocalOnly": true },
        });
        std::fs::write(path.join("settings.json"), settings.to_string())?;
        // Without it the user may still be signed in through the environment
        if let Ok(config) = std::fs::read_to_string(user_home().join("config.json")) {
            let account = account(&config).ok_or(std::io::ErrorKind::InvalidData)?;
            std::fs::write(path.join("config.json"), account.to_string())?;
        }
        if let Some(conversation) = conversation {
            let endpoint = mcp::endpoint().ok_or(std::io::ErrorKind::NotConnected)?;
            let config = json!({ "mcpServers": { mcp::SERVER_NAME: {
                "type": "http",
                "url": endpoint.url,
                "headers": {
                    "Authorization": format!("Bearer {}", endpoint.token),
                    mcp::CONVERSATION_HEADER: conversation.to_string(),
                },
                "tools": ["*"],
                "timeout": TOOL_TIMEOUT,
            }}});
            std::fs::write(path.join("mcp-config.json"), config.to_string())?;
        }
        Ok(home)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let path = std::mem::take(&mut self.0);
        // The process may still be writing in it as it ends
        std::thread::spawn(move || {
            for _ in 0..20 {
                remove(&path);
                std::thread::sleep(Duration::from_millis(250));
            }
            if path.exists() {
                warn!("Could not remove {}", path.display());
            }
        });
    }
}

/// Folder with the homes of the processes of this profile.
fn homes() -> PathBuf {
    constants::runtime_dir().join(format!(
        "{}-{}.copilot",
        *constants::APP_NAME,
        *constants::PROFILE_NAME
    ))
}

/// Removes the homes left, with no process using them: as the app starts and ends.
pub(crate) fn remove_homes() {
    remove(&homes());
}

fn remove(path: &Path) {
    if path.exists()
        && let Err(e) = std::fs::remove_dir_all(path)
    {
        debug!("Could not remove {} yet: {e}", path.display());
    }
}

/// Folder where Copilot keeps the files of the user.
fn user_home() -> PathBuf {
    std::env::var_os("COPILOT_HOME")
        .map_or_else(|| constants::HOME_DIR.join(".copilot"), PathBuf::from)
}

/// The `config` of the user, which tells their account, without their plugins and trusted folders.
/// `None` if it can't be read.
pub(crate) fn account(config: &str) -> Option<Value> {
    // It starts with comments
    let json: String = config
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let mut config = serde_json::from_str::<Value>(&json).ok()?;
    let fields = config.as_object_mut()?;
    for field in ["installedPlugins", "marketplaces", "trustedFolders"] {
        fields.remove(field);
    }
    Some(config)
}
