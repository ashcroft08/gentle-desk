//! The status panel over the `/gentle:desktop` channel (status-panel T1, S4-S8).
//!
//! The panel beside the chat draws four of the child's own projections, and this
//! module is their wire contract: Tareas (S4) from `get_snapshot`'s `todo`
//! section, Cambios (S5) from `get_changes`, Trabajos (S6) from `list_jobs`, and
//! Revisión (S7, S1) from `get_review_mode`'s mode beside the live sidebar state
//! `{state, label, scope}` snapshots and `session_snapshot` events carry. The
//! child also pushes the same state as events (`session_snapshot` carrying only
//! the sections that changed, `jobs_update`, `review_mode_changed`), so a section
//! has two sources and one shape here: [`PanelSnapshot`].
//!
//! Two identities matter and neither is the client's usual one:
//!
//! - a snapshot read names the sections it wants (`sections: [...]`), and a
//!   read that names none is the child's legacy snapshot, which this panel never
//!   asks for;
//! - the desk names its OWN requests ([`PanelMethod::request_id`]), so the frame
//!   that answers one is recognisable when it comes back through the chat's
//!   event fold - a `kind: "response"` envelope carries no method, only the
//!   request id the client chose.
//!
//! Nothing here runs a child, keeps a cache or reads a clock: [`read_snapshot`]
//! and its three siblings are one round trip each over the existing
//! [`DesktopClient`], and every failure is a typed [`PanelOutcome`] so the panel
//! degrades to what it already drew.

use serde_json::{json, Map, Value};

use super::answer::{
    as_object, optional_array, optional_object, optional_str, required_bool, required_member,
    required_str, AnswerError,
};
use super::desktop::{
    DesktopCapabilities, DesktopChannel, DesktopClient, DesktopError, DesktopOutcome, NoAnswer,
    RequestError,
};

/// The method that answers the requested feed sections.
pub const GET_SNAPSHOT: &str = "get_snapshot";
/// The method that answers the changed files of the session's worktrees.
pub const GET_CHANGES: &str = "get_changes";
/// The method that answers the session's background jobs.
pub const LIST_JOBS: &str = "list_jobs";
/// The method that answers one job's bounded output tail.
pub const GET_JOB_OUTPUT: &str = "get_job_output";
/// The method that cancels one running background job.
pub const CANCEL_JOB: &str = "cancel_job";
/// The method that answers the receipt-driven-development mode in effect.
pub const GET_REVIEW_MODE: &str = "get_review_mode";

/// The event that carries the feed sections that changed.
pub const SESSION_SNAPSHOT_EVENT: &str = "session_snapshot";
/// The event that carries the session's job list after a registry change.
pub const JOBS_UPDATE_EVENT: &str = "jobs_update";
/// The event that carries the review mode after a change.
pub const REVIEW_MODE_CHANGED_EVENT: &str = "review_mode_changed";

/// The write that changes the receipt-driven-development switch: the first call
/// answers a confirmation and writes nothing, and a second carrying that
/// confirmation's token writes (the switch is the user's).
pub const SET_REVIEW_MODE: &str = "set_review_mode";

/// The desk's own request ids for the two calls of a review-mode change: the
/// ask and the confirmed write. The fold reads the prefix back, the answer's
/// `status` says which one it is.
pub const REVIEW_SET_ASK_ID: &str = "desk-review-set-1";
pub const REVIEW_SET_CONFIRM_ID: &str = "desk-review-set-2";

/// Whether `id` names one of the desk's review-mode writes.
pub fn is_review_set_request_id(id: &str) -> bool {
    id == REVIEW_SET_ASK_ID || id == REVIEW_SET_CONFIRM_ID
}

/// The sections the panel projects, in the order it asks for them: the four
/// tabs of S4-S7. The child's contract allows sixteen; a panel read names these
/// four and nothing else, so an answer carries no identity, no cost and no
/// activity.
pub const PANEL_SECTIONS: [&str; 5] = ["todo", "changes", "jobs", "review", "agents"];

/// The prefix of every request id the desk writes for a panel read.
const REQUEST_PREFIX: &str = "desk-panel";
/// The prefix of the desk request that asks one job for its output tail.
const JOB_OUTPUT_PREFIX: &str = "desk-job-output";
/// The one sequence number a job-output read uses (one chat, serialized client).
const JOB_OUTPUT_SEQ: u64 = 1;
/// The prefix of the desk request that cancels one job.
const JOB_CANCEL_PREFIX: &str = "desk-job-cancel";
/// The one sequence number a job cancel uses (one chat, serialized client).
const JOB_CANCEL_SEQ: u64 = 1;

/// The sequence number a desk read uses. It is fixed on purpose: one chat has
/// one serialized client, so two reads of the same method never overlap, and the
/// fold reads the METHOD out of the id rather than a counter it cannot see.
const REQUEST_SEQ: u64 = 1;

/// Which panel read a request id names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelMethod {
    /// `get_snapshot { sections: [...] }`.
    Snapshot,
    /// `get_changes {}`.
    Changes,
    /// `list_jobs {}`.
    Jobs,
    /// `get_review_mode {}`.
    Review,
    /// `capabilities {}`: what the child advertises, so the panel knows which
    /// controls the channel supports (for example `cancel_job`).
    Capabilities,
}

