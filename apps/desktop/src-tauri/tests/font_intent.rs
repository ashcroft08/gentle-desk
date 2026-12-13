//! Windowless tests of the typography setting (typography S4, S5): the family and
//! the base text size the web side sends back live in the app config, so they
//! survive a restart, and ONE intent carries both through ONE config edit.
//!
//! The window's own chrome is asked for nothing: the typography is the page's
//! presentation alone, which is why no [`WindowTheme`] appears here.
//!
//! A temp directory holds the config file, so the user's own config is never
//! read. A save runs on the writer's own thread, so a test that reads the file
//! back waits for it, bounded.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::{ConfigSnapshot, ConfigWriter};
use gentle_desk_lib::contract::{FontSizeView, FontView, ThemeView, UiIntent};
use gentle_runtime::app_config::{self, AppConfig, Font, FontSize, Theme};

/// Every wait of these tests: a save of one small file, never a hang.
const WAIT: Duration = Duration::from_secs(10);

/// How long a file is watched after the change that should not have touched it.
const SETTLE: Duration = Duration::from_millis(100);

/// The typography intent of a family and a size, as the page sends it.
fn set_font(font: FontView, font_size: FontSizeView) -> UiIntent {
    UiIntent::SetFont { font, font_size }
}

#[test]
fn a_run_with_no_chosen_typography_draws_the_system_font_at_full_size() {
    let holder = AppStateHolder::default();

    assert_eq!(holder.view().font, FontView::System);
    assert_eq!(holder.view().font_size, FontSizeView::S100);
}

#[test]
fn setting_the_font_reaches_the_state_the_file_and_the_revision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    let before = holder.view();

    let after = holder.dispatch(set_font(FontView::Georgia, FontSizeView::S110));

    assert_eq!(after.font, FontView::Georgia, "the push carries the family");
    assert_eq!(
        after.font_size,
        FontSizeView::S110,
        "and the size in the same push"
    );
    assert_ne!(
        after.sessions_revision, before.sessions_revision,
        "the config moved, so the revision says so"
    );
    let loaded = wait_for("the typography to reach the config file", || {
        let loaded = app_config::load(&path);
        (loaded.config.font == Font::Georgia && loaded.config.font_size == FontSize::S110)
            .then_some(loaded)
    });
    assert_eq!(loaded.notice, None, "the file was written, not damaged");
    assert_eq!(loaded.config.font, Font::Georgia);
    assert_eq!(loaded.config.font_size, FontSize::S110);
}

#[test]
fn one_intent_carries_both_members_and_each_keeps_the_other() {
    // S1 and S2 are TWO choices in one block, and one intent names both: a
    // change of the size alone leaves the family exactly as it was, and the other
    // way round.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);

    holder.dispatch(set_font(FontView::Verdana, FontSizeView::S100));
    let after_size = holder.dispatch(set_font(FontView::Verdana, FontSizeView::S125));

    assert_eq!(after_size.font, FontView::Verdana);
    assert_eq!(after_size.font_size, FontSizeView::S125);
    let loaded = wait_for("both choices to reach the file", || {
        let loaded = app_config::load(&path);
        (loaded.config.font == Font::Verdana && loaded.config.font_size == FontSize::S125)
            .then_some(loaded)
    });
    assert_eq!(loaded.notice, None);
}

#[test]
fn setting_the_same_font_and_size_again_changes_nothing_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    holder.dispatch(set_font(FontView::Arial, FontSizeView::S90));
    wait_for("the first typography to reach the file", || {
        (app_config::load(&path).config.font == Font::Arial).then_some(())
    });

    let before = holder.view();
    let written = fs::read(&path).unwrap();
    let after = holder.dispatch(set_font(FontView::Arial, FontSizeView::S90));
    std::thread::sleep(SETTLE);

    assert_eq!(
        after, before,
        "the same family and size change no slice of the state"
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        written,
        "and ask for no save at all"
    );
}

