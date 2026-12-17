//! Windowless tests of the in-app update runner (gentle-shell-only T3, S3):
//! captured stdout+stderr, streamed lines, launcher env additions, bounded tail,
//! honest spawn/timeout errors, single-run refusal and the pushed ViewState
//! slice. No network: every command under test is `node`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use gentle_core::i18n::Language;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::UpdateRunActionView;
use gentle_desk_lib::update_run::{CommandRun, RunResult, KEPT_LINES};

fn run(script: &str, language: Language) -> (RunResult, Vec<(String, Duration)>) {
    let start = Instant::now();
    let mut seen = Vec::new();
    let result = CommandRun::new("node", ["-e", script]).run(language, None, &mut |line| {
        seen.push((line.to_owned(), start.elapsed()));
    });
    (result, seen)
}

#[test]
fn the_runner_streams_stdout_and_stderr_lines_and_reports_success() {
    let (result, seen) = run(
        "console.log('out one'); console.error('err two'); console.log('out three');",
        Language::En,
    );

    let lines: Vec<&str> = seen.iter().map(|(line, _)| line.as_str()).collect();
    assert!(lines.contains(&"out one"), "{lines:?}");
    assert!(lines.contains(&"err two"), "{lines:?}");
    assert!(lines.contains(&"out three"), "{lines:?}");
    assert_eq!(result.exit_code, Some(0));
    assert!(result.error.is_none(), "{:?}", result.error);
    assert!(!result.truncated);
}

#[test]
fn the_runner_streams_lines_while_the_command_is_still_running() {
    let start = Instant::now();
    let mut seen: Vec<(String, Duration)> = Vec::new();
    let script =
        "console.log('first'); setTimeout(() => { console.log('second'); process.exit(0); }, 700);";
    let result = CommandRun::new("node", ["-e", script]).run(Language::En, None, &mut |line| {
        seen.push((line.to_owned(), start.elapsed()));
    });

    assert_eq!(result.exit_code, Some(0));
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert_eq!(seen[0].0, "first");
    assert_eq!(seen[1].0, "second");
    let gap = seen[1].1.saturating_sub(seen[0].1);
    assert!(
        gap >= Duration::from_millis(400),
        "the first line arrived at {:?} and the second at {:?}",
        seen[0].1,
        seen[1].1
    );
}

#[test]
fn the_runner_applies_env_additions_to_the_child() {
    let existing = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = vec![PathBuf::from("C:/bundled/node")];
    dirs.extend(std::env::split_paths(&existing));
    let path = std::env::join_paths(dirs).expect("a PATH can be built");
    let script = "console.log('prefix=' + process.env.npm_config_prefix); \
                  console.log('extra=' + process.env.UPDATE_RUN_TEST); \
                  console.log('path=' + process.env.PATH.split(require('path').delimiter)[0]);";
    let mut seen = Vec::new();
    let result = CommandRun::new("node", ["-e", script])
        .with_env(vec![
            ("PATH".into(), path),
            ("npm_config_prefix".into(), "C:/bundled/app".into()),
            ("UPDATE_RUN_TEST".into(), "yes".into()),
        ])
        .run(Language::En, None, &mut |line| seen.push(line.to_owned()));

    assert_eq!(result.exit_code, Some(0));
    assert!(
        seen.iter().any(|line| line == "prefix=C:/bundled/app"),
        "{seen:?}"
    );
    assert!(seen.iter().any(|line| line == "extra=yes"), "{seen:?}");
    let path_line = seen
        .iter()
        .find(|line| line.starts_with("path="))
        .expect("the script printed its PATH");
    assert!(
        path_line
            .to_lowercase()
            .replace('\\', "/")
            .contains("bundled/node"),
        "{path_line}"
    );
}

#[test]
fn a_failed_run_reports_the_exit_code_and_keeps_a_bounded_tail() {
    let count = KEPT_LINES + 25;
    let script = format!(
        "for (let i = 0; i < {count}; i++) console.log('line ' + i); \
         console.error('boom'); process.exit(3);"
    );
    let (result, seen) = run(&script, Language::En);

    assert_eq!(result.exit_code, Some(3));
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!(seen.len(), count + 1, "every line was streamed");
    assert!(result.truncated, "the kept tail is marked truncated");
    assert_eq!(result.lines.len(), KEPT_LINES);
    assert!(!result.lines.iter().any(|line| line == "line 0"));
    assert!(
        result.lines.iter().any(|line| line == "boom"),
        "the stderr line is in the tail: {:?}",
        result.lines
    );
    let expected_last = format!("line {}", count - 1);
    assert!(
        result.lines.iter().any(|line| line == &expected_last),
        "the newest stdout line survives the bounded tail"
    );
    assert_eq!(result.lines.last().map(String::as_str), Some("boom"));
}

#[test]
fn a_run_that_cannot_spawn_says_which_program_and_why() {
    let result = CommandRun::new("definitely-not-a-real-program-xyz", ["update"]).run(
        Language::En,
        None,
        &mut |_| {},
    );

    assert!(result.exit_code.is_none());
    let error = result.error.expect("a spawn failure is reported");
    assert!(error.contains("could not start"), "{error}");
    assert!(
        error.contains("definitely-not-a-real-program-xyz"),
        "{error}"
    );
}

