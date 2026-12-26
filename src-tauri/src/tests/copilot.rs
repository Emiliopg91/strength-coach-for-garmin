use std::sync::Mutex;

use serde_json::{Value, json};

use crate::{
    ai::{
        providers::copilot::{account, model_names, offers, run_prompt},
        types::{AiError, StopReason, StreamEvent, Turn},
    },
    tests::codex::Agent,
};

fn update(update: Value) -> Value {
    json!({ "method": "session/update", "params": { "sessionId": "s", "update": update } })
}

fn chunk(message: Option<&str>, text: &str) -> Value {
    let mut chunk = json!({
        "sessionUpdate": "agent_message_chunk",
        "content": { "type": "text", "text": text },
    });
    if let Some(id) = message {
        chunk["messageId"] = json!(id);
    }
    update(chunk)
}

/// The turn Copilot answers `question` with, sending `messages` before it ends for `stop`; what the
/// panel is told meanwhile, a tool use as `|`; and the prompt Copilot gets.
async fn answered(
    question: &str,
    messages: Vec<Value>,
    stop: &str,
) -> (Result<Turn, AiError>, String, String) {
    let (mut rpc, mut agent) = Agent::connect();
    let told = Mutex::new(String::new());
    let sink = |event| {
        told.lock().unwrap().push_str(&match event {
            StreamEvent::TextDelta(text) => text,
            StreamEvent::ToolUse => "|".into(),
        });
    };
    let agent = async {
        let asked = agent.receive().await;
        assert_eq!(asked["method"], "session/prompt");
        for message in messages {
            let asks = message.get("id").is_some();
            agent.send(message).await;
            if asks {
                assert_eq!(agent.receive().await["error"]["code"], -32601);
            }
        }
        let result = json!({ "stopReason": stop });
        agent
            .send(json!({ "jsonrpc": "2.0", "id": asked["id"], "result": result }))
            .await;
        asked["params"]["prompt"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (turn, prompt) = tokio::join!(run_prompt(&mut rpc, "s", question, &sink), agent);
    (turn, told.into_inner().unwrap(), prompt)
}

#[tokio::test]
async fn reads_a_reply() {
    let messages = vec![
        chunk(None, "Info: Unknown tool name"),
        chunk(Some("a"), "Voy a mirarlo"),
        update(json!({ "sessionUpdate": "tool_call", "toolCallId": "c" })),
        json!({ "id": 0, "method": "session/request_permission", "params": {} }),
        chunk(Some("b"), "Hola "),
        chunk(Some("b"), "mundo"),
        chunk(Some("c"), "Fin"),
    ];
    let (turn, told, prompt) = answered("hola", messages, "end_turn").await;
    let turn = turn.unwrap();
    assert_eq!(turn.stop, StopReason::EndTurn);
    assert_eq!(turn.text(), "Hola mundo\n\nFin");
    assert_eq!(told, "Voy a mirarlo|Hola mundo\n\nFin");
    assert_eq!(prompt, "hola");
}

#[tokio::test]
async fn tells_why_a_turn_fails() {
    let error = vec![chunk(None, "Error: no quota")];
    let (turn, told, _) = answered("hola", error, "end_turn").await;
    assert_eq!(turn.unwrap_err().to_string(), "GitHub Copilot: no quota");
    assert_eq!(told, "");

    let (turn, ..) = answered("hola", Vec::new(), "refusal").await;
    assert_eq!(turn.unwrap().stop, StopReason::Refusal);
}

#[tokio::test]
async fn a_question_is_never_a_command() {
    let (_, _, prompt) = answered("/allow-all on", Vec::new(), "end_turn").await;
    assert_eq!(prompt, "The user says:\n\n/allow-all on");
}

#[test]
fn reads_what_a_session_offers() {
    let session = json!({
        "models": { "availableModels": [{ "modelId": "auto" }, { "modelId": "a" }] },
        "configOptions": [
            { "id": "model", "options": [{ "value": "auto" }, { "value": "a" }] },
            { "id": "reasoning_effort", "options": [{ "value": "low" }] },
        ],
    });
    assert_eq!(model_names(&session), ["auto", "a"]);
    assert!(offers(&session, "model", "a"));
    assert!(offers(&session, "reasoning_effort", "low"));
    assert!(!offers(&session, "reasoning_effort", "high"));
    assert!(!offers(&session, "model", ""));
    assert!(model_names(&json!({})).is_empty());
}

#[test]
fn keeps_just_the_account_of_the_user() {
    let config = "// Managed automatically\n{\n  \"loggedInUsers\": [1],\n  \
                  \"trustedFolders\": [\"/\"],\n  \"installedPlugins\": []\n}\n";
    assert_eq!(account(config), Some(json!({ "loggedInUsers": [1] })));
    assert_eq!(account("{"), None);
}
