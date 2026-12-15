//! The user-message index the thread's rail draws (thread-navigation T1, S2):
//! one entry per message the USER sent in this chat's session, all of them -
//! never only the drawn tail - with the row each one occupies in the very row
//! sequence the thread draws, and the session's total row count.
//!
//! Everything here is folded through the real holder and read off the slice the
//! web side receives: no child, no window and no file is ever started, so what
//! is asserted is the push itself.

mod pump_seam;

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{decode_line, AssistantMessageEvent, Decoded, RpcEvent, RpcMessage};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{ChatItemView, UiIntent, UserIndexEntryView};
use gentle_desk_lib::view::user_index::FIRST_LINE_MAX_CHARS;
use gentle_desk_lib::view::MESSAGES_PUSHED;
use serde_json::json;

use pump_seam::{assistant_message, open_stored};

const SESSION_PATH: &str = "/sessions/a.jsonl";

/// How many exchanges the long session holds: twice the pushed tail's rows, so
/// the head of it is outside what the thread draws and the index still covers it.
const EXCHANGES: usize = 30;

fn chat() -> ChatId {
    ChatId::of_session(SESSION_PATH)
}

/// The answer a chat's child gives to `get_messages`: one entry per message, the
/// role and the text exactly as given.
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

/// A session of [`EXCHANGES`] exchanges, the user first in every one: the rows
/// alternate user, assistant, from row 0.
fn long_session() -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for turn in 0..EXCHANGES {
        rows.push(("user".to_owned(), format!("turn {turn}")));
        rows.push(("assistant".to_owned(), format!("reply {turn}")));
    }
    rows
}

/// The holder with a STORED chat opened and its child's history folded, the way
/// reopening a chat in this app reaches it: the thread is the session's rows and
/// the push draws only the tail of them.
fn reopened(rows: &[(String, String)]) -> AppStateHolder {
    let holder = AppStateHolder::default();
    holder.fold_input(Input::Intent(Intent::OpenChat(chat())));
    holder.fold_input(Input::ChatOpened { chat: chat() });
    let borrowed: Vec<(&str, &str)> = rows
        .iter()
        .map(|(role, text)| (role.as_str(), text.as_str()))
        .collect();
    holder.fold_input(Input::ChatEvent {
        chat: chat(),
        event: history(&borrowed),
    });
    holder
}

/// The id of one drawn row, whichever shape it has.
fn id_of(item: &ChatItemView) -> String {
    match item {
        ChatItemView::Message(message) => message.id.clone(),
        ChatItemView::Thinking(thinking) => thinking.id.clone(),
        ChatItemView::Tool(tool) => tool.id.clone(),
    }
}

#[test]
fn the_index_names_every_user_message_including_the_rows_outside_the_tail() {
    let holder = reopened(&long_session());

    let view = holder.view();
    assert_eq!(
        view.items.len(),
        MESSAGES_PUSHED,
        "precondition: the drawn thread is the tail"
    );
    let index = view
        .user_index
        .expect("a chat with rows carries its user-message index");
    assert_eq!(
        index.rows,
        (EXCHANGES * 2) as u32,
        "the session's total row count"
    );
    assert_eq!(
        index.entries.len(),
        EXCHANGES,
        "one entry per message the user sent"
    );
    for (turn, entry) in index.entries.iter().enumerate() {
        let row = turn * 2;
        assert_eq!(entry.id, format!("msg-{row}"), "the row's own id");
        assert_eq!(entry.row, row as u32, "its position in the drawn rows");
        assert_eq!(entry.first_line, format!("turn {turn}"));
    }
    let drawn: Vec<String> = view.items.iter().map(id_of).collect();
    assert!(
        !drawn.contains(&index.entries[0].id),
        "precondition: the first user message is NOT in the pushed tail"
    );
}

