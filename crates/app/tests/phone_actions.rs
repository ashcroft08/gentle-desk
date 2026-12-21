//! The three actions the phone sends on behalf of one chat (phone-access S6 P2,
//! T4): a prompt, a stop, and the answer to a pending question.
//!
//! They exist because every intent of the desktop acts on the FOREGROUND chat,
//! which is exactly what the phone may not do: a phone that sent a prompt would
//! move the window to that chat, and the maintainer's rule is that the desktop
//! does not switch chats because the phone acted (T4). Each test therefore names
//! a chat that is NOT the foreground one and proves two things at once: the
//! effect reached the chat it named, and the foreground stayed where it was.
//!
//! The behaviour is the desktop's own, never a second copy of it: the queue of
//! `S7`, the one-turn-at-a-time rule of the composer, the stop that cancels a
//! waiting prompt, and the dialog the reducer drops the moment it is answered.

use gentle_app::{
    update_chats, AppState, ChatActivity, ChatCommand, ChatId, Effects, Input, Intent,
};
use gentle_core::rpc::{RpcCommand, RpcEvent, UiAnswer, UiRequest};

fn chat(name: &str) -> ChatId {
    ChatId::of_session(name)
}

/// One fold, from the state so far.
fn step(state: AppState, input: Input) -> (AppState, Effects) {
    update_chats(state, input)
}

/// A chat the app has open with a live child: the real UI sends `ChatOpened` the
/// moment the host answers an open.
fn open(state: AppState, chat: &ChatId) -> AppState {
    let (state, _) = step(state, Input::Intent(Intent::OpenChat(chat.clone())));
    let (state, _) = step(state, Input::ChatOpened { chat: chat.clone() });
    state
}

/// Two chats open, `a` in front and `b` behind it: the shape of every test here,
/// because "the phone acts on a chat that is not the one on screen" is the whole
/// point of the slice.
fn two_chats() -> AppState {
    let state = AppState::default();
    let state = open(state, &chat("b"));
    open(state, &chat("a"))
}

/// `name`'s chat starts a turn, the way a child's `agent_start` does.
fn working(state: AppState, name: &str) -> AppState {
    let (state, _) = step(
        state,
        Input::ChatEvent {
            chat: chat(name),
            event: RpcEvent::AgentStart,
        },
    );
    state
}

/// The reply lines of one chat, as the thread carries them.
fn said(state: &AppState, name: &str) -> Vec<String> {
    state
        .chats
        .state(&chat(name))
        .map(|chat| {
            chat.text_items()
                .map(|message| message.text.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The first pending dialog of `name`'s chat, if it waits on one.
fn asks_one(state: AppState, name: &str) -> AppState {
    let (state, _) = step(
        state,
        Input::ChatEvent {
            chat: chat(name),
            event: RpcEvent::UiRequest(UiRequest::Confirm {
                id: "ask-1".into(),
                title: "go on?".into(),
                message: "delete them?".into(),
                timeout: None,
            }),
        },
    );
    state
}

// ------------------------------------------------------------------- sending

#[test]
fn a_prompt_sent_to_a_named_chat_reaches_that_chat_and_not_the_one_on_screen() {
    let state = two_chats();

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "corré los tests".into(),
        }),
    );

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("b"),
            rpc: RpcCommand::Prompt {
                message: "corré los tests".into()
            },
        }],
        "the prompt goes to the chat the phone named, as its own child's command"
    );
    assert_eq!(
        said(&state, "b"),
        vec!["corré los tests".to_owned()],
        "and its user message is in that chat's thread"
    );
    assert_eq!(
        said(&state, "a"),
        Vec::<String>::new(),
        "nothing lands in the chat the window shows"
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&chat("a")),
        "and the desktop did not switch chats because the phone acted"
    );
}

