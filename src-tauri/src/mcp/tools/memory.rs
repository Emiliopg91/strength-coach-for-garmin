//! The tools the assistant keeps its memory of the user with, between conversations. They change
//! nothing of the training data, so they don't ask the user to confirm: the user sees and deletes
//! the memories in the app.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::Deserialize;
use serde_json::json as value;

use crate::{
    logic::assistant::helpers::{memory, state::MemoryChange},
    mcp::server::{CoachServer, invalid, json},
};

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct RememberParams {
    /// The fact, short and self-contained, at most 500 characters (`MAX_MEMORY_CHARS`)
    text: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct ForgetParams {
    /// The id of the memory, as the instructions list it or `remember` returned it
    id: u32,
}

#[tool_router(router = memory_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        description = "Saves a fact about the user for later conversations: injuries, goals, \
                       preferences, availability… Returns its id."
    )]
    async fn remember(
        &self,
        Parameters(params): Parameters<RememberParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = memory::remember(&self.pool, &params.text)
            .await
            .map_err(invalid)?;
        self.memory_changed(&MemoryChange::Saved {
            id,
            text: params.text.trim().to_string(),
        });
        json(&value!({ "remembered": true, "id": id }))
    }

    #[tool(description = "Removes a memory that is no longer true.")]
    async fn forget(
        &self,
        Parameters(params): Parameters<ForgetParams>,
    ) -> Result<CallToolResult, McpError> {
        let forgotten = memory::forget(&self.pool, params.id)
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        if !forgotten {
            return Err(invalid(format!("No memory with id {}", params.id)));
        }
        self.memory_changed(&MemoryChange::Forgotten(params.id));
        json(&value!({ "forgotten": true }))
    }
}
