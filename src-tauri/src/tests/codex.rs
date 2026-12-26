use std::{
    net::{Ipv4Addr, TcpListener as StdTcpListener},
    sync::Mutex,
};

use hyper::http::request::Parts;
use rmcp::{
    RoleServer, ServerHandler, model::CallToolResult, model::ContentBlock, service::RequestContext,
    tool, tool_handler, tool_router,
};
use serde_json::{Value, json};
use tokio::io::{
    AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf, WriteHalf,
};

use crate::{
    ai::{
        json_rpc::{Incoming, JsonRpc},
        providers::codex::{
            isolated_thread, model_names, run_turn, search_thread, version, without_tools,
        },
        types::{AiError, StopReason, StreamEvent, Turn},
    },
    mcp::{Endpoint, client::ToolClient, serve, server::conversation_id},
};

/// A server with a tool that tells the conversation it's called from, and one that fails.
struct TestServer;

#[tool_router]
impl TestServer {
    #[tool(description = "Tells the conversation")]
    async fn get_profile(&self, context: RequestContext<RoleServer>) -> String {
        let id = conversation_id(context.extensions.get::<Parts>());
        format!("conversation {}", id.unwrap_or_default())
    }

    #[tool(description = "Fails")]
    async fn save_workout(&self) -> CallToolResult {
        CallToolResult::error(vec![ContentBlock::text("declined")])
    }
}

#[tool_handler]
impl ServerHandler for TestServer {}

fn serve_tools() -> Endpoint {
    let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!(
        "http://127.0.0.1:{}/mcp",
        listener.local_addr().unwrap().port()
    );
    tokio::spawn(serve(listener, "secret".into(), || TestServer));
    Endpoint {
        url,
        token: "secret".into(),
    }
}

/// The end of the agent of a connection.
pub(super) struct Agent {
    input: Lines<BufReader<ReadHalf<DuplexStream>>>,
    output: WriteHalf<DuplexStream>,
}

impl Agent {
    pub(super) fn connect() -> (JsonRpc, Self) {
        let (app, agent) = tokio::io::duplex(64 * 1024);
        let (app_read, app_write) = tokio::io::split(app);
        let (read, output) = tokio::io::split(agent);
        let input = BufReader::new(read).lines();
        let rpc = JsonRpc::new(app_write, BufReader::new(app_read), "Codex");
        (rpc, Self { input, output })
    }

    pub(super) async fn receive(&mut self) -> Value {
        serde_json::from_str(&self.input.next_line().await.unwrap().unwrap()).unwrap()
    }

    pub(super) async fn send(&mut self, message: Value) {
        let line = format!("{message}\n");
        self.output.write_all(line.as_bytes()).await.unwrap();
    }
}

fn started(phase: Value) -> Value {
    json!({ "method": "item/started", "params": { "item": { "type": "agentMessage", "phase": phase } } })
}

fn delta(text: &str) -> Value {
    json!({ "method": "item/agentMessage/delta", "params": { "delta": text } })
}

fn completed(turn: Value) -> Value {
    json!({ "method": "turn/completed", "params": { "turn": turn } })
}

/// The turn Codex answers with `messages`, and what the panel is told meanwhile, a tool use as `|`.
async fn answered(messages: Vec<Value>) -> (Result<Turn, AiError>, String) {
    let (mut rpc, mut agent) = Agent::connect();
    let told = Mutex::new(String::new());
    let sink = |event| {
        told.lock().unwrap().push_str(&match event {
            StreamEvent::TextDelta(text) => text,
            StreamEvent::ToolUse => "|".into(),
        });
    };
    let agent = async {
        let start = agent.receive().await;
        assert_eq!(start["method"], "turn/start");
        agent.send(json!({ "id": start["id"], "result": {} })).await;
        for message in messages {
            agent.send(message).await;
        }
    };
    let (turn, ()) = tokio::join!(run_turn(&mut rpc, json!({}), None, &sink), agent);
    (turn, told.into_inner().unwrap())
}

