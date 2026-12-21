//! The phone's projection (phone-access S4, T2): what each of the three GET
//! streams carries, built from the app's FULL state and from nothing else.
//!
//! The reason it is not a slice of `ViewState` is the whole point of the phone: a
//! chat keeps working while the window shows another one, and `ViewState` carries
//! the FOREGROUND chat's thread, dialog, helpers and panel clock. Everything here
//! therefore reads the per-chat `ChatState` the app holds ([`Chats`]) through the
//! chat id it was asked about, and reuses the window's own per-item projections
//! so the phone draws exactly what the desktop draws:
//!
//! - the thread's rows come from [`crate::view::window_rows`], the very builder a
//!   history window uses: a text row, a reasoning row and a tool card are the
//!   window's own shapes, ids and payload bounds;
//! - the agents' cards come from [`crate::helpers::view_of`] (the panel's rows,
//!   counts and counters line) beside [`crate::state_view::agent_clocks`] (the
//!   child's own start and end times per card);
//! - an agent's thread comes from [`crate::helper_thread::thread_of`], the panel's
//!   own thread slice;
//! - the pending question comes from [`crate::dialogs::view_dialog`];
//! - the mark comes from [`crate::state_view::phone_mark`], which is
//!   `gentle_runtime::badge::Badge::on` - the rule the sidebar's badges follow;
//! - the title, the workspace label and the module's own age rule come from
//!   [`crate::sessions::view::header_title`] and
//!   [`crate::state_view::folder_of`].
//!
//! Two things deliberately do NOT travel: the folder's PATH (the phone draws the
//! label the desktop draws and nothing more) and any secret of the bridge's. The
//! snapshot is bounded in every dimension it grows in: the thread window, the
//! preview line, the number of chats and the number of agent cards.
//!
//! What the inbox lists is exactly what the app HAS OPEN — the chats with a
//! `ChatState` in [`Chats`]. A stored session the app has never opened is NOT in
//! it, in this slice, and by construction: its rows would have to be read from a
//! session FILE, which is a transcript read of a chat no child has answered for
//! (the window's own provisional-history path, chat-open-latency T1). That read is
//! a follow-up of its own; a phone that opened such a chat would be the first
//! reader that starts no child to answer it.

use gentle_app::{AppState, ChatId, ModelChoice};
use gentle_core::chat::{ChatItem, ChatState};
use gentle_runtime::app_config::folder_key;
use gentle_runtime::clock::now_ms;

use crate::contract::{
    ChatItemView, ChatProfileView, HelperRowView, PanelAgentClockView, PhoneAgentThreadView,
    PhoneAgentView, PhoneAgentsView, PhoneChatDetailView, PhoneChatView, PhoneChromeView,
    PhoneComposerView, PhoneContextView, PhoneInboxView, PhoneModelView,
    PhoneProfileApplyConfirmationView, PhoneProfileView, PhoneQueuedPromptView, MAX_PHONE_AGENTS,
    MAX_PHONE_CHATS,
};
use crate::images::Images;
use crate::phone::{appearance, workspace, Topic};
use crate::{dialogs, helper_thread, helpers, sessions, state_view, view};

/// How many rows of a chat's thread one snapshot carries: the SAME window the
/// desktop's push carries, newest last, so a phone and the window can never
/// disagree about which tail is "the thread".
pub const THREAD_ITEMS: usize = view::MESSAGES_PUSHED;

/// How many characters a preview line may carry. One line of the child's own
/// words is a glance, not a transcript.
pub const PREVIEW_CHARS: usize = 160;

/// How many rows of the end of a thread the preview looks at for its line.
///
/// The walk starts at the last row and stops at the first thing worth saying, so
/// its cost is this bound and never the length of a session.
pub const PREVIEW_SCAN: usize = 12;

/// The arguments a tool call's one-line summary reads, in the order it tries
/// them: what the call DID, from the child's own JSON. A call that names none of
/// them travels as its tool's name alone, and nothing is invented for it.
const STEP_KEYS: [&str; 8] = [
    "command",
    "cmd",
    "file_path",
    "path",
    "file",
    "pattern",
    "query",
    "url",
];

