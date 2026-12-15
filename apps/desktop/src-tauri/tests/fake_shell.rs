//! Process-level tests of the state bridge against the stand-in child.
//!
//! `GENTLE_SHELL_BIN` points at `tools/fake-gentle-shell/fake.mjs`, run as
//! `node <file>` by the launcher, so these tests drive the REAL bridge pieces
//! with no model, no network and no real session files:
//!
//! - [`RuntimeExecutor`] builds its own host from the process environment, and
//!   hands the tagged stream to an [`EventPump`] (`feed`) that was already
//!   given its emit step (`arm`): this is the one lazy start the bridge
//!   documents, and no other test covers the two halves meeting.
//! - A child's events travel the whole way: host, translator, pump, a fold
//!   through `AppStateHolder`, and one pushed [`ViewState`] per event.
//! - `FAKE_SHELL_LOG` proves what the client actually sent (the prompt reached
//!   the child) and what the child did (it started, and it exited).
//!
//! These tests drive the REAL `commands::Bridge`: `Bridge::new` with a recorder
//! installed where the running app pushes `state-changed` (`Emit`), and the pump
//! armed with the same recorder. The intent path, its worker threads and the
//! child's events therefore run exactly as they do behind the window, and no
//! Tauri app is ever built.
//!
//! Process note: a child started here ends when its stdin ends, and the OS
//! closes that pipe when the test binary exits, so no child outlives the run.
//! [`shutting_the_host_down_leaves_no_child_behind`] proves the shutdown path
//! end to end against a child this run started.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use gentle_app::ChatActivity;
use gentle_backend::session_rename::DiskFiles;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::chat_rename::{self, Renamed};
use gentle_desk_lib::close::{BridgeSteps, CloseFlow, Deadlines};
use gentle_desk_lib::commands::{Bridge as AppBridge, Emit};
use gentle_desk_lib::config::ConfigWriter;
use gentle_desk_lib::contract::{
    ChatActivityMark, ChatActivityView, ChatItemView, MessageRole, MessageView, NoticeActionView,
    NoticeLevel, NoticeView, UiIntent, ViewState,
};

/// Every text row of the transcript window, in order.
fn messages(view: &ViewState) -> Vec<MessageView> {
    view.items
        .iter()
        .filter_map(|item| match item {
            ChatItemView::Message(message) => Some(message.clone()),
            ChatItemView::Thinking(_) | ChatItemView::Tool(_) => None,
        })
        .collect()
}
use gentle_desk_lib::effects::RuntimeExecutor;
use gentle_desk_lib::events::EventPump;
use gentle_desk_lib::pending::PendingFolders;
use gentle_desk_lib::workspace_remove::ShellClose;

/// The stand-in child, relative to the repository root.
const FAKE: &str = "tools/fake-gentle-shell/fake.mjs";

/// Every wait of these tests: a child takes seconds to speak, never minutes.
const WAIT: Duration = Duration::from_secs(15);

/// How long the pump must stay silent after the host shuts down.
const QUIET: Duration = Duration::from_millis(500);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the workspace root is three levels above apps/desktop/src-tauri")
        .to_path_buf()
}

fn fake_shell() -> PathBuf {
    repo_root().join(FAKE)
}

/// The environment is process-global and the tests must not see each other's
/// child, so only one of them runs at a time and each gets its own tempdir.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// One test's isolated world: its own `GENTLE_SHELL_HOME`, `APPDATA`,
/// `LOCALAPPDATA`, pi folder and `FAKE_SHELL_LOG`, never the user's. Dropping it
/// removes every variable and the whole directory.
struct Harness {
    _serial: MutexGuard<'static, ()>,
    root: PathBuf,
    log: PathBuf,
}

impl Harness {
    /// `None` when `node` is missing: the stand-in cannot run, and a skip with
    /// a printed reason is better than a silent pass.
    fn new() -> Option<Self> {
        if !node_on_path() {
            eprintln!("skipping: node is not on PATH, so the fake gentle-shell cannot run");
            return None;
        }
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let root = scratch_root();
        std::fs::create_dir_all(root.join("home")).expect("the scratch home is creatable");
        std::fs::create_dir_all(root.join("localappdata"))
            .expect("the scratch LOCALAPPDATA is creatable");
        std::fs::create_dir_all(root.join("appdata")).expect("the scratch APPDATA is creatable");
        let fake = fake_shell();
        assert!(
            fake.is_file(),
            "the stand-in child is missing: {}",
            fake.display()
        );
        let log = root.join("fake.log");
        std::env::set_var("GENTLE_SHELL_BIN", &fake);
        std::env::set_var("GENTLE_SHELL_HOME", root.join("home"));
        std::env::set_var("LOCALAPPDATA", root.join("localappdata"));
        // The REAL bridge reads its config from `APPDATA` and asks whether pi is
        // there under `PI_CODING_AGENT_DIR`: both are scratch paths, so neither
        // the user's config nor their pi folder is read.
        std::env::set_var("APPDATA", root.join("appdata"));
        std::env::set_var("PI_CODING_AGENT_DIR", root.join("pi"));
        std::env::set_var("FAKE_SHELL_LOG", &log);
        Some(Self {
            _serial: serial,
            root,
            log,
        })
    }

