//! The Tauri commands of the bridge and the effects they run.
//!
//! One command folds the intent, pushes the slice and then runs what the fold
//! asked for - one worker thread per chat command, because a child takes
//! seconds to start and a write to it blocks. Each outcome is folded back
//! through the reducer and pushed as the next `state-changed`, so the web side
//! sees the chat opening, then confirmed, failed or sent, without ever waiting
//! on a child.
//!
//! The two "New workspace" commands of `workspace_commands` end here too: both
//! of them open a new chat through the same fold, so they finish through
//! [`Bridge::finish`] and the same worker threads, and a workspace added by hand
//! behaves like one that was there.
//!
//! Nothing here needs a window: the one thing the running app gets from Tauri is
//! the EMIT step ([`Emit`]), installed at startup and replaceable by a recorder,
//! and the two things a machine answers - whether the `gentle-shell` launcher
//! resolves ([`LauncherProbe`]) and what installs it ([`Installer`]) - are seams
//! of their own. A test therefore drives the real intent path windowless.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::{ChatId, Command};
use gentle_core::i18n::{messages, Language};
use gentle_runtime::chat_runtime::PackagesRead;
use gentle_runtime::whats_new::{self, Decision, Latest, UpdateRun};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

use crate::bridge::{panel_commands, AppStateHolder, ChatWork, CommandSink, PanelRefresh};
use crate::clipboard::{self, Clipboard, SystemClipboard};
use crate::close::{self, BridgeSteps, CloseFlow};
use crate::coalesce::EmitGate;
use crate::config::{ConfigSnapshot, ConfigWriter};
use crate::contract::{
    AttachmentView, PackagesView, SettingsFilesChanged, SettingsFilesChangedView, StateChanged,
    TerminalActionView, UiIntent, UpdatesView, UsageView, ViewState, WhatsNewRead,
};
use crate::effects::{self, Ran, RuntimeExecutor};
use crate::engram_commands::EngramService;
use crate::events::{EventPump, Push};
use crate::link_opener::{LinkOpener, SystemLinkOpener};
use crate::pending::PendingFolders;
use crate::picker::{FilePicker, FolderPicker, NativeFilePicker, NativeFolderPicker};
use crate::reaper;
use crate::sessions::{startup, SessionsService};
use crate::settings::{
    self, Changed, Dirs, FileRead, ProviderProbe, SettingsSeams, SettingsWatch, VersionProbe,
    WebGet,
};
use crate::settings_snapshot::{self, Reads, SettingsConfig, SettingsSnapshot};
use crate::shell_install::{CommandInstaller, Installer};
use crate::theme::SystemWindowTheme;
use crate::usage_cache::UsageCache;
use crate::window::{self, SystemWindowRecorder};
use crate::workspace::{self, WorkspaceAction};

/// What shows one slice to the web side: the typed `state-changed` event in the
/// running app, a recorder in a test. `Send + Sync` because the install pushes
/// from a thread of its own and the pump pushes from its two.
pub type Emit = Arc<dyn Fn(&ViewState) -> Result<(), String> + Send + Sync>;

/// What reads `latest.json` for the what's-new step (S3) and for the About
/// pane's read on demand (T5, S9, D6): the endpoint the updater config names, and
/// the manifest it answers, or the reason it could not be read. The real one is
/// the shell's own fetch of that URL; a test gives a closure, so no test here
/// ever reaches the network.
pub type Fetcher = Arc<dyn Fn(&str) -> Result<Latest, String> + Send + Sync>;

/// Whether the `gentle-shell` launcher resolves on this machine right now: the
/// real probe for the app ([`launcher_resolves`]), a flag in a test. Asked at
/// startup, on "Check again" and after a successful install, and for nothing
/// else.
pub type LauncherProbe = Arc<dyn Fn() -> bool + Send + Sync>;

/// What pushes one debounced notice of the Settings files to the web side: the
/// typed `settings-files-changed` event in the running app, a recorder in a test.
/// `Send + Sync` because the watcher's own thread is what calls it.
pub type SettingsNotify = Arc<dyn Fn(Changed) -> Result<(), String> + Send + Sync>;

/// Everything the bridge owns and hands to the worker threads: the state, the
/// pump the children's events come back through, the session list's passes, the
/// seam that runs a chat command and the folders the workspace intents named.
/// The only managed state of the app.
pub struct Bridge {
    pub holder: Arc<AppStateHolder>,
    pub executor: Arc<RuntimeExecutor>,
    pub pump: Arc<EventPump>,
    pub sessions: Arc<SessionsService>,
    /// The folders of the workspace intents, waiting for the open of their
    /// chat: written by the intent path, taken by the executor.
    folders: Arc<PendingFolders>,
    /// The clipboard the Copy action writes to (T5a). The command sink is armed
    /// with it at startup, which is how a fold's `Command::CopyToClipboard`
    /// reaches it without the holder ever knowing a clipboard exists.
    clipboard: Arc<dyn Clipboard>,
    /// The browser opener the `open_link` command uses (T5a).
    opener: Arc<dyn LinkOpener>,
    /// The folder dialog of the two "New workspace" commands (Q1): the real
    /// one, kept by its own type because the setup step has to give it the
    /// window that makes the dialog modal. The flows take the seam, not this
    /// field.
    picker: Arc<NativeFolderPicker>,
    /// The file dialog the composer's clip asks (design/composer-dock T4, S3):
    /// the real one, sharing the folder picker's window parent so both dialogs
    /// are modal to the app. The command takes the seam, not this field.
    file_picker: Arc<NativeFilePicker>,
    /// The one writer of the config file: a save never runs on this thread.
    writer: ConfigWriter,
    /// Where the config file of this run lives, `None` when no settings folder
    /// resolved: the parent is the Data & backup section's config folder.
    config_path: Option<PathBuf>,
    /// The close of this run, armed once at startup because only the setup step
    /// has the handle that ends the process (`arm_close`).
    close: Mutex<Option<Arc<CloseFlow>>>,
    /// What installs gentle-shell, once the user asked for it (shell-choice S4).
    installer: Arc<dyn Installer>,
    /// The one push of the bridge, as the running app installed it (`arm_emit`)
    /// or as a test gave it ([`Bridge::with_emit`]): the gate every immediate
    /// push goes through and the child-event pump's slices are coalesced by
    /// (stream-perf S1). Before the emit is installed the gate shows nothing,
    /// which is a run with no window.
    ///
    /// Public because the pump is armed with the SAME gate wherever the app is
    /// assembled: `arm_events` does it at startup, and a windowless test that
    /// drives the real pump does it with [`EventPump::arm`]. The three commands
    /// that fold outside `Bridge::dispatch` (`chat_delete`, `chat_rename`,
    /// `workspace_remove`) push their slice through it too, so every state push
    /// of a run leaves the one serialized seam.
    pub gate: Arc<EmitGate>,
    /// Whether the `gentle-shell` launcher resolves (shell-choice S1-S2): the
    /// real probe unless a test gave one ([`Bridge::with_launcher`]).
    launcher: LauncherProbe,
    /// The Settings pane's seams and paths (0.1.12): the files, the provider
    /// check, the version probe and one GET. Nothing runs until the pane asks or
    /// the update check starts.
    settings: SettingsSeams,
    /// The Usage view's in-memory cache: the last successful reading of the
    /// shell's sources, warmed at startup and valid for its TTL.
    usage_cache: Arc<Mutex<UsageCache>>,
    /// Engram's HTTP reader and CLI deleter (engram-view), replaceable by a
    /// test through [`Bridge::with_engram`].
    engram: Arc<EngramService>,
    /// Where a later "Check again" reads the desk's own manifest from: the same
    /// endpoint the updater names, named once at startup by
    /// [`Bridge::start_updates`].
    desk_endpoint: Mutex<Option<String>>,
    /// The watcher of pi's Settings files (rpc-settings-sync T3b-1, S2): the
    /// debounced notice that the panes' files changed on disk. Started once at
    /// boot and stopped by the close; a run whose directories could not be
    /// watched keeps the panes' focus refresh.
    settings_watch: Arc<SettingsWatch>,
    /// The one push of that watcher, installed with the window's emit step: a
    /// no-op until then, so a notice that came before the window existed is not
    /// a failure.
    settings_notify: Mutex<SettingsNotify>,
}

impl Bridge {
    /// One holder, one pump folding into it, the sessions of this run, the
    /// executor that feeds the pump its host when the first command needs one,
    /// and the one writer of the config file.
    ///
    /// The app config file is read HERE, before the holder exists, so the one
    /// disk read of the config happens outside every lock; both the read and the
    /// writer take their path from the same place.
    pub fn new() -> Self {
        // The two seams of the thread slice: the system clipboard the Copy
        // action writes to, and the system browser a link opens in.
        let clipboard: Arc<dyn Clipboard> = Arc::new(SystemClipboard::new());
        let opener: Arc<dyn LinkOpener> = Arc::new(SystemLinkOpener::new());
        let path = ConfigSnapshot::path_from_env();
        let snapshot = ConfigSnapshot::at(path.as_deref());
        let holder = Arc::new(AppStateHolder::with_config(snapshot));
        let pump = Arc::new(EventPump::new(Arc::clone(&holder)));
        let sessions = Arc::new(startup::service(Arc::clone(&holder)));
        let writer = ConfigWriter::spawn(path.clone());
        holder.arm_config_saves(writer.clone());
        let folders = Arc::new(PendingFolders::default());
        // The phone's new-chat action asks the holder for the folders the executor
        // consumes, so a child started from the phone runs in its workspace folder.
        holder.set_folders(Arc::clone(&folders));
        // The two dialogs share one window parent: only the setup step has a
        // window, and it installs it on the folder picker, which is the one the
        // file picker was built from.
        let picker = Arc::new(NativeFolderPicker::new());
        let file_picker = Arc::new(NativeFilePicker::with_parent(picker.parent()));
        let bridge = Self {
            holder: Arc::clone(&holder),
            executor: Arc::new(RuntimeExecutor::new(
                Arc::clone(&pump),
                Arc::clone(&folders),
                Arc::clone(&holder),
            )),
            pump,
            sessions,
            folders,
            clipboard,
            opener,
            picker,
            file_picker,
            writer,
            config_path: path,
            close: Mutex::new(None),
            installer: Arc::new(CommandInstaller::npm()),
            // Nothing to push to until the window exists: the setup step
            // installs the real emit, exactly as it arms the pump.
            gate: EmitGate::new(),
            launcher: Arc::new(launcher_resolves),
            // The Settings pane's seams read the environment once, here: the
            // files it reads and the flags the shell runs with.
            settings: SettingsSeams::new(),
            usage_cache: Arc::new(Mutex::new(UsageCache::default())),
            engram: Arc::new(EngramService::from_process()),
            desk_endpoint: Mutex::new(None),
            settings_watch: Arc::new(SettingsWatch::new()),
            // Nothing to push to until the window exists: the setup step installs
            // the real event, exactly as it installs the state's emit.
            settings_notify: Mutex::new(Arc::new(|_changed: Changed| Ok(()))),
        };
        // Whether the launcher resolves is asked once here, through the seam, so
        // a machine with no gentle-shell is told at the first frame, not at the
        // first chat.
        bridge.holder.set_launcher_found((bridge.launcher)());
        // The reducer doesn't refresh the list itself: it answers
        // `Command::RefreshSessions` and this is where that one is run. A copy
        // is run by the same sink, off the thread that folded it, so the two
        // services are taken from the bridge they belong to.
        bridge.holder.arm_commands(command_sink(
            Some(Arc::clone(&bridge.sessions)),
            Arc::clone(&bridge.clipboard),
        ));
        // The Profile tab's binding half is read from a chat's own session file
        // (profiles-editor T2b-2, L9), through the same file seam the Settings
        // panes read through, and only inside this run's sessions store (the
        // folder the session list itself enumerates, T2b-3): armed once here,
        // like the command sink above. A run with no store reads no file.
        if let Some(store) = bridge.settings.paths.sessions.clone() {
            bridge
                .holder
                .arm_session_files(Arc::clone(&bridge.settings.files), store);
        }
        // What the phone's streams carry (phone-access T2, S4) is armed HERE, and
        // not with the window's seams in `arm_events`: the projection needs no
        // window, and a run whose switch is already on opens the server below -
        // a stream that arrives in the first milliseconds must find its builder.
        crate::bridge::arm_phone_live(&bridge.holder);
        // The phone's switch of the LAST run (phone-access S2, T1b): a run whose
        // config says on opens the server now, exactly as the switch does, and
        // starts the read that words the section. A start that fails is the
        // section's own line, so nothing here is fatal.
        bridge.holder.start_phone_at_launch();
        // A failed emit of a slice carrying the user index must not leave the
        // thread's tracker believing the web received it (stream-perf S3): the
        // gate resets it so the next push carries the index again.
        let weak_holder = Arc::downgrade(&bridge.holder);
        bridge.gate.on_failure(Arc::new(move || {
            if let Some(holder) = weak_holder.upgrade() {
                holder.forget_user_index_sent();
            }
        }));
        bridge
    }

    /// The app's own emit step, installed once at startup: only the setup step
    /// has the window handle, and this is where every push of this bridge gets
    /// it. The pump and the session list are armed with the same seam
    /// ([`Bridge::arm_events`]), because they push the same payload.
    pub fn arm_emit(&self, app: &AppHandle<tauri::Wry>) {
        let app = app.clone();
        self.gate
            .install(Arc::new(move |view: &ViewState| emit_state(&app, view)));
    }

    /// The same seam, given outright instead of built from a window: a recorder
    /// in a test that runs the real dispatch windowless.
    pub fn with_emit(self, emit: Emit) -> Self {
        self.gate.install(emit);
        self
    }

