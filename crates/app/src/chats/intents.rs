//! The intents that belong to one chat rather than to the single open thread.
//!
//! These are additive: they exist next to the single-chat intents and only act
//! when the intent names a chat (or when there is a foreground chat to act on).
//! The one-child shell never produces them, so nothing it does changes.

use gentle_core::helpers::HelperStatus;
use gentle_core::rpc::{RpcCommand, UiAnswer};

use super::queue;
use super::ChatId;
use crate::chats::{close_working, push_death_notice};
use crate::input::{ChatCommand, Command, Effects, Intent};
use crate::intents::dialog_id;
use crate::notices::{drop_restart_notice, push_notice};
use crate::state::{push_user_message, AppState, ModelsStatus, NoticeLevel};

/// Applies `intent` if it belongs to the per-chat model, answering the effects
/// for one chat's child (and the shared ones it asks for). Answers `None` when
/// it is the single-chat intent.
pub(crate) fn apply(state: &mut AppState, intent: &Intent) -> Option<Effects> {
    match intent {
        Intent::OpenChat(chat) => Some(for_chat(open(state, chat.clone()))),
        // The same open with the foreground left alone (phone-sessions S4, L3).
        Intent::OpenChatInBackground(chat) => {
            Some(for_chat(open_in_background(state, chat.clone())))
        }
        Intent::OpenNewChat => Some(for_chat(allocate(state, ChatId::fresh()))),
        Intent::EnsureStarted(chat) => Some(for_chat(ensure_started(state, chat))),
        Intent::TakeQueuedPrompt { chat, id } => Some(for_chat(take_queued(state, chat, *id))),
        Intent::RestartChat(chat) => Some(for_chat(open(state, chat.clone()))),
        Intent::CloseChat(chat) => Some(for_chat(close_chat(state, chat))),
        Intent::CloseAllChats => Some(for_chat(close_all_chats(state))),
        // The phone's three actions (phone-access T4, S6 P2): the SAME rules the
        // composer, the Stop button and the dialog answer follow, spoken about
        // the chat the caller names instead of the one on screen.
        Intent::SendPromptTo { chat, text } => Some(for_chat(send_prompt_to(state, chat, text))),
        Intent::AbortChat(chat) => Some(for_chat(stop_chat(state, chat))),
        Intent::AnswerDialogOf { chat, id, answer } => {
            Some(for_chat(answer_dialog_of(state, chat, id, answer)))
        }
        Intent::SendPrompt(text) => send_prompt(state, text).map(for_chat),
        Intent::Abort => {
            // The Abort drops the foreground chat's waiting prompt: on a chat
            // that only waits for a slot it cancels the prompt and sends
            // nothing (S7); on a chat whose turn is still running it cancels
            // the queued follow-up AND stops the turn, so nothing leaks into
            // the turn end that the abort is about to cause (S3).
            if let Some(chat) = state.chats.foreground().cloned() {
                let queued = state.chats.is_queued(&chat);
                let working = state.chats.is_working(&chat);
                if queued {
                    queue::cancel(&mut state.chats, &chat);
                }
                if working {
                    return Some(for_chat(vec![ChatCommand::Send {
                        chat,
                        rpc: RpcCommand::Abort,
                    }]));
                }
                if queued {
                    return Some(for_chat(Vec::new()));
                }
            }
            send_to_foreground(state, RpcCommand::Abort).map(for_chat)
        }
        Intent::CopyMessage(id) => copy_message(state, id).map(for_shell),
        Intent::AnswerDialog { id, answer } => answer_dialog(state, id, answer).map(for_chat),
        Intent::SelectHelper(id) => select_helper(state, id),
        Intent::ReadJobOutput(id) => read_job_output(state, id),
        Intent::StopHelper(id) => stop_helper(state, id),
        // The same stop, for the chat the phone names (pwa-parity S1): the chat is
        // carried in the intent so a chat the window is not on is reachable
        // without moving the window.
        Intent::StopHelperOf { chat, helper_id } => stop_helper_of(state, chat, helper_id),
        // The phone's composer controls (pwa-parity S6): the desktop's own
        // model / thinking-level rules, for a chat the window is not on.
        Intent::RequestComposerOf { chat } => Some(for_chat(request_composer_of(state, chat))),
        Intent::SelectModelOf {
            chat,
            provider,
            model_id,
        } => Some(for_chat(select_model_of(state, chat, provider, model_id))),
        Intent::SelectThinkingLevelOf { chat, level } => {
            Some(for_chat(select_thinking_level_of(state, chat, level)))
        }
        // The chip's three asks go to the foreground chat's child, like any
        // other prompt (0.1.11): the one-child send the fallthrough would
        // produce is dropped by the chats shell.
        Intent::RequestModels => {
            state.models_status = ModelsStatus::Loading;
            send_to_foreground(state, RpcCommand::GetAvailableModels).map(for_chat)
        }
        Intent::SelectModel { provider, model_id } => {
            // The user's own switch: the model is theirs, so no fallback notice
            // follows the reply (model-fallback S4).
            if let Some(chat) = state.chats.foreground().cloned() {
                state.chats.note_manual_model(&chat);
            }
            send_to_foreground(
                state,
                RpcCommand::SetModel {
                    provider: provider.clone(),
                    model_id: model_id.clone(),
                },
            )
            .map(for_chat)
        }
        Intent::SelectThinkingLevel { level } => {
            state.thinking_level = Some(level.clone());
            // The foreground chat's own copy follows the chip (pwa-parity S6):
            // the phone reads a chat's level from its entry, so a change made
            // on the desktop must show up there at once.
            if let Some(chat) = state.chats.foreground().cloned() {
                state.chats.set_thinking_level(&chat, Some(level.clone()));
            }
            send_to_foreground(
                state,
                RpcCommand::SetThinkingLevel {
                    level: level.clone(),
                },
            )
            .map(for_chat)
        }
        Intent::CloseHelper => close_helper(state),
        _ => None,
    }
}

