//! The open helper's thread slice of the contract (T7b-2), read from the app
//! state.
//!
//! `crates/ui/src/view/helper_thread.rs` draws the selected task's thread: what
//! it said, what it thought, its notes, and the tool calls it ran. This module
//! maps that thread onto the chat's own drawn shapes (S2): a thought becomes the
//! chat's reasoning row and a tool call the chat's card, its arguments and output
//! carried as the child's raw JSON bounded by
//! [`gentle_core::chat::ToolPayload`] - the bound the chat's own cards live
//! under - never as a line this side chose to flatten them into.

use gentle_app::AppState;
use gentle_core::chat::{ChatState, ToolPayload};
use gentle_core::helpers::{HelperTask, HelperThreadItem};
use gentle_core::i18n::Language;
use gentle_runtime::helper_text::{status_label, task_title};
use gentle_runtime::text::truncate;

use crate::contract::{HelperThreadItemView, HelperThreadView, ThinkingItemView, ToolCallItemView};
use crate::helpers::{narrow, view_status};

/// How many items of one helper's thread the push carries.
///
/// iced draws every item a thread holds and scrolls them, but a thread can be
/// long, and a push on every event of the chat would then re-send a whole
/// transcript. The last items are what a reader following the helper looks at,
/// so the push keeps the tail - the same size as the chat thread's
/// `MESSAGES_PUSHED` tail - and counts the rest as dropped.
pub const THREAD_ITEMS_PUSHED: usize = 50;

/// Longest prompt the push echoes, in characters (status-panel S12 follow-up).
///
/// The CHILD already bounds this field itself: gentle-pi 5.3.0 publishes
/// `summary.prompt` at 200 characters with a trailing ellipsis (`PROMPT_LIMIT` in
/// `lib/agents-rpc-publisher.ts`, and `docs/gentle-agents-activity.md` states it:
/// "summary.prompt | 200 characters, trailing …"), so no request the child sends
/// is cut here - the desk's old 300 was already looser than the wire and only bit
/// a stand-in. A bound stays all the same (this slice is re-sent on every event of
/// the chat), and it is the longest prompt the desk itself can SEND: `send_prompt`
/// takes 1-4000 characters (`docs/desktop-feed.md`), so the echo can never be
/// sturdier than the request it echoes.
pub const PROMPT_CHARS: usize = 4000;

/// The child's own bound on `summary.prompt`, in UTF-16 units: it writes 199
/// units and a trailing ellipsis, and only when the request was longer
/// (`PROMPT_LIMIT`, `truncate` in `lib/agents-rpc-publisher.ts`).
const CHILD_PROMPT_CHARS: usize = 200;

/// The selected helper's thread, or `None` when nothing is selected, no chat is
/// foreground, or the selected id names no task of that chat.
pub(crate) fn thread(state: &AppState) -> Option<HelperThreadView> {
    let chat = state.chats.foreground()?;
    let activity = &state.chats.state(chat)?.helpers;
    let task = open(&activity.tasks, state.selected_helper.as_deref()?)?;
    Some(view(task, state.language()))
}

/// The task `selected` names among `tasks`. A selection only ever names a card
/// the panel draws (the reducer checks that), so an id that names no task has no
/// thread: the view then keeps drawing the list.
///
/// It answers the TASK and not its view on purpose: which task a selection
/// opens is one rule, and the words the view carries are another (they are the
/// catalog's, in the language the state speaks).
fn open<'a>(tasks: &'a [HelperTask], selected: &str) -> Option<&'a HelperTask> {
    tasks.iter().find(|task| task.id == selected)
}

/// One task's thread as the thread view draws it: the header iced draws above
/// the items, then the tail of the items themselves.
fn view(task: &HelperTask, language: Language) -> HelperThreadView {
    let total = task.thread.items.len();
    let start = total.saturating_sub(THREAD_ITEMS_PUSHED);
    let prompt = prompt_view(&task.prompt);
    HelperThreadView {
        id: task.id.clone(),
        title: task_title(task),
        agent: task.agent.clone(),
        status: view_status(task.status),
        status_label: status_label(language, task.status).to_owned(),
        prompt: prompt.text,
        prompt_cut: prompt.cut,
        dropped: dropped(task.thread.dropped, start),
        items: task.thread.items[start..]
            .iter()
            .enumerate()
            .map(|(offset, entry)| item(entry, start + offset))
            .collect(),
    }
}