    fn log(&self) -> &Path {
        &self.log
    }

    fn root(&self) -> &Path {
        &self.root
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for name in [
            "GENTLE_SHELL_BIN",
            "GENTLE_SHELL_HOME",
            "LOCALAPPDATA",
            "APPDATA",
            "PI_CODING_AGENT_DIR",
            "FAKE_SHELL_LOG",
        ] {
            std::env::remove_var(name);
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A fresh directory of the system tempdir, never inside the worktree.
fn scratch_root() -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "gentle-desk-fake-shell-{}-{stamp}",
        std::process::id()
    ))
}

/// Whether the launcher will find `node` on `PATH` (it looks for `node.exe` on
/// Windows, as this does).
fn node_on_path() -> bool {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

/// The REAL bridge of the app, windowless: `Bridge::new` with a recorder where
/// the app pushes `state-changed` and the pump armed with the same recorder,
/// exactly as the setup step arms both from one window handle. The slices these
/// tests read are the payloads the web side would have received, pushed through
/// the same intent path and the same worker threads.
struct Bridge {
    /// The app's own bridge: the same holder, executor, pump and config path.
    app: AppBridge,
    holder: Arc<AppStateHolder>,
    folders: Arc<PendingFolders>,
    pushed: Arc<Mutex<Vec<ViewState>>>,
}

impl Bridge {
    /// `commands::Bridge::new`, with a recorder in place of the window's emit
    /// step.
    fn runtime_executor() -> Self {
        let pushed = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&pushed);
        let emit: Emit = Arc::new(move |view: &ViewState| {
            record(&kept, view.clone());
            Ok(())
        });
        let app = AppBridge::new().with_emit(emit);
        // The child's events come back through the pump, so it is armed with
        // the SAME gate the emit step is installed in (stream-perf S1), exactly
        // as the setup step arms both: a test reads both halves of the app.
        app.pump.arm(Arc::clone(&app.gate));
        Self {
            holder: Arc::clone(&app.holder),
            folders: app.folders(),
            pushed,
            app,
        }
    }

    /// The executor and the pump of this bridge, both the concrete types the
    /// close flow needs.
    fn runtime_parts(&self) -> (Arc<RuntimeExecutor>, Arc<EventPump>) {
        (Arc::clone(&self.app.executor), Arc::clone(&self.app.pump))
    }

    /// The real intent path, on its own worker threads, with the answer
    /// unwrapped: no intent of these tests is refused while the run is open.
    fn dispatch(&self, intent: UiIntent) -> ViewState {
        self.app
            .dispatch(intent)
            .expect("an intent is accepted while the run is open")
    }

    /// Stops every live child through the executor's own shutdown, the step the
    /// close flow runs before the caches: the host here is the run's real one.
    fn stop_children(&self) {
        self.app.executor.shutdown();
    }

    /// The rename a sidebar row's inline editor sends, through the very module
    /// the `rename_session` command calls: the real disk seam, the holder's own
    /// activity rule, and the app's own Close chat as the close it hands over
    /// (the shell's `Bridge::close_first`, assembled here from the same public
    /// pieces so a windowless test runs the real close).
    fn rename(&self, chat: &str, name: &str) -> Renamed {
        let executor = Arc::clone(&self.app.executor);
        let folding = Arc::clone(&self.holder);
        let run: Arc<dyn Fn(Vec<gentle_app::ChatCommand>) + Send + Sync> =
            Arc::new(move |commands| {
                for command in commands {
                    let ran = gentle_desk_lib::effects::run_one(command, executor.as_ref());
                    for input in ran.inputs {
                        folding.fold_input(input);
                    }
                }
            });
        let close = ShellClose::new(Arc::clone(&self.holder), run);
        chat_rename::rename(
            &self.holder,
            &DiskFiles,
            self.holder.as_ref(),
            &close,
            chat,
            name,
        )
    }

    /// The pass the rename command asks for once the append landed: the session
    /// list re-reads the files and pushes the name back.
    fn refresh_sessions(&self) {
        self.app.sessions.request();
    }

    fn pushed(&self) -> Vec<ViewState> {
        lock(&self.pushed).clone()
    }
}

