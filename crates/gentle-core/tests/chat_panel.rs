//! The status panel folded into the chat state (status-panel T1, S4-S8).
//!
//! The desk's panel is the same widget channel the helpers use: a `setWidget`
//! frame of `gentle-desktop-rpc` carries either the answer to a read the desk
//! itself asked for or one of the events the child pushes. Everything here goes
//! through `reduce_chat`, the one fold a chat's state has.

use gentle_core::chat::{reduce_chat, ChatState};
use gentle_core::i18n::Language;
use gentle_core::rpc::panel::{
    PanelSnapshot, ReviewEffective, ReviewScopeState, ReviewSource, TodoMark, JOBS_UPDATE_EVENT,
};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent};
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/desktop-rpc-panel.json");

fn frame(name: &str) -> Value {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    fixture
        .get(name)
        .unwrap_or_else(|| panic!("the fixture has no {name}"))
        .clone()
}

/// The `extension_ui_request` pi pushes for one desktop widget payload.
fn widget(payload: &Value) -> RpcEvent {
    let request = json!({
        "type": "extension_ui_request",
        "id": "ui-1",
        "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()],
    });
    match decode_line(&request.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    }
}

fn fold(state: ChatState, payload: &Value) -> ChatState {
    reduce_chat(Language::En, state, &widget(payload))
}

#[test]
fn the_answer_to_the_desks_own_snapshot_read_lands_in_the_panel() {
    let state = fold(ChatState::default(), &frame("get_snapshot_panel"));

    let todo = state
        .panel
        .todo
        .clone()
        .expect("the todo the answer carried");
    assert_eq!(todo.items.len(), 4);
    assert_eq!(todo.items[1].state, TodoMark::InProgress);
    assert_eq!(todo.current.as_deref(), Some("Wire the desktop channel"));
    assert_eq!(todo.progress.done, 1);
    assert_eq!(todo.progress.total, 4);
    // The answer's `review` member is the feed's live sidebar state (S1), kept
    // apart from the review mode (S7 reads `get_review_mode`).
    let status = state
        .panel
        .review_status
        .as_ref()
        .expect("the live review state the snapshot carried");
    assert_eq!(status.state, "ready");
    assert_eq!(status.label, "Not reviewed yet");
    assert_eq!(status.scope.as_deref(), Some("Candidate scope unavailable"));
    assert!(
        state.panel.review.is_none(),
        "a snapshot never sets the review mode"
    );
    // The same frame is still control traffic: the conversation keeps nothing.
    assert!(state.items.is_empty());
    assert!(state.messages().is_empty());
}

#[test]
fn each_of_the_desks_own_reads_lands_in_its_own_section() {
    let state = fold(ChatState::default(), &frame("get_changes_answer"));
    let changes = state
        .panel
        .changes
        .clone()
        .expect("the changes the answer carried");
    assert_eq!(changes.files_count(), 3);

    let state = fold(state, &frame("list_jobs_answer"));
    assert_eq!(state.panel.jobs.clone().expect("the rows").jobs.len(), 3);

    let state = fold(state, &frame("get_review_mode_answer"));
    assert_eq!(
        state.panel.review.expect("the mode").effective,
        ReviewEffective::Enabled
    );
}

#[test]
fn an_answer_to_a_request_the_desk_did_not_make_is_not_a_panel_read() {
    // The channel's own client numbers its requests `desktop-<n>`; one of those
    // answering is another caller's business, not the panel's.
    let answer = json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
        "requestId": "desktop-7", "ok": true,
        "data": {"todo": {"items": [], "current": null, "truncated": false}}
    });

    assert_eq!(
        fold(ChatState::default(), &answer),
        ChatState::default(),
        "the panel is unchanged"
    );
}

