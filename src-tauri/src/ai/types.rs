//! Conversation types shared by every AI provider: the assistant only sees these, and each
//! provider translates them to its own API.

use std::fmt;

use serde_json::Value;

/// An AI provider the assistant can use.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderId {
    Claude,
}

impl ProviderId {
    pub const ALL: [ProviderId; 1] = [ProviderId::Claude];

    /// Text the provider is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderId::Claude => "Claude",
        }
    }

    /// Models it offers, the default one first.
    pub fn models(&self) -> &'static [&'static str] {
        match self {
            ProviderId::Claude => &["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"],
        }
    }

    /// `model` if the provider offers it, else its default one.
    pub fn model_or_default<'a>(&self, model: &'a str) -> &'a str {
        let models = self.models();
        if models.contains(&model) {
            model
        } else {
            models[0]
        }
    }
}

impl TryFrom<&str> for ProviderId {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Claude" => Ok(ProviderId::Claude),
            other => Err(format!("Invalid ProviderId '{other}'")),
        }
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How much the model thinks before answering: more is slower and costs more.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Effort {
    #[default]
    Low,
    Medium,
    High,
}

impl TryFrom<&str> for Effort {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Low" => Ok(Effort::Low),
            "Medium" => Ok(Effort::Medium),
            "High" => Ok(Effort::High),
            other => Err(format!("Invalid Effort '{other}'")),
        }
    }
}

impl fmt::Display for Effort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Effort::Low => "Low",
            Effort::Medium => "Medium",
            Effort::High => "High",
        })
    }
}

/// Who wrote a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

/// A piece of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
}

/// The provider that wrote a message, and the message as it sent it.
#[derive(Clone, Debug)]
pub struct Origin {
    pub provider: ProviderId,
    /// What the provider needs back intact, such as its thinking blocks. Only that provider reads
    /// it: the others go by the parts.
    pub state: Option<Value>,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub role: Role,
    pub parts: Vec<Part>,
    /// `None` for the user's messages
    pub origin: Option<Origin>,
}

impl Message {
    pub fn user(parts: Vec<Part>) -> Self {
        Self {
            role: Role::User,
            parts,
            origin: None,
        }
    }
}

/// A request for the next assistant message of a conversation.
#[derive(Clone, Debug)]
pub struct ChatRequest {
    pub model: String,
    /// Instructions that don't change between requests, which providers may cache
    pub system: String,
    /// Instructions that change between requests, such as today's date
    pub context: String,
    pub messages: Vec<Message>,
    pub effort: Effort,
}

/// Something that happened while the reply arrives.
#[derive(Clone, Debug)]
pub enum StreamEvent {
    /// More text of the reply. If the provider retries with another model, the final reply may
    /// not contain the text sent before.
    TextDelta(String),
}

/// Why the model stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    /// It declined to answer
    Refusal,
    Other,
}

/// The assistant message a request got.
#[derive(Clone, Debug)]
pub struct Turn {
    pub parts: Vec<Part>,
    pub stop: StopReason,
    /// See [`Origin::state`]
    pub state: Option<Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("The API key is not valid")]
    Auth,
    #[error("Too many requests, try again later")]
    RateLimit,
    #[error("Could not reach the AI provider: {0}")]
    Connection(String),
    #[error("{0}")]
    Other(String),
}