    /// The arguments every child is started with, instead of this process's own.
    ///
    /// The running app hands its children the flags it was started with
    /// (`RuntimeExecutor`), which is what carries `--isolated`, `--model` and
    /// friends to every chat. A test binary's own arguments are its harness's
    /// (`--ignored`, `--nocapture`) and are no app flags at all, so a live test
    /// that starts the REAL launcher names the flags it means - the empty list a
    /// windowed app started from a shortcut has.
    pub fn with_forwarded_args(self, args: Vec<std::ffi::OsString>) -> Self {
        self.executor.set_forwarded_args(args);
        self
    }

    /// The launcher probe this bridge asks, instead of the real one. It is asked
    /// here once, exactly as [`Bridge::new`] asks the real one, so the answer of
    /// this probe is what the run starts with, and again wherever the app asks
    /// ("Check again" and the completion of an install).
    pub fn with_launcher(mut self, probe: LauncherProbe) -> Self {
        self.holder.set_launcher_found(probe());
        self.launcher = probe;
        self
    }

    /// What installs gentle-shell, instead of the real `npm install -g`.
    pub fn with_installer(mut self, installer: Arc<dyn Installer>) -> Self {
        self.installer = installer;
        self
    }

    /// The Settings pane's file reader, instead of the machine's: a test reads a
    /// scratch profiles.json or auth.json without touching a real home.
    pub fn with_settings_files(mut self, files: FileRead) -> Self {
        self.settings.files = files;
        self
    }

    /// The per-provider check, instead of the real `auth check` run: no test
    /// starts a shell.
    pub fn with_provider_probe(mut self, probe: ProviderProbe) -> Self {
        self.settings.probe = probe;
        self
    }

    /// The version probe, instead of the real `gentle-shell --version`.
    pub fn with_version_probe(mut self, versions: VersionProbe) -> Self {
        self.settings.versions = versions;
        self
    }

    /// One GET, instead of the real one: no test of the update check reaches the
    /// network.
    pub fn with_web_get(mut self, web: WebGet) -> Self {
        self.settings.web = web;
        self
    }

    /// The usage sources' run, instead of `node usage-json.ts`: no test starts a
    /// script or needs node installed.
    pub fn with_node_probe(mut self, node: crate::settings::NodeProbe) -> Self {
        self.settings.node = node;
        self
    }

    /// Engram's reader and CLI deleter, instead of the real local server and
    /// binary: no test reaches a live Engram or spawns `engram`.
    pub fn with_engram(mut self, service: EngramService) -> Self {
        self.engram = Arc::new(service);
        self
    }

    /// A clone of the Engram service for a blocking worker.
    pub(crate) fn engram(&self) -> Arc<EngramService> {
        Arc::clone(&self.engram)
    }

    /// The emit seam as it stands, cloned out so no lock is held while a push
    /// runs. `Send + Sync`, so a worker thread can push with it too. It is the
    /// gate's IMMEDIATE path (stream-perf S1): every push the bridge's own paths
    /// take is shown at once and never waits on the pump's window.
    fn emitter(&self) -> Emit {
        self.gate.immediate_emit()
    }

    /// The browser opener, as the `open_link` command takes it: cloned out of
    /// the bridge before the open runs, so no lock is held while it does.
    pub fn opener(&self) -> Arc<dyn LinkOpener> {
        Arc::clone(&self.opener)
    }

    /// Where this run's config file lives, or `None` when no settings folder
    /// resolved: the Data & backup commands and the Settings snapshot read it.
    pub fn config_path(&self) -> Option<PathBuf> {
        self.config_path.clone()
    }

    /// Pushes one slice through the bridge's emit seam and answers whether it
    /// was shown: the path a command that writes the config outside an intent
    /// (`import_settings`) uses so the page redraws from the same push.
    pub(crate) fn publish(&self, view: &ViewState) -> Result<(), String> {
        emit_view(&self.emitter(), view)
    }

    /// The folder dialog as the seam the workspace flows take.
    pub fn picker(&self) -> Arc<dyn FolderPicker> {
        self.picker.clone()
    }

    /// The file dialog as the seam the clip's command takes.
    pub fn file_picker(&self) -> Arc<dyn FilePicker> {
        self.file_picker.clone()
    }

    /// The folders waiting for the open that takes them.
    pub fn folders(&self) -> Arc<PendingFolders> {
        Arc::clone(&self.folders)
    }

    /// The window's emit step of the event pump, installed once at startup, so
    /// the pumped slices reach the web side (only Tauri's setup has the handle).
    /// The same place arms what a failed config save says, because that reason
    /// reaches the user through the same push.
    pub fn arm_events(&self, app: &AppHandle<tauri::Wry>) {
        // The bridge's own pushes need the same handle the pump's do, so the two
        // are installed in the same step.
        self.arm_emit(app);
        // The Settings files' watcher pushes an event of its own, from the window
        // handle this step is the only place to get.
        self.arm_settings_notify(app);
        let emit = self.emitter();
        // The pump folds a child's event and hands the chat commands that fold
        // asked for to this sink (chat-event-commands, S1-S4): the same runner
        // the intent path uses, on the same worker threads, and never on the
        // pump's own thread. Armed before the pump's push, because arming the
        // push is what may start it.
        self.arm_chat_commands(&emit);
        // The phone's three actions (phone-access S6 P2, T4) run the reducer intents
        // the composer, the Stop button and the dialog answer produce, and their
        // per-chat commands go through the runner armed just above: the actor is
        // installed HERE, with it, because an action whose command no one runs would
        // append a message that never reaches its child. Before this step the cell is
        // empty and every action answers 503 instead.
        crate::bridge::arm_phone_actions(&self.holder);
        // The branch chip's read runs off the window (design/composer-dock S2,
        // R3, R4), so what it answers reaches the web the way every other late
        // answer does: a push from the thread that read it. The holder is held
        // weakly, exactly as the chat-command sink holds it, because the sink
        // lives inside the holder it pushes.
        let branch_holder = Arc::downgrade(&self.holder);
        let branch_emit = Arc::clone(&emit);
        self.holder.arm_branch_push(Arc::new(move || {
            if let Some(holder) = branch_holder.upgrade() {
                let view = holder.push_view();
                push(&branch_emit, view);
            }
        }));
        // The thread's first frame is read from the chat's own session file off
        // the window (chat-open-latency T1), so its answer reaches the web the
        // same way: a push from the thread that read it, and only when the read
        // may still be drawn (`note_transcript` answers nothing for one a close or
        // the child's own answer superseded).
        let transcript_holder = Arc::downgrade(&self.holder);
        let transcript_emit = Arc::clone(&emit);
        self.holder.arm_transcript_push(Arc::new(move |read| {
            if let Some(holder) = transcript_holder.upgrade() {
                if let Some(view) = holder.note_transcript(&read) {
                    push(&transcript_emit, view);
                }
            }
        }));
        // The phone's reads run off the window too (phone-access T1b): a switch,
        // a rotation and a "Volver a comprobar" all start one, and its answer
        // reaches the web as a push from the thread that read it. Weak, like the
        // other sinks: the holder owns this callback.
        let phone_holder = Arc::downgrade(&self.holder);
        let phone_emit = Arc::clone(&emit);
        self.holder.arm_phone_push(Arc::new(move || {
            if let Some(holder) = phone_holder.upgrade() {
                let view = holder.push_view();
                push(&phone_emit, view);
            }
        }));
        self.pump.arm(Arc::clone(&self.gate));
        // The run's automatic extensions check (packages-status T4, S7, T7) is
        // armed in this same step, before the pump starts delivering: a chat's own
        // first event is what proves its child is alive (`EventPump::pump` calls
        // `note_child_ready`), and the check then runs on a thread of its own, so
        // neither the frame nor the dialog ever waits for it.
        self.arm_packages_check();
        // The folder dialog is owned by the window, so it is modal to the app
        // instead of to the desktop. The window exists only from this step, and
        // it is the same step that arms the pump, for the same reason.
        if let Some(window) = app.get_webview_window("main") {
            self.picker.set_parent(window);
        }
        let holder = Arc::clone(&self.holder);
        let failure_emit = emit;
        self.writer.on_failure(Arc::new(move |message: String| {
            let view = holder.note_config_problem(message);
            push(&failure_emit, view);
        }));
    }

    /// Arms the run's automatic extensions check (packages-status T4, S7, T7) on
    /// the bridge's own state, the pump and the emit step installed NOW.
    ///
    /// It is the one place that wiring lives, so the setup step's `arm_events`
    /// and a test that drives the real chain without a window arm the SAME
    /// closure: weak handles, like the bridge's other sinks - the holder owns
    /// this trigger - so the check never keeps the run alive, and a trigger that
    /// finds either half gone runs nothing.
    pub fn arm_packages_check(&self) {
        let packages_holder = Arc::downgrade(&self.holder);
        let packages_pump = Arc::downgrade(&self.pump);
        let packages_emit = self.emitter();
        self.holder.arm_packages_trigger(Arc::new(move || {
            let (Some(holder), Some(pump)) = (packages_holder.upgrade(), packages_pump.upgrade())
            else {
                return;
            };
            start_automatic_packages_check(&holder, &pump, &packages_emit);
        }));
    }

    /// Arms what runs the per-chat commands a CHILD EVENT's fold asked for: the
    /// pump's delivery (chat-event-commands, S1-S4). It is [`run_chat_commands`],
    /// the same runner the intent path hands its own commands to, so a command
    /// has one implementation and each fold one delivery - the pump's or the
    /// intent path's, never both.
    fn arm_chat_commands(&self, emit: &Emit) {
        // Weak handles, because the holder owns this sink and the pump the
        // executor holds is held by the same holder: a strong handle to either
        // would keep the whole run alive. Neither can be gone while the pump
        // folds - the bridge holds both for the run's whole life - and a sink
        // that finds neither simply runs nothing.
        let holder = Arc::downgrade(&self.holder);
        let executor = Arc::downgrade(&self.executor);
        let emit = Arc::clone(emit);
        self.holder.arm_chat_commands(Arc::new(move |commands| {
            let (Some(holder), Some(executor)) = (holder.upgrade(), executor.upgrade()) else {
                return;
            };
            run_chat_commands(&holder, executor, &emit, commands);
        }));
    }

    /// Installs the real push of the Settings files' watcher: the typed
    /// `settings-files-changed` event, from the same handle every other push
    /// gets. Only the setup step has the window, so it is armed beside the state
    /// emit.
    fn arm_settings_notify(&self, app: &AppHandle<tauri::Wry>) {
        let app = app.clone();
        *lock(&self.settings_notify) =
            Arc::new(move |changed: Changed| emit_settings_files_changed(&app, changed));
    }

    /// Starts the watcher of pi's Settings files (rpc-settings-sync T3b-1, S2),
    /// right beside the session list's: the directory of `profiles.json` and
    /// `profile-fallbacks.json`, and the agent directory of `auth.json`, both
    /// resolved by the same [`SettingsPaths`](crate::settings::SettingsPaths) the
    /// panes read through.
    ///
    /// The watcher runs NO subprocess and calls NO refresh command: it pushes the
    /// typed event, and the panes that are mounted decide to re-read through
    /// their own commands (T3b-2). That is what keeps `auth check --no-refresh`
    /// from running in the background while the Settings dialog is closed.
    ///
    /// Answers whether a watch runs. A run that could not watch anything is not
    /// told to the user: the panes keep the focus refresh they have today. The
    /// close stops it through [`Bridge::arm_close`]'s steps, in the same bounded
    /// step as the session watcher, and a second call replaces the running watch
    /// with the directories and the push of this one (`SettingsWatch::start`).
    pub fn start_settings_watch(&self) -> bool {
        let dirs = Dirs::of(&self.settings.paths);
        let notify = lock(&self.settings_notify).clone();
        let on_change: settings::watch::OnChange = Arc::new(move |changed| {
            if let Err(error) = notify(changed) {
                // The web side missed one notice: the panes keep the focus
                // refresh, so this is a log line and nothing else.
                eprintln!("settings-files-changed could not be emitted: {error}");
            }
        });
        self.settings_watch.start(&dirs, on_change)
    }

    /// Announces the list's emit step and boots the refresh of this run: the
    /// watcher, the safety net and the first full pass. The iced shell booted
    /// the same three (`crates/ui/src/app/boot.rs`: the watcher from
    /// `backend::start`, then `flow.on_tick()`), so the window opens with a list
    /// that is reading rather than a list that claims to be empty, and a session
    /// file the terminal writes shows up without a restart.
    ///
    /// A push that lands before the webview listens is no longer lost: the
    /// sidebar's first read is `get_view_state`, a command that answers the
    /// slice the state holds and emits nothing, so it starts from the truth
    /// whatever it missed. The boot is armed here because the setup step is the
    /// only place that has the handle, exactly as the child events are.
    pub fn start_sessions(&self) {
        // The list pushes the same payload through the same seam the step before
        // installed: it needs no handle of its own.
        self.sessions.arm(push_via(self.emitter()));
        self.sessions.boot();
    }

    /// Starts the timer that releases the idle chat children (S7). One thread for
    /// the whole run: the host's window and protection rules decide what goes,
    /// and the reaper only gives them a clock.
    pub fn start_reaper(&self) {
        reaper::start(Arc::clone(&self.executor));
    }

    /// The window's own chrome follows the chosen theme from the first frame:
    /// this installs the real sink (only the setup step has the window) and
    /// applies the theme this run's config gave it, before the page is up. A run
    /// with no window installs nothing and changes nothing: the page is colored
    /// by the same theme either way.
    pub fn arm_window_theme(&self, app: &AppHandle<tauri::Wry>) {
        if let Some(window) = app.get_webview_window("main") {
            self.holder
                .arm_window_theme(Arc::new(SystemWindowTheme::new(window)));
        }
        self.holder.apply_window_theme();
    }

