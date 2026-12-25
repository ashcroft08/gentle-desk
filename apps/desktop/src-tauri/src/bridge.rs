//! The bridge that owns the app state (S2 of the migration).
//!
//! [`AppStateHolder`] holds one `gentle_app::AppState` behind a mutex,
//! created at startup and managed by Tauri. Every intent the web sends is
//! folded through the pure reducer in `crates/app`, the same `update_chats`
//! the iced shell folds, and the answer to the web is a [`ViewState`] slice,
//! carried by both the command return and the `state-changed` event.
//!
//! The mapping is explicit: the contract's [`UiIntent`] turns into
//! `gentle_app::Intent` by hand, and the state turns into [`ViewState`] by
//! [`view_state`]. Nothing derives on a `crates/app` type, so the
//! two sides stay independently defined and generator-checked
//! (`tests/contract_bindings.rs`).
//!
//! The holder only answers what the reducer asked for. The per-chat commands
//! are run by `effects` and the command layer; the SHARED commands (a settled
//! turn's `Command::RefreshSessions`) go to the [`CommandSink`] installed by the
//! bridge, which asks the sessions service for that pass. Both kinds run off the
//! window's thread.
//!
//! A fold has exactly one delivery, and which one it is depends on the entry
//! point that took it: [`AppStateHolder::dispatch_commands`] ANSWERS its
//! per-chat commands to its caller (the intent path runs them), and
//! [`AppStateHolder::deliver_chat_commands`] HANDS the ones a child event's fold
//! asked for to the [`ChatCommandSink`] the bridge armed, off the pump's thread.
//! Nothing both answers and delivers, so nothing is run twice.
//!
//! The config snapshot and everything that writes it live in the `config`
//! module below: one atomic edit, one version per snapshot, one writer.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::{ChatId, Command, SessionItem};
use gentle_core::i18n::Language;
use gentle_core::rpc::panel::CancelJobOutcome;
use gentle_core::rpc::voice::VoiceMethod;
use gentle_runtime::app_config::{self, folder_key};
use gentle_runtime::clock::now_ms;

use crate::config::{ConfigSnapshot, ConfigWriter};
use crate::contract::{
    AuthView, BranchView, ChatProfileView, PanelJobView, SessionsWindow, UiIntent, UpdatesView,
    UsageView, ViewState,
};
use crate::images::Images;
use crate::pending::PendingFolders;
use crate::sessions::cache::TreeCache;
use crate::sessions::revision;
use crate::sessions::tree::Tree;
use crate::sessions::window::{self, folder_status};
use crate::state_view::{activity_view, view_state, ShellParts};
use crate::theme::WindowTheme;
use crate::workspace;

mod chat_profile;

pub use chat_profile::ChatWork;
pub use phone::{arm_phone_actions, arm_phone_live};
pub use transcript::{SessionRead, SessionRows, TranscriptPush};
mod config;
mod fatal;
mod font;
mod images;
mod language;
mod layout;
mod notice;
mod notifications;
mod phone;
pub(crate) mod prefs;
mod session_mode;
mod session_notice;
mod settings;
mod shell;
mod theme;
mod thread;
mod transcript;
mod update_run;
mod welcome;
mod whats_new;

/// What runs one shared command the reducer asked for. `Command::RefreshSessions`
/// is the session list's in the app; the sink keeps the holder free of how it is
/// run (a thread, a service, nothing at all before it is installed).
pub type CommandSink = Arc<dyn Fn(Command) + Send + Sync>;

/// What runs the per-chat commands ONE CHILD EVENT'S fold asked for
/// (chat-event-commands, S1-S4). The child-event pump is the only fold that
/// hands them over, because it is the only one whose caller owns no executor.
///
/// It is called ON the folding thread - the pump behind every chat's events -
/// so it must never block and must never write to a child's pipe (S3): the sink
/// the bridge installs starts one `chat-command` worker thread per command,
/// exactly as the intent path does with the commands it is answered.
pub type ChatCommandSink = Arc<dyn Fn(Vec<gentle_app::ChatCommand>) + Send + Sync>;

/// Installed once at startup: what pushes the slice a branch read answered on a
/// worker thread ([`AppStateHolder::arm_branch_push`]). Before it exists the
/// answer is still cached, and the next fold pushes it.
pub type BranchPush = Arc<dyn Fn() + Send + Sync>;

/// Installed once at startup: what runs the explicit extensions check when a
/// chat's child proves it is alive (packages-status T4, S7, T7). It starts its
/// own thread and returns: it is called while a child event is being folded, so it
/// must never block, and nothing runs while no chat has a child (which is the
/// whole reason the trigger is a child's own event and never a launch step).
///
/// The holder decides WHETHER it runs ([`AppStateHolder::note_child_ready`]): the
/// run's attempts last until one check ANSWERED, so the trigger may be called
/// more than once per app run.
pub type PackagesTrigger = Arc<dyn Fn() + Send + Sync>;

/// Installed once at startup: what pushes the slice after one of the phone's own
/// reads answered on its worker thread (phone-access T1b). The switch, a rotation
/// and a re-read all start a read of `tailscale`, and what it found reaches the
/// window this way - the branch chip's pattern, for the same reason: a CLI must
/// never be waited on by a push or by the intent that asked.
pub type PhonePush = Arc<dyn Fn() + Send + Sync>;

/// How many automatic extensions checks one app run may start (packages-status
/// T7). A check is retried while it answers nothing (`Unasked`, `Deadline`), and
/// each try can cost the check's own long bound - twenty seconds - so the run's
/// cost has to stop somewhere: five is enough for a fresh chat whose child is
/// still starting and for a chat or two that decline, and small enough that a
/// shell which never answers is not asked forever.
pub const MAX_PACKAGES_ATTEMPTS: u32 = 5;

/// The automatic extensions check of this app run, as the holder keeps it
/// (packages-status T7): the retry rule is "until one check ANSWERED".
///
/// Consuming the run's one attempt on the ATTEMPT - the 0.9.0 rule - spent it on
/// a check whose answer never came, which is how a fresh chat's decline or a
/// connect that timed out meant the gear's dot never lit for the whole run.
#[derive(Default)]
struct PackagesAttempts {
    /// How many checks this run has started.
    attempts: u32,
    /// Whether one is running right now: never two at once.
    in_flight: bool,
    /// Whether the shell has SPOKEN - one listing read or one refusal of its
    /// own. Both stop the run's retries: asking again would ask the same child
    /// the same question.
    answered: bool,
}

/// The app state the Tauri shell owns. Created at startup, managed by Tauri;
/// nothing else anywhere holds an `AppState`.
#[derive(Default)]
pub struct AppStateHolder {
    app: Mutex<gentle_app::AppState>,
    /// Installed once at startup: before it exists a shared command is simply
    /// dropped, which is what the earlier slices did with all of them.
    commands: Mutex<Option<CommandSink>>,
    /// Installed once at startup: what runs the per-chat commands a CHILD
    /// EVENT's fold asked for. Before it exists such a fold's commands are
    /// dropped, which is what a run with no window does.
    chat_commands: Mutex<Option<ChatCommandSink>>,
    /// Bumped whenever the folded list, its status or the config changes, and
    /// carried by every slice as `ViewState::sessions_revision`. It wraps: the
    /// web side compares two revisions for inequality, so a wrap names no old
    /// list.
    sessions_revision: AtomicU32,
    /// The app config of this run: one snapshot, loaded at startup outside
    /// every lock and replaced as a whole by `config::update_config` or
    /// `config::replace_config`.
    config: Mutex<Arc<ConfigSnapshot>>,
    /// The number of the snapshot `config` holds, bumped under the same lock as
    /// the snapshot itself: the writer keeps the file ordered by it, so a caller
    /// that is descheduled between its edit and its save can never rewrite an
    /// older state.
    config_version: AtomicU64,
    /// Installed once at startup: the one writer of the config file. Before it
    /// exists a config change is kept in memory and nothing is written, which is
    /// what a run with no config path does for its whole life.
    saver: Mutex<Option<ConfigWriter>>,
    /// Installed once at startup: what makes the window's own chrome (the title
    /// bar) follow the chosen theme. Before it exists the theme is still the
    /// user's, and the page is colored by it either way.
    window_theme: Mutex<Option<Arc<dyn WindowTheme>>>,
    /// Set when the launcher was looked for and not found (`bridge::shell`); a
    /// run that never looked has it unset, so it never claims one is missing.
    launcher_missing: std::sync::atomic::AtomicBool,
    /// Where installing gentle-shell stands (`bridge::shell`).
    install: Mutex<crate::contract::InstallView>,
    /// The flattened tree of the last built revision, so a page of rows never
    /// regroups 50 000 sessions again (see [`TreeCache`]).
    tree: TreeCache,
    /// What the last workspace action refused, as `ViewState.workspace_notice`
    /// carries it: a shell-owned line, because no reducer path records one
    /// (`bridge::notice`).
    workspace_notice: Mutex<Option<String>>,
    /// What the last session action refused (a rename), as
    /// `ViewState.sessions_notice` carries it: the same kind of shell-owned line
    /// (`bridge::session_notice`).
    sessions_notice: Mutex<Option<String>>,
    /// The notes of the version this run follows, or the notes the About pane
    /// read on demand, as `ViewState.whats_new` carries them: pushed by the
    /// what's-new step of the run and cleared by the dismiss that stores the
    /// version, or by the dismiss of a read on demand, which stores nothing
    /// (`bridge::whats_new`).
    whats_new: Mutex<Option<whats_new::Notes>>,
    /// The version this run runs as, `None` until the what's-new step names it:
    /// what the dismiss stores, never the manifest's version (S5), and what
    /// every slice carries as `ViewState.app_version` for the Settings
    /// dialog's About section (settings-dialog S5).
    app_version: Mutex<Option<String>>,
    /// The images each chat holds: attached in the composer, read here, taken by
    /// that chat's send and served back as previews (`bridge::images`).
    images: Images,
    /// Each chat's Profile tab view (profiles-editor T2b-2, L11; pwa-parity
    /// S11, T13c): what that chat's own child answered and which profile its
    /// session file binds, keyed by the chat's id. The desktop slice carries
    /// only the foreground chat's entry; the phone projects the named chat's
    /// entry. It is dropped when the chat closes (`bridge::chat_profile`).
    chat_profile: Mutex<std::collections::HashMap<String, ChatProfileView>>,
    /// The session-file seam the Profile tab's binding half is read through
    /// (L9): the run's own reader and the sessions store a chat's path must stay
    /// inside, armed together at startup like the command sink. Until it is
    /// armed no session file is read, so a view says the chat uses the default -
    /// which is what a chat with no file says too.
    session_files: Mutex<Option<chat_profile::SessionFiles>>,
    /// Each chat's profile WORK (profiles-editor T3-mode, L18), one entry per
    /// chat: whether a read of that chat's configuration is in flight, whether a
    /// mode save is (the switch is disabled while it is: the slice carries only
    /// that one), and whether the last save failed. Shell-owned, and dropped with
    /// the chat. The two slots are what the one-in-flight cap is made of
    /// ([`AppStateHolder::dispatch_commands`],
    /// [`AppStateHolder::deliver_chat_commands`]).
    profile_work: Mutex<std::collections::HashMap<String, chat_profile::ProfileWork>>,
    /// Each chat's SESSION permission mode (composer-dock T3b, L7), one entry per
    /// chat that answered: the mode its own child last reported, the refusal of
    /// the last attempt that wrote nothing, and how many writes it answered.
    /// Shell-owned, and dropped with the chat (`bridge::session_mode`).
    session_modes: Mutex<session_mode::SessionModes>,
    /// The folder a chat was opened in before it has a session row (composer-dock
    /// L12): a NEW chat in a workspace lives in the workspace's folder from the
    /// start, so its chip names it until the session row takes over. Shell-owned,
    /// and dropped with the chat.
    folder_hints: Mutex<std::collections::BTreeMap<String, crate::contract::FolderView>>,
    /// The folders waiting for the open that takes them: the SAME Arc the
    /// runtime executor consumes, wired once at startup from the bridge
    /// (`commands.rs`), so the phone's new-chat action can hand the resolved
    /// workspace folder to the child it starts exactly as the desktop's own
    /// workspace intent does.
    folders: Mutex<Arc<PendingFolders>>,
    /// How many times each chat's session mode was forgotten, so a command that
    /// started before a close and answers after a reopen is told apart from one
    /// of the new chat (`bridge::session_mode`).
    session_epochs: Mutex<std::collections::BTreeMap<String, u64>>,
    /// The rows read from each stored chat's session FILE, painted while that
    /// chat's child is still starting and dropped the moment the child's answer
    /// is folded (`bridge::transcript`, chat-open-latency T1). Shell-owned, like
    /// the session mode: the reducer's transcript is the authority and this is
    /// the frame that fills the seconds before it arrives.
    transcripts: Mutex<transcript::Transcripts>,
    /// Installed once at startup: what pushes the answer of a file read that
    /// ran on its own thread ([`AppStateHolder::arm_transcript_push`]).
    transcript_push: Mutex<Option<TranscriptPush>>,
    /// The Account pane's slice (0.1.12, T3): the provider names the shell's
    /// store lists and what its own check said about each.
    auth: Mutex<AuthView>,
    /// The Updates pane's slice (0.1.12, S2, S7): the last check's answer.
    updates: Mutex<UpdatesView>,
    /// The Updates pane's in-app run (gentle-shell-only T3, S3): the active or
    /// last finished command, its output and its stop control (`bridge::update_run`).
    update_run: Mutex<update_run::UpdateRunState>,
    /// The Extensions block the explicit check HELD (packages-status T4, S7): what
    /// `check_packages` made pi answer, kept so the pushed slice
    /// (`ViewState.updates.packages`) and the gear's dot carry it without Settings
    /// being open, and so the dialog's own load shows the checked answer instead
    /// of re-deriving a "not checked yet" from a plain read. `None` until the
    /// first check answers.
    packages: Mutex<Option<crate::contract::PackagesView>>,
    /// Installed once at startup: what starts the run's extensions check when a
    /// chat's child is ready ([`Self::note_child_ready`]).
    packages_trigger: Mutex<Option<PackagesTrigger>>,
    /// The run's automatic extensions check: how many attempts it has started,
    /// whether one is running, and whether the shell has answered (packages-status
    /// T7). Read and written only by [`Self::note_child_ready`] and
    /// [`Self::note_packages_attempt`].
    packages_check: Mutex<PackagesAttempts>,
    /// The Usage pane's slice: the subscription usage the shell's own sources
    /// reported when the pane last asked, and whether that read is running.
    usage: Mutex<UsageView>,
    /// The run's one fatal failure, as `ViewState.fatal` carries it: the
    /// launcher could not be resolved, so no chat can start (`bridge::fatal`).
    fatal: Mutex<Option<String>>,
    /// The phone access service of this run (phone-access S2, T1b): the loopback
    /// server that exists only while the Settings switch is on, the secret prefix
    /// it compares, and what the last read of Tailscale answered. One service per
    /// run, behind an `Arc` because a read travels to a thread of its own
    /// (`bridge::phone`).
    phone: Mutex<Arc<crate::phone::Service>>,
    /// Installed once at startup: what pushes the slice after one of the phone's
    /// reads answered (`bridge::phone`).
    phone_push: Mutex<Option<PhonePush>>,
    /// The phone state folder the hub/agent settings are read and written in
    /// (phone-hub T5b): `None` until the phone service is armed, so an
    /// unconfigured holder reads no disk and carries the default empty slice.
    hub_dir: Mutex<Option<std::path::PathBuf>>,
    /// The transport the AddHubMachine probe uses (phone-hub T5b): production
    /// uses [`crate::phone::ReqwestForwarder`], tests inject a stub through
    /// `set_hub_forwarder`.
    hub_forwarder: Mutex<Option<Arc<dyn crate::phone::HubForwarder>>>,
    /// Typed notices completed by hub worker threads (phone-hub T5b), drained
    /// into the app notice list on the next built view.
    hub_notices: Arc<Mutex<Vec<phone::HubNotice>>>,
    /// The branch each working directory was on, read once per directory off the
    /// window's thread and reused by every push after it (`crate::git`), with
    /// the push a late answer travels on.
    branches: Arc<crate::git::Branches>,
    branch_push: Mutex<Option<BranchPush>>,
    /// The thread's shell-owned slice (thread-navigation T1): the user-message
    /// index of the chat on screen, cached across pushes, and the one open history
    /// window. Read under the same fold the slice is built from, never from a file
    /// (`bridge::thread`).
    thread: Mutex<thread::ThreadState>,
    /// The first message of each new chat the phone asked for (phone-new-chat T2):
    /// the composer's send refuses while a chat is Opening, so the message waits
    /// here, keyed by the chat's id, until a fold ends the Opening phase, and is
    /// then handed to the same `SendPromptTo` reducer path the phone's `send` uses
    /// once, removed before the fold, so no duplicate completion can send it twice.
    /// It follows the chat across a rekey and is dropped if the chat closes.
    phone_new_prompts: Mutex<std::collections::BTreeMap<ChatId, String>>,
    /// The model and thinking level a new chat created from the phone asked for
    /// with its first message (pwa-parity S6): they wait beside that message,
    /// keyed by the chat's id, and are folded with `SelectModelOf` /
    /// `SelectThinkingLevelOf` just before the prompt goes out, once the chat's
    /// child is up. Follows a rekey; dropped when the chat closes.
    phone_new_options: Mutex<std::collections::BTreeMap<ChatId, phone::NewChatOptions>>,
    /// Old chat ids left behind by a rekey (`new-N` -> `session:<path>`), bounded
    /// and oldest-evicted (phone-new-chat S1, L7): the phone may still be streaming
    /// the old id or hold a draft on the old route, so snapshots and actions
    /// resolve it to the chat's current id.
    chat_aliases: Mutex<crate::phone::Aliases>,
}

