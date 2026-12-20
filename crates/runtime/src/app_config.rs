//! The app config file: the chosen theme, the folders the user added as
//! workspaces, and whether each of them is collapsed in the sidebar.
//!
//! This is the app's own data, not a cache: it lives under the roaming app data
//! directory ([`config_path`]) and is never rebuilt from the disk on its own.
//! The session index cache stays a speedup that can be deleted
//! (`crate::cache_path`).
//!
//! Five separate responsibilities, so none of them mixes I/O with a rule:
//!
//! - [`config_path`]: where the file lives, from the environment value.
//! - [`AppConfig`]: the document and its pure edits (`set_theme`, `set_font`,
//!   `add_workspace`, `set_collapsed`), and the folder identity two spellings
//!   share ([`folder_key`]).
//! - [`load`] and [`save`]: the file itself, with an atomic write. A file this
//!   app does not understand is never overwritten: it is renamed aside and the
//!   reason comes back as a [`ConfigNotice`] for the caller to show.
//! - [`workspace_status`]: whether the folder of a workspace is there right
//!   now. It touches the file system, so it is called outside any lock and is
//!   never part of a load or a save.
//! - The window's remembered rectangle ([`WindowState`]) and the pure decision
//!   of where it opens ([`placement`]), from the screens that exist right now.

mod config;
mod editor;
mod font;
mod last_run;
mod layout;
mod notifications;
mod paths;
mod phone;
mod status;
mod store;
mod terminal;
mod theme;
mod window;

pub(crate) use config::canonical_path;
pub use config::{folder_key, AppConfig, WorkspaceEntry, CONFIG_VERSION};
pub use editor::{
    clamp_tab_size, EditorPrefs, MarkdownView, EDITOR_FONT_SIZE_DEFAULT, EDITOR_FONT_SIZE_MAX,
    EDITOR_FONT_SIZE_MIN, EDITOR_HIGHLIGHT_LIMIT_KB_DEFAULT, EDITOR_HIGHLIGHT_LIMIT_KB_MAX,
    EDITOR_HIGHLIGHT_LIMIT_KB_MIN, EDITOR_TAB_SIZES, EDITOR_TAB_SIZE_DEFAULT,
};
pub use font::{Font, FontSize};
pub use layout::{
    PanelWidths, SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN, STATUS_DEFAULT, STATUS_MAX, STATUS_MIN,
    THREAD_DEFAULT, THREAD_MAX, THREAD_MIN,
};
pub use notifications::Notifications;
pub use paths::config_path;
pub use status::{workspace_status, WorkspaceStatus};
pub use store::{load, save, ConfigNotice, ConfigProblem, Loaded};
pub use terminal::{
    TerminalCursorStyle, TerminalPrefs, TerminalRightClick, TerminalShell,
    TERMINAL_FONT_SIZE_DEFAULT, TERMINAL_FONT_SIZE_MAX, TERMINAL_FONT_SIZE_MIN,
    TERMINAL_SCROLLBACK_DEFAULT, TERMINAL_SCROLLBACK_MAX, TERMINAL_SCROLLBACK_MIN,
};
pub use theme::Theme;
pub use window::{placement, Placement, Screen, WindowState};