#[test]
fn the_childrens_events_update_the_panel_live() {
    let state = fold(ChatState::default(), &frame("get_snapshot_panel"));
    assert!(state.panel.todo.is_some());

    let state = fold(state, &frame("jobs_update_event"));
    let jobs = state
        .panel
        .jobs
        .clone()
        .expect("the rows the event carried");
    assert_eq!(jobs.jobs[0].label, "cargo clippy");

    let state = fold(state, &frame("review_mode_changed_event"));
    let review = state.panel.review.expect("the mode the event carried");
    assert_eq!(review.effective, ReviewEffective::Enabled);
    assert_eq!(review.source, ReviewSource::Clone);

    let state = fold(state, &frame("session_snapshot_event"));
    let todo = state
        .panel
        .todo
        .clone()
        .expect("the todo the event carried");
    assert_eq!(todo.current.as_deref(), Some("Draw the tabs"));
    let status = state
        .panel
        .review_status
        .as_ref()
        .expect("the live review state the event carried");
    assert_eq!(status.state, "in_review");
    assert_eq!(status.label, "Review in progress");
    assert_eq!(status.scope.as_deref(), Some("status-panel.md"));
    assert_eq!(
        state.panel.review.expect("the mode").effective,
        ReviewEffective::Enabled,
        "the mode the changed event carried is the one the tab keeps: a snapshot's \
         feed-shaped review member never replaces it"
    );
    assert_eq!(
        state.panel.jobs.clone().expect("the rows are kept").jobs[0].label,
        "cargo clippy",
        "a section the event does not carry is untouched"
    );
}

#[test]
fn a_panel_answer_this_contract_does_not_read_leaves_the_panel_as_it_was() {
    let state = fold(ChatState::default(), &frame("get_snapshot_panel"));
    let before = state.panel.clone();

    let malformed = fold(state.clone(), &frame("get_snapshot_malformed"));
    assert_eq!(malformed.panel, before, "a broken answer is not a read");

    let unknown_event = fold(state.clone(), &frame("an_event_this_build_does_not_know"));
    assert_eq!(unknown_event.panel, before);
    assert_eq!(unknown_event, state, "nothing else of the state moved");
}

#[test]
fn a_clearing_frame_empties_no_panel() {
    let state = fold(ChatState::default(), &frame("get_snapshot_panel"));
    // pi's documented way to clear a widget: no `widgetLines` at all.
    let clearing = json!({
        "type": "extension_ui_request", "id": "ui-2", "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
    });
    let event = match decode_line(&clearing.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    };

    assert_eq!(reduce_chat(Language::En, state.clone(), &event), state);
}

#[test]
fn another_extensions_widget_never_reaches_the_panel() {
    // The agents widget carries the same envelope shape under another key.
    let agents = json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "event", "seq": 3,
        "event": JOBS_UPDATE_EVENT,
        "data": {"jobs": [{"id": "job-9", "label": "not the desk's", "status": "running", "startedAt": 1}]}
    });
    let request = json!({
        "type": "extension_ui_request", "id": "ui-3", "method": "setWidget",
        "widgetKey": "gentle-agents", "widgetLines": [agents.to_string()],
    });
    let event = match decode_line(&request.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    };

    let state = reduce_chat(Language::En, ChatState::default(), &event);
    assert_eq!(state.panel, PanelSnapshot::default());
}

#[test]
fn a_desktop_frame_carries_no_conversation_row() {
    for name in [
        "get_snapshot_panel",
        "jobs_update_event",
        "session_snapshot_event",
        "review_mode_changed_event",
    ] {
        let state = fold(ChatState::default(), &frame(name));
        assert!(
            state.items.is_empty(),
            "{name} must never enter the conversation"
        );
        assert_eq!(state.pending_dialogs.len(), 0);
        assert_eq!(state.last_error, None);
    }
}