impl PanelMethod {
    /// The channel's own method name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Snapshot => GET_SNAPSHOT,
            Self::Changes => GET_CHANGES,
            Self::Jobs => LIST_JOBS,
            Self::Review => GET_REVIEW_MODE,
            Self::Capabilities => super::desktop::CAPABILITIES,
        }
    }

    /// The params the channel accepts: the four sections for a snapshot read, an
    /// empty object for the other reads (any other key is `invalid_request`).
    pub fn params(self) -> Value {
        match self {
            Self::Snapshot => json!({ "sections": PANEL_SECTIONS }),
            Self::Changes | Self::Jobs | Self::Review | Self::Capabilities => json!({}),
        }
    }

    /// The request id the desk writes for its `seq`-th read of this method.
    ///
    /// It names the method, because a response envelope carries no method: the
    /// fold that receives the answer has nothing else to read it by.
    pub fn request_id(self, seq: u64) -> String {
        format!("{REQUEST_PREFIX}-{}-{seq}", self.as_str())
    }

    /// The method a desk request id names, or `None` for an id the desk did not
    /// write (the channel's own `desktop-<n>`, or a malformed one).
    pub fn of_request_id(id: &str) -> Option<Self> {
        let rest = id.strip_prefix(REQUEST_PREFIX)?.strip_prefix('-')?;
        let (method, seq) = rest.rsplit_once('-')?;
        if seq.is_empty() || !seq.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        match method {
            GET_SNAPSHOT => Some(Self::Snapshot),
            GET_CHANGES => Some(Self::Changes),
            LIST_JOBS => Some(Self::Jobs),
            GET_REVIEW_MODE => Some(Self::Review),
            super::desktop::CAPABILITIES => Some(Self::Capabilities),
            _ => None,
        }
    }

    /// The request the desk writes for this read.
    pub fn request(self, seq: u64) -> Result<super::desktop::DesktopRequest, RequestError> {
        super::desktop::DesktopRequest::new(self.request_id(seq), self.as_str(), self.params())
    }

    /// The request the desk writes for its one panel read of this method.
    pub fn panel_request(self) -> Result<super::desktop::DesktopRequest, RequestError> {
        self.request(REQUEST_SEQ)
    }
}

/// A task's state mark, as the child's own list spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoMark {
    Pending,
    InProgress,
    Blocked,
    Done,
    Dropped,
    /// A state this build does not know: shown as a neutral mark, never dropped.
    Other,
}

impl TodoMark {
    /// The mark named by the child's wire string.
    pub fn parse(value: &str) -> Self {
        match value {
            "pending" => Self::Pending,
            "in_progress" => Self::InProgress,
            "blocked" => Self::Blocked,
            "done" => Self::Done,
            "dropped" => Self::Dropped,
            _ => Self::Other,
        }
    }
}

/// One task of the child's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    /// The child's own task number, drawn as `#<id>`.
    pub id: i64,
    pub title: String,
    pub state: TodoMark,
    /// The note a task carries - the reason a blocked one waits, the active form
    /// of a running one.
    pub note: Option<String>,
}

/// "N of M" and the bar under it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TodoProgress {
    pub done: u32,
    pub total: u32,
    pub open: u32,
}

/// The child's task list (S4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoPanel {
    pub items: Vec<TodoItem>,
    /// The title of the task in progress, when one is.
    pub current: Option<String>,
    pub progress: TodoProgress,
    /// The child cut its own list: the panel says so instead of pretending the
    /// items it holds are all of them.
    pub truncated: bool,
}

impl TodoPanel {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "todo")?;
        let items = required_member(object, "items")?
            .as_array()
            .ok_or(AnswerError::WrongType { field: "items" })?
            .iter()
            .map(TodoItem::of)
            .collect::<Result<Vec<_>, _>>()?;
        let progress = match optional_object(object, "progress")? {
            Some(progress) => TodoProgress {
                done: count(progress, "done")?,
                total: count(progress, "total")?,
                open: count(progress, "open")?,
            },
            // No progress member: the items' own states are the counts, which is
            // what a list the child did not total still tells the truth about.
            None => TodoProgress {
                done: items
                    .iter()
                    .filter(|item| item.state == TodoMark::Done)
                    .count() as u32,
                total: items.len() as u32,
                open: items
                    .iter()
                    .filter(|item| {
                        matches!(
                            item.state,
                            TodoMark::Pending | TodoMark::InProgress | TodoMark::Blocked
                        )
                    })
                    .count() as u32,
            },
        };
        Ok(Self {
            items,
            current: optional_str(object, "current")?,
            progress,
            truncated: required_bool(object, "truncated")?,
        })
    }
}

impl TodoItem {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "items")?;
        let id = required_member(object, "id")?
            .as_i64()
            .ok_or(AnswerError::WrongType { field: "id" })?;
        Ok(Self {
            id,
            title: required_str(object, "title")?,
            state: TodoMark::parse(&required_str(object, "state")?),
            note: optional_str(object, "note")?,
        })
    }
}

/// One file's change, as the child's tracker spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeMark {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    /// A status this build does not know: shown as a neutral mark.
    Other,
}

impl ChangeMark {
    /// The mark named by the child's wire string.
    pub fn parse(value: &str) -> Self {
        match value {
            "modified" => Self::Modified,
            "added" => Self::Added,
            "deleted" => Self::Deleted,
            "renamed" => Self::Renamed,
            "untracked" => Self::Untracked,
            _ => Self::Other,
        }
    }