/// The snapshot of one topic as JSON, or `None` when the topic names nothing the
/// app holds right now (an unknown chat, an agent it does not list).
///
/// `images` is the shell's store of the images each chat sent: the thread's rows
/// carry them for the chat they belong to, exactly as the window's do.
/// `profile` is that chat's own shell-held profile view for a chat topic
/// (pwa-parity S11, T13c): the shell owns it beside the app state, so it is
/// handed in already resolved for the topic's chat, and the projection strips
/// its confirmation token.
pub fn snapshot(
    state: &AppState,
    images: &Images,
    profile: Option<&ChatProfileView>,
    topic: &Topic,
) -> Option<String> {
    match topic {
        Topic::Inbox => json(&inbox(state)),
        Topic::Chat(id) => {
            let chat = chat_of(state, id)?;
            json(&chat_detail(state, images, profile, &chat))
        }
        Topic::Agent { chat, agent } => {
            let chat = chat_of(state, chat)?;
            json(&agent_thread(state, &chat, agent)?)
        }
    }
}

/// The chat an id TEXT names, if the app holds it. The ids the inbox carries are
/// `ChatId::as_str`'s own text, so this is the exact round trip.
fn chat_of(state: &AppState, id: &str) -> Option<ChatId> {
    let chat = ChatId::of_text(id)?;
    state.chats.state(&chat)?;
    Some(chat)
}

/// The one place the projection becomes bytes.
fn json<T: serde::Serialize>(value: &T) -> Option<String> {
    serde_json::to_string(value).ok()
}

/// Every chat the app has open, in its own id order.
fn inbox(state: &AppState) -> PhoneInboxView {
    let ids = state.chats.ids();
    PhoneInboxView {
        at_ms: now_ms() as f64,
        total: narrow(ids.len()),
        chats: ids
            .iter()
            .take(MAX_PHONE_CHATS)
            .map(|chat| row(state, chat))
            .collect(),
        chrome: chrome(state),
    }
}

/// The look and the words the phone's chrome draws with (S5): this run's theme,
/// read through the app's one source, and the language this state words its own
/// notices in. Every snapshot carries them, so a page opened at a deep link
/// draws the same chrome as one opened at the inbox.
fn chrome(state: &AppState) -> PhoneChromeView {
    appearance::chrome(state.language())
}

/// One chat as the inbox lists it. The mark, the title, the workspace label, the
/// model and the agents' counts are each the rule that already owns them; the
/// preview and the age are this module's, and both are bounded.
fn row(state: &AppState, chat: &ChatId) -> PhoneChatView {
    let thread = state.chats.state(chat);
    // The workspace this chat sits in, by the OPAQUE id of the folder the chip
    // names (phone-sessions S8). The key is the runtime's own
    // ([`folder_key`]), so a card and the saved list's chip name one folder one
    // way - and the path it was computed from stays here.
    let workspace_id = state_view::folder_of(state, chat)
        .and_then(|folder| workspace::id_of(&folder_key(&folder.path)));
    PhoneChatView {
        id: chat.as_str().to_owned(),
        title: sessions::view::header_title(state, chat),
        // The LABEL the desktop's folder chip draws; its path stays here.
        workspace: state_view::folder_of(state, chat).map(|folder| folder.name),
        workspace_id,
        model: state.chats.model(chat).map(|model| model.name.clone()),
        mark: state_view::phone_mark(state.chats.activity(chat).unwrap_or_default()),
        foreground: state.chats.foreground() == Some(chat),
        preview: thread.and_then(preview),
        age_ms: age_ms(state, chat),
        agents: narrow(thread.map_or(0, |chat| chat.helpers.tasks.len())),
        agents_running: narrow(thread.map_or(0, |chat| chat.helpers.summary.running as usize)),
    }
}

