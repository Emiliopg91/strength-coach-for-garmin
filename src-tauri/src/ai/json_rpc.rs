//! JSON-RPC over the standard input and output of a command, a message per line, as the agents that
//! are kept open speak it. Whatever the agent asks for is declined unless its provider answers it.

use std::process::Stdio;

use serde_json::{Value, json};
use tauri_plugin_log::log::warn;
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader, Lines},
    process::{Child, Command},
};

use crate::ai::types::AiError;

/// Error code of JSON-RPC for a method that isn't available.
const METHOD_NOT_FOUND: i32 = -32601;

/// A message of the agent.
#[derive(Debug, PartialEq)]
pub(crate) enum Incoming {
    Notification {
        method: String,
        params: Value,
    },
    /// It waits for an answer
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    /// The answer to a request, the error as text
    Response {
        id: Value,
        result: Result<Value, String>,
    },
}

impl Incoming {
    /// The message in `line`, `None` if it isn't one.
    pub(crate) fn parse(line: &str) -> Option<Self> {
        let mut message = serde_json::from_str::<Value>(line).ok()?;
        let id = message.get_mut("id").map(Value::take);
        if let Some(method) = message["method"].as_str().map(str::to_string) {
            let params = message["params"].take();
            return Some(match id {
                Some(id) => Self::Request { id, method, params },
                None => Self::Notification { method, params },
            });
        }
        let result = match message.get_mut("error").map(Value::take) {
            Some(error) => Err(error["message"]
                .as_str()
                .map_or_else(|| error.to_string(), str::to_string)),
            None => Ok(message["result"].take()),
        };
        Some(Self::Response { id: id?, result })
    }
}

/// The connection to an agent, whose process ends when dropped.
pub(crate) struct JsonRpc {
    /// Name of the agent, for the errors
    name: &'static str,
    input: Box<dyn AsyncWrite + Send + Unpin>,
    output: Lines<Box<dyn AsyncBufRead + Send + Unpin>>,
    last_id: u64,
    /// Killed when dropped
    _child: Option<Child>,
}

impl JsonRpc {
    /// Runs `command`, the one of the agent `name`.
    pub(crate) fn start(mut command: Command, name: &'static str) -> Result<Self, AiError> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| AiError::Connection(format!("Can't run {name}: {e}")))?;
        let input = child.stdin.take().expect("Piped stdin");
        let output = BufReader::new(child.stdout.take().expect("Piped stdout"));
        let mut errors = BufReader::new(child.stderr.take().expect("Piped stderr")).lines();
        tokio::spawn(async move {
            while let Ok(Some(line)) = errors.next_line().await {
                warn!("{name}: {line}");
            }
        });
        let mut rpc = Self::new(input, output, name);
        rpc._child = Some(child);
        Ok(rpc)
    }

    /// The connection to an agent that reads `input` and writes `output`.
    pub(crate) fn new(
        input: impl AsyncWrite + Send + Unpin + 'static,
        output: impl AsyncBufRead + Send + Unpin + 'static,
        name: &'static str,
    ) -> Self {
        let output: Box<dyn AsyncBufRead + Send + Unpin> = Box::new(output);
        Self {
            name,
            input: Box::new(input),
            output: output.lines(),
            last_id: 0,
            _child: None,
        }
    }

    /// Sends a request without waiting for its answer, returning its id.
    pub(crate) async fn send(&mut self, method: &str, params: Value) -> Result<u64, AiError> {
        self.last_id += 1;
        let id = self.last_id;
        self.write(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
            .await?;
        Ok(id)
    }

    /// The answer to a request, declining what the agent asks for meanwhile.
    pub(crate) async fn request(&mut self, method: &str, params: Value) -> Result<Value, AiError> {
        let sent = self.send(method, params).await?;
        loop {
            match self.next().await? {
                Incoming::Response { id, result } if id == sent => {
                    return result.map_err(|e| AiError::Other(format!("{}: {e}", self.name)));
                }
                Incoming::Request { id, method, .. } => self.decline(id, &method).await?,
                _ => {}
            }
        }
    }

    pub(crate) async fn notify(&mut self, method: &str) -> Result<(), AiError> {
        self.write(json!({ "jsonrpc": "2.0", "method": method }))
            .await
    }

    /// Answers the request `id` of the agent with `result`.
    pub(crate) async fn respond(&mut self, id: Value, result: Value) -> Result<(), AiError> {
        self.write(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
            .await
    }

    /// Answers the request `id` of the agent, for `method`, that it can't have it.
    pub(crate) async fn decline(&mut self, id: Value, method: &str) -> Result<(), AiError> {
        warn!("{} asked for {method}: declined", self.name);
        let error = json!({ "code": METHOD_NOT_FOUND, "message": "Not available here" });
        self.write(json!({ "jsonrpc": "2.0", "id": id, "error": error }))
            .await
    }

    /// The next message of the agent.
    pub(crate) async fn next(&mut self) -> Result<Incoming, AiError> {
        let name = self.name;
        loop {
            let line = self
                .output
                .next_line()
                .await
                .map_err(|e| AiError::Connection(format!("Can't read {name}: {e}")))?
                .ok_or_else(|| {
                    AiError::Connection(format!("{name} stopped, see the log for why"))
                })?;
            if let Some(message) = Incoming::parse(&line) {
                return Ok(message);
            }
        }
    }

    async fn write(&mut self, message: Value) -> Result<(), AiError> {
        let closed = |e| AiError::Connection(format!("{} closed: {e}", self.name));
        self.input
            .write_all(format!("{message}\n").as_bytes())
            .await
            .map_err(closed)?;
        self.input.flush().await.map_err(closed)
    }
}