#[test]
fn a_null_review_section_clears_the_live_review_status_not_the_mode() {
    let state = fold(ChatState::default(), &frame("get_snapshot_panel"));
    assert!(state.panel.review_status.is_some());

    let state = fold(state, &frame("get_review_mode_answer"));
    assert_eq!(
        state.panel.review.expect("mode").effective,
        ReviewEffective::Enabled
    );

    let state = fold(state, &frame("session_snapshot_event"));
    assert_eq!(
        state.panel.review_status.as_ref().expect("status").label,
        "Review in progress"
    );

    let cleared = json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "event", "seq": 16,
        "event": "session_snapshot", "data": {"sections": {"review": null}}
    });
    let state = fold(state, &cleared);
    assert!(state.panel.review_status.is_none());
    assert_eq!(
        state.panel.review.expect("mode kept").effective,
        ReviewEffective::Enabled
    );
}

#[test]
fn the_review_mode_answer_carries_both_stored_scopes() {
    let state = fold(ChatState::default(), &frame("get_review_mode_answer"));

    let review = state.panel.review.expect("the mode the answer carried");
    assert_eq!(review.effective, ReviewEffective::Enabled);
    assert_eq!(review.source, ReviewSource::Clone);
    assert_eq!(
        review.global,
        ReviewScopeState::Unset,
        "the machine-wide setting"
    );
    assert_eq!(
        review.clone,
        ReviewScopeState::Enabled,
        "this repository's setting"
    );
}

#[test]
fn a_review_mode_change_folds_its_confirmation_the_applied_result_and_a_refusal() {
    use gentle_core::rpc::panel::{ReviewChangeOutcome, ReviewScope};

    let asking = json!({
        "schema": "gentle-shell.desktop-rpc/v1",
        "kind": "response",
        "requestId": "desk-review-set-1",
        "ok": true,
        "data": {
            "status": "confirmation_required",
            "enabled": false,
            "scope": "global",
            "mode": {"effective": "enabled", "source": "default", "scopes": {"global": "unset", "clone": "unset"}},
            "confirmation": {"title": "Turn review mode off machine-wide?", "message": "Reviews will be off.", "token": "tok-1"},
        },
    });
    let state = fold(ChatState::default(), &asking);
    assert_eq!(
        state.panel.review_change,
        Some(ReviewChangeOutcome::Confirmation {
            enabled: false,
            scope: ReviewScope::Global,
            title: "Turn review mode off machine-wide?".to_owned(),
            message: "Reviews will be off.".to_owned(),
            token: "tok-1".to_owned(),
        })
    );
    let mode = state
        .panel
        .review
        .expect("the confirmation carries the mode");
    assert_eq!(mode.global, ReviewScopeState::Unset);
    assert_eq!(mode.clone, ReviewScopeState::Unset);

    let applied = json!({
        "schema": "gentle-shell.desktop-rpc/v1",
        "kind": "response",
        "requestId": "desk-review-set-2",
        "ok": true,
        "data": {
            "status": "applied",
            "enabled": false,
            "scope": "global",
            "changed": true,
            "mode": {"effective": "disabled", "source": "global", "scopes": {"global": "disabled", "clone": "unset"}},
        },
    });
    let state = fold(state, &applied);
    assert_eq!(
        state.panel.review_change,
        Some(ReviewChangeOutcome::Applied {
            enabled: false,
            scope: ReviewScope::Global,
            changed: true,
        })
    );
    let mode = state.panel.review.expect("the applied answer's mode");
    assert_eq!(mode.effective, ReviewEffective::Disabled);
    assert_eq!(mode.source, ReviewSource::Global);
    assert_eq!(mode.global, ReviewScopeState::Disabled);

    let refused = json!({
        "schema": "gentle-shell.desktop-rpc/v1",
        "kind": "response",
        "requestId": "desk-review-set-2",
        "ok": false,
        "error": {"code": "review_mode_busy", "message": "Another change is running"},
    });
    let state = fold(state, &refused);
    assert_eq!(
        state.panel.review_change,
        Some(ReviewChangeOutcome::Refused {
            error: "review_mode_busy".to_owned()
        })
    );
    let mode = state.panel.review.expect("a refusal keeps the mode it had");
    assert_eq!(mode.effective, ReviewEffective::Disabled);
}
