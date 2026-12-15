//! The history window (thread-navigation T1, S4): the rows the thread draws
//! switch from the session's tail to a window of it around one message the user
//! sent, and back to the tail.
//!
//! The window is a FROZEN slice of the session's rows: the artboard's stated
//! cost is that a turn streaming while the reader is in history keeps growing the
//! session and is NOT drawn into the window - it is drawn again on the way back.
//! Everything here is folded through the real holder and read off the slice the
//! web side receives: no child, no window and no file ever runs.

mod pump_seam;

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{decode_line, AssistantMessageEvent, Decoded, RpcEvent, RpcMessage};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{ChatItemView, ThreadWindowView, UiIntent};
use gentle_desk_lib::view::MESSAGES_PUSHED;
use serde_json::json;

const SESSION_PATH: &str = "/sessions/a.jsonl";
const OTHER_PATH: &str = "/sessions/b.jsonl";

/// Exchanges of the long session: 60 rows, so the tail starts at row 10.
const EXCHANGES: usize = 30;
/// Rows a window keeps above the message it is opened at: the top third of the
/// pushed window.
const LEAD: usize = MESSAGES_PUSHED / 3;

fn chat() -> ChatId {
    ChatId::of_session(SESSION_PATH)
}

/// The answer a chat's child gives to `get_messages`, one entry per message.
fn history(rows: &[(&str, &str)]) -> RpcEvent {
    let messages: Vec<serde_json::Value> = rows
        .iter()
        .map(|(role, text)| json!({ "role": role, "content": [{ "type": "text", "text": text }] }))
        .collect();
    let answer = json!({
        "type": "response",
        "command": "get_messages",
        "success": true,
        "data": { "messages": messages },
    })
    .to_string();
    match decode_line(&answer) {
        Decoded::Event(event) => event,
        _ => panic!("a `get_messages` answer is an event"),
    }
}

/// The stored chat `path` opened with a session of [`EXCHANGES`] exchanges, the
/// user first in every one, so row `n` is `msg-<n>`.
fn reopened(holder: &AppStateHolder, path: &str) {
    let chat = ChatId::of_session(path);
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    let mut rows: Vec<(String, String)> = Vec::new();
    for turn in 0..EXCHANGES {
        rows.push(("user".to_owned(), format!("turn {turn}")));
        rows.push(("assistant".to_owned(), format!("reply {turn}")));
    }
    let borrowed: Vec<(&str, &str)> = rows
        .iter()
        .map(|(role, text)| (role.as_str(), text.as_str()))
        .collect();
    holder.fold_input(Input::ChatEvent {
        chat,
        event: history(&borrowed),
    });
}

/// The holder with the long session open, the way reopening a chat leaves it.
fn long_session() -> AppStateHolder {
    let holder = AppStateHolder::default();
    reopened(&holder, SESSION_PATH);
    holder
}

/// One event of the long session's child, as the pump folds it.
fn event(chat: &ChatId, event: RpcEvent) -> Input {
    Input::ChatEvent {
        chat: chat.clone(),
        event,
    }
}

fn id_of(item: &ChatItemView) -> String {
    match item {
        ChatItemView::Message(message) => message.id.clone(),
        ChatItemView::Thinking(thinking) => thinking.id.clone(),
        ChatItemView::Tool(tool) => tool.id.clone(),
    }
}

/// Every id of the transcript list, oldest first.
fn row_ids(view: &gentle_desk_lib::contract::ViewState) -> Vec<String> {
    view.items.iter().map(id_of).collect()
}

/// Every text row's id in the transcript, oldest first.
fn text_ids(view: &gentle_desk_lib::contract::ViewState) -> Vec<String> {
    view.items
        .iter()
        .filter_map(|item| match item {
            ChatItemView::Message(message) => Some(message.id.clone()),
            ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
        })
        .collect()
}

/// The rows `start..=end` of the session, spelled the way a session of text rows
/// spells them.
fn rows(start: usize, end: usize) -> Vec<String> {
    (start..=end).map(|row| format!("msg-{row}")).collect()
}

fn show_at(holder: &AppStateHolder, message_id: &str) -> gentle_desk_lib::contract::ViewState {
    holder.dispatch(UiIntent::ShowThreadAt {
        chat_id: SESSION_PATH.to_owned(),
        message_id: message_id.to_owned(),
    })
}

#[test]
fn show_thread_at_draws_the_rows_around_a_message_the_tail_does_not_hold() {
    let holder = long_session();
    let tail = holder.view();
    assert!(
        !row_ids(&tail).contains(&"msg-0".to_owned()),
        "the head is not drawn"
    );

    let view = show_at(&holder, "msg-5");

    assert_eq!(
        row_ids(&view),
        rows(0, MESSAGES_PUSHED - 1),
        "a window of the session's own rows, around the message"
    );
    assert_eq!(
        text_ids(&view),
        rows(0, MESSAGES_PUSHED - 1),
        "the same rows in the text list"
    );
    assert_eq!(
        view.thread_window,
        Some(ThreadWindowView {
            at: "msg-5".to_owned(),
            first_row: 0,
            last_row: (MESSAGES_PUSHED - 1) as u32,
        }),
        "the slice says the drawn rows are not the tail"
    );
    assert_eq!(
        holder
            .view()
            .user_index
            .expect("the index is still there")
            .entries
            .len(),
        EXCHANGES,
        "the rail keeps every message the user sent, window or no window"
    );
}