#[test]
fn every_family_and_every_size_reach_the_state_and_the_file() {
    for (view, config) in [
        (FontView::System, Font::System),
        (FontView::Arial, Font::Arial),
        (FontView::Verdana, Font::Verdana),
        (FontView::Georgia, Font::Georgia),
    ] {
        for (size_view, size) in [
            (FontSizeView::S90, FontSize::S90),
            (FontSizeView::S100, FontSize::S100),
            (FontSizeView::S110, FontSize::S110),
            (FontSizeView::S125, FontSize::S125),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("config.json");
            let mut saved = AppConfig::default();
            // The file starts on another pair, so every case is a visible change.
            assert!(saved.set_font(Font::Verdana));
            assert!(saved.set_font_size(FontSize::S110));
            app_config::save(&path, &saved).unwrap();
            let holder = holder_at(&path);

            let after = holder.dispatch(set_font(view, size_view));

            assert_eq!(after.font, view, "{view:?} is the pushed family");
            assert_eq!(after.font_size, size_view, "{size_view:?} is the size");
            let loaded = wait_for("the pair to reach the file", || {
                let loaded = app_config::load(&path);
                (loaded.config.font == config && loaded.config.font_size == size).then_some(loaded)
            });
            assert_eq!(loaded.notice, None);
        }
    }
}

#[test]
fn the_chosen_typography_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);
    holder.dispatch(set_font(FontView::Verdana, FontSizeView::S125));
    wait_for("the typography to reach the config file", || {
        (app_config::load(&path).config.font == Font::Verdana).then_some(())
    });

    // The next start: the same file, read before the holder exists.
    let next = AppStateHolder::with_config(ConfigSnapshot::at(Some(&path)));

    assert_eq!(next.view().font, FontView::Verdana);
    assert_eq!(next.view().font_size, FontSizeView::S125);
}

#[test]
fn a_theme_change_and_a_font_change_do_not_overwrite_each_other() {
    // Both are SetTheme-style updates - one config edit each - so neither may
    // undo the other, in either order.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = holder_at(&path);

    holder.dispatch(set_font(FontView::Georgia, FontSizeView::S110));
    let after_theme = holder.dispatch(UiIntent::SetTheme {
        theme: ThemeView::Gentle,
    });

    assert_eq!(
        after_theme.font,
        FontView::Georgia,
        "the theme change kept the typography"
    );
    assert_eq!(after_theme.font_size, FontSizeView::S110);
    let loaded = wait_for("both edits to reach the file", || {
        let loaded = app_config::load(&path);
        (loaded.config.theme == Theme::Gentle && loaded.config.font == Font::Georgia)
            .then_some(loaded)
    });
    assert_eq!(loaded.config.font_size, FontSize::S110);

    let after_font = holder.dispatch(set_font(FontView::Arial, FontSizeView::S90));

    assert_eq!(
        after_font.theme,
        ThemeView::Gentle,
        "the font change kept the theme"
    );
}

#[test]
fn a_fold_and_a_font_change_do_not_overwrite_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let repo = folder(dir.path(), "repo");
    let path = dir.path().join("config.json");
    let mut saved = AppConfig::default();
    assert!(saved.add_workspace(&repo));
    app_config::save(&path, &saved).unwrap();
    let holder = holder_at(&path);

    holder.dispatch(set_font(FontView::Verdana, FontSizeView::S110));
    let after_fold = holder.dispatch(UiIntent::SetWorkspaceCollapsed {
        path: repo.clone(),
        collapsed: true,
    });

    assert_eq!(
        after_fold.font,
        FontView::Verdana,
        "the fold kept the chosen family"
    );
    let loaded = wait_for("both edits to reach the file", || {
        let loaded = app_config::load(&path);
        let folded = loaded
            .config
            .workspace(&repo)
            .is_some_and(|entry| entry.collapsed);
        (folded && loaded.config.font == Font::Verdana).then_some(loaded)
    });
    assert_eq!(loaded.config.font_size, FontSize::S110);
}

#[test]
fn the_config_holds_what_the_snapshot_is_read_from() {
    // The Settings snapshot's own field is the app config's value (S4): the
    // dialog's load reads it off the config the run holds, never off the page.
    let holder = AppStateHolder::default();

    holder.dispatch(set_font(FontView::Georgia, FontSizeView::S90));

    let held = holder.config_value();
    assert_eq!(held.font, Font::Georgia);
    assert_eq!(held.font_size, FontSize::S90);
    let view = holder.view();
    assert_eq!(view.font, FontView::Georgia);
    assert_eq!(view.font_size, FontSizeView::S90);
}

/// A holder over the config file at `path`, with the one writer armed.
fn holder_at(path: &Path) -> AppStateHolder {
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(path)));
    holder.arm_config_saves(ConfigWriter::spawn(Some(path.to_path_buf())));
    holder
}

/// A folder of `dir`, created, as the text the config stores.
fn folder(dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    fs::create_dir_all(&path).unwrap();
    path.to_string_lossy().into_owned()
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
        std::thread::sleep(Duration::from_millis(10));
    }
}
