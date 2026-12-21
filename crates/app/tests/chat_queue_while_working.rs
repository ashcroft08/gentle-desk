//! Send while busy (S3, S4): a chat that is running a turn accepts a prompt
//! into the same per-chat FIFO queue the working cap uses, and dispatches it
//! automatically when its turn ends. Abort and a dead/closed chat drop the
//! waiting prompt instead of leaking it into a later release.

use gentle_app::{
    update_chats, AppState, ChatActivity, ChatCommand, ChatId, Effects, Input, Intent,
};
use gentle_core::rpc::{RpcCommand, RpcEvent};

fn chat(name: &str) -> ChatId {
    ChatId::of_session(name)
}

fn open(state: AppState, chat: &ChatId) -> AppState {
    let (state, _) = update_chats(state, Input::Intent(Intent::OpenChat(chat.clone())));
    let (state, _) = update_chats(state, Input::ChatOpened { chat: chat.clone() });
    state
}

fn working(state: AppState, chat: &ChatId) -> AppState {
    let (state, _) = update_chats(
        state,
        Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentStart,
        },
    );
    state
}

fn send(state: AppState, chat: &ChatId, text: &str) -> (AppState, Effects) {
    update_chats(
        state,
        Input::Intent(Intent::SendPromptTo {
            chat: chat.clone(),
            text: text.to_owned(),
        }),
    )
}

fn agent_end(state: AppState, chat: &ChatId) -> (AppState, Effects) {
    update_chats(
        state,
        Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentEnd { will_retry: None },
        },
    )
}

fn sends(effects: &Effects) -> Vec<(&ChatId, &str)> {
    effects
        .chat_commands
        .iter()
        .filter_map(|command| match command {
            ChatCommand::Send {
                chat,
                rpc: RpcCommand::Prompt { message },
            } => Some((chat, message.as_str())),
            _ => None,
        })
        .collect()
}

fn texts(state: &AppState, chat: &ChatId) -> Vec<String> {
    state
        .chats
        .state(chat)
        .map(|thread| {
            thread
                .text_items()
                .map(|message| message.text.clone())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_prompt_for_a_working_chat_waits_out_of_its_thread() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));

    let (state, effects) = send(state, &chat("a"), "seguí con esto");

    assert_eq!(
        sends(&effects),
        Vec::new(),
        "nothing is written to the child yet"
    );
    assert_eq!(
        texts(&state, &chat("a")),
        Vec::<String>::new(),
        "the waiting prompt stays above the composer, never in the transcript"
    );
    assert!(state.chats.is_queued(&chat("a")));
    assert_eq!(
        state.chats.activity(&chat("a")),
        Some(ChatActivity::Working),
        "the running turn keeps saying Working while a prompt waits in the queue (ui-polish S6)"
    );
}

#[test]
fn the_queued_prompt_goes_out_when_that_chats_turn_ends() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));
    let (state, _) = send(state, &chat("a"), "en espera");

    let (state, effects) = agent_end(state, &chat("a"));

    assert_eq!(
        sends(&effects),
        vec![(&chat("a"), "en espera")],
        "the queued prompt is dispatched when the current turn ends"
    );
    assert_eq!(
        texts(&state, &chat("a")),
        vec!["en espera".to_owned()],
        "the user row lands in the thread at release, not while it waits"
    );
    assert!(!state.chats.is_queued(&chat("a")));
    assert_eq!(
        state.chats.activity(&chat("a")),
        Some(ChatActivity::Working),
        "the dispatched prompt takes the slot at once"
    );
}

#[test]
fn a_queued_prompt_of_a_still_working_chat_is_skipped_for_an_eligible_older_one() {
    // Two chats working at once. B's prompt waits first, but B's turn is still
    // running when A's turn ends: A's own queued prompt is the oldest ELIGIBLE
    // one and must go out, while B's stays queued until B ends.
    let state = open(AppState::default(), &chat("a"));
    let state = open(state, &chat("b"));
    let state = working(state, &chat("a"));
    let state = working(state, &chat("b"));
    let (state, _) = send(state, &chat("b"), "b waits");
    let (state, _) = send(state, &chat("a"), "a waits");

    let (state, first) = agent_end(state, &chat("a"));

    assert_eq!(sends(&first), vec![(&chat("a"), "a waits")]);
    assert!(state.chats.is_queued(&chat("b")));

    let (state, second) = agent_end(state, &chat("b"));

    assert_eq!(sends(&second), vec![(&chat("b"), "b waits")]);
    assert!(!state.chats.is_queued(&chat("b")));
}