#[test]
fn the_window_puts_the_message_it_was_opened_at_near_its_top_third() {
    let holder = long_session();

    let view = show_at(&holder, "msg-40");

    let expected = rows(40 - LEAD, EXCHANGES * 2 - 1);
    assert_eq!(row_ids(&view), expected);
    assert_eq!(
        row_ids(&view).iter().position(|id| id == "msg-40"),
        Some(LEAD),
        "the message lands LEAD rows into the window"
    );
    assert_eq!(
        view.thread_window,
        Some(ThreadWindowView {
            at: "msg-40".to_owned(),
            first_row: (40 - LEAD) as u32,
            last_row: (EXCHANGES * 2 - 1) as u32,
        })
    );
}

#[test]
fn show_thread_latest_returns_to_the_tail() {
    let holder = long_session();
    let tail = row_ids(&holder.view());
    let index = holder.view().user_index;
    let index = index.expect("the long session carries an index");

    let window = show_at(&holder, "msg-5");
    assert_ne!(row_ids(&window), tail, "the window is not the tail");

    let back = holder.dispatch(UiIntent::ShowThreadLatest {
        chat_id: SESSION_PATH.to_owned(),
    });

    assert_eq!(back.thread_window, None, "the thread is the tail again");
    assert_eq!(row_ids(&back), tail, "and draws exactly it");
    assert_eq!(
        text_ids(&back),
        (EXCHANGES * 2 - MESSAGES_PUSHED..EXCHANGES * 2)
            .map(|row| format!("msg-{row}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        holder.view().user_index,
        Some(index),
        "the index never moved"
    );
}

#[test]
fn a_chat_change_resets_the_thread_to_the_tail() {
    let holder = long_session();
    show_at(&holder, "msg-5");

    let other = holder.fold_input(Input::Intent(Intent::OpenChat(ChatId::of_session(
        OTHER_PATH,
    ))));
    assert_eq!(other.thread_window, None, "another chat has no window");

    reopened(&holder, SESSION_PATH);
    let back = holder.view();
    assert_eq!(
        back.thread_window, None,
        "coming back to the chat starts at the tail again"
    );
    assert_eq!(
        row_ids(&back),
        rows(EXCHANGES * 2 - MESSAGES_PUSHED, EXCHANGES * 2 - 1)
    );
}

#[test]
fn a_delta_during_a_window_changes_no_drawn_row_but_reaches_the_tail() {
    let holder = long_session();
    let window = show_at(&holder, "msg-20");
    assert_eq!(
        window
            .thread_window
            .as_ref()
            .map(|window| window.at.clone()),
        Some("msg-20".to_owned())
    );

    // A turn starts while the reader is in history: the session grows, the
    // window draws none of it.
    for next in [
        RpcEvent::MessageStart(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({ "role": "assistant", "content": [] }),
        }),
        RpcEvent::MessageUpdate(AssistantMessageEvent::TextDelta {
            content_index: 0,
            delta: "lo que llego mientras leia".to_owned(),
        }),
    ] {
        let last = holder.fold_input(event(&chat(), next));
        assert_eq!(last.items, window.items, "the window draws no delta");
        assert_eq!(last.thread_window, window.thread_window);
    }

    let back = holder.dispatch(UiIntent::ShowThreadLatest {
        chat_id: SESSION_PATH.to_owned(),
    });
    let streamed = back.items.iter().any(|item| {
        matches!(item, ChatItemView::Message(message) if message.text == "lo que llego mientras leia")
    });
    assert!(streamed, "the tail carries what arrived in the meantime");
}

#[test]
fn a_message_the_session_does_not_hold_selects_no_window() {
    let holder = long_session();
    let tail = holder.view();

    let view = show_at(&holder, "msg-999");

    assert_eq!(view.thread_window, None, "nothing to jump to, no window");
    assert_eq!(row_ids(&view), row_ids(&tail), "the tail is untouched");
}

#[test]
fn only_the_foreground_chats_window_opens() {
    let holder = long_session();
    reopened(&holder, OTHER_PATH);

    let view = holder.dispatch(UiIntent::ShowThreadAt {
        chat_id: SESSION_PATH.to_owned(),
        message_id: "msg-5".to_owned(),
    });
    assert_eq!(
        view.thread_window, None,
        "a window for a chat that is not on screen draws nothing"
    );

    reopened(&holder, SESSION_PATH);
    assert_eq!(
        holder.view().thread_window,
        None,
        "and it is not waiting for that chat either"
    );
}
