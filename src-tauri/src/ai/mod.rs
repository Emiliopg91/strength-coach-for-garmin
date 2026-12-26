//! AI providers behind one interface, so the assistant works the same with any of them. Adding one
//! takes its adapter, its entry in [`ProviderId`] and its case in [`registry::build`].

mod claude_code;
mod process;
pub mod registry;
pub mod types;

use std::{future::Future, pin::Pin};

use crate::ai::types::{AiError, ChatRequest, ProviderId, StreamEvent, Turn};

pub type TextFuture<'a> = Pin<Box<dyn Future<Output = Result<String, AiError>> + Send + 'a>>;
pub type TurnFuture<'a> = Pin<Box<dyn Future<Output = Result<Turn, AiError>> + Send + 'a>>;

/// A client of an AI provider.
pub trait LlmProvider: Send + Sync {
    fn id(&self) -> ProviderId;

    /// Sends `request` and returns the assistant message it gets, passing `sink` what arrives
    /// meanwhile. Dropping the future cancels the request.
    fn stream_turn<'a>(
        &'a self,
        request: &'a ChatRequest,
        sink: &'a (dyn Fn(StreamEvent) + Sync),
    ) -> TurnFuture<'a>;

    /// Answers `text` following the instructions `system`, apart from any conversation: with the
    /// least effort of `model` and without tools. Dropping the future cancels it.
    fn answer_once<'a>(&'a self, model: &'a str, system: &'a str, text: &'a str) -> TextFuture<'a>;
}