fn record(pushed: &Mutex<Vec<ViewState>>, view: ViewState) {
    lock(pushed).push(view);
}

/// A lock that survives a poisoned mutex: a test that failed while holding one
/// must not turn into a second failure for the next test.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Waits for what a bounded wait is about, failing the test instead of hanging.
fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "waited {WAIT:?} for {what} and it never came"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The last pushed slice a predicate holds for, newest first.
fn last_where(
    pushed: &Arc<Mutex<Vec<ViewState>>>,
    mut keep: impl FnMut(&ViewState) -> bool,
) -> Option<ViewState> {
    lock(pushed).iter().rev().find(|view| keep(view)).cloned()
}

/// The stand-in's log, one JSON object per line, as far as it is readable: a
/// line still being written is skipped, never a failure.
fn log_lines(log: &Path) -> Vec<serde_json::Value> {
    let Ok(text) = std::fs::read_to_string(log) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// The pids of the children that logged their start, in order.
fn start_pids(log: &Path) -> Vec<u64> {
    log_lines(log)
        .iter()
        .filter(|line| line["event"] == "start")
        .filter_map(|line| line["pid"].as_u64())
        .collect()
}

/// The pid of the child that received the prompt `message`, if one did.
fn prompt_pid(log: &Path, message: &str) -> Option<u64> {
    log_lines(log)
        .iter()
        .find(|line| {
            line["event"] == "command" && line["type"] == "prompt" && line["message"] == message
        })
        .and_then(|line| line["pid"].as_u64())
}

/// Whether the OS still has a process with this pid.
fn alive(pid: u64) -> bool {
    #[cfg(windows)]
    {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .expect("tasklist answers");
        String::from_utf8_lossy(&out.stdout).contains(&pid.to_string())
    }
    #[cfg(not(windows))]
    {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }
}

/// Opens a new chat the way the window does (welcome-screen T4, R2): the click
/// ALLOCATES the chat and starts nothing, and the composer's own ask - its box
/// focused for that chat, or the first key landing in it - is what starts the
/// child. Answers the id the slice named the chat with.
fn open_new_chat(bridge: &Bridge) -> String {
    let allocated = bridge.dispatch(UiIntent::OpenNewChat);
    let chat = allocated
        .foreground_chat
        .clone()
        .expect("a new chat is the foreground one");
    bridge.dispatch(UiIntent::EnsureStarted {
        chat_id: chat.clone(),
    });
    chat
}

/// Opens a new chat in `folder` the way the window does (welcome-screen T4,
/// R2): the workspace click ALLOCATES the chat, and the composer's own ask is
/// what starts its child. Answers the id the slice named the chat with.
fn open_new_chat_in(bridge: &Bridge, folder: &str) -> String {
    let allocated = bridge.dispatch(UiIntent::NewChatInWorkspace {
        path: folder.to_owned(),
    });
    let chat = allocated
        .foreground_chat
        .clone()
        .expect("a new chat is the foreground one");
    bridge.dispatch(UiIntent::EnsureStarted {
        chat_id: chat.clone(),
    });
    chat
}

/// The stored id a new chat takes once its child reports the session file it
/// created (composer-dock L12): from then on every slice names the chat by that
/// id - the row its session path is listed in, and the row the sidebar draws a
/// mark on. The path is the stand-in's own, so it is read from the pushed state,
/// never written by the test.
fn stored_id(bridge: &Bridge, fresh: &str) -> String {
    wait_for("the new chat to take its session file's id", || {
        bridge
            .holder
            .view()
            .foreground_chat
            .filter(|chat| chat.starts_with("session:"))
            .filter(|chat| chat != fresh)
    })
}

/// Whether that child logged its own exit.
fn exited(log: &Path, pid: u64) -> bool {
    log_lines(log)
        .iter()
        .any(|line| line["event"] == "exit" && line["pid"].as_u64() == Some(pid))
}

#[test]
fn an_opened_chat_reaches_the_child_and_its_echo_is_pushed() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();

    let chat = open_new_chat(&bridge);

    // The opening mark ends with the fresh child's own first event: the reply
    // to the `get_state` the executor asked for right after the start. That
    // reply can only arrive through the pump the executor fed, so this wait is
    // the arm/feed handshake meeting.
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });

    // The child's first request was `get_state`, which names the session file it
    // created: the chat is that stored chat from then on (composer-dock L12).
    let stored = stored_id(&bridge, &chat);

    bridge.dispatch(UiIntent::SendPrompt {
        text: "hello".to_owned(),
    });

    let echo = MessageView {
        id: "msg-1".to_owned(),
        role: MessageRole::Assistant,
        text: "echo: hello".to_owned(),
        streaming: false,
        error: None,
        images: Vec::new(),
    };
    let view = wait_for("the echo to be pushed and the turn to settle", || {
        last_where(&bridge.pushed, |view| {
            let carried = messages(view);
            carried.contains(&echo) && carried.len() == 2 && view.activity.is_empty()
        })
    });

    let user = MessageView {
        id: "msg-0".to_owned(),
        role: MessageRole::User,
        text: "hello".to_owned(),
        streaming: false,
        error: None,
        images: Vec::new(),
    };
    assert_eq!(view.foreground_chat.as_deref(), Some(stored.as_str()));
    assert_eq!(
        messages(&view),
        vec![user, echo],
        "the pushed slice carries the turn, oldest first"
    );
    assert_eq!(view.notices, Vec::new());
    assert_eq!(view.activity, Vec::new(), "the turn settled");

    // The pushed state followed the child event by event: the working mark the
    // child's `agent_start` sets reached a slice of its own.
    let working = ChatActivityView {
        chat_id: stored.clone(),
        activity: ChatActivityMark::Working,
    };
    assert!(
        bridge
            .pushed()
            .iter()
            .any(|view| view.activity == vec![working.clone()]),
        "no pushed slice carried the working mark"
    );

    // The prompt reached the child, and the one child that received it is the
    // one the executor started.
    let pid = wait_for("the child to log the prompt", || {
        prompt_pid(harness.log(), "hello")
    });
    assert_eq!(
        start_pids(harness.log()),
        vec![pid],
        "exactly one stand-in child ran for this test"
    );
}