/// Selects a helper of the FOREGROUND chat, named by the id the panel drew. A
/// task of another chat is not a candidate, exactly as a helper that is not
/// listed is not: an id that names no task leaves the selection as it was.
/// `None` with no foreground chat, so the single-chat rule keeps the intent.
fn select_helper(state: &mut AppState, id: &str) -> Option<Effects> {
    let chat = state.chats.foreground()?;
    let known = state
        .chats
        .state(chat)
        .is_some_and(|chat| chat.helpers.tasks.iter().any(|task| task.id == id));
    if known {
        state.selected_helper = Some(id.to_owned());
    }
    Some(for_chat(Vec::new()))
}

/// Back to the list of the foreground chat; `None` with no foreground chat,
/// like [`select_helper`].
fn close_helper(state: &mut AppState) -> Option<Effects> {
    state.chats.foreground()?;
    state.selected_helper = None;
    Some(for_chat(Vec::new()))
}

/// Stops one helper of the FOREGROUND chat (helper-stop S2), named by the id the
/// panel drew.
///
/// Only a helper that is RUNNING can be stopped: that is exactly when the thread
/// bar's square is enabled, and a stop of a queued, waiting or finished helper
/// would ask the child to cancel something that is not working. Every other id -
/// one this chat never listed, or a task of another chat - changes nothing, the
/// same rule [`select_helper`] follows for an unknown id: no command, no notice.
///
/// The answer is one command for THIS chat's own child (S6): the chat keeps
/// running and its other helpers are untouched (S1). Whether the child accepted
/// comes back as [`Input::HelperStopped`](crate::Input::HelperStopped), which
/// marks that helper; a stop that did not happen sends nothing (S7).
fn stop_helper(state: &mut AppState, id: &str) -> Option<Effects> {
    let chat = state.chats.foreground()?.clone();
    stop_helper_of(state, &chat, id)
}

