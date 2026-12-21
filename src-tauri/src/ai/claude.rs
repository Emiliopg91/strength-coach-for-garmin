//! Claude, through the Anthropic SDK.

use anthropic::{
    ApiErrorKind, CallError, Client, StreamError,
    types::beta::messages::{
        BetaCacheControlEphemeral, BetaContentBlock, BetaEffortLevel, BetaFallbacksParam,
        BetaMessage, BetaMessageContentParam, BetaMessageParam, BetaOutputConfig, BetaStopReason,
        BetaTextBlockParam, MessageCreateParams,
    },
};

use crate::ai::{
    LlmProvider, TurnFuture,
    types::{
        AiError, ChatRequest, Effort, Message, Part, ProviderId, Role, StopReason, StreamEvent,
        Turn,
    },
};

/// Room for the reply and the thinking before it.
const MAX_TOKENS: i64 = 32_000;
/// On a refusal, the API retries with the model its safety category calls for.
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

pub struct ClaudeProvider {
    client: Client,
}

impl ClaudeProvider {
    pub fn new(api_key: &str) -> Result<Self, AiError> {
        Client::new(api_key)
            .map(|client| Self { client })
            .map_err(|e| AiError::Other(e.to_string()))
    }
}

impl LlmProvider for ClaudeProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Claude
    }

    fn stream_turn<'a>(
        &'a self,
        request: &'a ChatRequest,
        sink: &'a (dyn Fn(StreamEvent) + Sync),
    ) -> TurnFuture<'a> {
        Box::pin(async move {
            let params = params(request);
            let mut stream = self
                .client
                .beta()
                .messages()
                .create_stream(params)
                .accumulate()
                .await
                .map_err(call_error)?;
            while let Some(event) = stream.try_next().await.map_err(stream_error)? {
                if let Some(text) = event.text_delta() {
                    sink(StreamEvent::TextDelta(text.to_string()));
                }
            }
            let message = stream.final_message().await.map_err(stream_error)?;
            Ok(turn(message))
        })
    }
}

/// The request in the shape of the Messages API.
fn params(request: &ChatRequest) -> MessageCreateParams {
    let messages = request
        .messages
        .iter()
        .map(message_param)
        .collect::<Vec<_>>();
    // The stable instructions are cached, the context after them is not
    let system = [
        BetaTextBlockParam::new(&request.system).cache_control(BetaCacheControlEphemeral::new()),
        BetaTextBlockParam::new(&request.context),
    ];
    let effort = match request.effort {
        Effort::Low => BetaEffortLevel::Low,
        Effort::Medium => BetaEffortLevel::Medium,
        Effort::High => BetaEffortLevel::High,
    };

    MessageCreateParams::new(request.model.as_str(), messages, MAX_TOKENS)
        .system(system)
        .output_config(BetaOutputConfig::new().effort(effort))
        .add_beta(FALLBACK_BETA)
        .fallbacks(BetaFallbacksParam::Default)
}

/// `message` as Claude takes it: as it sent it when it wrote it, else from its parts.
fn message_param(message: &Message) -> BetaMessageParam {
    if let Some(origin) = &message.origin
        && origin.provider == ProviderId::Claude
        && let Some(state) = &origin.state
    {
        // Thinking blocks of another model are dropped by the API, unbilled
        return BetaMessageParam::from_raw(state.clone());
    }

    let content = message
        .parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => BetaTextBlockParam::new(text),
        })
        .collect::<BetaMessageContentParam>();
    match message.role {
        Role::User => BetaMessageParam::user(content),
        Role::Assistant => BetaMessageParam::assistant(content),
    }
}

/// The neutral turn of `message`. On a fallback, only what the last model wrote counts: the API
/// rejects the blocks of the model that refused, so they are left out of the state too.
fn turn(mut message: BetaMessage) -> Turn {
    let last_fallback = message
        .content
        .iter()
        .rposition(|block| matches!(block, BetaContentBlock::Fallback(_)));
    if let Some(index) = last_fallback {
        message.content.drain(..index);
    }
    // The API rejects empty text blocks in a request
    message
        .content
        .retain(|block| !matches!(block, BetaContentBlock::Text(text) if text.text.is_empty()));

    let parts = message
        .content
        .iter()
        .filter_map(|block| match block {
            BetaContentBlock::Text(text) => Some(Part::Text(text.text.clone())),
            _ => None,
        })
        .collect();
    let stop = match message.stop_reason {
        Some(BetaStopReason::EndTurn) => StopReason::EndTurn,
        Some(BetaStopReason::MaxTokens) => StopReason::MaxTokens,
        Some(BetaStopReason::Refusal) => StopReason::Refusal,
        _ => StopReason::Other,
    };
    let state = serde_json::to_value(BetaMessageParam::from(message)).ok();
    Turn { parts, stop, state }
}

fn call_error(e: CallError) -> AiError {
    match e {
        CallError::Api(e) => match e.kind() {
            ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied => AiError::Auth,
            ApiErrorKind::RateLimit => AiError::RateLimit,
            _ => AiError::Other(e.to_string()),
        },
        CallError::Timeout(e) => AiError::Connection(e.to_string()),
        CallError::Connection(e) => AiError::Connection(e.to_string()),
        e => AiError::Other(e.to_string()),
    }
}

fn stream_error(e: StreamError) -> AiError {
    match e {
        StreamError::Timeout(e) => AiError::Connection(e.to_string()),
        StreamError::Connection(e) => AiError::Connection(e.to_string()),
        e => AiError::Other(e.to_string()),
    }
}
