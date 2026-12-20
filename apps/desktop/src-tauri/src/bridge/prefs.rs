//! The Terminal and Files / Editor preferences as the holder keeps them
//! (settings-improvements T1).
//!
//! One rule, and it is the theme's rule (`bridge::theme`): both sets are fields
//! of the app config, so they are edited through the same ONE step every config
//! change takes ([`AppStateHolder::update_config`]: read, edit and install under
//! the config lock) and saved by the same writer. The config clamps every member
//! into its range; setting the same clamped preferences again changes nothing,
//! moves no revision and asks for no save.
//!
//! The answer is the re-emitted slice, which carries the preferences to the
//! page: nothing here touches a terminal or an editor directly.

use gentle_runtime::app_config::{
    AppConfig, EditorPrefs, MarkdownView, TerminalCursorStyle, TerminalPrefs, TerminalRightClick,
    TerminalShell,
};

use super::AppStateHolder;
use crate::contract::{
    EditorPrefsView, MarkdownModeView, TerminalCursorStyleView, TerminalPrefsView,
    TerminalRightClickView, TerminalShellView, ViewState,
};

impl AppStateHolder {
    /// Chooses the Terminal preferences: one atomic config edit, clamped by the
    /// config and saved by the one writer. Answers the slice to push.
    pub fn set_terminal_prefs(&self, prefs: TerminalPrefsView) -> ViewState {
        self.update_config(|config| config.set_terminal_prefs(config_terminal_prefs(prefs)));
        self.push_view()
    }

    /// Resets the Terminal preferences to their defaults. Answers the slice to
    /// push; already-default preferences change nothing and save nothing.
    pub fn reset_terminal_prefs(&self) -> ViewState {
        self.update_config(AppConfig::reset_terminal_prefs);
        self.push_view()
    }

    /// Chooses the Files / Editor preferences: one atomic config edit, clamped by
    /// the config and saved by the one writer. Answers the slice to push.
    pub fn set_editor_prefs(&self, prefs: EditorPrefsView) -> ViewState {
        self.update_config(|config| config.set_editor_prefs(config_editor_prefs(prefs)));
        self.push_view()
    }

    /// Resets the Files / Editor preferences to their defaults. Answers the slice
    /// to push; already-default preferences change nothing and save nothing.
    pub fn reset_editor_prefs(&self) -> ViewState {
        self.update_config(AppConfig::reset_editor_prefs);
        self.push_view()
    }

    /// The Terminal preferences this run holds, already in the contract's own
    /// spelling, off the config lock before any state lock is taken.
    pub(super) fn terminal_prefs_value(&self) -> TerminalPrefsView {
        view_terminal_prefs(self.config_snapshot().config.terminal)
    }

    /// The Files / Editor preferences this run holds, the same way.
    pub(super) fn editor_prefs_value(&self) -> EditorPrefsView {
        view_editor_prefs(self.config_snapshot().config.editor)
    }
}

/// The chosen shell as the config document keeps it: the same five names.
pub(crate) fn config_shell(shell: TerminalShellView) -> TerminalShell {
    match shell {
        TerminalShellView::Auto => TerminalShell::Auto,
        TerminalShellView::Pwsh => TerminalShell::Pwsh,
        TerminalShellView::WindowsPowerShell => TerminalShell::WindowsPowerShell,
        TerminalShellView::Cmd => TerminalShell::Cmd,
        TerminalShellView::GitBash => TerminalShell::GitBash,
    }
}

/// The chosen cursor style as the config document keeps it.
/// The chosen right-click behavior as the config document keeps it.
fn config_right_click(right_click: TerminalRightClickView) -> TerminalRightClick {
    match right_click {
        TerminalRightClickView::Smart => TerminalRightClick::Smart,
        TerminalRightClickView::Paste => TerminalRightClick::Paste,
        TerminalRightClickView::Copy => TerminalRightClick::Copy,
    }
}

/// The chosen cursor style as the config document keeps it.
fn config_cursor_style(style: TerminalCursorStyleView) -> TerminalCursorStyle {
    match style {
        TerminalCursorStyleView::Block => TerminalCursorStyle::Block,
        TerminalCursorStyleView::Underline => TerminalCursorStyle::Underline,
        TerminalCursorStyleView::Bar => TerminalCursorStyle::Bar,
    }
}