    /// The letter the row draws, or `?` for a status this build does not know.
    pub fn letter(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Renamed => "R",
            Self::Untracked => "U",
            Self::Other => "?",
        }
    }
}

/// One worktree root, as the child labels it: an opaque id and a display name,
/// never a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRoot {
    pub id: String,
    pub label: String,
}

/// One changed file (S5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    /// The id of the root that holds it.
    pub root: String,
    /// The path relative to that root.
    pub path: String,
    pub mark: ChangeMark,
    pub added: u32,
    pub deleted: u32,
}

/// The session's changed files (S5): the worktree line, then one row per file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangesPanel {
    pub roots: Vec<ChangeRoot>,
    pub files: Vec<ChangedFile>,
    /// The child capped its file list.
    pub truncated: bool,
    /// Some line counts are still being read, so a zero may be a "not yet".
    pub counts_pending: bool,
}

impl ChangesPanel {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "changes")?;
        let roots = required_member(object, "roots")?
            .as_array()
            .ok_or(AnswerError::WrongType { field: "roots" })?
            .iter()
            .map(ChangeRoot::of)
            .collect::<Result<Vec<_>, _>>()?;
        let files = required_member(object, "files")?
            .as_array()
            .ok_or(AnswerError::WrongType { field: "files" })?
            .iter()
            .map(ChangedFile::of)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            roots,
            files,
            truncated: required_bool(object, "truncated")?,
            counts_pending: optional_bool_true(object, "countsPending")?,
        })
    }

    /// How many files the answer carries.
    pub fn files_count(&self) -> u32 {
        self.files.len() as u32
    }

    /// The additions of every file it carries.
    pub fn added(&self) -> u64 {
        self.files.iter().map(|file| u64::from(file.added)).sum()
    }

    /// The deletions of every file it carries.
    pub fn deleted(&self) -> u64 {
        self.files.iter().map(|file| u64::from(file.deleted)).sum()
    }
}

impl ChangeRoot {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "roots")?;
        Ok(Self {
            id: required_str(object, "id")?,
            label: required_str(object, "label")?,
        })
    }
}

impl ChangedFile {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "files")?;
        Ok(Self {
            root: required_str(object, "root")?,
            path: required_str(object, "path")?,
            mark: ChangeMark::parse(&required_str(object, "status")?),
            added: count(object, "added")?,
            deleted: count(object, "deleted")?,
        })
    }
}

/// One background job (S6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRow {
    pub id: String,
    pub label: String,
    /// The child's own status word: `running`, `exited`, `stopped` or `failed`.
    pub status: String,
    /// Epoch milliseconds the job started at.
    pub started_at: u64,
    /// Epoch milliseconds it ended at, absent while it runs.
    pub ended_at: Option<u64>,
    /// The code it exited with, absent when the child recorded none.
    pub exit_code: Option<i64>,
}

/// One job's bounded output tail (get_job_output), parsed before it reaches the view.
#[derive(Debug, Clone, PartialEq)]
pub struct JobOutputPanel {
    pub job: JobRow,
    pub output: String,
    pub truncated: bool,
}

impl JobOutputPanel {
    pub(crate) fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "job_output")?;
        let job_value = required_member(object, "job")?;
        Ok(Self {
            job: JobRow::of(job_value, false)?,
            output: required_str(object, "output")?,
            truncated: required_bool(object, "truncated")?,
        })
    }
}

/// The desk request that reads one background job's output tail.
pub fn job_output_request(job_id: &str) -> Result<super::desktop::DesktopRequest, RequestError> {
    super::desktop::DesktopRequest::new(
        format!("{JOB_OUTPUT_PREFIX}-{JOB_OUTPUT_SEQ}"),
        GET_JOB_OUTPUT,
        json!({ "id": job_id }),
    )
}

/// Whether a request id names the desk's job-output read.
pub fn is_job_output_request_id(id: &str) -> bool {
    let Some(rest) = id
        .strip_prefix(JOB_OUTPUT_PREFIX)
        .and_then(|rest| rest.strip_prefix('-'))
    else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
}

/// The desk request that cancels one background job: `cancel_job { id }`.
///
/// The params are exactly the job id (`cancel_job` and `get_job_output` share
/// the channel's strict `{ id }` shape), and the desk names its own request id
/// so the answer is recognisable in the chat's own frame stream.
pub fn cancel_job_request(job_id: &str) -> Result<super::desktop::DesktopRequest, RequestError> {
    super::desktop::DesktopRequest::new(
        format!("{JOB_CANCEL_PREFIX}-{JOB_CANCEL_SEQ}"),
        CANCEL_JOB,
        json!({ "id": job_id }),
    )
}

/// Whether a request id names the desk's job cancel.
pub fn is_cancel_job_request_id(id: &str) -> bool {
    let Some(rest) = id
        .strip_prefix(JOB_CANCEL_PREFIX)
        .and_then(|rest| rest.strip_prefix('-'))
    else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
}

