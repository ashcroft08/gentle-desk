//! Windowless tests of the Usage pane's read (0.8.0 settings-polish S4: the
//! `RefreshUsage` intent is gone, so the read is driven directly, exactly as the
//! Settings dialog's one load drives it): the shell's own package located in its
//! settings, the one run of its script, and the states the pane draws.
//!
//! Every test sets its own `APPDATA`, `LOCALAPPDATA`, `PI_CODING_AGENT_DIR`,
//! `GENTLE_SHELL_HOME`, `GENTLE_PI_CONFIG_HOME` and `GENTLE_SHELL_CONFIG_HOME`,
//! so the user's own pi is never read. Node is behind a seam except for the one
//! test that runs a scratch script to echo the environment the real child gets.
//! The environment is process-global, so only one test of this file runs at a
//! time.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use gentle_core::i18n::Language;
use gentle_desk_lib::commands::Bridge;
use gentle_desk_lib::contract::{UsageProviderStatusView, UsageStatusView, UsageView};
use gentle_desk_lib::settings::{usage_view, FileRead, NodeProbe, SettingsSeams};
use gentle_desk_lib::usage_cache::{UsageCache, USAGE_TTL_MS};

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// The document the package printed on this machine, verbatim (one no-data
/// provider, two with plans, and one provider without a plan).
const DOCUMENT: &str = r#"{"schema":"pi-usage-sources/usage/v1","generatedAt":1794637790033,"sources":[{"provider":"opencode-go","status":"no-data","fetchedAt":1794637790033,"limits":[]},{"provider":"antigravity","status":"ok","fetchedAt":1794637790033,"limits":[{"name":"Gemini Models","limitReached":false,"windows":[{"label":"week","usedPercent":0,"resetAt":1795242599000,"windowSeconds":604800}]},{"name":"Claude and GPT models","limitReached":false,"windows":[{"label":"week","usedPercent":0,"resetAt":1795242599000,"windowSeconds":604800}]}]},{"provider":"commandcode","status":"ok","plan":"individual goat","fetchedAt":1794637790033,"limits":[{"name":"command code","limitReached":false,"windows":[{"label":"5h","usedPercent":4.6771898400000005,"resetAt":1794644915319,"windowSeconds":18000},{"label":"week","usedPercent":88.272975324,"resetAt":1794727272498,"windowSeconds":604800}]},{"name":"credits","limitReached":false,"windows":[{"label":"billing","usedPercent":44.13765581735515,"resetAt":1796714153000,"windowSeconds":2592000}]}]},{"provider":"claude-bridge","status":"ok","plan":"pro","fetchedAt":1794633348955,"limits":[{"name":"claude","limitReached":false,"windows":[{"label":"5h","usedPercent":21,"resetAt":1794644400000,"windowSeconds":18000},{"label":"week","usedPercent":96,"resetAt":1794794400000,"windowSeconds":604800}]}]}]}"#;

/// The shell's settings as this machine writes them, reduced to the entry that
/// matters.
const SETTINGS: &str =
    r#"{"packages":["npm:gentle-pi","git:github.com/ashcroft08/pi-usage-sources"]}"#;

