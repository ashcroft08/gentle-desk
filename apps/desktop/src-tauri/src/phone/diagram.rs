//! D2 diagrams rendered on the phone through the computer's owned D2 CLI
//! (pwa-parity S12, T14).
//!
//! The phone cannot use the desktop's bundled D2.js WASM renderer: the phone's
//! Content-Security-Policy forbids `wasm`/eval/workers and stays unchanged. The
//! computer renders instead: a bounded worker runs the installed D2 CLI with the
//! source on stdin (never in argv), fixed arguments and a minimal environment,
//! and answers the SVG. The CLI is optional and never installed from here; a
//! missing one is the typed 424 refusal so the phone can show the install note.
//!
//! Every failure is a fixed refusal: no stderr, no OS message and no path travels
//! back. At most [`MAX_IN_FLIGHT`] renders run at once, a request past
//! [`DIAGRAM_DEADLINE`] answers the 503 busy refusal, the output is capped at
//! [`MAX_SVG_BYTES`] (over the cap is the 422 render refusal), and successful SVG
//! answers are kept in a small LRU cache of [`MAX_CACHE`] entries keyed by theme
//! and source, so a repeated block answers without spawning the CLI again.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Deserialize;

use super::refusal::Refusal;

/// How many diagrams may render at once (the same bound as workspace search):
/// a small screen shows one chat, the second covers a prefetch, and the third is
/// answered the busy refusal rather than spawning another CLI.
pub const MAX_IN_FLIGHT: usize = 2;

/// How long the request thread waits for one render before answering the 503
/// busy refusal. A healthy render is well inside this; a hung CLI cannot pin a
/// connection for ever.
pub const DIAGRAM_DEADLINE: Duration = Duration::from_secs(10);

/// How many characters one diagram source may carry (validated by the action
/// body before it reaches this cell).
pub const MAX_SOURCE_CHARS: usize = 8000;

/// How large one SVG answer may be, in bytes. Over the cap is a render failure
/// (422), never a partial diagram.
pub const MAX_SVG_BYTES: usize = 2 * 1024 * 1024;

/// How many successful renders the LRU cache holds.
pub const MAX_CACHE: usize = 16;

/// The two appearances a diagram can be drawn in, matching the desktop renderer
/// (`light` = D2 theme 0, `dark` = D2 theme 200).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagramTheme {
    Light,
    Dark,
}

impl DiagramTheme {
    /// D2's theme ID for this appearance, as the desktop's `THEME_ID` carries.
    pub fn cli_id(self) -> &'static str {
        match self {
            Self::Light => "0",
            Self::Dark => "200",
        }
    }
}

/// How one render's worker is started: the thread this module starts, or a
/// test's own spawner. `Err` is a worker that could not be had, answered as the
/// busy refusal.
pub type SpawnWorker = Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()> + Send + Sync>;

/// What one CLI invocation produced, before it becomes an SVG or a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliOutcome {
    /// The CLI exited successfully with these stdout bytes.
    Printed(Vec<u8>),
    /// The D2 CLI is not installed (or not on this process's PATH).
    Missing,
    /// The diagram was invalid, the CLI exited non-zero, or its output could not
    /// be read as a bounded UTF-8 SVG.
    Failed,
    /// The CLI could not be started for a reason other than being missing, or it
    /// outlived the deadline.
    Busy,
}

/// One D2 CLI invocation as this module shapes it: the located program, the
/// fixed arguments and the source that travels on stdin. A test's fake runner
/// receives this in place of a real process; none of its fields is user-shaped
/// except `source`, which is stdin data and never argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderCall {
    pub program: OsString,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    pub source: String,
}

/// How one render runs the CLI: the real D2 process, or a test's fake. `RenderCall`
/// is that whole invocation, so a fake never needs a real binary.
pub type Runner = Arc<dyn Fn(&RenderCall) -> CliOutcome + Send + Sync>;

/// The environment keys a D2 render child receives: enough to find a program on
/// PATH and its own temp/runtime folders, and nothing inherited that could be a
/// secret or alter the render through D2's own environment variables.
const ENV_KEEP: &[&str] = &[
    "PATH",
    "SYSTEMROOT",
    "WINDIR",
    "TEMP",
    "TMP",
    "HOME",
    "USERPROFILE",
    "LOCALAPPDATA",
    "APPDATA",
];

/// How often the bounded CLI wait looks at its child.
const POLL: Duration = Duration::from_millis(10);

