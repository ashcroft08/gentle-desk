//! The `ViewState` slice of one `AppState`: the pure rule that decides what the
//! web side sees (S2).
//!
//! Every field is a slice the state really holds, never the whole `AppState`:
//! the foreground chat named as the app names it, the tail of its thread, the
//! first dialog its extension waits on, the notices flattened, the chats that
//! are not idle, its helpers panel and the open helper's thread, and the session
//! list as a status, a total and a revision instead of rows - the rows are
//! served one window at a time (S3). What the app state does NOT carry comes in
//! beside it ([`ShellParts`]): the config's notice, the fatal launcher failure
//! (the state has no process at all, `bridge::fatal`), the line a refused
//! workspace action left (`bridge::notice`), the images a chat holds or sent,
//! which the shell reads and the reducer never sees (`bridge::images`), the
//! version this run runs as, and the notes it follows (`bridge::whats_new`).

use gentle_app::{AppState, ChatActivity, ModelsStatus};
use gentle_core::chat::{ChatMessage, ChatState};
use gentle_core::i18n::Language;
use gentle_core::rpc::panel::CANCEL_JOB;
use gentle_runtime::app_config::{Notifications, Theme};
use gentle_runtime::badge::{Badge, BadgeMark};

use crate::contract::{
    AuthView, BranchView, ChatActivityMark, ChatActivityView, ChatItemView, ChatProfileView,
    ContextUsageView, FolderView, FontSizeView, FontView, ImageView, LanguageView, ModelChipView,
    ModelChoiceView, ModelListStatusView, NoticeActionView, NoticeLevel, NoticeView,
    NotificationsMode, PanelAgentClockView, PanelAgentDetailView, PanelAgentsView, PanelChangeMark,
    PanelChangesView, PanelFileView, PanelJobOutputView, PanelJobView, PanelJobsView,
    PanelReviewChangeStatus, PanelReviewChangeView, PanelReviewEffective,
    PanelReviewScopeStateView, PanelReviewScopeView, PanelReviewSource, PanelReviewView,
    PanelRootView, PanelTodoItemView, PanelTodoMark, PanelTodoView, PanelView, PhoneMarkView,
    PhoneView, QueuedPromptView, SessionModeView, ShellView, ThemeView, ThreadWindowView,
    UpdateRunView, UpdatesView, UsageView, UserIndexView, ViewState, VoiceDownloadView,
    VoiceErrorView, VoiceTranscriptView, VoiceView, WelcomeView, WhatsNewView,
};
use crate::images::Images;
use crate::view::window::ThreadWindow;
use crate::{dialogs, helper_thread, helpers, sessions, view};

/// Everything the slice carries that the app state does not: the shell's own
/// lines, the theme of this run, what the app found about the shell, and the
/// images the chats hold.
///
/// One value rather than six arguments, so [`view_state`] reads as what it is
/// (the state plus what the shell knows) instead of a wall of parameters.
pub struct ShellParts<'a> {
    /// What became of the config file: read, or not.
    pub config_notice: Option<String>,
    /// Why the last workspace action was refused.
    pub workspace_notice: Option<String>,
    /// Why the last session action was refused (T2's rename).
    pub sessions_notice: Option<String>,
    /// The notes of the version this run follows (what's-new S3b), `None` until
    /// the fetch answers with this version and after the modal is dismissed.
    pub whats_new: Option<WhatsNewView>,
    /// The version this run runs as (settings-dialog S5), `None` until the
    /// bridge names it at startup: the About section draws it, and it is what
    /// the dismiss stores as the last run's.
    pub app_version: Option<String>,
    /// The run's one fatal launcher failure.
    pub fatal: Option<String>,
    /// The theme this run holds, as the app config remembers it.
    pub theme: Theme,
    /// The family this run draws in, as the app config remembers it, already in
    /// the contract's own spelling: what `bridge::font` mapped it to.
    pub font: FontView,
    /// The base text size this run draws in, the same way.
    pub font_size: FontSizeView,
    /// The resizable panel widths this run holds, as the app config remembers them.
    pub panel_widths: crate::contract::PanelWidthsView,
    /// The language this run holds, as the app config remembers it: `None` while
    /// no preference is stored, which is when the web side starts from the
    /// system's own locale.
    pub language: Option<Language>,
    /// When this run notifies the user, as the app config remembers it.
    pub notifications: Notifications,
    /// The Terminal preferences this run holds (settings-improvements T1),
    /// already in the contract's own spelling.
    pub terminal_prefs: crate::contract::TerminalPrefsView,
    /// The Files / Editor preferences this run holds, the same way.
    pub editor_prefs: crate::contract::EditorPrefsView,
    /// The phone section's slice (phone-access T1b): the switch, the loopback
    /// server that exists only while it is on, and what Tailscale reports.
    pub phone: PhoneView,
    /// The shell and home this run sees.
    pub shell: ShellView,
    /// The Profile tab's view of one chat (profiles-editor T2b-2, L11), as the
    /// shell holds it: it belongs to the chat its own `chat_id` names.
    pub chat_profile: Option<ChatProfileView>,
    /// The session permission mode of one chat (composer-dock T3b, L7), as the
    /// shell holds it: the chat it was read for, and what that chat's own child
    /// answered. The chat is carried beside the view for the same reason
    /// [`chat_profile`](Self::chat_profile) carries its own: the two are compared
    /// to the foreground chat here before anything is drawn.
    pub session_mode: Option<(String, SessionModeView)>,
    /// The rows read from the foreground chat's session FILE while its child
    /// starts (`bridge::transcript`, chat-open-latency T1), with the chat they
    /// were read for. Whether they may be drawn is this module's rule, below.
    pub transcript: Option<(String, Vec<ChatMessage>)>,
    /// The branch the foreground chat's folder is on (design/composer-dock S2,
    /// R3, R4), as the shell's git cache holds it. It arrives with the directory
    /// it was read from, so a read that lands after the user moved to another
    /// chat is dropped instead of labelling the wrong folder.
    pub branch: Option<BranchView>,
    /// Where the shell's authentication stands (0.1.12, T3).
    pub auth: AuthView,
    /// The versions this machine runs (0.1.12, S2, S7).
    pub updates: UpdatesView,
    /// The Updates pane's in-app run (gentle-shell-only T3, S3).
    pub update_run: Option<UpdateRunView>,
    /// The subscription usage the shell's own sources report, read on the Usage
    /// pane's behalf.
    pub usage: UsageView,
    /// The images each chat holds or sent.
    pub images: &'a Images,
    /// The folder a NEW chat was opened in (composer-dock L12), with the chat it
    /// belongs to: the chip names the workspace's folder while the chat's own
    /// session row does not exist yet. The chat is carried for the same gate the
    /// other per-chat slices keep here.
    pub folder_hint: Option<(String, crate::contract::FolderView)>,
    /// View A's data (welcome-screen T1, S1, S3, R3, R4), built by the shell from
    /// the config and the tree of this revision: the last workspace, its recent
    /// chats and the other configured workspaces. It is read whatever the
    /// foreground chat is, because a push that CLOSES the last chat is the one
    /// that has to bring the screen back; whether it is carried at all is this
    /// module's foreground gate ([`view_state`]).
    pub welcome: WelcomeView,
}

