//! Applying what the user asked for.

use gentle_core::chat::{ChatState, Dialog};
use gentle_core::rpc::RpcCommand;

use crate::chats;
use crate::input::{Command, Effects, Intent};
use crate::state::{push_user_message, AppState, ModelsStatus};

pub(crate) fn apply_intent(mut state: AppState, intent: Intent) -> (AppState, Effects) {
    // The intents that name a chat act on that chat's child; the rest act on the
    // single thread the one-child shell renders.
    if let Some(effects) = chats::apply_intent(&mut state, &intent) {
        return (state, effects);
    }
    let (state, commands) = single_chat(state, intent);
    (
        state,
        Effects {
            commands,
            chat_commands: Vec::new(),
        },
    )
}

fn single_chat(mut state: AppState, intent: Intent) -> (AppState, Vec<Command>) {
    match intent {
        Intent::SendPrompt(text) => {
            // One turn at a time: the UI disables sending while the agent works.
            if text.trim().is_empty() || state.chat.working {
                return (state, Vec::new());
            }
            push_user_message(&mut state.chat, &text);
            (
                state,
                vec![Command::Send(RpcCommand::Prompt { message: text })],
            )
        }
        Intent::Abort => (state, vec![Command::Send(RpcCommand::Abort)]),
        Intent::NewChat => {
            let mut commands = Vec::new();
            if state.chat.working {
                commands.push(Command::Send(RpcCommand::Abort));
            }
            commands.push(Command::Send(RpcCommand::NewSession));
            // The session list and the search box belong to the sidebar, not to the chat.
            let fresh = AppState {
                sessions: state.sessions,
                session_query: state.session_query,
                search_keys: state.search_keys,
                visible: state.visible,
                list_status: state.list_status,
                ..AppState::default()
            };
            (fresh, commands)
        }
        Intent::CopyMessage(id) => {
            let commands = state
                .chat
                .text_items()
                .find(|message| message.id == id)
                .map(|message| Command::CopyToClipboard(message.text.clone()))
                .into_iter()
                .collect();
            (state, commands)
        }
        Intent::AnswerDialog { id, answer } => {
            let known = state
                .chat
                .pending_dialogs
                .iter()
                .any(|d| dialog_id(d) == id);
            if !known {
                return (state, Vec::new());
            }
            state.chat.pending_dialogs.retain(|d| dialog_id(d) != id);
            (
                state,
                vec![Command::Send(RpcCommand::UiResponse { id, answer })],
            )
        }
        Intent::RefreshSessions => (state, vec![Command::RefreshSessions]),
        Intent::SetSessionQuery(query) => {
            state.set_query(query);
            (state, Vec::new())
        }
        Intent::SelectHelper(id) => {
            // Only a task the panel knows about can be opened.
            if state.chat.helpers.tasks.iter().any(|task| task.id == id) {
                state.selected_helper = Some(id);
            }
            (state, Vec::new())
        }
        // The desktop segment's stop of one helper: its command is a per-chat
        // one (that chat's own child), and the one-child shell has no desktop
        // channel to ask, so a stop here changes nothing. A shell that runs one
        // child per chat never reaches this arm (`Chats::apply` answers first).
        Intent::StopHelper(_) => (state, Vec::new()),
        Intent::CloseHelper => {
            state.selected_helper = None;
            (state, Vec::new())
        }
        Intent::RequestModels => {
            state.models_status = ModelsStatus::Loading;
            (state, vec![Command::Send(RpcCommand::GetAvailableModels)])
        }
        Intent::SelectModel { provider, model_id } => {
            // The user's own switch: the model is theirs, so no fallback notice
            // follows the reply (model-fallback S4).
            state.chat.provider_failure = None;
            (
                state,
                vec![Command::Send(RpcCommand::SetModel { provider, model_id })],
            )
        }
        // The reply carries no data, so the level applies when the command
        // goes out; a failed reply drops it to unknown (events.rs).
        Intent::SelectThinkingLevel { level } => {
            state.thinking_level = Some(level.clone());
            (
                state,
                vec![Command::Send(RpcCommand::SetThinkingLevel { level })],
            )
        }
        Intent::OpenSession(path) => {
            let mut commands = Vec::new();
            if state.chat.working {
                commands.push(Command::Send(RpcCommand::Abort));
            }
            commands.push(Command::Send(RpcCommand::SwitchSession {
                session_path: path.clone(),
            }));
            state.chat = ChatState::default();
            state.selected_helper = None;
            state.current_session = Some(path);
            // The chip's data belongs to the old session's child.
            state.models = Vec::new();
            state.models_status = ModelsStatus::Unknown;
            state.model = None;
            state.thinking_level = None;
            state.thinking_levels = Vec::new();
            (state, commands)
        }
        Intent::DismissNotice(id) => {
            state.notices.retain(|notice| notice.id != id);
            (state, Vec::new())
        }
        // Handled by the per-chat pass above, which this one runs after.
        Intent::OpenChat(_)
        | Intent::OpenChatInBackground(_)
        | Intent::OpenNewChat
        | Intent::EnsureStarted(_)
        | Intent::TakeQueuedPrompt { .. }
        | Intent::RestartChat(_)
        | Intent::CloseChat(_)
        | Intent::CloseAllChats
        | Intent::SendPromptTo { .. }
        | Intent::AbortChat(_)
        | Intent::AnswerDialogOf { .. }
        | Intent::StopHelperOf { .. }
        | Intent::RequestComposerOf { .. }
        | Intent::SelectModelOf { .. }
        | Intent::SelectThinkingLevelOf { .. }
        | Intent::ReadJobOutput(_) => (state, Vec::new()),
    }
}

pub(crate) fn dialog_id(dialog: &Dialog) -> &str {
    match dialog {
        Dialog::Select { id, .. }
        | Dialog::Confirm { id, .. }
        | Dialog::Input { id, .. }
        | Dialog::Editor { id, .. } => id,
    }
}
