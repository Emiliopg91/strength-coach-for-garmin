//! The MCP server of the profile's data: what every tool shares, and the dispatch of their calls,
//! logged for the audit. The tools are in [`super::tools`], one file per domain.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::Instant,
};

use hyper::http::request::Parts;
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
        foods::Food,
        prompts::{CONFIRM_ALL, DECLINE_ALL, PromptKind},
    },
    logic::{
        assistant::helpers::state::{Assistant, Conversation, MemoryChange},
        exercises,
        prompts::helpers::requests::{Prompts, request_confirmation},
    },
    mcp::{
        CONVERSATION_HEADER,
        audit::{self, Approval},
        more_changes::{more_changes, with_more_changes},
        output::Units,
        status,
        tools::web,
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
    the body composition, the food logged in Garmin Connect and the gym equipment, and tools to change them: the user confirms each change in the app before it \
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
    /// Id of the conversation of the assistant that calls the tools, taken from its first call: each
    /// one opens its own MCP session. `None` if the calls don't tell it
    conversation: OnceLock<Option<u32>>,
    /// Foods of Connect the tools found, by id, to log them: only the conversation has them
    pub(super) foods: Arc<Mutex<HashMap<String, Food>>>,
    tool_router: ToolRouter<Self>,
}

impl CoachServer {
    /// The server of the tools on the data of `app`, which must manage its states already.
    pub(crate) fn new(app: AppHandle) -> Self {
        Self {
            pool: app.state::<DatabasePool>().inner().clone(),
            settings: app.state::<SettingsLock>().inner().clone(),
            app,
            conversation: OnceLock::new(),
            foods: Arc::default(),
            tool_router: Self::tools(),
        }
    }

    /// Tells `change` to the other open conversations: the one that calls the tools knows it.
    pub(super) fn memory_changed(&self, change: &MemoryChange) {
        let caller = self.conversation.get().copied().flatten();
        self.app.state::<Assistant>().memory_changed(change, caller);
    }

    /// The conversation that calls the tools, if it's known and still open.
    pub(super) fn conversation(&self) -> Option<Arc<Conversation>> {
        let id = self.conversation.get().copied().flatten()?;
        self.app.state::<Assistant>().conversation(id)
    }

    pub(super) fn units(&self) -> Units {
        Units::new(&self.settings.read().unwrap())
    }

    /// Asks the user to approve the change `detail` describes, returning the app to make it with if
    /// they do.
    /// Approved without asking if the user accepted every change of the question.
    pub(super) async fn confirm(&self, detail: String) -> Option<AppHandle> {
        self.request(PromptKind::Confirm, detail, false).await
    }

    /// As [`Self::confirm`], for a deletion: always asked, even if the user accepted every change of
    /// the question. Declining them all does decline it.
    pub(super) async fn confirm_deletion(&self, detail: String) -> Option<AppHandle> {
        self.request(PromptKind::Confirm, detail, true).await
    }

    /// Whether the user lets the assistant go out to the web to answer the question: asked the first
    /// time, and the answer covers the rest of the question. Neither accepting every change covers
    /// the web, nor the other way around. Once allowed, the panel shows `doing`.
    pub(super) async fn confirm_web(&self, doing: String) -> bool {
        let lang = self.units().lang;
        let ask = async {
            let detail = translate("confirm_web_access", lang);
            self.request(PromptKind::ConfirmWeb, detail, true)
                .await
                .is_some()
        };
        let Some(conversation) = self.conversation() else {
            return ask.await;
        };
        let approved = conversation.web_access().get_or_ask(ask).await;
        if approved {
            conversation.send(AssistantStreamEvent::Activity(doing));
        }
        approved
    }

    /// Asks for `detail` with a prompt of `kind`, unless the user answered every change of the
    /// question already; `always_ask` if having approved them all doesn't reach this one.
    async fn request(
        &self,
        kind: PromptKind,
        detail: String,
        always_ask: bool,
    ) -> Option<AppHandle> {
        let app = self.app.clone();
        let conversation = self.conversation();
        match unasked_answer(
            conversation.as_ref().and_then(|c| c.answer_all()),
            always_ask,
        ) {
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
        let answer = request_confirmation(
            &app.state::<Prompts>(),
            &app,
            kind,
            self.conversation.get().copied().flatten(),
            detail.clone(),
            more_changes(),
        )
        .await;
        let Some(answer) = answer else {
            audit::confirmation(Approval::Declined, &detail);
            return None;
        };
        if answer.iter().any(|a| a == DECLINE_ALL) {
            if let Some(conversation) = &conversation {
                conversation.set_answer_all(false);
            }
            audit::confirmation(Approval::Declined, &detail);
            return None;
        }
        audit::confirmation(Approval::Approved, &detail);
        if let Some(conversation) = &conversation
            && kind == PromptKind::Confirm
            && answer.iter().any(|a| a == CONFIRM_ALL)
        {
            conversation.set_answer_all(true);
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

/// The answer to a change without asking the user, given what they answered to all the changes of the
/// question, if anything. What must `always_ask`, a deletion or going out to the web, is never
/// approved so.
pub(crate) fn unasked_answer(answer_all: Option<bool>, always_ask: bool) -> Option<bool> {
    answer_all.filter(|approved| !(always_ask && *approved))
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CoachServer {
    /// Calls the tool through the router, as the macro would, logging the call for the audit.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        self.conversation
            .get_or_init(|| conversation_id(context.extensions.get::<Parts>()));
        let conversation = self.conversation();
        let tool = request.name.to_string();
        let arguments = request
            .arguments
            .as_ref()
            .and_then(|a| serde_json::to_string(a).ok())
            .unwrap_or_default();
        let call = audit::next_call();
        audit::tool_started(call, &tool, &arguments);
        let doing = status::status(request.arguments.as_ref()).map_or(
            AssistantStreamEvent::Thinking,
            AssistantStreamEvent::Activity,
        );
        let running = conversation.as_ref().map(|c| {
            c.send(doing);
            status::Running::start(c.progress.clone())
        });
        let started = Instant::now();
        let arguments = request.arguments.clone();
        let result = with_more_changes(
            arguments.as_ref(),
            self.tool_router
                .call(ToolCallContext::new(self, request, context)),
        )
        .await;
        audit::tool_finished(call, &tool, &result, started.elapsed());
        // The model goes on with what the tools returned: once a while passes without anything
        // new, it is no longer doing what the last one said
        // After the permission to go out to the web comes the use of it, not thinking
        let was_last = running.is_some_and(|r| r.finish()) && tool != web::APPROVE_TOOL;
        if let Some(conversation) = conversation
            && was_last
        {
            let progress = conversation.progress.clone();
            progress.thinking_unless_superseded(move || {
                conversation.send(AssistantStreamEvent::Thinking);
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

/// The conversation of the assistant the HTTP request of a call tells, if any.
pub(crate) fn conversation_id(request: Option<&Parts>) -> Option<u32> {
    request?
        .headers
        .get(CONVERSATION_HEADER)?
        .to_str()
        .ok()?
        .parse()
        .ok()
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
