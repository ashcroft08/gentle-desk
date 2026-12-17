//! Windowless tests of the in-app update bridge path (gentle-shell-only T3, S3):
//! `RunUpdateAction` answers at once as running, streams lines and final status
//! through the state-changed emit seam, refuses a concurrent start honestly, and
//! `StopUpdateRun` stops the tree. `GENTLE_SHELL_BIN` points at a temp node script
//! so no real gentle-shell runs.

use std::ffi::OsString;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use gentle_desk_lib::commands::{Bridge, Emit};
use gentle_desk_lib::contract::{UiIntent, UpdateRunActionView, ViewState};

const WAIT: Duration = Duration::from_secs(10);
static ENV_LOCK: Mutex<()> = Mutex::new(());

const ISOLATED: [&str; 5] = [
    "GENTLE_SHELL_BIN",
    "GENTLE_DESK_BUNDLED_RUNTIME",
    "APPDATA",
    "LOCALAPPDATA",
    "GENTLE_SHELL_HOME",
];

struct ShellBin {
    _serial: MutexGuard<'static, ()>,
    old: Vec<(&'static str, Option<OsString>)>,
    _dir: tempfile::TempDir,
}

impl ShellBin {
    fn script(script: &str) -> Self {
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let dir = tempfile::tempdir().unwrap();
        for name in ["appdata", "localappdata", "home"] {
            std::fs::create_dir_all(dir.path().join(name)).unwrap();
        }
        let path = dir.path().join("fake-shell.mjs");
        std::fs::write(&path, script).unwrap();
        let old = ISOLATED
            .iter()
            .map(|name| (*name, std::env::var_os(name)))
            .collect();
        std::env::set_var("GENTLE_SHELL_BIN", &path);
        std::env::remove_var("GENTLE_DESK_BUNDLED_RUNTIME");
        std::env::set_var("APPDATA", dir.path().join("appdata"));
        std::env::set_var("LOCALAPPDATA", dir.path().join("localappdata"));
        std::env::set_var("GENTLE_SHELL_HOME", dir.path().join("home"));
        Self {
            _serial: serial,
            old,
            _dir: dir,
        }
    }
}

impl Drop for ShellBin {
    fn drop(&mut self) {
        for (name, value) in &self.old {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn recorder() -> (Emit, Arc<Mutex<Vec<ViewState>>>) {
    let views = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&views);
    let emit: Emit = Arc::new(move |view: &ViewState| {
        lock(&kept).push(view.clone());
        Ok(())
    });
    (emit, views)
}

fn last(views: &Arc<Mutex<Vec<ViewState>>>) -> ViewState {
    lock(views).last().cloned().expect("a slice was pushed")
}

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn an_in_app_run_streams_to_the_view_state_and_a_second_start_is_refused() {
    let _bin = ShellBin::script(
        "console.log('starting'); setTimeout(() => { console.log('finished'); process.exit(0); }, 400);",
    );
    let (emit, views) = recorder();
    let bridge = Bridge::new().with_emit(emit);

    let answer = bridge
        .dispatch(UiIntent::RunUpdateAction {
            action: UpdateRunActionView::Update,
        })
        .expect("the run starts");
    let initial = answer.update_run.expect("the run is pushed at once");
    assert_eq!(initial.action, UpdateRunActionView::Update);
    assert_eq!(initial.command, "gentle-shell update");
    assert!(initial.running);

    let refused = bridge
        .dispatch(UiIntent::RunUpdateAction {
            action: UpdateRunActionView::UpgradeShell,
        })
        .expect_err("a second run while one is active is refused");
    assert!(
        refused.to_lowercase().contains("already running"),
        "{refused}"
    );
    assert_eq!(
        last(&views).update_run.expect("active run").action,
        UpdateRunActionView::Update,
        "the refused start left the active run untouched"
    );

    let done = wait_for("the run to finish", || {
        lock(&views)
            .iter()
            .rev()
            .find(|view| view.update_run.as_ref().is_some_and(|run| !run.running))
            .cloned()
    });
    let run = done.update_run.expect("the finished slice");
    assert_eq!(run.exit_code, Some(0));
    assert!(run.error.is_none(), "{:?}", run.error);
    assert_eq!(
        run.lines,
        vec!["starting".to_owned(), "finished".to_owned()]
    );
    assert!(!run.truncated);

    bridge
        .dispatch(UiIntent::ClearUpdateRun)
        .expect("the finished run clears");
    assert_eq!(last(&views).update_run, None);
}

#[test]
fn stopping_a_running_update_stops_the_tree_and_says_so() {
    let _bin = ShellBin::script("console.log('ready'); setInterval(() => {}, 1000);");
    let (emit, views) = recorder();
    let bridge = Bridge::new().with_emit(emit);

    bridge
        .dispatch(UiIntent::RunUpdateAction {
            action: UpdateRunActionView::UpgradeShell,
        })
        .expect("the run starts");
    wait_for("the first streamed line", || {
        lock(&views).iter().rev().find_map(|view| {
            let run = view.update_run.as_ref()?;
            run.lines
                .iter()
                .any(|line| line == "ready")
                .then(|| view.clone())
        })
    });

    bridge
        .dispatch(UiIntent::StopUpdateRun)
        .expect("Stop is dispatched");
    let done = wait_for("the stopped run to reach the view", || {
        lock(&views)
            .iter()
            .rev()
            .find(|view| view.update_run.as_ref().is_some_and(|run| !run.running))
            .cloned()
    });
    let run = done.update_run.expect("the stopped slice");
    assert!(run.exit_code.is_none());
    let error = run.error.expect("the stop says why it ended");
    assert!(
        error.contains("stopped") || error.contains("detenida"),
        "{error}"
    );
    assert!(
        run.lines.iter().any(|line| line == "ready"),
        "{:?}",
        run.lines
    );
}
