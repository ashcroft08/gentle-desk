//! The panel reads against the bytes the CHILD really writes (status-panel T1,
//! S4-S8), not against this build's hopes.
//!
//! The distinction matters: a `get_snapshot` answer and a `session_snapshot`
//! event carry the `review` member in the FEED's shape
//! (`{state, label, scope}`, gentle-pi `lib/desktop-feed.ts:675`), while
//! `get_review_mode` answers `{effective, source, scopes}`. The two are different
//! values of the same word, so the panel keeps the feed's live sidebar state in
//! its own field (`review_status`, S1) and reads the mode from its own method -
//! neither may fail a snapshot or drop the sections it carried.
//!
//! Both frames below are the child's own projection of a live session, quoted
//! from the installed gentle-pi.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use gentle_core::rpc::panel::{read_snapshot, PanelOutcome, PanelSnapshot, SESSION_SNAPSHOT_EVENT};
use gentle_core::rpc::{ChannelReply, DesktopChannel, DesktopClient, DesktopRequest, SCHEMA};
use serde_json::{json, Value};

/// `get_snapshot {sections: [...]}` as a real child answers it: the todo and jobs
/// sections it projected, and the feed's `review` member beside them.
fn snapshot_answer() -> Value {
    json!({
        "schema": SCHEMA,
        "kind": "response",
        "requestId": "desk-panel-get_snapshot-1",
        "ok": true,
        "data": {
            "todo": {
                "items": [
                    {"id": 1, "title": "Read the panel document", "state": "done", "note": null},
                    {"id": 2, "title": "Wire the desktop channel", "state": "in_progress", "note": "the fake child"}
                ],
                "progress": {"done": 1, "total": 2, "open": 1},
                "current": "Wire the desktop channel",
                "truncated": false
            },
            "jobs": {
                "running": [{"id": "job-1", "label": "cargo test", "startedAt": 1765000000000i64, "elapsedMs": 1200}],
                "recent": [{"id": "job-2", "label": "cargo clippy", "status": "exited", "startedAt": 1764999000000i64, "endedAt": 1764999100000i64, "exitCode": 0, "elapsedMs": 100000}]
            },
            // The feed's own sidebar state, which is NOT the review mode.
            "review": {"state": "ready", "label": "Not reviewed yet", "scope": "Candidate scope unavailable"}
        }
    })
}

/// `session_snapshot` as a real child pushes it: only the sections that changed,
/// here a todo and the feed's `review` member.
fn session_snapshot_event() -> Value {
    json!({
        "schema": SCHEMA,
        "kind": "event",
        "seq": 12,
        "event": SESSION_SNAPSHOT_EVENT,
        "data": {
            "sections": {
                "todo": {
                    "items": [{"id": 3, "title": "Draw the tabs", "state": "pending", "note": null}],
                    "progress": {"done": 0, "total": 1, "open": 1},
                    "current": null,
                    "truncated": false
                },
                "review": {"state": "in_review", "label": "Review in progress", "scope": "status-panel.md"}
            }
        }
    })
}

struct FakeChannel {
    replies: Mutex<VecDeque<ChannelReply>>,
}

impl FakeChannel {
    fn answering(replies: Vec<ChannelReply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
        })
    }
}

impl DesktopChannel for FakeChannel {
    fn exchange(&self, _request: &DesktopRequest) -> ChannelReply {
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(ChannelReply::Timeout)
    }
}

/// The child's contract, as the panel's generation advertises it.
fn capabilities() -> ChannelReply {
    ChannelReply::Widget(
        json!({
            "schema": SCHEMA, "kind": "response", "requestId": "desktop-1", "ok": true,
            "data": {"schema": SCHEMA, "methods": ["capabilities", "get_snapshot"], "events": [SESSION_SNAPSHOT_EVENT]}
        })
        .to_string(),
    )
}

#[test]
fn real_child_snapshot_with_review_state_folds_todo() {
    let channel = FakeChannel::answering(vec![
        capabilities(),
        ChannelReply::Widget(snapshot_answer().to_string()),
    ]);
    let mut client = DesktopClient::new(Arc::clone(&channel));

    let PanelOutcome::Answered(panel) = read_snapshot(&mut client) else {
        panic!("a snapshot carrying the feed's review state is still an answer");
    };

    // The sections the answer really carried are read...
    let todo = panel.todo.as_ref().expect("the todo section");
    assert_eq!(todo.items.len(), 2);
    assert_eq!(todo.current.as_deref(), Some("Wire the desktop channel"));
    assert_eq!(todo.progress.done, 1);
    let jobs = panel.jobs.as_ref().expect("the jobs section");
    assert_eq!(jobs.jobs.len(), 2, "the running and the recent job");
    assert_eq!(jobs.jobs[0].status, "running");
    assert_eq!(jobs.jobs[1].exit_code, Some(0));
    // ...and the feed's sidebar state is captured exactly as its own value (S1),
    // separate from the review mode `get_review_mode` answers.
    let status = panel
        .review_status
        .as_ref()
        .expect("the snapshot's live review state");
    assert_eq!(status.state, "ready");
    assert_eq!(status.label, "Not reviewed yet");
    assert_eq!(status.scope.as_deref(), Some("Candidate scope unavailable"));
    assert!(
        panel.review.is_none(),
        "the snapshot's `review` member is the feed's `{{state, label, scope}}`, never the mode"
    );
}

#[test]
fn real_session_snapshot_event_with_review_folds_the_sections_it_carries() {
    let mut panel = PanelSnapshot::default();

    assert!(
        panel.apply_event(SESSION_SNAPSHOT_EVENT, &session_snapshot_event()["data"]),
        "an event whose sections include the feed's review state is still folded"
    );

    let todo = panel.todo.as_ref().expect("the todo the event carried");
    assert_eq!(todo.items.len(), 1);
    assert_eq!(todo.items[0].title, "Draw the tabs");
    assert_eq!(todo.progress.total, 1);
    // The feed's review member is kept live as its own status (S1), exact to the
    // label and scope, and still never becomes the mode.
    let status = panel
        .review_status
        .as_ref()
        .expect("the live review state the event carried");
    assert_eq!(status.state, "in_review");
    assert_eq!(status.label, "Review in progress");
    assert_eq!(status.scope.as_deref(), Some("status-panel.md"));
    assert!(panel.review.is_none());
}