/// What one `cancel_job` attempt came to.
///
/// The answer carries the job's actual post-action projection (`{ job: ... }`),
/// never an echo of the request. A job that was already terminal answers its
/// unchanged terminal state (with no `jobs_update` event); a running one stops
/// and the child follows the response with one `jobs_update`.
#[derive(Debug, Clone, PartialEq)]
pub enum CancelJobOutcome {
    /// The child accepted the cancel and answered the post-action job.
    Cancelled { job: JobRow },
    /// The child refused (`not_found`, `jobs_unavailable`, `invalid_request`, ...).
    Rejected(DesktopError),
    /// The child's `capabilities` does not list `cancel_job`: nothing was written.
    Unsupported,
    /// No usable answer: an inactive host, a timeout, a closed child, or no
    /// resolved contract.
    NoAnswer(NoAnswer),
    /// The request broke a contract limit and never left.
    InvalidRequest(RequestError),
    /// The child answered `ok`, but not this contract's answer.
    UnexpectedAnswer(AnswerError),
}

/// Asks one chat's child to cancel `job_id`, through a client that keeps that
/// chat's own cached capabilities.
///
/// Support is never inferred: the client's `capabilities` is asked first when it
/// has none, and a child that does not advertise `cancel_job` answers
/// [`CancelJobOutcome::Unsupported`] without writing the cancel. The request
/// itself is [`cancel_job_request`], written under the desk's own request id.
pub fn cancel_job<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
    job_id: &str,
) -> CancelJobOutcome {
    if client.capabilities().is_none() {
        client.connect();
    }
    if client.capabilities().is_some() && !client.supports(CANCEL_JOB) {
        return CancelJobOutcome::Unsupported;
    }
    let request = match cancel_job_request(job_id) {
        Ok(request) => request,
        Err(error) => return CancelJobOutcome::InvalidRequest(error),
    };
    match client.ask_as(request.request_id(), CANCEL_JOB, request.params().clone()) {
        DesktopOutcome::Data { data, .. } => match parse_cancel_job(&data) {
            Ok(job) => CancelJobOutcome::Cancelled { job },
            Err(error) => CancelJobOutcome::UnexpectedAnswer(error),
        },
        DesktopOutcome::Rejected { error, .. } => CancelJobOutcome::Rejected(error),
        DesktopOutcome::Unsupported { .. } => CancelJobOutcome::Unsupported,
        DesktopOutcome::NoAnswer(reason) => CancelJobOutcome::NoAnswer(reason),
        DesktopOutcome::Invalid(error) => CancelJobOutcome::InvalidRequest(error),
    }
}

/// Reads the `cancel_job` answer: `{ job: <DesktopJobEntry> }`.
fn parse_cancel_job(data: &Value) -> Result<JobRow, AnswerError> {
    let object = as_object(data, "cancel_job")?;
    let job = required_member(object, "job")?;
    JobRow::of(job, false)
}

/// The session's background jobs (S6), display only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobsPanel {
    pub jobs: Vec<JobRow>,
}

impl JobsPanel {
    /// The `list_jobs` answer and the `jobs_update` event: `{ jobs: [...] }`.
    fn of_list(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "jobs")?;
        let entries = required_member(object, "jobs")?
            .as_array()
            .ok_or(AnswerError::WrongType { field: "jobs" })?;
        Ok(Self {
            jobs: entries
                .iter()
                .map(|entry| JobRow::of(entry, false))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// The feed's own `jobs` section: `{ running: [...], recent: [...] }`. A
    /// running entry carries no status word of its own, so the section it sits
    /// in is the word.
    fn of_section(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "jobs")?;
        let mut jobs = Vec::new();
        for entry in optional_array(object, "running")? {
            jobs.push(JobRow::of(entry, true)?);
        }
        for entry in optional_array(object, "recent")? {
            jobs.push(JobRow::of(entry, false)?);
        }
        Ok(Self { jobs })
    }
}

impl JobRow {
    fn of(value: &Value, running: bool) -> Result<Self, AnswerError> {
        let object = as_object(value, "jobs")?;
        let status = match optional_str(object, "status")? {
            Some(status) if is_job_status(&status) => status,
            Some(status) => {
                return Err(AnswerError::UnknownValue {
                    field: "status",
                    value: status,
                })
            }
            // A running entry of the feed's section carries no status word.
            None if running => "running".to_owned(),
            None => return Err(AnswerError::MissingField { field: "status" }),
        };
        Ok(Self {
            id: required_str(object, "id")?,
            label: required_str(object, "label")?,
            status,
            started_at: u64_count(object, "startedAt")?,
            ended_at: optional_u64(object, "endedAt")?,
            exit_code: optional_member(object, "exitCode")?
                .filter(|value| !value.is_null())
                .map(|value| {
                    value
                        .as_i64()
                        .ok_or(AnswerError::WrongType { field: "exitCode" })
                })
                .transpose()?,
        })
    }
}

/// One subagent of the feed's `agents` section (desktop-feed.ts): the safe
/// projection the modal draws beside the helpers rows (id, name/agent, state,
/// step, model, thinking, spend).
#[derive(Debug, Clone, PartialEq)]
pub struct AgentItem {
    pub id: String,
    pub name: String,
    pub state: String,
    pub step: String,
    pub model: String,
    pub thinking: Option<String>,
    pub tokens: f64,
    pub cost: f64,
}

/// The feed's `agents` section: the live subagents plus the session spend.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentsPanel {
    pub items: Vec<AgentItem>,
    pub active: u32,
    pub runs: u32,
    pub tokens: f64,
    pub cost: f64,
}