#[test]
fn a_first_line_is_the_first_non_empty_line_trimmed_and_capped() {
    let long = "x".repeat(FIRST_LINE_MAX_CHARS * 3);
    let holder = reopened(&[
        (
            "user".to_owned(),
            "\n   \n  hola mundo  \nsegunda linea\n".to_owned(),
        ),
        ("assistant".to_owned(), "ok".to_owned()),
        ("user".to_owned(), long.clone()),
    ]);

    let view = holder.view();
    let index = view.user_index.expect("the thread carries an index");
    assert_eq!(
        index.entries[0].first_line, "hola mundo",
        "the first line that holds something, trimmed"
    );
    let capped = &index.entries[1].first_line;
    assert_eq!(
        capped.chars().count(),
        FIRST_LINE_MAX_CHARS + 1,
        "cut at the cap, plus the mark that says it was cut"
    );
    assert!(capped.ends_with('…'), "a cut line says so");
    assert_eq!(
        &capped[..capped.len() - '…'.len_utf8()],
        &long[..FIRST_LINE_MAX_CHARS],
        "and what it keeps is the head of the line"
    );
}

#[test]
fn a_new_row_moves_the_scale_and_the_entries_only_when_the_user_spoke() {
    let holder = reopened(&long_session());
    let before = holder
        .view()
        .user_index
        .expect("the thread carries an index");

    // A turn opens: one row is appended, and no message of the user's is made.
    let opened = holder.fold_input(gentle_app::Input::ChatEvent {
        chat: chat(),
        event: RpcEvent::MessageStart(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({ "role": "assistant", "content": [] }),
        }),
    });
    let opened = opened.user_index.expect("the index is still there");
    assert_eq!(opened.entries, before.entries, "no user message was sent");
    assert_eq!(opened.rows, before.rows + 1, "a row was appended");
    assert_ne!(
        opened.revision, before.revision,
        "a moved scale bumps the revision"
    );

    // Every delta of the open message leaves the index untouched: its push
    // omits it and the held index stays the one the row open sent.
    for delta in ["una ", "respuesta ", "larga"] {
        let view = holder.fold_input(gentle_app::Input::ChatEvent {
            chat: chat(),
            event: RpcEvent::MessageUpdate(AssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: delta.to_owned(),
            }),
        });
        assert!(
            view.user_index.is_none(),
            "a delta appends no row and no entry, so the index is omitted"
        );
        assert_eq!(
            holder.view().user_index.as_ref(),
            Some(&opened),
            "the held index stays the same"
        );
    }
}

#[test]
fn sending_a_prompt_extends_the_index_of_a_chat_that_ran_here() {
    let (holder, _chat) = open_stored();

    let first = holder.dispatch(UiIntent::SendPrompt {
        text: "primer pedido\ncon una segunda linea".to_owned(),
    });
    let index = first.user_index.expect("the thread carries an index");
    assert_eq!(index.rows, 1);
    assert_eq!(
        index.entries,
        vec![UserIndexEntryView {
            id: "msg-0".to_owned(),
            first_line: "primer pedido".to_owned(),
            row: 0,
        }]
    );

    let second = holder.dispatch(UiIntent::SendPrompt {
        text: "otro pedido".to_owned(),
    });
    let index = second.user_index.expect("the thread carries an index");
    assert_eq!(index.rows, 2);
    assert_eq!(index.entries.len(), 2, "both messages the user sent");
    assert_eq!(
        index.entries[1],
        UserIndexEntryView {
            id: "msg-1".to_owned(),
            first_line: "otro pedido".to_owned(),
            row: 1,
        }
    );
}

#[test]
fn the_default_push_keeps_the_transcript_window_of_rows() {
    // `items` is the last MESSAGES_PUSHED rows of ANY kind, and the only list
    // the push carries since stream-perf S3 dropped the duplicate text list.
    let (holder, _chat) = open_stored();
    let chat = chat();
    let mut rows: Vec<(&str, &str)> = Vec::new();
    for _turn in 0..EXCHANGES {
        rows.push(("user", "pregunta"));
        rows.push(("assistant", "respuesta"));
    }
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: history(&rows),
    });
    // A reasoning block open at the end: it takes the place of the oldest text
    // row the window can no longer fit.
    let view = holder.fold_input(Input::ChatEvent {
        chat,
        event: RpcEvent::MessageUpdate(AssistantMessageEvent::ThinkingStart { content_index: 0 }),
    });

    assert_eq!(
        view.items.len(),
        MESSAGES_PUSHED,
        "the transcript list is a window of ROWS: the reasoning block took the \
         place of the oldest text row it can no longer fit"
    );
    assert!(
        matches!(view.items.last(), Some(ChatItemView::Thinking(_))),
        "and the open block is the row the thread draws last"
    );
    let last_text = view.items.iter().rev().find_map(|item| match item {
        ChatItemView::Message(message) => Some(message.text.as_str()),
        ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
    });
    assert_eq!(
        last_text,
        Some("respuesta"),
        "the last text row in the transcript window is the last message"
    );
}

