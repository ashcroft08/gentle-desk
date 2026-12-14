//! Opening a stored session as a chat in the BACKGROUND (phone-sessions S4, L3).
//!
//! `OpenChat` is the desktop's own open and it always moves the window: the chat
//! becomes the foreground one, the helper panel's selection goes and the chip's
//! data is forgotten. That is exactly what a phone may NOT cause (L3: «Se abre en
//! segundo plano»), so the background open is an intent of its own, and the rules
//! this file pins are the ones that make it safe to use from the phone:
//!
//! - it asks the host for the chat's child and marks the chat Opening, because a
//!   start takes seconds;
//! - the desktop keeps the chat it was on, and the chat the window is on keeps its
//!   mark and its finished-unread state;
//! - it is IDEMPOTENT: a chat the app already holds with a live child answers no
//!   command at all, which is what keeps two rapid taps (or a tap on a session the
//!   desktop just opened) from starting a second child;
//! - a chat whose child is GONE is reopened, like the desktop's own open: the
//!   session travels on the command line and the fresh child is `--session`'s.

use gentle_app::{
    update_chats, AppState, ChatActivity, ChatCommand, ChatId, Effects, Input, Intent,
};

fn chat(name: &str) -> ChatId {
    ChatId::of_session(name)
}

fn open(state: AppState, name: &str) -> (AppState, Effects) {
    update_chats(state, Input::Intent(Intent::OpenChat(chat(name))))
}

fn opened(state: AppState, name: &str) -> AppState {
    update_chats(state, Input::ChatOpened { chat: chat(name) }).0
}

fn background(state: AppState, name: &str) -> (AppState, Effects) {
    update_chats(
        state,
        Input::Intent(Intent::OpenChatInBackground(chat(name))),
    )
}

/// The desktop's state: `a` open, confirmed, in front and running a turn, with a
/// helper's thread open in the panel, so a background open has something to leave
/// alone.
fn front(state: AppState) -> AppState {
    let (state, _) = open(state, "a");
    let state = opened(state, "a");
    let (state, _) = update_chats(state, Input::Intent(Intent::SendPrompt("hola".into())));
    let (mut state, _) = update_chats(
        state,
        Input::ChatEvent {
            chat: chat("a"),
            event: gentle_core::rpc::RpcEvent::AgentStart,
        },
    );
    state.selected_helper = Some("task-1".to_owned());
    state
}

#[test]
fn a_background_open_asks_for_the_child_and_brings_nothing_to_the_front() {
    let (state, effects) = background(AppState::default(), "b");

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::OpenProcessBackground { chat: chat("b") }],
        "the one command the desktop's own open asks for"
    );
    assert_eq!(
        state.chats.activity(&chat("b")),
        Some(ChatActivity::Opening),
        "a start takes seconds, so the chat says it is coming up"
    );
    assert_eq!(
        state.chats.foreground(),
        None,
        "nothing came to the front: this is not the desktop's open"
    );
}

#[test]
fn the_window_keeps_the_chat_it_was_on_and_that_chat_keeps_its_mark() {
    let state = front(AppState::default());
    assert_eq!(
        state.chats.activity(&chat("a")),
        Some(ChatActivity::Working),
        "the desktop has a turn running on the chat it is on"
    );
    let models = state.models.clone();

    let (state, effects) = background(state, "b");

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::OpenProcessBackground { chat: chat("b") }],
        "the session's child is started, and only that one"
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&chat("a")),
        "the window is still where the user left it"
    );
    assert_eq!(
        state.chats.activity(&chat("a")),
        Some(ChatActivity::Working),
        "the turn of the chat on screen is not disturbed"
    );
    assert_eq!(
        state.selected_helper.as_deref(),
        Some("task-1"),
        "the panel's selection belongs to the chat on screen"
    );
    assert_eq!(
        state.models, models,
        "the chip belongs to the chat on screen and is not cleared behind it"
    );
}

#[test]
fn a_chat_the_app_already_holds_with_a_live_child_is_no_second_start() {
    let (state, _) = background(AppState::default(), "b");
    let state = opened(state, "b");

    for also_after in [false, true] {
        let (state_after, effects) = if also_after {
            // The chat the window is on is opened again in the background: same
            // rule, and the foreground does not move either.
            let (state, _) = open(state.clone(), "a");
            background(state, "b")
        } else {
            background(state.clone(), "b")
        };

        assert_eq!(
            effects.chat_commands,
            Vec::new(),
            "a chat with a child is already open: no second child (idempotence)"
        );
        assert_eq!(
            state_after.chats.activity(&chat("b")),
            Some(ChatActivity::Idle),
            "and its mark is what it was"
        );
    }
}

#[test]
fn a_chat_whose_child_is_gone_is_reopened_in_the_background() {
    let (state, _) = background(AppState::default(), "b");
    let state = opened(state, "b");
    let state = update_chats(
        state,
        Input::ChatClosed {
            chat: chat("b"),
            expected: false,
        },
    )
    .0;
    assert_eq!(
        state.chats.activity(&chat("b")),
        Some(ChatActivity::Ended),
        "the child died"
    );

    let (state, effects) = background(state, "b");

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::OpenProcessBackground { chat: chat("b") }],
        "the desktop's own reopen rule: a fresh child through --session"
    );
    assert_eq!(
        state.chats.activity(&chat("b")),
        Some(ChatActivity::Opening)
    );
    assert_eq!(state.chats.foreground(), None);
}

#[test]
fn a_background_open_of_a_chat_already_in_front_keeps_it_in_front() {
    // Not the desktop's state changer: a chat the window is on stays exactly the
    // chat the window is on, and its opener does not toggle anything.
    let state = front(AppState::default());

    let (state, _) = background(state, "a");

    assert_eq!(state.chats.foreground(), Some(&chat("a")));
}