/// What the shell keeps BESIDE the state for the thread's own slice: the
/// user-message index of the chat on screen and the history window it may be
/// drawing (thread-navigation T1, S2, S4).
///
/// Both are shell-owned and both outlive one push - the index is cached across
/// them, the window is open until it is closed - so they cannot be derived here:
/// this type is what the holder's cache hands over, and [`view_state`] keeps the
/// one rule they share with every other per-chat slice: it carries the FOREGROUND
/// chat's value and nobody else's.
pub(crate) struct ThreadParts<'a> {
    /// The user-message index, with the chat it was built for.
    pub user_index: Option<(&'a str, &'a UserIndexView)>,
    /// The open history window, with the chat it was opened for.
    pub window: Option<&'a ThreadWindow>,
    /// When this slice is a PUSH, the `(chat, revision)` of the last index a push
    /// carried: the index travels only when this chat or revision differs, and
    /// the tracker advances when it does. `None` for a fresh read (a webview's
    /// `get_view_state`), which always carries the index.
    pub sent: Option<&'a mut Option<(String, u32)>>,
}

/// What a thread slice draws: the transcript rows, whether they are the
/// provisional ones, and the window that owns them when one is open.
struct Drawn {
    items: Vec<ChatItemView>,
    provisional: bool,
    window: Option<ThreadWindowView>,
}

/// The slice of `state` as it stands now, carrying the revision the holder
/// keeps for the session list (the web side compares it to know when the page of
/// rows it holds is stale) and everything the shell owns ([`ShellParts`]), and
/// what the shell derives from that very state for the thread ([`ThreadParts`]).
pub(crate) fn view_state(
    state: &AppState,
    sessions_revision: u32,
    shell: ShellParts<'_>,
    thread: ThreadParts<'_>,
) -> ViewState {
    let ShellParts {
        config_notice,
        workspace_notice,
        sessions_notice,
        whats_new,
        app_version,
        fatal,
        theme,
        font,
        font_size,
        panel_widths,
        language,
        notifications,
        terminal_prefs,
        editor_prefs,
        phone,
        shell,
        chat_profile,
        session_mode,
        transcript,
        branch,
        auth,
        updates,
        update_run,
        usage,
        images,
        folder_hint,
        welcome,
    } = shell;
    let helpers_view = helpers::helpers(state);
    let foreground = state
        .chats
        .foreground()
        .map(|chat| chat.as_str().to_owned());
    let queued_prompts: Vec<QueuedPromptView> = state
        .chats
        .foreground()
        .map(|chat| {
            state
                .chats
                .queued_prompts(chat)
                .into_iter()
                .map(|(id, text)| QueuedPromptView { id, text })
                .collect()
        })
        .unwrap_or_default();
    // The Profile tab's view is the foreground chat's and nobody else's, the same
    // rule the images follow (profiles-editor T2b-2, L11): a read that lands after
    // the user moved to another chat never draws on the wrong one.
    let chat_profile = match (chat_profile, foreground.as_deref()) {
        (Some(view), Some(chat)) if view.chat_id == chat => Some(view),
        _ => None,
    };
    // The session mode is the foreground chat's and nobody else's, by the same
    // rule (composer-dock T3b, L7): an answer that lands after the user moved to
    // another chat never labels the wrong one.
    let session_mode = match (session_mode, foreground.as_deref()) {
        (Some((chat_id, view)), Some(chat)) if chat_id == chat => Some(view),
        _ => None,
    };
    // The folder and the branch it is on are one answer (design/composer-dock S2,
    // R3, R4): the branch is kept only while it was read from the very directory
    // the folder chip names, so a read still in flight for the chat the user just
    // left never labels the one they are looking at.
    let foreground_folder = foreground_folder(state).or_else(|| {
        // A chat opened before its session exists names the folder the
        // workspace handed it (composer-dock L12): the hint is the fallback,
        // only for the chat it belongs to.
        match (&folder_hint, foreground.as_deref()) {
            (Some((chat, view)), Some(foreground)) if chat == foreground => Some(view.clone()),
            _ => None,
        }
    });
    let foreground_branch = branch_of(foreground_folder.as_ref(), branch);
    let ThreadParts {
        user_index: index_parts,
        window,
        sent,
    } = thread;
    // The rows read from the chat's session file are the thread only while that
    // chat's child has answered nothing and the reducer holds no row of its own:
    // the child's answer always wins (S4, chat-open-latency T1).
    let provisional = provisional_rows(state, transcript);
    let drawn = drawn(state, images, provisional, window, foreground.as_deref());
    // The rail's index is the foreground chat's and nobody else's (the same rule
    // the chat profile and the session mode follow), and it is ABSENT while the
    // drawn rows are the file's provisional tail: the session's own row sequence is
    // not in memory yet, so neither `row` nor `rows` could be true.
    //
    // On a push it is also ABSENT when this chat and revision are the ones the
    // last push already sent (stream-perf S3): the web side keeps the index it
    // holds, and a chat switch (a different chat) or a changed revision sends it
    // again. A fresh read (`sent` None) always carries it.
    let user_index = match (index_parts, foreground.as_deref()) {
        (Some((chat, index)), Some(fg)) if chat == fg && !drawn.provisional => {
            let already_sent = match sent.as_ref() {
                Some(last) => last.as_ref().is_some_and(|(sent_chat, sent_revision)| {
                    sent_chat == chat && *sent_revision == index.revision
                }),
                None => false,
            };
            if already_sent {
                None
            } else {
                if let Some(last) = sent {
                    *last = Some((chat.to_owned(), index.revision));
                }
                Some(index.clone())
            }
        }
        _ => None,
    };
    // View A is the screen of NO foreground chat and of no other state
    // (welcome-screen R1): with a chat on screen the web side draws none of it,
    // so the slice does not carry it either.
    let welcome = foreground.is_none().then_some(welcome);
    ViewState {
        theme: view_theme(theme),
        font,
        font_size,
        panel_widths,
        language: view_language(language),
        notifications: view_notifications(notifications),
        terminal_prefs,
        editor_prefs,
        phone,
        shell,
        foreground_chat: foreground.clone(),
        foreground_fresh: state
            .chats
            .foreground()
            .is_some_and(|chat| state.chats.is_fresh(chat)),
        foreground_title: state
            .chats
            .foreground()
            .map(|chat| sessions::view::header_title(state, chat)),
        foreground_folder,
        foreground_branch,
        list_status: sessions::view::status(state),
        sessions_revision,
        total_sessions: sessions::view::total(state),
        // Every chat whose child this run started, idle ones included: the
        // Updates pane's chats-closed gate reads exactly this (0.1.12, S4).
        open_chats: u32::try_from(state.chats.len()).unwrap_or(u32::MAX),
        items: drawn.items,
        transcript_provisional: drawn.provisional,
        user_index,
        thread_window: drawn.window,
        notices: state.notices.iter().map(NoticeView::of).collect(),
        dialog: dialogs::dialog(state),
        helpers: helpers_view,
        selected_helper: state.selected_helper.clone(),
        helper_thread: helper_thread::thread(state),
        activity: activity_view(state),
        images: foreground
            .map(|chat| {
                images
                    .pending(&chat)
                    .into_iter()
                    .map(ImageView::from)
                    .collect()
            })
            .unwrap_or_default(),
        images_notice: images.notice(),
        model_chip: model_chip_view(state),
        context_usage: context_usage_view(state),
        chat_profile,
        session_mode,
        queued_prompts,
        panel: panel_view(state),
        voice: voice_view(state),
        auth,
        updates,
        update_run,
        usage,
        config_notice,
        workspace_notice,
        sessions_notice,
        whats_new,
        app_version,
        fatal,
        welcome,
    }
}