/// The chosen markdown view as the config document keeps it.
fn config_markdown_view(view: MarkdownModeView) -> MarkdownView {
    match view {
        MarkdownModeView::Preview => MarkdownView::Preview,
        MarkdownModeView::Split => MarkdownView::Split,
        MarkdownModeView::Edit => MarkdownView::Edit,
    }
}

/// The contract's Terminal preferences as the config keeps them.
pub(crate) fn config_terminal_prefs(prefs: TerminalPrefsView) -> TerminalPrefs {
    TerminalPrefs {
        shell: config_shell(prefs.shell),
        font_size: prefs.font_size,
        scrollback: prefs.scrollback,
        cursor_blink: prefs.cursor_blink,
        cursor_style: config_cursor_style(prefs.cursor_style),
        right_click: config_right_click(prefs.right_click),
    }
}

/// The contract's Files / Editor preferences as the config keeps them.
pub(crate) fn config_editor_prefs(prefs: EditorPrefsView) -> EditorPrefs {
    EditorPrefs {
        markdown_view: config_markdown_view(prefs.markdown_view),
        font_size: prefs.font_size,
        tab_size: prefs.tab_size,
        word_wrap: prefs.word_wrap,
        highlight_limit_kb: prefs.highlight_limit_kb,
    }
}

/// The config's shell as the contract names it.
fn view_shell(shell: TerminalShell) -> TerminalShellView {
    match shell {
        TerminalShell::Auto => TerminalShellView::Auto,
        TerminalShell::Pwsh => TerminalShellView::Pwsh,
        TerminalShell::WindowsPowerShell => TerminalShellView::WindowsPowerShell,
        TerminalShell::Cmd => TerminalShellView::Cmd,
        TerminalShell::GitBash => TerminalShellView::GitBash,
    }
}

/// The config's right-click behavior as the contract names it.
fn view_right_click(right_click: TerminalRightClick) -> TerminalRightClickView {
    match right_click {
        TerminalRightClick::Smart => TerminalRightClickView::Smart,
        TerminalRightClick::Paste => TerminalRightClickView::Paste,
        TerminalRightClick::Copy => TerminalRightClickView::Copy,
    }
}

/// The config's cursor style as the contract names it.
fn view_cursor_style(style: TerminalCursorStyle) -> TerminalCursorStyleView {
    match style {
        TerminalCursorStyle::Block => TerminalCursorStyleView::Block,
        TerminalCursorStyle::Underline => TerminalCursorStyleView::Underline,
        TerminalCursorStyle::Bar => TerminalCursorStyleView::Bar,
    }
}

/// The config's markdown view as the contract names it.
fn view_markdown_view(view: MarkdownView) -> MarkdownModeView {
    match view {
        MarkdownView::Preview => MarkdownModeView::Preview,
        MarkdownView::Split => MarkdownModeView::Split,
        MarkdownView::Edit => MarkdownModeView::Edit,
    }
}

/// The config's Terminal preferences as the contract names them.
pub(super) fn view_terminal_prefs(prefs: TerminalPrefs) -> TerminalPrefsView {
    TerminalPrefsView {
        shell: view_shell(prefs.shell),
        font_size: prefs.font_size,
        scrollback: prefs.scrollback,
        cursor_blink: prefs.cursor_blink,
        cursor_style: view_cursor_style(prefs.cursor_style),
        right_click: view_right_click(prefs.right_click),
    }
}