    /// Where the window opens, from the config of this run and the screens that
    /// exist right now: slice 1's rule decides (`app_config::placement`), and the
    /// window module runs the calls that answer it. Only the setup step has the
    /// window, so it runs there, once, before the page is up.
    ///
    /// The window is created hidden (`tauri.conf.json`), so this is also the step
    /// that shows it: `window::place` ends by showing a window that is still
    /// hidden, whatever the config said or whichever step failed. A config that
    /// could not be read is no stored state (`config_value` answers the document
    /// the run holds, with no `window`), which centres and shows. A run with no
    /// main window has nothing that could stay hidden, which is the one path that
    /// returns before the show - and it has no window to show.
    pub fn place_window(&self, app: &AppHandle<tauri::Wry>) {
        let Some(main) = app.get_webview_window("main") else {
            return;
        };
        let stored = self.holder.config_value().window;
        window::place(&main, stored, &window::screens(&main));
    }

    /// The close of this run, armed once at startup. The exit is the app's own
    /// (`AppHandle::exit`), kept behind a closure so `close` names no Tauri type
    /// and a test can run the same steps with a flag. This is the only place the
    /// close flow is built: it must be one per run, because its one-shot gate is
    /// what ignores a second close request.
    pub fn arm_close(&self, app: &AppHandle<tauri::Wry>) {
        let steps = BridgeSteps::new(
            Arc::clone(&self.executor),
            Arc::clone(&self.pump),
            self.sessions.shared(),
            self.writer.clone(),
            Box::new({
                let app = app.clone();
                move || app.exit(0)
            }),
        )
        // The watcher and the safety net stop before the cache write: a batch
        // must not ask for a pass after the last state was written. The Settings
        // files' watcher stops in the same step (rpc-settings-sync T3b-1), for the
        // same reason: its notice must not ask a pane to read after the flush.
        .with_sessions(Arc::clone(&self.sessions))
        .with_settings_watch(Arc::clone(&self.settings_watch));
        // Where and how big the window was is a step of the close of its own,
        // before the config flush: only this arm has the window, and a run
        // without one closes without recording anything.
        let flow = CloseFlow::new(Arc::new(steps), close::Deadlines::default());
        let flow = match app.get_webview_window("main") {
            Some(main) => flow.with_window(Arc::new(SystemWindowRecorder::new(
                main,
                Arc::clone(&self.holder),
            ))),
            None => flow,
        };
        *lock(&self.close) = Some(Arc::new(flow));
    }

    /// The close of this run, if the close handler is armed. Cloned out, so the
    /// caller never holds the lock while the shutdown starts.
    pub fn close_flow(&self) -> Option<Arc<CloseFlow>> {
        lock(&self.close).clone()
    }

    /// Folds one intent, pushes the slice it answers, and runs the per-chat
    /// commands on worker threads. Returns the slice the command answers with,
    /// the one the web side may render before any child has answered.
    pub fn dispatch(&self, intent: UiIntent) -> Result<ViewState, String> {
        self.accepting_work()?;
        // The one push of this call, cloned out before any thread is given it.
        let emit = self.emitter();
        // Installing gentle-shell: the repair screen sends this once on mount
        // (or a retry after a failure), and the install runs on a thread of its
        // own, so the window keeps answering and shows its progress through the
        // next push.
        if matches!(intent, UiIntent::InstallShell) {
            if self.holder.begin_install() {
                let holder = Arc::clone(&self.holder);
                let installer = Arc::clone(&self.installer);
                // The completion probe and the emit both travel with the
                // thread: neither needs the window, and the handle is never
                // cloned to reach it.
                let launcher = Arc::clone(&self.launcher);
                let emit = Arc::clone(&emit);
                let started = std::thread::Builder::new()
                    .name("shell-install".to_owned())
                    .spawn(move || {
                        // The language is read when the install starts, on the
                        // thread that owns it: a switch applies from the next
                        // attempt on (0.2.0, S3).
                        let language = holder.language();
                        let view =
                            after_install(&holder, installer.install(language), launcher.as_ref());
                        push(&emit, view);
                    });
                if started.is_err() {
                    let failure = messages::install_could_not_start(self.holder.language());
                    self.holder.finish_install(Err(failure.to_owned()));
                }
            }
            let view = self.holder.push_view();
            emit_view(&emit, &view)?;
            return Ok(view);
        }
        if matches!(intent, UiIntent::CheckShellAgain) {
            let view = self.holder.recheck_launcher(self.launcher.as_ref());
            emit_view(&emit, &view)?;
            return Ok(view);
        }
        // In-app update runs (gentle-shell-only T3, S3): the command runs on a
        // thread of its own with captured output, so the pane shows the running
        // block at once and every streamed line arrives as the next push.
        if let UiIntent::RunPackageInstall { line } = &intent {
            let language = self.holder.language();
            let (command, args) = crate::update_run::package_command(line, language)?;
            let Some((view, control)) = self.holder.begin_update_run(
                crate::contract::UpdateRunActionView::InstallPackage,
                command,
            ) else {
                return Err(messages::update_run_already_running(language).to_owned());
            };
            emit_view(&emit, &view)?;
            let holder = Arc::clone(&self.holder);
            let home_args = self.settings.paths.home_args.clone();
            let thread_emit = Arc::clone(&emit);
            let started = std::thread::Builder::new()
                .name("package-run".to_owned())
                .spawn(move || {
                    let result = crate::update_run::run_package(
                        &args,
                        &home_args,
                        language,
                        Some(&control),
                        &mut |line| {
                            let view = holder.update_run_line(line.to_owned());
                            push(&thread_emit, view);
                        },
                    );
                    let view = holder.finish_update_run(result);
                    push(&thread_emit, view);
                });
            if started.is_err() {
                let failure = self.holder.finish_update_run(crate::update_run::RunResult {
                    error: Some(messages::update_run_could_not_start(language).to_owned()),
                    ..crate::update_run::RunResult::default()
                });
                push(&emit, failure);
            }
            return Ok(view);
        }
        if let UiIntent::RunUpdateAction { action } = &intent {
            let action = *action;
            let language = self.holder.language();
            let command = crate::update_run::command_line(action);
            let Some((view, control)) = self.holder.begin_update_run(action, command) else {
                return Err(messages::update_run_already_running(language).to_owned());
            };
            emit_view(&emit, &view)?;
            let holder = Arc::clone(&self.holder);
            let home_args = self.settings.paths.home_args.clone();
            let thread_emit = Arc::clone(&emit);
            let started = std::thread::Builder::new()
                .name("update-run".to_owned())
                .spawn(move || {
                    let result = crate::update_run::run_action(
                        action,
                        &home_args,
                        language,
                        Some(&control),
                        &mut |line| {
                            let view = holder.update_run_line(line.to_owned());
                            push(&thread_emit, view);
                        },
                    );
                    let view = holder.finish_update_run(result);
                    push(&thread_emit, view);
                });
            if started.is_err() {
                let failure = self.holder.finish_update_run(crate::update_run::RunResult {
                    error: Some(messages::update_run_could_not_start(language).to_owned()),
                    ..crate::update_run::RunResult::default()
                });
                push(&emit, failure);
            }
            return Ok(view);
        }
        if matches!(intent, UiIntent::StopUpdateRun) {
            let view = self.holder.stop_update_run();
            emit_view(&emit, &view)?;
            return Ok(view);
        }
        if matches!(intent, UiIntent::ClearUpdateRun) {
            let view = self.holder.clear_update_run();
            emit_view(&emit, &view)?;
            return Ok(view);
        }
        // One exact string on the clipboard (phone-access T1b): the phone
        // section's Copy buttons send the line or the address the shell itself
        // derived, and the write is the SAME seam the thread's Copy uses - one
        // thread of its own, no lock held, and nothing of the state changes.
        if let UiIntent::CopyText { text } = &intent {
            if !text.is_empty() {
                clipboard::copy_off_thread(Arc::clone(&self.clipboard), text.clone());
            }
            let view = self.holder.push_view();
            emit_view(&emit, &view)?;
            return Ok(view);
        }
        // The folder of a chat that starts in a workspace travels BESIDE the
        // state: the reducer names the chat and `crates/app` carries no folder
        // at all (S2). A blank path names none, so nothing is opened for it, and
        // the chat it belongs to is the one the answered slice names - a new chat
        // asks for no child until its composer does (welcome-screen T4, R2), so
        // the folder waits for that ask.
        let folder = match &intent {
            UiIntent::NewChatInWorkspace { path } => Some(path.clone()),
            _ => None,
        };
        let (view, commands) = self.holder.dispatch_commands(intent);
        if let Some(folder) = folder {
            workspace::remember_folder(&self.folders, view.foreground_chat.as_deref(), &folder);
        }
        emit_view(&emit, &view)?;
        self.run_chat_commands(commands);
        Ok(view)
    }

    /// Attaches the images the drop named: the paths come from Tauri's own drop
    /// event (a browser `File` has no path), and the files are read here, once,
    /// before anything is held. Answers the slice to push, so a refusal reaches
    /// the composer as `images_notice` in the same answer.
    pub fn attach_images(&self, paths: &[String]) -> Result<ViewState, String> {
        self.accepting_work()?;
        let view = self.holder.attach_images(paths);
        emit_view(&self.emitter(), &view)?;
        Ok(view)
    }

    /// Pastes the image the clipboard holds (T2, S1, S3): the bitmap is the
    /// system's own, so nothing is named by the page, and a clipboard with no
    /// image answers `None` and pushes nothing - that paste is the webview's.
    pub fn paste_image(&self) -> Result<Option<ViewState>, String> {
        self.accepting_work()?;
        let Some(view) = self.holder.paste_image(self.clipboard.as_ref()) else {
            return Ok(None);
        };
        emit_view(&self.emitter(), &view)?;
        Ok(Some(view))
    }

    /// Takes one attached image away before its send. Nothing is sent: the send
    /// that follows carries the images the chat still holds.
    pub fn remove_image(&self, id: &str) -> Result<ViewState, String> {
        self.accepting_work()?;
        let view = self.holder.remove_image(id);
        emit_view(&self.emitter(), &view)?;
        Ok(view)
    }

    /// Runs the per-chat commands one fold asked for, one worker thread per chat
    /// command, because a child takes seconds to start and a write to it blocks.
    /// Never waits for one: each outcome folds back through the reducer and
    /// pushes the next `state-changed`.
    pub(crate) fn run_chat_commands(&self, commands: Vec<gentle_app::ChatCommand>) {
        run_chat_commands(
            &self.holder,
            Arc::clone(&self.executor),
            &self.emitter(),
            commands,
        );
    }

    /// The close a workspace removal runs before it deletes (S5), as a value a
    /// blocking thread can carry: the reducer's Close chat folded here, and the
    /// command it answers run TO ITS END, because the session file the removal
    /// deletes next must not be one a child still holds open.
    ///
    /// Unlike [`run_chat_commands`](Self::run_chat_commands) this never hands a
    /// command to a worker thread and never returns before it settled: the order
    /// the maintainer ruled (close, then delete, then forget) is the caller's
    /// thread's.
    pub(crate) fn close_first(&self) -> crate::workspace_remove::ShellClose {
        let holder = Arc::clone(&self.holder);
        let executor = Arc::clone(&self.executor);
        let emit = self.emitter();
        let run = move |commands: Vec<gentle_app::ChatCommand>| {
            for command in commands {
                let ran = effects::run_one(command, executor.as_ref());
                fold_and_push(&holder, &emit, ran);
            }
        };
        crate::workspace_remove::ShellClose::new(Arc::clone(&self.holder), Arc::new(run))
    }

    /// Pushes the slice one workspace action answers, then runs the new chat it
    /// opened: exactly what [`Bridge::dispatch`] does with the commands of the
    /// reducer, so a workspace added by hand behaves like one that was there.
    pub(crate) fn finish(&self, action: WorkspaceAction) -> Result<ViewState, String> {
        self.accepting_work()?;
        emit_view(&self.emitter(), &action.view)?;
        self.run_chat_commands(action.commands);
        Ok(action.view)
    }

    /// The gate of the two intent paths: while the close runs, nothing new is
    /// folded or opened here either, so nothing queues behind a window that is
    /// going away. The executor has the same gate for the commands it runs; this
    /// one stops the work before it is even folded.
    pub(crate) fn accepting_work(&self) -> Result<(), String> {
        if self.executor.is_closed() {
            return Err(close::closing(self.holder.language()));
        }
        Ok(())
    }