/// The rows the thread draws, oldest first, and what says where they came from.
///
/// Three whole answers, and one of them owns the other two:
///
/// - an open history window of THIS chat draws its frozen rows in both lists
///   (thread-navigation T1, S4), and no provisional row can be on screen while it
///   does: a window is opened only on a session whose rows are in the state, and the
///   provisional rows are drawn only while the state holds none;
/// - the rows read from the chat's session FILE are drawn while its child has
///   answered nothing (`chat-open-latency` T1);
/// - otherwise the tail, exactly as it has always been pushed.
fn drawn(
    state: &AppState,
    images: &Images,
    provisional: Option<Vec<ChatMessage>>,
    window: Option<&ThreadWindow>,
    foreground: Option<&str>,
) -> Drawn {
    // A window belongs to the chat it was opened for: one that lands after the user
    // moved on is never drawn on the chat they are looking at.
    let window = match (window, foreground) {
        (Some(window), Some(chat)) if window.chat == chat => Some(window),
        _ => None,
    };
    if let Some(window) = window {
        let items = view::window_rows(&window.chat, window.rows(), images);
        return Drawn {
            items,
            provisional: false,
            window: Some(window.view()),
        };
    }
    let (items, provisional) = match provisional {
        Some(rows) => (view::provisional(&rows), true),
        None => (view::items(state, images), false),
    };
    Drawn {
        items,
        provisional,
        window: None,
    }
}

/// The folder the foreground chat runs in (design/composer-dock S2, R4), read
/// from the session row the header's title also reads.
///
/// The name is `SessionItem::project`, the very rule a sidebar row applies, so
/// the composer's chip and the row can never name the same folder differently;
/// the whole directory travels beside it, for the hover only. A chat whose
/// session file is not listed yet (one started a moment ago) has no folder to
/// name, so it has none - absent, never a placeholder (R3's rule).
///
/// `pub(crate)` because the shell reads the same directory to ask git about it
/// (`bridge::AppStateHolder::branch_view`): one lookup, so the branch chip and the
/// folder chip can never name two different folders.
pub(crate) fn foreground_folder(state: &AppState) -> Option<FolderView> {
    folder_of(state, state.chats.foreground()?)
}

/// The folder ONE chat runs in, read from the session row its title also reads
/// (phone-access T2):
///
/// The name is `SessionItem::project`, the very rule a sidebar row applies, so a
/// composer chip, a row and the phone's context line can never name the same
/// folder differently; the whole directory travels beside it, for the hover
/// only. The phone's projection takes the NAME and never the path: the phone
/// draws what the desktop draws and nothing more.
///
/// A chat whose session file is not listed yet (one started a moment ago) has no
/// folder to name, so it has none - absent, never a placeholder (R3's rule).
pub(crate) fn folder_of(state: &AppState, chat: &gentle_app::ChatId) -> Option<FolderView> {
    let session = state
        .sessions
        .iter()
        .find(|session| Some(session.path.as_str()) == chat.session_path())?;
    Some(FolderView {
        name: session.project().to_owned(),
        path: session.cwd.clone(),
    })
}

/// The branch chip's slice: the cached answer, kept only while it was read from
/// the very directory the folder chip beside it names (design/composer-dock S2,
/// R3, R4).
///
/// Both strings come from one field of one session row, so comparing them for
/// equality is exact: an answer whose directory is not the folder's is a read
/// that landed after the user moved on, and it is dropped rather than drawn.
fn branch_of(folder: Option<&FolderView>, branch: Option<BranchView>) -> Option<BranchView> {
    let folder = folder?;
    branch.filter(|branch| branch.path == folder.path)
}

/// The status panel of the FOREGROUND chat (status-panel S4-S8), one to one from
/// that chat's own state.
///
/// The panel lives in a chat's [`ChatState`], so this is the chat on screen's own
/// and no other's: a chat switch draws the chat the user moved to, and a chat
/// nothing answered for carries four absent tabs - never another chat's rows.
fn panel_view(state: &AppState) -> PanelView {
    state
        .chats
        .foreground()
        .and_then(|chat| state.chats.state(chat))
        .map_or_else(PanelView::default, panel_of)
}

/// The status panel of ONE chat (status-panel S4-S8; pwa-parity S9), one to one
/// from that chat's own state.
///
/// The desktop asks it for the chat on screen and the phone asks it for any open
/// chat, whichever the window is on, so both screens project the same rows in the
/// desktop's own shapes and a chat with nothing answered carries absent tabs -
/// never another chat's rows.
pub(crate) fn panel_of(chat: &ChatState) -> PanelView {
    let panel = &chat.panel;
    PanelView {
        todo: panel.todo.as_ref().map(todo_view),
        changes: panel.changes.as_ref().map(|changes| PanelChangesView {
            roots: changes
                .roots
                .iter()
                .map(|root| PanelRootView {
                    label: root.label.clone(),
                })
                .collect(),
            files: changes
                .files
                .iter()
                .map(|file| PanelFileView {
                    path: file.path.clone(),
                    mark: view_change_mark(file.mark),
                    added: file.added,
                    deleted: file.deleted,
                })
                .collect(),
            // The header's two totals are the rows' own, and a number the
            // contract narrows to `u32` saturates rather than wrapping.
            count: changes.files_count(),
            added: u32::try_from(changes.added()).unwrap_or(u32::MAX),
            deleted: u32::try_from(changes.deleted()).unwrap_or(u32::MAX),
            truncated: changes.truncated,
            counts_pending: changes.counts_pending,
        }),
        jobs: panel.jobs.as_ref().map(|jobs| PanelJobsView {
            jobs: jobs.jobs.iter().map(job_view).collect(),
        }),
        job_output: panel.job_output.as_ref().map(|out| PanelJobOutputView {
            job: job_view(&out.job),
            output: out.output.clone(),
            truncated: out.truncated,
        }),
        review: panel_review_view(panel),
        // One clock per card the Agentes tab draws, from the child's OWN frame
        // (status-panel S10): no time of this app's is ever drawn as an agent's.
        agents: Some(agent_clocks(chat)),
        agent_details: panel.agents.as_ref().map(|agents| PanelAgentsView {
            items: agents
                .items
                .iter()
                .map(|item| PanelAgentDetailView {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    state: item.state.clone(),
                    step: item.step.clone(),
                    model: item.model.clone(),
                    thinking: item.thinking.clone(),
                    tokens: item.tokens,
                    cost: item.cost,
                })
                .collect(),
            active: agents.active,
            runs: agents.runs,
            tokens: agents.tokens,
            cost: agents.cost,
        }),
        jobs_can_cancel: panel
            .capabilities
            .as_ref()
            .map(|capabilities| capabilities.supports(CANCEL_JOB)),
    }
}

/// One background job as the contract carries it, shared by the jobs list, the
/// job output and a cancelled job's answer.
pub(crate) fn job_view(job: &gentle_core::rpc::panel::JobRow) -> PanelJobView {
    PanelJobView {
        id: job.id.clone(),
        label: job.label.clone(),
        status: job.status.clone(),
        // The wire refuses a 64-bit integer; an epoch millisecond and an exit
        // code are exact in a double.
        started_at: job.started_at as f64,
        ended_at: job.ended_at.map(|ended| ended as f64),
        exit_code: job.exit_code.map(|code| code as f64),
    }
}

/// One clock per agent card of ONE chat, in the order the cards are drawn, from
/// the child's own activity frame (status-panel S10, phone-access T2).
///
/// The panel asks this for the chat on screen and the phone asks it for any open
/// chat: one rule, so a card's clock is the same on both screens and neither ever
/// draws a time of this app's as an agent's.
pub(crate) fn agent_clocks(chat_state: &ChatState) -> Vec<PanelAgentClockView> {
    chat_state
        .helpers
        .tasks
        .iter()
        .map(|task| PanelAgentClockView {
            id: task.id.clone(),
            started_at: task.started_at_ms.map(|ms| ms as f64),
            ended_at: task.ended_at_ms.map(|ms| ms as f64),
        })
        .collect()
}