/// The render cell of one run: permit bound, deadline, spawn/runner seams and the
/// LRU cache. It holds no app state; one request carries only a source and theme.
pub struct Diagram {
    spawn: Mutex<Option<SpawnWorker>>,
    runner: Mutex<Runner>,
    in_flight: AtomicUsize,
    deadline: Duration,
    cache: Mutex<VecDeque<CacheEntry>>,
}

struct CacheEntry {
    theme: DiagramTheme,
    source: String,
    svg: String,
}

impl Default for Diagram {
    fn default() -> Self {
        let runner: Runner = Arc::new(run_cli);
        Self {
            spawn: Mutex::new(None),
            runner: Mutex::new(runner),
            in_flight: AtomicUsize::new(0),
            deadline: DIAGRAM_DEADLINE,
            cache: Mutex::new(VecDeque::with_capacity(MAX_CACHE)),
        }
    }
}

/// One render in flight. Releasing it is dropping it, on whichever thread
/// finishes the render: a request that timed out never gives the slot back early,
/// because the worker still holds the child/run.
struct Permit {
    diagram: Arc<Diagram>,
    released: AtomicBool,
}

impl Permit {
    /// The slot, claimed on the request thread BEFORE a worker is started.
    fn claim(diagram: &Arc<Diagram>) -> Option<Self> {
        let mut held = diagram.in_flight.load(Ordering::SeqCst);
        loop {
            if held >= MAX_IN_FLIGHT {
                return None;
            }
            match diagram.in_flight.compare_exchange(
                held,
                held + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => {
                    return Some(Self {
                        diagram: Arc::clone(diagram),
                        released: AtomicBool::new(false),
                    })
                }
                Err(now) => held = now,
            }
        }
    }

    fn release(&self) {
        if !self.released.swap(true, Ordering::SeqCst) {
            self.diagram.in_flight.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.release();
    }
}

/// What one worker answered, before it becomes an SVG or a refusal.
enum Outcome {
    Ready(String),
    Missing,
    Failed,
    Busy,
}

impl Diagram {
    /// A cell with no test seams installed: the real thread spawner and the real
    /// D2 CLI runner.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs how a render's worker is started, for a test that needs the
    /// failure a machine out of threads gives or a deadline made observable.
    pub fn arm_spawn(&self, spawn: SpawnWorker) {
        *lock(&self.spawn) = Some(spawn);
    }

    /// Installs how a render runs the CLI, so tests never need a real `d2`
    /// binary while still seeing the exact invocation this module builds.
    pub fn arm_runner(&self, runner: Runner) {
        *lock(&self.runner) = runner;
    }

    /// How many renders are in flight right now: what the bound is made of and
    /// what a test watches to see it hold.
    pub fn in_flight(&self) -> usize {
        self.in_flight.load(Ordering::SeqCst)
    }

    /// How many cached SVG answers the cell holds right now.
    pub fn cached(&self) -> usize {
        lock(&self.cache).len()
    }

    /// Renders `source` in `theme`, answering the SVG or the typed refusal.
    ///
    /// `source` was already validated by the action body (non-blank, at most
    /// [`MAX_SOURCE_CHARS`], no control byte other than `\n\r\t`); this cell only
    /// caches and bounds the work. A cache hit answers without spawning the CLI.
    pub fn render(self: &Arc<Self>, source: &str, theme: DiagramTheme) -> Result<String, Refusal> {
        if let Some(svg) = self.cached_svg(theme, source) {
            return Ok(svg);
        }
        let Some(permit) = Permit::claim(self) else {
            return Err(Refusal::DiagramBusy);
        };
        let outcome = self.render_on_worker(source.to_owned(), theme, permit);
        match outcome {
            Outcome::Ready(svg) => {
                self.remember(theme, source.to_owned(), svg.clone());
                Ok(svg)
            }
            Outcome::Missing => Err(Refusal::DiagramMissing),
            Outcome::Failed => Err(Refusal::DiagramFailed),
            Outcome::Busy => Err(Refusal::DiagramBusy),
        }
    }

    /// A cached SVG for this exact theme and source, marked most-recently used.
    fn cached_svg(&self, theme: DiagramTheme, source: &str) -> Option<String> {
        let mut entries = lock(&self.cache);
        let index = entries
            .iter()
            .position(|entry| entry.theme == theme && entry.source == source)?;
        let entry = entries.remove(index)?;
        let svg = entry.svg.clone();
        entries.push_front(entry);
        Some(svg)
    }