impl AgentsPanel {
    fn of_section(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "agents")?;
        let items = required_member(object, "items")?
            .as_array()
            .ok_or(AnswerError::WrongType { field: "items" })?
            .iter()
            .map(AgentItem::of)
            .collect::<Result<Vec<_>, _>>()?;
        let spend = optional_member(object, "spend")?;
        let spend_obj = match spend {
            Some(value) if !value.is_null() => Some(as_object(value, "spend")?),
            _ => None,
        };
        Ok(Self {
            items,
            active: u32_count(object, "active")?,
            runs: spend_obj
                .map(|map| u32_count(map, "runs"))
                .transpose()?
                .unwrap_or(0),
            tokens: spend_obj
                .map(|map| f64_count(map, "tokens"))
                .transpose()?
                .unwrap_or(0.0),
            cost: spend_obj
                .map(|map| f64_count(map, "cost"))
                .transpose()?
                .unwrap_or(0.0),
        })
    }
}

impl AgentItem {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "agent")?;
        let spend = optional_member(object, "spend")?
            .filter(|value| !value.is_null())
            .map(|value| as_object(value, "spend"))
            .transpose()?;
        Ok(Self {
            id: required_str(object, "id")?,
            name: required_str(object, "name")?,
            state: required_str(object, "state")?,
            step: required_str(object, "step")?,
            model: optional_str(object, "model")?.unwrap_or_default(),
            thinking: optional_str(object, "thinking")?,
            tokens: spend
                .map(|map| f64_count(map, "tokens"))
                .transpose()?
                .unwrap_or(0.0),
            cost: spend
                .map(|map| f64_count(map, "cost"))
                .transpose()?
                .unwrap_or(0.0),
        })
    }
}

fn f64_count(map: &Map<String, Value>, key: &'static str) -> Result<f64, AnswerError> {
    match optional_member(map, key)? {
        None => Ok(0.0),
        Some(value) if value.is_null() => Ok(0.0),
        Some(value) => value
            .as_f64()
            .filter(|number| number.is_finite())
            .ok_or(AnswerError::WrongType { field: "number" }),
    }
}

fn u32_count(map: &Map<String, Value>, key: &'static str) -> Result<u32, AnswerError> {
    Ok(u32::try_from(u64_count(map, key)?).unwrap_or(u32::MAX))
}

/// The four status words the child's registry uses.
fn is_job_status(status: &str) -> bool {
    matches!(status, "running" | "exited" | "stopped" | "failed")
}

/// The review mode in effect (S7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewEffective {
    Enabled,
    Disabled,
    /// The child could not read the mode: the panel draws a dash, never a guess.
    Unknown,
}

/// The layer that decided it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewSource {
    Default,
    Global,
    Clone,
    Unknown,
}

/// One stored review-mode setting as `get_review_mode` reports it in `scopes`:
/// this repository's setting and the machine-wide one, separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewScopeState {
    Enabled,
    Disabled,
    /// No stored setting at this scope: this layer decides nothing.
    Unset,
    /// This build could not read it, or the child sent a value it does not know.
    Unknown,
}

/// Which stored setting a review-mode change names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewScope {
    /// This repository's setting.
    Clone,
    /// The machine-wide setting.
    Global,
}

impl ReviewScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clone => "clone",
            Self::Global => "global",
        }
    }

    pub fn of(value: &str) -> Option<Self> {
        match value {
            "clone" => Some(Self::Clone),
            "global" => Some(Self::Global),
            _ => None,
        }
    }
}

/// The receipt-driven-development mode of this session (S7), with the two
/// stored settings `scopes` reports beside the result they decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewPanel {
    pub effective: ReviewEffective,
    pub source: ReviewSource,
    /// The machine-wide setting (`scopes.global`).
    pub global: ReviewScopeState,
    /// This repository's setting (`scopes.clone`).
    pub clone: ReviewScopeState,
}

/// One review-mode change the desk asks the child for. The switch is the user's:
/// without a token the child only answers the confirmation to show a human, and
/// only the resend carrying that token writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewChangeRequest {
    pub enabled: bool,
    pub scope: ReviewScope,
    pub token: Option<String>,
}

impl ReviewChangeRequest {
    /// The desk's own request id for this call.
    pub fn request_id(&self) -> &'static str {
        match self.token {
            Some(_) => REVIEW_SET_CONFIRM_ID,
            None => REVIEW_SET_ASK_ID,
        }
    }

    /// The params the child's `set_review_mode` takes: `enabled`, `scope` and,
    /// on the confirmed resend, `confirmationToken`.
    pub fn params(&self) -> Value {
        match &self.token {
            Some(token) => json!({
                "enabled": self.enabled,
                "scope": self.scope.as_str(),
                "confirmationToken": token,
            }),
            None => json!({ "enabled": self.enabled, "scope": self.scope.as_str() }),
        }
    }

    /// The channel request the desk sends as an ordinary prompt.
    pub fn panel_request(&self) -> Result<super::desktop::DesktopRequest, RequestError> {
        super::desktop::DesktopRequest::new(self.request_id(), SET_REVIEW_MODE, self.params())
    }
}

/// What one `set_review_mode` answer came to, as the panel holds it for the
/// screen to act on: the confirmation to show a human, the applied result, or
/// the child's refusal code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewChangeOutcome {
    /// The child asks the human to confirm: `title` and `message` are shown
    /// verbatim and `token` is what the confirmed resend carries (it never
    /// travels to the page).
    Confirmation {
        enabled: bool,
        scope: ReviewScope,
        title: String,
        message: String,
        token: String,
    },
    /// The switch was written (or was already the wanted value): `changed`
    /// says whether the re-read mode moved, and the mode itself is folded into
    /// `PanelSnapshot.review`.
    Applied {
        enabled: bool,
        scope: ReviewScope,
        changed: bool,
    },
    /// The child refused or the request could not be made: its error code
    /// (`review_unavailable`, `review_mode_busy`, `invalid_request`, ...).
    Refused { error: String },
}