/// The Tareas tab as the contract names it (status-panel S4): the desktop panel
/// and the phone's chat snapshot both map the chat's own `panel.todo` through
/// this one function, so the two screens draw the same list.
pub(crate) fn todo_view(todo: &gentle_core::rpc::panel::TodoPanel) -> PanelTodoView {
    PanelTodoView {
        items: todo
            .items
            .iter()
            .map(|item| PanelTodoItemView {
                // The wire refuses a 64-bit integer, and a task number is
                // exact in a double (status-panel S4).
                id: item.id as f64,
                title: item.title.clone(),
                mark: view_todo_mark(item.state),
                note: item.note.clone(),
            })
            .collect(),
        current: todo.current.clone(),
        done: todo.progress.done,
        total: todo.progress.total,
        open: todo.progress.open,
        truncated: todo.truncated,
    }
}

/// The task mark as the contract names it.
fn view_todo_mark(mark: gentle_core::rpc::panel::TodoMark) -> PanelTodoMark {
    match mark {
        gentle_core::rpc::panel::TodoMark::Pending => PanelTodoMark::Pending,
        gentle_core::rpc::panel::TodoMark::InProgress => PanelTodoMark::InProgress,
        gentle_core::rpc::panel::TodoMark::Blocked => PanelTodoMark::Blocked,
        gentle_core::rpc::panel::TodoMark::Done => PanelTodoMark::Done,
        gentle_core::rpc::panel::TodoMark::Dropped => PanelTodoMark::Dropped,
        gentle_core::rpc::panel::TodoMark::Other => PanelTodoMark::Other,
    }
}

/// The file mark as the contract names it.
fn view_change_mark(mark: gentle_core::rpc::panel::ChangeMark) -> PanelChangeMark {
    match mark {
        gentle_core::rpc::panel::ChangeMark::Modified => PanelChangeMark::Modified,
        gentle_core::rpc::panel::ChangeMark::Added => PanelChangeMark::Added,
        gentle_core::rpc::panel::ChangeMark::Deleted => PanelChangeMark::Deleted,
        gentle_core::rpc::panel::ChangeMark::Renamed => PanelChangeMark::Renamed,
        gentle_core::rpc::panel::ChangeMark::Untracked => PanelChangeMark::Untracked,
        gentle_core::rpc::panel::ChangeMark::Other => PanelChangeMark::Other,
    }
}

/// The Revisión tab's slice (S7, S1): the mode and its layer when the child
/// answered `get_review_mode`, beside the live sidebar review state from
/// snapshots and events. One side alone still reaches the tab; neither side is
/// an absent review, which the tab draws as its dash.
fn panel_review_view(panel: &gentle_core::rpc::panel::PanelSnapshot) -> Option<PanelReviewView> {
    let mode = panel.review;
    let status = panel.review_status.as_ref();
    if mode.is_none() && status.is_none() {
        return None;
    }
    Some(PanelReviewView {
        effective: mode.map_or(PanelReviewEffective::Unknown, |review| {
            view_review_effective(review.effective)
        }),
        source: mode.map_or(PanelReviewSource::Unknown, |review| {
            view_review_source(review.source)
        }),
        global: mode.map_or(PanelReviewScopeStateView::Unknown, |review| {
            view_scope_state(review.global)
        }),
        clone: mode.map_or(PanelReviewScopeStateView::Unknown, |review| {
            view_scope_state(review.clone)
        }),
        change: panel.review_change.as_ref().map(view_review_change),
        state: status.map(|status| status.state.clone()),
        label: status.map(|status| status.label.clone()),
        scope: status.and_then(|status| status.scope.clone()),
    })
}

/// One stored review-mode setting as the contract names it.
fn view_scope_state(state: gentle_core::rpc::panel::ReviewScopeState) -> PanelReviewScopeStateView {
    use gentle_core::rpc::panel::ReviewScopeState;
    match state {
        ReviewScopeState::Enabled => PanelReviewScopeStateView::Enabled,
        ReviewScopeState::Disabled => PanelReviewScopeStateView::Disabled,
        ReviewScopeState::Unset => PanelReviewScopeStateView::Unset,
        ReviewScopeState::Unknown => PanelReviewScopeStateView::Unknown,
    }
}

/// Which stored setting a review-mode change names, as the contract names it.
fn view_review_scope(scope: gentle_core::rpc::panel::ReviewScope) -> PanelReviewScopeView {
    use gentle_core::rpc::panel::ReviewScope;
    match scope {
        ReviewScope::Clone => PanelReviewScopeView::Clone,
        ReviewScope::Global => PanelReviewScopeView::Global,
    }
}

/// The desk's last review-mode change as the Revisión tab draws it. The token
/// never leaves Rust.
fn view_review_change(
    change: &gentle_core::rpc::panel::ReviewChangeOutcome,
) -> PanelReviewChangeView {
    use gentle_core::rpc::panel::ReviewChangeOutcome;
    match change {
        ReviewChangeOutcome::Confirmation {
            enabled,
            scope,
            title,
            message,
            ..
        } => PanelReviewChangeView {
            status: PanelReviewChangeStatus::ConfirmationRequired,
            enabled: Some(*enabled),
            scope: Some(view_review_scope(*scope)),
            title: Some(title.clone()),
            message: Some(message.clone()),
            changed: None,
            error: None,
        },
        ReviewChangeOutcome::Applied {
            enabled,
            scope,
            changed,
        } => PanelReviewChangeView {
            status: PanelReviewChangeStatus::Applied,
            enabled: Some(*enabled),
            scope: Some(view_review_scope(*scope)),
            title: None,
            message: None,
            changed: Some(*changed),
            error: None,
        },
        ReviewChangeOutcome::Refused { error } => PanelReviewChangeView {
            status: PanelReviewChangeStatus::Refused,
            enabled: None,
            scope: None,
            title: None,
            message: None,
            changed: None,
            error: Some(error.clone()),
        },
    }
}

/// The review mode as the contract names it.
fn view_review_effective(
    effective: gentle_core::rpc::panel::ReviewEffective,
) -> PanelReviewEffective {
    match effective {
        gentle_core::rpc::panel::ReviewEffective::Enabled => PanelReviewEffective::Enabled,
        gentle_core::rpc::panel::ReviewEffective::Disabled => PanelReviewEffective::Disabled,
        gentle_core::rpc::panel::ReviewEffective::Unknown => PanelReviewEffective::Unknown,
    }
}

/// The review mode's deciding layer as the contract names it.
fn view_review_source(source: gentle_core::rpc::panel::ReviewSource) -> PanelReviewSource {
    match source {
        gentle_core::rpc::panel::ReviewSource::Default => PanelReviewSource::Default,
        gentle_core::rpc::panel::ReviewSource::Global => PanelReviewSource::Global,
        gentle_core::rpc::panel::ReviewSource::Clone => PanelReviewSource::Clone,
        gentle_core::rpc::panel::ReviewSource::Unknown => PanelReviewSource::Unknown,
    }
}