    /// Remembers one successful SVG at the front of the LRU cache, evicting the
    /// oldest entry past [`MAX_CACHE`].
    fn remember(&self, theme: DiagramTheme, source: String, svg: String) {
        let mut entries = lock(&self.cache);
        if let Some(index) = entries
            .iter()
            .position(|entry| entry.theme == theme && entry.source == source)
        {
            entries.remove(index);
        }
        entries.push_front(CacheEntry { theme, source, svg });
        entries.truncate(MAX_CACHE);
    }

    /// Runs one render on a worker thread and waits [`DIAGRAM_DEADLINE`] for it.
    /// The permit travels with the worker: a request that stops waiting does not
    /// hand the slot back while the render is still running, and a worker that
    /// cannot start releases it in that branch.
    fn render_on_worker(
        self: &Arc<Self>,
        source: String,
        theme: DiagramTheme,
        permit: Permit,
    ) -> Outcome {
        let (tx, rx) = sync_channel(1);
        let permit = Arc::new(permit);
        let held = Arc::clone(&permit);
        let runner = Arc::clone(&lock(&self.runner));
        let work: Box<dyn FnOnce() + Send> = Box::new(move || {
            let _permit = held;
            let outcome = run(source, theme, runner);
            // Release the slot before answering: the caller sees in_flight() 0
            // the moment its outcome arrives (no spurious busy on the next ask).
            drop(_permit);
            let _ = tx.send(outcome);
        });
        let spawned = match lock(&self.spawn).clone() {
            Some(spawn) => spawn(work),
            None => std::thread::Builder::new()
                .name("phone-diagram".to_owned())
                .spawn(work)
                .map(|_worker| ()),
        };
        if spawned.is_err() {
            permit.release();
            return Outcome::Busy;
        }
        drop(permit);
        match rx.recv_timeout(self.deadline) {
            Ok(outcome) => outcome,
            Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => Outcome::Busy,
        }
    }
}

/// One render as the worker builds it: locate the D2 CLI with the shared rule,
/// shape only fixed arguments/minimal env, and pass the source on stdin.
fn run(source: String, theme: DiagramTheme, runner: Runner) -> Outcome {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let call = RenderCall {
        program: crate::d2_commands::d2_program(local.as_deref()),
        args: args_for(theme),
        env: minimal_env(),
        source,
    };
    match runner(&call) {
        CliOutcome::Missing => Outcome::Missing,
        CliOutcome::Failed => Outcome::Failed,
        CliOutcome::Busy => Outcome::Busy,
        CliOutcome::Printed(bytes) => {
            if bytes.is_empty() || bytes.len() > MAX_SVG_BYTES {
                return Outcome::Failed;
            }
            match String::from_utf8(bytes) {
                Ok(svg) => Outcome::Ready(svg),
                Err(_) => Outcome::Failed,
            }
        }
    }
}

/// The fixed CLI arguments for one theme: source on stdin (`-`), SVG on stdout
/// (`-`), local-file reads disabled (the diagram source is untrusted), and the
/// desktop's theme IDs (light 0, dark 200).
fn args_for(theme: DiagramTheme) -> Vec<OsString> {
    [
        "--theme",
        theme.cli_id(),
        "--stdout-format",
        "svg",
        "--allow-local-files=false",
        "--no-xml-tag",
        "-",
        "-",
    ]
    .into_iter()
    .map(OsString::from)
    .collect()
}

fn minimal_env() -> Vec<(OsString, OsString)> {
    ENV_KEEP
        .iter()
        .filter_map(|name| std::env::var_os(name).map(|value| (OsString::from(name), value)))
        .collect()
}

/// The real runner: one bounded D2 CLI process, stdin piped the source, stdout
/// capped at [`MAX_SVG_BYTES`], stderr discarded and never surfaced, no shell and
/// only [`ENV_KEEP`] inherited. A missing program is [`CliOutcome::Missing`]; a
/// non-zero exit is [`CliOutcome::Failed`]; a spawn failure or deadline is
/// [`CliOutcome::Busy`].
fn run_cli(call: &RenderCall) -> CliOutcome {
    let mut command = Command::new(&call.program);
    command
        .args(&call.args)
        .env_clear()
        .envs(call.env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    crate::settings::without_console(&mut command);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return CliOutcome::Missing,
        Err(_) => return CliOutcome::Busy,
    };

    if let Some(mut stdin) = child.stdin.take() {
        let source = call.source.as_bytes().to_vec();
        let _ = std::thread::Builder::new()
            .name("phone-diagram-write".to_owned())
            .spawn(move || {
                let _ = stdin.write_all(&source);
                let _ = stdin.flush();
            });
    }

    let stdout = child.stdout.take();
    let (tx, rx) = sync_channel::<Result<Vec<u8>, ()>>(1);
    let _ = std::thread::Builder::new()
        .name("phone-diagram-read".to_owned())
        .spawn(move || {
            let Some(mut stdout) = stdout else {
                let _ = tx.send(Err(()));
                return;
            };
            let mut out = Vec::new();
            let mut chunk = [0u8; 8192];
            loop {
                match stdout.read(&mut chunk) {
                    Ok(0) => {
                        let _ = tx.send(Ok(out));
                        return;
                    }
                    Ok(n) => {
                        if out.len().saturating_add(n) > MAX_SVG_BYTES {
                            let _ = tx.send(Err(()));
                            return;
                        }
                        out.extend_from_slice(&chunk[..n]);
                    }
                    Err(_) => {
                        let _ = tx.send(Err(()));
                        return;
                    }
                }
            }
        });

    let until = Instant::now() + DIAGRAM_DEADLINE;
    let mut read_answer: Option<Result<Vec<u8>, ()>> = None;
    let status = loop {
        if read_answer.is_none() {
            match rx.try_recv() {
                Ok(answer) => read_answer = Some(answer),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => read_answer = Some(Err(())),
            }
        }
        // Over the cap (or a broken read) is a render failure, not the busy
        // refusal: stop the child rather than wait for its own exit.
        if matches!(&read_answer, Some(Err(()))) {
            let _ = child.kill();
            let _ = child.wait();
            return CliOutcome::Failed;
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= until {
                    let _ = child.kill();
                    let _ = child.wait();
                    return CliOutcome::Busy;
                }
                std::thread::sleep(POLL);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return CliOutcome::Busy;
            }
        }
    };