/// Stops the RUNNING helper `id` of the chat `chat`, named instead of taken from
/// the foreground (`stop_helper` is this same rule for the chat on screen): the
/// phone's stop of an agent (pwa-parity S1). Only a running helper can be
/// stopped, and an id that names no task changes nothing.
fn stop_helper_of(state: &mut AppState, chat: &ChatId, id: &str) -> Option<Effects> {
    let running = state.chats.state(chat).is_some_and(|chat| {
        chat.helpers
            .tasks
            .iter()
            .any(|task| task.id == id && task.status == HelperStatus::Running)
    });
    if !running {
        return Some(for_chat(Vec::new()));
    }
    Some(for_chat(vec![ChatCommand::StopHelper {
        chat: chat.clone(),
        helper_id: id.to_owned(),
    }]))
}

/// Effects on one chat's child and nothing of the single child.
/// Asks the foreground chat's child for one job's output tail. A click with no
/// foreground chat asks nothing; the answer folds through the panel snapshot.
fn read_job_output(state: &mut AppState, id: &str) -> Option<Effects> {
    let chat = state.chats.foreground().cloned()?;
    let request = gentle_core::rpc::panel::job_output_request(id).ok()?;
    Some(for_chat(vec![ChatCommand::Send {
        chat,
        rpc: request.command(),
    }]))
}

/// Asks the named chat's child for its state, the models it offers and the
/// thinking levels they support (pwa-parity S6). A chat the app does not hold
/// is asked nothing.
fn request_composer_of(state: &mut AppState, chat: &ChatId) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    vec![
        ChatCommand::Send {
            chat: chat.clone(),
            rpc: RpcCommand::GetState,
        },
        ChatCommand::Send {
            chat: chat.clone(),
            rpc: RpcCommand::GetAvailableModels,
        },
        ChatCommand::Send {
            chat: chat.clone(),
            rpc: RpcCommand::GetAvailableThinkingLevels,
        },
    ]
}

/// The desktop's `SelectModel` for one named chat (pwa-parity S6): the manual
/// pick is marked on that chat and the child is asked to switch.
fn select_model_of(
    state: &mut AppState,
    chat: &ChatId,
    provider: &str,
    model_id: &str,
) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    state.chats.note_manual_model(chat);
    vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc: RpcCommand::SetModel {
            provider: provider.to_owned(),
            model_id: model_id.to_owned(),
        },
    }]
}

/// The desktop's `SelectThinkingLevel` for one named chat (pwa-parity S6): the
/// level is recorded on that chat at once and the child is asked to apply it.
fn select_thinking_level_of(state: &mut AppState, chat: &ChatId, level: &str) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    state.chats.set_thinking_level(chat, Some(level.to_owned()));
    vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc: RpcCommand::SetThinkingLevel {
            level: level.to_owned(),
        },
    }]
}

fn for_chat(chat_commands: Vec<ChatCommand>) -> Effects {
    Effects {
        commands: Vec::new(),
        chat_commands,
    }
}

/// The shared effects (clipboard, refresh) and nothing on any child.
fn for_shell(commands: Vec<Command>) -> Effects {
    Effects {
        commands,
        chat_commands: Vec::new(),
    }
}

/// Everything an open does to the chat ITSELF, and nothing about its child: it
/// becomes the foreground one (which clears the death and the stderr an old
/// child left), the helper panel's selection goes - a selection never names a
/// task of a chat the user left - and the chip's data is forgotten, because it
/// belongs to the previous chat's child.
fn present(state: &mut AppState, chat: &ChatId) {
    drop_restart_notice(state, chat);
    state.chats.open(chat.clone());
    state.selected_helper = None;
    state.models = Vec::new();
    state.models_status = ModelsStatus::Unknown;
    state.model = None;
    state.thinking_level = None;
    state.thinking_levels = Vec::new();
}

/// Makes `chat` the foreground one and asks the host for its child. A chat that
/// already has a live child is only focused by the host, so this never sends
/// `switch_session` or `new_session`: the session travels on the command line.
/// It is also the whole of a restart: opening a chat clears the death mark, and
/// the host starts a fresh child for it through `--session` (S3).
///
/// Until the host answers, the chat is [`ChatActivity::Opening`]: the click is
/// seen and nothing can be sent there yet. A fresh child's first event (and, as
/// the net for a child that never speaks, the UI's 20 s confirmation) clears it,
/// and a failed start through `Input::ChatFailed`; an already-live child is
/// confirmed at once. So the state never sticks.
fn open(state: &mut AppState, chat: ChatId) -> Vec<ChatCommand> {
    present(state, &chat);
    // The ask is made here, so this chat's one start is behind it.
    state.chats.mark_started(&chat);
    vec![ChatCommand::OpenProcess { chat }]
}