/// The child's voice state of the FOREGROUND chat (voice-dictation S2), one to
/// one from that chat's own state.
///
/// `None` for no foreground chat and for a chat whose child answered nothing
/// about voice: absent is how the composer knows it has no status to draw,
/// instead of a fabricated "idle, not installed".
fn voice_view(state: &AppState) -> Option<VoiceView> {
    let chat = state
        .chats
        .foreground()
        .and_then(|chat| state.chats.state(chat))?;
    let voice = chat.voice.as_ref()?;
    Some(VoiceView {
        installed: voice.status.installed,
        installing: voice.status.installing,
        download: voice.status.download.map(|download| VoiceDownloadView {
            // The wire refuses a 64-bit integer; a byte count is exact in a
            // double.
            done_bytes: download.done_bytes as f64,
            total_bytes: download.total_bytes as f64,
        }),
        recording: voice.status.recording,
        transcribing: voice.status.transcribing,
        error: voice.status.error.map(view_voice_error),
        transcript: voice
            .transcript
            .as_ref()
            .map(|transcript| VoiceTranscriptView {
                text: transcript.text.clone(),
                truncated: transcript.truncated,
            }),
        partial: voice.partial.clone(),
        // The child's own event sequence, for the same reason: an epoch-sized
        // integer is exact in a double, and this one is a small counter.
        seq: voice.seq.map(|seq| seq as f64),
    })
}

/// The voice failure code as the contract names it.
fn view_voice_error(code: gentle_core::rpc::voice::VoiceErrorCode) -> VoiceErrorView {
    use gentle_core::rpc::voice::VoiceErrorCode::{
        AlreadyInstalled, AlreadyInstalling, AlreadyRecording, CaptureFailed, DecodeFailed,
        InstallFailed, NoSpeech, NotInstalled, NotRecording, Unavailable, Unknown,
    };
    match code {
        InstallFailed => VoiceErrorView::InstallFailed,
        Unavailable => VoiceErrorView::Unavailable,
        NotInstalled => VoiceErrorView::NotInstalled,
        AlreadyInstalled => VoiceErrorView::AlreadyInstalled,
        AlreadyInstalling => VoiceErrorView::AlreadyInstalling,
        AlreadyRecording => VoiceErrorView::AlreadyRecording,
        NotRecording => VoiceErrorView::NotRecording,
        CaptureFailed => VoiceErrorView::CaptureFailed,
        NoSpeech => VoiceErrorView::NoSpeech,
        DecodeFailed => VoiceErrorView::DecodeFailed,
        Unknown => VoiceErrorView::Unknown,
    }
}

/// The composer's model chip from the app state, one to one. A no-foreground
/// state shows nothing, so every field is simply the app's value.
fn model_chip_view(state: &AppState) -> ModelChipView {
    ModelChipView {
        status: match &state.models_status {
            ModelsStatus::Unknown => ModelListStatusView::Unknown,
            ModelsStatus::Loading => ModelListStatusView::Loading,
            ModelsStatus::Ready => ModelListStatusView::Ready,
            ModelsStatus::Empty => ModelListStatusView::Empty,
            ModelsStatus::Failed(error) => ModelListStatusView::Failed(error.clone()),
        },
        models: state
            .models
            .iter()
            .map(|m| ModelChoiceView {
                provider: m.provider.clone(),
                model_id: m.model_id.clone(),
                name: m.name.clone(),
                reasoning: m.reasoning,
            })
            .collect(),
        current: state.model.as_ref().map(|m| ModelChoiceView {
            provider: m.provider.clone(),
            model_id: m.model_id.clone(),
            name: m.name.clone(),
            reasoning: m.reasoning,
        }),
        thinking_level: state.thinking_level.clone(),
        thinking_levels: state.thinking_levels.clone(),
    }
}

/// How full the foreground chat's context is (0.1.12, S5): the reading its own
/// child last reported. No foreground chat, or a chat that has not answered yet,
/// is every field null - which the chip draws as nothing, never as `0%`.
fn context_usage_view(state: &AppState) -> ContextUsageView {
    let usage = state
        .chats
        .foreground()
        .and_then(|chat| state.chats.context(chat));
    match usage {
        // The contract narrows both counts to `u32` (a model's window and a
        // session's token count are far below it); a number that somehow did not
        // fit is unknown rather than a wrapped lie.
        Some(usage) => ContextUsageView {
            tokens: usage.tokens.and_then(|tokens| u32::try_from(tokens).ok()),
            percent: usage.percent,
            window: usage
                .context_window
                .and_then(|window| u32::try_from(window).ok()),
        },
        None => ContextUsageView::default(),
    }
}

/// The theme as the contract names it: the two enums carry the same six names,
/// so the value never travels as a string that could drift from the stylesheet.
fn view_theme(theme: Theme) -> ThemeView {
    match theme {
        Theme::System => ThemeView::System,
        Theme::Dark => ThemeView::Dark,
        Theme::Gentle => ThemeView::Gentle,
        Theme::GentlemanCute => ThemeView::GentlemanCute,
        Theme::GentlemanSexy => ThemeView::GentlemanSexy,
        Theme::Light => ThemeView::Light,
    }
}

/// The language as the contract names it: the two tags are the ones the config
/// stores and the web's dictionaries are keyed by, so the value never travels as
/// a string that could drift from them. `None` while no preference is stored,
/// which is what the web side paints the system's own locale for.
fn view_language(language: Option<Language>) -> Option<LanguageView> {
    language.map(|language| match language {
        Language::En => LanguageView::En,
        Language::Es => LanguageView::Es,
    })
}

/// When the app notifies the user, as the contract names it: the two enums
/// carry the same two stored names, so the mode never travels as a string that
/// could drift from the config file.
fn view_notifications(notifications: Notifications) -> NotificationsMode {
    match notifications {
        Notifications::WhenUnfocused => NotificationsMode::WhenUnfocused,
        Notifications::Off => NotificationsMode::Off,
    }
}

/// The marks of the chats with something to show, in id order. The rule that
/// turns a chat's activity into a mark is `crates/runtime`'s (`Badge::on`), so
/// an idle chat is simply absent and this list stays as small as the chats that
/// are working, waiting or failed.
pub(crate) fn activity_view(state: &AppState) -> Vec<ChatActivityView> {
    state
        .chats
        .ids()
        .into_iter()
        .filter_map(|chat| {
            Some(ChatActivityView {
                chat_id: chat.as_str().to_owned(),
                activity: mark_of(state.chats.activity(chat)?)?,
            })
        })
        .collect()
}

/// One chat's activity as the mark the contract names, `None` for idle: the rule
/// is `crates/runtime`'s (`Badge::on`), so the desktop's badge list and the
/// phone's inbox draw the same mark for the same state (phone-access T2).
pub(crate) fn mark_of(activity: ChatActivity) -> Option<ChatActivityMark> {
    Badge::on(activity).map(|badge| view_mark(badge.mark))
}

/// One chat's activity as the phone's inbox draws it (phone-access S4, T2): the
/// same rule as [`mark_of`], with idle as a value of its own - the phone lists
/// every open chat, so the quiet ones need a mark too, and drawing nothing is not
/// one of them.
pub(crate) fn phone_mark(activity: ChatActivity) -> PhoneMarkView {
    mark_of(activity).map_or(PhoneMarkView::Idle, PhoneMarkView::of)
}

/// The badge mark as the contract names it: the two enums carry the same six
/// meanings, and the contract's names are the ones already on the wire.
fn view_mark(mark: BadgeMark) -> ChatActivityMark {
    match mark {
        BadgeMark::Working => ChatActivityMark::Working,
        BadgeMark::NewReply => ChatActivityMark::NewReply,
        BadgeMark::Queued => ChatActivityMark::Queued,
        BadgeMark::Opening => ChatActivityMark::Opening,
        BadgeMark::NeedsAttention => ChatActivityMark::NeedsAttention,
        BadgeMark::Ended => ChatActivityMark::Ended,
    }
}