impl ReviewChangeOutcome {
    /// Reads one `set_review_mode` answer. Anything that is not the contract's
    /// shape is an invalid answer (the caller turns it into a refusal).
    pub(crate) fn of(data: &Value) -> Result<Self, AnswerError> {
        let object = as_object(data, "set_review_mode")?;
        let status = required_str(object, "status")?;
        let enabled = object
            .get("enabled")
            .and_then(Value::as_bool)
            .ok_or(AnswerError::WrongType { field: "enabled" })?;
        let scope = match object.get("scope").and_then(Value::as_str) {
            Some(value) => ReviewScope::of(value).ok_or(AnswerError::UnknownValue {
                field: "scope",
                value: value.to_owned(),
            })?,
            None => return Err(AnswerError::WrongType { field: "scope" }),
        };
        match status.as_str() {
            "confirmation_required" => {
                let confirmation = object
                    .get("confirmation")
                    .and_then(Value::as_object)
                    .ok_or(AnswerError::WrongType {
                        field: "confirmation",
                    })?;
                Ok(Self::Confirmation {
                    enabled,
                    scope,
                    title: required_str(confirmation, "title")?,
                    message: required_str(confirmation, "message")?,
                    token: required_str(confirmation, "token")?,
                })
            }
            "applied" => {
                let changed = object
                    .get("changed")
                    .and_then(Value::as_bool)
                    .ok_or(AnswerError::WrongType { field: "changed" })?;
                Ok(Self::Applied {
                    enabled,
                    scope,
                    changed,
                })
            }
            other => Err(AnswerError::UnknownValue {
                field: "status",
                value: other.to_owned(),
            }),
        }
    }
}

/// The live review state the session's sidebar reports (S1): `{state, label,
/// scope}`.
///
/// This is the review PROGRESS a session publishes in `get_snapshot` answers and
/// `session_snapshot` events (for example "Reviewers running…", "Review in
/// progress", "Needs your consent", "✓ Approved"), distinct from the
/// receipt-driven-development MODE `get_review_mode` answers ([`ReviewPanel`]).
/// Both travel under the wire's `review` member in their own shapes, so they are
/// kept side by side instead of one overwriting the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewStatus {
    /// The child's own state word, kept verbatim even when this build does not
    /// know it.
    pub state: String,
    /// The label the child draws for that state, shown exactly as reported.
    pub label: String,
    /// The scope the review covers, when the child reported one.
    pub scope: Option<String>,
}

impl ReviewStatus {
    fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "review")?;
        Ok(Self {
            state: required_str(object, "state")?,
            label: required_str(object, "label")?,
            scope: optional_str(object, "scope")?,
        })
    }
}

impl ReviewPanel {
    pub(crate) fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "review")?;
        let scopes = object.get("scopes").and_then(Value::as_object);
        Ok(ReviewPanel {
            effective: match required_str(object, "effective")?.as_str() {
                "enabled" => ReviewEffective::Enabled,
                "disabled" => ReviewEffective::Disabled,
                "unknown" => ReviewEffective::Unknown,
                other => {
                    return Err(AnswerError::UnknownValue {
                        field: "effective",
                        value: other.to_owned(),
                    })
                }
            },
            source: match required_str(object, "source")?.as_str() {
                "default" => ReviewSource::Default,
                "global" => ReviewSource::Global,
                "clone" => ReviewSource::Clone,
                "unknown" => ReviewSource::Unknown,
                other => {
                    return Err(AnswerError::UnknownValue {
                        field: "source",
                        value: other.to_owned(),
                    })
                }
            },
            // `scopes` names the two stored settings beside the result: an absent
            // or unknown value reads as Unknown, never as off.
            global: scope_state(scopes.and_then(|scopes| scopes.get("global"))),
            clone: scope_state(scopes.and_then(|scopes| scopes.get("clone"))),
        })
    }
}

/// One stored scope's setting as the child spells it: `enabled`, `disabled`,
/// `unset`; anything else (or nothing) is Unknown.
fn scope_state(value: Option<&Value>) -> ReviewScopeState {
    match value.and_then(Value::as_str) {
        Some("enabled") => ReviewScopeState::Enabled,
        Some("disabled") => ReviewScopeState::Disabled,
        Some("unset") => ReviewScopeState::Unset,
        _ => ReviewScopeState::Unknown,
    }
}