    /// The what's-new step of this run (what's-new S1, S3, S5, S6): the version
    /// this run runs as, what the config stored, and - only when this run follows
    /// an update - one fetch of `latest.json` through the seam.
    ///
    /// Nothing here waits for the network: the fetch runs on a thread of its own
    /// and pushes the slice it answers through the same emit step every other
    /// step uses, so the first frame never depends on it. A run of the stored
    /// version asks nothing and pushes nothing at all; a first run records the
    /// version it runs as before it returns (R3-001), so the next update is
    /// detected, and shows no modal itself.
    pub fn start_whats_new(&self, app_version: &str, endpoint: Option<&str>, fetch: Fetcher) {
        self.holder.set_app_version(app_version);
        if self.holder.update_run() == UpdateRun::FirstRun {
            // A first run - any config from before this feature stored a
            // version - records the version it runs as before it returns:
            // returning without storing would keep the run FirstRun forever,
            // so no later update would ever be detected.
            if let Some(view) = self.holder.store_last_run_version() {
                push(&self.emitter(), view);
            }
            return;
        }
        if self.holder.update_run() != UpdateRun::Updated {
            return;
        }
        let emit = self.emitter();
        let Some(endpoint) = endpoint.map(str::to_owned) else {
            // No endpoint in the config to read the notes from: the modal is best
            // effort, the bookkeeping is not, so the version is stored now (S5).
            if let Some(view) = self.holder.store_last_run_version() {
                push(&emit, view);
            }
            return;
        };
        let holder = Arc::clone(&self.holder);
        let version = app_version.to_owned();
        let thread_emit = Arc::clone(&emit);
        let spawned = std::thread::Builder::new()
            .name("whats-new".to_owned())
            .spawn(move || {
                let decision = whats_new::decide(fetch(&endpoint), &version);
                if let Some(view) = after_fetch(&holder, decision) {
                    push(&thread_emit, view);
                }
            });
        if spawned.is_err() {
            // No thread to fetch on: the fetch is skipped rather than delayed onto
            // the thread that draws, and the version is stored now (S5).
            if let Some(view) = self.holder.store_last_run_version() {
                push(&emit, view);
            }
        }
    }

    /// The dismiss of the what's-new modal (S5): this run's own version is stored
    /// as the version the last run was, the notes are cleared and the slice that
    /// carries neither is pushed. A run that never named its version has nothing
    /// to store, and answers the slice it holds.
    ///
    /// The About pane's read on demand draws the SAME modal (T5, S9, D6) and
    /// dismisses itself through this same command, so the state says which kind of
    /// notes are up: an update run's are stored as S5 asks, and a read on demand
    /// is only cleared, because a manual view is not an update run and must leave
    /// the startup step exactly as it found it.
    pub fn store_last_run_version(&self) -> Result<ViewState, String> {
        self.accepting_work()?;
        let emit = self.emitter();
        match self.holder.dismiss_notes() {
            Some(view) => {
                emit_view(&emit, &view)?;
                Ok(view)
            }
            None => Ok(self.holder.view()),
        }
    }

    /// The About pane's "What is new in this version" (T5, S9, D6): one read of
    /// the running version's notes, off the window's thread, exactly as the
    /// Settings snapshot's reads are, so a slow or absent release server never
    /// holds the page.
    ///
    /// The address and the fetcher are the ones the startup step uses (the same
    /// `latest.json`), and the version is this run's own: nothing about it comes
    /// from the page. A result of `Shown` means the notes already reached
    /// `ViewState.whats_new` and the modal is up; `Unavailable` is the one quiet
    /// line the pane draws instead.
    pub async fn show_whats_new(
        &self,
        endpoint: Option<&str>,
        fetch: Fetcher,
    ) -> Result<WhatsNewRead, String> {
        self.accepting_work()?;
        let holder = Arc::clone(&self.holder);
        let emit = self.emitter();
        let endpoint = endpoint.map(str::to_owned);
        tauri::async_runtime::spawn_blocking(move || {
            read_whats_new(&holder, &emit, endpoint.as_deref(), fetch.as_ref())
        })
        .await
        .map_err(|error| format!("the notes could not be read: {error}"))?
    }

    /// Opens a visible terminal window on one of the jobs the desk hands to the
    /// shell (0.1.12, S1, S2, T2, T3): the profiles screen, its login or logout,
    /// or its own update. It is a COMMAND, like `open_link`: no intent folds and
    /// nothing of the slice changes, so no push follows it.
    ///
    /// Every action runs `gentle-shell` through the resolved launcher with the
    /// home flags this run's children get. The refusal (and the missing launcher)
    /// reaches the button that asked.
    pub async fn open_terminal(&self, action: TerminalActionView) -> Result<(), String> {
        self.accepting_work()?;
        let language = self.holder.language();
        crate::terminal::open(language, action, &self.settings.paths.home_args)
    }

    /// The automatic check of this run (S3): once, when the app opens, and never
    /// on the thread that draws. The endpoint is kept so a later "Check again"
    /// - the Settings dialog's own load - reads the same manifest.
    ///
    /// This is the STARTUP pass (0.8.0 settings-polish S2, S3): it does not offer
    /// the version the user skipped, and a check that learned nothing says
    /// nothing at all.
    pub fn start_updates(&self, desk_endpoint: Option<&str>) {
        *lock(&self.desk_endpoint) = desk_endpoint.map(str::to_owned);
        self.run_update_check(self.emitter());
    }

    /// The explicit extensions check of this run (packages-status T4, S7): pi's
    /// own update check over the chat the gate names, run once, on a thread of its
    /// own.
    ///
    /// It is what the Updates pane's "Comprobar de nuevo" asks, and the same check
    /// the bridge runs by itself while no check has answered yet
    /// ([`AppStateHolder::note_child_ready`]). It never runs on the window's
    /// thread, never inside the Settings load, and never with no chat: the gate
    /// ([`asking_chat`]) then asks nothing and starts nothing.
    pub fn check_packages(&self) {
        start_packages_check(&self.holder, &self.pump, &self.emitter());
    }

    /// The Usage view's dedicated read: ONLY the shell's usage sources, over
    /// the in-memory cache.
    ///
    /// A fresh cached reading answers without running anything (`force`
    /// bypasses it for "Check again"); an expired or forced read runs the
    /// sources' own script off the window's thread. A failed refresh answers the
    /// previous good reading when one is cached, and the failure itself only
    /// when there is none. Nothing here touches the packages, updates, general
    /// or auth panes.
    pub async fn usage_snapshot(&self, force: bool) -> Result<UsageView, String> {
        self.accepting_work()?;
        let files = Arc::clone(&self.settings.files);
        let agent = self.settings.paths.agent.clone();
        let node = Arc::clone(&self.settings.node);
        let language = self.holder.language();
        let cache = Arc::clone(&self.usage_cache);
        tauri::async_runtime::spawn_blocking(move || {
            read_usage(
                &files,
                agent.as_deref(),
                &node,
                &cache,
                force,
                gentle_runtime::clock::now_ms(),
                language,
            )
        })
        .await
        .map_err(|error| format!("the usage snapshot could not run: {error}"))
    }

    /// The same read with the clock named by the caller: how tests drive the
    /// TTL rules without sleeping.
    pub fn usage_snapshot_at(&self, force: bool, now_ms: u64) -> UsageView {
        read_usage(
            &self.settings.files,
            self.settings.paths.agent.as_deref(),
            &self.settings.node,
            &self.usage_cache,
            force,
            now_ms,
            self.holder.language(),
        )
    }

    /// Warms the Usage cache at app start on a thread of its own, the same
    /// non-blocking pattern as [`Self::start_updates`]: the first open of Uso
    /// shows the quota immediately, and startup, chats and Settings never wait
    /// on the sources' `node` run.
    pub fn start_usage_warm(&self) -> Option<std::thread::JoinHandle<()>> {
        let files = Arc::clone(&self.settings.files);
        let agent = self.settings.paths.agent.clone();
        let node = Arc::clone(&self.settings.node);
        let language = self.holder.language();
        let cache = Arc::clone(&self.usage_cache);
        std::thread::Builder::new()
            .name("usage-warm".to_owned())
            .spawn(move || {
                let _ = read_usage(
                    &files,
                    agent.as_deref(),
                    &node,
                    &cache,
                    false,
                    gentle_runtime::clock::now_ms(),
                    language,
                );
            })
            .ok()
    }

    /// The Settings dialog's one read (settings-snapshot): every page's data
    /// in one object, gathered once per open and never on the window's thread.
    ///
    /// The reads are the two the panes used to run on their own - the auth
    /// store and its per-provider check, and the update check - plus the half of
    /// the slice this run already holds, which costs nothing. The Usage view
    /// reads its own dedicated cached command, so Settings never runs the usage
    /// sources. Every seam is cloned out BEFORE the load starts, so no lock is
    /// held while a file, a process or a socket is read, and the reads
    /// themselves run on a blocking worker, so the window keeps drawing.
    ///
    /// A refusal is only the load's own: a read that fails says why in its own
    /// section ([`SettingsSnapshot`] carries each one's status) and leaves the
    /// rest of the object whole.
    pub async fn settings_snapshot(&self) -> Result<SettingsSnapshot, String> {
        self.accepting_work()?;
        let view = self.holder.view();
        // The Extensions block's one read (packages-status T1, S2): an open chat's
        // own child, and nothing at all when there is no chat to ask.
        let packages = packages_probe(
            Arc::clone(&self.pump),
            view.open_chats,
            view.foreground_chat.clone(),
        );
        let reads = Reads {
            files: Arc::clone(&self.settings.files),
            auth: self.settings.paths.auth.clone(),
            probe: Arc::clone(&self.settings.probe),
            versions: Arc::clone(&self.settings.versions),
            web: Arc::clone(&self.settings.web),
            // The environment check's two bounded probes (0.9.0 general T2, S3):
            // launcher-independent and console-free, run on the blocking worker
            // that gathers the rest.
            tools: Arc::clone(&self.settings.tools),
            packages,
            desk_version: view.app_version.clone(),
            desk_manifest: lock(&self.desk_endpoint).clone(),
            language: self.holder.language(),
        };
        let config = SettingsConfig {
            theme: view.theme,
            font: view.font,
            font_size: view.font_size,
            language: view.language,
            notifications: view.notifications,
            skipped_update: view.updates.skipped,
            shell: view.shell,
            app_version: view.app_version,
            open_chats: view.open_chats,
            config_notice: view.config_notice,
        };
        // The live preferences and the config folder come from the run itself,
        // not from `SettingsConfig` (kept unchanged for its existing callers):
        // laid over the gathered snapshot below.
        let terminal_prefs = view.terminal_prefs;
        let editor_prefs = view.editor_prefs;
        let config_folder = self
            .config_path
            .as_deref()
            .and_then(crate::settings_commands::config_folder_of)
            .map(|folder| folder.display().to_string());
        tauri::async_runtime::spawn_blocking(move || settings_snapshot::gather(config, &reads))
            .await
            .map(|mut snapshot| {
                // The checked answer this run holds wins over the plain read the
                // load just made (packages-status T4, S6, S7): a plain read can
                // only ever say "not checked yet", so the dialog draws the count
                // the explicit check found. Reading it is one lock and a clone -
                // the load never waits on the long check.
                let held = self.holder.held_packages();
                snapshot.updates.packages =
                    PackagesView::checked_over(held.as_ref(), snapshot.updates.packages);
                settings_snapshot::with_preferences(
                    snapshot,
                    terminal_prefs,
                    editor_prefs,
                    config_folder,
                )
            })
            .map_err(|error| format!("the settings snapshot could not run: {error}"))
    }

    /// The check itself, on a thread of its own: the shell's version, the desk's
    /// own manifest and the shell's registry entry, gathered outside every lock
    /// and pushed when they are all in.
    ///
    /// It is the STARTUP pass only (0.8.0 settings-polish S2, S3): the Settings
    /// dialog's own load is the check the user asks for. See [`update_answer`].
    fn run_update_check(&self, emit: Emit) {
        let desk = self.holder.app_version();
        let manifest = lock(&self.desk_endpoint).clone();
        let web = Arc::clone(&self.settings.web);
        let versions = Arc::clone(&self.settings.versions);
        let skipped = self.holder.skipped_update();
        let holder = Arc::clone(&self.holder);
        let thread_emit = Arc::clone(&emit);
        // No thread to check on: the version probe and the two GETs are not moved
        // onto the thread that draws, and a pass that cannot start says nothing at
        // all, exactly like one that learned nothing (S3).
        let _ = std::thread::Builder::new()
            .name("update-check".to_owned())
            .spawn(move || {
                let checked = settings::updates_view(
                    desk.as_deref(),
                    manifest.as_deref(),
                    &web,
                    &versions,
                    holder.language(),
                    skipped.as_deref(),
                    // The instant the check finished: what the pane's last-checked
                    // line is worded from (0.8.1 settings-polish S8).
                    gentle_runtime::clock::now_ms(),
                    // This pass runs when the app opens, and the extensions read is
                    // an explicit ask only (packages-status T1, S2): a launch never
                    // asks a chat, so this slice carries no packages at all and the
                    // dialog's own load is what fills them.
                    &PackagesRead::Unasked,
                );
                if let Some(view) = update_answer(&holder, checked) {
                    push(&thread_emit, view);
                }
            });
    }
}

/// One usage read over the cache: a fresh hit answers at once, otherwise the
/// sources' script runs (the caller is already off the window's thread). A
/// successful reading replaces the cached one; a failed refresh answers the
/// previous good reading when one is held, never discarding it.
fn read_usage(
    files: &FileRead,
    agent: Option<&Path>,
    node: &crate::settings::NodeProbe,
    cache: &Mutex<UsageCache>,
    force: bool,
    now_ms: u64,
    language: Language,
) -> UsageView {
    if let Some(hit) = lock(cache).get(force, now_ms) {
        return hit;
    }
    let fresh = settings::usage_view(files, agent, node, now_ms, language);
    let mut cache = lock(cache);
    if cache.record(&fresh, now_ms) {
        fresh
    } else {
        cache.last().unwrap_or(fresh)
    }
}

/// What reads the open chat's extensions for ONE Settings load (packages-status
/// T1, S1-S5): a closure over the runtime the pump holds, bound to the chat that
/// is in front when the dialog opens.
///
/// It answers [`PackagesRead::Unasked`] - and touches NO host - while no chat is
/// open (`open_chats` is the reducer's own gate and the pane's) and while this run
/// never built a host at all: [`EventPump::runtime`] hands back the runtime it was
/// fed and never builds one, so a Settings open can never start a child, arm the
/// event thread or read the machine at launch (S2).
///
/// The id the slice carries is a chat's own text (`foreground_chat`), and the gate
/// reads it through the app's own scheme, so a fresh `new-N` chat is asked like any
/// other (T7); with a chat the runtime cannot name, another open chat is asked
/// instead of nothing.
fn packages_probe(
    pump: Arc<EventPump>,
    open_chats: u32,
    chat: Option<String>,
) -> Arc<dyn Fn() -> PackagesRead + Send + Sync> {
    Arc::new(move || match asking_chat(&pump, open_chats, chat.clone()) {
        Some((runtime, chat)) => runtime.read_packages(&chat),
        None => PackagesRead::Unasked,
    })
}

