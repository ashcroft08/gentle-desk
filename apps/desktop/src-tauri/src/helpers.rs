//! The helpers slice of the contract, read from the app state (T7b-1).
//!
//! The foreground chat's delegated helpers, exactly as the iced panel draws
//! them (`crates/ui/src/view/helpers.rs`): one card per task, with the counters
//! line above it. Every text here comes from `gentle_runtime::helper_text`, so
//! both windows say the same thing about the same task.
//!
//! The task's THREAD is not here: the said/thought/ran view is T7b-2, and a
//! slice that carried the transcripts would push a helper's whole activity on
//! every event of the chat.
//!
//! What the card's STEP line says (status-panel S12) is read from that thread and
//! never from the child's own `lastStep`: [`step`] answers it, and the reason is
//! written there.

use gentle_app::AppState;
use gentle_core::chat::ChatState;
use gentle_core::helpers::{HelperStatus, HelperTask, HelperThreadItem, HelpersActivity};
use gentle_core::i18n::Language;
use gentle_runtime::helper_text::{status_label, summary_line, task_title};
use gentle_runtime::text::truncate;

use crate::contract::{HelperRowView, HelperStatusView, HelpersView};

/// The foreground chat's helpers, or `None` when no chat is foreground: a chat
/// with no helpers yet still answers a panel (the counters line and the empty
/// list), so only "no chat" is absent.
pub(crate) fn helpers(state: &AppState) -> Option<HelpersView> {
    let chat = state.chats.foreground()?;
    let language = state.language();
    state.chats.state(chat).map(|chat| view_of(chat, language))
}

/// One chat's helpers as the panel shows it, in `language`, from that chat's own
/// [`ChatState`] (phone-access T2).
///
/// The chat on screen is one caller of the ONE rule; the phone's projection is
/// the other, and it asks about a chat the desktop may not be showing. Both go
/// through this function into [`view`], so a card reads the same wherever it is
/// drawn - and a row's title and status text stay the rules'
/// (`gentle_runtime::helper_text`), never re-spelled by a second caller.
pub(crate) fn view_of(chat: &ChatState, language: Language) -> HelpersView {
    view(&chat.helpers, language)
}

/// One chat's activity as the panel shows it, in `language`.
fn view(helpers: &HelpersActivity, language: Language) -> HelpersView {
    let summary = helpers.summary;
    HelpersView {
        summary_line: summary_line(language, &summary),
        running: narrow(summary.running),
        queued: narrow(summary.queued),
        waiting: narrow(summary.waiting),
        finished: narrow(summary.finished),
        tasks: helpers
            .tasks
            .iter()
            .map(|task| row(task, language))
            .collect(),
    }
}

/// One task as its card shows it. The title and the status text are the rules'
/// (`helper_text`), never re-spelled here.
fn row(task: &HelperTask, language: Language) -> HelperRowView {
    HelperRowView {
        id: task.id.clone(),
        title: task_title(task),
        agent: task.agent.clone(),
        status: view_status(task.status),
        status_label: status_label(language, task.status).to_owned(),
        turns: narrow(task.turns),
        tool_calls: narrow(task.tool_calls),
        last_step: step(task),
        error: task.error.clone(),
    }
}

/// The separator between a call's name and its subject: the middle dot the
/// panel's own lines use (U+00B7), written as an escape so the source stays ASCII.
const DOT: char = '\u{b7}';

/// The argument keys a call's one-line subject is read from, tried in this order:
/// a shell's command, a read's or an edit's path, a search's pattern.
const STEP_KEYS: [&str; 6] = ["command", "cmd", "path", "file_path", "pattern", "url"];

/// How long the card's step line is before it is elided.
const STEP_CHARS: usize = 80;

/// The last REAL step the helper took, as its card draws it: the last tool call
/// its own thread carries, as `bash · cargo test` (status-panel S12).
///
/// It is NOT the child's `lastStep` field, and that is the point: the values that
/// field really carries (gentle-pi `lib/agents-rpc-publisher.ts`, our own captured
/// frames in `crates/gentle-core/{src,tests}` and `tests/helpers_view.rs`) are the
/// child's own status phrases - `running`, `queued`, `completed`, `prompt
/// accepted` - which say what the card's spinner, check or cross already says, and
/// which no rule can tell apart from a step by looking at the string. What the
/// helper really RAN is the record of it: the tool items of the thread, whose name
/// and arguments are the child's own. A helper that ran nothing therefore has no
/// step, and the card draws none instead of a phrase.
fn step(task: &HelperTask) -> Option<String> {
    let (name, args) = task
        .thread
        .items
        .iter()
        .rev()
        .find_map(|entry| match entry {
            HelperThreadItem::Tool { name, args, .. } => Some((name, args)),
            _ => None,
        })?;
    let name = name.trim();
    let subject = subject_of(args);
    let line = match (name.is_empty(), subject) {
        (false, Some(subject)) => format!("{name} {DOT} {subject}"),
        (false, None) => name.to_owned(),
        (true, Some(subject)) => subject,
        (true, None) => return None,
    };
    Some(truncate(line.trim(), STEP_CHARS))
}

/// A call's subject: its first line, under the first argument key it carries.
///
/// The published projection sends the arguments as `JSON.stringify`ed text bounded
/// at 500 characters, so a long one arrives cut and unparsable and the call keeps
/// its name alone - nothing is invented about a payload that did not survive
/// whole. A multi-line command keeps its first line, because the card's step is
/// one line.
fn subject_of(args: &serde_json::Value) -> Option<String> {
    let fields = args.as_object()?;
    for key in STEP_KEYS {
        let Some(text) = fields.get(key).and_then(serde_json::Value::as_str) else {
            continue;
        };
        let line = text.lines().next().unwrap_or_default().trim();
        if !line.is_empty() {
            return Some(line.to_owned());
        }
    }
    None
}

/// The contract's status enum matches the helper state's statuses one to one.
/// Shared with the helper thread slice, whose header carries the same status.
pub(crate) fn view_status(status: HelperStatus) -> HelperStatusView {
    match status {
        HelperStatus::Queued => HelperStatusView::Queued,
        HelperStatus::Running => HelperStatusView::Running,
        HelperStatus::Waiting => HelperStatusView::Waiting,
        HelperStatus::Done => HelperStatusView::Done,
        HelperStatus::Failed => HelperStatusView::Failed,
        HelperStatus::Cancelled => HelperStatusView::Cancelled,
    }
}

/// A counter the app keeps as `u64` in the contract's `u32`. The saturating
/// value would mark a clamp, never a silent alias: no chat delegates four
/// billion helpers.
pub(crate) fn narrow(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