/// Asks for `chat`'s child and leaves the window where it is (phone-sessions S4,
/// L3): the phone's `continue`, and the reason it is not [`Intent::OpenChat`].
///
/// Two things are the desktop's own and one is not:
///
/// - a chat this app already holds with a live child answers NO command, which is
///   what makes the open idempotent by the state: the session path IS the chat, so
///   a second tap - or a tap on a session the desktop just opened - finds the chat
///   and starts nothing;
/// - a chat whose child is gone is reopened exactly as the desktop's open reopens
///   it (the session travels on the command line), and the death and the stderr of
///   the old child are cleared, because the fresh one owns them from now on;
/// - what does NOT happen is [`present`]: the foreground mark, the helper panel's
///   selection and the chip's data belong to the chat the user is looking at, and a
///   phone may never move them (L3). The chat is `Opening` all the same, so the
///   composer of that chat and the phone both know a child is coming up.
///
/// The ask is [`ChatCommand::OpenProcessBackground`] and not `OpenProcess`: the
/// host's own foreground mark is what its reap rules protect, so the command that
/// starts the child must also be the one that leaves that mark alone (T2's
/// independent verifier, F1).
fn open_in_background(state: &mut AppState, chat: ChatId) -> Vec<ChatCommand> {
    if state.chats.state(&chat).is_some() && !state.chats.is_ended(&chat) {
        return Vec::new();
    }
    drop_restart_notice(state, &chat);
    state.chats.open_in_background(chat.clone());
    state.chats.mark_started(&chat);
    vec![ChatCommand::OpenProcessBackground { chat }]
}

/// Allocates a NEW chat and asks for NO child (welcome-screen T4, R2): the chat
/// is the foreground one, and it is [`ChatActivity::Opening`] from here on - so
/// its composer keeps the state and the reason it has today, and an Enter in it
/// sends nothing while the draft stays where it is - but the process itself
/// starts on the composer's own ask ([`Intent::EnsureStarted`]). Opening a chat
/// at launch therefore costs no child at all, and the seconds it takes to come
/// up are spent when the user looks at the box, never while the app starts.
fn allocate(state: &mut AppState, chat: ChatId) -> Vec<ChatCommand> {
    present(state, &chat);
    state.chats.mark_opening(&chat);
    Vec::new()
}

/// Takes one waiting prompt back into the composer (composer-queued-redesign S2):
/// it leaves the queue and its chat stops being Queued once the queue is empty.
/// Nothing is sent and the user row was never in the thread, so nothing else
/// changes; an id this chat does not hold changes nothing.
fn take_queued(state: &mut AppState, chat: &ChatId, id: u32) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_some() {
        let _ = queue::take(&mut state.chats, chat, id);
    }
    Vec::new()
}

/// Starts `chat`'s child if it was never asked for, and answers nothing at all
/// when it was (welcome-screen T4, R2).
///
/// This is the composer's own ask - the first time its box is focused for that
/// chat, or the first key that lands in it - and it is idempotent by the state:
/// a chat the app started already (Opening, working, queued, idle or ended)
/// sends no command and changes nothing, so the focus and the first keystroke of
/// one box can never start two children. The chat is NOT made the foreground one
/// here: it is the chat the composer belongs to, and moving the foreground is the
/// open's own act, never a side effect of a keystroke.
fn ensure_started(state: &mut AppState, chat: &ChatId) -> Vec<ChatCommand> {
    if state.chats.is_started(chat) {
        return Vec::new();
    }
    state.chats.mark_started(chat);
    vec![ChatCommand::OpenProcess { chat: chat.clone() }]
}

