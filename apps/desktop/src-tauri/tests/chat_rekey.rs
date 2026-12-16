//! A chat started from New session takes the stored chat its own child reports
//! (composer-dock L12, and the iced shell's `on_chat` did it): the `get_state`
//! reply names the session file the child opened, and from then on the chat IS
//! that session's chat.
//!
//! Without it the chat keeps the `new-N` name no sidebar row carries, so the row
//! of a chat working in the background had no mark to draw and the user had to
//! open it to find out whether it was still running (the maintainer,
//! 2026-12-13). Everything below is the production path: the pump the window
//! runs, a real `ChatRuntime` over a host that starts no process, and the slices
//! it pushes.

mod pump_seam;

use std::sync::Arc;

use pump_seam::{assistant_message, closed, event_at, state_reply, stderr, stub_runtime, Pump};

use gentle_app::{ChatCommand, ChatId};
use gentle_core::rpc::{RpcEvent, RpcResponse};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{
    ChatActivityMark, ChatActivityView, MessageRole, UiIntent, ViewState,
};
use gentle_runtime::chat_runtime::ChatRuntime;

/// The session path the child reports: the row the sidebar draws this chat in.
const STORED: &str = "/sessions/one.jsonl";

/// The workspace the new chat was started in (the folder its chip names).
const FOLDER: &str = "C:/dev/wsp";

/// What every fixture here starts from: a chat from New session, opened through
/// the reducer's own intent, with the runtime's key registered for it the way
/// the shell's executor does when it starts the child.
fn new_chat() -> (Arc<AppStateHolder>, ChatId, Arc<ChatRuntime>) {
    let holder = Arc::new(AppStateHolder::default());
    let (view, _commands) = holder.dispatch_commands(UiIntent::NewChatInWorkspace {
        path: FOLDER.to_owned(),
    });
    let text = view.foreground_chat.expect("a new chat is in front");
    let chat = ChatId::of_text(&text).expect("the id Rust just allocated");
    assert!(chat.session_path().is_none(), "a new chat has no file yet");

    let runtime = stub_runtime();
    let opened = runtime.execute(ChatCommand::OpenProcess { chat: chat.clone() });
    assert!(
        matches!(opened, gentle_runtime::chat_runtime::Outcome::Opened { .. }),
        "the stub host starts a child: {opened:?}"
    );
    (holder, chat, runtime)
}

/// The one working mark the sidebar reads, as `ViewState.activity` carries it.
fn working(id: &str) -> Vec<ChatActivityView> {
    vec![ChatActivityView {
        chat_id: id.to_owned(),
        activity: ChatActivityMark::Working,
    }]
}

/// The last slice the pump pushed, which is the state the window would draw.
fn last(pushed: &[ViewState]) -> &ViewState {
    pushed.last().expect("the pump pushed one slice per event")
}

#[test]
fn a_new_chat_keeps_its_fresh_mark_through_the_rekey_until_its_first_own_row() {
    let (holder, fresh, runtime) = new_chat();
    assert!(holder.view().foreground_fresh, "a new chat starts fresh");

    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));
    pump.send(state_reply(&fresh, STORED));
    let pushed = pump.finish();

    let stored = ChatId::of_session(STORED);
    let rekeyed = last(&pushed);
    assert_eq!(rekeyed.foreground_chat.as_deref(), Some(stored.as_str()));
    assert!(rekeyed.items.is_empty(), "the rekeyed chat has no row yet");
    assert!(
        rekeyed.foreground_fresh,
        "the rekey keeps the fresh mark, so the hero stays until the first row"
    );

    let after_row = holder.dispatch(UiIntent::SendPrompt {
        text: "hola".to_owned(),
    });
    assert_eq!(after_row.items.len(), 1, "the user's message is a row");
    assert!(
        !after_row.foreground_fresh,
        "the first own row drops the fresh mark"
    );
}

#[test]
fn a_new_chat_that_reports_its_session_file_takes_the_id_its_row_carries() {
    let (holder, fresh, runtime) = new_chat();
    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));

    // The turn the user started before switching away, then the child's own
    // answer to `get_state`, which is what names the session file.
    for converted in assistant_message(&fresh, "working on it") {
        pump.send(converted);
    }
    pump.send(event_at(&fresh, RpcEvent::AgentStart, 10));
    pump.send(state_reply(&fresh, STORED));
    let pushed = pump.finish();

    let stored = ChatId::of_session(STORED);
    let view = last(&pushed);
    assert_eq!(
        view.foreground_chat.as_deref(),
        Some(stored.as_str()),
        "the chat is the stored chat from its child's reply on"
    );
    // The row the sidebar draws is the session path, and the mark names the
    // chat by Rust's id: this is the pair `marksByRow` joins (sessions/rows.ts).
    assert_eq!(view.activity, working(stored.as_str()));
    assert_eq!(view.open_chats, 1, "one chat, never two");
    // The thread the user watched is still there, under the new name.
    let messages: Vec<&gentle_desk_lib::contract::MessageView> = view
        .items
        .iter()
        .filter_map(|item| match item {
            gentle_desk_lib::contract::ChatItemView::Message(message) => Some(message),
            _ => None,
        })
        .collect();
    assert!(
        messages.iter().any(
            |message| message.role == MessageRole::Assistant && message.text == "working on it"
        ),
        "the rekey keeps the chat's thread: {:?}",
        messages
    );
    // And the folder its composer names travelled with it (composer-dock L12).
    assert_eq!(
        view.foreground_folder
            .as_ref()
            .map(|folder| folder.name.as_str()),
        Some("wsp"),
        "the chip keeps naming the workspace's folder"
    );
}