/// The rows read from the foreground chat's session FILE, kept only while they
/// may be drawn (chat-open-latency T1, S4).
///
/// Four things have to hold at once, and all four are the app state's own (read
/// here, in the one place that has it):
///
/// - the rows were read for the chat that is on screen NOW, so a read that landed
///   after the user moved to another chat never draws on the wrong one;
/// - they hold something to draw;
/// - the chat's thread holds NO row of its own, because a row the reducer has is
///   the chat's own truth and the file's is a fallback;
/// - the chat's child has not answered `get_messages`, because that answer IS the
///   history and a file read that lands after it is never drawn - nor, further
///   back, re-installed ([`AppStateHolder::note_transcript`]).
fn provisional_rows(
    state: &AppState,
    transcript: Option<(String, Vec<ChatMessage>)>,
) -> Option<Vec<ChatMessage>> {
    let (chat_id, rows) = transcript?;
    if rows.is_empty() {
        return None;
    }
    let chat = state
        .chats
        .foreground()
        .filter(|chat| chat.as_str() == chat_id)?;
    if state.chats.history_loaded(chat) {
        return None;
    }
    if !state.chats.state(chat)?.items.is_empty() {
        return None;
    }
    Some(rows)
}

impl NoticeView {
    /// Flattens one app notice for display.
    pub(crate) fn of(notice: &gentle_app::Notice) -> Self {
        Self {
            id: view_notice_id(notice),
            text: notice.text.clone(),
            level: view_notice_level(notice.level),
            action: notice.action.as_ref().map(view_action),
        }
    }
}

/// The one action a notice may offer, as the contract names it. The chat id is
/// the one the restart intent takes back, exactly as `foreground_chat` carries
/// it, so a background chat's notice fixes that chat.
fn view_action(action: &gentle_app::NoticeAction) -> NoticeActionView {
    match action {
        gentle_app::NoticeAction::RestartChat(chat) => NoticeActionView::RestartChat {
            chat_id: chat.as_str().to_owned(),
        },
    }
}

/// The id the dismiss intent refers back to. The app's ids are a never-reused
/// counter that stays far below `u32::MAX` in practice; the contract narrows
/// both sides of the id to `u32`, and the saturating value would mark a
/// collapse, never silently aliasing another notice (each id is unique).
fn view_notice_id(notice: &gentle_app::Notice) -> u32 {
    u32::try_from(notice.id).unwrap_or(u32::MAX)
}

/// The contract's level enum matches the app's notice kinds one to one.
fn view_notice_level(level: gentle_app::NoticeLevel) -> NoticeLevel {
    match level {
        gentle_app::NoticeLevel::Info => NoticeLevel::Info,
        gentle_app::NoticeLevel::Warning => NoticeLevel::Warning,
        gentle_app::NoticeLevel::Error => NoticeLevel::Error,
    }
}

#[cfg(test)]
mod tests {
    //! The status panel's slice (status-panel S4-S8): the four tabs are the
    //! FOREGROUND chat's own.
    //!
    //! Everything here folds through the holder's own inputs, so what is asserted
    //! is the slice the web side really receives: no child, no window and no
    //! channel runs.

    use gentle_app::{ChatId, Input, Intent};
    use gentle_core::rpc::{decode_line, Decoded, RpcEvent};
    use serde_json::Value;

    use super::*;
    use crate::bridge::AppStateHolder;

    const FIRST: &str = "/sessions/first.jsonl";
    const SECOND: &str = "/sessions/second.jsonl";

    /// The `setWidget` frame pi pushes for one desk widget payload.
    fn widget(payload: Value) -> RpcEvent {
        let request = serde_json::json!({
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

    /// One answer of the desk's own snapshot read, with the four sections.
    fn snapshot() -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
            "requestId": "desk-panel-get_snapshot-1", "ok": true,
            "data": {
                "todo": {
                    "items": [
                        {"id": 1, "title": "Read it", "state": "done", "note": null},
                        {"id": 2, "title": "Wire it", "state": "in_progress", "note": "the channel"}
                    ],
                    "progress": {"done": 1, "total": 2, "open": 1},
                    "current": "Wire it",
                    "truncated": false
                },
                "jobs": {
                    "running": [{"id": "job-1", "label": "cargo test", "startedAt": 1765000000000i64, "elapsedMs": 10}],
                    "recent": []
                },
                // The feed's sidebar state, the shape a real child projects into a
                // snapshot: NOT `get_review_mode`'s mode (status-panel S7).
                "review": {"state": "ready", "label": "Not reviewed yet", "scope": "Candidate scope unavailable"}
            }
        })
    }