#[test]
fn an_error_turn_ends_in_the_state_the_reducer_defines() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();

    let chat = open_new_chat(&bridge);
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });
    let stored = stored_id(&bridge, &chat);

    bridge.dispatch(UiIntent::SendPrompt {
        text: "error".to_owned(),
    });

    // What the reducer defines for `stopReason: "error"`: the provider's own
    // text is the message's text AND its error flag carries what the provider
    // said, so the thread can draw it as a failure (T5a). The turn ends, and the
    // extension's own `notify` that closes the stand-in's turn is a notice: the
    // next test proves its level, text and action.
    let expected = vec![
        MessageView {
            id: "msg-0".to_owned(),
            role: MessageRole::User,
            text: "error".to_owned(),
            streaming: false,
            error: None,
            images: Vec::new(),
        },
        MessageView {
            id: "msg-1".to_owned(),
            role: MessageRole::Assistant,
            text: "Provider says no.".to_owned(),
            streaming: false,
            error: Some("quota exceeded (fake)".to_owned()),
            images: Vec::new(),
        },
    ];
    let view = wait_for("the failed turn to settle", || {
        last_where(&bridge.pushed, |view| {
            messages(view) == expected && view.activity.is_empty()
        })
    });

    assert_eq!(view.foreground_chat.as_deref(), Some(stored.as_str()));
    assert_eq!(messages(&view), expected);
    assert_eq!(
        view.notices.len(),
        1,
        "the turn's notify is a notice, not a silent line: {:?}",
        view.notices
    );
    assert_eq!(view.activity, Vec::new(), "the turn settled");

    // So what failed is the stand-in's model, not the bridge: its prompt did
    // reach the child.
    let pid = wait_for("the child to log the prompt", || {
        prompt_pid(harness.log(), "error")
    });
    assert_eq!(start_pids(harness.log()), vec![pid]);
}

#[test]
fn an_error_turns_notify_reaches_the_notices_with_its_level() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();

    open_new_chat(&bridge);
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });

    bridge.dispatch(UiIntent::SendPrompt {
        text: "error".to_owned(),
    });

    // The stand-in ends its failing turn with a `warning` notify: the pushed
    // slice the web side renders carries it as a notice of that level, with the
    // extension's own text and no action, so no button is drawn that does
    // nothing.
    let expected = NoticeView {
        id: 0,
        text: "rate limit reached (fake)".to_owned(),
        level: NoticeLevel::Warning,
        action: None,
    };
    wait_for("the extension's notify to become a notice", || {
        last_where(&bridge.pushed, |view| {
            view.notices == vec![expected.clone()]
        })
    });

    // The notice outlives the turn that raised it: the settled slice, the one
    // the window draws when nothing is working, still carries it.
    let view = wait_for("the turn to settle with its notice on screen", || {
        last_where(&bridge.pushed, |view| {
            view.notices == vec![expected.clone()] && view.activity.is_empty()
        })
    });
    assert_eq!(view.notices, vec![expected]);

    // So the notice comes from the child's own line, not from a fault of the
    // bridge: that child received the prompt.
    let pid = wait_for("the child to log the prompt", || {
        prompt_pid(harness.log(), "error")
    });
    assert_eq!(start_pids(harness.log()), vec![pid]);
}