/// The chat this run may ask about its extensions, and the runtime to ask it
/// through: `None` while no chat is open and while this run never built a host.
///
/// This is the ONE gate the plain read, the dialog's load and the explicit check
/// share (packages-status T1, T4, T7). It reads the id text through the app's own
/// scheme ([`ChatId::of_text`]) - a fresh `new-N` chat included - and hands it to
/// the runtime, which names the chat the way its own child was started
/// ([`ChatRuntime::packages_chat`]): the chat in front when the host has that
/// chat, else another open chat that can answer. `None` is nothing asked,
/// nothing started and nothing touched.
fn asking_chat(
    pump: &EventPump,
    open_chats: u32,
    chat: Option<String>,
) -> Option<(Arc<gentle_runtime::chat_runtime::ChatRuntime>, ChatId)> {
    if open_chats == 0 {
        return None;
    }
    let runtime = pump.runtime()?;
    let preferred = chat.as_deref().and_then(ChatId::of_text);
    let chat = runtime.packages_chat(preferred.as_ref())?;
    Some((runtime, chat))
}

/// The explicit extensions check (packages-status T4, S7): pi's own check, run
/// once, over the chat the gate names, and the held block it becomes.
///
/// It runs on a thread of its own - the ask names the check's long deadline - and
/// never on the window's and never inside the Settings load's blocking worker, so
/// neither the frame nor an open dialog waits for it. It runs nothing when the
/// gate declines (no chat, no host): nothing is asked, nothing is started, nothing
/// is touched, and the pane keeps its honest sentence.
///
/// This is the USER's ask ("Comprobar de nuevo"), so it touches nothing of the
/// run's automatic rule: asking again is always allowed.
pub fn start_packages_check(holder: &Arc<AppStateHolder>, pump: &Arc<EventPump>, emit: &Emit) {
    let _ = spawn_packages_check(holder, pump, emit, false);
}

/// The app's own attempt (packages-status T7), started by a chat's own first
/// event: the same check, plus the one thing the user's ask does not need - its
/// outcome settles the run's retry rule
/// ([`AppStateHolder::note_packages_attempt`]).
pub fn start_automatic_packages_check(
    holder: &Arc<AppStateHolder>,
    pump: &Arc<EventPump>,
    emit: &Emit,
) {
    if spawn_packages_check(holder, pump, emit, true).is_err() {
        // No thread to run it on: nothing was asked, so this attempt must not keep
        // the run's question (an `Unasked` never answers it).
        holder.note_packages_attempt(&PackagesRead::Unasked);
    }
}

/// The check itself, on a thread of its own, for either caller. `automatic` is
/// whether what it comes to settles the run's retry rule.
fn spawn_packages_check(
    holder: &Arc<AppStateHolder>,
    pump: &Arc<EventPump>,
    emit: &Emit,
    automatic: bool,
) -> std::io::Result<()> {
    let view = holder.view();
    let pump = Arc::clone(pump);
    let holder = Arc::downgrade(holder);
    let emit = Arc::clone(emit);
    std::thread::Builder::new()
        .name("packages-check".to_owned())
        .spawn(move || {
            let read = match asking_chat(&pump, view.open_chats, view.foreground_chat) {
                Some((runtime, chat)) => runtime.check_packages(&chat),
                None => PackagesRead::Unasked,
            };
            let Some(holder) = holder.upgrade() else {
                return;
            };
            if automatic {
                holder.note_packages_attempt(&read);
            }
            note_packages(&holder, &read, &emit);
        })
        .map(|_thread| ())
}

/// What a finished explicit check does: the block it becomes is HELD as this
/// run's answer and pushed, so `ViewState.updates.packages` carries it to the
/// pane and the gear's dot without Settings being open (S7).
///
/// One push either way, including one a chat could not answer: the block then says
/// the read could not run, which is what the pane draws.
fn note_packages(holder: &AppStateHolder, read: &PackagesRead, emit: &Emit) {
    let view = holder.note_packages(read);
    push(emit, view);
}

/// What a finished check pushes: `None` is a startup pass with nothing to say
/// (S3: no notice, no error state, nothing user-visible), and a checked view is
/// pushed WITHOUT the version the user skipped (S2), so the pane never offers it
/// again.
///
/// The check the user asks for is the Settings dialog's own load
/// ([`Bridge::settings_snapshot`]), which reports the real state - the skipped
/// version included - because an explicit read never hides information (S2).
fn update_answer(holder: &AppStateHolder, checked: UpdatesView) -> Option<ViewState> {
    if settings::updates_learned_nothing(&checked) {
        return None;
    }
    Some(holder.note_updates(settings::updates_without_skipped(checked)))
}

/// Whether the `gentle-shell` launcher resolves on this machine right now.
fn launcher_resolves() -> bool {
    gentle_backend::launcher::resolve(&gentle_backend::launcher::LauncherEnv::from_process())
        .is_ok()
}

/// What follows an install, whoever ran it: the outcome reaches the install state
/// machine as it stands, and only a SUCCESSFUL one re-probes the launcher, because
/// that is the one case where the launcher may now be there. The install screen
/// would otherwise stay up until the user pressed "Check again", right after an
/// install that had just worked (S4). A failure says nothing about the machine, so
/// nothing is probed and the view keeps claiming what it knew. Answers the slice to
/// push.
pub fn after_install(
    holder: &AppStateHolder,
    outcome: Result<(), String>,
    probe: &dyn Fn() -> bool,
) -> ViewState {
    let installed = outcome.is_ok();
    holder.finish_install(outcome);
    if installed {
        holder.recheck_launcher(probe);
    }
    holder.push_view()
}

/// What follows the fetch: the notes to push, or this run's version stored and the
/// slice that carries no notes (S3, S5). `None` only for a run that never named
/// its version, which the step does before it fetches anything.
fn after_fetch(holder: &AppStateHolder, decision: Decision) -> Option<ViewState> {
    match decision {
        Decision::Show { version, notes } => Some(holder.note_whats_new(version, notes)),
        Decision::Store => holder.store_last_run_version(),
    }
}

/// The one quiet line the About pane draws when a read on demand of this
/// version's notes brought none (T5, S9, D6), worded where it is produced: the
/// shell holds the language and the reason, so the page draws a string.
fn unreadable(language: Language, reason: whats_new::Missing) -> String {
    match reason {
        whats_new::Missing::Unreachable => messages::whats_new_unreadable(language).to_owned(),
        whats_new::Missing::AnotherVersion => {
            messages::whats_new_another_version(language).to_owned()
        }
        whats_new::Missing::NoText => messages::whats_new_no_text(language).to_owned(),
    }
}

/// One read on demand of the RUNNING version's notes (T5, S9, D6): the About
/// pane's button, with the fetch run inline on the caller's thread.
///
/// The command hands it to a blocking worker, and a windowless test calls it with
/// a recorder where the window would be, so the version rule, the push and the
/// slice are proved without one. The rules themselves are pure and live in
/// `gentle_runtime::whats_new` (`on_demand`): a manifest of another version is
/// never shown as this one's, and every failure is one short reason.
///
/// This is NOT the startup step: no run is detected, nothing is stored, and the
/// notes are recorded as a read on demand, so their dismissal only clears them.
pub fn read_whats_new(
    holder: &AppStateHolder,
    emit: &Emit,
    endpoint: Option<&str>,
    fetch: &(dyn Fn(&str) -> Result<Latest, String> + Send + Sync),
) -> Result<WhatsNewRead, String> {
    let language = holder.language();
    // A run that never named its version has none to read notes for, and a build
    // that names no release server has nowhere to read them: neither is a fetch
    // that failed, and both are a read that could not happen.
    let Some(version) = holder.app_version() else {
        return Ok(WhatsNewRead::Unavailable(
            messages::whats_new_unreadable(language).to_owned(),
        ));
    };
    let Some(endpoint) = endpoint else {
        return Ok(WhatsNewRead::Unavailable(
            messages::whats_new_unreadable(language).to_owned(),
        ));
    };
    match whats_new::on_demand(fetch(endpoint), &version) {
        whats_new::OnDemand::Notes(notes) => {
            emit_view(emit, &holder.note_whats_new_on_demand(version, notes))?;
            Ok(WhatsNewRead::Shown)
        }
        whats_new::OnDemand::Missing(reason) => {
            Ok(WhatsNewRead::Unavailable(unreadable(language, reason)))
        }
    }
}

/// A bridge with nothing run yet: the same one [`Bridge::new`] builds.
impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not leave the
/// close unarmed or unreadable for the rest of the run.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// What runs the shared commands of the reducer: the session list's pass and
/// the message Copy here, and nothing for the one that belongs to the one-child
/// shell (a send to the child this app does not use).
///
/// `sessions` is `None` in a test that only exercises the clipboard: the list's
/// branch then answers nothing, and the copy branch is the one under test.
pub fn command_sink(
    sessions: Option<Arc<SessionsService>>,
    clipboard: Arc<dyn Clipboard>,
) -> CommandSink {
    Arc::new(move |command| match command {
        Command::RefreshSessions => {
            if let Some(sessions) = sessions.as_ref() {
                sessions.request();
            }
        }
        // Never on the thread that folded the intent, and never under a lock:
        // the write happens on a thread of its own (`clipboard`).
        Command::CopyToClipboard(text) => {
            clipboard::copy_off_thread(Arc::clone(&clipboard), text);
        }
        Command::Send(_) => {}
    })
}

/// Runs the per-chat commands one fold asked for, one worker thread per chat
/// command, because a child takes seconds to start and a write to it blocks.
/// Never waits for one: each outcome folds back through the reducer and pushes
/// the next `state-changed`.
///
/// This is the ONE runner of the per-chat commands (chat-event-commands, T1):
/// [`Bridge::run_chat_commands`] hands it the commands an intent's fold answered
/// with, and the sink [`Bridge::arm_chat_commands`] installs hands it the ones a
/// child event's fold asked for. The two paths differ in who asks, never in what
/// running a command means.
pub fn run_chat_commands(
    holder: &Arc<AppStateHolder>,
    executor: Arc<RuntimeExecutor>,
    emit: &Emit,
    commands: Vec<gentle_app::ChatCommand>,
) {
    for command in commands {
        let worker = Arc::clone(holder);
        let executor = Arc::clone(&executor);
        // The seam is `Send + Sync`, so a worker thread pushes with it and
        // no window handle is cloned anywhere.
        let emit_arc = Arc::clone(emit);
        // The worker's clone moves into the closure; the failure branch keeps
        // its own so a failed spawn still has an emit to push through.
        let emit = emit_arc.clone();
        // A thread that cannot be created never runs the command, and
        // `command` itself moves into the worker: the command names, below,
        // both the profile work slot it took (the one-in-flight cap, L18) and
        // the web answer it can no longer give.
        let unstarted = command.clone();
        // A session-mode command remembers which incarnation of its chat it
        // started in: a chat that closes and opens again is a new chat, and the
        // old child's answer may not be installed on it (composer-dock T3b, R3-001).
        let epoch = match &command {
            gentle_app::ChatCommand::SessionMode { chat, .. } => {
                Some((chat.clone(), holder.session_epoch(chat)))
            }
            _ => None,
        };
        let spawned = std::thread::Builder::new()
            .name("chat-command".to_owned())
            .spawn(move || {
                let mut ran = effects::run_one(command, executor.as_ref());
                // The session-mode answer is noted with the epoch it started in,
                // checked under the fold's own lock; the rest of the run folds
                // as every command's does.
                let answers = std::mem::take(&mut ran.session_mode);
                fold_and_push(&worker, &emit, ran);
                for (chat, change, outcome) in answers {
                    let started_in = epoch.as_ref().map(|(_, epoch)| *epoch);
                    if let Some(view) =
                        worker.note_session_mode_in(&chat, change, &outcome, started_in)
                    {
                        push(&emit, view);
                    }
                }
            });
        if let Err(error) = spawned {
            // A failed OS call is worth a log line, and neither side may be
            // left behind: the profile work slot the command took (the
            // one-in-flight cap, L18) is given back, and the web side gets the
            // failure it can draw ([`fold_spawn_failure`], L17(a), L18).
            if let Some(work) = ChatWork::of(&unstarted) {
                holder.note_chat_work_unstarted(unstarted.chat(), work);
            }
            eprintln!("chat command thread unavailable: {error}");
            fold_spawn_failure(holder, &emit_arc, &unstarted);
        }
    }
}