/// The thread of ONE agent of ONE chat, whichever chat the window is on
/// (phone-access T2).
///
/// The panel asks [`thread`] for the foreground chat's selected helper; the
/// phone asks this for any open chat's agent. Both reach [`view`], so an agent's
/// thread is built by one rule - the tail bound, the prompt bound, the item
/// shapes and the payload bounds - and the phone cannot draw it differently from
/// the desktop.
pub(crate) fn thread_of(
    chat: &ChatState,
    agent: &str,
    language: Language,
) -> Option<HelperThreadView> {
    open(&chat.helpers.tasks, agent).map(|task| view(task, language))
}

/// What the thread echoes of the request, and whether that is not the whole of it.
struct PromptView {
    text: String,
    cut: bool,
}

/// The prompt the thread draws, and whether it is not the whole request.
///
/// Two cuts can shorten it, and each is measured against the rule that made it:
/// the CHILD's own (exactly its bound of UTF-16 units, ending in the ellipsis its
/// `truncate` writes - so a person whose request merely ends in `…` is not
/// accused of being cut) and the desk's ([`PROMPT_CHARS`], which only a child that
/// stopped bounding the field can reach). Either way the view SAYS so: a cut
/// prompt is never read as the person's whole request.
fn prompt_view(prompt: &str) -> PromptView {
    let cut_by_child =
        prompt.ends_with('\u{2026}') && prompt.encode_utf16().count() == CHILD_PROMPT_CHARS;
    let cut_by_desk = prompt.chars().count() > PROMPT_CHARS;
    PromptView {
        text: truncate(prompt, PROMPT_CHARS),
        cut: cut_by_child || cut_by_desk,
    }
}

/// How many earlier items the thread does not show: the ones the helper state
/// itself dropped, plus the `unsent` ones this push left out (the items before
/// the tail it carries).
fn dropped(dropped_by_state: u64, unsent: usize) -> u32 {
    narrow(dropped_by_state).saturating_add(narrow(unsent as u64))
}

/// One item as its own drawn shape. A thought and a tool call keep the chat's
/// own view structs (S2), so the web draws them with the chat's components; the
/// two texts the helper publishes are shown as they arrived.
///
/// `index` is the item's place in the thread, and it is what a keyed row with no
/// id of its own is built from: `gentle-agents` publishes no id for a thought,
/// and its RPC whitelist drops the `callId` of a tool call, so for most calls the
/// place is the only name there is. It stays put while the thread grows at its
/// end, which is the one thing a keyed list needs of it. A call that DOES name its
/// id carries it.
fn item(item: &HelperThreadItem, index: usize) -> HelperThreadItemView {
    match item {
        HelperThreadItem::Text(text) => HelperThreadItemView::Said { text: text.clone() },
        HelperThreadItem::Thinking(text) => HelperThreadItemView::Thinking(ThinkingItemView {
            id: format!("think-{index}"),
            text: text.clone(),
            // The helper publishes neither a stream nor a clock: a block is
            // reported once it is complete, so nothing here is invented.
            streaming: false,
            duration_ms: None,
        }),
        HelperThreadItem::Note(text) => HelperThreadItemView::Note { text: text.clone() },
        HelperThreadItem::Tool {
            call_id,
            name,
            args,
            output,
            running,
            is_error,
        } => HelperThreadItemView::Tool(tool(
            call_id,
            index,
            name,
            args,
            output,
            *running == Some(true),
            *is_error == Some(true),
        )),
    }
}

/// One tool call as the chat's card takes it: the payloads bounded by the chat's
/// own [`ToolPayload`], and the output carried the way the chat carries it - as
/// the `partial_result` while the call runs, as the `result` once it ended,
/// because one call keeps one output.
fn tool(
    call_id: &str,
    index: usize,
    name: &str,
    args: &serde_json::Value,
    output: &serde_json::Value,
    running: bool,
    is_error: bool,
) -> ToolCallItemView {
    let args = ToolPayload::new(args);
    let output = ToolPayload::new(output);
    ToolCallItemView {
        // The child's own id when the wire carried one, and otherwise the item's
        // place - `tool-<n>`, the same rule a thought's `think-<n>` follows.
        id: if call_id.is_empty() {
            format!("tool-{index}")
        } else {
            call_id.to_owned()
        },
        tool_name: name.to_owned(),
        args: carried(&args),
        partial_result: if running { carried(&output) } else { None },
        result: if running { None } else { carried(&output) },
        is_error,
        running,
        // No clock is published for a helper's tool, so no duration is stated.
        duration_ms: None,
        truncated: args.truncated || output.truncated,
        dropped: args.dropped || output.dropped,
    }
}

/// A payload's JSON as the contract carries it, or `None` when it carried none:
/// the widget writes `null` for an absent payload, and the chat's own rows state
/// that absence as `None`.
fn carried(payload: &ToolPayload) -> Option<serde_json::Value> {
    (!payload.value.is_null()).then(|| payload.value.clone())
}

#[cfg(test)]
mod tests;