#[test]
fn a_prompt_sent_to_a_working_chat_is_queued_for_that_chat() {
    let state = working(two_chats(), "b");

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "otra cosa".into(),
        }),
    );

    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "the running turn keeps its child; the prompt waits in the queue"
    );
    assert_eq!(
        said(&state, "b"),
        Vec::<String>::new(),
        "the waiting message stays out of that chat's thread until release"
    );
    assert_eq!(state.chats.queued_count(&chat("b")), 1);
    assert!(state.chats.is_queued(&chat("b")));
    assert_eq!(
        state.chats.activity(&chat("b")),
        Some(ChatActivity::Working),
        "the running turn keeps saying Working while the prompt waits (ui-polish S6)"
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&chat("a")),
        "and the desktop still did not switch chats"
    );
}

#[test]
fn a_prompt_sent_at_the_working_cap_waits_in_the_same_queue_the_desktop_uses() {
    // S7: over the cap nothing is lost and nothing is refused. The phone reaches
    // the desktop's own queue, not a queue of its own.
    let (state, _) = step(AppState::default(), Input::SetWorkingCap(1));
    let state = working(open(state, &chat("a")), "a");
    let state = open(state, &chat("b"));

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "esperá tu turno".into(),
        }),
    );

    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "the slot is taken, so nothing goes out yet"
    );
    assert_eq!(
        said(&state, "b"),
        Vec::<String>::new(),
        "the waiting message stays above the composer, not in the thread"
    );
    assert!(
        state.chats.is_queued(&chat("b")),
        "and the chat shows queued"
    );
    assert_eq!(state.chats.activity(&chat("b")), Some(ChatActivity::Queued));
}

#[test]
fn a_prompt_sent_to_a_chat_the_app_does_not_hold_changes_nothing() {
    let state = two_chats();
    let before = state.chats.ids().len();

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("no-existe"),
            text: "hola".into(),
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new());
    assert_eq!(
        state.chats.ids().len(),
        before,
        "a chat the app does not hold is never invented by a phone action"
    );
    assert_eq!(state.chats.state(&chat("no-existe")), None);
}

#[test]
fn a_prompt_sent_to_a_chat_whose_child_died_changes_nothing() {
    // The desktop's own rule (S3): nothing writes to a child that is gone. The
    // phone keeps it instead of growing a second answer.
    let (state, _) = step(
        two_chats(),
        Input::ChatClosed {
            chat: chat("b"),
            expected: false,
        },
    );

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "seguí".into(),
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new());
    assert_eq!(said(&state, "b"), Vec::<String>::new());
}

#[test]
fn a_prompt_sent_to_an_empty_text_changes_nothing() {
    let state = two_chats();

    let (state, effects) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "   ".into(),
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new());
    assert_eq!(said(&state, "b"), Vec::<String>::new());
}

// ------------------------------------------------------------------- stopping

#[test]
fn a_stop_of_a_named_chat_aborts_that_chat_and_not_the_one_on_screen() {
    let state = working(two_chats(), "b");

    let (state, effects) = step(state, Input::Intent(Intent::AbortChat(chat("b"))));

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("b"),
            rpc: RpcCommand::Abort,
        }],
        "the one command the desktop's Stop sends, for the chat the phone named"
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&chat("a")),
        "the desktop keeps the chat it was on"
    );
    assert_eq!(
        state.chats.activity(&chat("a")),
        Some(ChatActivity::Idle),
        "the chat in front was not running and is not touched"
    );
}

#[test]
fn a_stop_of_a_chat_that_is_not_working_sends_nothing() {
    let state = two_chats();

    let (state, effects) = step(state, Input::Intent(Intent::AbortChat(chat("b"))));
    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "a chat with no turn running has nothing to stop"
    );

    let (state, effects) = step(state, Input::Intent(Intent::AbortChat(chat("no-existe"))));
    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "and neither does a chat the app does not hold"
    );
    assert_eq!(state.chats.state(&chat("no-existe")), None);
}

#[test]
fn a_stop_of_a_chat_that_only_waits_for_a_slot_cancels_its_prompt() {
    // The desktop's Stop on a Queued chat cancels the queued prompt and sends
    // nothing to the child: no turn was started (S7).
    let (state, _) = step(AppState::default(), Input::SetWorkingCap(1));
    let state = working(open(state, &chat("a")), "a");
    let state = open(state, &chat("b"));
    let (state, _) = step(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat("b"),
            text: "en cola".into(),
        }),
    );
    assert!(state.chats.is_queued(&chat("b")));

    let (state, effects) = step(state, Input::Intent(Intent::AbortChat(chat("b"))));

    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "nothing is sent: the prompt never became a turn"
    );
    assert!(
        !state.chats.is_queued(&chat("b")),
        "and the queued prompt is gone"
    );
}