/// Folds what a chat command that could NOT be started leaves, and pushes it
/// (profiles-editor L17(a), L18).
///
/// A thread that cannot be created drops the command it was for, so the answer
/// can only be the fold's. The two commands the page is WAITING on answer it: a
/// read that never ran becomes the chat's unavailable view, which the tab draws
/// with its Try again, and a mode save that never ran becomes the end state of a
/// write that got no answer, which re-enables the switch and says the mode could
/// not be saved. Nothing else is drawn, no retry is made, and nothing is
/// started: the command's own chat may already be closed, where it folds
/// nothing at all.
pub fn fold_spawn_failure(
    holder: &Arc<AppStateHolder>,
    emit: &Emit,
    command: &gentle_app::ChatCommand,
) {
    let view = match command {
        gentle_app::ChatCommand::ReadChatProfile { chat } => holder.note_chat_profile_unread(chat),
        gentle_app::ChatCommand::SetChatProfileMode { chat, .. } => {
            holder.note_chat_mode_unstarted(chat)
        }
        gentle_app::ChatCommand::SetChatProfileControlledEngineering { chat, .. } => {
            holder.note_chat_controlled_unstarted(chat)
        }
        // An apply that never started applied nothing: both buttons come back
        // and one short line says why (profiles-editor T3b, L17(a)).
        gentle_app::ChatCommand::ApplyChatProfile { chat, .. } => {
            holder.note_chat_apply_unstarted(chat)
        }
        // A chain write that never ran owes the page the same answer a write that
        // got no answer gives: nothing was written, the editor is usable again, and
        // one short line says so (profiles-editor T5).
        gentle_app::ChatCommand::SetChatProfileChain { chat, .. } => {
            holder.note_chat_chain_unstarted(chat)
        }
        // An agent-row write that never ran owes the page the same answer a write
        // that got no answer gives: nothing was written, the editor is usable
        // again, and one short line says so (profiles-editor T4).
        gentle_app::ChatCommand::SetChatProfileAgent { chat, .. } => {
            holder.note_chat_agent_unstarted(chat)
        }
        // A create that never ran owes the page the same answer a write that got no
        // answer gives: nothing was written, the action is usable again, and one
        // short line says so (profile-management T1).
        gentle_app::ChatCommand::SetChatProfileNew { chat, .. } => {
            holder.note_chat_new_profile_unstarted(chat)
        }
        // A new chain that never ran owes the page the same answer a write that
        // got no answer gives: nothing was written, the action is usable again,
        // and one short line says so (profile-management T2).
        gentle_app::ChatCommand::SetChatProfileNewChain { chat, .. } => {
            holder.note_chat_new_chain_unstarted(chat)
        }
        // A rename, a duplicate or a delete that never ran owes the page the same
        // answer a write that got no answer gives: nothing was written, the
        // action is usable again, and one short line says so (profile-management
        // T3).
        gentle_app::ChatCommand::SetChatProfileRename { chat, .. } => {
            holder.note_chat_rename_unstarted(chat)
        }
        gentle_app::ChatCommand::SetChatProfileDuplicate { chat, .. } => {
            holder.note_chat_duplicate_unstarted(chat)
        }
        gentle_app::ChatCommand::SetChatProfileDelete { chat, .. } => {
            holder.note_chat_delete_unstarted(chat)
        }
        // A pin write that never ran owes the page the same answer: nothing was
        // written, the picker is usable again, and one short line says so
        // (profiles-editor T6).
        gentle_app::ChatCommand::SetChatProfilePin { chat, .. } => {
            holder.note_chat_pin_unstarted(chat)
        }
        // A session mode that never reached a child owes the page the same answer
        // a write that got no answer gives: nothing was written, the mode stays,
        // and one short line names it. A READ that never ran says nothing at all
        // (composer-dock T3b, L7).
        gentle_app::ChatCommand::SessionMode { chat, change } => {
            holder.note_session_mode_unstarted(chat, *change)
        }
        // Every other command has already answered the web side with the slice
        // its intent folded, and none of them is a slice the failure changes.
        _ => None,
    };
    if let Some(view) = view {
        push(emit, view);
    }
}