/// One chat as the chat screen draws it: the row above, the thread's tail, the
/// question it waits on, and its agents.
fn chat_detail(
    state: &AppState,
    images: &Images,
    profile: Option<&ChatProfileView>,
    chat: &ChatId,
) -> PhoneChatDetailView {
    let thread = state.chats.state(chat);
    let (items, dropped) = window_rows(chat, thread, images);
    let rows_loaded = rows_loaded(state, chat, thread);
    // The chat's own panel, mapped by the desktop's one rule (pwa-parity S9):
    // the phone asks for THIS chat's state, whichever chat the window is on.
    let panel = thread.map(state_view::panel_of).unwrap_or_default();
    PhoneChatDetailView {
        at_ms: now_ms() as f64,
        chat: row(state, chat),
        working: thread.is_some_and(|chat| chat.working),
        items,
        dropped,
        rows_loaded,
        dialog: thread
            .and_then(|chat| chat.pending_dialogs.first())
            .map(dialogs::view_dialog),
        // The count the phone's question zone says out loud (artboard G, L12): one
        // question is drawn at a time, and this is what tells the reader others
        // wait behind it. It is the chat's own list, never the foreground one's.
        dialogs: narrow(thread.map_or(0, |chat| chat.pending_dialogs.len())),
        agents: agents(state, thread),
        queued_prompts: state
            .chats
            .queued_count(chat)
            .try_into()
            .unwrap_or(u32::MAX),
        // The queued prompts themselves (pwa-parity S7): text and id, oldest
        // first, so the phone can show them and ask for an edit or a drop.
        queued: state
            .chats
            .queued_prompts(chat)
            .into_iter()
            .map(|(id, text)| PhoneQueuedPromptView { id, text })
            .collect(),
        // The very projection the desktop's Tareas tab draws (state-panel S4):
        // one mapping for both screens, so a phone never counts a list the
        // window counts differently (phone-todo S1).
        todo: panel.todo,
        // The other three panel tabs (pwa-parity S9), in the desktop's own
        // contract shapes and from this chat's own panel alone.
        changes: panel.changes,
        jobs: panel.jobs,
        review: panel.review,
        // This chat's own profile (pwa-parity S11, T13c): the desktop view's
        // data with the confirmation token stripped before it can serialize.
        profile: profile.map(profile_view),
        composer: composer(state, chat),
        chrome: chrome(state),
    }
}

/// One chat's profile as the phone carries it: the desktop `ChatProfileView`
/// with the confirmation token removed. No token can appear anywhere in this
/// shape - not on the prompt, not nested in definitions, pins or notices.
fn profile_view(view: &ChatProfileView) -> PhoneProfileView {
    PhoneProfileView {
        chat_id: view.chat_id.clone(),
        bound: view.bound.clone(),
        bound_from_session_file: view.bound_from_session_file,
        bound_origin: view.bound_origin.clone(),
        default_profile: view.default_profile.clone(),
        profiles: view.profiles.clone(),
        pins: view.pins.clone(),
        stores: view.stores,
        saving: view.saving,
        save_failed: view.save_failed,
        controlled_failed: view.controlled_failed,
        applying: view.applying,
        apply_notice: view.apply_notice,
        apply_answer: view.apply_answer.clone(),
        apply_confirmation: view.apply_confirmation.as_ref().map(|confirmation| {
            PhoneProfileApplyConfirmationView {
                profile: confirmation.profile.clone(),
                mode: confirmation.mode,
                title: confirmation.title.clone(),
                message: confirmation.message.clone(),
            }
        }),
        chain_failed: view.chain_failed,
        agents_failed: view.agents_failed,
        new_profile_failed: view.new_profile_failed,
        new_chain_failed: view.new_chain_failed,
        pin_failed: view.pin_failed,
        manage_notice: view.manage_notice,
    }
}

/// One chat's composer options and context usage (pwa-parity S6): the model and
/// thinking level that chat's OWN child reported, the lists it offers, and its
/// context reading. Per chat, so the phone reads a chat the window is not on.
fn composer(state: &AppState, chat: &ChatId) -> PhoneComposerView {
    let context = state.chats.context(chat).map(|usage| PhoneContextView {
        tokens: usage.tokens.map(|tokens| tokens as f64),
        window: usage.context_window.map(|window| window as f64),
        percent: usage.percent,
    });
    PhoneComposerView {
        model: state.chats.model(chat).map(model_view),
        thinking_level: state.chats.thinking_level(chat).map(str::to_owned),
        thinking_levels: state.chats.thinking_levels(chat).to_vec(),
        models: state.chats.models(chat).iter().map(model_view).collect(),
        context,
    }
}

/// One model choice in the contract's own shape (pwa-parity S6).
fn model_view(choice: &ModelChoice) -> PhoneModelView {
    PhoneModelView {
        provider: choice.provider.clone(),
        model_id: choice.model_id.clone(),
        name: choice.name.clone(),
    }
}

