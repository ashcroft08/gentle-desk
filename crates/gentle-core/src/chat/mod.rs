//! Chat state and the pure reducer that folds RPC events into it.
//!
//! Behaviour ported from the reference app's `chatReducer.ts`: working state,
//! the assistant message lifecycle, the activity counter, pending extension
//! dialogs and the last extension error. Nothing here reimplements agent
//! logic; it only mirrors what `gentle-shell --mode rpc` reports.

mod fallback;
mod history;
pub mod limits;
mod panel;
mod reducer;
mod state;
mod voice;

pub use fallback::{
    category_of, chain_for, continue_prompt, effective_profile, failure_of, falls_back, next_step,
    notice, split_model, ErrorCategory, Failure, CHAT_AGENT,
};
pub use history::{
    message_from_session_line, messages_from_history, messages_from_session_file,
    PROVISIONAL_PREFIX, SESSION_FILE_MAX_BYTES,
};
pub use panel::fold_panel;
pub use reducer::{reduce_chat, reduce_chat_at};
pub use state::{
    ChatItem, ChatMessage, ChatRole, ChatState, Dialog, ToolPayload, TOOL_PAYLOAD_MAX_BYTES,
};
pub use voice::fold_voice;
