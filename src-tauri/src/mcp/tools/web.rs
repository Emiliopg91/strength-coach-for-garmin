//! Access of the assistant to the web. Claude Code has the tools to search it and open pages, and
//! asks this server, through [`APPROVE_TOOL`], for permission each time it uses one. The user is
//! asked once per question, and their answer covers every access until the reply.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::{Value, json as value};

use crate::{
    mcp::{
        server::{CoachServer, json},
        status::shorten,
    },
    utils::translations::{Languages, translate, translate_and_replace},
};

/// The tool Claude Code asks for permission, which it doesn't offer to the model.
pub(crate) const APPROVE_TOOL: &str = "approve_web_access";

/// The tools of Claude Code that go out to the web.
pub(crate) const WEB_TOOLS: [&str; 2] = ["WebSearch", "WebFetch"];

/// What Claude Code asks permission for.
#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ApproveParams {
    /// The tool to use
    tool_name: String,
    /// The arguments of the tool
    input: serde_json::Map<String, Value>,
}

#[tool_router(router = web_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Asks the user for permission to go out to the web. Called by Claude Code itself."
    )]
    async fn approve_web_access(
        &self,
        Parameters(params): Parameters<ApproveParams>,
    ) -> Result<CallToolResult, McpError> {
        if !WEB_TOOLS.contains(&params.tool_name.as_str()) {
            return json(&deny("This tool can't be used here."));
        }
        if !self
            .confirm_web(searching(&params.input, self.units().lang))
            .await
        {
            return json(&deny(
                "The user declined the access to the web in the app. Don't try it again for this \
                 question: answer with what you have, saying it wasn't checked on the web.",
            ));
        }
        json(&value!({ "behavior": "allow", "updatedInput": params.input }))
    }
}

/// What the panel shows while a web tool runs with `input`: what it searches for, which only searches
/// have.
pub(crate) fn searching(input: &serde_json::Map<String, Value>, lang: Languages) -> String {
    match input.get("query").and_then(Value::as_str).map(str::trim) {
        Some(query) if !query.is_empty() => {
            translate_and_replace("assistant_searching_web_for", &[&shorten(query)], lang)
        }
        _ => translate("assistant_searching_web", lang),
    }
}

fn deny(message: &str) -> Value {
    value!({ "behavior": "deny", "message": message })
}
