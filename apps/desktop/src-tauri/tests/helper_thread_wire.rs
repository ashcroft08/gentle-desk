//! The WIRE shape of an agent's thread: the JSON the web side really reads.
//!
//! `HelperThreadItemView` is internally tagged (`#[serde(tag = "kind")]`), so a
//! thought and a tool call cross the contract as FLAT objects - `{ kind, id, text,
//! streaming, duration_ms }` and `{ kind, id, tool_name, args, … }` - not as the
//! chat's `{ kind, data }` pair. A drift there draws nothing on screen while every
//! Rust-side type check still passes, so the flat shape is asserted here, on the
//! very JSON `apps/desktop/src/helpers/HelperThread.svelte` reads.
//!
//! The frame is the projection `gentle-pi` publishes (`projectThreadItem`): no
//! `callId` on a tool item and `args` stringified.

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::{RpcEvent, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::UiIntent;
use serde_json::{json, Value};

const SESSION_PATH: &str = "/sessions/a.jsonl";

fn fold(holder: &AppStateHolder, chat: &ChatId, event: RpcEvent) {
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event,
    });
}

/// The `setWidget` request carrying one published activity frame.
fn widget(tasks: Value) -> RpcEvent {
    let lines = json!({
        "schema": "gentle-agents.activity/v1",
        "summary": {"running": 0, "queued": 0, "waiting": 0, "finished": 1},
        "tasks": tasks,
    });
    let raw = json!({
        "type": "extension_ui_request", "id": "w", "method": "setWidget",
        "widgetKey": "gentle-agents", "widgetLines": [lines.to_string()],
    });
    RpcEvent::UiRequest(UiRequest::FireAndForget {
        id: "w".to_owned(),
        method: "setWidget".to_owned(),
        raw,
    })
}

/// The thread slice the web reads, as JSON.
fn pushed_slice() -> Value {
    let holder = AppStateHolder::default();
    let chat = ChatId::of_session(SESSION_PATH);
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });

    fold(
        &holder,
        &chat,
        widget(json!([{
            "summary": {
                "id": "mxkpu7re",
                "agent": "gentle-ai-verify",
                "label": "verify the change",
                "prompt": "Read-only independent verification in the repository",
                "status": "failed",
                "createdAt": "2026-12-13T10:00:00.000Z",
                "endedAt": "2026-12-13T10:20:00.000Z",
                "turns": 19,
                "toolCalls": 2,
                "error": "assistant reported an error",
            },
            "thread": {"version": 1180, "dropped": 0, "items": [
                {"kind": "thinking", "text": "Let me start by reading the spec."},
                {"kind": "tool", "name": "read", "args": "{\"path\":\"odd/tasks/a.md\"}",
                 "running": false, "isError": false, "output": "the file"},
                {"kind": "text", "text": "Scratch ready."},
                {"kind": "tool", "name": "bash", "args": "{\"command\":\"cargo test\"}",
                 "running": false, "isError": true, "output": "no repository"},
            ]},
        }])),
    );

    let view = holder.dispatch(UiIntent::SelectHelper {
        helper_id: "mxkpu7re".to_owned(),
    });
    let thread = view
        .helper_thread
        .expect("the selected helper has a thread");
    serde_json::to_value(&thread).expect("the slice serializes")
}

#[test]
fn a_thought_crosses_the_contract_flat_and_not_in_a_data_field() {
    let slice = pushed_slice();

    assert_eq!(
        slice["items"][0],
        json!({
            "kind": "Thinking",
            "id": "think-0",
            "text": "Let me start by reading the spec.",
            "streaming": false,
            "duration_ms": null,
        }),
        "the row's fields sit beside `kind`; the web reads `item.text`, never `item.data.text`"
    );
}

#[test]
fn a_tool_call_crosses_the_contract_flat_with_the_chats_own_card_fields() {
    let slice = pushed_slice();

    assert_eq!(
        slice["items"][1],
        json!({
            "kind": "Tool",
            "id": "tool-1",
            "tool_name": "read",
            "args": {"path": "odd/tasks/a.md"},
            "partial_result": null,
            "result": "the file",
            "is_error": false,
            "running": false,
            "duration_ms": null,
            "truncated": false,
            "dropped": false,
        }),
        "the card is the chat's, and the wire carries the arguments as the JSON they were"
    );
}

#[test]
fn the_header_and_every_item_of_a_finished_published_thread_are_on_the_wire() {
    let slice = pushed_slice();

    assert_eq!(slice["status"], json!("Failed"));
    assert_eq!(
        slice["prompt"],
        json!("Read-only independent verification in the repository")
    );
    let items = slice["items"].as_array().expect("items is a list");
    assert_eq!(
        items
            .iter()
            .map(|item| item["kind"].clone())
            .collect::<Vec<_>>(),
        vec![
            json!("Thinking"),
            json!("Tool"),
            json!("Said"),
            json!("Tool")
        ],
        "every item the frame carried is drawn, in the order it arrived"
    );
    assert_eq!(
        items[3]["is_error"],
        json!(true),
        "the failed call keeps the child's verdict"
    );
}
