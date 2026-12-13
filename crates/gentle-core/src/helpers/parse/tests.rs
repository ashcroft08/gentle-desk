//! The `gentle-agents.activity/v1` items as `gentle-pi` really PUBLISHES them.
//!
//! The widget's task store keeps a tool item as `{ callId, name, args, output,
//! running, isError }` with `args` a JSON value, but the RPC projection is a
//! field whitelist (`lib/agents-rpc-publisher.ts`, `projectThreadItem`): it drops
//! `callId` entirely (its own test states "the raw callId is not whitelisted")
//! and sends `args` as `JSON.stringify`d text, bounded at 500 characters - so a
//! long one is cut mid-value. `output` travels as text too.
//!
//! These frames are that projection, copied from the shapes gentle-pi publishes
//! for a finished task (text, thinking and tool calls, running, done and failed).

use serde_json::{json, Value};

use super::{parse_helpers_activity, HelperThreadItem};
use crate::helpers::HelperStatus;

/// One `setWidget` payload the app folds: one finished task carrying `items`.
fn frame(status: &str, items: Value) -> Vec<String> {
    vec![json!({
        "schema": "gentle-agents.activity/v1",
        "summary": {"running": 0, "queued": 0, "waiting": 0, "finished": 1},
        "tasks": [{
            "summary": {
                "id": "mxkpu7re",
                "agent": "gentle-ai-verify",
                "label": "verify the change",
                "prompt": "Read-only independent verification in the repository",
                "status": status,
                "createdAt": 1_797_174_973_208_u64,
                "startedAt": 1_797_174_973_274_u64,
                "endedAt": 1_797_175_253_147_u64,
                "lastStep": "reading the evidence",
                "lastActivityAt": 1_797_175_253_147_u64,
                "turns": 19,
                "toolCalls": 3,
                "error": "assistant reported an error",
            },
            "thread": {"version": 1180, "dropped": 0, "items": items},
        }],
    })
    .to_string()]
}

/// One tool item exactly as the published projection writes it: no `callId`,
/// `args` stringified, `output` text.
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

fn items_of(lines: Vec<String>) -> Vec<HelperThreadItem> {
    let activity = parse_helpers_activity(&lines).expect("the published frame decodes");
    activity.tasks[0].thread.items.clone()
}

#[test]
fn a_published_frame_keeps_every_tool_call_it_carries() {
    // The whole point: 3 of these 5 items are tool calls, and the projection
    // that carries them has no `callId` to key them by.
    let items = items_of(frame(
        "failed",
        json!([
            {"kind": "thinking", "text": "Let me start by reading the spec."},
            published_tool("read", r#"{"path":"odd/tasks/a.md"}"#, "the file", false, false),
            {"kind": "text", "text": "Scratch ready."},
            published_tool("bash", r#"{"command":"cargo test"}"#, "running the suite", true, false),
            published_tool("bash", r#"{"command":"git status"}"#, "not a repository", false, true),
        ]),
    ));

    let tools: Vec<_> = items
        .iter()
        .filter_map(|item| match item {
            HelperThreadItem::Tool {
                name,
                running,
                is_error,
                output,
                ..
            } => Some((
                name.as_str(),
                *running,
                *is_error,
                output.as_str().unwrap_or_default(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        tools,
        vec![
            ("read", Some(false), Some(false), "the file"),
            ("bash", Some(true), Some(false), "running the suite"),
            ("bash", Some(false), Some(true), "not a repository"),
        ],
        "the ended call, the running one and the failed one all survive parsing"
    );
    assert_eq!(
        items.len(),
        5,
        "every item of the frame is kept, in the order it arrived"
    );
}

#[test]
fn a_published_item_without_a_call_id_has_no_id_of_its_own() {
    let items = items_of(frame(
        "failed",
        json!([published_tool("read", "{}", "", false, false)]),
    ));

    let HelperThreadItem::Tool { call_id, .. } = &items[0] else {
        panic!("the tool call is the item the frame carried");
    };
    assert!(
        call_id.is_empty(),
        "the wire whitelist drops `callId`, so the item names no id of its own"
    );
}

#[test]
fn published_arguments_come_back_as_the_json_they_were_stringified_from() {
    let items = items_of(frame(
        "failed",
        json!([published_tool(
            "read",
            r#"{"path":"README.md","limit":200}"#,
            "the readme",
            false,
            false
        )]),
    ));

    let HelperThreadItem::Tool { args, .. } = &items[0] else {
        panic!("a tool call");
    };
    assert_eq!(
        args,
        &json!({"path": "README.md", "limit": 200}),
        "the card reads a command and a path out of the arguments, never escaped text"
    );
}

#[test]
fn arguments_cut_at_the_bound_stay_the_text_they_arrived_as() {
    // The projection bounds `args` at 500 characters with a trailing ellipsis, so
    // a long one is no longer JSON: it is kept as the text the child sent.
    let cut = format!(r#"{{"command":"{}…"#, "x".repeat(480));
    let items = items_of(frame(
        "failed",
        json!([published_tool("bash", &cut, "", false, false)]),
    ));

    let HelperThreadItem::Tool { args, .. } = &items[0] else {
        panic!("a tool call");
    };
    assert_eq!(args.as_str(), Some(cut.as_str()));
}

#[test]
fn a_finished_task_keeps_its_status_and_its_error_beside_its_thread() {
    let activity = parse_helpers_activity(&frame(
        "failed",
        json!([published_tool("bash", "{}", "", false, true)]),
    ))
    .expect("the frame decodes");

    let task = &activity.tasks[0];
    assert_eq!(task.status, HelperStatus::Failed);
    assert_eq!(task.error.as_deref(), Some("assistant reported an error"));
    assert_eq!((task.turns, task.tool_calls), (19, 3));
    assert_eq!(task.thread.items.len(), 1);
}