#[test]
fn the_default_push_is_still_the_tail_with_no_window() {
    let view = reopened(&long_session()).view();

    assert_eq!(
        view.thread_window, None,
        "nothing asked for a history window"
    );
    let expected: Vec<String> = (EXCHANGES * 2 - MESSAGES_PUSHED..EXCHANGES * 2)
        .map(|row| format!("msg-{row}"))
        .collect();
    assert_eq!(
        view.items.iter().map(id_of).collect::<Vec<_>>(),
        expected,
        "the last MESSAGES_PUSHED rows, oldest first"
    );
}

#[test]
fn the_index_is_sent_on_the_first_push_and_only_when_it_changes() {
    let holder = AppStateHolder::default();
    let chat = chat();
    let first = holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    assert!(
        first.user_index.is_some(),
        "the first push of a chat carries its index"
    );
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });

    let prompted = holder.fold_input(Input::Intent(Intent::SendPrompt("hola".to_owned())));
    let sent = prompted
        .user_index
        .expect("a user message changes the index, so it is sent");
    assert_eq!(sent.entries.len(), 1);
    assert_eq!(sent.entries[0].first_line, "hola");

    let mut turn = assistant_message(&chat, "hello");
    let opened = match turn.remove(0) {
        gentle_runtime::chat_runtime::Converted::Input(input) => holder.fold_input(input),
        _ => panic!("the seam's turn is made of inputs"),
    };
    assert!(
        opened.user_index.is_some(),
        "a new row moves the session scale, so the index changes"
    );
    let delta = match turn.remove(0) {
        gentle_runtime::chat_runtime::Converted::Input(input) => holder.fold_input(input),
        _ => panic!("the seam's turn is made of inputs"),
    };
    assert!(
        delta.user_index.is_none(),
        "a delta that leaves the index alone omits it instead of cloning it"
    );
}

#[test]
fn a_chat_switch_sends_the_new_chats_index() {
    let (holder, first_chat) = open_stored();
    holder.fold_input(Input::Intent(Intent::SendPrompt("hola".to_owned())));

    let other = ChatId::of_session("/sessions/b.jsonl");
    holder.fold_input(Input::Intent(Intent::OpenChat(other.clone())));
    holder.fold_input(Input::ChatOpened { chat: other });
    holder.fold_input(Input::Intent(Intent::SendPrompt(
        "the other one".to_owned(),
    )));

    let back = holder.fold_input(Input::Intent(Intent::OpenChat(first_chat)));
    let index = back
        .user_index
        .expect("a chat switch sends the new chat's index");
    assert_eq!(index.entries.len(), 1);
    assert_eq!(index.entries[0].first_line, "hola");
}

#[test]
fn the_final_state_of_a_burst_holds_the_right_index() {
    let (holder, chat) = open_stored();
    holder.fold_input(Input::Intent(Intent::SendPrompt("hola".to_owned())));

    let pump = pump_seam::Pump::start(&holder);
    for converted in pump_seam::assistant_turn(&chat, "una respuesta") {
        pump.send(converted);
    }
    let pushed = pump.finish();
    assert!(
        pushed.iter().any(|view| view.user_index.is_none()),
        "some pushes of the burst omit the unchanged index"
    );

    // What the web holds is the last index it was sent; it must equal the
    // complete index the holder has after the burst.
    let mut held = None;
    for view in &pushed {
        if let Some(index) = &view.user_index {
            held = Some(index.clone());
        }
    }
    let final_index = holder
        .view()
        .user_index
        .expect("the final state carries the right index");
    assert_eq!(
        held.as_ref(),
        Some(&final_index),
        "the held index after the burst is the final index"
    );
    assert_eq!(final_index.entries.len(), 1);
    assert_eq!(final_index.entries[0].first_line, "hola");
    assert_eq!(final_index.rows, 2, "the user row and the assistant row");
}
