//! One chat at a time is not enough once each chat has its own child process.
//!
//! `Chats` keeps one [`ChatState`](gentle_core::chat::ChatState) per [`ChatId`],
//! remembers which chat is the foreground one, and derives the
//! [`ChatActivity`] the sidebar shows for each: working, finished-unread,
//! needs-attention (a pending extension dialog), or idle.
//!
//! One responsibility per file: `id` names a chat, `activity` is the rule that
//! turns a chat's state into what the list shows, `store` is the map with its
//! reads and writes, `intents` applies the intents that act on one chat.
//!
//! All of it is additive. [`AppState::chat`](crate::AppState) and the
//! single-chat intents stay exactly as they were, so the one-child shell keeps
//! working while the per-chat shell is wired in its own time.

mod activity;
mod apply;
mod fallback;
mod id;
mod inputs;
mod intents;
mod lifecycle;
mod queries;
mod queue;
mod store;

pub use activity::ChatActivity;
pub use id::ChatId;
pub use store::Chats;

pub(crate) use fallback::chat_fallback_notice;
pub(crate) use inputs::{closed, failed, helper_stopped, push_death_notice, rekeyed, stderr};
pub(crate) use intents::apply as apply_intent;

use gentle_core::i18n::{messages, Language};
use gentle_core::rpc::{RpcCommand, RpcEvent};

use crate::chip;
use crate::input::Effects;
use crate::{
    notices::{notice_from, push_notice},
    state::{AppState, NoticeLevel},
    ChatCommand,
};

/// The one sentence a user reads when they ask a chat that is mid-turn to go
/// away, whichever action they took (0.1.14): the rule (stop it first) and the
/// words are the delete flow's (T3, S4), so the row menu never grows a second
/// wording for the same refusal. Each action closes the sentence with its own
/// verb.
///
/// This is the English form of the rule: the catalog holds both languages
/// (`gentle_core::i18n::messages`) and the two sentences are built from it in the
/// language the state speaks.
pub const WORKING_CHAT: &str = messages::chat_working_refusal(Language::En);

/// What Close chat answers a chat that is mid-turn: [`WORKING_CHAT`] with this
/// action's verb. The delete flow says the same sentence, ending in
/// "then delete it." (`chat_delete::working_child`).
pub fn close_working(language: Language) -> String {
    messages::close_working_refusal(language)
}

/// Applies the boot's working cap for every chat at once (S7).
pub(crate) fn set_working_cap(state: &mut AppState, cap: usize) {
    queue::set_cap(&mut state.chats, cap);
}

/// Records that the chat's child is up: the opening phase is over. For a
/// fresh child, the UI sends this only through the 20 s net for a child that
/// started but never speaks (its first event already clears the fold); an
/// already-live chat or a discarded start is confirmed at once, because no one
/// is waiting for the child any more.
pub(crate) fn opened(mut state: AppState, chat: &ChatId) -> AppState {
    state.chats.clear_opening(chat);
    state
}