/// Closes `chat` (0.1.14): its child is stopped and the chat leaves the open
/// set, while the session list keeps its row and the file on disk is untouched.
///
/// A chat that is running a turn is refused with the delete flow's own rule and
/// words ([`close_working`], the same sentence `chat_delete` refuses with): its
/// child is mid-turn, and stopping it is the user's (S4), so the row menu asks
/// for that first rather than pulling the child out from under the turn.
fn close_chat(state: &mut AppState, chat: &ChatId) -> Vec<ChatCommand> {
    match close_if_idle(state, chat) {
        Some(commands) => commands,
        None => {
            let refusal = close_working(state.language());
            push_notice(state, NoticeLevel::Warning, refusal);
            Vec::new()
        }
    }
}

/// Closes EVERY open chat at once (close-chats T1, S2, S3), each one through the
/// very close `CloseChat` takes ([`close_if_idle`]: the stop command, the removal
/// from the open set, the closed set that keeps it closed and the foreground
/// fallback), and with the same guard: a chat that is working is SKIPPED,
/// silently. That is deliberate - the turn in flight is the user's to stop, and
/// this action only closes what is not running - so a skipped chat answers no
/// command, no notice and no change at all, and the caller reads the count the
/// open set still holds (close-chats S3's sentence).
///
/// The order is the open set's own id order with the FOREGROUND chat LAST: closing
/// a chat clears the foreground mark, so closing the one in front first would
/// leave the view with no chat to draw while the others go. Last, the user keeps
/// a chat in front for every step and the slice ends where a single close ends,
/// with no foreground chat at all.
fn close_all_chats(state: &mut AppState) -> Vec<ChatCommand> {
    let mut commands = Vec::new();
    for chat in closing_order(state) {
        if let Some(close) = close_if_idle(state, &chat) {
            commands.extend(close);
        }
    }
    commands
}

/// The open chats of `state` in the order a bulk close takes them: a stable id
/// order with the foreground chat last (see [`close_all_chats`]).
fn closing_order(state: &AppState) -> Vec<ChatId> {
    let foreground = state.chats.foreground().cloned();
    let mut chats: Vec<ChatId> = state.chats.ids().into_iter().cloned().collect();
    // `false` sorts first, so only the foreground entry moves to the end.
    chats.sort_by_key(|chat| foreground.as_ref() == Some(chat));
    chats
}

/// The close of one chat with its guard already answered: `None` when the chat
/// is working, because which words say so - or nothing at all - is the caller's
/// rule, and never a second copy of the close itself.
fn close_if_idle(state: &mut AppState, chat: &ChatId) -> Option<Vec<ChatCommand>> {
    if state.chats.is_working(chat) {
        return None;
    }
    // A chat this run never opened has no child to stop and no place to leave,
    // so it answers no command.
    if !state.chats.close(chat) {
        return Some(Vec::new());
    }
    Some(vec![ChatCommand::CloseProcess { chat: chat.clone() }])
}

/// Sends a command to the foreground chat. `None` with none, so the single-chat
/// path keeps the intent.
fn send_to_foreground(state: &AppState, rpc: RpcCommand) -> Option<Vec<ChatCommand>> {
    let chat = state.chats.foreground()?;
    Some(vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc,
    }])
}

/// Sends the prompt to the foreground chat, one turn at a time, as the
/// single-chat path does. Answers `None` with no foreground chat, so the
/// single-chat path keeps the prompt.
///
/// A chat whose child died receives nothing: there is no process to write to, so
/// the prompt is not even appended to its thread and the user gets the Restart
/// notice instead (S3).
///
/// At the working cap (S7) the prompt is queued, never lost and never refused:
/// the user message is appended as today, the chat is marked Queued, and the
/// send goes out the moment a slot frees. A chat that already holds a queued
/// prompt refuses a second one, as a working chat refuses a prompt: one turn
/// at a time.
fn send_prompt(state: &mut AppState, text: &str) -> Option<Vec<ChatCommand>> {
    let chat = state.chats.foreground()?.clone();
    Some(send_to(state, &chat, text))
}

/// [`send_prompt`] for a chat the caller NAMES (phone-access T4, S6 P2).
///
/// A chat the app does not hold takes nothing: the phone names a chat it read
/// from a snapshot, and a chat that has since been closed is not a chat to
/// invent, to open or to write to. Everything else is [`send_to`], which is the
/// one rule both senders follow.
fn send_prompt_to(state: &mut AppState, chat: &ChatId, text: &str) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    send_to(state, chat, text)
}