/// Whether one chat's row list has reached its first settled state
/// (phone-loading-thumbs T5/S6).
///
/// The honest fact the phone draws its loading screen from: a stored chat waits
/// until its child answers `get_messages` (an empty answer counts) or already has
/// rows of its own; a chat whose child is gone will never receive that answer, and
/// a new chat has no stored history to wait for. Every other case - an opening
/// stored chat with an empty thread - is still loading, whatever its mark says.
fn rows_loaded(state: &AppState, chat: &ChatId, thread: Option<&ChatState>) -> bool {
    state.chats.history_loaded(chat)
        || state.chats.is_ended(chat)
        || thread.is_some_and(|thread| !thread.items.is_empty())
        || (chat.session_path().is_none() && !state.chats.is_opening(chat))
}

/// The thread's tail in the window's own row shapes, and how many older rows the
/// window left out.
fn window_rows(
    chat: &ChatId,
    thread: Option<&ChatState>,
    images: &Images,
) -> (Vec<ChatItemView>, u32) {
    let Some(thread) = thread else {
        return (Vec::new(), 0);
    };
    let rows: Vec<ChatItem> = thread.last_items(THREAD_ITEMS).cloned().collect();
    let dropped = narrow(thread.items.len().saturating_sub(rows.len()));
    // The window's OWN builder: the message, reasoning and tool rows of the chat
    // the window opened, with that chat's sent images.
    let items = view::window_rows(chat.as_str(), &rows, images);
    (items, dropped)
}

/// One chat's agents: the panel's counters, the chat's total clock from the
/// children's own times, and their cards.
fn agents(state: &AppState, thread: Option<&ChatState>) -> PhoneAgentsView {
    let Some(thread) = thread else {
        return empty_agents();
    };
    let language = state.language();
    let panel = helpers::view_of(thread, language);
    let clocks = state_view::agent_clocks(thread);
    let rows: Vec<PhoneAgentView> = panel
        .tasks
        .into_iter()
        // The cards and their clocks are both read from the same task list, in
        // the same order (the helper state's merge rule), so the pairing is the
        // list's own. `MAX_PHONE_AGENTS` bounds what one snapshot can carry.
        .zip(clocks.iter())
        .take(MAX_PHONE_AGENTS)
        .map(|(row, clock)| agent_row(row, Some(clock)))
        .collect();
    PhoneAgentsView {
        summary_line: panel.summary_line,
        running: panel.running,
        queued: panel.queued,
        waiting: panel.waiting,
        finished: panel.finished,
        total: narrow(clocks.len()),
        started_at: clocks
            .iter()
            .filter_map(|clock| clock.started_at)
            .reduce(f64::min),
        // The latest end only once NOTHING runs: while an agent is still going,
        // the total has not ended, and a number there would be invented.
        ended_at: if clocks
            .iter()
            .any(|clock| clock.started_at.is_some() && clock.ended_at.is_none())
        {
            None
        } else {
            clocks
                .iter()
                .filter_map(|clock| clock.ended_at)
                .reduce(f64::max)
        },
        rows,
    }
}

/// The agents' slice of a chat the app no longer holds: every count zero and no
/// card, which is what a closed chat answers in the moment before its stream
/// ends.
fn empty_agents() -> PhoneAgentsView {
    PhoneAgentsView {
        summary_line: String::new(),
        running: 0,
        queued: 0,
        waiting: 0,
        finished: 0,
        total: 0,
        started_at: None,
        ended_at: None,
        rows: Vec::new(),
    }
}

/// One card: the panel's own row beside the child's clock for that card. The row
/// is destructured, so a field the panel grows is a compile error here rather
/// than a value the phone silently stops carrying.
fn agent_row(row: HelperRowView, clock: Option<&PanelAgentClockView>) -> PhoneAgentView {
    let HelperRowView {
        id,
        title,
        agent,
        status,
        status_label,
        turns,
        tool_calls,
        last_step,
        error,
    } = row;
    PhoneAgentView {
        id,
        title,
        agent,
        status,
        status_label,
        turns,
        tool_calls,
        last_step,
        error,
        started_at: clock.and_then(|clock| clock.started_at),
        ended_at: clock.and_then(|clock| clock.ended_at),
    }
}