/// What the panel holds: the four sections it draws, each one absent until an
/// answer or an event carried it.
///
/// An absent section is not an empty one: the panel draws nothing for a section
/// the child never answered, which is exactly how a desk talking to an older
/// child degrades.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelSnapshot {
    pub todo: Option<TodoPanel>,
    pub changes: Option<ChangesPanel>,
    pub jobs: Option<JobsPanel>,
    pub job_output: Option<JobOutputPanel>,
    pub agents: Option<AgentsPanel>,
    pub review: Option<ReviewPanel>,
    /// The live review sidebar state from snapshots and `session_snapshot`
    /// events (S1), kept separate from the mode in `review`. Explicit `null`
    /// clears it, which is how a session that ended or was swapped reports no
    /// review state.
    pub review_status: Option<ReviewStatus>,
    /// The answer of the desk's last review-mode change (the switch's control
    /// in the Revisión tab): the confirmation a human must see, the applied
    /// result, or the refusal. `None` until the desk asked for a change.
    pub review_change: Option<ReviewChangeOutcome>,
    /// What the child's last `capabilities` answer advertised, when the desk
    /// asked for it (the panel asks once whenever a chat comes to the front).
    /// `None` until one answered, so support is never inferred from an older
    /// child or a payload written before this field existed.
    pub capabilities: Option<DesktopCapabilities>,
}

impl PanelSnapshot {
    /// Folds one read's `data` into the section it answers, and answers the
    /// section that was replaced.
    ///
    /// A section the answer does not carry is left as it was: `get_snapshot`
    /// answers only what it was asked for, and a snapshot event carries only
    /// what changed.
    pub fn answer(&mut self, method: PanelMethod, data: &Value) -> Result<(), AnswerError> {
        match method {
            // Parsed before anything is replaced, so a half-broken answer is no
            // answer at all instead of a partial panel.
            PanelMethod::Snapshot => {
                let todo = match data.get("todo") {
                    Some(value) if !value.is_null() => Some(TodoPanel::of(value)?),
                    _ => None,
                };
                let jobs = match data.get("jobs") {
                    Some(value) if !value.is_null() => Some(JobsPanel::of_section(value)?),
                    _ => None,
                };
                let agents = match data.get("agents") {
                    Some(value) if !value.is_null() => Some(AgentsPanel::of_section(value)?),
                    _ => None,
                };
                // `changes` is deliberately NOT read from a snapshot: the child
                // projects it in another shape there, and Cambios reads
                // `get_changes`'s opaque roots and its own caps (S5).
                //
                // `review` in a snapshot is the feed's SIDEBAR state
                // `{state, label, scope}` (gentle-pi `lib/desktop-feed.ts:675`),
                // which is the review's live progress - NOT `get_review_mode`'s
                // `{effective, source, scopes}` mode (S7). It is captured in
                // `review_status` (S1), parsed before anything is replaced so a
                // half-broken answer changes nothing; an explicit `null` clears
                // it because a session that ended or swapped reports none.
                let review_status = match data.get("review") {
                    None => None,
                    Some(Value::Null) => Some(None),
                    Some(value) => Some(Some(ReviewStatus::of(value)?)),
                };
                if let Some(todo) = todo {
                    self.todo = Some(todo);
                }
                if let Some(jobs) = jobs {
                    self.jobs = Some(jobs);
                }
                if let Some(agents) = agents {
                    self.agents = Some(agents);
                }
                if let Some(review_status) = review_status {
                    self.review_status = review_status;
                }
                Ok(())
            }
            PanelMethod::Changes => {
                self.changes = Some(ChangesPanel::of(data)?);
                Ok(())
            }
            PanelMethod::Jobs => {
                self.jobs = Some(JobsPanel::of_list(data)?);
                Ok(())
            }
            PanelMethod::Review => {
                self.review = Some(ReviewPanel::of(data)?);
                Ok(())
            }
            PanelMethod::Capabilities => {
                as_object(data, "capabilities")?;
                self.capabilities = DesktopCapabilities::from_data(data);
                Ok(())
            }
        }
    }

    /// Folds one pushed event. `false` for a name this build does not know, or a
    /// payload this contract does not read: the event changes nothing then.
    pub fn apply_event(&mut self, event: &str, data: &Value) -> bool {
        match event {
            JOBS_UPDATE_EVENT => match JobsPanel::of_list(data) {
                Ok(jobs) => {
                    self.jobs = Some(jobs);
                    true
                }
                Err(_) => false,
            },
            REVIEW_MODE_CHANGED_EVENT => match data.get("mode").map(ReviewPanel::of) {
                Some(Ok(review)) => {
                    self.review = Some(review);
                    true
                }
                _ => false,
            },
            SESSION_SNAPSHOT_EVENT => match data.get("sections") {
                Some(sections) => self.answer(PanelMethod::Snapshot, sections).is_ok(),
                None => false,
            },
            _ => false,
        }
    }
}

/// Where one panel read came to. Every failure is typed, and none of them is an
/// error the user sees: the panel simply keeps what it drew.
#[derive(Debug, Clone, PartialEq)]
pub enum PanelOutcome<T> {
    /// A correlated `ok` answer, read into the section it answers.
    Answered(T),
    /// The child refused (`changes_unavailable`, `jobs_unavailable`,
    /// `review_unavailable`, `invalid_request`, ...).
    Rejected(DesktopError),
    /// The child's `capabilities` does not list the method: nothing was written.
    Unsupported,
    /// No usable answer: an inactive host, a timeout, a closed child.
    NoAnswer(NoAnswer),
    /// The request broke a contract limit and never left.
    InvalidRequest(RequestError),
    /// The child answered `ok`, but not this contract's answer.
    UnexpectedAnswer(AnswerError),
}

/// Reads the four sections the panel draws through a client that keeps this
/// chat's own request ids.
///
/// Asks `capabilities` first when the client has none, so a failed connection is
/// retried on the next read instead of poisoning the chat; support is never
/// inferred.
pub fn read_snapshot<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
) -> PanelOutcome<PanelSnapshot> {
    read_section(client, PanelMethod::Snapshot)
}