    let answer = match read_answer {
        Some(answer) => answer,
        None => match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(answer) => answer,
            Err(_) => return CliOutcome::Busy,
        },
    };
    if !status.success() {
        return CliOutcome::Failed;
    }
    match answer {
        Ok(bytes) => CliOutcome::Printed(bytes),
        Err(()) => CliOutcome::Failed,
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from rendering another diagram.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Condvar;

    type HeldWork = Box<dyn FnOnce() + Send>;
    type Fake = Runner;

    #[derive(Default)]
    struct Gate {
        state: Mutex<bool>,
        ready: Condvar,
    }

    impl Gate {
        fn wait(&self) {
            let mut open = lock(&self.state);
            while !*open {
                open = self.ready.wait(open).expect("the gate");
            }
        }

        fn open(&self) {
            *lock(&self.state) = true;
            self.ready.notify_all();
        }
    }

    fn svg() -> Fake {
        Arc::new(|_call| CliOutcome::Printed(b"<svg>ok</svg>".to_vec()))
    }

    fn cell() -> Arc<Diagram> {
        Arc::new(Diagram::new())
    }

    fn until(what: &str, mut check: impl FnMut() -> bool) {
        for _ in 0..500 {
            if check() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for {what}");
    }

    #[test]
    fn the_theme_ids_and_fixed_arguments_match_the_desktop() {
        assert_eq!(DiagramTheme::Light.cli_id(), "0");
        assert_eq!(DiagramTheme::Dark.cli_id(), "200");
        for (theme, id) in [(DiagramTheme::Light, "0"), (DiagramTheme::Dark, "200")] {
            let args: Vec<String> = args_for(theme)
                .iter()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            assert_eq!(
                args,
                vec![
                    "--theme",
                    id,
                    "--stdout-format",
                    "svg",
                    "--allow-local-files=false",
                    "--no-xml-tag",
                    "-",
                    "-",
                ]
            );
        }
    }

    #[test]
    fn at_most_two_renders_run_and_the_third_is_answered_busy() {
        let cell = cell();
        cell.arm_runner(svg());
        let gate = Arc::new(Gate::default());
        let waited = Arc::clone(&gate);
        cell.arm_spawn(Arc::new(move |work| {
            let waited = Arc::clone(&waited);
            std::thread::Builder::new()
                .spawn(move || {
                    waited.wait();
                    work();
                })
                .map(|_worker| ())
        }));
        let first = {
            let cell = Arc::clone(&cell);
            std::thread::spawn(move || cell.render("a -> b", DiagramTheme::Light))
        };
        let second = {
            let cell = Arc::clone(&cell);
            std::thread::spawn(move || cell.render("c -> d", DiagramTheme::Dark))
        };
        until("two renders in flight", || cell.in_flight() == 2);

        let refused = cell.render("e -> f", DiagramTheme::Light).unwrap_err();
        assert_eq!(refused, Refusal::DiagramBusy);
        assert_eq!(refused.status(), 503);
        assert_eq!(cell.in_flight(), MAX_IN_FLIGHT, "no third slot");

        gate.open();
        assert_eq!(
            first.join().expect("the first render").expect("svg"),
            "<svg>ok</svg>"
        );
        assert_eq!(
            second.join().expect("the second render").expect("svg"),
            "<svg>ok</svg>"
        );
        until("the slots come back", || cell.in_flight() == 0);
        assert_eq!(
            cell.render("g -> h", DiagramTheme::Light)
                .expect("the bound releases"),
            "<svg>ok</svg>"
        );
        until("the last slot comes back", || cell.in_flight() == 0);
    }

    #[test]
    fn a_worker_that_dies_before_answering_answers_busy_and_releases_its_slot() {
        let cell = cell();
        cell.arm_runner(svg());
        cell.arm_spawn(Arc::new(|work| {
            std::thread::Builder::new()
                .spawn(move || drop(work))
                .map(|_| ())
        }));
        let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
        assert_eq!(error, Refusal::DiagramBusy);
        assert_eq!(error.status(), 503);
        until("the slot comes back", || cell.in_flight() == 0);
    }

    #[test]
    fn a_worker_that_cannot_start_gives_its_slot_back_and_answers_busy() {
        let cell = cell();
        cell.arm_runner(svg());
        cell.arm_spawn(Arc::new(|_work| {
            Err(std::io::Error::other("no thread to be had"))
        }));
        for _ in 0..(MAX_IN_FLIGHT + 3) {
            let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
            assert_eq!(error, Refusal::DiagramBusy);
            assert_eq!(error.status(), 503);
            assert_eq!(cell.in_flight(), 0, "the slot came back");
        }
        cell.arm_spawn(Arc::new(|work| {
            std::thread::Builder::new().spawn(work).map(|_worker| ())
        }));
        assert!(cell.render("a -> b", DiagramTheme::Light).is_ok());
        until("the slot comes back", || cell.in_flight() == 0);
    }

    #[test]
    fn a_render_past_the_deadline_is_busy_and_the_slot_returns_when_the_worker_ends() {
        let cell = Arc::new(Diagram {
            deadline: Duration::from_millis(20),
            ..Diagram::default()
        });
        cell.arm_runner(svg());
        let held: Arc<Mutex<Vec<HeldWork>>> = Arc::new(Mutex::new(Vec::new()));
        let keep = Arc::clone(&held);
        cell.arm_spawn(Arc::new(move |work| {
            keep.lock().expect("the held workers").push(work);
            Ok(())
        }));
        let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
        assert_eq!(error, Refusal::DiagramBusy);
        assert_eq!(error.status(), 503);
        assert_eq!(cell.in_flight(), 1, "the worker still holds the slot");
        held.lock().expect("the held workers").clear();
        until("the slot comes back", || cell.in_flight() == 0);
    }

    #[test]
    fn each_runner_outcome_maps_to_its_typed_refusal_and_releases_the_slot() {
        let cell = cell();
        let cases = [
            (CliOutcome::Missing, Refusal::DiagramMissing, 424),
            (CliOutcome::Failed, Refusal::DiagramFailed, 422),
            (CliOutcome::Busy, Refusal::DiagramBusy, 503),
            (
                CliOutcome::Printed(vec![b'x'; MAX_SVG_BYTES + 1]),
                Refusal::DiagramFailed,
                422,
            ),
            (CliOutcome::Printed(Vec::new()), Refusal::DiagramFailed, 422),
            (
                CliOutcome::Printed(vec![0xff, 0xfe]),
                Refusal::DiagramFailed,
                422,
            ),
        ];
        for (outcome, expected, status) in cases {
            let answer = outcome.clone();
            cell.arm_runner(Arc::new(move |_call| answer.clone()));
            let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
            assert_eq!(error, expected, "for {outcome:?}");
            assert_eq!(error.status(), status);
            assert_eq!(cell.in_flight(), 0, "the slot returned for {outcome:?}");
            assert_eq!(cell.cached(), 0, "no failure is cached");
        }
        assert_eq!(
            Refusal::DiagramMissing.reason(),
            "D2 is not installed on the computer"
        );
        assert_eq!(
            Refusal::DiagramFailed.reason(),
            "the diagram could not be rendered"
        );
        assert_eq!(
            Refusal::DiagramBusy.reason(),
            "the phone cannot draw another diagram right now"
        );
    }

    #[test]
    fn successes_are_cached_by_theme_and_source_and_the_cache_is_bounded() {
        let cell = cell();
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        cell.arm_runner(Arc::new(move |call| {
            counted.fetch_add(1, Ordering::SeqCst);
            CliOutcome::Printed(format!("<svg>{}</svg>", call.source).into_bytes())
        }));
        for _ in 0..3 {
            assert_eq!(
                cell.render("a -> b", DiagramTheme::Light).expect("svg"),
                "<svg>a -> b</svg>"
            );
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        cell.render("a -> b", DiagramTheme::Dark).expect("dark");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "a different theme runs again"
        );
        assert_eq!(cell.cached(), 2);

        for index in 0..MAX_CACHE {
            cell.render(&format!("s{index}"), DiagramTheme::Light)
                .expect("svg");
        }
        assert_eq!(cell.cached(), MAX_CACHE, "never more than the cap");
        let before = calls.load(Ordering::SeqCst);
        // Re-rendering "a -> b" after 16+ pushes must have been evicted.
        cell.render("a -> b", DiagramTheme::Light).expect("svg");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            before + 1,
            "the oldest was evicted"
        );
    }

    #[test]
    fn the_rendered_call_keeps_the_source_on_stdin_and_the_env_minimal() {
        let cell = cell();
        let seen = Arc::new(Mutex::new(None::<RenderCall>));
        let keep = Arc::clone(&seen);
        cell.arm_runner(Arc::new(move |call| {
            *keep.lock().expect("the call") = Some(call.clone());
            CliOutcome::Printed(Vec::from(b"<svg/>".as_slice()))
        }));
        let source = "a: \"ñ\" -> b\nC:\\x\\y.exe -> ../../etc/passwd\t";
        assert!(cell.render(source, DiagramTheme::Dark).is_ok());
        let call = seen.lock().expect("the call").clone().expect("a call");
        assert_eq!(call.source, source);
        let args: Vec<String> = call
            .args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[1], "200");
        assert!(!args
            .iter()
            .any(|arg| arg.contains("passwd") || arg.contains('ñ')));
        for (name, _value) in &call.env {
            let name = name.to_string_lossy().into_owned();
            assert!(ENV_KEEP.contains(&name.as_str()), "minimal env: `{name}`");
        }
    }

    #[test]
    fn the_default_runner_runs_a_real_process_and_maps_missing_and_nonzero() {
        let program = std::env::current_exe()
            .expect("the test binary is a path")
            .into_os_string();
        let list = RenderCall {
            program: program.clone(),
            args: vec![OsString::from("--list")],
            env: minimal_env(),
            source: "a -> b".to_owned(),
        };
        match run_cli(&list) {
            CliOutcome::Printed(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                assert!(text.contains(": test"), "the test list was read: {text:?}");
            }
            other => panic!("expected printed output, got {other:?}"),
        }
        let failing = RenderCall {
            args: vec![OsString::from("--this-flag-does-not-exist")],
            ..list.clone()
        };
        assert_eq!(run_cli(&failing), CliOutcome::Failed);
        let missing = RenderCall {
            program: OsString::from("gentle-desk-no-such-d2-anywhere"),
            ..list
        };
        assert_eq!(run_cli(&missing), CliOutcome::Missing);
    }
    #[test]
    fn a_finished_render_gives_its_slot_back_before_the_answer_reaches_the_caller() {
        let cell = cell();
        cell.arm_runner(Arc::new(|_call| CliOutcome::Missing));
        for _ in 0..200 {
            let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
            assert_eq!(error, Refusal::DiagramMissing);
            assert_eq!(cell.in_flight(), 0, "permit must be dropped before tx.send");
        }
    }

    #[test]
    fn a_panicking_runner_answers_busy_and_releases_its_slot() {
        let cell = cell();
        cell.arm_runner(Arc::new(|_call| -> CliOutcome { panic!("boom") }));
        let error = cell.render("a -> b", DiagramTheme::Light).unwrap_err();
        assert_eq!(error, Refusal::DiagramBusy);
        assert_eq!(error.status(), 503);
        until("the panicked worker's slot comes back", || {
            cell.in_flight() == 0
        });
        assert_eq!(cell.cached(), 0, "a panic is never cached");
    }
}
