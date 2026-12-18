//! Windowless tests of the collapse-all intent: every workspace the sidebar
//! lists is folded in one config edit, the fold is remembered in the app config
//! like one row's fold, and a config that is already fully folded is not written
//! again.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::{ConfigSnapshot, ConfigWriter};
use gentle_desk_lib::contract::UiIntent;
use gentle_runtime::app_config;

const WAIT: Duration = Duration::from_secs(10);
const SETTLE: Duration = Duration::from_millis(100);

#[test]
fn collapse_all_folds_every_workspace_and_reaches_the_config_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    let one = folder(dir.path(), "one");
    let two = folder(dir.path(), "two");

    // Both are added expanded, the state a workspace has when the user adds it.
    holder.update_config(|config| {
        let first = config.add_workspace(&one);
        let second = config.add_workspace(&two);
        first || second
    });
    assert!(holder
        .config_value()
        .workspace(&one)
        .is_some_and(|entry| !entry.collapsed));

    holder.dispatch(UiIntent::CollapseAllWorkspaces);

    let held = holder.config_value();
    assert!(
        held.workspace(&one).is_some_and(|entry| entry.collapsed),
        "the first workspace is folded"
    );
    assert!(
        held.workspace(&two).is_some_and(|entry| entry.collapsed),
        "the second workspace is folded too"
    );

    let loaded = wait_for("the folds to reach the config file", || {
        let loaded = app_config::load(&path);
        let folded = [&one, &two].iter().all(|folder| {
            loaded
                .config
                .workspace(folder)
                .is_some_and(|entry| entry.collapsed)
        });
        folded.then_some(loaded)
    });
    assert_eq!(loaded.notice, None, "the file was written, not damaged");
}

#[test]
fn collapse_all_with_everything_already_folded_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    let one = folder(dir.path(), "one");
    holder.update_config(|config| {
        config.add_workspace(&one) && config.set_collapsed(&one, true)
    });
    wait_for("the first fold to reach the file", || {
        app_config::load(&path)
            .config
            .workspace(&one)
            .is_some_and(|entry| entry.collapsed)
            .then_some(())
    });
    let before = fs::read(&path).unwrap();

    holder.dispatch(UiIntent::CollapseAllWorkspaces);
    std::thread::sleep(SETTLE);

    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "no workspace was expanded, so the config is not rewritten"
    );
}

#[test]
fn collapse_all_with_no_workspace_changes_nothing() {
    let holder = AppStateHolder::default();

    let before = holder.view();
    let after = holder.dispatch(UiIntent::CollapseAllWorkspaces);

    assert_eq!(after, before, "an empty sidebar has nothing to fold");
}

fn holder_at(path: &Path) -> AppStateHolder {
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(path)));
    holder.arm_config_saves(ConfigWriter::spawn(Some(path.to_path_buf())));
    holder
}

fn folder(dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    fs::create_dir_all(&path).unwrap();
    path.to_string_lossy().into_owned()
}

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
        std::thread::sleep(Duration::from_millis(10));
    }
}