/// One prompt into ONE chat, with the rules every composer follows: nothing for
/// an empty text, nothing for a chat whose child died (the death notice says so
/// instead), nothing while its child is coming up, and one turn at a time - a
/// chat that already holds a queued prompt refuses a second one.
///
/// A chat whose turn is running accepts the prompt into the queue (S3): its user
/// message is appended, the chat is marked Queued, and the send goes out the
/// moment that turn ends. At the working cap (S7) a prompt is queued the same
/// way, never lost and never refused: the send goes out the moment a slot frees.
fn send_to(state: &mut AppState, chat: &ChatId, text: &str) -> Vec<ChatCommand> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    if state.chats.is_ended(chat) {
        push_death_notice(state, chat);
        return Vec::new();
    }
    // A chat whose child is coming up takes no prompt (composer disabled, prompt
    // kept): there is nothing to write to yet.
    if state.chats.is_opening(chat) {
        return Vec::new();
    }
    if state.chats.is_queue_full(chat) {
        return Vec::new();
    }
    if state.chats.is_working(chat) || !queue::has_room(&state.chats) {
        // The prompt waits above the composer; its user row is appended when
        // it releases (composer-queued-redesign S2).
        queue::enqueue(&mut state.chats, chat.clone(), text.to_owned());
        return Vec::new();
    }
    push_user_message(state.chats.chat_mut(chat), text);
    state.chats.clear_fresh_if_rows(chat);
    vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc: RpcCommand::Prompt {
            message: text.to_owned(),
        },
    }]
}

/// The Stop of one NAMED chat (phone-access T4, S6 P2): the desktop's own rules,
/// for the chat the phone names.
///
/// A chat that only waits for a slot cancels its own queued prompt and sends
/// nothing, because no turn was started (the composer's rule, S7); a chat that is
/// running a turn is sent the one `Abort`; and a chat that is doing neither - or
/// that the app does not hold at all - answers no command, so a stop with nothing
/// to stop is a no-op and never an error.
fn stop_chat(state: &mut AppState, chat: &ChatId) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    if state.chats.is_queued(chat) {
        queue::cancel(&mut state.chats, chat);
    }
    if !state.chats.is_working(chat) {
        return Vec::new();
    }
    vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc: RpcCommand::Abort,
    }]
}

/// Copies a message of the foreground chat, if it is that chat's message.
fn copy_message(state: &AppState, id: &str) -> Option<Vec<Command>> {
    let chat = state.chats.foreground()?;
    let message = state
        .chats
        .state(chat)?
        .text_items()
        .find(|message| message.id == id)?;
    Some(vec![Command::CopyToClipboard(message.text.clone())])
}

/// Answers a dialog the foreground chat is waiting on. A dialog another chat
/// raised is left waiting for when the user returns to it (S4).
fn answer_dialog(state: &mut AppState, id: &str, answer: &UiAnswer) -> Option<Vec<ChatCommand>> {
    let chat = state.chats.foreground()?.clone();
    Some(answer_dialog_of(state, &chat, id, answer))
}

/// The answer of one NAMED chat's dialog (phone-access T4, S6 P2).
///
/// Only a dialog that chat is really waiting on is answered and dropped: an id it
/// never raised - or one already answered - reaches nothing, so the same reducer
/// rule the window's own answer follows is the one the phone follows.
fn answer_dialog_of(
    state: &mut AppState,
    chat: &ChatId,
    id: &str,
    answer: &UiAnswer,
) -> Vec<ChatCommand> {
    if state.chats.state(chat).is_none() {
        return Vec::new();
    }
    if !state
        .chats
        .dialogs(chat)
        .iter()
        .any(|dialog| dialog_id(dialog) == id)
    {
        return Vec::new();
    }
    state
        .chats
        .chat_mut(chat)
        .pending_dialogs
        .retain(|d| dialog_id(d) != id);
    vec![ChatCommand::Send {
        chat: chat.clone(),
        rpc: RpcCommand::UiResponse {
            id: id.to_owned(),
            answer: answer.clone(),
        },
    }]
}