/// What one fold answers: the slice when one was asked for, whether the fold
/// MOVED any chat's activity mark (stream-perf S1's exception), and its
/// per-chat commands.
struct Folded {
    view: Option<ViewState>,
    mark_moved: bool,
    commands: Vec<gentle_app::ChatCommand>,
    /// The per-chat commands the phone's queued first-message flush produced.
    /// Kept apart from `commands` so [`AppStateHolder::fold_input`] can deliver
    /// them without changing that seed entry point's rule for every other fold.
    phone_commands: Vec<gentle_app::ChatCommand>,
}

/// What one fold builds beside the fold itself (stream-perf S1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slice {
    /// The WHOLE slice: what every push path asks for.
    Whole,
    /// No slice, and the chat activity marks compared before and after the fold:
    /// the coalesced pump of the child events, which must show a mark that moved
    /// at once (`EmitGate::after_mark`).
    Watched,
    /// No slice and no comparison: the pump's rekey fold, which pushes its own
    /// slice right away.
    None,
}

/// What one fold does to the parked attachments of queued prompts
/// (composer-queued-redesign S2): read from the input before the fold consumes it.
enum QueueImages {
    None,
    Park(gentle_app::ChatId),
    Unpark(gentle_app::ChatId, u32),
    Drop(gentle_app::ChatId),
    DropAll,
}

fn queue_image_action(input: &gentle_app::Input, previous: &gentle_app::AppState) -> QueueImages {
    use gentle_app::Intent;
    match input {
        gentle_app::Input::Intent(Intent::SendPrompt(_)) => previous
            .chats
            .foreground()
            .cloned()
            .map(QueueImages::Park)
            .unwrap_or(QueueImages::None),
        gentle_app::Input::Intent(Intent::SendPromptTo { chat, .. }) => {
            QueueImages::Park(chat.clone())
        }
        gentle_app::Input::Intent(Intent::TakeQueuedPrompt { chat, id }) => {
            QueueImages::Unpark(chat.clone(), *id)
        }
        gentle_app::Input::Intent(Intent::Abort) => previous
            .chats
            .foreground()
            .cloned()
            .map(QueueImages::Drop)
            .unwrap_or(QueueImages::None),
        gentle_app::Input::Intent(Intent::AbortChat(chat))
        | gentle_app::Input::Intent(Intent::CloseChat(chat)) => QueueImages::Drop(chat.clone()),
        gentle_app::Input::Intent(Intent::CloseAllChats) => QueueImages::DropAll,
        _ => QueueImages::None,
    }
}

impl AppStateHolder {
    /// A holder for a run whose config file was read at startup, before any
    /// lock existed.
    pub fn with_config(config: ConfigSnapshot) -> Self {
        let language = config.config.language;
        let holder = Self {
            config: Mutex::new(Arc::new(config)),
            ..Self::default()
        };
        // The reducer words its own notices, so it starts the run in the
        // language the config holds: `None` is English (D2).
        lock(&holder.app).language = language;
        // The working cap is the host's, dispatched once here so the reducer
        // never enforces a number of its own: over it a prompt waits, it is
        // never refused.
        holder.fold_input(gentle_app::Input::SetWorkingCap(
            gentle_backend::chat_host::Limits::default().max_working,
        ));
        holder
    }

    /// Installs what runs the shared commands of every later fold. One sink for
    /// the whole holder, so the intent path, the child-event pump and a refresh
    /// pass all reach the same service.
    pub fn arm_commands(&self, sink: CommandSink) {
        *lock(&self.commands) = Some(sink);
    }

    /// Shares the executor's pending-folder table with the holder (the phone's
    /// new-chat action writes it; `RuntimeExecutor` reads it when it starts a
    /// child), so a new chat from the phone starts in its workspace's folder.
    pub fn set_folders(&self, folders: Arc<PendingFolders>) {
        *lock(&self.folders) = folders;
    }

    /// Installs what runs the per-chat commands of a child event's fold. Armed
    /// in the same startup step that arms the pump's push, because the pump is
    /// what folds a child event and hands its commands over
    /// ([`Self::deliver_chat_commands`]).
    pub fn arm_chat_commands(&self, sink: ChatCommandSink) {
        *lock(&self.chat_commands) = Some(sink);
    }

    /// Installs what pushes the slice a branch read answered (design/composer-dock
    /// S2, R3, R4). The read runs on its own thread so no push ever waits for a
    /// `git` process; this is how what it found reaches the window.
    pub fn arm_branch_push(&self, push: BranchPush) {
        *lock(&self.branch_push) = Some(push);
    }

    /// Installs what runs the run's automatic extensions check (packages-status
    /// T4, S7, T7). Armed with the window's emit step: a run with no window would
    /// start a check nothing can show.
    pub fn arm_packages_trigger(&self, trigger: PackagesTrigger) {
        *lock(&self.packages_trigger) = Some(trigger);
    }

    /// A chat's child is ready: a chat's own decoded event arrived, which is the
    /// app's proof that some child is alive and answerable.
    ///
    /// The trigger runs while the run's check has not ANSWERED yet (packages-status
    /// T7): a check that asked nothing (`Unasked`) or timed out did not spend the
    /// run's question, so the next chat's first event may try again - on a chat
    /// whose child is now ready, or on the chat this one's gate could not name.
    /// A check already running blocks a second one, and the attempts of one run
    /// are capped at [`MAX_PACKAGES_ATTEMPTS`]. Nothing here ever runs at launch
    /// and nothing starts a child: this is only reached from an event a child
    /// already sent.
    pub fn note_child_ready(&self) {
        let trigger = lock(&self.packages_trigger).clone();
        let Some(trigger) = trigger else {
            return;
        };
        // The decision is made and the attempt recorded under one lock, which is
        // then released: the trigger is called with NO lock held (it starts a
        // thread, and a test's trigger reports its answer straight back).
        {
            let mut attempts = lock(&self.packages_check);
            if attempts.answered || attempts.in_flight || attempts.attempts >= MAX_PACKAGES_ATTEMPTS
            {
                return;
            }
            attempts.attempts += 1;
            attempts.in_flight = true;
        }
        trigger();
    }

    /// The branch cache, for a caller outside a fold: the tests seed it so an
    /// answer can be asserted without a repository or a process.
    pub fn branches(&self) -> &crate::git::Branches {
        &self.branches
    }

    /// Records the folder the workspace handed a NEW chat (composer-dock L12):
    /// the hint is what its folder chip names until its own session row exists,
    /// and answers `true` when the chat the answered slice names took it.
    ///
    /// The chat is the SLICE's foreground one and no longer a command: since
    /// welcome-screen T4 (R2) a new chat asks for no child when it is allocated,
    /// so the fold that opens it answers no `OpenProcess` to read the chat off,
    /// and the slice it answers is where that chat is named.
    fn note_folder_hint(&self, folder: &str, chat: Option<&str>) -> bool {
        let Some(chat) = chat else {
            return false;
        };
        let name = folder
            .rsplit(['\\', '/'])
            .find(|segment| !segment.is_empty())
            .unwrap_or(folder)
            .to_owned();
        let view = crate::contract::FolderView {
            name,
            path: folder.to_owned(),
        };
        lock(&self.folder_hints).insert(chat.to_owned(), view);
        true
    }

    /// The folder hint the FOREGROUND chat carries, `None` when it has none:
    /// a hint is only a stand-in for the chat's own session row.
    fn folder_hint_for(&self, app: &gentle_app::AppState) -> Option<crate::contract::FolderView> {
        let chat = app.chats.foreground()?;
        lock(&self.folder_hints).get(chat.as_str()).cloned()
    }

    /// The folder hint as the slice's shell part carries it: the chat it belongs
    /// to, and the view. The foreground gate is `view_state`'s.
    fn folder_hint(&self) -> Option<(String, crate::contract::FolderView)> {
        let chat = {
            let app = lock(&self.app);
            app.chats.foreground()?.as_str().to_owned()
        };
        let hint = lock(&self.folder_hints).get(&chat)?.clone();
        Some((chat, hint))
    }