#[test]
fn tells_the_messages_apart() {
    assert_eq!(
        Incoming::parse(r#"{"method":"a","params":{"b":1}}"#),
        Some(Incoming::Notification {
            method: "a".into(),
            params: json!({ "b": 1 })
        })
    );
    assert_eq!(
        Incoming::parse(r#"{"id":0,"method":"a"}"#),
        Some(Incoming::Request {
            id: json!(0),
            method: "a".into(),
            params: Value::Null
        })
    );
    assert_eq!(
        Incoming::parse(r#"{"id":1,"error":{"code":1,"message":"no"}}"#),
        Some(Incoming::Response {
            id: json!(1),
            result: Err("no".into())
        })
    );
    assert_eq!(Incoming::parse("Welcome"), None);
}

#[tokio::test]
async fn reads_a_reply() {
    let (turn, told) = answered(vec![
        started(Value::Null),
        delta("Hola "),
        delta("mundo"),
        started(Value::Null),
        delta("Fin"),
        completed(json!({ "status": "completed" })),
    ])
    .await;
    let turn = turn.unwrap();
    assert_eq!(turn.stop, StopReason::EndTurn);
    assert_eq!(turn.text(), "Hola mundo\n\nFin");
    assert_eq!(told, "Hola mundo\n\nFin");
}

#[tokio::test]
async fn leaves_the_comments_before_the_reply_out() {
    let (turn, told) = answered(vec![
        started(json!("commentary")),
        delta("Voy a mirarlo"),
        started(json!("final_answer")),
        delta("Fin"),
        completed(json!({ "status": "completed" })),
    ])
    .await;
    assert_eq!(turn.unwrap().text(), "Fin");
    assert_eq!(told, "Voy a mirarlo|Fin");
}

#[tokio::test]
async fn tells_why_a_turn_fails() {
    let failed = |info: Value| {
        completed(json!({
            "status": "failed",
            "error": { "message": "no quota", "codexErrorInfo": info },
        }))
    };
    let (turn, _) = answered(vec![failed(json!("usageLimitExceeded"))]).await;
    assert_eq!(turn.unwrap_err().to_string(), "Codex: no quota");
    for info in [
        json!("unauthorized"),
        json!({ "httpConnectionFailed": { "httpStatusCode": 401 } }),
    ] {
        let (turn, _) = answered(vec![failed(info)]).await;
        assert!(matches!(turn, Err(AiError::SignedOut("Codex"))));
    }
}

#[tokio::test]
async fn fails_if_codex_stops() {
    let (mut rpc, agent) = Agent::connect();
    drop(agent);
    let turn = run_turn(&mut rpc, json!({}), None, &|_| {}).await;
    assert!(matches!(turn, Err(AiError::Connection(_))));
}

#[tokio::test]
async fn runs_the_tools_and_declines_the_rest() {
    let endpoint = serve_tools();
    let tools = ToolClient::connect(&endpoint, 7).await.unwrap();
    let mut names: Vec<String> = tools
        .tools()
        .await
        .unwrap()
        .iter()
        .map(|t| t.name.to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["get_profile", "save_workout"]);

    let (mut rpc, mut agent) = Agent::connect();
    let agent = async {
        agent.receive().await;
        agent.send(started(Value::Null)).await;
        agent.send(delta("Voy a mirarlo")).await;
        for (id, tool, success, text) in [
            (0, "get_profile", true, "conversation 7"),
            (1, "save_workout", false, "declined"),
        ] {
            let params = json!({ "tool": tool, "arguments": {} });
            agent
                .send(json!({ "id": id, "method": "item/tool/call", "params": params }))
                .await;
            assert_eq!(
                agent.receive().await["result"],
                json!({ "success": success, "contentItems": [{ "type": "inputText", "text": text }] })
            );
        }
        let method = "item/commandExecution/requestApproval";
        agent.send(json!({ "id": 2, "method": method })).await;
        let answer = agent.receive().await;
        assert!(answer.get("result").is_none());
        assert_eq!(answer["error"]["code"], -32601);
        agent.send(delta("Fin")).await;
        agent
            .send(completed(json!({ "status": "completed" })))
            .await;
    };
    let (turn, ()) = tokio::join!(run_turn(&mut rpc, json!({}), Some(&tools), &|_| {}), agent);
    assert_eq!(turn.unwrap().text(), "Fin");
}

#[tokio::test]
async fn the_tools_need_the_token() {
    let mut endpoint = serve_tools();
    endpoint.token = "wrong".into();
    assert!(ToolClient::connect(&endpoint, 7).await.is_err());
}

#[test]
fn reads_the_version() {
    assert_eq!(version("strength-coach/0.180.0 (Linux) x"), Some((0, 180)));
    assert_eq!(version("strength-coach/1.2.0-alpha.1"), Some((1, 2)));
    assert_eq!(version("strength-coach"), None);
}

#[test]
fn lists_the_default_model_first() {
    let list =
        json!({ "data": [{ "id": "a", "isDefault": false }, { "id": "b", "isDefault": true }] });
    assert_eq!(model_names(&list), ["b", "a"]);
    assert!(model_names(&json!({})).is_empty());
}

#[test]
fn threads_are_isolated() {
    let thread = isolated_thread("", "Coach", vec![json!({ "name": "get_profile" })]);
    assert_eq!(thread["isolatedDynamicTools"], true);
    assert_eq!(thread["ephemeral"], true);
    assert_eq!(thread["developerInstructions"], "");
    assert_eq!(thread["model"], Value::Null);
    assert_eq!(thread["sandbox"], "read-only");
    assert_eq!(thread["config"]["web_search"], "disabled");

    let config = json!({ "mcp_servers": { "garmin": { "url": "http://localhost" } } });
    let search = search_thread("a", &config);
    assert_eq!(search["config"]["web_search"], "live");
    assert_eq!(
        search["config"]["mcp_servers"],
        json!({ "garmin": { "enabled": false } })
    );
    assert!(search.get("dynamicTools").is_none());
}

#[test]
fn takes_the_tools_out_of_the_models() {
    let models = br#"{"models":[{"slug":"a","apply_patch_tool_type":"freeform","shell_type":"unified_exec"}]}"#;
    let model = &without_tools(models).unwrap()["models"][0];
    assert_eq!(model["slug"], "a");
    assert_eq!(model["apply_patch_tool_type"], Value::Null);
    assert_eq!(model["shell_type"], "disabled");
    // Without a catalog nothing would take them out
    assert_eq!(without_tools(b"{}"), None);
    assert_eq!(without_tools(b"error"), None);
}
