//! Pure protocol types for pi's `--mode rpc` JSON-line protocol.
//!
//! Only what a chat window needs is modeled. Any other event decodes to
//! `Decoded::Unknown` instead of being typed.

use serde_json::Value;

/// A command written to the child's stdin.
#[derive(Debug, Clone, PartialEq)]
pub enum RpcCommand {
    /// A prompt with nothing attached: the line every prompt sent before
    /// images existed, byte for byte.
    Prompt {
        message: String,
    },
    /// The same prompt with the images the user attached, in pi's own `images`
    /// field. Built by [`RpcCommand::prompt_with_images`], which answers
    /// [`Self::Prompt`] when there is nothing to attach.
    PromptWithImages {
        message: String,
        images: Vec<ImageContent>,
    },
    Abort,
    NewSession,
    SwitchSession {
        session_path: String,
    },
    GetState,
    /// `id` is the optional request/response correlation id.
    GetMessages {
        id: Option<String>,
    },
    /// Every model whose provider auth resolves. Read-only.
    GetAvailableModels,
    /// Switch this session's model. pi errors `Model not found:` when the
    /// provider/model pair is not in its available snapshot.
    SetModel {
        provider: String,
        model_id: String,
    },
    /// Set this session's thinking level
    /// (off|minimal|low|medium|high|xhigh|max).
    SetThinkingLevel {
        level: String,
    },
    /// The thinking levels the session's current model supports.
    GetAvailableThinkingLevels,
    /// The session's own statistics, whose `contextUsage` answers how full the
    /// model's window is (rpc-mode.js:488-490). Read-only and request/response:
    /// nothing pushes it, so a chat asks again when its turn settles.
    GetSessionStats,
    UiResponse {
        id: String,
        answer: UiAnswer,
    },
}

impl RpcCommand {
    /// A prompt that carries no images.
    pub fn prompt(message: impl Into<String>) -> Self {
        Self::Prompt {
            message: message.into(),
        }
    }

    /// A prompt carrying `images`. With none this is [`Self::prompt`], so a
    /// chat that attached nothing sends exactly the line it always sent.
    pub fn prompt_with_images(message: impl Into<String>, images: Vec<ImageContent>) -> Self {
        if images.is_empty() {
            return Self::prompt(message);
        }
        Self::PromptWithImages {
            message: message.into(),
            images,
        }
    }

    /// The text this command asks the child with, for the two prompt shapes:
    /// `None` for every other command.
    pub fn prompt_text(&self) -> Option<&str> {
        match self {
            Self::Prompt { message } | Self::PromptWithImages { message, .. } => Some(message),
            _ => None,
        }
    }

    /// Whether this command is the shell's internal `/gentle:desktop` control
    /// prompt (a panel refresh, a voice action) rather than a real user prompt.
    /// Internal control prompts never carry or consume a chat's pending images.
    pub fn is_control_prompt(&self) -> bool {
        self.prompt_text()
            .is_some_and(super::desktop::is_control_prompt)
    }
}

/// One image a prompt carries, in the shape pi documents
/// (`RpcCommand`'s `images?: ImageContent[]`):
/// `{ type: "image", data: <base64>, mimeType }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageContent {
    /// `image/png`, `image/jpeg`, `image/webp` or `image/gif`.
    pub mime_type: String,
    /// The whole file, base64 encoded ([`super::base64::encode`]).
    pub data: String,
}

/// How a blocking extension dialog is answered.
#[derive(Debug, Clone, PartialEq)]
pub enum UiAnswer {
    Value(String),
    Confirmed(bool),
    Cancelled,
}

/// An `AgentMessage`. Only `role` is modeled; `raw` keeps the full payload so
/// callers read `content` defensively instead of typing every variant.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcMessage {
    pub role: String,
    pub raw: Value,
}

/// RPC-mode `message_update` delta (`assistantMessageEvent`).
#[derive(Debug, Clone, PartialEq)]
pub enum AssistantMessageEvent {
    TextStart {
        content_index: u64,
    },
    TextDelta {
        content_index: u64,
        delta: String,
    },
    TextEnd {
        content_index: u64,
        content: String,
    },
    ThinkingStart {
        content_index: u64,
    },
    ThinkingDelta {
        content_index: u64,
        delta: String,
    },
    ThinkingEnd {
        content_index: u64,
        content: String,
    },
    ToolcallStart {
        content_index: u64,
        id: String,
        tool_name: String,
    },
    ToolcallDelta {
        content_index: u64,
        delta: String,
    },
    ToolcallEnd {
        content_index: u64,
        tool_call: Value,
    },
}

/// An extension UI request. Dialog methods block for a response; the rest are
/// fire-and-forget and keep their raw payload.
#[derive(Debug, Clone, PartialEq)]
pub enum UiRequest {
    Select {
        id: String,
        title: String,
        options: Vec<String>,
        timeout: Option<u64>,
    },
    Confirm {
        id: String,
        title: String,
        message: String,
        timeout: Option<u64>,
    },
    Input {
        id: String,
        title: String,
        placeholder: Option<String>,
        timeout: Option<u64>,
    },
    Editor {
        id: String,
        title: String,
        prefill: Option<String>,
    },
    /// notify, setStatus, setWidget, setTitle, set_editor_text.
    FireAndForget {
        id: String,
        method: String,
        raw: Value,
    },
}

/// Result of a command, correlated by the optional `id`.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcResponse {
    pub id: Option<String>,
    pub command: String,
    pub outcome: Result<Value, String>,
}

/// One event read from the child's stdout.
#[derive(Debug, Clone, PartialEq)]
pub enum RpcEvent {
    AgentStart,
    AgentSettled,
    TurnStart,
    TurnEnd,
    AgentEnd {
        will_retry: Option<bool>,
    },
    MessageStart(RpcMessage),
    MessageEnd(RpcMessage),
    MessageUpdate(AssistantMessageEvent),
    /// The child started running a tool call. `args` is the tool's own arguments
    /// object, exactly as the child sent it (it is not typed per tool).
    ToolExecutionStart {
        tool_call_id: String,
        tool_name: String,
        args: Option<Value>,
    },
    /// Output the tool has produced so far. `partial_result` is the child's own
    /// content list, so a card can draw the tail of a long run before it ends.
    ToolExecutionUpdate {
        tool_call_id: String,
        tool_name: String,
        args: Option<Value>,
        partial_result: Option<Value>,
    },
    /// The tool finished. `result` is the content list it ended with; `is_error`
    /// is the child's own verdict on it.
    ToolExecutionEnd {
        tool_call_id: String,
        tool_name: String,
        result: Option<Value>,
        is_error: bool,
    },
    UiRequest(UiRequest),
    ExtensionError {
        extension_path: String,
        event: String,
        error: String,
    },
    Response(RpcResponse),
}

/// A decoded line: a modeled event, or the raw text of anything else
/// (blank, malformed JSON, or a valid event this client does not model).
#[derive(Debug, Clone, PartialEq)]
pub enum Decoded {
    Event(RpcEvent),
    Unknown(String),
}