#[test]
fn shutting_the_host_down_leaves_no_child_behind() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();

    open_new_chat(&bridge);
    let pid = wait_for("the child to log its start", || {
        start_pids(harness.log()).first().copied()
    });
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });

    let pushed_before = bridge.pushed().len();
    bridge.stop_children();

    // The child is gone: the stand-in writes its own `exit` line as it ends, so
    // the proof comes from the process that stopped, not from this test.
    wait_for("the child to exit", || {
        exited(harness.log(), pid).then_some(())
    });

    // The pump folds that close - an expected stop is not a death, so it leaves
    // no notice - and then has nothing left to read.
    wait_for("the expected close to be folded", || {
        (bridge.pushed().len() > pushed_before).then_some(())
    });
    let settled = bridge.pushed().len();
    std::thread::sleep(QUIET);
    assert_eq!(
        bridge.pushed().len(),
        settled,
        "the pump kept pushing after its host shut down"
    );

    let view = bridge.holder.view();
    assert!(
        view.notices.is_empty(),
        "an expected stop: {:?}",
        view.notices
    );
    assert!(
        view.activity.is_empty(),
        "the chat is idle once its child stops: {:?}",
        view.activity
    );
}

/// Waits until the OS has no process with this pid, failing instead of hanging.
fn wait_until_gone(what: &str, pid: u64) {
    let deadline = Instant::now() + WAIT;
    while alive(pid) {
        assert!(
            Instant::now() < deadline,
            "waited {WAIT:?} for {what} ({pid}) to be gone"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A close that is bounded by short deadlines instead of the shipped ones: the
/// stand-in leaves on its own, so a test never waits for a real grace period.
fn close_deadlines() -> Deadlines {
    Deadlines {
        children: Duration::from_secs(8),
        pump: Duration::from_secs(3),
        watch: Duration::from_secs(3),
        cache: Duration::from_secs(3),
        config: Duration::from_secs(3),
    }
}

/// The close flow of this bridge, with a flag instead of the app exit.
fn close_flow(bridge: &Bridge, exited: Arc<Mutex<bool>>) -> CloseFlow {
    let (executor, pump) = bridge.runtime_parts();
    let steps = BridgeSteps::new(
        executor,
        pump,
        None,
        ConfigWriter::spawn(None),
        Box::new(move || *lock(&exited) = true),
    );
    CloseFlow::new(Arc::new(steps), close_deadlines())
}

/// Waits for the close flow to reach its last step.
fn wait_until_exited(exited: &Arc<Mutex<bool>>) {
    wait_for("the close to exit", || lock(exited).then_some(()));
}

#[test]
fn closing_stops_every_child_even_the_one_in_a_turn_that_never_ends() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();

    // Two chats, so two live children: the first is on a `slow` turn, which
    // streams until an abort and never ends by itself.
    open_new_chat(&bridge);
    wait_for("the first child to log its start", || {
        start_pids(harness.log()).first().copied()
    });
    // The child has started, but the chat is still OPENING until it answers its
    // first request, and the reducer refuses a prompt for an opening chat: send
    // the turn only once the opening phase is over (a slow runner reaches this
    // line first; the other close test waits the same way).
    wait_for("the first chat to finish opening", || {
        bridge.holder.view().activity.is_empty().then_some(())
    });
    bridge.dispatch(UiIntent::SendPrompt {
        text: "slow".to_owned(),
    });
    wait_for("the slow turn's prompt to reach its child", || {
        prompt_pid(harness.log(), "slow")
    });
    open_new_chat(&bridge);
    wait_for("the second child to log its start", || {
        (start_pids(harness.log()).len() == 2).then_some(())
    });
    let pids = start_pids(harness.log());
    assert_eq!(pids.len(), 2, "two chats started two children");

    let exited = Arc::new(Mutex::new(false));
    let flow = close_flow(&bridge, Arc::clone(&exited));
    assert!(flow.request(), "the close request starts the shutdown");
    wait_until_exited(&exited);

    // Both children are gone before the process would exit: the graceful stop
    // is the host's own (stdin first, then the process tree), and the close flow
    // waits for it, so nothing is left running behind a closed window.
    for pid in &pids {
        wait_until_gone("a chat's child", *pid);
    }
    let still: Vec<u64> = pids.iter().copied().filter(|pid| alive(*pid)).collect();
    assert!(still.is_empty(), "children left running: {still:?}");
}

#[test]
fn the_event_pump_ends_when_it_is_told_to() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();
    open_new_chat(&bridge);
    wait_for("the child to log its start", || {
        start_pids(harness.log()).first().copied()
    });
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });

    // The host keeps its event channel open for its whole life, so the pump ends
    // only because the close tells it to: this is the step the close flow runs
    // between the children and the caches.
    let (executor, pump) = bridge.runtime_parts();
    executor.stop_work();
    executor.shutdown();
    pump.stop();
    assert!(
        pump.join(Duration::from_secs(3)),
        "the pump's threads outlived the stop signal"
    );
}

