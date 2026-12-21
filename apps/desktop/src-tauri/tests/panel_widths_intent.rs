//! Windowless tests of the resizable panel widths (panel-resize): the three
//! widths live in the app config, so they survive a restart, and one
//! `SetPanelWidths` intent carries them through one clamped config edit.

use std::path::Path;
use std::time::{Duration, Instant};

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::{ConfigSnapshot, ConfigWriter};
use gentle_desk_lib::contract::{PanelWidthsView, UiIntent};
use gentle_runtime::app_config::{self, PanelWidths, SIDEBAR_MIN, STATUS_MAX, THREAD_MAX};

const WAIT: Duration = Duration::from_secs(10);

fn set_widths(sidebar: u32, status: u32, thread: u32) -> UiIntent {
    UiIntent::SetPanelWidths {
        sidebar,
        status,
        thread,
        terminal: 480,
    }
}

#[test]
fn a_run_with_no_chosen_widths_draws_the_defaults() {
    let holder = AppStateHolder::default();

    assert_eq!(
        holder.view().panel_widths,
        PanelWidthsView {
            sidebar: 280,
            status: 320,
            thread: 360,
            terminal: 480,
        }
    );
}

#[test]
fn setting_widths_clamps_them_into_the_state_the_file_and_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    let before = holder.view();

    let after = holder.dispatch(set_widths(100, 9_999, 420));

    assert_eq!(
        after.panel_widths,
        PanelWidthsView {
            sidebar: SIDEBAR_MIN,
            status: STATUS_MAX,
            thread: 420,
            terminal: 480,
        },
        "the push carries the clamped widths"
    );
    assert_ne!(
        after.sessions_revision, before.sessions_revision,
        "the config moved, so the revision says so"
    );
    let expected = PanelWidths {
        sidebar: SIDEBAR_MIN,
        status: STATUS_MAX,
        thread: 420,
        terminal: 480,
    };
    wait_for("the widths to reach the config file", || {
        let loaded = app_config::load(&path);
        (loaded.config.panel_widths == expected).then_some(loaded)
    });
    assert_eq!(app_config::load(&path).notice, None);
}

#[test]
fn the_same_clamped_widths_again_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    let first = holder.dispatch(set_widths(1, 9_999, THREAD_MAX));

    let again = holder.dispatch(set_widths(0, 10_000, THREAD_MAX));

    assert_eq!(
        again.sessions_revision, first.sessions_revision,
        "nothing changed, so nothing moved"
    );
}

fn holder_at(path: &Path) -> AppStateHolder {
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(path)));
    holder.arm_config_saves(ConfigWriter::spawn(Some(path.to_path_buf())));
    holder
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