/// Routes one chat's event to that chat and nothing else, and turns an
/// extension `notify` into the same notice the one-child path builds: the same
/// rule, the same levels, the same text and the same app-wide list.
///
/// The notice is not tied to the chat that raised it, deliberately: the app has
/// one notice list and the only chat a notice can name is the Restart of a death
/// (S3), so an extension's own words travel as the extension wrote them. A
/// background chat's message therefore never claims to come from the foreground
/// one (it carries no chat title at all), and two chats that announce the same
/// text still share one row, exactly as in the one-child shell.
pub(crate) fn apply_event(
    mut state: AppState,
    chat: ChatId,
    event: &RpcEvent,
    now_ms: Option<u64>,
) -> (AppState, Effects) {
    // The language of this run's own words, read before the chats borrow the
    // state: the fold words the one text it produces itself (0.2.0, S3).
    let language = state.language();
    let (commands, chat_commands) = state.chats.apply(language, &chat, event, now_ms);
    if let Some((level, text)) = notice_from(event) {
        push_notice(&mut state, level, text);
    }
    // A switch this chat's child answered after a failed turn is the fallback's
    // own news (model-fallback S3): the reply is the proof the chat moved, and
    // the sentence names from -> to and the cause. It travels whether or not the
    // chat is on screen, because it happened to that chat's model.
    if let RpcEvent::Response(response) = event {
        if let ("set_model", Ok(data)) = (response.command.as_str(), &response.outcome) {
            if let Some(text) = state.chats.take_fallback_notice(&chat, data, language) {
                push_notice(&mut state, NoticeLevel::Warning, text);
            }
        }
    }
    // The per-chat composer data (pwa-parity S6): every chat's own child
    // answers for THAT chat, whichever chat the window is on, so the phone can
    // read and change a chat's model and thinking level without moving the
    // desktop. The foreground chip below keeps its own fields as before.
    let foreground = state.chats.foreground().as_ref() == Some(&&chat);
    let mut extra: Vec<ChatCommand> = Vec::new();
    if let RpcEvent::Response(response) = event {
        match (&response.outcome, response.command.as_str()) {
            (Ok(data), "get_state") => {
                state.chats.set_thinking_level(
                    &chat,
                    data.get("thinkingLevel")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned),
                );
            }
            (Ok(data), "get_available_models") => {
                state.chats.set_models(&chat, chip::models_from(data));
            }
            (Ok(data), "get_available_thinking_levels") => {
                state
                    .chats
                    .set_thinking_levels(&chat, chip::thinking_levels_from(data));
            }
            // The levels belong to the model: after a switch ask this chat's
            // child again (the foreground branch below asks the same two).
            (Ok(_), "set_model") if !foreground => {
                extra.push(ChatCommand::Send {
                    chat: chat.clone(),
                    rpc: RpcCommand::GetState,
                });
                extra.push(ChatCommand::Send {
                    chat: chat.clone(),
                    rpc: RpcCommand::GetAvailableThinkingLevels,
                });
            }
            (Err(_), "set_thinking_level") => {
                state.chats.set_thinking_level(&chat, None);
            }
            _ => {}
        }
    }
    // The chip belongs to the foreground chat's child, so only its replies
    // fill the chip (0.1.11): the same parsing the one-child shell does.
    if foreground {
        if let RpcEvent::Response(response) = event {
            match (&response.outcome, response.command.as_str()) {
                (Ok(data), "set_model") => {
                    // The chip's new model owns the levels list and the
                    // current level: ask for both again (R3-002).
                    chip::apply_ok(&mut state, "set_model", data);
                    let chat_commands = vec![
                        ChatCommand::Send {
                            chat: chat.clone(),
                            rpc: RpcCommand::GetState,
                        },
                        ChatCommand::Send {
                            chat: chat.clone(),
                            rpc: RpcCommand::GetAvailableThinkingLevels,
                        },
                    ];
                    return (
                        state,
                        Effects {
                            commands,
                            chat_commands,
                        },
                    );
                }
                (Ok(data), command) => {
                    chip::apply_ok(&mut state, command, data);
                }
                (Err(error), command @ ("get_available_models" | "set_thinking_level")) => {
                    chip::apply_err(&mut state, command, error, &mut |state, text| {
                        push_notice(state, NoticeLevel::Error, text)
                    });
                }
                // A statistics read that fails is not news: the ask fires on
                // every settled turn, and a child that does not know the
                // command would end every turn with a notice (0.1.12, S5).
                (Err(_), "get_session_stats") => {}
                (Err(error), command) => {
                    let failure = messages::command_failed(state.language(), command, error);
                    push_notice(&mut state, NoticeLevel::Error, failure);
                }
            }
        }
    }
    let mut chat_commands = chat_commands;
    chat_commands.extend(extra);
    (
        state,
        Effects {
            commands,
            chat_commands,
        },
    )
}