/// One panel read, whatever the section: the panel that answers it, carrying
/// exactly the section the method names.
///
/// [`read_snapshot`] is this with [`PanelMethod::Snapshot`]; a caller that reads
/// one of the other three through ONE seam - the chat host's own panel read -
/// uses it directly.
pub fn read_section<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
    method: PanelMethod,
) -> PanelOutcome<PanelSnapshot> {
    let mut answer = PanelSnapshot::default();
    ask(client, method, &mut answer)
}

/// Reads the session's changed files (S5).
pub fn read_changes<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
) -> PanelOutcome<ChangesPanel> {
    let mut answer = PanelSnapshot::default();
    let outcome = ask(client, PanelMethod::Changes, &mut answer);
    rebind(outcome, answer.changes)
}

/// Reads the session's background jobs (S6).
pub fn read_jobs<C: DesktopChannel>(client: &mut DesktopClient<C>) -> PanelOutcome<JobsPanel> {
    let mut answer = PanelSnapshot::default();
    let outcome = ask(client, PanelMethod::Jobs, &mut answer);
    rebind(outcome, answer.jobs)
}

/// Reads the review mode in effect (S7).
pub fn read_review_mode<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
) -> PanelOutcome<ReviewPanel> {
    let mut answer = PanelSnapshot::default();
    let outcome = ask(client, PanelMethod::Review, &mut answer);
    rebind(outcome, answer.review)
}

/// Turns the snapshot-shaped outcome of one read into the section it answered.
fn rebind<T>(outcome: PanelOutcome<PanelSnapshot>, section: Option<T>) -> PanelOutcome<T> {
    match outcome {
        PanelOutcome::Answered(_) => match section {
            // `ask` only answers `Answered` after the section was folded, so this
            // arm is unreachable; a `None` here would mean the parser lied.
            Some(section) => PanelOutcome::Answered(section),
            None => PanelOutcome::UnexpectedAnswer(AnswerError::MissingField { field: "data" }),
        },
        PanelOutcome::Rejected(error) => PanelOutcome::Rejected(error),
        PanelOutcome::Unsupported => PanelOutcome::Unsupported,
        PanelOutcome::NoAnswer(reason) => PanelOutcome::NoAnswer(reason),
        PanelOutcome::InvalidRequest(error) => PanelOutcome::InvalidRequest(error),
        PanelOutcome::UnexpectedAnswer(error) => PanelOutcome::UnexpectedAnswer(error),
    }
}

/// One read: connect when this client has no contract yet, ask under the desk's
/// own request id, and fold the answer into `answer`.
fn ask<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
    method: PanelMethod,
    answer: &mut PanelSnapshot,
) -> PanelOutcome<PanelSnapshot> {
    if client.capabilities().is_none() {
        client.connect();
    }
    let outcome = client.ask_as(
        &method.request_id(REQUEST_SEQ),
        method.as_str(),
        method.params(),
    );
    match outcome {
        DesktopOutcome::Data { data, .. } => {
            let mut folded = answer.clone();
            match folded.answer(method, &data) {
                Ok(()) => {
                    *answer = folded.clone();
                    PanelOutcome::Answered(folded)
                }
                Err(error) => PanelOutcome::UnexpectedAnswer(error),
            }
        }
        DesktopOutcome::Rejected { error, .. } => PanelOutcome::Rejected(error),
        DesktopOutcome::Unsupported { .. } => PanelOutcome::Unsupported,
        DesktopOutcome::NoAnswer(reason) => PanelOutcome::NoAnswer(reason),
        DesktopOutcome::Invalid(error) => PanelOutcome::InvalidRequest(error),
    }
}

/// The `field` member read as a non-negative count.
fn count(object: &Map<String, Value>, field: &'static str) -> Result<u32, AnswerError> {
    let value = required_member(object, field)?
        .as_u64()
        .ok_or(AnswerError::WrongType { field })?;
    Ok(u32::try_from(value).unwrap_or(u32::MAX))
}

/// The `field` member read as a large count: epoch milliseconds do not fit the
/// `u32` a file count fits.
fn u64_count(object: &Map<String, Value>, field: &'static str) -> Result<u64, AnswerError> {
    required_member(object, field)?
        .as_u64()
        .ok_or(AnswerError::WrongType { field })
}

/// The `field` member read as a large count when it is there.
fn optional_u64(
    object: &Map<String, Value>,
    field: &'static str,
) -> Result<Option<u64>, AnswerError> {
    match optional_member(object, field)? {
        None => Ok(None),
        Some(value) if value.is_null() => Ok(None),
        Some(value) => value
            .as_u64()
            .ok_or(AnswerError::WrongType { field })
            .map(Some),
    }
}

/// A `true`-or-absent flag: any other value is not this contract's.
fn optional_bool_true(
    object: &Map<String, Value>,
    field: &'static str,
) -> Result<bool, AnswerError> {
    match optional_member(object, field)? {
        None => Ok(false),
        Some(Value::Bool(true)) => Ok(true),
        Some(_) => Err(AnswerError::WrongType { field }),
    }
}

/// A member of `object`, present or not.
fn optional_member<'a>(
    object: &'a Map<String, Value>,
    field: &'static str,
) -> Result<Option<&'a Value>, AnswerError> {
    Ok(object.get(field))
}