    /// One answer of the desk's own `get_review_mode` read, which is where the
    /// Revisión tab's mode comes from.
    fn review_mode() -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
            "requestId": "desk-panel-get_review_mode-1", "ok": true,
            "data": {"effective": "enabled", "source": "clone", "scopes": {"global": "unset", "clone": "enabled"}}
        })
    }

    /// One answer of the desk's own `get_changes` read.
    fn changes() -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
            "requestId": "desk-panel-get_changes-1", "ok": true,
            "data": {
                "roots": [{"id": "root-8a1f", "label": "gentle-desk-status"}],
                "files": [
                    {"root": "root-8a1f", "path": "crates/a.rs", "status": "modified", "added": 12, "deleted": 3},
                    {"root": "root-8a1f", "path": "docs/b.md", "status": "deleted", "added": 0, "deleted": 41}
                ],
                "truncated": false,
                "countsPending": true
            }
        })
    }

    /// One answer of the desk's own `capabilities` read, as the channel reports
    /// it: what the child advertises.
    fn capabilities(methods: &[&str]) -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
            "requestId": "desk-panel-capabilities-1", "ok": true,
            "data": {
                "schema": "gentle-shell.desktop-rpc/v1",
                "command": "gentle:desktop",
                "widget": "gentle-desktop-rpc",
                "methods": methods,
                "events": ["jobs_update"],
            }
        })
    }

    /// A `jobs_update` event carrying one stopped job, the follow-up a changed
    /// `cancel_job` gets from the child.
    fn stopped_job_event() -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "event", "seq": 2,
            "event": "jobs_update",
            "data": {"jobs": [
                {"id": "job-1", "label": "cargo test", "status": "stopped", "startedAt": 1765000000000i64, "endedAt": 1765000001000i64}
            ]}
        })
    }

    /// A holder with one chat open, whose child answered `answers` in order.
    fn opened(session: &str, answers: Vec<Value>) -> (AppStateHolder, ChatId) {
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(session);
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        for answer in answers {
            holder.fold_input(Input::ChatEvent {
                chat: chat.clone(),
                event: widget(answer),
            });
        }
        (holder, chat)
    }

    #[test]
    fn the_panel_is_the_foreground_chats_own_and_nobody_elses() {
        // The first chat's child answered the panel; the second's answered
        // nothing. Switching between them draws each one's own, never a mix.
        let (holder, first) = opened(FIRST, vec![snapshot(), changes()]);
        let second = ChatId::of_session(SECOND);
        holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
        holder.fold_input(Input::ChatOpened {
            chat: second.clone(),
        });

        // The chat on screen now: four absent tabs and no card of the first's.
        assert_eq!(
            holder.view().panel,
            PanelView {
                agents: Some(Vec::new()),
                ..PanelView::default()
            }
        );

        // Back to the first: its own panel is still there.
        holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
        assert!(
            holder.view().panel.todo.is_some(),
            "a chat keeps its own panel across a switch"
        );
    }

    #[test]
    fn the_tareas_tab_carries_the_counts_the_marks_and_the_running_item() {
        let (holder, _) = opened(FIRST, vec![snapshot()]);

        let todo = holder
            .view()
            .panel
            .todo
            .expect("the tab the answer carried");
        assert_eq!(todo.done, 1);
        assert_eq!(todo.total, 2);
        assert_eq!(todo.open, 1);
        assert_eq!(todo.current.as_deref(), Some("Wire it"));
        assert_eq!(todo.items[0].mark, PanelTodoMark::Done);
        assert_eq!(todo.items[1].mark, PanelTodoMark::InProgress);
        assert_eq!(todo.items[1].note.as_deref(), Some("the channel"));
        assert!(!todo.truncated);
    }

    #[test]
    fn the_cambios_tab_carries_the_roots_the_totals_and_one_row_per_file() {
        let (holder, _) = opened(FIRST, vec![changes()]);

        let view = holder.view();
        let changes = view.panel.changes.expect("the tab the answer carried");
        assert_eq!(changes.roots.len(), 1);
        assert_eq!(changes.roots[0].label, "gentle-desk-status");
        assert_eq!(changes.count, 2);
        assert_eq!(changes.added, 12);
        assert_eq!(changes.deleted, 44);
        assert_eq!(changes.files[0].mark, PanelChangeMark::Modified);
        assert_eq!(changes.files[1].mark, PanelChangeMark::Deleted);
        assert!(
            changes.counts_pending,
            "a count the child has not read yet travels with the row"
        );
    }

    #[test]
    fn the_trabajos_and_revision_tabs_carry_the_children_own_values() {
        // The snapshot carries the todo and the jobs; the mode comes from its own
        // read, because the snapshot's `review` member is the feed's sidebar state.
        let (holder, _) = opened(FIRST, vec![snapshot(), review_mode()]);

        let view = holder.view();
        let jobs = view.panel.jobs.expect("the tab the answer carried");
        assert_eq!(jobs.jobs.len(), 1);
        assert_eq!(jobs.jobs[0].label, "cargo test");
        assert_eq!(jobs.jobs[0].status, "running");
        assert_eq!(jobs.jobs[0].started_at, 1_765_000_000_000.0);
        assert_eq!(jobs.jobs[0].ended_at, None);
        assert_eq!(
            jobs.jobs[0].exit_code, None,
            "a code nobody recorded is absent, never a zero"
        );

        let review = view
            .panel
            .review
            .expect("the mode the get_review_mode answer carried");
        assert_eq!(review.effective, PanelReviewEffective::Enabled);
        assert_eq!(review.source, PanelReviewSource::Clone);
        assert_eq!(review.state.as_deref(), Some("ready"));
        assert_eq!(review.label.as_deref(), Some("Not reviewed yet"));
        assert_eq!(review.scope.as_deref(), Some("Candidate scope unavailable"));
    }

    #[test]
    fn jobs_can_cancel_comes_only_from_the_childs_own_capabilities() {
        let (holder, _) = opened(FIRST, Vec::new());
        assert_eq!(
            holder.view().panel.jobs_can_cancel,
            None,
            "before an answer the panel claims no support"
        );

        let (holder, _) = opened(
            FIRST,
            vec![capabilities(&["capabilities", "list_jobs", "cancel_job"])],
        );
        assert_eq!(holder.view().panel.jobs_can_cancel, Some(true));

        let (holder, _) = opened(FIRST, vec![capabilities(&["capabilities", "list_jobs"])]);
        assert_eq!(
            holder.view().panel.jobs_can_cancel,
            Some(false),
            "a resolved contract that does not advertise cancel_job offers no cancel control"
        );
    }

    #[test]
    fn a_jobs_update_after_a_cancel_moves_the_panel_row_to_stopped() {
        let (holder, chat) = opened(FIRST, vec![snapshot()]);
        assert_eq!(
            holder.view().panel.jobs.expect("rows").jobs[0].status,
            "running"
        );

        holder.fold_input(Input::ChatEvent {
            chat,
            event: widget(stopped_job_event()),
        });
        let jobs = holder.view().panel.jobs.expect("rows");
        assert_eq!(jobs.jobs[0].status, "stopped");
        assert_eq!(jobs.jobs[0].ended_at, Some(1_765_000_001_000.0));
    }

    #[test]
    fn a_snapshot_carries_the_live_review_state_without_setting_the_mode() {
        // A snapshot's `review` member is the feed's `{state, label, scope}`
        // (S1), so it reaches the tab as its own live status and never as the
        // mode `get_review_mode` answers.
        let (holder, _) = opened(FIRST, vec![snapshot()]);

        let view = holder.view();
        assert!(
            view.panel.todo.is_some(),
            "the snapshot's todo still reaches the tab"
        );
        let review = view
            .panel
            .review
            .expect("the live review state reaches the tab");
        assert_eq!(review.effective, PanelReviewEffective::Unknown);
        assert_eq!(review.source, PanelReviewSource::Unknown);
        assert_eq!(review.state.as_deref(), Some("ready"));
        assert_eq!(review.label.as_deref(), Some("Not reviewed yet"));
        assert_eq!(review.scope.as_deref(), Some("Candidate scope unavailable"));
    }

    /// One pushed `session_snapshot` event carrying a review section, exactly as
    /// a real child writes it (`crates/gentle-core/tests/fixtures/desktop-rpc-panel.json`).
    fn session_snapshot(review: Value) -> Value {
        serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "event", "seq": 21,
            "event": "session_snapshot", "data": {"sections": {"review": review}}
        })
    }

    #[test]
    fn the_review_state_updates_live_and_clears_when_the_session_reports_none() {
        let (holder, chat) = opened(FIRST, vec![snapshot(), review_mode()]);

        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: widget(session_snapshot(serde_json::json!({
                "state": "in_review",
                "label": "Review in progress",
                "scope": "status-panel.md"
            }))),
        });
        let review = holder.view().panel.review.expect("the live status");
        assert_eq!(review.effective, PanelReviewEffective::Enabled);
        assert_eq!(review.source, PanelReviewSource::Clone);
        assert_eq!(review.state.as_deref(), Some("in_review"));
        assert_eq!(review.label.as_deref(), Some("Review in progress"));
        assert_eq!(review.scope.as_deref(), Some("status-panel.md"));

        // A session that ends or swaps reports no review state: the live status
        // clears while the mode keeps its own meaning.
        holder.fold_input(Input::ChatEvent {
            chat,
            event: widget(session_snapshot(Value::Null)),
        });
        let review = holder.view().panel.review.expect("the mode is kept");
        assert_eq!(review.effective, PanelReviewEffective::Enabled);
        assert_eq!(review.source, PanelReviewSource::Clone);
        assert_eq!(review.state, None);
        assert_eq!(review.label, None);
        assert_eq!(review.scope, None);
    }

    #[test]
    fn the_review_state_is_the_foreground_chats_own_and_resets_when_reopened() {
        let (holder, first) = opened(FIRST, vec![snapshot(), review_mode()]);
        assert!(holder.view().panel.review.is_some());

        let second = ChatId::of_session(SECOND);
        holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
        holder.fold_input(Input::ChatOpened {
            chat: second.clone(),
        });
        assert!(
            holder.view().panel.review.is_none(),
            "a swap draws the other chat's panel, never the review state of the one left"
        );

        holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
        assert!(holder.view().panel.review.is_some());

        // Closing the chat ends its session; opening it again is a fresh chat
        // whose panel carries no review state from the old one.
        holder.fold_input(Input::Intent(Intent::CloseChat(first.clone())));
        assert!(holder.view().panel.review.is_none());
        holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
        holder.fold_input(Input::ChatOpened { chat: first });
        assert!(holder.view().panel.review.is_none());
    }

    /// The `setWidget` frame of the agents extension: the activity the helpers
    /// already fold, with the child's OWN start and end times on each task
    /// (gentle-pi `lib/agents-rpc-publisher.ts:40-44`).
    fn agents_activity() -> RpcEvent {
        let frame = serde_json::json!({
            "type": "extension_ui_request",
            "id": "ui-2",
            "method": "setWidget",
            "widgetKey": "gentle-agents",
            "widgetLines": [serde_json::json!({
                "schema": "gentle-agents.activity/v1",
                "summary": {"running": 1, "queued": 1, "waiting": 0, "finished": 1},
                "tasks": [
                    {
                        "summary": {
                            "id": "h1", "agent": "worker", "label": "one", "prompt": "p",
                            "status": "running", "createdAt": 1764999999000i64,
                            "startedAt": 1765000000000i64, "endedAt": null,
                            "lastStep": "running", "lastActivityAt": 1765000030000i64,
                            "turns": 2, "toolCalls": 5
                        }
                    },
                    {
                        "summary": {
                            "id": "h2", "agent": "verify", "label": "two", "prompt": "p",
                            "status": "done", "createdAt": 1764999900000i64,
                            "startedAt": 1764999940000i64, "endedAt": 1765000062000i64,
                            "lastStep": "completed", "lastActivityAt": 1765000062000i64,
                            "turns": 3, "toolCalls": 9
                        }
                    },
                    {
                        "summary": {
                            "id": "h3", "agent": "explore", "label": "three", "prompt": "p",
                            "status": "queued", "createdAt": 1765000100000i64,
                            "startedAt": null, "endedAt": null,
                            "lastStep": "queued", "lastActivityAt": 1765000100000i64,
                            "turns": 0, "toolCalls": 0
                        }
                    }
                ]
            }).to_string()],
        });
        match decode_line(&frame.to_string()) {
            Decoded::Event(event) => event,
            Decoded::Unknown(raw) => panic!("not an event: {raw}"),
        }
    }

    #[test]
    fn the_agent_cards_carry_the_childrens_own_start_and_end_times() {
        // S10: the child publishes an agent's start and end time in its own
        // activity frame, so no clock of this app is ever drawn for one.
        let (holder, chat) = opened(FIRST, Vec::new());
        holder.fold_input(Input::ChatEvent {
            chat,
            event: agents_activity(),
        });

        let clocks = holder
            .view()
            .panel
            .agents
            .expect("the tab's clocks, for the chat on screen");
        // One per card, in the order the cards are drawn (the helpers merge rule's:
        // running first, then waiting, queued and the finished ones).
        let by_id = |id: &str| {
            clocks
                .iter()
                .find(|clock| clock.id == id)
                .unwrap_or_else(|| panic!("no clock for {id}"))
        };
        assert_eq!(clocks.len(), 3);
        assert_eq!(by_id("h1").started_at, Some(1_765_000_000_000.0));
        assert_eq!(
            by_id("h1").ended_at,
            None,
            "a running agent has not ended, so nothing is invented"
        );
        assert_eq!(by_id("h2").started_at, Some(1_764_999_940_000.0));
        assert_eq!(by_id("h2").ended_at, Some(1_765_000_062_000.0));
        assert_eq!(
            by_id("h3").started_at,
            None,
            "a queued agent has not started: no time is made up for it"
        );
    }

    #[test]
    fn the_agent_clocks_are_the_foreground_chats_own() {
        let (holder, _) = opened(FIRST, Vec::new());
        let second = ChatId::of_session(SECOND);
        holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
        holder.fold_input(Input::ChatOpened {
            chat: second.clone(),
        });

        assert_eq!(
            holder.view().panel.agents,
            Some(Vec::new()),
            "a chat with no agents answered has an empty card list, never the other chat's"
        );
    }

    #[test]
    fn a_chat_whose_child_never_answered_carries_four_absent_tabs() {
        let (holder, _) = opened(FIRST, Vec::new());

        // A chat with no answer carries no tab - and an empty card list, which is
        // the rule `helpers` follows for a chat with no helpers.
        assert_eq!(
            holder.view().panel,
            PanelView {
                agents: Some(Vec::new()),
                ..PanelView::default()
            }
        );
    }

    /// One frame of the child's `voice` slice (voice-dictation T1, S2), quoted
    /// from `lib/desktop-rpc-voice.ts` in the gentle-core fixture.
    fn voice_frame(name: &str) -> Value {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../crates/gentle-core/tests/fixtures/desktop-rpc-voice.json"
        ))
        .expect("the fixture is JSON");
        fixture
            .get(name)
            .unwrap_or_else(|| panic!("the fixture has no {name}"))
            .clone()
    }

    #[test]
    fn the_voice_slice_carries_the_childrens_bytes_the_transcript_and_its_sequence() {
        // The first read answers the install in flight: the child's own bytes.
        let (holder, chat) = opened(FIRST, vec![voice_frame("voice_status_installing")]);
        let installing = holder.view().voice.expect("the status the read carried");
        assert!(!installing.installed);
        assert!(installing.installing);
        let download = installing
            .download
            .expect("the bytes of the install in flight");
        assert_eq!(download.done_bytes, 402_653_184.0);
        assert_eq!(download.total_bytes, 689_800_000.0);
        assert!(!installing.recording);
        assert_eq!(installing.error, None);
        assert_eq!(installing.transcript, None, "a read carries no transcript");
        assert_eq!(installing.partial, None);
        assert_eq!(installing.seq, None, "a read is no event");

        // The live partial and then the transcript arrive in the child's own
        // events, each with its sequence.
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: widget(voice_frame("voice_update_recording")),
        });
        let recording = holder.view().voice.expect("the update's state");
        assert!(recording.recording);
        assert_eq!(recording.partial.as_deref(), Some("hola"));
        assert_eq!(recording.seq, Some(41.0));

        holder.fold_input(Input::ChatEvent {
            chat,
            event: widget(voice_frame("voice_update_transcript")),
        });
        let finished = holder.view().voice.expect("the state after the stop");
        assert!(!finished.recording);
        assert_eq!(
            finished.transcript,
            Some(VoiceTranscriptView {
                text: "dictado largo".to_owned(),
                truncated: true,
            })
        );
        assert_eq!(finished.partial, None);
        assert_eq!(finished.seq, Some(42.0));
    }

    #[test]
    fn a_voice_failure_travels_as_its_code_and_never_as_a_message() {
        let (holder, _) = opened(FIRST, vec![voice_frame("voice_update_error")]);

        assert_eq!(
            holder.view().voice.expect("the update's state").error,
            Some(VoiceErrorView::NoSpeech)
        );
    }

    #[test]
    fn the_voice_slice_is_the_foreground_chats_own() {
        let (holder, first) = opened(FIRST, vec![voice_frame("voice_update_recording")]);
        assert!(holder.view().voice.is_some());

        let second = ChatId::of_session(SECOND);
        holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
        holder.fold_input(Input::ChatOpened {
            chat: second.clone(),
        });
        assert_eq!(
            holder.view().voice,
            None,
            "a chat whose child said nothing about voice has no slice, never the other chat's"
        );

        holder.fold_input(Input::Intent(Intent::OpenChat(first)));
        assert!(
            holder.view().voice.is_some(),
            "a chat keeps its own voice state across a switch"
        );
    }

    #[test]
    fn a_chat_whose_child_answered_nothing_about_voice_has_no_slice() {
        let (holder, _) = opened(FIRST, Vec::new());

        assert_eq!(
            holder.view().voice,
            None,
            "absent is how the composer knows there is no status to draw"
        );
    }
}
