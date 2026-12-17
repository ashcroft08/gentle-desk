//! Windowless tests of the single gentle-shell home (gentle-shell-only T1):
//! the desk always runs on its own isolated home, and an old config that still
//! carries `shell_home: "link"` loads fine with that value ignored.
//!
//! A temp directory holds the config file, so the user's own config is never
//! read; a save runs on the writer's thread, so a test that reads the file back
//! waits for it, bounded.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::{ConfigSnapshot, ConfigWriter};
use gentle_desk_lib::contract::UiIntent;
use gentle_runtime::app_config;

const WAIT: Duration = Duration::from_secs(10);

#[test]
fn a_run_starts_with_its_launcher_and_install_state_only() {
    let holder = AppStateHolder::default();
    holder.set_launcher_found(true);

    let shell = holder.view().shell;

    assert!(shell.launcher_found);
    assert_eq!(shell.install, gentle_desk_lib::contract::InstallView::Idle);
}

#[test]
fn a_legacy_config_with_shell_home_link_loads_and_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(
        &path,
        r#"{"version":1,"theme":"dark","shell_home":"link","workspaces":[{"path":"C:/dev/p","collapsed":false}]}"#,
    )
    .unwrap();

    let loaded = app_config::load(&path);

    assert_eq!(loaded.notice, None, "the legacy config is not damaged");
    assert_eq!(loaded.config.theme, app_config::Theme::Dark);
    assert_eq!(loaded.config.workspaces.len(), 1);

    let holder = holder_at(&path);
    assert!(holder.view().shell.launcher_found);
}

/// Whatever a run saves, the removed home choice is never written back, so the
/// file a legacy user had stops carrying `shell_home` once anything else edits
/// the config.
#[test]
fn a_saved_change_to_a_legacy_config_drops_shell_home() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(
        &path,
        r#"{"version":1,"theme":"dark","shell_home":"link","workspaces":[]}"#,
    )
    .unwrap();
    let holder = holder_at(&path);

    holder.dispatch(UiIntent::SetTheme {
        theme: gentle_desk_lib::contract::ThemeView::Light,
    });
    wait_for("the theme change to reach the file", || {
        (app_config::load(&path).config.theme == app_config::Theme::Light).then_some(())
    });
    let written = fs::read_to_string(&path).unwrap();

    assert!(
        !written.contains("shell_home"),
        "the removed home choice is not written back: {written}"
    );
}

#[test]
fn a_theme_change_and_another_setting_round_trip_together() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);

    holder.dispatch(UiIntent::SetTheme {
        theme: gentle_desk_lib::contract::ThemeView::Light,
    });
    holder.dispatch(UiIntent::SetNotifications {
        mode: gentle_desk_lib::contract::NotificationsMode::Off,
    });

    wait_for("both edits to reach the file", || {
        let config = app_config::load(&path).config;
        (config.theme == app_config::Theme::Light
            && config.notifications == app_config::Notifications::Off)
            .then_some(())
    });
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
