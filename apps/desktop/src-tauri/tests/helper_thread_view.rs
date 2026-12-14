//! Windowless tests of the open helper's thread slice of the contract (T7b-2):
//! what the selected helper of the foreground chat said, thought and ran, and
//! the header iced draws above it.
//!
//! The frames are fed through the same reducer input the child-event pump folds
//! (`Input::ChatEvent` with a `setWidget` request), so what is asserted is the
//! slice the web side really receives: no child, no window and no launcher runs
//! here. Every text is checked against the runtime rule that built it, never
//! against a spelling re-derived in this file.
//!
//! Since the rich thread (S2) a thinking item and a tool call travel in the very
//! shapes the chat's own rows use, so the payload bound is not re-invented here:
//! the tests read it from the core (`TOOL_PAYLOAD_MAX_BYTES`) and check the
//! slice against it.

use gentle_app::{ChatId, Input, Intent};
use gentle_core::chat::TOOL_PAYLOAD_MAX_BYTES;
use gentle_core::helpers::HelperStatus;
use gentle_core::i18n::Language;
use gentle_core::rpc::{RpcEvent, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{
    HelperStatusView, HelperThreadItemView, ThinkingItemView, ToolCallItemView, UiIntent, ViewState,
};
use gentle_desk_lib::helper_thread::{PROMPT_CHARS, THREAD_ITEMS_PUSHED};
use gentle_runtime::helper_text::status_label;
use gentle_runtime::text::truncate;
use serde_json::{json, Value};

const SESSION_PATH: &str = "/sessions/a.jsonl";

/// The holder with the stored chat opened and confirmed, so it is the
/// foreground chat and it is idle.
fn open_stored() -> (AppStateHolder, ChatId) {
    let holder = AppStateHolder::default();
    let chat = ChatId::of_session(SESSION_PATH);
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    (holder, chat)
}

/// Folds one event the child sent, the way the pump's translation does.
fn fold(holder: &AppStateHolder, chat: &ChatId, event: RpcEvent) -> ViewState {
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event,
    })
}

/// One `gentle-agents` task carrying `thread`.
fn task(id: &str, status: &str, thread: Value) -> Value {
    json!({
        "summary": {
            "id": id,
            "agent": "gentle-ai-explore",
            "label": format!("{status} helper"),
            "prompt": format!("Do the {status} thing"),
            "status": status,
            "createdAt": "2026-09-22T10:00:00.000Z",
            "turns": 2,
            "toolCalls": 1,
        },
        "thread": thread,
    })
}

fn thread(dropped: u64, items: Vec<Value>) -> Value {
    json!({"version": 1, "dropped": dropped, "items": items})
}

fn said(text: &str) -> Value {
    json!({"kind": "text", "text": text})
}

fn thought(text: &str) -> Value {
    json!({"kind": "thinking", "text": text})
}

fn note(text: &str) -> Value {
    json!({"kind": "note", "text": text})
}

fn tool(
    call_id: &str,
    name: &str,
    args: Value,
    output: Value,
    running: Option<bool>,
    is_error: Option<bool>,
) -> Value {
    let mut item = json!({
        "kind": "tool",
        "callId": call_id,
        "name": name,
        "args": args,
        "output": output,
    });
    if let Some(running) = running {
        item["running"] = json!(running);
    }
    if let Some(is_error) = is_error {
        item["isError"] = json!(is_error);
    }
    item
}

/// One tool item exactly as `gentle-pi` PUBLISHES it (`projectThreadItem`): the
/// RPC whitelist carries no `callId` at all, and stringifies `args`, so a long
/// one is cut mid-value with a trailing ellipsis. `output` is text too.
fn published_tool(name: &str, args: &str, output: &str, running: bool, is_error: bool) -> Value {
    json!({
        "kind": "tool",
        "name": name,
        "args": args,
        "running": running,
        "isError": is_error,
        "output": output,
    })
}

/// The `setWidget` request carrying one activity frame.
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

/// A chat whose one helper is `id`, with `thread` as its activity.
fn with_task(id: &str, body: Value) -> (AppStateHolder, ChatId) {
    with_status(id, "running", body)
}

/// The same, with the task in the status the test is about: a finished task's
/// thread is what a reader opens most, and its items are the same items.
fn with_status(id: &str, status: &str, body: Value) -> (AppStateHolder, ChatId) {
    let (holder, chat) = open_stored();
    fold(&holder, &chat, widget(json!([task(id, status, body)])));
    (holder, chat)
}