#[test]
fn a_queued_chat_takes_two_waiting_prompts_and_refuses_a_third() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));
    let (state, _) = send(state, &chat("a"), "primero");

    let (state, effects) = send(state, &chat("a"), "segundo");
    assert_eq!(sends(&effects), Vec::new());
    assert_eq!(state.chats.queued_count(&chat("a")), 2);
    assert_eq!(texts(&state, &chat("a")), Vec::<String>::new());

    let (state, effects) = send(state, &chat("a"), "tercero");
    assert_eq!(sends(&effects), Vec::new());
    assert_eq!(
        state.chats.queued_count(&chat("a")),
        2,
        "a third prompt is refused while two wait"
    );

    let (state, effects) = agent_end(state, &chat("a"));
    assert_eq!(sends(&effects), vec![(&chat("a"), "primero")]);
    assert_eq!(texts(&state, &chat("a")), vec!["primero".to_owned()]);
    assert_eq!(state.chats.queued_count(&chat("a")), 1);
}

#[test]
fn taking_a_waiting_prompt_back_leaves_the_queue_without_sending() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));
    let (state, _) = send(state, &chat("a"), "primero");
    let (state, _) = send(state, &chat("a"), "segundo");
    let (first_id, _) = state.chats.queued_prompts(&chat("a"))[0].clone();

    let (state, effects) = update_chats(
        state,
        Input::Intent(Intent::TakeQueuedPrompt {
            chat: chat("a"),
            id: first_id,
        }),
    );

    assert_eq!(effects.chat_commands, Vec::new(), "nothing is sent");
    let left: Vec<String> = state
        .chats
        .queued_prompts(&chat("a"))
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(left, vec!["segundo".to_owned()]);
    assert!(state.chats.is_queued(&chat("a")));
}

#[test]
fn aborting_a_working_chat_also_cancels_its_queued_prompt() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));
    let (state, _) = send(state, &chat("a"), "en espera");

    let (state, effects) = update_chats(state, Input::Intent(Intent::Abort));

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("a"),
            rpc: RpcCommand::Abort,
        }],
        "the running turn is stopped"
    );
    assert!(
        !state.chats.is_queued(&chat("a")),
        "and its wait is dropped"
    );
    let (_, later) = agent_end(state, &chat("a"));
    assert_eq!(sends(&later), Vec::new(), "nothing goes out after an abort");
}

#[test]
fn a_named_stop_of_a_working_chat_also_cancels_its_queued_prompt() {
    let state = working(open(AppState::default(), &chat("b")), &chat("b"));
    let (state, _) = send(state, &chat("b"), "en espera");

    let (state, effects) = update_chats(state, Input::Intent(Intent::AbortChat(chat("b"))));

    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: chat("b"),
            rpc: RpcCommand::Abort,
        }]
    );
    assert!(!state.chats.is_queued(&chat("b")));
}

#[test]
fn a_working_chat_whose_child_dies_drops_its_queued_prompt() {
    let state = working(open(AppState::default(), &chat("a")), &chat("a"));
    let (state, _) = send(state, &chat("a"), "no se envía");

    let (state, _) = update_chats(
        state,
        Input::ChatClosed {
            chat: chat("a"),
            expected: false,
        },
    );

    assert_eq!(state.chats.activity(&chat("a")), Some(ChatActivity::Ended));
    assert!(!state.chats.is_queued(&chat("a")));
    let (_, later) = agent_end(state, &chat("a"));
    assert_eq!(sends(&later), Vec::new());
}

#[test]
fn closing_a_queued_chat_drops_its_prompt_without_leaking_it() {
    // One working slot makes B queue for the cap; closing B must take its
    // waiting prompt with it, so A's later turn end sends nothing to B.
    let (state, _) = update_chats(AppState::default(), Input::SetWorkingCap(1));
    let state = working(open(state, &chat("a")), &chat("a"));
    let state = open(state, &chat("b"));
    let (state, _) = send(state, &chat("b"), "b waits");
    assert!(state.chats.is_queued(&chat("b")));

    let (state, _) = update_chats(state, Input::Intent(Intent::CloseChat(chat("b"))));
    assert!(!state.chats.is_queued(&chat("b")));

    let (state, effects) = agent_end(state, &chat("a"));
    assert_eq!(sends(&effects), Vec::new());
    assert_eq!(state.chats.state(&chat("b")), None);
}
