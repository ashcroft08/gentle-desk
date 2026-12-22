//! The status panel over the `/gentle:desktop` channel (status-panel T1,
//! S4-S8): the four sections the desk projects - Tareas, Cambios, Trabajos and
//! Revisión - typed.
//!
//! Every answer below is a frame the installed gentle-pi's own slices project
//! (`crates/gentle-core/tests/fixtures/desktop-rpc-panel.json` quotes them), so
//! the shapes read here are the ones a real child writes.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use gentle_core::chat::fold_panel;
use gentle_core::rpc::panel::{
    cancel_job, cancel_job_request, is_cancel_job_request_id, is_job_output_request_id,
    job_output_request, read_changes, read_jobs, read_review_mode, read_snapshot, CancelJobOutcome,
    ChangeMark, PanelMethod, PanelOutcome, PanelSnapshot, ReviewEffective, ReviewSource, TodoMark,
    CANCEL_JOB, GET_CHANGES, GET_REVIEW_MODE, GET_SNAPSHOT, JOBS_UPDATE_EVENT, LIST_JOBS,
    PANEL_SECTIONS, REVIEW_MODE_CHANGED_EVENT, SESSION_SNAPSHOT_EVENT,
};
use gentle_core::rpc::{
    ChannelReply, DesktopChannel, DesktopClient, DesktopRequest, NoAnswer, SCHEMA,
};
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/desktop-rpc-panel.json");

/// One frame of the fixture, as the child wrote it.
fn frame(name: &str) -> Value {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    fixture
        .get(name)
        .unwrap_or_else(|| panic!("the fixture has no {name}"))
        .clone()
}

fn response(name: &str) -> ChannelReply {
    ChannelReply::Widget(frame(name).to_string())
}

fn capabilities() -> ChannelReply {
    response("capabilities")
}

struct FakeChannel {
    replies: Mutex<VecDeque<ChannelReply>>,
    sent: Mutex<Vec<DesktopRequest>>,
}

impl FakeChannel {
    fn answering(replies: Vec<ChannelReply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
            sent: Mutex::new(Vec::new()),
        })
    }

    fn sent(&self) -> Vec<DesktopRequest> {
        self.sent.lock().unwrap().clone()
    }
}

impl DesktopChannel for FakeChannel {
    fn exchange(&self, request: &DesktopRequest) -> ChannelReply {
        self.sent.lock().unwrap().push(request.clone());
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(ChannelReply::Timeout)
    }
}

fn client(channel: &Arc<FakeChannel>) -> DesktopClient<Arc<FakeChannel>> {
    DesktopClient::new(Arc::clone(channel))
}

// ---------------------------------------------------------------------------
// The requests
// ---------------------------------------------------------------------------

#[test]
fn the_snapshot_request_names_the_five_sections_the_panel_draws() {
    assert_eq!(
        PANEL_SECTIONS,
        ["todo", "changes", "jobs", "review", "agents"]
    );
    let request = PanelMethod::Snapshot
        .request(1)
        .expect("the desk's own request");
    assert_eq!(request.method(), GET_SNAPSHOT);
    assert_eq!(
        *request.params(),
        json!({"sections": ["todo", "changes", "jobs", "review", "agents"]}),
        "a snapshot read names exactly the sections the panel projects"
    );
}

#[test]
fn the_other_three_reads_carry_no_params() {
    for (method, wire) in [
        (PanelMethod::Changes, GET_CHANGES),
        (PanelMethod::Jobs, LIST_JOBS),
        (PanelMethod::Review, GET_REVIEW_MODE),
    ] {
        let request = method.request(7).expect("the desk's own request");
        assert_eq!(request.method(), wire);
        assert_eq!(*request.params(), json!({}), "{wire} takes an empty object");
    }
}