// ------------------------------------------------------------------ answering

#[test]
fn an_answer_of_a_named_chat_reaches_that_chats_dialog() {
    let state = asks_one(two_chats(), "b");
    assert_eq!(
        state.chats.activity(&chat("b")),
        Some(ChatActivity::NeedsAttention)
    );

    let (state, effects) = step(
        state,
        Input::Intent(Intent::AnswerDialogOf {
            chat: chat("b"),
            id: "ask-1".into(),
            answer: UiAnswer::Confirmed(true),
        }),
    );

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("b"),
            rpc: RpcCommand::UiResponse {
                id: "ask-1".into(),
                answer: UiAnswer::Confirmed(true),
            },
        }],
        "the child that asked is the one that is answered"
    );
    assert_eq!(
        state.chats.dialogs(&chat("b")).len(),
        0,
        "the dialog it answered is dropped, so a second answer reaches nothing"
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&chat("a")),
        "and the desktop is still where it was"
    );
}

#[test]
fn an_answer_naming_a_dialog_that_chat_never_raised_changes_nothing() {
    let state = asks_one(two_chats(), "b");

    let (state, effects) = step(
        state,
        Input::Intent(Intent::AnswerDialogOf {
            chat: chat("b"),
            id: "otra-pregunta".into(),
            answer: UiAnswer::Cancelled,
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new());
    assert_eq!(
        state.chats.dialogs(&chat("b")).len(),
        1,
        "the question the chat really waits on is still waiting"
    );

    // The SAME id asked of the chat that raised it answers; asked of a chat that
    // never raised it, it answers nothing.
    let (state, effects) = step(
        state,
        Input::Intent(Intent::AnswerDialogOf {
            chat: chat("a"),
            id: "ask-1".into(),
            answer: UiAnswer::Confirmed(true),
        }),
    );
    assert_eq!(
        effects.chat_commands,
        Vec::new(),
        "a dialog belongs to the chat that raised it"
    );
    assert_eq!(state.chats.dialogs(&chat("b")).len(), 1);
}

#[test]
fn an_answer_to_a_chat_the_app_does_not_hold_changes_nothing() {
    let state = asks_one(two_chats(), "b");

    let (state, effects) = step(
        state,
        Input::Intent(Intent::AnswerDialogOf {
            chat: chat("no-existe"),
            id: "ask-1".into(),
            answer: UiAnswer::Confirmed(true),
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new());
    assert_eq!(state.chats.state(&chat("no-existe")), None);
}

// ----------------------------------------------------------------- PRESERVE

#[test]
fn the_foreground_intents_the_desktop_sends_keep_acting_on_the_foreground() {
    // PRESERVE: the three intents above share the reducer code the desktop's own
    // prompt, stop and dialog answers run through, and the composer's path must be
    // exactly what it was.
    let state = two_chats();

    let (state, effects) = step(state, Input::Intent(Intent::SendPrompt("al frente".into())));
    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("a"),
            rpc: RpcCommand::Prompt {
                message: "al frente".into()
            },
        }],
        "the composer's own send lands in the foreground chat (a)"
    );

    let state = working(state, "a");
    let (state, effects) = step(state, Input::Intent(Intent::Abort));
    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("a"),
            rpc: RpcCommand::Abort,
        }],
        "the Stop button stops the foreground chat"
    );

    let state = asks_one(state, "a");
    let (state, effects) = step(
        state,
        Input::Intent(Intent::AnswerDialog {
            id: "ask-1".into(),
            answer: UiAnswer::Value("sí".into()),
        }),
    );
    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("a"),
            rpc: RpcCommand::UiResponse {
                id: "ask-1".into(),
                answer: UiAnswer::Value("sí".into()),
            },
        }],
        "the window's own answer reaches the foreground chat's dialog"
    );
    assert_eq!(state.chats.dialogs(&chat("a")).len(), 0);
}