#[test]
fn a_new_chat_in_a_workspace_runs_its_child_in_that_folder() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let repo = harness.root.join("workspace");
    std::fs::create_dir_all(&repo).expect("the workspace folder is creatable");
    let bridge = Bridge::runtime_executor();

    let chat = open_new_chat_in(&bridge, &repo.to_string_lossy());
    assert!(chat.starts_with("new-"), "got {chat}");

    // The stand-in reports the folder it was started in, and a child only logs
    // its start once its process is really there.
    let started = wait_for("the child to log its start", || {
        log_lines(harness.log())
            .into_iter()
            .find(|line| line["event"] == "start")
    });
    let cwd = started["cwd"]
        .as_str()
        .expect("the start line carries the folder");
    assert_eq!(
        std::fs::canonicalize(cwd).expect("the folder the child reports"),
        std::fs::canonicalize(&repo).expect("the workspace folder"),
        "the child runs in the folder of the workspace"
    );
    assert_eq!(
        start_pids(harness.log()).len(),
        1,
        "one workspace click starts one child"
    );
    assert!(
        bridge.folders.is_empty(),
        "the open consumed the folder it was given"
    );

    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });
}

#[test]
fn a_workspace_folder_that_is_gone_starts_no_child() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let gone = harness.root.join("gone");
    let bridge = Bridge::runtime_executor();

    let chat = open_new_chat_in(&bridge, &gone.to_string_lossy());

    // The host's refusal reaches the reducer as the death of the child this chat
    // asked for (phone-sessions T2, F2): one error notice naming the chat and the
    // reason the start failed, and the app's own dead-child mark - its next open
    // starts a fresh child, and a prompt to it is refused instead of being
    // appended behind a child that is not there.
    let view = wait_for("the failed open to be reported", || {
        last_where(&bridge.pushed, |view| !view.notices.is_empty())
    });
    assert_eq!(view.notices.len(), 1, "one notice for one attempt");
    assert_eq!(view.notices[0].level, NoticeLevel::Error);
    assert!(
        view.notices[0].text.contains("no folder at"),
        "the reason names the folder, got {:?}",
        view.notices[0].text
    );
    assert_eq!(
        view.activity,
        vec![ChatActivityView {
            chat_id: chat.clone(),
            activity: ChatActivityMark::Ended,
        }],
        "a failed open IS a dead child: the chat is ended, never left idle"
    );
    assert_eq!(
        view.notices[0].action,
        Some(NoticeActionView::RestartChat { chat_id: chat }),
        "and the notice carries the Restart that starts a fresh child"
    );

    // The refusal happens before any child is started, so nothing ran.
    std::thread::sleep(QUIET);
    assert!(
        start_pids(harness.log()).is_empty(),
        "a child ran for a folder that is not there"
    );
    assert!(
        bridge.folders.is_empty(),
        "the entry was taken, so it cannot leak"
    );
}

#[test]
fn an_unresolvable_launcher_is_the_runs_global_banner() {
    // The launcher is resolved on the first command that needs a child. When it
    // cannot be resolved at all, no chat can ever start, so the run says so
    // once, in the bar above everything, instead of only in that chat's notice.
    // The path does not exist, so nothing is ever spawned.
    let Some(harness) = Harness::new() else {
        return;
    };
    let missing = harness.root().join("no-such-gentle-shell");
    std::env::set_var("GENTLE_SHELL_BIN", &missing);
    let bridge = Bridge::runtime_executor();

    open_new_chat(&bridge);

    let view = wait_for("the failed open to be reported", || {
        last_where(&bridge.pushed, |view| view.fatal.is_some())
    });
    assert_eq!(
        view.fatal.as_deref(),
        Some("gentle-shell is not available"),
        "the bar says the launcher is not there, never a path or a stack"
    );
    assert!(
        view.notices
            .iter()
            .any(|notice| notice.text.contains("gentle-shell is not available")),
        "the chat that could not start still gets its own notice, as iced did"
    );
    assert!(
        start_pids(harness.log()).is_empty(),
        "a launcher that is not there starts no child"
    );
}