#[test]
fn the_desk_names_its_own_requests_so_an_answer_tells_which_read_it_answers() {
    for method in [
        PanelMethod::Snapshot,
        PanelMethod::Changes,
        PanelMethod::Jobs,
        PanelMethod::Review,
        PanelMethod::Capabilities,
    ] {
        let request = method.request(3).expect("the desk's own request");
        assert_eq!(
            PanelMethod::of_request_id(request.request_id()),
            Some(method),
            "the request id the desk writes is the one it reads back"
        );
        // The channel's own counter ids (`desktop-<n>`) belong to another client.
        assert_eq!(PanelMethod::of_request_id("desktop-3"), None);
        assert_eq!(PanelMethod::of_request_id("desk-panel-get_snapshot"), None);
        assert_eq!(PanelMethod::of_request_id("desk-panel-nonsense-3"), None);
    }
}

// ---------------------------------------------------------------------------
// S4: the todo section
// ---------------------------------------------------------------------------

#[test]
fn a_snapshot_answers_the_todo_list_its_progress_and_the_running_item() {
    let channel = FakeChannel::answering(vec![capabilities(), response("get_snapshot_panel")]);
    let mut client = client(&channel);

    let PanelOutcome::Answered(snapshot) = read_snapshot(&mut client) else {
        panic!("the documented snapshot is an answer");
    };
    let todo = snapshot.todo.expect("the section the answer carried");
    assert_eq!(todo.items.len(), 4);
    assert_eq!(todo.items[0].title, "Read the panel document");
    assert_eq!(
        todo.items[0].state,
        TodoMark::Done,
        "a done item draws its mark"
    );
    assert_eq!(todo.items[1].state, TodoMark::InProgress);
    assert_eq!(
        todo.items[1].note.as_deref(),
        Some("waiting on the fake child"),
        "a running item keeps its own note"
    );
    assert_eq!(todo.items[2].state, TodoMark::Pending);
    assert_eq!(todo.items[3].state, TodoMark::Blocked);
    assert_eq!(todo.items[1].id, 2);
    assert_eq!(todo.current.as_deref(), Some("Wire the desktop channel"));
    assert!(!todo.truncated);
    // "N of M" and the bar read the child's own progress.
    assert_eq!(todo.progress.done, 1);
    assert_eq!(todo.progress.total, 4);
    assert_eq!(todo.progress.open, 2);

    // The snapshot's `review` member is the session's live sidebar state, kept
    // apart from the mode `get_review_mode` answers (S1).
    let status = snapshot
        .review_status
        .expect("the live review state the snapshot carried");
    assert_eq!(status.state, "ready");
    assert_eq!(status.label, "Not reviewed yet");
    assert_eq!(status.scope.as_deref(), Some("Candidate scope unavailable"));
    assert!(
        snapshot.review.is_none(),
        "a snapshot never sets the review mode"
    );

    // The request the desk wrote is its own envelope, not a `desktop-<n>` one.
    let sent = channel.sent();
    assert_eq!(sent[0].method(), "capabilities");
    assert_eq!(sent[1].method(), GET_SNAPSHOT);
    assert_eq!(
        sent[1].request_id(),
        "desk-panel-get_snapshot-1",
        "the client numbers the read the way the fold reads it back"
    );
}

#[test]
fn a_task_state_this_build_does_not_know_is_kept_as_other_never_dropped() {
    let answer = json!({
        "schema": SCHEMA, "kind": "response", "requestId": "desk-panel-get_snapshot-1",
        "ok": true,
        "data": {"todo": {"items": [
            {"id": 9, "title": "An odd state", "state": "escalated", "note": null},
            {"id": 10, "title": "A dropped one", "state": "dropped", "note": null}
        ], "current": null, "truncated": false}}
    });
    let channel = FakeChannel::answering(vec![
        capabilities(),
        ChannelReply::Widget(answer.to_string()),
    ]);

    let PanelOutcome::Answered(snapshot) = read_snapshot(&mut client(&channel)) else {
        panic!("a list with an unknown state is still an answer");
    };
    let todo = snapshot.todo.expect("the section");
    assert_eq!(todo.items[0].state, TodoMark::Other);
    assert_eq!(todo.items[1].state, TodoMark::Dropped);
    // No progress member: the counts are the items' own, and a mark this build
    // does not know is never counted as open work by a guess.
    assert_eq!(todo.progress.done, 0);
    assert_eq!(todo.progress.total, 2);
    assert_eq!(todo.progress.open, 0);
}

