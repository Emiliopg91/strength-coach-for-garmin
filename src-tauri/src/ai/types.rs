//! Conversation types shared by every AI provider: the assistant only sees these, and each
//! provider translates them to its own API.

/// An AI provider the assistant can use.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderId {
    /// Claude Code installed on the computer, with its own sign-in
    ClaudeCode,
    /// Codex, of OpenAI, installed on the computer, with its own sign-in
    Codex,
    /// GitHub Copilot CLI installed on the computer, with its own sign-in
    Copilot,
}

impl ProviderId {
    pub const ALL: [ProviderId; 3] = [
        ProviderId::ClaudeCode,
        ProviderId::Codex,
        ProviderId::Copilot,
    ];

    /// Text the provider is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderId::ClaudeCode => "ClaudeCode",
            ProviderId::Codex => "Codex",
            ProviderId::Copilot => "Copilot",
        }
    }

    /// Name shown to the user.
    pub fn name(&self) -> &'static str {
        match self {
            ProviderId::ClaudeCode => "Claude Code",
            ProviderId::Codex => "Codex",
            ProviderId::Copilot => "GitHub Copilot",
        }
    }
}

impl std::str::FromStr for ProviderId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ClaudeCode" => Ok(ProviderId::ClaudeCode),
            "Codex" => Ok(ProviderId::Codex),
            "Copilot" => Ok(ProviderId::Copilot),
            other => Err(format!("Invalid ProviderId '{other}'")),
        }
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

impl Effort {
    /// Text the effort is stored as.
    pub fn as_str(&self) -> &'static str {
        match self {
            Effort::Low => "Low",
            Effort::Medium => "Medium",
            Effort::High => "High",
        }
    }
}

impl std::str::FromStr for Effort {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Low" => Ok(Effort::Low),
            "Medium" => Ok(Effort::Medium),
            "High" => Ok(Effort::High),
            other => Err(format!("Invalid Effort '{other}'")),
        }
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

#[derive(Clone, Debug)]
pub struct Message {
    pub role: Role,
    pub parts: Vec<Part>,
}

impl Message {
    pub fn user(parts: Vec<Part>) -> Self {
        Self {
            role: Role::User,
            parts,
        }
    }
}

/// A request for the next assistant message of a conversation.
#[derive(Clone, Debug)]
pub struct ChatRequest {
    /// Id of the conversation, which the calls to the MCP server carry
    pub conversation: u32,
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
    /// More text of the reply
    TextDelta(String),
    /// The model calls a tool: what it wrote before was a preamble to it, left out of the reply
    ToolUse,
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
}

impl Turn {
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .map(|Part::Text(text)| text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("Could not reach the AI provider: {0}")]
    Connection(String),
    /// The user has to sign in to the provider, named
    #[error("Not signed in to {0}")]
    SignedOut(&'static str),
    /// The version installed of the provider, named, is too old
    #[error("{0} is too old")]
    Outdated(&'static str),
    #[error("{0}")]
    Other(String),
}
