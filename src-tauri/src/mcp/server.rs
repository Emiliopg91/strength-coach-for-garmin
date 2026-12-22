//! The MCP server of the profile's data: what every tool shares, and the dispatch of their calls,
//! logged for the audit. The tools are in [`super::tools`], one file per domain.

use std::time::Instant;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, tool::ToolCallContext},
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool_handler,
};
use rusqlite_orm::database::DatabasePool;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_rs_ts_ipc::TsEvent;

use crate::{
    SettingsLock,
    dto::{
        assistant::AssistantStreamEvent,
        prompts::{CONFIRM_ALL, DECLINE_ALL, PromptKind},
    },
    logic::{
        assistant::helpers::state::Assistant,
        exercises,
        prompts::helpers::requests::{Prompts, request_prompt},
    },
    mcp::{
        audit::{self, Approval},
        output::Units,
        status,
    },
    utils::{
        constants,
        events::{DataChanged, ProgressionsAvailable},
        translations::translate,
    },
};

const INSTRUCTIONS: &str = "Strength training data of one profile of Strength Coach for Garmin: \
    the activities imported from Garmin watches with their sets, the exercises with their history \
    and personal records, the load progression suggestions, the workouts and their schedule, \
    the body metrics and the gym equipment, and tools to change them: the user confirms each change in the app before it \
    is made. Loads are in the weight unit `get_profile` gives, dates in local \
    time. Exercise ids look like \"4:21\"; get them from `list_exercises`, \
    `search_exercises` or the activities.";

#[derive(Clone)]
pub(crate) struct CoachServer {
    pub(super) pool: DatabasePool,
    /// The settings of the app, which give the language and units of the answers
    pub(super) settings: SettingsLock,
    /// The app, which asks the user to confirm the changes and tells its views to reload
    pub(super) app: AppHandle,
    tool_router: ToolRouter<Self>,
}

impl CoachServer {
    /// The server of the tools on the data of `app`, which must manage its states already.
    pub(crate) fn new(app: AppHandle) -> Self {
        Self {
            pool: app.state::<DatabasePool>().inner().clone(),
            settings: app.state::<SettingsLock>().inner().clone(),
            app,
            tool_router: Self::tools(),
        }
    }

    pub(super) fn units(&self) -> Units {
        Units::new(&self.settings.read().unwrap())
    }

    /// Asks the user to approve the change `detail` describes, returning the app to make it with if
    /// they do.
    /// Approved without asking if the user accepted every change of the question.
    pub(super) async fn confirm(&self, detail: String) -> Option<AppHandle> {
        let app = self.app.clone();
        let assistant = app.state::<Assistant>();
        match assistant.answer_all() {
            Some(true) => {
                audit::confirmation(Approval::ApprovedWithAll, &detail);
                return Some(app);
            }
            Some(false) => {
                audit::confirmation(Approval::DeclinedWithAll, &detail);
                return None;
            }
            None => {}
        }
        let answer = request_prompt(
            &app.state::<Prompts>(),
            &app,
            PromptKind::Confirm,
            None,
            Some(detail.clone()),
        )
        .await;
        let Some(answer) = answer else {
            audit::confirmation(Approval::Declined, &detail);
            return None;
        };
        if answer.iter().any(|a| a == DECLINE_ALL) {
            assistant.set_answer_all(false);
            audit::confirmation(Approval::Declined, &detail);
            return None;
        }
        audit::confirmation(Approval::Approved, &detail);
        if answer.iter().any(|a| a == CONFIRM_ALL) {
            assistant.set_answer_all(true);
        }
        Some(app)
    }

    /// Tells the views of `app` to reload the data, after a change.
    pub(super) async fn changed(&self, app: &AppHandle) {
        let any_progression = exercises::available_any_progression_suggestions(&self.pool).await;
        let _ = ProgressionsAvailable(any_progression).emit(app);
        let _ = DataChanged.emit(app);
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CoachServer {
    /// Calls the tool through the router, as the macro would, logging the call for the audit.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool = request.name.to_string();
        let arguments = request
            .arguments
            .as_ref()
            .and_then(|a| serde_json::to_string(a).ok())
            .unwrap_or_default();
        let call = audit::next_call();
        audit::tool_started(call, &tool, &arguments);
        let thinking = || translate("assistant_thinking", self.units().lang);
        let doing = status::status(request.arguments.as_ref()).unwrap_or_else(thinking);
        self.app
            .state::<Assistant>()
            .send(AssistantStreamEvent::Activity(doing));
        let running = status::Running::start();
        let started = Instant::now();
        let result = self
            .tool_router
            .call(ToolCallContext::new(self, request, context))
            .await;
        audit::tool_finished(call, &tool, &result, started.elapsed());
        // The model goes on with what the tools returned: once a while passes without anything
        // new, it is no longer doing what the last one said
        if running.finish() {
            let (app, thinking) = (self.app.clone(), thinking());
            status::thinking_unless_superseded(move || {
                app.state::<Assistant>()
                    .send(AssistantStreamEvent::Activity(thinking));
            });
        }
        result
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                constants::APP_NAME.to_string(),
                constants::APP_VERSION.to_string(),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}

pub(super) fn json<T: Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![ContentBlock::json(value)?]))
}

pub(super) fn internal(e: impl std::fmt::Display) -> McpError {
    McpError::internal_error(e.to_string(), None)
}

pub(super) fn invalid(e: String) -> McpError {
    McpError::invalid_params(e, None)
}

pub(super) fn failed(e: String) -> McpError {
    McpError::internal_error(e, None)
}

/// The answer when the user does not approve a change.
pub(super) fn declined() -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(
        "The user declined the change in the app: nothing was changed.",
    )])
}