/// Folds what one command came to and pushes each step, then arms the 20 s net
/// of a fresh child against the same state and the same emit seam.
fn fold_and_push(holder: &Arc<AppStateHolder>, emit: &Emit, ran: Ran) {
    for input in ran.inputs {
        fold_input_and_deliver(holder, emit, input);
    }
    // One chat's profile configuration is the shell's own view, noted on its
    // own (profiles-editor T2b-2, L11-1). Every read of the run is
    // noted, in the order it answered (T2b-3): the last one is the view the
    // shell holds. A read that reached no store, or whose chat closed while the
    // read was in flight, notes nothing and pushes nothing (L11-4).
    for (chat, read) in ran.chat_profile {
        if let Some(view) = holder.note_chat_profile(&chat, &read) {
            push(emit, view);
        }
    }
    // One profile's mode was saved, or it was not (profiles-editor T3-mode): the
    // answer enables the switch again, says whether the mode could not be saved,
    // and installs the configuration the attempt re-read.
    for (chat, result, read) in ran.chat_mode {
        if let Some(view) = holder.note_chat_mode(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One profile's controlled-engineering switch was saved, or it was not: the
    // same answer as a mode save's, in its own notice.
    for (chat, result, read) in ran.chat_controlled {
        if let Some(view) = holder.note_chat_controlled(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One saved profile was applied, or the child is asking its own question, or
    // the answer wrote nothing and says why (profiles-editor T3b): the buttons
    // come back, the dialog is drawn verbatim, and an attempt that ran installs
    // the configuration it re-read.
    for (chat, attempt) in ran.chat_apply {
        if let Some(view) = holder.note_chat_apply(&chat, &attempt) {
            push(emit, view);
        }
    }
    // One fallback chain was saved, or it was not (profiles-editor T5): the same
    // answer as a mode save's, in the chain editor's own notice, with the
    // configuration the attempt re-read.
    for (chat, result, read) in ran.chat_chain {
        if let Some(view) = holder.note_chat_chain(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One agent row of one profile was saved, or it was not (profiles-editor
    // T4): the same answer as a chain save's, in the agent editor's own notice,
    // with the configuration the attempt re-read. A save stores and never
    // applies (S4), so nothing else follows from it.
    for (chat, result, read) in ran.chat_agent {
        if let Some(view) = holder.note_chat_agent(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One profile was created, or it was not (profile-management T1): the same
    // answer as an agent save's, in the create's own notice, with the
    // configuration the attempt re-read. A create stores and never applies (S1),
    // so nothing else follows from it.
    for (chat, result, read) in ran.chat_new_profile {
        if let Some(view) = holder.note_chat_new_profile(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One fallback chain was ADDED to a profile, or it was not (profile-management
    // T2): the same answer as a create's, in the dialog's own notice, with the
    // configuration the attempt re-read. A chain write stores and never applies
    // (S8), so nothing else follows from it.
    for (chat, result, read) in ran.chat_new_chain {
        if let Some(view) = holder.note_chat_new_chain(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One profile was renamed, duplicated or deleted, or the action stopped at
    // one of its writes (profile-management T3): the same answer as a create's,
    // in its own notice, with the configuration the attempt re-read - so the tab
    // says in one line what was done and what was not (S9).
    for (chat, result, read) in ran.chat_rename {
        if let Some(view) = holder.note_chat_rename(&chat, &result, &read) {
            push(emit, view);
        }
    }
    for (chat, result, read) in ran.chat_duplicate {
        if let Some(view) = holder.note_chat_duplicate(&chat, &result, &read) {
            push(emit, view);
        }
    }
    for (chat, result, read) in ran.chat_delete {
        if let Some(view) = holder.note_chat_delete(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One pin layer was written, or it was not (profiles-editor T6): the same
    // answer as a chain save's, in the pin editor's own notice, with the
    // configuration the attempt re-read.
    for (chat, result, read) in ran.chat_pin {
        if let Some(view) = holder.note_chat_pin(&chat, &result, &read) {
            push(emit, view);
        }
    }
    // One chat's session permission mode was read, or one change of it was
    // answered (composer-dock T3b, L7): the label draws the owner's own string,
    // and an attempt that wrote nothing keeps the mode and says its code.
    for (chat, change, outcome) in ran.session_mode {
        if let Some(view) = holder.note_session_mode(&chat, change, &outcome) {
            push(emit, view);
        }
    }
    if let Some(chat) = ran.confirm_after {
        // rdd-status S3: a fresh child's process is up, so the panel's reads go
        // out now instead of waiting for the 20 s net or the first settled
        // turn; the status popover's eye shows the real review mode as soon as
        // the child answers.
        holder.deliver_chat_commands(panel_commands(&chat, PanelRefresh::Switched));
        let holder = Arc::clone(holder);
        let emit = Arc::clone(emit);
        effects::opening_net(chat, move |input| {
            fold_input_and_deliver(&holder, &emit, input);
        });
    }
}

/// Folds one command-outcome input, pushes its slice and delivers the per-chat
/// commands the fold asked for through the same sink the child-event pump uses.
///
/// Unlike [`AppStateHolder::fold_input`] - the seed entry point, which drops the
/// fold's ordinary commands - this keeps the panel reads a `ChatOpened` asks for
/// (`get_snapshot`, `get_changes`, `get_review_mode`, `capabilities`) and every other per-chat
/// command the fold answered. The fold returns the commands without running
/// them, so this is their only runner; nothing can be delivered twice.
fn fold_input_and_deliver(holder: &AppStateHolder, emit: &Emit, input: gentle_app::Input) {
    let (view, commands) = holder.fold_event(input);
    push(emit, view);
    holder.deliver_chat_commands(commands);
}

/// The push through the installed seam, as the result an intent path answers
/// with: a walk that cannot be shown is a failed walk.
fn emit_view(emit: &Emit, view: &ViewState) -> Result<(), String> {
    emit(view)
}

/// A push whose failure is only a log line: the web side still has the
/// command's answer, so there is nothing to fall back to.
fn push(emit: &Emit, view: ViewState) {
    if let Err(error) = emit(&view) {
        eprintln!("state-changed could not be emitted: {error}");
    }
}

/// The emit seam as the [`Push`] a pump or the session list arms: the same
/// closure at each place one is installed.
fn push_via(emit: Emit) -> Push {
    Box::new(move |view| push(&emit, view))
}

/// The one push of the bridge: the typed event the web side listens on, the
/// same payload type the command returns.
pub(crate) fn emit_state(app: &AppHandle<tauri::Wry>, view: &ViewState) -> Result<(), String> {
    StateChanged(view.clone())
        .emit(app)
        .map_err(|error| error.to_string())
}

/// The one push of the Settings files' watcher: the typed event the web side
/// listens on, carrying which groups changed and no path at all.
pub(crate) fn emit_settings_files_changed(
    app: &AppHandle<tauri::Wry>,
    changed: Changed,
) -> Result<(), String> {
    SettingsFilesChanged(SettingsFilesChangedView {
        profiles: changed.profiles,
        account: changed.account,
    })
    .emit(app)
    .map_err(|error| error.to_string())
}

/// One command this slice exposes: fold the intent, push the new slice and
/// run what it asked for. The emitted event is typed through tauri-specta, so
/// the Svelte side gets the same [`ViewState`] for the return and the payload.
#[tauri::command]
#[specta::specta]
pub fn dispatch_intent(
    intent: UiIntent,
    bridge: tauri::State<'_, Bridge>,
    // Kept although the dispatch no longer needs it: the web side's binding for
    // this command is generated from what it serializes, and the handle is one
    // of Tauri's own arguments, never a payload field.
    _app: AppHandle<tauri::Wry>,
) -> Result<ViewState, String> {
    bridge.inner().dispatch(intent)
}

/// The images a drop attached, as one command: the paths are the files the user
/// dragged, and they come from Tauri's own drop event, because the webview's
/// `File` has no path. Nothing but paths travel up: the shell reads the files,
/// checks them, and answers the slice with a thumbnail's name and URL.
#[tauri::command]
#[specta::specta]
pub fn attach_images(
    paths: Vec<String>,
    bridge: tauri::State<'_, Bridge>,
    _app: AppHandle<tauri::Wry>,
) -> Result<ViewState, String> {
    bridge.inner().attach_images(&paths)
}

/// Pastes the image the clipboard holds into the foreground chat
/// (paste-screenshot T2, S1, S3): the bitmap is in the SYSTEM clipboard, so the
/// page names nothing and only the shell can read it. A clipboard holding text
/// answers `null` and nothing is pushed, because that paste is the webview's own.
#[tauri::command]
#[specta::specta]
pub fn paste_image(bridge: tauri::State<'_, Bridge>) -> Result<Option<ViewState>, String> {
    bridge.inner().paste_image()
}

/// Takes one attached image away before its send, named by the id
/// [`crate::contract::ImageView`] carried. Nothing is sent.
#[tauri::command]
#[specta::specta]
pub fn remove_image(
    id: String,
    bridge: tauri::State<'_, Bridge>,
    _app: AppHandle<tauri::Wry>,
) -> Result<ViewState, String> {
    bridge.inner().remove_image(&id)
}

/// The files the human picked for this message (design/composer-dock T4, S3):
/// the clip's one command. It answers the chosen paths as strings, and the empty
/// list for a cancelled dialog, so a cancel changes nothing on the page.
///
/// The dialog can stay open for minutes, so it runs off the window's thread and
/// under no lock, exactly as the folder picker does. The title is the web side's
/// own word for the dialog ([`Bridge`] carries no words), in the language the
/// composer is drawn in, so one dictionary names both the button and its dialog.
#[tauri::command]
#[specta::specta]
pub async fn pick_files(
    title: String,
    bridge: tauri::State<'_, Bridge>,
) -> Result<Vec<String>, String> {
    let picker = bridge.inner().file_picker();
    tauri::async_runtime::spawn_blocking(move || crate::attachments::pick(picker.as_ref(), &title))
        .await
        .map_err(|error| format!("the file dialog could not run: {error}"))
}

/// What each path the user chose or dropped is (design/composer-dock T4, R5,
/// R6): an image still travels as an image, every other file becomes a chip that
/// carries its path, and one that cannot be attached answers why.
///
/// `folder` is the foreground chat's working directory, which is what decides
/// `outside`. Nothing here sends, writes or opens a dialog: it reads the
/// metadata of the named files once and answers, so it needs no holder and no
/// lock. It runs off the window's thread because it touches the disk (a path on a
/// network drive can take a while), like every other read here.
#[tauri::command]
#[specta::specta]
pub async fn describe_attachments(
    paths: Vec<String>,
    folder: Option<String>,
) -> Vec<AttachmentView> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::attachments::describe(&paths, folder.as_deref())
    })
    .await
    .unwrap_or_default()
}

/// The dismiss of the what's-new modal (what's-new S5): store the version this run
/// runs as and clear the notes it pushed. The version is the run's own, never the
/// manifest's. It takes no argument: the page says it put the modal away, and the
/// shell is the one that knows which version it is.
#[tauri::command]
#[specta::specta]
pub fn store_last_run_version(
    bridge: tauri::State<'_, Bridge>,
    _app: AppHandle<tauri::Wry>,
) -> Result<ViewState, String> {
    bridge.inner().store_last_run_version()
}

/// The About pane's one action (T5, S9, D6): the notes of the version this run
/// RUNS as, read on demand, because the what's-new slice is a one-shot of the run
/// that follows an update and is empty on every other run.
///
/// It takes no argument: the run is the side that knows its version, and the
/// address is the endpoint the updater config names, the same `latest.json` the
/// startup step reads. The answer says what the page draws - nothing at all,
/// because the modal is up, or the one quiet line to show instead - and the fetch
/// itself runs off the window's thread.
#[tauri::command]
#[specta::specta]
pub async fn show_whats_new(
    bridge: tauri::State<'_, Bridge>,
    app: AppHandle<tauri::Wry>,
) -> Result<WhatsNewRead, String> {
    let endpoint = crate::release::endpoint(&app);
    bridge
        .inner()
        .show_whats_new(endpoint.as_deref(), crate::release::fetcher())
        .await
}

/// The Settings dialog's one read (settings-snapshot): every page's data in
/// one plain object, asked once when the dialog opens.
///
/// It takes no argument and needs no window: the gather's seams and the half of
/// the slice it carries all come from the bridge, and the answer is the same
/// shape the web side draws. Nothing of a chat travels through it (a chat's
/// profiles, session mode and images are read through that chat's own child), so
/// opening Settings never waits on a child and never starts one.
#[tauri::command]
#[specta::specta]
pub async fn settings_snapshot(
    bridge: tauri::State<'_, Bridge>,
) -> Result<SettingsSnapshot, String> {
    bridge.inner().settings_snapshot().await
}

/// The Usage view's dedicated read (usage-fast T1, S1): only the shell's usage
/// sources, answered from the bridge's in-memory cache when fresh and refreshed
/// off the window's thread when expired or forced by "Check again". It never
/// waits behind the Settings panes and never gathers them.
#[tauri::command]
#[specta::specta]
pub async fn usage_snapshot(
    bridge: tauri::State<'_, Bridge>,
    force: bool,
) -> Result<UsageView, String> {
    bridge.inner().usage_snapshot(force).await
}

/// The explicit extensions check (packages-status T4, S7): pi's own update check,
/// run once over the chat in front's own child.
///
/// It takes no argument: the bridge knows which chat is in front and which child
/// to ask. It returns the slice as it stands and does NOT wait for the check - the
/// ask names the check's own long deadline (the shell bounds its refresh at 15 s)
/// and runs on a thread of its own, so the button that asked is answered at once
/// and the result arrives as the `state-changed` push that carries it. With no
/// chat open nothing runs at all, and the pane keeps its honest sentence.
#[tauri::command]
#[specta::specta]
pub async fn check_packages(bridge: tauri::State<'_, Bridge>) -> Result<ViewState, String> {
    let bridge = bridge.inner();
    bridge.accepting_work()?;
    bridge.check_packages();
    Ok(bridge.holder.view())
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use gentle_app::{ChatCommand, ChatId, Input, Intent};
    use gentle_backend::chat_host::{ChatHost, ChatKey, Child, Limits, ManualClock, Spawner};
    use gentle_core::i18n::Language;
    use gentle_core::rpc::config_store::{self, StoreId, StoreValue};
    use gentle_runtime::chat_runtime::{
        ChatConfigRead, ChatRuntime, Outcome, PackagesRead, StoreRead,
    };

    use super::{fold_and_push, note_packages, packages_probe, Emit, Ran};
    use crate::bridge::{AppStateHolder, MAX_PACKAGES_ATTEMPTS};
    use crate::contract::{PackagesBehindView, PackagesView, ViewState};
    use crate::events::EventPump;
    use crate::settings_snapshot::{self, Reads, SettingsConfig};

    /// The cap is what bounds one app run's cost, because a single try can take
    /// the check's own long deadline.
    const _: () = assert!(MAX_PACKAGES_ATTEMPTS <= 5);

    /// A spawner that starts nothing and counts every ask: the no-launch rule is
    /// asserted by this counter staying at zero.
    struct CountingSpawner {
        spawns: Arc<AtomicUsize>,
    }

    impl Spawner for CountingSpawner {
        fn spawn(&self, _key: &ChatKey, _folder: Option<&Path>) -> std::io::Result<Box<dyn Child>> {
            self.spawns.fetch_add(1, Ordering::SeqCst);
            Err(std::io::Error::other("this test starts no child"))
        }

        fn interactive(&self) -> bool {
            true
        }
    }

    /// A pump that holds a host whose spawner starts nothing, plus that host's
    /// counter: a test proves the gate touched nothing by leaving it at zero.
    fn hosted() -> (Arc<EventPump>, Arc<ChatRuntime>, Arc<AtomicUsize>) {
        let spawns = Arc::new(AtomicUsize::new(0));
        let host = ChatHost::with_parts(
            Limits::default(),
            Arc::new(CountingSpawner {
                spawns: Arc::clone(&spawns),
            }) as Arc<dyn Spawner>,
            Arc::new(ManualClock::new()) as Arc<dyn gentle_backend::chat_host::Clock>,
        );
        let (runtime, events) = ChatRuntime::new(host);
        let runtime = Arc::new(runtime);
        let pump = Arc::new(EventPump::new(Arc::new(AppStateHolder::default())));
        pump.feed(Arc::clone(&runtime), events);
        (pump, runtime, spawns)
    }

    /// packages-status T7, S7: the chat the runtime really opened is the chat the
    /// gate names - a FRESH `new-N` chat included, which has no session file yet.
    ///
    /// This is the maintainer's 0.9.0 build: several new chats open, and the gear's
    /// dot and the block never lit because the gate read the id text as a session
    /// path only, so a chat with no file was declined and nothing was ever asked.
    #[test]
    fn a_fresh_chat_in_front_is_the_chat_its_id_text_names() {
        let (pump, runtime, spawns) = hosted();
        let fresh = ChatId::fresh();
        let opened = runtime.execute(ChatCommand::OpenProcess {
            chat: fresh.clone(),
        });
        assert!(
            matches!(opened, Outcome::OpenFailed { .. }),
            "this spawner starts no child: {opened:?}"
        );

        assert_eq!(
            super::asking_chat(&pump, 1, Some(fresh.as_str().to_owned())).map(|(_, chat)| chat),
            Some(fresh),
            "a new chat's own id text reaches the host key the runtime gave it"
        );
        assert_eq!(spawns.load(Ordering::SeqCst), 1, "only the test's own open");
    }

    /// packages-status T7: the stored form keeps asking exactly the chat it always
    /// did, so the fix costs nothing to a session that has a file.
    #[test]
    fn a_stored_chat_in_front_is_still_asked() {
        let (pump, _runtime, _spawns) = hosted();
        let stored = ChatId::of_session("/sessions/a.jsonl");

        assert_eq!(
            super::asking_chat(&pump, 1, Some(stored.as_str().to_owned())).map(|(_, chat)| chat),
            Some(stored)
        );
    }

    /// packages-status T7: the chat in front is preferred, but one the host has no
    /// key for cannot answer - the store or the runtime declined it. The gate then
    /// names ANOTHER open chat the registry can reach instead of asking nothing at
    /// all, which is what makes the check work with several chats open.
    #[test]
    fn a_front_chat_the_host_does_not_know_falls_back_to_another_open_chat() {
        let (pump, runtime, spawns) = hosted();
        let open = ChatId::fresh();
        runtime.execute(ChatCommand::OpenProcess { chat: open.clone() });
        // A first desktop request of that chat: its client is now in the
        // registry, which is what "another open chat we can ask" means.
        assert_eq!(runtime.read_packages(&open), PackagesRead::Unasked);

        assert_eq!(
            super::asking_chat(&pump, 2, Some("new-9999".to_owned())).map(|(_, chat)| chat),
            Some(open),
            "the front chat declined, so another open chat is the one asked"
        );
        assert_eq!(
            spawns.load(Ordering::SeqCst),
            1,
            "the fallback starts no child of its own"
        );
    }

    /// packages-status T7: a run with no host at all asks nothing, whatever the
    /// view says about open chats.
    #[test]
    fn a_run_with_no_host_asks_nothing() {
        let pump = Arc::new(EventPump::new(Arc::new(AppStateHolder::default())));

        assert_eq!(
            super::asking_chat(&pump, 1, Some("session:/sessions/a.jsonl".to_owned()))
                .map(|(_, chat)| chat),
            None
        );
    }

    /// packages-status T1, S2 and S3: a Settings load with no chat open asks NO
    /// host - even a host that exists - and carries the honest block as a VALUE.
    #[test]
    fn a_load_with_no_chat_open_touches_no_host_and_carries_the_honest_block() {
        // The host IS built and its runtime IS in the pump, so it is the chat gate
        // that declines - not the absence of a runtime.
        let (pump, _runtime, spawns) = hosted();

        let probe = packages_probe(
            Arc::clone(&pump),
            0,
            Some("session:/sessions/a.jsonl".to_owned()),
        );
        assert_eq!(
            probe(),
            PackagesRead::Unasked,
            "no chat open is no read at all"
        );

        let reads = Reads {
            files: Arc::new(|_path: &Path, _language: Language| Ok(None)),
            auth: None,
            probe: Arc::new(|_provider: &str, _language: Language| {
                Err("this test asks no provider".to_owned())
            }),
            versions: Arc::new(|_language: Language| Err("this test runs no probe".to_owned())),
            web: Arc::new(|_url: &str| Err("this test reaches no network".to_owned())),
            tools: Arc::new(|_tool: crate::contract::ToolKind, _language: Language| {
                crate::settings::ToolAnswer::Missing
            }),
            packages: probe,
            desk_version: None,
            desk_manifest: None,
            language: Language::En,
        };
        let config = SettingsConfig {
            theme: crate::contract::ThemeView::System,
            font: crate::contract::FontView::System,
            font_size: crate::contract::FontSizeView::S100,
            language: None,
            notifications: crate::contract::NotificationsMode::WhenUnfocused,
            skipped_update: None,
            shell: crate::contract::ShellView {
                launcher_found: false,
                install: crate::contract::InstallView::Idle,
            },
            app_version: None,
            open_chats: 0,
            config_notice: None,
        };

        let snapshot = settings_snapshot::gather(config, &reads);

        assert_eq!(
            snapshot.updates.packages,
            PackagesView::default(),
            "the honest block, as a value"
        );
        assert!(!snapshot.updates.packages.available);
        assert!(
            !snapshot.updates.packages.unknown,
            "nothing was asked, which is not a read that failed (S3)"
        );
        assert_eq!(
            spawns.load(Ordering::SeqCst),
            0,
            "a Settings load never starts a child"
        );
        assert!(
            pump.runtime().is_some(),
            "the host exists, so the gate is what declined"
        );
    }

    /// One chat's explicit check answered with `behind` extensions and `unchecked`
    /// items, as the channel's typed read carries it.
    fn checked_behind(behind: &[&str], unchecked: bool) -> PackagesRead {
        use gentle_runtime::chat_runtime::{PackagesItem, PackagesState, PackagesStatus};
        let mut items = behind
            .iter()
            .map(|name| PackagesItem {
                name: (*name).to_owned(),
                current: Some("4.9.0".to_owned()),
                state: PackagesState::UpdateAvailable,
            })
            .collect::<Vec<_>>();
        if unchecked {
            items.push(PackagesItem {
                name: "a-bridge".to_owned(),
                current: None,
                state: PackagesState::Unknown,
            });
        }
        PackagesRead::Read(PackagesStatus {
            available: true,
            items,
            truncated: false,
            checked_ms: Some(1_730_000_000_000.0),
        })
    }

    /// packages-status T4, S7: what the explicit check answered is HELD and
    /// pushed, so the pane's block AND the gear's dot read it from the slice - not
    /// only while Settings is open.
    #[test]
    fn a_finished_check_is_held_and_pushed_for_the_pane_and_the_dot() {
        let holder = Arc::new(AppStateHolder::default());
        assert_eq!(
            holder.held_packages(),
            None,
            "nothing was checked before the first check answers"
        );
        let (emit, pushed) = recorder();

        note_packages(&holder, &checked_behind(&["gentle-pi"], true), &emit);

        let slices = pushed.lock().expect("pushed mutex").clone();
        assert_eq!(slices.len(), 1, "one answer, one push");
        let block = slices[0].updates.packages.clone();
        assert!(block.available);
        assert!(!block.unknown, "the listing was read");
        assert!(block.unchecked, "S6: one item pi has not checked");
        assert_eq!(
            block.behind,
            vec![PackagesBehindView {
                name: "gentle-pi".to_owned(),
                current: Some("4.9.0".to_owned()),
            }],
            "the count the pane draws is the check's own"
        );
        assert_eq!(block.checked, Some(1_730_000_000_000.0));
        // Every LATER slice carries it too: this is the slice the gear's dot and
        // the rail read, whether or not the dialog was ever opened.
        assert_eq!(holder.view().updates.packages, block);
    }

    /// packages-status T4, S7: with no chat to ask, the check touches no host and
    /// starts no child - and holds nothing, so the pane keeps its honest sentence.
    #[test]
    fn a_check_with_no_chat_asks_no_host_and_starts_no_child() {
        let spawns = Arc::new(AtomicUsize::new(0));
        let host = ChatHost::with_parts(
            Limits::default(),
            Arc::new(CountingSpawner {
                spawns: Arc::clone(&spawns),
            }) as Arc<dyn Spawner>,
            Arc::new(ManualClock::new()) as Arc<dyn gentle_backend::chat_host::Clock>,
        );
        let (runtime, events) = ChatRuntime::new(host);
        let pump = Arc::new(EventPump::new(Arc::new(AppStateHolder::default())));
        pump.feed(Arc::new(runtime), events);
        // The gate the check shares with the plain read declines on all three: no
        // chat open, no chat in front, and a fresh chat this run cannot name a
        // session file for.
        for (open_chats, chat) in [
            (0u32, Some("session:/sessions/a.jsonl".to_owned())),
            (1, None),
            (1, Some("new-1".to_owned())),
        ] {
            assert!(
                super::asking_chat(&pump, open_chats, chat.clone()).is_none(),
                "{open_chats} open, chat {chat:?}"
            );
        }
        assert_eq!(spawns.load(Ordering::SeqCst), 0, "nothing was started");
    }

    /// packages-status T4, S7: a run that never armed a trigger starts nothing at
    /// all, and a child coming alive asks nothing.
    #[test]
    fn nothing_armed_starts_nothing() {
        let holder = Arc::new(AppStateHolder::default());

        holder.note_child_ready();

        assert!(
            holder.held_packages().is_none(),
            "no trigger, no check, nothing held"
        );
    }

    /// packages-status T7, S7: the automatic check runs until ONE check ANSWERED.
    ///
    /// The 0.9.0 rule took the run's only attempt before it knew the outcome, so
    /// a decline - a fresh chat the gate could not name, or a connect that timed
    /// out on a child still starting - meant no check ever ran in that app run.
    /// Now a decline frees the next chat's first event to try again.
    #[test]
    fn a_declined_automatic_check_is_retried_by_a_later_chats_event() {
        let holder = Arc::new(AppStateHolder::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        let reporting = Arc::clone(&holder);
        holder.arm_packages_trigger(Arc::new(move || {
            let attempt = counted.fetch_add(1, Ordering::SeqCst);
            // The first chat asked nothing; the second one answered.
            let read = if attempt == 0 {
                PackagesRead::Unasked
            } else {
                checked_behind(&["gentle-pi"], false)
            };
            reporting.note_packages_attempt(&read);
        }));

        holder.note_child_ready();
        holder.note_child_ready();
        assert_eq!(
            runs.load(Ordering::SeqCst),
            2,
            "a decline does not spend the run's check"
        );
        holder.note_child_ready();
        assert_eq!(
            runs.load(Ordering::SeqCst),
            2,
            "once a check ANSWERED, no later event asks again"
        );
    }

    /// packages-status T7: a deadline is retried (the child was not ready); a
    /// refusal is not (the shell said no, and asking again would say so again).
    #[test]
    fn a_deadline_is_retried_and_a_refusal_stops_the_run() {
        for (answer, expected) in [
            (PackagesRead::Deadline, 2),
            (PackagesRead::Refused("unsupported_method".to_owned()), 1),
        ] {
            let holder = Arc::new(AppStateHolder::default());
            let runs = Arc::new(AtomicUsize::new(0));
            let counted = Arc::clone(&runs);
            let reporting = Arc::clone(&holder);
            let answered = answer.clone();
            holder.arm_packages_trigger(Arc::new(move || {
                counted.fetch_add(1, Ordering::SeqCst);
                reporting.note_packages_attempt(&answered);
            }));

            holder.note_child_ready();
            holder.note_child_ready();

            assert_eq!(runs.load(Ordering::SeqCst), expected, "{answer:?}");
        }
    }

    /// packages-status T7: the attempts of one app run are bounded, so a shell
    /// that never answers costs a handful of long waits and no more.
    #[test]
    fn the_automatic_check_stops_at_its_attempt_cap() {
        let holder = Arc::new(AppStateHolder::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        let reporting = Arc::clone(&holder);
        holder.arm_packages_trigger(Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            reporting.note_packages_attempt(&PackagesRead::Deadline);
        }));

        for _ in 0..(MAX_PACKAGES_ATTEMPTS + 4) {
            holder.note_child_ready();
        }

        assert_eq!(
            runs.load(Ordering::SeqCst),
            MAX_PACKAGES_ATTEMPTS as usize,
            "the cap is what bounds a shell that never answers"
        );
    }

    /// packages-status T7: never two automatic checks at once. A check is in
    /// flight until it answers, and the events of the chats already open keep
    /// arriving while it runs.
    #[test]
    fn no_second_automatic_check_starts_while_one_is_in_flight() {
        let holder = Arc::new(AppStateHolder::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        holder.arm_packages_trigger(Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }));

        holder.note_child_ready();
        holder.note_child_ready();
        holder.note_child_ready();
        assert_eq!(runs.load(Ordering::SeqCst), 1, "one check at a time");

        // The running check answers "not yet": the guard is released, and the
        // next chat's first event may try again.
        holder.note_packages_attempt(&PackagesRead::Deadline);
        holder.note_child_ready();

        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    /// packages-status T7, S7: with no chat open the automatic check asks nothing
    /// and starts no child, exactly as the explicit one does.
    #[test]
    fn the_automatic_check_with_no_chat_open_asks_nothing() {
        let (pump, _runtime, spawns) = hosted();
        let holder = Arc::new(AppStateHolder::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        let gate = Arc::clone(&pump);
        let reporting = Arc::clone(&holder);
        holder.arm_packages_trigger(Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            // The gate `start_packages_check` asks first.
            assert!(
                super::asking_chat(&gate, 0, None).is_none(),
                "no chat open is nothing to ask"
            );
            reporting.note_packages_attempt(&PackagesRead::Unasked);
        }));

        holder.note_child_ready();

        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(spawns.load(Ordering::SeqCst), 0, "nothing was started");
        assert!(
            holder.held_packages().is_none(),
            "nothing was asked, so nothing is held"
        );
    }

    /// One chat's profile read, as the channel's own parser answers it: the
    /// profiles store alone is all a fold test needs to know it reached a store.
    fn read() -> ChatConfigRead {
        let value = serde_json::json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "profiles": {"team": {"worker": {"model": "p/m"}}},
        });
        let parsed =
            config_store::parse_store_value(StoreId::Profiles, &value).expect("a profile document");
        ChatConfigRead {
            profiles: StoreRead::Read(match parsed {
                StoreValue::Profiles(document) => document,
                _ => panic!("the profiles store answered"),
            }),
            ..ChatConfigRead::unasked()
        }
    }

    /// `chat` opened and confirmed: the app's open set holds it, and it is in
    /// front.
    fn opened(holder: &AppStateHolder, chat: &ChatId) {
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    }

    /// One slice recorder: the pushes of a step, in order.
    fn recorder() -> (Emit, Arc<Mutex<Vec<ViewState>>>) {
        let pushed: Arc<Mutex<Vec<ViewState>>> = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&pushed);
        let emit: Emit = Arc::new(move |view: &ViewState| {
            kept.lock().expect("pushed mutex").push(view.clone());
            Ok(())
        });
        (emit, pushed)
    }

    /// The finding R4-late-read-reinstalls-view's first order: the SAME run
    /// folds the chat's close and carries the read that answered while it was
    /// closing. The user's close already took the chat out of the open set
    /// (`Intent::CloseChat`), the host's expected `Closed` arrives in this run,
    /// and `fold_and_push` folds the inputs before it notes the read.
    #[test]
    fn a_read_that_arrives_with_the_close_of_the_same_run_installs_nothing() {
        let holder = Arc::new(AppStateHolder::default());
        let chat = ChatId::of_session("/sessions/a.jsonl");
        opened(&holder, &chat);
        holder.fold_input(Input::Intent(Intent::CloseChat(chat.clone())));
        let (emit, pushed) = recorder();

        fold_and_push(
            &holder,
            &emit,
            Ran {
                inputs: vec![Input::ChatClosed {
                    chat: chat.clone(),
                    expected: true,
                }],
                chat_profile: vec![(chat.clone(), read())],
                ..Ran::default()
            },
        );

        assert_eq!(
            pushed.lock().expect("pushed mutex").len(),
            1,
            "only the close's own slice is pushed"
        );
        // Reopening the same id is how the stale view would reappear: the row
        // opens the chat again and nothing reads it yet.
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        assert!(
            holder.view().chat_profile.is_none(),
            "the late read installed no view for the closed chat"
        );
    }

    /// The production open path: `fold_and_push` folds the `ChatOpened` a
    /// command answered through `fold_input_and_deliver`, which delivers the
    /// fold's per-chat commands to the runner sink. The panel's reads ride that
    /// delivery, including the review-mode read the status popover needs and
    /// capabilities for the job cancel control.
    #[test]
    fn the_open_command_path_delivers_the_panels_reads_including_review_mode() {
        let holder = Arc::new(AppStateHolder::default());
        let chat = ChatId::of_session("/sessions/a.jsonl");
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        let delivered: Arc<Mutex<Vec<ChatCommand>>> = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&delivered);
        holder.arm_chat_commands(Arc::new(move |commands| {
            kept.lock().expect("commands mutex").extend(commands);
        }));
        let (emit, _pushed) = recorder();

        fold_and_push(
            &holder,
            &emit,
            Ran {
                inputs: vec![Input::ChatOpened { chat: chat.clone() }],
                ..Ran::default()
            },
        );

        let commands = delivered.lock().expect("commands mutex").clone();
        let requests: Vec<serde_json::Value> = commands
            .iter()
            .filter_map(|command| {
                let ChatCommand::Send { rpc, .. } = command else {
                    return None;
                };
                let message = rpc.prompt_text()?;
                let body = message.strip_prefix("/gentle:desktop ")?;
                serde_json::from_str(body).ok()
            })
            .collect();
        let methods: Vec<&str> = requests
            .iter()
            .filter_map(|request| request["method"].as_str())
            .collect();
        assert_eq!(
            methods,
            [
                "get_snapshot",
                "get_changes",
                "get_review_mode",
                "capabilities"
            ]
        );
        assert_eq!(requests[2]["requestId"], "desk-panel-get_review_mode-1");
        assert_eq!(requests[3]["requestId"], "desk-panel-capabilities-1");
        assert_eq!(
            commands.len(),
            4,
            "the open's panel reads are delivered once each: {commands:?}"
        );
    }

    /// rdd-status S3: a fresh child's panel reads go out as soon as its process
    /// is up (`confirm_after`), not only after the 20 s net or the first settled
    /// turn, so the status popover's eye shows the real review mode without
    /// sending a message first.
    #[test]
    fn a_fresh_child_start_delivers_the_panels_reads_at_once() {
        let holder = Arc::new(AppStateHolder::default());
        let chat = ChatId::of_session("/sessions/a.jsonl");
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        let delivered: Arc<Mutex<Vec<ChatCommand>>> = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&delivered);
        holder.arm_chat_commands(Arc::new(move |commands| {
            kept.lock().expect("commands mutex").extend(commands);
        }));
        let (emit, _pushed) = recorder();

        fold_and_push(
            &holder,
            &emit,
            Ran {
                confirm_after: Some(chat.clone()),
                ..Ran::default()
            },
        );

        let commands = delivered.lock().expect("commands mutex").clone();
        let methods: Vec<String> = commands
            .iter()
            .filter_map(|command| {
                let ChatCommand::Send { rpc, .. } = command else {
                    return None;
                };
                let message = rpc.prompt_text()?;
                let body = message.strip_prefix("/gentle:desktop ")?;
                let request: serde_json::Value = serde_json::from_str(body).ok()?;
                request["method"].as_str().map(str::to_owned)
            })
            .collect();
        assert_eq!(
            methods,
            [
                "get_snapshot",
                "get_changes",
                "get_review_mode",
                "capabilities"
            ]
        );
    }

    /// The finding R4-ran-single-slot-drops-read: `Ran` carries every read one
    /// run answered, and the fold notes them in order instead of keeping only
    /// the last.
    #[test]
    fn two_reads_of_one_run_are_noted_in_order() {
        let holder = Arc::new(AppStateHolder::default());
        let first = ChatId::of_session("/sessions/a.jsonl");
        let second = ChatId::of_session("/sessions/b.jsonl");
        opened(&holder, &first);
        opened(&holder, &second);
        // The first chat is in front, so its own read is the one the slice
        // carries; the second is open behind it.
        holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
        let (emit, pushed) = recorder();

        fold_and_push(
            &holder,
            &emit,
            Ran {
                chat_profile: vec![(first.clone(), read()), (second.clone(), read())],
                ..Ran::default()
            },
        );

        let slices = pushed.lock().expect("pushed mutex").clone();
        assert_eq!(
            slices.len(),
            2,
            "each read of the run is noted and pushes its own slice"
        );
        assert_eq!(
            slices[0]
                .chat_profile
                .as_ref()
                .map(|view| view.chat_id.clone()),
            Some(first.as_str().to_owned()),
            "the first read of the run lands first"
        );
        // The second read landed after it: it is the view the shell holds, and
        // seeing it needs only the chat it belongs to in front.
        holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
        assert_eq!(
            holder.view().chat_profile.map(|view| view.chat_id),
            Some(second.as_str().to_owned()),
            "the second read of the same run was not dropped"
        );
    }
}