fn select(holder: &AppStateHolder, helper_id: &str) -> ViewState {
    holder.dispatch(UiIntent::SelectHelper {
        helper_id: helper_id.to_owned(),
    })
}

/// One thinking item as the helper contract carries it: no clock is published,
/// so neither the stream nor the duration is. `id` is the item's own place.
fn thinking(id: &str, text: &str) -> HelperThreadItemView {
    HelperThreadItemView::Thinking(ThinkingItemView {
        id: id.to_owned(),
        text: text.to_owned(),
        streaming: false,
        duration_ms: None,
    })
}

#[test]
fn opening_a_helper_carries_the_header_iced_draws() {
    let prompt = "Do the running thing";
    let (holder, _chat) = with_task("r", thread(0, vec![said("Reading the crate.")]));

    let view = select(&holder, "r");
    let open = view
        .helper_thread
        .expect("the selected helper has a thread");

    assert_eq!(view.selected_helper.as_deref(), Some("r"));
    assert_eq!(open.id, "r");
    assert_eq!(open.title, "running helper", "the title is the rule's");
    assert_eq!(open.agent, "gentle-ai-explore");
    assert_eq!(open.status, HelperStatusView::Running);
    assert_eq!(
        open.status_label,
        status_label(Language::En, HelperStatus::Running)
    );
    assert_eq!(open.prompt, prompt);
}

#[test]
fn every_item_kind_maps_to_its_own_drawn_variant() {
    let (holder, _chat) = with_task(
        "r",
        thread(
            0,
            vec![
                said("The bridge is thin."),
                thought("which modules move"),
                note("left a TODO"),
            ],
        ),
    );

    let open = select(&holder, "r").helper_thread.expect("a thread");

    assert_eq!(
        open.items,
        vec![
            HelperThreadItemView::Said {
                text: "The bridge is thin.".to_owned()
            },
            thinking("think-1", "which modules move"),
            HelperThreadItemView::Note {
                text: "left a TODO".to_owned()
            },
        ],
        "a thought keeps the chat's own reasoning shape, at its place in the thread"
    );
}

#[test]
fn a_tool_call_carries_the_chats_own_tool_shape() {
    let (holder, _chat) = with_task(
        "r",
        thread(
            0,
            vec![
                tool(
                    "c1",
                    "read",
                    json!({"path": "rpc.md"}),
                    json!("opened the file"),
                    None,
                    None,
                ),
                tool(
                    "c2",
                    "grep",
                    json!({"pattern": "Intent"}),
                    json!("2 matches"),
                    Some(true),
                    None,
                ),
                tool(
                    "c3",
                    "bash",
                    json!({"cmd": "cargo test"}),
                    json!("boom"),
                    None,
                    Some(true),
                ),
            ],
        ),
    );

    let open = select(&holder, "r").helper_thread.expect("a thread");

    assert_eq!(
        open.items,
        vec![
            HelperThreadItemView::Tool(ToolCallItemView {
                id: "c1".to_owned(),
                tool_name: "read".to_owned(),
                args: Some(json!({"path": "rpc.md"})),
                partial_result: None,
                result: Some(json!("opened the file")),
                is_error: false,
                running: false,
                duration_ms: None,
                truncated: false,
                dropped: false,
            }),
            HelperThreadItemView::Tool(ToolCallItemView {
                id: "c2".to_owned(),
                tool_name: "grep".to_owned(),
                args: Some(json!({"pattern": "Intent"})),
                partial_result: Some(json!("2 matches")),
                result: None,
                is_error: false,
                running: true,
                duration_ms: None,
                truncated: false,
                dropped: false,
            }),
            HelperThreadItemView::Tool(ToolCallItemView {
                id: "c3".to_owned(),
                tool_name: "bash".to_owned(),
                args: Some(json!({"cmd": "cargo test"})),
                partial_result: None,
                result: Some(json!("boom")),
                is_error: true,
                running: false,
                duration_ms: None,
                truncated: false,
                dropped: false,
            }),
        ],
        "the running call keeps its output as partial_result, the ended one as result"
    );
}