    /// Drops a chat's folder hint with the chat: its session row, or the next
    /// chat, names the folder from now on.
    fn forget_folder_hint(&self, chat: &gentle_app::ChatId) {
        lock(&self.folder_hints).remove(chat.as_str());
    }

    /// Moves what the shell keeps per chat to the id a new chat takes when its
    /// child reports its session file (`Input::ChatRekeyed`, composer-dock L12).
    /// The chat is the SAME chat under its stored id, so what the user is looking
    /// at travels with it instead of disappearing mid-turn:
    ///
    /// - the folder the workspace handed it, so the composer's chip keeps naming
    ///   that folder while the session list catches up with the file;
    /// - the images it holds (`Images::rekey`): the attachment the composer is
    ///   showing, and the thumbnails of the messages it already sent.
    ///
    /// Each move takes the old key with it, so no orphan of a moved slice stays
    /// behind under the id the chat left. The slices that are NOT moved keep the
    /// id their child answered under and are read again when they are needed: the
    /// chat profile view, the session permission mode and the profile work in
    /// flight belong to the child that answered, and a rekey does not make them
    /// another chat's.
    fn rekeyed_slices(&self, from: &str, to: &str) {
        self.rekeyed_folder_hint(from, to);
        self.images.rekey(from, to);
    }

    /// The folder hint of [`AppStateHolder::rekeyed_slices`], moved on its own so
    /// the two stores are never held at once.
    fn rekeyed_folder_hint(&self, from: &str, to: &str) {
        let mut hints = lock(&self.folder_hints);
        if let Some(hint) = hints.remove(from) {
            hints.insert(to.to_owned(), hint);
        }
    }

    /// Asks the branch question again for the foreground chat's folder, and
    /// answers whether the cache really held an answer to drop (composer-dock
    /// L12). The next slice starts the fresh read, which pushes on its own.
    fn refresh_branch(&self) -> bool {
        let folder = {
            let app = lock(&self.app);
            crate::state_view::foreground_folder(&app)
                .or_else(|| self.folder_hint_for(&app))
                .map(|folder| folder.path)
        };
        let Some(folder) = folder else {
            return false;
        };
        self.branches.forget(&folder);
        true
    }

    /// Folds one intent of the contract through the reducer and answers the
    /// slice to push. Also the path the `state-changed` event payload takes.
    /// Folds one intent of the contract through the reducer and answers the
    /// slice to push. Also the path the `state-changed` event payload takes.
    pub fn dispatch(&self, intent: UiIntent) -> ViewState {
        self.dispatch_commands(intent).0
    }