/// The two rows one settled `hello` turn leaves in the thread: the user's own
/// line and the stand-in's echo.
/// The thread's text rows of one slice, read from `items` (the rows travel there
/// once; the duplicated `messages` list was dropped by the push trim).
fn messages_of(view: &ViewState) -> Vec<MessageView> {
    view.items
        .iter()
        .filter_map(|item| match item {
            ChatItemView::Message(message) => Some(message.clone()),
            _ => None,
        })
        .collect()
}

fn hello_turn() -> Vec<MessageView> {
    vec![
        MessageView {
            id: "msg-0".to_owned(),
            role: MessageRole::User,
            text: "hello".to_owned(),
            streaming: false,
            error: None,
            images: Vec::new(),
        },
        MessageView {
            id: "msg-1".to_owned(),
            role: MessageRole::Assistant,
            text: "echo: hello".to_owned(),
            streaming: false,
            error: None,
            images: Vec::new(),
        },
    ]
}

/// Opens a NEW chat, sends `hello` and waits for the turn to settle, answering
/// the stored id the chat took and the slice the settled turn pushed.
fn chat_with_a_turn(bridge: &Bridge) -> (String, ViewState) {
    open_new_chat(bridge);
    wait_for("the chat's child to answer its first request", || {
        (bridge.holder.view().activity.is_empty()).then_some(())
    });
    let stored = stored_id(bridge, "new-1");
    bridge.dispatch(UiIntent::SendPrompt {
        text: "hello".to_owned(),
    });
    let settled = wait_for("the hello turn to settle", || {
        last_where(&bridge.pushed, |view| {
            messages_of(view) == hello_turn() && view.activity.is_empty()
        })
    });
    (stored, settled)
}