#[test]
fn a_published_thread_draws_every_item_it_carries() {
    // The frame the desktop really receives, as `gentle-pi` publishes it: the
    // whitelist has no `callId` and stringifies `args`. Every one of these five
    // items is a row the reader asked to see.
    let (holder, _chat) = with_status(
        "v",
        "failed",
        thread(
            0,
            vec![
                thought("Let me start by reading the spec."),
                published_tool(
                    "read",
                    r#"{"path":"odd/tasks/a.md","limit":200}"#,
                    "the file",
                    false,
                    false,
                ),
                said("Scratch ready."),
                published_tool(
                    "bash",
                    r#"{"command":"cargo test"}"#,
                    "running",
                    true,
                    false,
                ),
                published_tool(
                    "bash",
                    r#"{"command":"git status"}"#,
                    "no repository",
                    false,
                    true,
                ),
            ],
        ),
    );

    let open = select(&holder, "v").helper_thread.expect("a thread");

    assert_eq!(open.items.len(), 5, "every item of the frame is drawn");
    assert_eq!(
        open.items[0],
        thinking("think-0", "Let me start by reading the spec.")
    );
    assert_eq!(
        open.items[1],
        HelperThreadItemView::Tool(ToolCallItemView {
            // The wire names no call id, so the card is keyed by the item's own
            // place - the rule a thought's id already follows.
            id: "tool-1".to_owned(),
            tool_name: "read".to_owned(),
            args: Some(json!({"path": "odd/tasks/a.md", "limit": 200})),
            partial_result: None,
            result: Some(json!("the file")),
            is_error: false,
            running: false,
            duration_ms: None,
            truncated: false,
            dropped: false,
        }),
        "the arguments are the JSON the wire stringified, so the card can read the path"
    );
    assert_eq!(
        open.items[2],
        HelperThreadItemView::Said {
            text: "Scratch ready.".to_owned()
        }
    );
    assert_eq!(
        open.items[3],
        HelperThreadItemView::Tool(ToolCallItemView {
            id: "tool-3".to_owned(),
            tool_name: "bash".to_owned(),
            args: Some(json!({"command": "cargo test"})),
            partial_result: Some(json!("running")),
            result: None,
            is_error: false,
            running: true,
            duration_ms: None,
            truncated: false,
            dropped: false,
        }),
        "the running call keeps its output as partial_result"
    );
    assert_eq!(
        open.items[4],
        HelperThreadItemView::Tool(ToolCallItemView {
            id: "tool-4".to_owned(),
            tool_name: "bash".to_owned(),
            args: Some(json!({"command": "git status"})),
            partial_result: None,
            result: Some(json!("no repository")),
            is_error: true,
            running: false,
            duration_ms: None,
            truncated: false,
            dropped: false,
        }),
        "the failed call states the failure and keeps its output"
    );
}

#[test]
fn a_published_call_keeps_its_place_across_pushes() {
    // The id of a call the wire does not name is its place in the thread, and the
    // place stays put while the thread grows at its end - so a keyed list never
    // remounts a card that is only being updated.
    let (holder, chat) = with_task(
        "v",
        thread(0, vec![published_tool("read", "{}", "a", false, false)]),
    );

    let before = select(&holder, "v").helper_thread.expect("a thread");
    let HelperThreadItemView::Tool(first) = &before.items[0] else {
        panic!("the call is drawn");
    };

    let after = fold(
        &holder,
        &chat,
        widget(json!([task(
            "v",
            "running",
            thread(
                0,
                vec![
                    published_tool("read", "{}", "a", false, false),
                    said("more"),
                    published_tool("bash", "{}", "b", false, false),
                ]
            )
        )])),
    )
    .helper_thread
    .expect("the selection survives the push");

    let HelperThreadItemView::Tool(kept) = &after.items[0] else {
        panic!("the call is still drawn");
    };
    assert_eq!(kept.id, first.id, "the same call keeps the id it had");
}

#[test]
fn long_arguments_and_outputs_are_bounded_by_the_chats_own_limit() {
    let long = "x".repeat(TOOL_PAYLOAD_MAX_BYTES * 2);
    let (holder, _chat) = with_task(
        "r",
        thread(
            0,
            vec![tool(
                "c1",
                "bash",
                json!({"command": long}),
                json!(long.clone()),
                None,
                None,
            )],
        ),
    );

    let open = select(&holder, "r").helper_thread.expect("a thread");
    let HelperThreadItemView::Tool(tool) = &open.items[0] else {
        panic!("the item is a tool call");
    };

    let args = tool.args.as_ref().and_then(|args| args["command"].as_str());
    let result = tool.result.as_ref().and_then(Value::as_str);
    assert_eq!(args.map(str::len), Some(TOOL_PAYLOAD_MAX_BYTES), "args cut");
    assert_eq!(
        result.map(str::len),
        Some(TOOL_PAYLOAD_MAX_BYTES),
        "output cut"
    );
    assert!(tool.truncated, "the cut is reported, not hidden");
    assert!(!tool.dropped, "nothing was lost whole");
}