#[test]
fn a_stderr_line_and_a_close_translated_before_the_move_land_on_the_stored_chat() {
    // The child says two things under the name it had a moment ago, and the pump
    // folds them after the move (the translator converts on its own thread). They
    // belong to the STORED chat: folded under the old id they would CREATE an
    // entry for it - a ghost chat in the open count, a death notice naming an id
    // nobody sees - and the close would never reach the chat it is about, which
    // would keep its working mark, its slot and its queued prompt for good.
    let (holder, fresh, runtime) = new_chat();
    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));

    pump.send(event_at(&fresh, RpcEvent::AgentStart, 10));
    pump.send(state_reply(&fresh, STORED));
    pump.send(stderr(&fresh, "the provider said no"));
    pump.send(closed(&fresh, false));
    let pushed = pump.finish();

    let after_stderr = &pushed[pushed.len() - 2];
    assert_eq!(
        after_stderr.open_chats, 1,
        "a stderr line of the stored chat opens no second chat"
    );

    let stored = ChatId::of_session(STORED);
    let view = last(&pushed);
    assert_eq!(
        view.open_chats, 1,
        "the close lands on the chat it is about"
    );
    assert_eq!(
        view.activity,
        vec![ChatActivityView {
            chat_id: stored.as_str().to_owned(),
            activity: ChatActivityMark::Ended,
        }],
        "the stored chat is ended, not still working under a ghost"
    );
    assert!(
        view.notices
            .iter()
            .all(|notice| !notice.text.contains("new-")),
        "no notice names the id the chat left: {:?}",
        view.notices
    );
    assert!(
        view.notices
            .iter()
            .any(|notice| notice.text.contains("one.jsonl")),
        "the death notice names the chat's own session: {:?}",
        view.notices
    );
}

#[test]
fn a_rekey_the_host_refuses_leaves_the_chat_where_it_was() {
    // The stored key is taken: another child already runs under that session
    // file. Moving this chat would make two children one name in the app while
    // the host keeps them apart, so nothing moves - the pump folds no
    // `ChatRekeyed` at all and the chat keeps the id its child answers on.
    let (holder, fresh, runtime) = new_chat();
    let stored = ChatId::of_session(STORED);
    let opened = runtime.execute(ChatCommand::OpenProcess {
        chat: stored.clone(),
    });
    assert!(
        matches!(opened, gentle_runtime::chat_runtime::Outcome::Opened { .. }),
        "the stub host starts the other child: {opened:?}"
    );

    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));
    pump.send(event_at(&fresh, RpcEvent::AgentStart, 10));
    pump.send(state_reply(&fresh, STORED));
    let pushed = pump.finish();

    let view = last(&pushed);
    assert_eq!(
        view.foreground_chat.as_deref(),
        Some(fresh.as_str()),
        "a move the host refused is no move at all"
    );
    assert_eq!(view.open_chats, 1);
    assert_eq!(view.activity, working(fresh.as_str()));
    assert!(
        pushed
            .iter()
            .all(|slice| slice.foreground_chat.as_deref() != Some(STORED)),
        "the app never takes an id the host did not move the child to"
    );
}

#[test]
fn a_new_chat_whose_child_names_no_session_file_keeps_its_new_id() {
    let (holder, fresh, runtime) = new_chat();
    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));

    pump.send(event_at(&fresh, RpcEvent::AgentStart, 10));
    // Any other reply, and a `get_state` reply without a file: neither names a
    // session, so nothing moves.
    pump.send(event_at(
        &fresh,
        RpcEvent::Response(RpcResponse {
            id: None,
            command: "get_state".to_owned(),
            outcome: Ok(serde_json::json!({ "sessionId": "s" })),
        }),
        11,
    ));
    let pushed = pump.finish();

    let view = last(&pushed);
    assert_eq!(view.foreground_chat.as_deref(), Some(fresh.as_str()));
    assert_eq!(view.activity, working(fresh.as_str()));
    assert_eq!(view.open_chats, 1);
}

#[test]
fn a_second_reply_that_names_the_same_file_moves_nothing_again() {
    let (holder, fresh, runtime) = new_chat();
    let pump = Pump::start_over(&holder, Some(Arc::clone(&runtime)));

    pump.send(event_at(&fresh, RpcEvent::AgentStart, 10));
    pump.send(state_reply(&fresh, STORED));
    pump.send(state_reply(&fresh, STORED));
    let pushed = pump.finish();

    let stored = ChatId::of_session(STORED);
    let view = last(&pushed);
    assert_eq!(view.foreground_chat.as_deref(), Some(stored.as_str()));
    assert_eq!(
        view.activity,
        working(stored.as_str()),
        "one entry for one chat: the row is never doubled"
    );
    assert_eq!(view.open_chats, 1, "the old identity is gone, not kept");
    let moved_at = pushed
        .iter()
        .position(|slice| slice.foreground_chat.as_deref() == Some(stored.as_str()))
        .expect("the reply moves the chat");
    assert!(
        pushed[moved_at..]
            .iter()
            .all(|slice| slice.foreground_chat.as_deref() != Some(fresh.as_str())),
        "the new id never comes back once the chat moved"
    );
}