#[test]
fn renaming_a_chat_keeps_its_thread_on_screen() {
    // The report: «cuando renombro un chat todo su contenido se borra». The
    // rename is one `session_info` line appended to the session file, so the
    // chat's id, its thread and its working state must not move at all.
    let Some(_harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();
    let (stored, settled) = chat_with_a_turn(&bridge);
    // The row and the header send the chat id the slice carries.
    let session = stored
        .strip_prefix("session:")
        .expect("a stored chat names its session file");

    let before = bridge.pushed().len();
    let renamed = bridge.rename(&stored, "Ejemplo 1");
    assert!(renamed.written, "the append landed");
    assert_eq!(
        messages_of(&renamed.view),
        hello_turn(),
        "the rename's own slice erased the thread it renamed"
    );

    // The pass the command asks for reads the name back: the title moves, and
    // nothing else does. It folds into the holder, so the answer is read there.
    bridge.refresh_sessions();
    let view = wait_for("the renamed chat's title to arrive", || {
        let view = bridge.holder.view();
        (view.foreground_title.as_deref() == Some("Ejemplo 1")).then_some(view)
    });
    assert_eq!(
        view.foreground_chat.as_deref(),
        Some(stored.as_str()),
        "the title moved and the chat did not"
    );
    assert_eq!(
        messages_of(&view),
        hello_turn(),
        "the pass that read the new name erased the thread: {session}"
    );
    assert_eq!(
        view.items.len(),
        settled.items.len(),
        "every drawn row of the thread survived the rename"
    );
    // No push of the chat may ever carry fewer rows than the thread had: the
    // user's thread is one thing the rename cannot touch, in any order the
    // append and the pass land in.
    let after = bridge.pushed();
    for view in after.iter().skip(before) {
        if view.foreground_chat.as_deref() == Some(stored.as_str()) {
            assert!(
                messages_of(view).len() >= hello_turn().len(),
                "a push of the renamed chat lost its rows: {:?}",
                messages_of(view)
            );
        }
    }
}

#[test]
fn renaming_a_chat_while_its_turn_runs_is_refused_and_keeps_the_thread() {
    // The screenshot: a chat named by hand whose thread is empty while its
    // progress row still counts. A working chat is never renamed (the rule
    // `chat_rename` shares with delete), so neither its thread nor its working
    // mark can be lost to the append.
    let Some(_harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();
    let (stored, _settled) = chat_with_a_turn(&bridge);

    // Only the pushes this turn causes count: the turn before it left a
    // `Working` mark of its own in the recorder.
    let before = bridge.pushed().len();
    bridge.dispatch(UiIntent::SendPrompt {
        text: "slow".to_owned(),
    });
    wait_for("the slow turn's first rows", || {
        let pushed = bridge.pushed();
        pushed
            .iter()
            .skip(before)
            .rev()
            .find(|view| {
                messages_of(view).len() == 3
                    && view
                        .activity
                        .iter()
                        .any(|mark| mark.activity == ChatActivityMark::Working)
            })
            .cloned()
    });
    let working = bridge.holder.view();
    assert_eq!(
        messages_of(&working).len(),
        4,
        "the running turn's rows are on screen, the streaming one included"
    );

    let session = stored.strip_prefix("session:").expect("stored");
    assert_eq!(
        bridge.holder.session_activity(session),
        ChatActivity::Working,
        "the activity the rule reads is the mark the row draws"
    );

    let renamed = bridge.rename(&stored, "Ejemplo 1");
    assert!(!renamed.written, "a working chat is refused");
    // The refusal's own slice is the thread as it stands: the rows it had, the
    // streaming row included, and the working mark the progress row counts from.
    assert_eq!(
        messages_of(&renamed.view)
            .iter()
            .map(|message| message.id.clone())
            .collect::<Vec<_>>(),
        messages_of(&working)
            .iter()
            .map(|message| message.id.clone())
            .collect::<Vec<_>>(),
        "the refusal took the thread with it"
    );
    assert_eq!(
        renamed.view.activity, working.activity,
        "and the working mark the progress row counts from"
    );
}

#[test]
fn renaming_a_chat_the_old_build_detached_heals_it_and_stops_its_child_once() {
    // The maintainer's "Ejemplo 1": a chat the buggy build already renamed, whose
    // child is live and holding the broken chain. The repair writes an entry that
    // attaches to the last real one, and the child that loaded the broken chain is
    // closed through the app's own Close chat - an EXPECTED close, so no death
    // notice - and the next use starts a fresh child over the healed file.
    let Some(harness) = Harness::new() else {
        return;
    };
    let bridge = Bridge::runtime_executor();
    let (stored, _settled) = chat_with_a_turn(&bridge);
    let session = stored
        .strip_prefix("session:")
        .expect("a stored chat names its session file");
    let file = Path::new(session);
    let mut broken = std::fs::read_to_string(file).expect("the stand-in's session file");
    if !broken.ends_with('\n') {
        broken.push('\n');
    }
    // The line the buggy rename left: no id, no parent.
    broken.push_str("{\"type\":\"session_info\",\"name\":\"Old buggy name\"}\n");
    std::fs::write(file, &broken).expect("the session file the bug leaves behind");
    let first_pid = start_pids(harness.log())[0];

    let renamed = bridge.rename(&stored, "Ejemplo 1");

    assert!(renamed.written, "the append landed");
    assert!(renamed.healed, "the rename repaired the detached file");
    assert_eq!(
        renamed.view.foreground_chat, None,
        "the healed chat's child was closed, so it left the open set"
    );
    wait_for("the healed chat's child to stop", || {
        exited(harness.log(), first_pid).then_some(())
    });
    let view = wait_for("the expected close to be folded", || {
        let view = bridge.holder.view();
        (view.open_chats == 0).then_some(view)
    });
    assert!(
        view.notices.is_empty(),
        "an expected close is not a death: {:?}",
        view.notices
    );
    // The repair itself: the broken line is kept, and a node with an id follows it.
    let healed = std::fs::read_to_string(file).expect("the session file");
    assert!(
        healed.starts_with(&broken),
        "no existing byte was rewritten"
    );
    let appended: serde_json::Value =
        serde_json::from_str(healed.lines().last().expect("the appended line"))
            .expect("the appended line is JSON");
    assert_eq!(
        appended.get("type").and_then(|kind| kind.as_str()),
        Some("session_info")
    );
    assert_eq!(
        appended.get("name").and_then(|value| value.as_str()),
        Some("Ejemplo 1")
    );
    assert!(
        appended
            .get("id")
            .and_then(|id| id.as_str())
            .is_some_and(|id| !id.is_empty()),
        "the repaired entry is a node: {appended}"
    );

    // The next use: the chat is opened again and a FRESH child reads the healed file.
    bridge.dispatch(UiIntent::OpenChat {
        chat_id: stored.clone(),
    });
    wait_for("a fresh child for the repaired chat", || {
        (start_pids(harness.log()).len() == 2).then_some(())
    });
}