    /// [`Self::dispatch`] with the per-chat commands the fold asked for, for the
    /// caller to run through an executor (`effects`). The web sees the same
    /// slice either way: the commands are the shell's business, not the view's.
    pub fn dispatch_commands(&self, intent: UiIntent) -> (ViewState, Vec<gentle_app::ChatCommand>) {
        // The intents the reducer does not fold, answered first: folding a
        // workspace and choosing the theme are the config's, and a workspace
        // that names no folder starts nothing at all.
        if let Some(view) = self.config_intent(&intent) {
            return (view, Vec::new());
        }
        let state = self.state();
        // The history window (thread-navigation T1, S4) is the shell's and it is
        // FREE: the rows it names are a slice of the session the reducer already
        // holds, so nothing is folded, no read starts and the answer is the slice as
        // it stands. An id the session does not hold selects nothing.
        if let UiIntent::ShowThreadAt {
            chat_id,
            message_id,
        } = &intent
        {
            self.show_thread_at(&state, chat_id, message_id);
            return (self.push_view(), Vec::new());
        }
        if let UiIntent::ShowThreadLatest { chat_id } = &intent {
            self.show_thread_latest(&state, chat_id);
            return (self.push_view(), Vec::new());
        }
        // The Profile tab's read (profiles-editor T2b-2, L11) is the shell's, and
        // it is a per-chat command: ONE chat's own child is where that chat's
        // profiles and its worktree's pin live. The answer is the slice as it
        // stands, and the read pushes what it found when it lands (`bridge::chat_profile`).
        //
        // At most ONE read per chat is in flight (L18): an ask that arrives while
        // one runs is DROPPED here - answered with the slice as it stands and no
        // command - because the tab's own ask is already coalesced and the point
        // of the cap is to leave that chat's child free (the measured storm was
        // 4,570 asks in 25 s and ~4,300 worker threads).
        if let UiIntent::RefreshChatProfile { chat_id } = &intent {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::ReadChatProfile { chat };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Saving one profile's mode (profiles-editor T3-mode, S2, S3) is the
        // same kind of per-chat command: the chat's own child holds the
        // document, the token and the worktree that a write needs. The write
        // runs on a worker thread, so the slice this answers with already says
        // `saving`, which is what disables the switch until the answer lands.
        //
        // One save per chat too (L18): a second SaveChatProfileMode while one is
        // in flight answers the slice as it stands and writes nothing, which is
        // also what the review asked for (R1-002/R3-002).
        if let UiIntent::SaveChatProfileMode {
            chat_id,
            profile,
            mode,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileMode {
                chat,
                profile: profile.clone(),
                mode: crate::intent::mode_of(*mode),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Saving one profile's controlled-engineering switch is the same kind of
        // per-chat command and takes the same one-save slot.
        if let UiIntent::SaveChatProfileControlledEngineering {
            chat_id,
            profile,
            controlled_engineering,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileControlledEngineering {
                chat,
                profile: profile.clone(),
                controlled_engineering: *controlled_engineering,
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Applying a profile (profiles-editor T3b, S4, S8, S9) is the same kind
        // of per-chat command: the chat's own child is the only one that can bind
        // the profile to THIS chat (`session`) or run the channel's global apply
        // (`default`, which may answer its own confirmation first). The command
        // takes the chat's apply slot, so one apply at a time is in flight - the
        // same cap the read and the mode save keep (L18, L29) - and the slice this
        // answers with already says `applying`, which is what disables the buttons.
        if let UiIntent::ApplyChatProfile {
            chat_id,
            profile,
            mode,
            confirmation,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::ApplyChatProfile {
                chat,
                profile: profile.clone(),
                mode: crate::intent::apply_mode_of(*mode),
                confirmation: crate::intent::token_of(confirmation.as_deref()),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Saving ONE fallback chain of the used profile (profiles-editor T5,
        // L30-3) is the same kind of per-chat command and takes the SAME save slot
        // (L18): a chain save and a mode save of one chat can never be in flight
        // together, and a second ask is dropped with the slice as it stands. The
        // chain is the page's own draft, converted to the store's own step shape
        // here: `null` thinking is no effort, never an empty string the owner
        // would refuse.
        if let UiIntent::SaveChatProfileChain {
            chat_id,
            profile,
            agent,
            steps,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileChain {
                chat,
                profile: profile.clone(),
                agent: agent.clone(),
                steps: crate::intent::chain_steps(steps),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Saving ONE agent row of the used profile (profiles-editor T4) is the
        // same kind of per-chat command and takes the SAME save slot (L18): an
        // agent save, a chain save and a mode save of one chat can never be in
        // flight together, and a second ask is dropped with the slice as it
        // stands. The two cells are the row's WHOLE route, so `None` travels as
        // `None` - a cleared member - and never as an empty string the store
        // would refuse. Nothing is applied here (S4).
        if let UiIntent::SaveChatProfileAgent {
            chat_id,
            profile,
            agent,
            model,
            thinking,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileAgent {
                chat,
                profile: profile.clone(),
                agent: agent.clone(),
                model: model.clone(),
                thinking: thinking.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // CREATING one profile (profile-management T1, S1, S4) is the same kind of
        // per-chat command and takes the SAME save slot (L18): a create, an agent
        // save, a chain save and a mode save of one chat can never be in flight
        // together, and a second ask is dropped with the slice as it stands. The
        // name travels exactly as the user typed it: the shell checks it against
        // the store's own rule, so the page needs no copy of that rule to ask. The
        // profile this chat uses travels as a NAME and nothing else (L5(a)): the
        // shell reads that profile's agent keys from the store's own document, so
        // the new profile carries the same agents without a model, and the page
        // never gets to say which agent keys exist. A create stores the definition
        // and applies nothing (S1): no `apply_profile` command is ever built.
        if let UiIntent::SaveChatProfileNew {
            chat_id,
            name,
            source,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileNew {
                chat,
                name: name.clone(),
                source: source.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // ADDING one fallback chain to one profile (profile-management T2, S3,
        // S4) is the same kind of per-chat command and takes the SAME save slot
        // (L18): a new chain, an edit of an existing one, an agent save, a mode
        // save, a create and a pin write of one chat can never be in flight
        // together, and a second ask is dropped with the slice as it stands. The
        // key and the steps travel exactly as the page built them: the shell
        // checks them against the owner's own rules, so the page needs no copy of
        // them. A chain write stores the definition and applies nothing (S8): no
        // `apply_profile` command is ever built from it.
        if let UiIntent::SaveChatProfileNewChain {
            chat_id,
            profile,
            key,
            steps,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileNewChain {
                chat,
                profile: profile.clone(),
                key: key.clone(),
                steps: crate::intent::chain_steps(steps),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // RENAMING one profile (profile-management T3, S5) is the same kind of
        // per-chat command and takes the SAME save slot (L18): a rename, a
        // duplicate, a delete, a create, a chain write, an agent save, a mode save
        // and a pin write of one chat can never be in flight together, and a
        // second ask is dropped with the slice as it stands. Both names travel
        // exactly as the page built them: the shell checks them against the
        // store's own rule, and the runtime puts the `profiles` document first,
        // so no page can reorder the three writes. Nothing is applied here (S8).
        if let UiIntent::RenameChatProfile {
            chat_id,
            profile,
            name,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileRename {
                chat,
                from: profile.clone(),
                to: name.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // DUPLICATING one profile (profile-management T3, S5) is the same kind of
        // per-chat command and takes the SAME save slot: ONE `profiles` write that
        // copies the source's routing object, verbatim, and nothing applied.
        if let UiIntent::DuplicateChatProfile {
            chat_id,
            profile,
            name,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileDuplicate {
                chat,
                source: profile.clone(),
                name: name.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // DELETING one profile (profile-management T3, S5, L11 b) is the same kind
        // of per-chat command and takes the SAME save slot. `default` travels only
        // as a NAME and only when the dialog asked: the runtime decides whether
        // the removed profile IS the default, from the store's own document, so
        // the page can never point the default at something it did not read.
        if let UiIntent::DeleteChatProfile {
            chat_id,
            profile,
            default,
        } = &intent
        {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfileDelete {
                chat,
                profile: profile.clone(),
                default: default.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // Writing ONE pin layer of the chat's worktree (profiles-editor T6, S2,
        // S3) is the same kind of per-chat command and takes the SAME save slot
        // (L18): a pin save, a chain save and a mode save of one chat can never be
        // in flight together, and a second ask is dropped with the slice as it
        // stands. A layer string that names neither `local` nor `repo` is a page
        // bug: no command is built for it at all.
        if let UiIntent::SaveChatProfilePin {
            chat_id,
            source,
            profile,
        } = &intent
        {
            let Some(source) = crate::intent::pin_source_of(source) else {
                return (self.push_view(), Vec::new());
            };
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SetChatProfilePin {
                chat,
                source,
                profile: profile.clone(),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // The session permission mode (composer-dock T3b, L7) is the same kind of
        // per-chat command: the mode belongs to the child of the chat it names,
        // so it is asked of that chat's own child and no other. One read draws no
        // control until it answers, and one write's shown mode changes only on
        // the confirmed answer the run folds back.
        //
        // One session-mode command per chat is in flight at most (the same cap
        // the profile commands keep): a second ask is DROPPED with the slice as
        // it stands rather than queued against that chat's child.
        if let UiIntent::ReadSessionMode { chat_id } = &intent {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SessionMode { chat, change: None };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        // A change of that mode is the same command with the mode in it: the
        // closed choice of the contract maps to the channel's own wire string,
        // and the saved default is never touched because `persist` is never sent
        // (L7).
        if let UiIntent::SetSessionMode { chat_id, mode } = &intent {
            let chat = crate::intent::chat_for(&state, chat_id);
            let command = gentle_app::ChatCommand::SessionMode {
                chat,
                change: Some(crate::intent::session_mode_of(*mode)),
            };
            if !self.begin_chat_command(&command) {
                return (self.push_view(), Vec::new());
            }
            return (self.push_view(), vec![command]);
        }
        match crate::intent::to_intent(&state, &intent) {
            Some(reduced) => {
                let opened = opens_a_chat(&reduced);
                // A NEW chat in a workspace lives in that folder from the start
                // (composer-dock L12): the hint is what its folder chip names
                // until its own session row exists, and what the branch is read
                // from. Recorded only for the chat the fold opens, never one
                // more.
                let hint = match (&intent, &reduced) {
                    (UiIntent::NewChatInWorkspace { path }, gentle_app::Intent::OpenNewChat)
                        if !path.trim().is_empty() =>
                    {
                        Some(path.clone())
                    }
                    _ => None,
                };
                let answer = self.apply(gentle_app::Input::Intent(reduced));
                let hinted = hint.map(|folder| {
                    self.note_folder_hint(&folder, answer.0.foreground_chat.as_deref())
                });
                // Opening a stored chat paints its thread from its session file
                // while its child starts (chat-open-latency T1): the read is
                // claimed here and run on a worker, because this path is
                // synchronous and a file is the last thing it may wait for.
                if opened {
                    self.start_transcript_read();
                }
                // An open also asks the branch question again (composer-dock
                // L12): the answer the cache holds may name a branch the user
                // changed outside this app, and opening the chat is when the
                // user looks.
                let refreshed = opened && self.refresh_branch();
                if hinted == Some(true) || refreshed {
                    // The hint or the fresh read change what the slice draws,
                    // so the slice this intent answers is built AFTER them.
                    (self.push_view(), answer.1)
                } else {
                    answer
                }
            }
            // Every intent has an answer: the reducer's, or the config's above.
            None => (self.push_view(), Vec::new()),
        }
    }

    /// Folds one reducer input through the same path, answering the slice only.
    /// This is the slot the session passes fold through
    /// (`Input::SessionsProgress`) and what the shell's own code seeds state
    /// with, so it runs nothing: the per-chat commands the fold asked for are
    /// dropped here. [`Self::fold_event`] folds the pump's events and pairs with
    /// [`Self::deliver_chat_commands`], which runs them.
    pub fn fold_input(&self, input: gentle_app::Input) -> ViewState {
        let folded = self.apply_fold(input, Slice::Whole);
        // The phone's queued first message is delivered here too: the window's
        // own completion path (`fold_and_push`) folds `ChatOpened` through this
        // seed entry point and drops its ordinary commands, and a queued prompt
        // that waited for that completion must not be lost to that drop. All
        // other commands keep the entry point's documented "runs nothing" rule.
        if !folded.phone_commands.is_empty() {
            self.deliver_chat_commands(folded.phone_commands);
        }
        folded.view.expect("the slice of a fold is asked for here")
    }

    /// Folds ONE CHILD EVENT through the same reducer and answers the slice to
    /// push together with the per-chat commands the fold asked for
    /// (chat-event-commands, S1-S4). The child-event pump is the only caller:
    /// it pushes the slice and then hands the commands to
    /// [`Self::deliver_chat_commands`], which is the order the intent path keeps
    /// (show, then run).
    ///
    /// The delivery of those commands is that one pair's and no other entry
    /// point's: [`Self::fold_input`] runs nothing and [`Self::dispatch_commands`]
    /// answers its commands to its caller, which runs them for the intent path.
    /// One fold therefore has one runner by construction - never both - so no
    /// command can run twice (S4).
    ///
    /// The coalesced pump of S1 folds through [`Self::fold_event_only`] instead:
    /// same fold, same commands, and the slice is built once per window.
    pub fn fold_event(
        &self,
        input: gentle_app::Input,
    ) -> (ViewState, Vec<gentle_app::ChatCommand>) {
        self.apply(input)
    }

    /// Folds one child event and answers ONLY the per-chat commands it asked
    /// for, plus whether the fold MOVED any chat's activity mark: no slice is
    /// built (stream-perf S1).
    ///
    /// The coalesced pump of the child events is the only caller. It builds the
    /// slice at the leading edge of a window and again at the trailing flush
    /// (`EmitGate`), so the folds a window supersedes pay neither the slice's
    /// derivation nor the shell reads that derivation would make - while every
    /// other effect of the fold (the fold itself, the phone's change signal, the
    /// shared commands, the thread window reset) runs exactly as
    /// [`Self::fold_event`] runs it.
    ///
    /// The mark is the one thing compared here because S1 excepts it: the web
    /// side reads "a reply finished" and "the user is needed" off two consecutive
    /// PUSHED slices (`apps/desktop/src/notifications/detect.ts`), so a mark that
    /// lived inside one 16 ms window would hide the transition from the tone and
    /// the toast. The pump shows such a fold at once (`EmitGate::after_mark`).
    pub fn fold_event_only(
        &self,
        input: gentle_app::Input,
    ) -> (Vec<gentle_app::ChatCommand>, bool) {
        let folded = self.apply_fold(input, Slice::Watched);
        let mut commands = folded.commands;
        commands.extend(folded.phone_commands);
        (commands, folded.mark_moved)
    }

    /// Folds one input with NO slice built: the rekey fold the pump takes before
    /// the reply it belongs to (stream-perf S1), which pushes through the same
    /// coalesced window and drops its commands exactly as [`Self::fold_input`]
    /// does.
    pub fn fold_input_only(&self, input: gentle_app::Input) {
        let folded = self.apply_fold(input, Slice::None);
        if !folded.phone_commands.is_empty() {
            self.deliver_chat_commands(folded.phone_commands);
        }
    }

    /// Hands the per-chat commands of one child event's fold to the armed sink,
    /// if any. Called on the folding thread and never under a state lock: the
    /// sink starts a worker per command and returns, so this thread is never the
    /// one waiting on a child's pipe (S3).
    pub fn deliver_chat_commands(&self, commands: Vec<gentle_app::ChatCommand>) {
        // The same one-in-flight cap the intent path keeps (L18): a profile
        // command whose work is already in flight for its chat is DROPPED here
        // too, so a child-event fold cannot queue a second read behind the first
        // and nothing that holds no slot is ever filtered out.
        let commands: Vec<gentle_app::ChatCommand> = commands
            .into_iter()
            .filter(|command| self.begin_chat_command(command))
            .collect();
        if commands.is_empty() {
            return;
        }
        let sink = lock(&self.chat_commands).clone();
        if let Some(sink) = sink {
            sink(commands);
        }
    }

    /// Folds several inputs in order, answering the slice after the last one.
    pub fn fold_inputs(&self, inputs: impl IntoIterator<Item = gentle_app::Input>) -> ViewState {
        let mut view = self.view();
        for input in inputs {
            view = self.fold_input(input);
        }
        view
    }

    /// The slice the web side holds right now, without folding anything: the
    /// answer of `get_view_state`, the first read a sidebar makes. Reading never
    /// emits, so a webview that missed the pushes still gets the whole slice.
    ///
    /// This is a FRESH read: it always carries the user index (stream-perf S3),
    /// so a webview that just reloaded receives it even when the last push had
    /// omitted an unchanged one.
    ///
    /// The two shell-owned notice lines are read before the state lock, as the
    /// config notice is, so no path holds the state and a notice at once.
    pub fn view(&self) -> ViewState {
        self.build_view(false)
    }

    /// The slice one state push carries: the same slice as [`Self::view`] except
    /// the user index is included only when its chat or revision differs from the
    /// last index a push sent (stream-perf S3). Every `state-changed` push and
    /// every command answer that is pushed uses this; [`Self::view`] stays the
    /// fresh read for `get_view_state`.
    pub fn push_view(&self) -> ViewState {
        self.build_view(true)
    }

    fn build_view(&self, push: bool) -> ViewState {
        self.drain_hub_notices();
        let state = self.state();
        let shell = self.shell_parts();
        // The thread's own parts are derived from the state this push carries, so
        // they are read after it and never instead of it: the cache's lock is taken
        // with no state lock held here, and under it only where the slice is built
        // from the state (`AppStateHolder::apply`).
        let mut held = lock(&self.thread);
        let parts = thread::parts(&mut held, &state, push);
        view_state(&state, self.sessions_revision(), shell, parts)
    }

    /// Drains the typed notices hub worker threads completed (phone-hub T5b)
    /// into the app's own notice list, before the slice is copied, so the very
    /// next view carries them.
    fn drain_hub_notices(&self) {
        let notices = {
            let mut queued = lock(&self.hub_notices);
            if queued.is_empty() {
                return;
            }
            std::mem::take(&mut *queued)
        };
        let mut app = lock(&self.app);
        for notice in notices {
            app.push_shell_notice(notice.level, notice.text);
        }
    }

    /// The activity the reducer holds for the chat stored at `session` (S4): the
    /// chat of a session file it has never heard of is idle. Read by the rename
    /// command, which must not append to a file whose child is mid-turn
    /// (`chat_rename`).
    pub fn session_activity(&self, session: &str) -> gentle_app::ChatActivity {
        lock(&self.app).activity_of_session(session)
    }

    /// The session list as the state holds it right now. Read by the delete
    /// command (`chat_delete`): deciding whether the folder of the deleted chat
    /// was the last chat of a workspace the config does not name needs the whole
    /// list (T4).
    pub fn listed_sessions(&self) -> Vec<SessionItem> {
        self.sessions_snapshot()
    }

    /// The session file of the chat the app holds as the foreground one: the
    /// current workspace is the one that file lives in (T4, D3(a)). `None` for
    /// no foreground chat, and for a chat that has no session file yet.
    pub fn foreground_session(&self) -> Option<String> {
        lock(&self.app)
            .chats
            .foreground()
            .and_then(|chat| chat.session_path().map(str::to_owned))
    }

    /// The chat a job cancel targets: an explicit id only when the app holds it,
    /// and the chat on screen when none is named. `None` for no such chat, so a
    /// command naming an unknown chat asks no child.
    pub(crate) fn cancel_target(&self, named: Option<&str>) -> Option<ChatId> {
        let app = lock(&self.app);
        match named {
            Some(text) => app
                .chats
                .ids()
                .into_iter()
                .find(|chat| chat.as_str() == text)
                .cloned(),
            None => app.chats.foreground().cloned(),
        }
    }

    /// The branch the foreground chat's folder is on (design/composer-dock S2,
    /// R3, R4), from the cache the one read left.
    ///
    /// It never runs `git` on the caller's thread: a directory nobody has read
    /// yet claims its one read here and a worker thread runs it, so this answers
    /// `None` for exactly one push and the read's answer arrives on its own
    /// ([`Self::arm_branch_push`]).
    fn branch_view(&self) -> Option<BranchView> {
        let cwd = {
            // The directory comes from the same session row the folder chip
            // reads - or, for a chat opened before its session existed, from
            // the workspace folder hint (composer-dock L12) - under one short
            // lock: the read itself happens with none.
            let app = lock(&self.app);
            crate::state_view::foreground_folder(&app)
                .or_else(|| self.folder_hint_for(&app))
                .map(|folder| folder.path)
        }?;
        match self.branches.lookup(&cwd) {
            crate::git::Lookup::Read(branch) => branch,
            crate::git::Lookup::Waiting => None,
            crate::git::Lookup::Missing => {
                self.start_branch_read(cwd);
                None
            }
        }
    }

    /// Starts the ONE read of a working directory's branch, off this thread and
    /// with no lock held: a `git` process is the last thing a push should wait
    /// for. What it answers is cached and pushed.
    fn start_branch_read(&self, cwd: String) {
        let branches = Arc::clone(&self.branches);
        let push = lock(&self.branch_push).clone();
        std::thread::spawn(move || {
            let branch = crate::git::read(std::path::Path::new(&cwd));
            branches.record(&cwd, branch);
            if let Some(push) = push {
                push();
            }
        });
    }

    /// The label the sidebar draws for the workspace `key` names, when the tree
    /// of the current revision carries it: the delete's notice names the
    /// workspace that vanished, and the naming rule is the tree's (T4).
    pub fn workspace_label(&self, key: &str) -> Option<String> {
        self.tree()
            .header_of(key)
            .map(|header| header.label.clone())
    }

    /// One window of the flattened workspace tree as the state holds it NOW:
    /// the rows `[offset, offset + length)` of the tree, and how many rows the
    /// tree has in total. The tree is built once per revision, from snapshots
    /// taken off the lock, so a fold on the pump's thread never waits for a
    /// page.
    pub fn sessions_window(&self, offset: u32, length: u32) -> SessionsWindow {
        let language = self.language();
        window::window(&self.tree(), offset, length, now_ms(), language, &|path| {
            folder_status(path, language)
        })
    }

    /// Whether the workspace tree already holds `path` as a workspace, because a
    /// session lives there: a folder that only the history names has no state in
    /// the config to remember yet (the W1 limit).
    pub fn knows_workspace(&self, path: &str) -> bool {
        self.tree().knows(&folder_key(path))
    }

    /// Every workspace path the tree lists right now: the folders the config
    /// holds plus the ones the session history derives, in the tree's own order.
    /// The collapse-all control folds all of them in one config edit.
    pub(crate) fn workspace_paths(&self) -> Vec<String> {
        self.tree()
            .workspaces()
            .workspaces
            .iter()
            .map(|workspace| workspace.path.clone())
            .collect()
    }

    /// The revision of the session list this holder has reached.
    pub fn sessions_revision(&self) -> u32 {
        self.sessions_revision.load(Ordering::Relaxed)
    }

    fn apply(&self, input: gentle_app::Input) -> (ViewState, Vec<gentle_app::ChatCommand>) {
        let folded = self.apply_fold(input, Slice::Whole);
        let mut commands = folded.commands;
        commands.extend(folded.phone_commands);
        (
            folded.view.expect("the slice of a fold is asked for here"),
            commands,
        )
    }

    /// One fold, with the slice it answers OPTIONAL: every push path asks for it
    /// (`apply`), and the coalesced pump of S1 does not, because the folds a
    /// window supersedes are shown by the window's one trailing slice
    /// (`fold_event_only`). The fold itself is the same in both cases.
    fn apply_fold(&self, input: gentle_app::Input, slice: Slice) -> Folded {
        // A chat the user CLOSED leaves the open set, and it takes the rows read
        // from its session file with it, together with the incarnation those rows
        // were read for (chat-open-latency T1, S4): the same id coming back is a
        // NEW chat, so a read of the old one may never be installed on it
        // (R3-001 of `chat-transcript.md`). It is acted on after the fold, not
        // before it, because a close the reducer REFUSES - a chat mid-turn - keeps
        // the chat open and keeps its rows.
        //
        // One close and a BULK close answer the same way (close-chats T1, S2): the
        // idle chats a bulk close takes off the open set are as gone as one the row
        // menu closed, so they forget their rows too. The ids are the ones open
        // BEFORE the fold, and the `is_open` test below is what says which of them
        // the fold really closed - the working ones it skips are still open, so
        // they keep exactly what they drew.
        // Which panel refresh this fold asks for (status-panel S8), classified
        // before the fold takes the input.
        let requested = panel_refresh(&input);
        // Web Push T4: the moment role of this input's child event (if any),
        // read before the reducer consumes `input`.
        let push_event = match &input {
            gentle_app::Input::ChatEvent { chat, event }
            | gentle_app::Input::ChatEventAt { chat, event, .. } => {
                crate::phone::event_signal(event).map(|signal| (chat.clone(), signal))
            }
            _ => None,
        };
        // The rekey pair is read before the fold consumes the input so a queued
        // phone first message follows the new chat to its stored id.
        let rekey = match &input {
            gentle_app::Input::ChatRekeyed { from, to } => Some((from.clone(), to.clone())),
            _ => None,
        };
        let closing = match &input {
            gentle_app::Input::Intent(gentle_app::Intent::CloseChat(chat)) => vec![chat.clone()],
            gentle_app::Input::Intent(gentle_app::Intent::CloseAllChats) => {
                lock(&self.app).chats.ids().into_iter().cloned().collect()
            }
            _ => Vec::new(),
        };
        // A chat that closes takes the Profile tab's view with it (profiles-editor
        // T2b-2, L11-4): the view is that chat's, and a read still in flight for
        // it may not leave a stale one behind for the next frame to draw. Done
        // before the slice is taken, so the push that reports the close carries
        // no view of it.
        if let gentle_app::Input::ChatClosed { chat, .. } = &input {
            self.forget_chat_profile(chat);
            // The session mode is that chat's own reading of its own child, and
            // it may not outlive it either (composer-dock T3b, L7).
            self.forget_session_mode(chat);
            // Nor does the folder the workspace handed it before its session
            // existed (composer-dock L12).
            self.forget_folder_hint(chat);
            // A closed chat's waiting prompts drop with it, and so do the
            // attachments parked with them (composer-queued-redesign S2).
            self.images.drop_queued(chat.as_str());
        }
        // A fresh chat that just became the stored chat of its session file is
        // the SAME chat under a new id (composer-dock L12): what the shell keeps
        // for it travels with it. Only when the move will really happen - the
        // reducer refuses a stored id that already names a chat, and a slice
        // moved onto another chat's id would be that chat's from then on.
        if let gentle_app::Input::ChatRekeyed { from, to } = &input {
            // The reducer's own two conditions, read before it moves anything: a
            // chat it does not hold cannot move, and a stored id that already
            // names a chat is refused.
            let moves = {
                let app = lock(&self.app);
                app.chats.state(from).is_some() && app.chats.state(to).is_none()
            };
            if moves {
                self.rekeyed_slices(from.as_str(), to.as_str());
            }
        }
        // One lock for the fold and the slice it answers: a revision read here
        // describes exactly the state it is pushed with. Everything the shell
        // owns is read before it, so no path ever holds the state and another
        // lock at once. The shared commands run after the lock is released,
        // because a refresh pass folds back into this same holder.
        //
        // The shell's own parts are read ONLY when the slice is wanted: a fold
        // whose slice a window supersedes (S1) reads none of them, and the fold
        // still speaks the language the config holds.
        let shell = (slice == Slice::Whole).then(|| self.shell_parts());
        let language = match &shell {
            Some(shell) => shell.language,
            None => self.language_value(),
        };
        let (
            view,
            mark_moved,
            chat_commands,
            phone_commands,
            commands,
            moved,
            refetched,
            push_signals,
        ) = {
            let mut app = lock(&self.app);
            speak(&mut app, language);
            let previous = app.clone();
            let full = revision::folds_the_list(&input);
            let queue_images = queue_image_action(&input, &previous);
            let (mut state, effects) = gentle_app::update_chats(previous.clone(), input);
            self.apply_queue_images(queue_images, &previous, &state);
            // A rekey that really moved the chat is remembered for the phone's old
            // topic and old-route actions (phone-new-chat S1, L7).
            if let Some((from, to)) = &rekey {
                if state.chats.state(to).is_some() && state.chats.state(from).is_none() {
                    lock(&self.chat_aliases).record(from.as_str(), to.as_str());
                }
            }
            // A queued phone first message whose chat just left Opening goes out
            // through the reducer's own send rule before the slice is taken, so
            // the pushed slice already carries the user message.
            let phone_commands = self.flush_new_chat_prompts(&mut state, rekey);
            if revision::list_moved(&previous, &state, full) {
                self.sessions_revision.fetch_add(1, Ordering::Relaxed);
            }
            // A foreground chat that changed ends the history window the reader had
            // open (S6: a chat change starts at the bottom). It is read from the
            // fold's own two truths - before and after - and acted on once the state
            // lock is released.
            let moved = previous.chats.foreground() != state.chats.foreground();
            // A settled turn is only news for the chat ON SCREEN: a background
            // chat's panel is not drawn, so asking its child would be a write
            // nobody reads.
            // Only a chat the state still holds has a child to ask: the 20 s
            // opening net can fire after the chat was rekeyed to its session id,
            // and the old fresh id names no process anywhere (no-process toast).
            let refetched = match &requested {
                Some((chat, PanelRefresh::Switched)) if state.chats.state(chat).is_some() => {
                    panel_commands(chat, PanelRefresh::Switched)
                }
                Some((chat, PanelRefresh::Settled)) if state.chats.foreground() == Some(chat) => {
                    panel_commands(chat, PanelRefresh::Settled)
                }
                _ => Vec::new(),
            };
            // Whether the fold MOVED any chat's activity mark (S1's exception):
            // read before and after the fold from the two states the fold
            // already holds, and only when the coalesced pump asks.
            let mark_moved =
                slice == Slice::Watched && activity_view(&previous) != activity_view(&state);
            // Web Push T4: detect the S2 moments from the same before/after
            // pair, still under the state lock; the notifier runs after it is
            // released and only spawns the network worker.
            let push_signals = phone::fold_push_moments(&previous, &state, push_event.as_ref());
            *app = state;
            let view = shell.map(|shell| {
                let mut held = lock(&self.thread);
                let parts = thread::parts(&mut held, &app, true);
                view_state(&app, self.sessions_revision(), shell, parts)
            });
            (
                view,
                mark_moved,
                effects.chat_commands,
                phone_commands,
                effects.commands,
                moved,
                refetched,
                push_signals,
            )
        };
        if moved {
            self.forget_thread_window();
        }
        // The phone's one change signal (phone-access S4, T2): every push of this
        // bridge is exactly one fold, so this is the cheap "something changed" the
        // phone's own thread reads - a counter and a wake-up, with no snapshot
        // built here and no lock of the app state held (the fold's own lock is
        // released above).
        self.phone().live_hub().signal();
        self.phone().notify_fold(push_signals);
        // The panel's refresh rides the same per-chat command path every other
        // read of one chat's child rides: the caller runs it off this thread.
        let mut chat_commands = chat_commands;
        chat_commands.extend(refetched);
        self.run_shared(commands);
        for chat in &closing {
            if !self.is_open(chat) {
                self.forget_transcript(chat);
            }
        }
        Folded {
            view,
            mark_moved,
            commands: chat_commands,
            phone_commands,
        }
    }

    /// Keeps the shell's parked queued attachments aligned with the reducer's
    /// queue (composer-queued-redesign S2): park a just-queued prompt's pending
    /// attachments under its id, give a taken prompt's attachments back to the
    /// composer, or drop a cancelled chat's parked groups.
    fn apply_queue_images(
        &self,
        action: QueueImages,
        before: &gentle_app::AppState,
        after: &gentle_app::AppState,
    ) {
        match action {
            QueueImages::Park(chat) => {
                let known: Vec<u32> = before
                    .chats
                    .queued_prompts(&chat)
                    .into_iter()
                    .map(|(id, _)| id)
                    .collect();
                if let Some((id, _)) = after.chats.queued_prompts(&chat).into_iter().last() {
                    if !known.contains(&id) {
                        self.images.park(chat.as_str(), id);
                    }
                }
            }
            QueueImages::Unpark(chat, id) => {
                self.images.unpark(chat.as_str(), id);
            }
            QueueImages::Drop(chat) => self.images.drop_queued(chat.as_str()),
            QueueImages::DropAll => self.images.drop_all_queued(),
            QueueImages::None => {}
        }
    }

    /// Binds the images a prompt send carries to the last USER message of that
    /// chat, so a prompt queued while a previous turn was running binds them to
    /// its own already-appended row instead of the reply that ended the turn
    /// (S4). A prompt with nothing to bind changes nothing.
    pub(crate) fn note_images_sent_for_prompt(
        &self,
        chat: &ChatId,
        attachments: &[crate::images::Attachment],
    ) {
        if attachments.is_empty() {
            return;
        }
        let message = {
            let app = lock(&self.app);
            app.chats.state(chat).and_then(|thread| {
                thread
                    .text_items()
                    .rev()
                    .find(|message| message.role == gentle_core::chat::ChatRole::User)
                    .map(|message| message.id.clone())
            })
        };
        if let Some(message) = message {
            self.images.bind(chat.as_str(), &message, attachments);
        }
    }

    /// Everything the slice carries beside the state: the lines and slices the
    /// shell owns, read together and before any state lock.
    fn shell_parts(&self) -> ShellParts<'_> {
        ShellParts {
            config_notice: self.config_notice(),
            workspace_notice: self.workspace_notice(),
            sessions_notice: self.sessions_notice(),
            whats_new: self.whats_new(),
            app_version: self.app_version(),
            fatal: self.fatal(),
            theme: self.theme_value(),
            font: self.font_value(),
            font_size: self.font_size_value(),
            panel_widths: self.panel_widths_value(),
            language: self.language_value(),
            notifications: self.notifications_value(),
            terminal_prefs: self.terminal_prefs_value(),
            editor_prefs: self.editor_prefs_value(),
            phone: self.phone_view(),
            shell: self.shell_view(),
            chat_profile: self.chat_profile(),
            session_mode: self.session_mode(),
            transcript: self.provisional_transcript(),
            branch: self.branch_view(),
            folder_hint: self.folder_hint(),
            auth: self.auth(),
            updates: self.updates(),
            update_run: self.update_run_view(),
            usage: self.usage(),
            images: &self.images,
            welcome: self.welcome_view(),
        }
    }

    /// View A's data (welcome-screen T1, S1, S3, R3, R4): the last workspace, its
    /// recent chats and the other configured workspaces, read from the config and
    /// the tree of the revision the holder is at.
    ///
    /// No pass over the session list runs here: the grouping is the one the tree
    /// already cached for this revision (welcome-screen T1), so a push pays the
    /// workspaces of the config and three chat rows, never 50 000 sessions. The
    /// one thing it asks the disk is whether the last workspace's folder is still
    /// there - the same probe a served page runs for its headers, asked for ONE
    /// folder - and it asks it with no lock held: the config, the tree and the
    /// language are snapshots read before it.
    fn welcome_view(&self) -> crate::contract::WelcomeView {
        let config = self.config_snapshot();
        let tree = self.tree();
        let language = config.config.language.unwrap_or(Language::En);
        welcome::welcome(
            &config.config,
            tree.workspaces(),
            tree.sessions(),
            &|path| folder_status(path, language),
        )
    }

    /// Runs the shared commands of one fold through the sink, if any.
    fn run_shared(&self, commands: Vec<Command>) {
        let sink = lock(&self.commands).clone();
        for command in commands {
            if let Some(sink) = sink.as_ref() {
                sink(command);
            }
        }
    }

    /// The intents the reducer has no answer for, answered here: folding a
    /// workspace's chats away is the config's (D8), choosing the theme is the
    /// config's (the v1 Appearance setting), choosing the font family and the base
    /// text size are the config's too (typography S4), choosing the language is
    /// the config's (0.2.0, S4), choosing the notifications mode is the config's
    /// (notifications S4), the version the user skipped is the config's (0.8.0
    /// settings-polish S1), and a workspace that names no folder starts nothing.
    /// Answers the slice to push, `None` for the reducer's intents.
    fn config_intent(&self, intent: &UiIntent) -> Option<ViewState> {
        match intent {
            UiIntent::SetWorkspaceCollapsed { path, collapsed } => {
                Some(workspace::collapse(self, path, *collapsed))
            }
            UiIntent::CollapseAllWorkspaces => Some(workspace::collapse_all(self)),
            UiIntent::SetTheme { theme } => Some(self.set_theme(*theme)),
            UiIntent::SetFont { font, font_size } => Some(self.set_font(*font, *font_size)),
            UiIntent::SetPanelWidths {
                sidebar,
                status,
                thread,
                terminal,
            } => Some(self.set_panel_widths(*sidebar, *status, *thread, *terminal)),
            UiIntent::SetLanguage { language } => Some(self.set_language(*language)),
            UiIntent::SetNotifications { mode } => Some(self.set_notifications(*mode)),
            UiIntent::SetTerminalPrefs { prefs } => Some(self.set_terminal_prefs(*prefs)),
            UiIntent::ResetTerminalPrefs => Some(self.reset_terminal_prefs()),
            UiIntent::SetEditorPrefs { prefs } => Some(self.set_editor_prefs(*prefs)),
            UiIntent::ResetEditorPrefs => Some(self.reset_editor_prefs()),
            UiIntent::SkipUpdate { version } => Some(self.skip_update(version)),
            UiIntent::UnskipUpdate => Some(self.unskip_update()),
            // The phone section (phone-access T1b): the switch is a config field
            // whose edit also starts or stops the server, and the two actions
            // re-read the machine or rotate the secret. None of them folds
            // through the reducer, which knows nothing about a port.
            UiIntent::SetPhoneAccess { on } => Some(self.set_phone_access(*on)),
            UiIntent::RotatePhonePrefix => Some(self.rotate_phone_prefix()),
            UiIntent::RecheckPhoneAccess => Some(self.recheck_phone_access()),
            UiIntent::SetPhonePush { on } => Some(self.set_phone_push(*on)),
            UiIntent::RemovePhonePushDevice { label, created_at } => {
                Some(self.remove_phone_push_device(label, *created_at))
            }
            UiIntent::TestPhonePush => Some(self.test_phone_push()),
            UiIntent::GenerateHubAgentToken => Some(self.generate_hub_agent_token()),
            UiIntent::ClearHubAgentToken => Some(self.clear_hub_agent_token()),
            UiIntent::AddHubMachine {
                name,
                base_url,
                token,
            } => Some(self.add_hub_machine(name, base_url, token)),
            UiIntent::RemoveHubMachine { id } => Some(self.remove_hub_machine(id)),
            UiIntent::SaveHubClient { events_url } => Some(self.save_hub_client(events_url)),
            UiIntent::ClearHubClient => Some(self.clear_hub_client()),
            UiIntent::NewChatInWorkspace { path } if path.trim().is_empty() => {
                Some(self.push_view())
            }
            _ => None,
        }
    }

    /// The theme this run holds, taken off the config lock before any state
    /// lock is taken, as the config notice is.
    fn theme_value(&self) -> app_config::Theme {
        self.config_snapshot().config.theme
    }

    /// The font family this run draws in, taken off the config lock before any
    /// state lock is taken, as the theme is: the mapping to the contract's own
    /// spelling is `bridge::font`'s.
    fn font_value(&self) -> crate::contract::FontView {
        font::view_font(self.config_snapshot().config.font)
    }

    /// The base text size this run draws in, the same way.
    fn font_size_value(&self) -> crate::contract::FontSizeView {
        font::view_font_size(self.config_snapshot().config.font_size)
    }

    /// The resizable panel widths this run holds, taken off the config lock
    /// before any state lock is taken, as the typography is.
    fn panel_widths_value(&self) -> crate::contract::PanelWidthsView {
        layout::view_panel_widths(self.config_snapshot().config.panel_widths)
    }

    /// The language this run holds, taken off the config lock before any state
    /// lock is taken, as the theme is. `None` while no preference is stored: this
    /// never detects the system language, and it never writes one, so a load
    /// leaves the file exactly as it found it.
    fn language_value(&self) -> Option<Language> {
        self.config_snapshot().config.language
    }

    /// When this run notifies the user, taken off the config lock before any
    /// state lock is taken, as the theme is. The default while no choice is
    /// stored, which is what the config's own lenient read answers.
    fn notifications_value(&self) -> app_config::Notifications {
        self.config_snapshot().config.notifications
    }

    /// The flattened tree of the revision the state is at: built once per
    /// revision, from snapshots read off every lock.
    fn tree(&self) -> Arc<Tree> {
        let revision = self.sessions_revision();
        self.tree.get_or_build(revision, || {
            let config = self.config_snapshot();
            let sessions = self.sessions_snapshot();
            Tree::build(revision, &config.config, &sessions)
        })
    }

    /// The images the chats hold, for a caller that reads or changes them
    /// outside a fold (`bridge::images`).
    pub fn images(&self) -> &Images {
        &self.images
    }

    /// The folded state, with the language this run speaks already in it: the
    /// read path (`view`) words the texts it derives the same way a fold does.
    fn state(&self) -> gentle_app::AppState {
        let language = self.language_value();
        let mut state = lock(&self.app).clone();
        speak(&mut state, language);
        state
    }

    /// The language this run speaks, as the shell's own code asks for it: the
    /// stored preference, or English while there is none (D2).
    pub(crate) fn language(&self) -> Language {
        self.language_value().unwrap_or(Language::En)
    }

    /// The session list the tree is built from, taken off the lock.
    fn sessions_snapshot(&self) -> Vec<SessionItem> {
        lock(&self.app).sessions.clone()
    }

    /// The config notice as the view state carries it.
    fn config_notice(&self) -> Option<String> {
        self.config_snapshot().notice.clone()
    }
}

/// Gives `state` the language this run speaks, read off the config.
/// This is the ONE place the reducer learns the language (0.2.0, S3): every
/// notice `crates/app` produces is worded through the field this sets, so
/// nothing there reads a config or a locale. `None` — no stored preference — is
/// English (D2: Rust never detects, the web reports a Spanish system once and
/// the stored choice wins from then on).
fn speak(state: &mut gentle_app::AppState, language: Option<Language>) {
    state.language = language;
}

/// Whether one intent is an OPENING of a chat: the two the web sends that put a
/// chat (and its session file) on screen, which is when the thread's first frame
/// is claimed (`bridge::transcript`). A fresh chat is one of them and has no file
/// yet, so its claim answers nothing.
fn opens_a_chat(intent: &gentle_app::Intent) -> bool {
    matches!(
        intent,
        gentle_app::Intent::OpenChat(_) | gentle_app::Intent::RestartChat(_)
    )
}

/// Which panel refresh one fold asks for (status-panel S5, S7, S8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelRefresh {
    /// The chat came to the foreground: every section, each from its own source.
    Switched,
    /// The chat's turn settled: the sections a turn can move.
    Settled,
}

impl PanelRefresh {
    /// The reads this refresh asks, in the order the tabs read them.
    ///
    /// A snapshot answers the todo list and the feed's jobs section; the changed
    /// files and the review mode have their own methods, because a snapshot's
    /// `changes` and `review` members are other shapes and are deliberately
    /// ignored (`gentle_core::rpc::panel::PanelSnapshot::answer`). `list_jobs` is
    /// never asked here: the snapshot's own jobs section and the child's
    /// `jobs_update` events are the Trabajos tab's sources. A chat that comes to
    /// the front also asks `capabilities` once, which tells the panel whether the
    /// child offers controls it may draw (`cancel_job` for a running job); the
    /// capabilities belong to the child that reported them and do not change
    /// while a turn settles, so `Settled` does not ask again.
    fn methods(self) -> &'static [gentle_core::rpc::panel::PanelMethod] {
        use gentle_core::rpc::panel::PanelMethod::{Capabilities, Changes, Review, Snapshot};
        match self {
            Self::Switched => &[Snapshot, Changes, Review, Capabilities],
            Self::Settled => &[Snapshot, Changes, Review],
        }
    }
}

/// Which panel refresh this fold asks for, and for which chat, decided BEFORE the
/// fold takes the input.
fn panel_refresh(input: &gentle_app::Input) -> Option<(gentle_app::ChatId, PanelRefresh)> {
    match input {
        // Every chat that comes to the foreground is asked, which is the switch
        // and also the first moment its child can answer: pi pushes only the
        // sections that CHANGE, so a chat that already had tasks and changed
        // files would otherwise draw empty tabs.
        gentle_app::Input::ChatOpened { chat } => Some((chat.clone(), PanelRefresh::Switched)),
        // A settled turn moves the working tree and nothing pushes it, so the
        // chat on screen refetches. The moment is the app's own: this is the same
        // event it answers with `get_session_stats`
        // (crates/app/src/chats/apply.rs:72). `agent_end` is a turn ENDING, not a
        // child settling, and asks nothing; whether the chat is on screen is
        // decided after the fold, against the state it produced.
        gentle_app::Input::ChatEvent { chat, event }
        | gentle_app::Input::ChatEventAt { chat, event, .. }
            if matches!(event, gentle_core::rpc::RpcEvent::AgentSettled) =>
        {
            Some((chat.clone(), PanelRefresh::Settled))
        }
        _ => None,
    }
}

/// The one command per source of a refresh of `chat`.
///
/// Each read names its own request id, which is what tells the answers apart in
/// the chat's fold: an answer envelope carries no method. It travels as the
/// channel's ordinary prompt - the very frame every other read of that channel
/// is.
pub(crate) fn panel_commands(
    chat: &gentle_app::ChatId,
    refresh: PanelRefresh,
) -> Vec<gentle_app::ChatCommand> {
    refresh
        .methods()
        .iter()
        .filter_map(|method| method.panel_request().ok())
        .map(|request| gentle_app::ChatCommand::Send {
            chat: chat.clone(),
            rpc: request.command(),
        })
        .collect()
}

/// One voice action the composer's mic asks for (voice-dictation T2, S1, S3).
///
/// The child's `voice` domain answers over the same `/gentle:desktop` channel the
/// status panel's reads use, so an action is ONE ordinary prompt carrying the
/// desk's own request id (`desk-voice-<method>-1`): the child answers it, and the
/// frame that answers reaches the chat's own fold, where `chat::voice` reads the
/// method back out of that id. Nothing here keeps a status or reads one: the
/// state is the fold's, and `ViewState.voice` is where the composer finds it.
///
/// `None` is a click with no chat on screen, which asks nothing at all.
pub fn voice_command(chat: Option<&str>, method: VoiceMethod) -> Option<gentle_app::ChatCommand> {
    let chat = chat.and_then(gentle_app::ChatId::of_text)?;
    let request = method.voice_request().ok()?;
    Some(gentle_app::ChatCommand::Send {
        chat,
        rpc: request.command(),
    })
}

/// Asks the chat on screen for one voice action and answers the slice as it
/// stands.
///
/// The ANSWER is not this call: it arrives as the `setWidget` frame the child
/// writes back, is folded into that chat's voice state, and reaches the composer
/// in the next push. The read is asked when the mic needs it - the first click, an
/// install, a start, a stop, a cancel - and NEVER when a chat opens: a chat nobody
/// dictates to asks its child nothing (`tests/chat_event_commands.rs` pins the
/// list an open produces).
pub fn ask_voice(holder: &AppStateHolder, method: VoiceMethod) -> ViewState {
    let view = holder.view();
    if let Some(command) = voice_command(view.foreground_chat.as_deref(), method) {
        holder.deliver_chat_commands(vec![command]);
    }
    view
}

/// The last review-mode change answer of one chat's panel (the Revisión tab's
/// switch): what the confirmed resend reads its token from.
pub fn review_change(
    holder: &AppStateHolder,
    chat: &gentle_app::ChatId,
) -> Option<gentle_core::rpc::panel::ReviewChangeOutcome> {
    let app = lock(&holder.app);
    app.chats.state(chat)?.panel.review_change.clone()
}

/// Sends one review-mode change to ONE chat's child over the same desktop
/// channel every panel read uses, whichever chat the window is on.
///
/// The desktop's Revisión switch passes its foreground chat and the phone's
/// action passes the chat it named (pwa-parity S9): one rule, so both screens
/// ask the child for the same request and the same request id.
pub(crate) fn send_review_change_to(
    holder: &AppStateHolder,
    chat: &gentle_app::ChatId,
    request: gentle_core::rpc::panel::ReviewChangeRequest,
) {
    if let Ok(request) = request.panel_request() {
        holder.deliver_chat_commands(vec![gentle_app::ChatCommand::Send {
            chat: chat.clone(),
            rpc: request.command(),
        }]);
    }
}

/// Asks the foreground chat's child to change the receipt-driven-development
/// switch (the same desktop channel every panel read uses): the first call
/// answers the confirmation to show a human, and `confirm_review_mode` resends
/// it with the confirmation's token. A click with no foreground chat asks
/// nothing at all.
pub fn send_review_change(
    holder: &AppStateHolder,
    request: gentle_core::rpc::panel::ReviewChangeRequest,
) -> ViewState {
    let view = holder.view();
    if let Some(chat) = view
        .foreground_chat
        .as_deref()
        .and_then(gentle_app::ChatId::of_text)
    {
        send_review_change_to(holder, &chat, request);
    }
    view
}

/// Resends ONE chat's pending review-mode change with the token its child's
/// `confirmation_required` answer carried, held in that chat's panel state and
/// never shown to the page. Without a pending confirmation this asks nothing.
pub(crate) fn send_review_confirmation_to(holder: &AppStateHolder, chat: &gentle_app::ChatId) {
    let Some(gentle_core::rpc::panel::ReviewChangeOutcome::Confirmation {
        enabled,
        scope,
        token,
        ..
    }) = review_change(holder, chat)
    else {
        return;
    };
    send_review_change_to(
        holder,
        chat,
        gentle_core::rpc::panel::ReviewChangeRequest {
            enabled,
            scope,
            token: Some(token),
        },
    );
}

/// The confirmed resend of the foreground chat's last review-mode change: the
/// token is the one the child's `confirmation_required` answer carried, held in
/// the foreground chat's panel state and never shown to the page. Without a
/// pending confirmation this asks nothing.
pub fn send_review_confirmation(holder: &AppStateHolder) -> ViewState {
    let view = holder.view();
    if let Some(chat) = view
        .foreground_chat
        .as_deref()
        .and_then(gentle_app::ChatId::of_text)
    {
        send_review_confirmation_to(holder, &chat);
    }
    view
}

/// What one `cancel_job` attempt turned into for the page: the job's actual
/// post-action projection, or the child's refusal code (`not_found`,
/// `jobs_unavailable`, `invalid_request`, ...), `unsupported` when the child
/// does not advertise the method, or `no_answer` when no child answered.
fn cancelled_job(outcome: CancelJobOutcome) -> Result<PanelJobView, String> {
    match outcome {
        CancelJobOutcome::Cancelled { job } => Ok(crate::state_view::job_view(&job)),
        CancelJobOutcome::Rejected(error) => Err(error.code),
        CancelJobOutcome::Unsupported => Err("unsupported".to_owned()),
        CancelJobOutcome::NoAnswer(_)
        | CancelJobOutcome::InvalidRequest(_)
        | CancelJobOutcome::UnexpectedAnswer(_) => Err("no_answer".to_owned()),
    }
}

/// Cancels one background job over the chat's own desktop client (jobs-controls
/// T3). `chat_id` defaults to the chat on screen; the job id is the one the
/// Trabajos tab carries. The answer is the job's post-action state or a typed
/// refusal code; the child's `jobs_update` event updates the list on its own.
#[tauri::command]
#[specta::specta]
pub async fn cancel_job(
    job_id: String,
    chat_id: Option<String>,
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<PanelJobView, String> {
    bridge.accepting_work()?;
    let Some(chat) = bridge.holder.cancel_target(chat_id.as_deref()) else {
        return Err("no_answer".to_owned());
    };
    let Some(runtime) = bridge.pump.runtime() else {
        return Err("no_answer".to_owned());
    };
    let outcome = tauri::async_runtime::spawn_blocking(move || runtime.cancel_job(&chat, &job_id))
        .await
        .map_err(|error| format!("the job cancel could not run: {error}"))?;
    cancelled_job(outcome)
}

/// Changes the receipt-driven-development switch for one scope (the Revisión
/// tab's control): the child answers a confirmation first and only the
/// confirmed resend writes.
#[tauri::command]
#[specta::specta]
pub fn set_review_mode(
    enabled: bool,
    scope: String,
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<ViewState, String> {
    bridge.accepting_work()?;
    let scope = gentle_core::rpc::panel::ReviewScope::of(&scope)
        .ok_or_else(|| "invalid review scope".to_owned())?;
    Ok(send_review_change(
        &bridge.holder,
        gentle_core::rpc::panel::ReviewChangeRequest {
            enabled,
            scope,
            token: None,
        },
    ))
}

/// Resends the pending review-mode change with the confirmation's token, once a
/// human approved the confirmation the child asked for.
#[tauri::command]
#[specta::specta]
pub fn confirm_review_mode(
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<ViewState, String> {
    bridge.accepting_work()?;
    Ok(send_review_confirmation(&bridge.holder))
}

/// Asks the chat on screen for one voice action (`ask_voice`), refused only by a
/// run that is closing: the page keeps what it drew and the reason is Rust's own.
fn voice_action(
    bridge: &crate::commands::Bridge,
    method: VoiceMethod,
) -> Result<ViewState, String> {
    bridge.accepting_work()?;
    Ok(ask_voice(&bridge.holder, method))
}

/// What the composer's mic needs before its first click (voice-dictation T2,
/// S2): the child's own status, asked once, when the button is used and not
/// before.
///
/// It carries no parameter, and the answer is not this return value: the child's
/// `voice_status` answer is one widget frame that the chat's fold turns into
/// `ViewState.voice`, so the composer draws it from the push that follows.
#[tauri::command]
#[specta::specta]
pub fn voice_status(
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<ViewState, String> {
    voice_action(bridge.inner(), VoiceMethod::Status)
}

/// Starts the opt-in install of the dictation model (voice-dictation T2, S3).
///
/// Accepted is all this says: the progress arrives as the child's own
/// `voice_update` events, drawn from the bytes they carry.
#[tauri::command]
#[specta::specta]
pub fn voice_install(
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<ViewState, String> {
    voice_action(bridge.inner(), VoiceMethod::Install)
}

/// Starts recording (voice-dictation T2, S1, S4). The audio and the model are the
/// child's own worker process; the desk never holds a byte of it.
#[tauri::command]
#[specta::specta]
pub fn voice_start(bridge: tauri::State<'_, crate::commands::Bridge>) -> Result<ViewState, String> {
    voice_action(bridge.inner(), VoiceMethod::Start)
}

/// Ends recording (voice-dictation T2, S5). The transcript does NOT come back
/// here: the child delivers it once in a `voice_update` event, which is what
/// `ViewState.voice` carries to the composer.
#[tauri::command]
#[specta::specta]
pub fn voice_stop(bridge: tauri::State<'_, crate::commands::Bridge>) -> Result<ViewState, String> {
    voice_action(bridge.inner(), VoiceMethod::Stop)
}

/// Discards a recording (voice-dictation T2, S4): the artboard's Cancel, and
/// nothing of the audio ever becomes text.
#[tauri::command]
#[specta::specta]
pub fn voice_cancel(
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<ViewState, String> {
    voice_action(bridge.inner(), VoiceMethod::Cancel)
}

/// A lock that survives a poisoned mutex: nothing here may panic because a
/// thread died holding one.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    //! The status panel's reads (status-panel S5, S7, S8): WHICH sections the
    //! desk asks for, and WHEN.
    //!
    //! Nothing here starts a child: the fold answers the per-chat commands it
    //! would hand a caller, and those are what is asserted.

    use gentle_app::{ChatCommand, ChatId, Input, Intent};
    use gentle_core::rpc::{decode_line, Decoded, RpcEvent};

    use super::*;

    /// The commands one delivery handed the armed sink.
    fn armed(holder: &AppStateHolder) -> Arc<Mutex<Vec<ChatCommand>>> {
        let seen: Arc<Mutex<Vec<ChatCommand>>> = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&seen);
        holder.arm_chat_commands(Arc::new(move |commands| {
            lock(&kept).extend(commands);
        }));
        seen
    }

    const FIRST: &str = "/sessions/first.jsonl";
    const SECOND: &str = "/sessions/second.jsonl";

    /// The panel request a command carries, when it carries one.
    fn panel_request(command: &ChatCommand) -> Option<serde_json::Value> {
        let ChatCommand::Send { rpc, .. } = command else {
            return None;
        };
        let message = rpc.prompt_text()?;
        let body = message.strip_prefix("/gentle:desktop ")?;
        serde_json::from_str(body).ok()
    }

    /// The panel requests of one fold's chat commands, by method.
    fn panel_methods(commands: &[ChatCommand]) -> Vec<String> {
        commands
            .iter()
            .filter_map(panel_request)
            .map(|request| request["method"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    /// The panel requests of one fold's chat commands.
    fn panel_requests(commands: &[ChatCommand]) -> Vec<serde_json::Value> {
        commands.iter().filter_map(panel_request).collect()
    }

    /// One desk-rpc response the child pushes in a `setWidget` frame.
    fn panel_answer(request_id: &str, data: serde_json::Value) -> RpcEvent {
        let payload = serde_json::json!({
            "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
            "requestId": request_id, "ok": true,
            "data": data,
        });
        let raw = serde_json::json!({
            "type": "extension_ui_request", "id": "ui-review", "method": "setWidget",
            "widgetKey": "gentle-desktop-rpc", "widgetLines": [payload.to_string()],
        });
        match decode_line(&raw.to_string()) {
            Decoded::Event(event) => event,
            Decoded::Unknown(raw) => panic!("not an event: {raw}"),
        }
    }

    #[test]
    fn a_default_holder_constructs_with_the_hub_fields_defaulted() {
        let holder = AppStateHolder::default();

        assert!(holder.hub_dir.lock().expect("hub_dir").is_none());
        assert!(holder
            .hub_forwarder
            .lock()
            .expect("hub_forwarder")
            .is_none());
        assert!(holder.hub_notices.lock().expect("hub_notices").is_empty());
    }

    /// A holder with `FIRST` open and confirmed, ready for a turn's events.
    fn opened() -> (AppStateHolder, ChatId) {
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(FIRST);
        holder.fold_event(Input::Intent(Intent::OpenChat(chat.clone())));
        holder.fold_event(Input::ChatOpened { chat: chat.clone() });
        (holder, chat)
    }

    #[test]
    fn a_late_opening_net_for_a_rekeyed_chat_asks_no_panel() {
        let holder = AppStateHolder::default();
        let (view, _) = holder.fold_event(Input::Intent(Intent::OpenNewChat));
        let fresh = ChatId::of_text(view.foreground_chat.as_deref().expect("a fresh chat"))
            .expect("the fresh form");
        let stored = ChatId::of_session(SECOND);
        // The child reported its session file: the chat is the stored one now.
        holder.fold_event(Input::ChatRekeyed {
            from: fresh.clone(),
            to: stored.clone(),
        });

        // The 20 s opening net fires after the rekey, still naming the old id.
        let (_, commands) = holder.fold_event(Input::ChatOpened { chat: fresh });

        assert!(
            panel_methods(&commands).is_empty(),
            "a chat the state no longer holds asked {:?}",
            panel_methods(&commands)
        );
    }

    #[test]
    fn a_chat_that_comes_to_the_foreground_asks_each_section_its_own_source() {
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(FIRST);
        holder.fold_event(Input::Intent(Intent::OpenChat(chat.clone())));

        let (_, commands) = holder.fold_event(Input::ChatOpened { chat: chat.clone() });

        // A snapshot carries the todo list and the feed's jobs; the changed files
        // and the review mode have their own methods, because a snapshot's
        // `changes`/`review` members are other shapes (S5, S7); capabilities
        // tells the panel which controls the child supports (jobs-controls T3).
        assert_eq!(
            panel_methods(&commands),
            [
                "get_snapshot",
                "get_changes",
                "get_review_mode",
                "capabilities"
            ],
            "each tab asks the one source that answers it: {commands:?}"
        );
        let asked = panel_requests(&commands);
        assert_eq!(
            asked[0]["params"],
            serde_json::json!({ "sections": ["todo", "changes", "jobs", "review", "agents"] }),
            "the snapshot ask is the section list the panel projects"
        );
        assert_eq!(
            asked[1]["params"],
            serde_json::json!({}),
            "get_changes takes {{}}"
        );
        assert_eq!(
            asked[2]["params"],
            serde_json::json!({}),
            "get_review_mode takes {{}}"
        );
        assert_eq!(
            asked[3]["params"],
            serde_json::json!({}),
            "capabilities takes {{}}"
        );
        // Each read names its OWN request id, which is what tells the answers
        // apart in the fold: an answer carries no method.
        assert_eq!(asked[0]["requestId"], "desk-panel-get_snapshot-1");
        assert_eq!(asked[1]["requestId"], "desk-panel-get_changes-1");
        assert_eq!(asked[2]["requestId"], "desk-panel-get_review_mode-1");
        assert_eq!(asked[3]["requestId"], "desk-panel-capabilities-1");
        assert!(
            commands.iter().all(|command| matches!(
                command,
                ChatCommand::Send { chat: asked, .. } if *asked == chat
            )),
            "every read goes to the chat on screen, and no other"
        );
    }

    #[test]
    fn a_switch_back_to_an_open_chat_asks_that_chats_own_panel() {
        let holder = AppStateHolder::default();
        let first = ChatId::of_session(FIRST);
        let second = ChatId::of_session(SECOND);
        for chat in [&first, &second] {
            holder.fold_event(Input::Intent(Intent::OpenChat(chat.clone())));
            holder.fold_event(Input::ChatOpened { chat: chat.clone() });
        }

        let (_, commands) = holder.fold_event(Input::ChatOpened {
            chat: first.clone(),
        });

        assert_eq!(panel_methods(&commands).len(), 4);
        assert!(
            commands
                .iter()
                .all(|command| matches!(command, ChatCommand::Send { chat, .. } if *chat == first)),
            "the reads follow the chat on screen: {commands:?}"
        );
    }

    #[test]
    fn opening_a_chat_still_asks_for_its_process_and_nothing_more() {
        // The open path keeps every command it had: the panel reads are the ones
        // `ChatOpened` adds, which is the moment the child is up (S9: nothing
        // else changes).
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(FIRST);

        let (_, commands) = holder.fold_event(Input::Intent(Intent::OpenChat(chat)));

        assert!(
            commands
                .iter()
                .all(|command| panel_request(command).is_none()),
            "no panel read rides a chat open: {commands:?}"
        );
    }

    #[test]
    fn a_settled_foreground_turn_asks_for_the_files_it_may_have_moved() {
        // Cambios changes while the agent works and nothing pushes it, so the
        // settled turn - the same event the app answers with `get_session_stats`
        // (crates/app/src/chats/apply.rs:72) - refetches the foreground chat's
        // changed files and its snapshot.
        let (holder, chat) = opened();

        let (_, commands) = holder.fold_event(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentSettled,
        });

        assert_eq!(
            panel_methods(&commands),
            ["get_snapshot", "get_changes", "get_review_mode"],
            "a settled turn refetches the sections the work can move: {commands:?}"
        );
        assert!(
            commands.iter().all(
                |command| matches!(command, ChatCommand::Send { chat: asked, .. } if *asked == chat)
            ),
            "and only the chat whose turn settled"
        );
    }

    #[test]
    fn a_settled_turn_with_a_clock_asks_the_same_reads() {
        // The pump folds a timed event as `ChatEventAt`, so both shapes ask.
        let (holder, chat) = opened();

        let (_, commands) = holder.fold_event(Input::ChatEventAt {
            chat: chat.clone(),
            event: RpcEvent::AgentSettled,
            now_ms: 1_765_000_000_000,
        });

        assert_eq!(
            panel_methods(&commands),
            ["get_snapshot", "get_changes", "get_review_mode"]
        );
    }

    #[test]
    fn a_background_chats_settled_turn_asks_nothing() {
        // A chat whose turn ends while the user is elsewhere draws no panel, so
        // its settle asks no child for anything.
        let (holder, first) = opened();
        let second = ChatId::of_session(SECOND);
        holder.fold_event(Input::Intent(Intent::OpenChat(second.clone())));

        let (_, commands) = holder.fold_event(Input::ChatEvent {
            chat: first.clone(),
            event: RpcEvent::AgentSettled,
        });

        assert!(
            panel_requests(&commands).is_empty(),
            "a background chat's settle asks nothing: {commands:?}"
        );
    }

    #[test]
    fn a_mic_click_asks_the_chat_on_screen_its_own_voice_method() {
        // One click, one action: the five the composer's mic sends each travel as
        // the channel's ordinary prompt, to the chat on screen, under the desk's
        // own request id - which is what lets the chat's fold tell the answer
        // apart from every other slice's (voice-dictation T2, S2).
        let (holder, chat) = opened();
        let sent = armed(&holder);

        let actions = [
            (VoiceMethod::Status, "voice_status"),
            (VoiceMethod::Install, "voice_install"),
            (VoiceMethod::Start, "voice_start"),
            (VoiceMethod::Stop, "voice_stop"),
            (VoiceMethod::Cancel, "voice_cancel"),
        ];
        for (method, name) in actions {
            let view = ask_voice(&holder, method);

            // The answer is the child's frame and nothing this call returned: the
            // composer keeps what it drew until that push lands.
            assert!(view.voice.is_none(), "{name} carries no status of its own");

            let commands = lock(&sent);
            let last = commands.last().expect("one voice request per click");
            let ChatCommand::Send { chat: to, rpc } = last else {
                panic!("{name} travels as the channel's own prompt: {last:?}");
            };
            assert_eq!(to, &chat, "{name} asks the chat on screen");
            assert!(rpc.prompt_text().is_some(), "{name} is a prompt");
            let request = panel_request(last).expect("{name} carries the channel's envelope");
            assert_eq!(request["method"], name);
            assert_eq!(request["requestId"], format!("desk-voice-{name}-1"));
            assert_eq!(request["params"], serde_json::json!({}));
        }
    }

    #[test]
    fn a_mic_click_with_no_chat_on_screen_asks_nothing_at_all() {
        // The mic lives in a composer, so a chat is always there when it is used; a
        // click that arrives without one (a window that lost its chat between the
        // paint and the click) writes nothing to any child.
        let holder = AppStateHolder::default();
        let sent = armed(&holder);

        let view = ask_voice(&holder, VoiceMethod::Start);

        assert!(view.foreground_chat.is_none());
        assert!(
            lock(&sent).is_empty(),
            "no chat on screen asks nothing: {:?}",
            lock(&sent)
        );
        assert!(voice_command(None, VoiceMethod::Start).is_none());
    }

    #[test]
    fn a_turn_that_only_ends_asks_no_panel_read() {
        // `agent_end` is the turn ending, not the child settling: the app's own
        // context read waits for `agent_settled` too, and so does this.
        let (holder, chat) = opened();

        let (_, commands) = holder.fold_event(Input::ChatEvent {
            chat,
            event: RpcEvent::AgentEnd { will_retry: None },
        });

        assert!(
            panel_requests(&commands).is_empty(),
            "only a settled turn refetches: {commands:?}"
        );
    }

    #[test]
    fn the_desktop_review_switch_keeps_asking_the_foreground_chat_and_resends_its_token() {
        use gentle_core::rpc::panel::{ReviewChangeOutcome, ReviewChangeRequest, ReviewScope};

        let (holder, chat) = opened();
        let sent = armed(&holder);

        let view = send_review_change(
            &holder,
            ReviewChangeRequest {
                enabled: true,
                scope: ReviewScope::Clone,
                token: None,
            },
        );
        assert_eq!(view.foreground_chat.as_deref(), Some(chat.as_str()));
        let commands = lock(&sent).clone();
        assert_eq!(commands.len(), 1, "{commands:?}");
        let request = panel_request(&commands[0]).expect("the review ask is a desk request");
        assert_eq!(request["method"], "set_review_mode");
        assert_eq!(request["requestId"], "desk-review-set-1");
        assert_eq!(
            request["params"],
            serde_json::json!({"enabled": true, "scope": "clone"})
        );
        assert!(matches!(
            &commands[0],
            ChatCommand::Send { chat: asked, .. } if *asked == chat
        ));

        // The child's confirmation answer lands in the foreground chat's panel.
        let answer = panel_answer(
            "desk-review-set-1",
            serde_json::json!({
                "status": "confirmation_required",
                "enabled": true,
                "scope": "clone",
                "confirmation": {
                    "title": "Turn on review?",
                    "message": "Writes it.",
                    "token": "tok-1"
                }
            }),
        );
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: answer,
        });
        assert!(matches!(
            review_change(&holder, &chat),
            Some(ReviewChangeOutcome::Confirmation { .. })
        ));
        lock(&sent).clear();

        let _ = send_review_confirmation(&holder);
        let commands = lock(&sent).clone();
        assert_eq!(commands.len(), 1, "{commands:?}");
        let request = panel_request(&commands[0]).expect("the confirmation is a desk request");
        assert_eq!(request["method"], "set_review_mode");
        assert_eq!(request["requestId"], "desk-review-set-2");
        assert_eq!(
            request["params"],
            serde_json::json!({
                "enabled": true,
                "scope": "clone",
                "confirmationToken": "tok-1"
            })
        );
        assert!(matches!(
            &commands[0],
            ChatCommand::Send { chat: asked, .. } if *asked == chat
        ));
    }

    #[test]
    fn a_review_mode_answer_leaves_the_modes_effective_source_and_scopes_in_the_panel() {
        use gentle_core::rpc::panel::{ReviewEffective, ReviewScopeState, ReviewSource};

        let (holder, chat) = opened();
        let answer = panel_answer(
            "desk-panel-get_review_mode-1",
            serde_json::json!({
                "effective": "enabled",
                "source": "clone",
                "scopes": {"global": "unset", "clone": "enabled"}
            }),
        );

        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: answer,
        });

        let app = lock(&holder.app);
        let review = app
            .chats
            .state(&chat)
            .expect("the chat stays open")
            .panel
            .review
            .expect("the get_review_mode answer lands in the panel");
        assert_eq!(review.effective, ReviewEffective::Enabled);
        assert_eq!(review.source, ReviewSource::Clone);
        assert_eq!(review.global, ReviewScopeState::Unset);
        assert_eq!(review.clone, ReviewScopeState::Enabled);
    }

    #[test]
    fn a_review_click_with_no_foreground_chat_asks_nothing() {
        use gentle_core::rpc::panel::{ReviewChangeRequest, ReviewScope};

        let holder = AppStateHolder::default();
        let sent = armed(&holder);
        let view = send_review_change(
            &holder,
            ReviewChangeRequest {
                enabled: false,
                scope: ReviewScope::Global,
                token: None,
            },
        );
        assert!(view.foreground_chat.is_none());
        let _ = send_review_confirmation(&holder);
        assert!(
            lock(&sent).is_empty(),
            "no chat asks nothing: {:?}",
            lock(&sent)
        );
    }

    #[test]
    fn a_cancel_target_is_the_foreground_chat_or_an_open_chat_named_explicitly() {
        let (holder, chat) = opened();
        assert_eq!(holder.cancel_target(None), Some(chat.clone()));
        assert_eq!(
            holder.cancel_target(Some(chat.as_str())),
            Some(chat.clone())
        );
        assert_eq!(
            holder.cancel_target(Some("session:/sessions/unknown.jsonl")),
            None,
            "a chat the app does not hold is never invented"
        );
    }

    #[test]
    fn a_cancelled_job_answers_its_projection_and_failures_keep_their_code() {
        let job = gentle_core::rpc::panel::JobRow {
            id: "job-1".into(),
            label: "CI".into(),
            status: "stopped".into(),
            started_at: 1_000,
            ended_at: Some(2_000),
            exit_code: None,
        };
        let view = cancelled_job(CancelJobOutcome::Cancelled { job }).expect("the job view");
        assert_eq!(view.id, "job-1");
        assert_eq!(view.status, "stopped");
        assert_eq!(
            cancelled_job(CancelJobOutcome::Unsupported).unwrap_err(),
            "unsupported"
        );
        assert_eq!(
            cancelled_job(CancelJobOutcome::NoAnswer(
                gentle_core::rpc::NoAnswer::TimedOut
            ))
            .unwrap_err(),
            "no_answer"
        );
        let refused = CancelJobOutcome::Rejected(gentle_core::rpc::DesktopError {
            code: "not_found".into(),
            message: "No background job with that id in this session".into(),
        });
        assert_eq!(cancelled_job(refused).unwrap_err(), "not_found");
    }

    #[test]
    fn queued_images_bind_to_the_user_message_not_the_reply_before_dispatch() {
        use crate::images::{Attachment, AttachmentKind, Mime};

        let (holder, chat) = opened();
        // A turn runs, the user's follow-up is queued (its user row appended
        // now), and the running turn writes the assistant reply that ends it.
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentStart,
        });
        holder.fold_input(Input::Intent(Intent::SendPrompt("con imagen".into())));
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::MessageStart(gentle_core::rpc::RpcMessage {
                role: "assistant".into(),
                raw: serde_json::json!({ "role": "assistant", "content": [] }),
            }),
        });
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::MessageUpdate(gentle_core::rpc::AssistantMessageEvent::TextDelta {
                content_index: 0,
                delta: "respuesta anterior".into(),
            }),
        });
        // The turn ends: the waiting prompt is released and its user row lands in
        // the thread now (composer-queued-redesign S2).
        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentEnd { will_retry: None },
        });
        let attachment = Attachment {
            id: "img-1".into(),
            name: "captura.png".into(),
            path: None,
            mime: AttachmentKind::Image(Mime::Png),
            size: 0,
            data: String::new(),
        };

        holder.note_images_sent_for_prompt(&chat, std::slice::from_ref(&attachment));

        let sent = holder.images().sent(chat.as_str());
        assert_eq!(
            sent.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["msg-1"],
            "the released user message keeps its thumbnails, not the earlier reply"
        );
    }
}