/// One test's isolated world: its own app data, pi folder and config home, all
/// under a temp directory outside the worktree. Dropping it removes every
/// variable and the whole directory.
struct Harness {
    _serial: MutexGuard<'static, ()>,
    root: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let root = scratch_root();
        let agent = root.join("pi").join("agent");
        let config = root.join("config");
        for dir in [
            root.join("appdata"),
            root.join("localappdata"),
            root.join("home"),
            agent.clone(),
            config.clone(),
        ] {
            std::fs::create_dir_all(&dir).expect("the scratch directory is creatable");
        }
        std::env::set_var("APPDATA", root.join("appdata"));
        std::env::set_var("LOCALAPPDATA", root.join("localappdata"));
        std::env::set_var("GENTLE_SHELL_HOME", root.join("home"));
        std::env::set_var("PI_CODING_AGENT_DIR", &agent);
        std::env::set_var("GENTLE_PI_CONFIG_HOME", &config);
        std::env::remove_var("GENTLE_SHELL_CONFIG_HOME");
        Self {
            _serial: serial,
            root,
        }
    }

    /// The agent folder this run resolves, as the pane sees it: the home the
    /// children get (the shell home, since no home flag is passed).
    fn agent(&self) -> PathBuf {
        self.root.join("home")
    }

    /// Writes the shell's settings, the file whose package list names the
    /// sources.
    fn write_settings(&self, body: &str) {
        std::fs::write(self.agent().join("settings.json"), body)
            .expect("the scratch settings file is writable");
    }

    /// Writes the sources' script where pi checks a `git:` package out.
    fn write_script(&self) -> PathBuf {
        self.write_script_with("// the sources' headless entry point\n")
    }

    /// Writes a scratch sources script whose one provider is named after the
    /// `PI_CODING_AGENT_DIR` the child received, so the harness can read it back
    /// through the pane's own one run.
    fn write_env_script(&self) -> PathBuf {
        self.write_script_with(
            "process.stdout.write(JSON.stringify({\"schema\":\"pi-usage-sources/usage/v1\",\"generatedAt\":1794637790033,\"sources\":[{\"provider\":process.env.PI_CODING_AGENT_DIR ?? \"unset\",\"status\":\"ok\",\"fetchedAt\":1794637790033,\"limits\":[]}]}))\n",
        )
    }

    fn write_script_with(&self, body: &str) -> PathBuf {
        let dir = self
            .agent()
            .join("git")
            .join("github.com")
            .join("ashcroft08")
            .join("pi-usage-sources");
        std::fs::create_dir_all(&dir).expect("the scratch checkout is creatable");
        let script = dir.join("usage-json.ts");
        std::fs::write(&script, body).expect("the scratch script is writable");
        script
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for name in [
            "APPDATA",
            "LOCALAPPDATA",
            "GENTLE_SHELL_HOME",
            "PI_CODING_AGENT_DIR",
            "GENTLE_PI_CONFIG_HOME",
            "GENTLE_SHELL_CONFIG_HOME",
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
    std::env::temp_dir().join(format!("gentle-desk-usage-{}-{stamp}", std::process::id()))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// The real file reader the app gives the read, over this test's own home: a
/// file that is not there is no text, never a failure.
fn files() -> FileRead {
    Arc::new(
        |path: &Path, _language: Language| match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        },
    )
}

/// A run that answers `answer` and records the script it was asked to run.
fn node(answer: Result<&'static str, &'static str>, asked: &Arc<Mutex<Vec<String>>>) -> NodeProbe {
    let asked = Arc::clone(asked);
    Arc::new(move |script: &std::path::Path, _language: Language| {
        lock(&asked).push(script.display().to_string());
        answer.map(str::to_owned).map_err(str::to_owned)
    })
}

/// The pane's slice for this harness, read once exactly as the dialog's load
/// reads it.
fn read(harness: &Harness, node: &NodeProbe) -> UsageView {
    usage_view(
        &files(),
        Some(&harness.agent()),
        node,
        gentle_runtime::clock::now_ms(),
        Language::En,
    )
}

#[test]
fn the_sources_reach_the_pane() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    let script = harness.write_script();
    let asked = Arc::new(Mutex::new(Vec::new()));

    let view = read(&harness, &node(Ok(DOCUMENT), &asked));

    assert_eq!(view.status, UsageStatusView::Installed);
    assert_eq!(
        lock(&asked).len(),
        1,
        "one run of the read, and only with the locator's own script"
    );
    assert_eq!(
        std::path::Path::new(&lock(&asked)[0]),
        script,
        "the run is the checkout pi made under the agent home"
    );

    let names: Vec<&str> = view
        .providers
        .iter()
        .map(|provider| provider.provider.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["opencode-go", "antigravity", "commandcode", "claude-bridge"]
    );
    assert_eq!(
        view.providers[0].status,
        UsageProviderStatusView::NoData,
        "a provider without credentials is no data, never 0%"
    );
    assert_eq!(view.providers[2].plan.as_deref(), Some("individual goat"));
    assert_eq!(view.providers[3].limits[0].windows[1].used_percent, 96.0);
    assert!(view
        .providers
        .iter()
        .flat_map(|provider| provider.limits.iter())
        .flat_map(|limit| limit.windows.iter())
        .all(|window| window.resets_in.is_some()));
}