#[test]
fn a_payload_under_the_bound_is_not_announced_as_cut() {
    let (holder, _chat) = with_task(
        "r",
        thread(
            0,
            vec![tool(
                "c1",
                "read",
                json!({"path": "rpc.md"}),
                json!("short"),
                None,
                None,
            )],
        ),
    );

    let open = select(&holder, "r").helper_thread.expect("a thread");
    let HelperThreadItemView::Tool(tool) = &open.items[0] else {
        panic!("the item is a tool call");
    };

    assert_eq!(tool.args, Some(json!({"path": "rpc.md"})));
    assert_eq!(tool.result, Some(json!("short")));
    assert!(!tool.truncated);
    assert!(!tool.dropped);
}

#[test]
fn a_thinking_items_id_is_its_place_and_the_next_push_keeps_it() {
    let (holder, chat) = with_task(
        "r",
        thread(
            0,
            vec![said("a"), thought("first"), said("b"), thought("second")],
        ),
    );

    let before = select(&holder, "r").helper_thread.expect("a thread");
    assert_eq!(
        before.items,
        vec![
            HelperThreadItemView::Said {
                text: "a".to_owned()
            },
            thinking("think-1", "first"),
            HelperThreadItemView::Said {
                text: "b".to_owned()
            },
            thinking("think-3", "second"),
        ]
    );

    // The helper kept working: two more items arrive at the end of the thread.
    let after = fold(
        &holder,
        &chat,
        widget(json!([task(
            "r",
            "running",
            thread(
                0,
                vec![
                    said("a"),
                    thought("first"),
                    said("b"),
                    thought("second"),
                    said("c"),
                    thought("third"),
                ]
            )
        )])),
    )
    .helper_thread
    .expect("the selection survives the push");

    assert_eq!(
        &after.items[..4],
        &before.items[..],
        "every id the first push carried is the one the next push carries"
    );
    assert_eq!(
        after.items[5],
        thinking("think-5", "third"),
        "the new thought takes the next free place"
    );
}

#[test]
fn a_long_thread_keeps_its_tail_and_counts_the_rest_as_dropped() {
    let items: Vec<Value> = (0..THREAD_ITEMS_PUSHED + 70)
        .map(|index| said(&format!("item {index}")))
        .collect();
    let (holder, _chat) = with_task("r", thread(3, items));

    let open = select(&holder, "r").helper_thread.expect("a thread");

    assert_eq!(open.items.len(), THREAD_ITEMS_PUSHED);
    assert_eq!(
        open.items[0],
        HelperThreadItemView::Said {
            text: "item 70".to_owned()
        },
        "the tail of the thread, not its start"
    );
    assert_eq!(
        open.dropped,
        3 + 70,
        "the task's own dropped count plus the items this push left out"
    );
}

#[test]
fn a_helper_with_no_activity_has_an_empty_thread() {
    let (holder, _chat) = with_task("r", thread(0, Vec::new()));

    let open = select(&holder, "r").helper_thread.expect("a thread");

    assert!(open.items.is_empty());
    assert_eq!(open.dropped, 0);
}

/// The same chat with a helper whose PROMPT is the test's own: the field the
/// child bounds and the desk echoes (S12 follow-up).
fn with_prompt(prompt: &str) -> (AppStateHolder, ChatId) {
    let (holder, chat) = open_stored();
    let mut only = task("r", "running", thread(0, vec![said("hi")]));
    only["summary"]["prompt"] = json!(prompt);
    fold(&holder, &chat, widget(json!([only])));
    (holder, chat)
}

/// The prompt one task's thread carries, and whether the desk flagged it cut.
fn prompt_of(holder: &AppStateHolder) -> (String, bool) {
    let open = select(holder, "r").helper_thread.expect("a thread");
    (open.prompt, open.prompt_cut)
}

#[test]
fn a_prompt_past_the_echo_the_iced_window_used_reaches_the_view_whole() {
    // The window used to echo the first 300 characters. A prompt longer than that
    // is what the reader's «Ver más» must reveal WHOLE: the desk's own bound is the
    // longest prompt the desk itself can send (`send_prompt`, 1-4000), so nothing
    // the child could forward is cut here.
    let whole = "y".repeat(400);

    let (prompt, cut) = prompt_of(&with_prompt(&whole).0);

    assert_eq!(prompt, whole, "the whole prompt reaches the view");
    assert!(!cut, "and it is not flagged as cut");
}