#[test]
fn a_run_that_outstays_its_timeout_is_stopped_and_reported() {
    let start = Instant::now();
    let result = CommandRun::new("node", ["-e", "setInterval(() => {}, 1000)"])
        .with_timeout(Duration::from_millis(500))
        .run(Language::En, None, &mut |_| {});

    assert!(
        start.elapsed() < Duration::from_secs(10),
        "the timeout returned promptly"
    );
    assert!(result.exit_code.is_none());
    let error = result.error.expect("a timeout is reported");
    assert!(
        error.contains("timed out") || error.contains("stopped"),
        "{error}"
    );
}

#[test]
fn the_holder_keeps_one_run_slice_and_refuses_a_second_start() {
    let holder = AppStateHolder::default();
    assert_eq!(holder.view().update_run, None);

    let (view, _control) = holder
        .begin_update_run(
            UpdateRunActionView::Update,
            "gentle-shell update".to_owned(),
        )
        .expect("the first run starts");
    let run = view.update_run.expect("the slice is pushed");
    assert_eq!(run.action, UpdateRunActionView::Update);
    assert_eq!(run.command, "gentle-shell update");
    assert!(run.running);
    assert!(run.lines.is_empty());

    assert!(
        holder
            .begin_update_run(
                UpdateRunActionView::UpgradeShell,
                "gentle-shell upgrade".to_owned()
            )
            .is_none(),
        "a second start while one runs is refused"
    );
    assert_eq!(
        holder.view().update_run.expect("the active run").action,
        UpdateRunActionView::Update,
        "the refusal leaves the active run untouched"
    );

    let streamed = holder.update_run_line("hello".to_owned());
    assert_eq!(
        streamed.update_run.expect("slice").lines,
        vec!["hello".to_owned()]
    );

    let done = holder.finish_update_run(RunResult {
        lines: vec!["hello".to_owned(), "done".to_owned()],
        truncated: true,
        exit_code: Some(0),
        error: None,
    });
    let run = done.update_run.expect("the finished slice");
    assert!(!run.running);
    assert_eq!(run.exit_code, Some(0));
    assert!(run.truncated);
    assert_eq!(run.lines, vec!["hello".to_owned(), "done".to_owned()]);

    let cleared = holder.clear_update_run();
    assert_eq!(cleared.update_run, None);

    let (_, control) = holder
        .begin_update_run(
            UpdateRunActionView::UpdateExtensions,
            "gentle-shell update --extensions".to_owned(),
        )
        .expect("a run after clearing starts");
    assert!(!control.is_stopped());
    holder.stop_update_run();
    assert!(control.is_stopped(), "Stop asks the runner to stop");
}

#[cfg(windows)]
mod a_timed_out_run_stops_the_whole_tree {
    use std::path::Path;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use gentle_core::i18n::Language;
    use gentle_desk_lib::update_run::CommandRun;

    const TIMEOUT: Duration = Duration::from_secs(2);
    const WAIT: Duration = Duration::from_secs(10);

    const STUBBORN_TREE: &str = r#"
import { spawn } from 'node:child_process';
import { writeFileSync } from 'node:fs';
const grandchild = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore', detached: true });
writeFileSync(PIDS_FILE, JSON.stringify({ child: process.pid, grandchild: grandchild.pid }));
setInterval(() => {}, 1000);
"#;

    fn pids(file: &Path) -> (u32, u32) {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Ok(text) = std::fs::read_to_string(file) {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                    return (
                        value["child"].as_u64().unwrap() as u32,
                        value["grandchild"].as_u64().unwrap() as u32,
                    );
                }
            }
            assert!(Instant::now() < deadline, "the script never wrote its pids");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn alive(pid: u32) -> bool {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .expect("tasklist answers");
        String::from_utf8_lossy(&out.stdout).contains(&pid.to_string())
    }

    fn assert_gone(pid: u32) {
        let deadline = Instant::now() + WAIT;
        while alive(pid) {
            assert!(Instant::now() < deadline, "process {pid} is still running");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn a_timed_out_run_kills_the_tree() {
        let dir = tempfile::tempdir().unwrap();
        let pids_file = dir.path().join("pids.json");
        let script = dir.path().join("stubborn-tree.mjs");
        std::fs::write(
            &script,
            STUBBORN_TREE.replace("PIDS_FILE", &format!("{:?}", pids_file.to_string_lossy())),
        )
        .unwrap();
        let run = CommandRun::new("node", [script.into_os_string()]).with_timeout(TIMEOUT);

        let result = run.run(Language::En, None, &mut |_| {});

        let error = result.error.expect("the timeout is reported");
        assert!(
            error.contains("stopped") || error.contains("timed out"),
            "{error}"
        );
        let (child, grandchild) = pids(&pids_file);
        assert_ne!(child, grandchild);
        assert_gone(child);
        assert_gone(grandchild);
    }
}