/// One agent's thread of one chat, whichever chat the window is on.
fn agent_thread(state: &AppState, chat: &ChatId, agent: &str) -> Option<PhoneAgentThreadView> {
    let thread = state.chats.state(chat)?;
    let language = state.language();
    // The agent's own card, from the very rows and clocks `agents` pairs: the
    // header's meta and the agent screen's card are one value, never two reads.
    let card = helpers::view_of(thread, language)
        .tasks
        .into_iter()
        .zip(state_view::agent_clocks(thread))
        .find(|(row, _)| row.id == agent)
        .map(|(row, clock)| agent_row(row, Some(&clock)))?;
    Some(PhoneAgentThreadView {
        at_ms: now_ms() as f64,
        chat_id: chat.as_str().to_owned(),
        thread: helper_thread::thread_of(thread, agent, language)?,
        agent: card,
        chrome: chrome(state),
    })
}

/// The one line an inbox card shows for a chat: the question it waits on, else
/// the last thing worth saying in its thread, else the last step an agent
/// reported. `None` for a chat with nothing to say yet.
fn preview(thread: &ChatState) -> Option<String> {
    // A chat that needs the user says what it needs: the dialog's own words, in
    // the order the window draws them.
    if let Some(dialog) = thread.pending_dialogs.first() {
        return Some(bounded(dialog_text(dialog)));
    }
    // Walked from the END, bounded: the newest row that names something real.
    for item in thread.items.iter().rev().take(PREVIEW_SCAN) {
        match item {
            ChatItem::Text(message) => {
                if let Some(line) = first_line(&message.text) {
                    return Some(bounded(&line));
                }
            }
            ChatItem::Tool {
                tool_name, args, ..
            } => {
                return Some(bounded(&step_line(tool_name, args.as_ref())));
            }
            // A reasoning block is not a step: it is what the agent thought, and
            // the card shows what it DID.
            ChatItem::Thinking { .. } => {}
        }
    }
    // A chat whose whole transcript is still arriving may already have agents:
    // the last step they reported is the honest line then.
    thread
        .helpers
        .tasks
        .iter()
        .rev()
        .find_map(|task| task.last_step.as_deref())
        .map(bounded)
}

/// The words of one pending dialog, as its own text: the question an extension
/// asks is the extension's, never a sentence this side assembles.
fn dialog_text(dialog: &gentle_core::chat::Dialog) -> &str {
    use gentle_core::chat::Dialog;
    match dialog {
        Dialog::Confirm { title, message, .. } => {
            if message.trim().is_empty() {
                title
            } else {
                message
            }
        }
        Dialog::Select { title, .. }
        | Dialog::Input { title, .. }
        | Dialog::Editor { title, .. } => title,
    }
}

/// The child's tool name and the first argument that names what it did, on one
/// line: `bash · cargo test -p gentle-core`, which is what the card's subject
/// line says.
fn step_line(tool_name: &str, args: Option<&gentle_core::chat::ToolPayload>) -> String {
    let subject = args
        .and_then(|args| args.value.as_object())
        .and_then(|object| {
            STEP_KEYS
                .iter()
                .find_map(|key| object.get(*key).and_then(serde_json::Value::as_str))
        })
        .and_then(first_line);
    match subject {
        Some(subject) => format!("{tool_name} · {subject}"),
        None => tool_name.to_owned(),
    }
}

/// The first line of `text` that says something, trimmed. `None` for text that
/// holds only whitespace.
fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// `text` as a glance: its first [`PREVIEW_CHARS`] characters. The character
/// count is the bound, not the byte count, so a multi-byte line is never cut in
/// the middle of a character.
fn bounded(text: &str) -> String {
    let line = first_line(text).unwrap_or_default();
    line.chars().take(PREVIEW_CHARS).collect()
}

/// How long ago the chat's session file moved, in milliseconds, by THIS server's
/// clock: the sidebar's own notion of when a chat last said anything
/// (`SessionItem::modified_ms`). `None` for a chat whose session row does not
/// exist yet.
fn age_ms(state: &AppState, chat: &ChatId) -> Option<f64> {
    let path = chat.session_path()?;
    let session = state.sessions.iter().find(|session| session.path == path)?;
    Some(now_ms().saturating_sub(session.modified_ms) as f64)
}

/// A count the contract carries as `u32`: saturating, never wrapping, so a
/// clamped count marks a clamp instead of aliasing a small one.
pub(crate) fn narrow(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