#[test]
fn a_snapshot_carries_only_the_sections_it_was_asked_for() {
    let channel = FakeChannel::answering(vec![capabilities(), response("get_snapshot_todo_only")]);

    let PanelOutcome::Answered(snapshot) = read_snapshot(&mut client(&channel)) else {
        panic!("the answer");
    };
    assert!(snapshot.todo.is_some());
    assert!(snapshot.changes.is_none(), "an absent section is absent");
    assert!(snapshot.jobs.is_none());
    assert!(snapshot.review.is_none());
    assert!(snapshot.review_status.is_none());
    assert!(
        snapshot.todo.expect("the section").truncated,
        "the child's own cut flag travels"
    );
}

// ---------------------------------------------------------------------------
// S5: the changes read
// ---------------------------------------------------------------------------

#[test]
fn the_changes_read_answers_opaque_roots_and_one_row_per_file() {
    let channel = FakeChannel::answering(vec![capabilities(), response("get_changes_answer")]);

    let PanelOutcome::Answered(changes) = read_changes(&mut client(&channel)) else {
        panic!("the documented changes answer is an answer");
    };
    assert_eq!(changes.roots.len(), 1);
    assert_eq!(changes.roots[0].id, "root-8a1f0c2d3e44");
    assert_eq!(
        changes.roots[0].label, "gentle-desk-status",
        "the worktree line draws the root's own label, never a path"
    );
    assert_eq!(changes.files.len(), 3);
    assert_eq!(
        changes.files[0].path,
        "crates/backend/src/chat_host/desktop.rs"
    );
    assert_eq!(changes.files[0].mark, ChangeMark::Modified);
    assert_eq!(changes.files[1].mark, ChangeMark::Added);
    assert_eq!(changes.files[2].mark, ChangeMark::Deleted);
    // The file count and the two column totals the tab and the header show.
    assert_eq!(changes.files_count(), 3);
    assert_eq!(changes.added(), 12);
    assert_eq!(changes.deleted(), 44);
    assert!(!changes.truncated);
    assert!(
        changes.counts_pending,
        "a count the child has not read yet travels, so the row can say so"
    );
}

// ---------------------------------------------------------------------------
// S6: the jobs read
// ---------------------------------------------------------------------------

#[test]
fn the_jobs_read_answers_one_row_per_job_with_its_own_times_and_exit_code() {
    let channel = FakeChannel::answering(vec![capabilities(), response("list_jobs_answer")]);

    let PanelOutcome::Answered(jobs) = read_jobs(&mut client(&channel)) else {
        panic!("the documented list is an answer");
    };
    let rows = &jobs.jobs;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].label, "cargo test");
    assert_eq!(rows[0].status, "running");
    assert_eq!(rows[0].started_at, 1_765_000_000_000);
    assert_eq!(rows[0].ended_at, None, "a running job has not ended");
    assert_eq!(rows[1].ended_at, Some(1_764_999_100_000));
    assert_eq!(rows[1].exit_code, Some(0), "an exit code of zero is a code");
    assert_eq!(
        rows[2].exit_code, None,
        "a code the child did not record is absent, never a zero"
    );
}