/// The config's Files / Editor preferences as the contract names them.
pub(super) fn view_editor_prefs(prefs: EditorPrefs) -> EditorPrefsView {
    EditorPrefsView {
        markdown_view: view_markdown_view(prefs.markdown_view),
        font_size: prefs.font_size,
        tab_size: prefs.tab_size,
        word_wrap: prefs.word_wrap,
        highlight_limit_kb: prefs.highlight_limit_kb,
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gentle_runtime::app_config::load;

    use super::*;
    use crate::config::{ConfigSnapshot, ConfigWriter};
    use crate::contract::UiIntent;

    const WAIT: Duration = Duration::from_secs(10);

    fn holder_at(path: &std::path::Path) -> AppStateHolder {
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
            assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_run_with_no_chosen_preferences_has_the_current_defaults() {
        let holder = AppStateHolder::default();
        let view = holder.view();

        assert_eq!(view.terminal_prefs, TerminalPrefsView::default());
        assert_eq!(view.editor_prefs, EditorPrefsView::default());
        assert_eq!(view.terminal_prefs.shell, TerminalShellView::Auto);
        assert_eq!(view.terminal_prefs.font_size, 13);
        assert_eq!(view.terminal_prefs.scrollback, 1000);
        assert!(view.terminal_prefs.cursor_blink);
        assert_eq!(
            view.terminal_prefs.cursor_style,
            TerminalCursorStyleView::Block
        );
        assert_eq!(view.editor_prefs.markdown_view, MarkdownModeView::Preview);
        assert_eq!(view.editor_prefs.tab_size, 2);
        assert!(!view.editor_prefs.word_wrap);
        assert_eq!(view.editor_prefs.highlight_limit_kb, 200);
    }

    #[test]
    fn set_and_reset_terminal_prefs_reach_the_view_and_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let holder = holder_at(&path);

        let after = holder.dispatch(UiIntent::SetTerminalPrefs {
            prefs: TerminalPrefsView {
                shell: TerminalShellView::GitBash,
                font_size: 99,
                scrollback: 1,
                cursor_blink: false,
                cursor_style: TerminalCursorStyleView::Bar,
                right_click: crate::contract::TerminalRightClickView::Copy,
            },
        });

        assert_eq!(after.terminal_prefs.shell, TerminalShellView::GitBash);
        assert_eq!(after.terminal_prefs.font_size, 24, "clamped by the config");
        assert_eq!(
            after.terminal_prefs.scrollback, 100,
            "clamped by the config"
        );
        assert!(!after.terminal_prefs.cursor_blink);
        assert_eq!(
            after.terminal_prefs.cursor_style,
            TerminalCursorStyleView::Bar
        );
        let loaded = wait_for("the terminal preferences to reach the file", || {
            let loaded = load(&path);
            (loaded.config.terminal.shell == TerminalShell::GitBash).then_some(loaded)
        });
        assert_eq!(loaded.notice, None);
        assert_eq!(loaded.config.terminal.font_size, 24);
        assert_eq!(loaded.config.terminal.scrollback, 100);

        let reset = holder.dispatch(UiIntent::ResetTerminalPrefs);
        assert_eq!(reset.terminal_prefs, TerminalPrefsView::default());
        wait_for("the reset terminal preferences to reach the file", || {
            (load(&path).config.terminal == TerminalPrefs::default()).then_some(())
        });
    }

    #[test]
    fn set_and_reset_editor_prefs_reach_the_view_and_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let holder = holder_at(&path);

        let after = holder.dispatch(UiIntent::SetEditorPrefs {
            prefs: EditorPrefsView {
                markdown_view: MarkdownModeView::Split,
                font_size: 1,
                tab_size: 5,
                word_wrap: true,
                highlight_limit_kb: 99_999,
            },
        });

        assert_eq!(after.editor_prefs.markdown_view, MarkdownModeView::Split);
        assert_eq!(after.editor_prefs.font_size, 10, "clamped by the config");
        assert_eq!(
            after.editor_prefs.tab_size, 8,
            "snapped to an allowed width"
        );
        assert!(after.editor_prefs.word_wrap);
        assert_eq!(
            after.editor_prefs.highlight_limit_kb, 1024,
            "clamped by the config"
        );
        let loaded = wait_for("the editor preferences to reach the file", || {
            let loaded = load(&path);
            (loaded.config.editor.markdown_view == MarkdownView::Split).then_some(loaded)
        });
        assert_eq!(loaded.notice, None);
        assert_eq!(loaded.config.editor.tab_size, 8);
        assert_eq!(loaded.config.editor.highlight_limit_kb, 1024);

        let reset = holder.dispatch(UiIntent::ResetEditorPrefs);
        assert_eq!(reset.editor_prefs, EditorPrefsView::default());
        wait_for("the reset editor preferences to reach the file", || {
            (load(&path).config.editor == EditorPrefs::default()).then_some(())
        });
    }
}