#[test]
fn a_shell_without_the_package_says_it_is_missing_and_runs_nothing() {
    let harness = Harness::new();
    // No settings file at all: nobody installed anything for this shell.
    let asked = Arc::new(Mutex::new(Vec::new()));
    let node = node(Ok(DOCUMENT), &asked);

    let view = read(&harness, &node);

    assert!(matches!(view.status, UsageStatusView::Missing(_)));
    assert!(view.providers.is_empty());
    assert!(
        lock(&asked).is_empty(),
        "nothing is run for a missing package"
    );

    // The checkout the entry names, but not the script: still missing.
    harness.write_settings(SETTINGS);
    let view = read(&harness, &node);
    assert!(matches!(view.status, UsageStatusView::Missing(_)));
    assert!(lock(&asked).is_empty());
}

#[test]
fn a_run_that_failed_says_why_and_draws_no_provider() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    harness.write_script();
    let asked = Arc::new(Mutex::new(Vec::new()));

    let view = read(&harness, &node(Err("node is not installed"), &asked));

    assert_eq!(
        view.status,
        UsageStatusView::Failed("node is not installed".to_owned())
    );
    assert!(view.providers.is_empty());
}

/// A minimal installed view: what a successful reading of the sources answers.
fn installed_view() -> UsageView {
    UsageView {
        status: UsageStatusView::Installed,
        providers: Vec::new(),
    }
}

/// A node probe that counts every run and answers `answer`.
fn counting_node(ran: &Arc<AtomicUsize>, answer: Result<&'static str, &'static str>) -> NodeProbe {
    let ran = Arc::clone(ran);
    Arc::new(move |_script: &Path, _language: Language| {
        ran.fetch_add(1, Ordering::SeqCst);
        answer.map(str::to_owned).map_err(str::to_owned)
    })
}

#[test]
fn the_usage_cache_is_fresh_only_inside_its_ttl_and_force_skips_it() {
    let mut cache = UsageCache::new(1_000);
    let view = installed_view();

    assert_eq!(cache.get(false, 100), None, "nothing cached yet");
    assert!(cache.record(&view, 100));
    assert_eq!(
        cache.get(false, 1_099),
        Some(view.clone()),
        "inside the TTL the cached reading answers"
    );
    assert_eq!(cache.get(false, 1_100), None, "at the TTL it expired");
    assert_eq!(
        cache.get(true, 100),
        None,
        "force bypasses a fresh cached reading"
    );
    assert_eq!(cache.get(false, 100), Some(view));
    assert_eq!(
        USAGE_TTL_MS,
        5 * 60 * 1_000,
        "the app keeps the last reading for five minutes"
    );
}

#[test]
fn the_usage_cache_ignores_a_failed_reading_and_keeps_the_last_good_one() {
    let mut cache = UsageCache::new(1_000);
    let good = installed_view();
    let failed = UsageView {
        status: UsageStatusView::Failed("node is not installed".to_owned()),
        providers: Vec::new(),
    };

    assert!(cache.record(&good, 100));
    assert!(
        !cache.record(&failed, 200),
        "a failed refresh is not recorded as a reading"
    );
    assert_eq!(cache.last(), Some(good.clone()));
    assert_eq!(cache.get(false, 200), Some(good));
}