#[test]
fn a_prompt_the_child_cut_keeps_the_child_own_ellipsis_and_is_flagged() {
    // gentle-pi's publication bounds this field itself (`PROMPT_LIMIT`: 200
    // characters, `truncate` writes 199 and a trailing …), so a 200-character
    // prompt ending in an ellipsis is the child's cut, not the person's own
    // punctuation: the desk carries it as it arrived and says it is not whole.
    let cut_by_child = format!("{}\u{2026}", "y".repeat(199));
    assert_eq!(cut_by_child.encode_utf16().count(), 200);

    let (prompt, cut) = prompt_of(&with_prompt(&cut_by_child).0);

    assert_eq!(prompt, cut_by_child, "the child's own text, never re-cut");
    assert!(cut, "and the view says it is not the whole request");
}

#[test]
fn a_prompt_past_the_desks_own_bound_is_cut_and_flagged() {
    // The bound stays: a stand-in (or a child that stopped bounding this field)
    // cannot push an unbounded prompt on every event of its chat.
    let long = "z".repeat(PROMPT_CHARS + 500);

    let (prompt, cut) = prompt_of(&with_prompt(&long).0);

    assert_eq!(prompt, truncate(&long, PROMPT_CHARS));
    assert!(cut, "the desk cut it, and the view says so");
}

#[test]
fn an_ellipsis_the_person_typed_is_not_a_cut() {
    // A short prompt that ends in … is the person's own punctuation: no note.
    let typed = format!("{}\u{2026}", "y".repeat(149));

    let (prompt, cut) = prompt_of(&with_prompt(&typed).0);

    assert_eq!(prompt, typed);
    assert!(!cut, "nothing was cut, so nothing is claimed to be");
}

#[test]
fn no_selection_is_no_thread() {
    let (holder, _chat) = with_task("r", thread(0, vec![said("Reading the crate.")]));

    assert_eq!(holder.view().helper_thread, None);
}

#[test]
fn a_selection_of_another_chats_helper_is_never_a_thread() {
    // The slice is the FOREGROUND chat's, as the iced thread is: another chat's
    // helper waits for the user to return to that chat.
    let (holder, _chat) = with_task("r", thread(0, vec![said("Reading the crate.")]));
    select(&holder, "r");

    let view = holder.dispatch(UiIntent::OpenChat {
        chat_id: "/sessions/b.jsonl".to_owned(),
    });

    assert_eq!(view.selected_helper, None);
    assert_eq!(view.helper_thread, None);
}

#[test]
fn closing_the_helper_clears_the_thread() {
    let (holder, _chat) = with_task("r", thread(0, vec![said("Reading the crate.")]));
    select(&holder, "r");

    let view = holder.dispatch(UiIntent::CloseHelper);

    assert_eq!(view.selected_helper, None);
    assert_eq!(view.helper_thread, None);
}

#[test]
fn the_title_is_the_rules_title_even_when_the_task_has_no_label() {
    let (holder, chat) = open_stored();
    let mut unlabelled = task("r", "running", thread(0, vec![said("hi")]));
    unlabelled["summary"]["label"] = json!("");
    fold(&holder, &chat, widget(json!([unlabelled])));

    let open = select(&holder, "r").helper_thread.expect("a thread");

    assert_eq!(
        open.title, "Do the running thing",
        "the prompt line names it"
    );
}

#[test]
fn a_realistic_thread_slice_stays_a_few_kilobytes() {
    // 40 items is a busy helper's thread: what it said between tools, what it
    // thought, its notes, and its tool calls with their arguments and output.
    let mut items = Vec::new();
    for index in 0..10 {
        items.push(said(&format!(
            "Step {index}: reading the modules of the runtime crate and noting what the \
             bridge has to expose to the web side. The bridge stays thin."
        )));
        items.push(thought(&format!(
            "Which of the {index} modules can move without an iced import?"
        )));
        items.push(note("TODO: check the helper thread caps"));
        items.push(tool(
            &format!("c{index}"),
            "read",
            json!({"path": "crates/runtime/src/helper_text.rs", "limit": 200}),
            json!("//! The helpers (delegated subagents) panel as plain text:\n//! the status label, the task title and the counters line both windows draw."),
            None,
            None,
        ));
    }
    let count = items.len();
    let (holder, _chat) = with_task("r", thread(0, items));

    let open = select(&holder, "r").helper_thread.expect("a thread");
    let bytes = serde_json::to_string(&open)
        .expect("the slice serializes")
        .len();

    assert!(
        count <= THREAD_ITEMS_PUSHED,
        "the fixture fits in one push: {count} items"
    );
    assert_eq!(open.items.len(), count);
    assert!(bytes < 8192, "the forty-item thread slice is {bytes} bytes");
}