#[test]
fn a_job_status_this_build_does_not_know_is_not_a_row_it_draws_as_running() {
    let answer = json!({
        "schema": SCHEMA, "kind": "response", "requestId": "desk-panel-list_jobs-1",
        "ok": true,
        "data": {"jobs": [{"id": "job-9", "label": "odd", "status": "suspended", "startedAt": 1}]}
    });
    let channel = FakeChannel::answering(vec![
        capabilities(),
        ChannelReply::Widget(answer.to_string()),
    ]);

    match read_jobs(&mut client(&channel)) {
        PanelOutcome::UnexpectedAnswer(_) => {}
        other => panic!("an entry this contract does not model is no answer: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// S7: the review read
// ---------------------------------------------------------------------------

#[test]
fn the_review_read_answers_the_effective_mode_and_the_layer_it_came_from() {
    let channel = FakeChannel::answering(vec![capabilities(), response("get_review_mode_answer")]);

    let PanelOutcome::Answered(review) = read_review_mode(&mut client(&channel)) else {
        panic!("the documented mode is an answer");
    };
    assert_eq!(review.effective, ReviewEffective::Enabled);
    assert_eq!(
        review.source,
        ReviewSource::Clone,
        "`clone_local` reaches the desk as the clone it is"
    );
}

#[test]
fn a_mode_the_child_could_not_read_is_unknown_and_never_a_guess() {
    let channel = FakeChannel::answering(vec![capabilities(), response("review_mode_unreadable")]);

    let PanelOutcome::Answered(review) = read_review_mode(&mut client(&channel)) else {
        panic!("an unreadable mode is still the child's answer");
    };
    assert_eq!(review.effective, ReviewEffective::Unknown);
    assert_eq!(review.source, ReviewSource::Unknown);
}

// ---------------------------------------------------------------------------
// Degrading: every failure is typed
// ---------------------------------------------------------------------------

#[test]
fn a_refused_read_is_the_childs_own_code_and_never_a_partial_answer() {
    let channel = FakeChannel::answering(vec![capabilities(), response("refused_changes")]);

    match read_changes(&mut client(&channel)) {
        PanelOutcome::Rejected(error) => assert_eq!(error.code, "changes_unavailable"),
        other => panic!("a refusal is typed: {other:?}"),
    }
}

#[test]
fn a_child_without_the_method_is_never_written_the_read() {
    let answer = json!({
        "schema": SCHEMA, "kind": "response", "requestId": "desktop-1",
        "ok": true, "data": {"schema": SCHEMA, "methods": ["capabilities"], "events": []}
    });
    let channel = FakeChannel::answering(vec![ChannelReply::Widget(answer.to_string())]);

    assert_eq!(
        read_snapshot(&mut client(&channel)),
        PanelOutcome::Unsupported
    );
    let sent = channel.sent();
    assert_eq!(sent.len(), 1, "nothing past capabilities was written");
    assert_eq!(sent[0].method(), "capabilities");
}

#[test]
fn a_child_that_never_answers_degrades_to_a_typed_no_answer() {
    // The child answers for its contract and then never answers the read.
    let channel = FakeChannel::answering(vec![capabilities()]);

    assert_eq!(
        read_review_mode(&mut client(&channel)),
        PanelOutcome::NoAnswer(NoAnswer::TimedOut)
    );

    // A child that never answered even its contract is not connected, which is
    // the same silent degradation: nothing was written past the ask.
    let silent = FakeChannel::answering(vec![]);
    assert_eq!(
        read_review_mode(&mut client(&silent)),
        PanelOutcome::NoAnswer(NoAnswer::NotConnected)
    );
}

#[test]
fn a_snapshot_answer_this_contract_does_not_read_is_never_a_partial_one() {
    let channel = FakeChannel::answering(vec![capabilities(), response("get_snapshot_malformed")]);

    match read_snapshot(&mut client(&channel)) {
        PanelOutcome::UnexpectedAnswer(error) => {
            assert!(
                matches!(
                    error,
                    gentle_core::rpc::AnswerError::WrongType { field: "id" }
                ),
                "the broken member is named: {error:?}"
            );
        }
        other => panic!("a malformed section is no answer: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The events the panel folds (S6, S7, S8)
// ---------------------------------------------------------------------------

#[test]
fn a_jobs_update_event_replaces_the_rows_the_panel_holds() {
    let mut panel = PanelSnapshot::default();
    assert!(panel.apply_event(JOBS_UPDATE_EVENT, &frame("jobs_update_event")["data"]));

    let jobs = panel.jobs.expect("the rows the event carried");
    assert_eq!(jobs.jobs.len(), 1);
    assert_eq!(jobs.jobs[0].id, "job-4");
    assert_eq!(jobs.jobs[0].label, "cargo clippy");
}

#[test]
fn a_review_mode_changed_event_sets_the_mode_the_panel_draws() {
    let mut panel = PanelSnapshot::default();
    assert!(panel.apply_event(
        REVIEW_MODE_CHANGED_EVENT,
        &frame("review_mode_changed_event")["data"]
    ));

    let review = panel.review.expect("the mode the event carried");
    assert_eq!(review.effective, ReviewEffective::Enabled);
    assert_eq!(review.source, ReviewSource::Clone);
}

#[test]
fn a_session_snapshot_event_changes_only_the_sections_it_carries() {
    let mut panel = PanelSnapshot::default();
    // The state before the event: a list of three and a review mode.
    panel.apply_event(
        JOBS_UPDATE_EVENT,
        &json!({"jobs": [
            {"id": "job-1", "label": "cargo test", "status": "running", "startedAt": 5}
        ]}),
    );
    assert_eq!(panel.jobs.as_ref().expect("rows").jobs.len(), 1);

    assert!(panel.apply_event(
        SESSION_SNAPSHOT_EVENT,
        &frame("session_snapshot_event")["data"]
    ));

    // The todo section the event carried replaced the panel's own.
    let todo = panel.todo.as_ref().expect("the todo the event carried");
    assert_eq!(todo.current.as_deref(), Some("Draw the tabs"));
    assert_eq!(todo.items.len(), 2);
    // The review member it carried is the session's live sidebar state (S1),
    // exact to the label and scope the child reported, while the mode stays
    // where `get_review_mode` / `review_mode_changed` put it (nothing, here).
    let status = panel
        .review_status
        .as_ref()
        .expect("the live review state the event carried");
    assert_eq!(status.state, "in_review");
    assert_eq!(status.label, "Review in progress");
    assert_eq!(status.scope.as_deref(), Some("status-panel.md"));
    assert!(
        panel.review.is_none(),
        "a snapshot event never sets the review mode"
    );
    // The jobs section it did NOT carry is exactly as it was.
    assert_eq!(
        panel.jobs.as_ref().expect("the rows are kept").jobs[0].label,
        "cargo test",
        "a section an event does not carry is untouched"
    );
}

#[test]
fn an_event_this_build_does_not_know_changes_nothing() {
    let mut panel = PanelSnapshot::default();
    panel.apply_event(
        JOBS_UPDATE_EVENT,
        &json!({"jobs": [
            {"id": "job-1", "label": "cargo test", "status": "running", "startedAt": 5}
        ]}),
    );
    let before = panel.clone();

    assert!(!panel.apply_event(
        "config_changed",
        &frame("an_event_this_build_does_not_know")["data"]
    ));
    assert_eq!(panel, before, "an unknown event is not a change");
}

#[test]
fn a_snapshot_answer_merges_the_sections_it_carries_over_the_panel() {
    let mut panel = PanelSnapshot::default();
    panel.apply_event(
        JOBS_UPDATE_EVENT,
        &json!({"jobs": [
            {"id": "job-4", "label": "cargo clippy", "status": "running", "startedAt": 5}
        ]}),
    );

    let data = &frame("get_snapshot_panel")["data"];
    panel
        .answer(PanelMethod::Snapshot, data)
        .expect("the documented snapshot");

    assert!(panel.todo.is_some());
    // `review` is the feed's `{state, label, scope}` sidebar state in a snapshot,
    // captured live as its own value (S1), never `get_review_mode`'s mode.
    let status = panel
        .review_status
        .as_ref()
        .expect("the live review state the snapshot carried");
    assert_eq!(status.state, "ready");
    assert_eq!(status.label, "Not reviewed yet");
    assert_eq!(status.scope.as_deref(), Some("Candidate scope unavailable"));
    assert!(panel.review.is_none());
    // The feed's own jobs section (running then recent) is the panel's rows too,
    // so the Trabajos tab is live from either source.
    let jobs = panel.jobs.expect("rows");
    assert_eq!(jobs.jobs.len(), 1);
    assert_eq!(jobs.jobs[0].id, "job-1");
    // The changes section of a feed snapshot keeps its own paths-and-worktree
    // shape: Cambios is read from `get_changes` alone (S5), so it is not merged.
    assert!(
        panel.changes.is_none(),
        "a snapshot's changes section never overwrites the get_changes read"
    );
}

#[test]
fn a_null_review_member_clears_the_sidebar_status_and_keeps_the_mode() {
    let mut panel = PanelSnapshot::default();
    assert!(panel.apply_event(
        REVIEW_MODE_CHANGED_EVENT,
        &frame("review_mode_changed_event")["data"]
    ));
    assert!(panel.apply_event(
        SESSION_SNAPSHOT_EVENT,
        &frame("session_snapshot_event")["data"]
    ));
    assert_eq!(
        panel.review_status.as_ref().expect("status").label,
        "Review in progress"
    );

    // A session that ends or swaps reports no review state: null clears the
    // live status without touching the mode its own event set.
    assert!(panel.apply_event(
        SESSION_SNAPSHOT_EVENT,
        &json!({"sections": {"review": null}})
    ));
    assert!(panel.review_status.is_none());
    let mode = panel.review.expect("the review mode is kept");
    assert_eq!(mode.effective, ReviewEffective::Enabled);
    assert_eq!(mode.source, ReviewSource::Clone);

    // The same explicit null in a snapshot answer clears it too.
    panel
        .answer(PanelMethod::Snapshot, &frame("get_snapshot_panel")["data"])
        .expect("the documented snapshot");
    assert!(panel.review_status.is_some());
    panel
        .answer(PanelMethod::Snapshot, &json!({"review": null}))
        .expect("an explicit null review is a valid clear");
    assert!(panel.review_status.is_none());
}

#[test]
fn a_job_output_read_carries_the_id_and_its_response_folds_into_the_panel() {
    let request = job_output_request("job-9").expect("a valid request");
    assert_eq!(request.method(), "get_job_output");
    assert_eq!(request.params(), &json!({ "id": "job-9" }));
    assert!(is_job_output_request_id(request.request_id()));
    assert!(!is_job_output_request_id("desk-panel-get_job_output-1"));

    let payload = json!({
        "schema": SCHEMA,
        "kind": "response",
        "requestId": request.request_id(),
        "ok": true,
        "data": {
            "job": {
                "id": "job-9",
                "label": "prueba job 5 segundos",
                "status": "exited",
                "startedAt": 1000,
                "endedAt": 6000,
                "exitCode": 0
            },
            "output": "hola\nmundo",
            "truncated": true
        }
    });
    let raw = json!({
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()]
    });
    let folded = fold_panel(PanelSnapshot::default(), &raw);
    let output = folded.job_output.expect("the job output answer");
    assert_eq!(output.job.id, "job-9");
    assert_eq!(output.job.label, "prueba job 5 segundos");
    assert_eq!(output.output, "hola\nmundo");
    assert!(output.truncated);
}

#[test]
fn a_capabilities_read_names_the_method_and_folds_the_advertised_methods_into_the_panel() {
    let request = PanelMethod::Capabilities
        .request(1)
        .expect("the desk's own request");
    assert_eq!(request.method(), "capabilities");
    assert_eq!(request.params(), &json!({}));
    assert_eq!(request.request_id(), "desk-panel-capabilities-1");
    assert_eq!(
        PanelMethod::of_request_id(request.request_id()),
        Some(PanelMethod::Capabilities)
    );

    let payload = json!({
        "schema": SCHEMA,
        "kind": "response",
        "requestId": request.request_id(),
        "ok": true,
        "data": frame("capabilities")["data"],
    });
    let raw = json!({
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()]
    });
    let folded = fold_panel(PanelSnapshot::default(), &raw);
    let capabilities = folded.capabilities.expect("the capabilities answer");
    assert!(capabilities.supports("cancel_job"));
    assert!(capabilities.supports(GET_SNAPSHOT));
    assert!(!capabilities.supports("not_a_method"));
}

#[test]
fn a_cancel_job_read_carries_the_id_and_checks_the_advertised_capability() {
    let request = cancel_job_request("job-9").expect("a valid request");
    assert_eq!(request.method(), "cancel_job");
    assert_eq!(request.params(), &json!({ "id": "job-9" }));
    assert_eq!(request.request_id(), "desk-job-cancel-1");
    assert!(is_cancel_job_request_id(request.request_id()));
    assert!(!is_cancel_job_request_id("desk-panel-cancel_job-1"));

    let answer = json!({
        "schema": SCHEMA,
        "kind": "response",
        "requestId": request.request_id(),
        "ok": true,
        "data": {
            "job": {
                "id": "job-9",
                "label": "cargo test",
                "status": "stopped",
                "startedAt": 1000,
                "endedAt": 2000
            }
        }
    });
    let channel = FakeChannel::answering(vec![
        capabilities(),
        ChannelReply::Widget(answer.to_string()),
    ]);
    let mut client = client(&channel);

    let CancelJobOutcome::Cancelled { job } = cancel_job(&mut client, "job-9") else {
        panic!("the documented cancel answer is a cancel");
    };
    assert_eq!(job.id, "job-9");
    assert_eq!(job.status, "stopped");
    assert_eq!(job.ended_at, Some(2000));

    let sent = channel.sent();
    assert_eq!(sent.len(), 2, "capabilities, then the cancel itself");
    assert_eq!(sent[0].method(), "capabilities");
    assert_eq!(sent[1].request_id(), "desk-job-cancel-1");
    assert_eq!(sent[1].method(), CANCEL_JOB);
    assert_eq!(sent[1].params(), &json!({ "id": "job-9" }));
}

#[test]
fn a_cancel_job_the_child_does_not_advertise_is_never_written() {
    let answer = json!({
        "schema": SCHEMA, "kind": "response", "requestId": "desktop-1",
        "ok": true, "data": {"schema": SCHEMA, "methods": ["capabilities"], "events": []}
    });
    let channel = FakeChannel::answering(vec![ChannelReply::Widget(answer.to_string())]);
    let mut client = client(&channel);

    assert_eq!(
        cancel_job(&mut client, "job-1"),
        CancelJobOutcome::Unsupported
    );
    let sent = channel.sent();
    assert_eq!(sent.len(), 1, "nothing past capabilities was written");
    assert_eq!(sent[0].method(), "capabilities");
}

#[test]
fn a_refused_cancel_is_the_childs_own_code() {
    let answer = json!({
        "schema": SCHEMA, "kind": "response", "requestId": "desk-job-cancel-1",
        "ok": false,
        "error": {"code": "not_found", "message": "No background job with that id in this session"}
    });
    let channel = FakeChannel::answering(vec![
        capabilities(),
        ChannelReply::Widget(answer.to_string()),
    ]);
    let mut client = client(&channel);

    match cancel_job(&mut client, "ghost") {
        CancelJobOutcome::Rejected(error) => assert_eq!(error.code, "not_found"),
        other => panic!("a refusal is typed: {other:?}"),
    }
}

#[test]
fn a_jobs_update_after_a_cancel_reflects_the_stopped_row() {
    let mut panel = PanelSnapshot::default();
    assert!(panel.apply_event(
        JOBS_UPDATE_EVENT,
        &json!({"jobs": [
            {"id": "job-1", "label": "CI", "status": "running", "startedAt": 1000}
        ]})
    ));
    assert_eq!(panel.jobs.as_ref().expect("rows").jobs[0].status, "running");

    assert!(panel.apply_event(
        JOBS_UPDATE_EVENT,
        &json!({"jobs": [
            {"id": "job-1", "label": "CI", "status": "stopped", "startedAt": 1000, "endedAt": 2000}
        ]})
    ));
    let job = &panel.jobs.expect("rows").jobs[0];
    assert_eq!(job.status, "stopped");
    assert_eq!(job.ended_at, Some(2000));
}