#[test]
fn the_usage_command_caches_a_fresh_reading_and_reruns_on_force_or_expiry() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    harness.write_script();
    let ran = Arc::new(AtomicUsize::new(0));
    let bridge = Bridge::new()
        .with_settings_files(files())
        .with_node_probe(counting_node(&ran, Ok(DOCUMENT)));

    let now = 1_000_000;
    let first = bridge.usage_snapshot_at(false, now);
    assert_eq!(first.status, UsageStatusView::Installed);
    assert_eq!(ran.load(Ordering::SeqCst), 1);

    let hit = bridge.usage_snapshot_at(false, now + USAGE_TTL_MS - 1);
    assert_eq!(hit, first);
    assert_eq!(
        ran.load(Ordering::SeqCst),
        1,
        "a fresh cache hit avoids a second node run"
    );

    let forced = bridge.usage_snapshot_at(true, now);
    assert_eq!(forced.status, UsageStatusView::Installed);
    assert_eq!(ran.load(Ordering::SeqCst), 2, "force re-runs node");

    let expired = bridge.usage_snapshot_at(false, now + USAGE_TTL_MS);
    assert_eq!(expired.status, UsageStatusView::Installed);
    assert_eq!(
        ran.load(Ordering::SeqCst),
        3,
        "an expired cache re-runs node"
    );
}

#[test]
fn a_failed_usage_refresh_keeps_the_previous_good_value() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    harness.write_script();
    let ran = Arc::new(AtomicUsize::new(0));
    let fail = Arc::new(AtomicBool::new(false));
    let node: NodeProbe = {
        let ran = Arc::clone(&ran);
        let fail = Arc::clone(&fail);
        Arc::new(move |_script: &Path, _language: Language| {
            ran.fetch_add(1, Ordering::SeqCst);
            if fail.load(Ordering::SeqCst) {
                Err("node is not installed".to_owned())
            } else {
                Ok(DOCUMENT.to_owned())
            }
        })
    };
    let bridge = Bridge::new()
        .with_settings_files(files())
        .with_node_probe(node);

    let good = bridge.usage_snapshot_at(false, 1_000);
    assert_eq!(good.status, UsageStatusView::Installed);
    fail.store(true, Ordering::SeqCst);

    let kept = bridge.usage_snapshot_at(true, 1_000);
    assert_eq!(
        kept, good,
        "a failed refresh answers the previous good reading"
    );
    assert_eq!(ran.load(Ordering::SeqCst), 2, "the refresh did run node");
    let hit = bridge.usage_snapshot_at(false, 1_001);
    assert_eq!(hit, good);
    assert_eq!(
        ran.load(Ordering::SeqCst),
        2,
        "the previous good reading still sits in the cache"
    );
}

#[test]
fn start_usage_warm_gathers_once_off_the_caller_thread_and_warms_the_cache() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    harness.write_script();
    let ran = Arc::new(AtomicUsize::new(0));
    let bridge = Bridge::new()
        .with_settings_files(files())
        .with_node_probe(counting_node(&ran, Ok(DOCUMENT)));
    assert_eq!(ran.load(Ordering::SeqCst), 0);

    let warm = bridge.start_usage_warm().expect("the warm thread starts");
    warm.join().expect("the warm thread finishes");
    assert_eq!(ran.load(Ordering::SeqCst), 1, "the warm runs node once");

    let view = bridge.usage_snapshot_at(false, gentle_runtime::clock::now_ms());
    assert_eq!(view.status, UsageStatusView::Installed);
    assert_eq!(
        ran.load(Ordering::SeqCst),
        1,
        "the first open is answered by the warmed cache"
    );
}

#[test]
fn the_sources_script_runs_with_the_agent_home_the_pane_reads() {
    let harness = Harness::new();
    harness.write_settings(SETTINGS);
    harness.write_env_script();
    // The real node run, over the seams this run resolves: the child gets the
    // same agent home the pane read its settings from.
    let seams = SettingsSeams::new(None);

    let view = read(&harness, &seams.node);

    assert_eq!(view.status, UsageStatusView::Installed);
    assert_eq!(view.providers.len(), 1);
    assert_eq!(
        Path::new(&view.providers[0].provider),
        harness.agent().as_path(),
        "the script runs with PI_CODING_AGENT_DIR set to the pane's agent home"
    );
}
