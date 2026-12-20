//! The config document: the version, the chosen theme, the font family and base
//! text size, the added workspaces and their collapse state, plus the folder
//! identity two spellings share.
//!
//! Pure: no file system, no environment. A workspace is stored by its canonical
//! path (the Windows verbatim prefix removed) and compared by its
//! [`folder_key`], so the same folder added twice is one workspace.
//!
//! The theme is an ADDITIVE field of version 1: a file written before it existed
//! loads with [`Theme::System`], and a value this version does not know loads the
//! same way, so the document version does not move (`CONFIG_VERSION`). The version
//! the last run of the app was ([`AppConfig::last_run_version`]) is additive the
//! same way, and so is the chosen language ([`AppConfig::language`]), which is
//! absent until the user chooses one. The notifications setting
//! ([`AppConfig::notifications`]) is additive too: a file written before it
//! existed loads with the default, and a value this version does not know loads
//! the same way; it is not written while it IS the default, so such a file stays
//! what older builds wrote. So is the version the user skipped
//! ([`AppConfig::skipped_update`]): absent, mistyped or a value this app cannot
//! compare as a version reads as "nothing skipped". The font family
//! ([`AppConfig::font`]) and the base text size ([`AppConfig::font_size`]) are
//! additive the same way: a file written before them loads with the system family
//! at 100%, a value this version does not know loads the same way, and neither is
//! written while it IS the default. The phone access switch
//! ([`AppConfig::phone_access`]) is additive too: absent, or a value that is not
//! a JSON flag, is OFF - the port is closed - and the key is written only while
//! the switch is on (phone-access S2, T1b). The Web Push switch
//! ([`AppConfig::phone_push`]) is additive the same way: absent, or a value that
//! is not a JSON flag, is OFF - the push routes refuse and nothing is stored
//! (web-push S3, T3) - and the key is written only while it is on.

use serde::{Deserialize, Deserializer, Serialize};

use gentle_core::i18n::Language;

use super::editor::{self, EditorPrefs};
use super::font::{self, Font, FontSize};
use super::last_run;
use super::layout::{self, PanelWidths};
use super::notifications::{self, Notifications};
use super::phone;
use super::terminal::{self, TerminalPrefs};
use super::theme::{self, Theme};
use super::window::{self, WindowState};

/// The only document version this app writes. Any other version is not
/// migrated: the file is kept aside and the app starts with an empty config.
pub const CONFIG_VERSION: u32 = 1;

/// The whole config file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    /// [`CONFIG_VERSION`] as this app writes it ([`crate::app_config::save`]
    /// always writes this value).
    pub version: u32,
    /// The chosen appearance ([`Theme`]), read leniently: absent, or a value
    /// this version does not know, is [`Theme::System`] and never a damaged
    /// file, so the workspaces below are never discarded for it.
    #[serde(default, deserialize_with = "theme::or_default")]
    pub theme: Theme,
    /// The family the whole window is drawn in ([`Font`]), read leniently: absent,
    /// or a value this version does not know, is [`Font::System`] - today's list -
    /// and never a damaged file, so the workspaces below are never discarded for
    /// it. One of the four families the system ships, so no choice waits for a
    /// font someone would have to install.
    #[serde(default, deserialize_with = "font::or_default")]
    pub font: Font,
    /// One step of the base text size ([`FontSize`]), read leniently the same way:
    /// absent, or a value this version does not know, is [`FontSize::S100`], the
    /// size the window has always been drawn at. A unit enum, so the document
    /// stays comparable (`Eq`) and no size is ever stored as a float.
    #[serde(default, deserialize_with = "font::size_or_default")]
    pub font_size: FontSize,
    /// The language the app's own words are written in, `None` until the user
    /// chooses one. An ADDITIVE field like the theme, read leniently: an absent
    /// value, one that is not a stored tag (`"ES"` and `" es "` are, `"xx"`, an
    /// empty string, a number and an object are not) or a value of another type
    /// is `None`, never a damaged file. A stored preference always wins: nothing
    /// here detects the system language, which is the web side's first-run rule
    /// and is only persisted by the write path. What a saved file holds is the
    /// write shape's decision alone (`store::document`'s `DocumentRef`), so this
    /// field carries no `skip_serializing_if` of its own.
    #[serde(default, deserialize_with = "language_or_none")]
    pub language: Option<Language>,
    /// When the app notifies the user about a chat that needs them
    /// ([`Notifications`]): a tone and a system notification while the window is
    /// not in front (the default), or nothing. An ADDITIVE field like the theme,
    /// read leniently: absent, or a value this version does not know, is the
    /// default and never a damaged file, so the workspaces below are never
    /// discarded for it. What a saved file holds is the write shape's decision
    /// alone (`store::document`'s `DocumentRef`): it writes the key only once the
    /// mode is NOT the default, so this field carries no `skip_serializing_if` of
    /// its own.
    #[serde(default, deserialize_with = "notifications::or_default")]
    pub notifications: Notifications,
    /// Whether the loopback server the phone talks to runs (phone-access S2,
    /// T1b): the Settings section's one switch, OFF until the user turns it on,
    /// and the port is open only while it is on and this app is running. An
    /// ADDITIVE field like the notifications setting, read leniently: an absent
    /// value, or one that is not a JSON flag (`"on"`, `1`, a list, an object),
    /// is `false`, never a damaged file, so the workspaces below are never
    /// discarded for it. What a saved file holds is the write shape's decision
    /// alone (`store::document`'s `DocumentRef`): it writes the key only while
    /// the switch is ON, so this field carries no `skip_serializing_if` of its
    /// own.
    #[serde(default, deserialize_with = "phone::or_default")]
    pub phone_access: bool,
    /// Whether the phone's Web Push routes and subscription store are enabled
    /// (web-push S3, T3): OFF until the user turns it on from Settings (T5),
    /// and while OFF the three push routes refuse and nothing is stored. An
    /// ADDITIVE field like `phone_access`, read leniently: an absent value or
    /// one that is not a JSON flag (`"on"`, `1`, a list, an object) is `false`,
    /// never a damaged file. `store::document` writes the key only while it is
    /// ON, so this field carries no `skip_serializing_if` of its own.
    #[serde(default, deserialize_with = "phone::or_default")]
    pub phone_push: bool,
    /// How the window was closed, `None` until it is known: where and how big it
    /// was, and whether it was maximized, fullscreen or minimized. An ADDITIVE
    /// field like the theme, read leniently: an absent, unknown-shaped or
    /// mistyped value is `None`, never a damaged file.
    #[serde(default, deserialize_with = "window::or_none")]
    pub window: Option<WindowState>,
    /// The widths of the resizable side panels (the sidebar, the right status
    /// panel and the agent thread drawer). An ADDITIVE field like the theme,
    /// read leniently with per-member clamping: an absent or mistyped value
    /// reads as the defaults, never a damaged file.
    #[serde(default, deserialize_with = "layout::or_default")]
    pub panel_widths: PanelWidths,
    /// The Terminal preferences (settings-improvements T1): default shell, font
    /// size, scrollback, cursor blink and cursor style. An ADDITIVE field of
    /// version 1, read leniently with per-member clamping: an absent or mistyped
    /// value reads as the defaults, never a damaged file.
    #[serde(default, deserialize_with = "terminal::or_default")]
    pub terminal: TerminalPrefs,
    /// The Files / Editor preferences (settings-improvements T1): default
    /// markdown view, font size, tab size, word wrap and the large-file
    /// highlight threshold. An ADDITIVE field read the same lenient way.
    #[serde(default, deserialize_with = "editor::or_default")]
    pub editor: EditorPrefs,
    /// The version of the app the last run of it was, `None` until a run stores
    /// one: written when the what's-new modal is dismissed, or at startup when
    /// the notes could not be shown. An ADDITIVE field like the window state, read
    /// leniently: an absent or mistyped value is `None` - the first run of a build
    /// that predates this field - never a damaged file.
    #[serde(
        default,
        deserialize_with = "last_run::or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_run_version: Option<String>,
    /// The version the user chose not to be offered again (0.8.0 settings-polish
    /// S1, S2): the one the Updates pane's "Skip this version" skipped, `None`
    /// while nothing is skipped. An ADDITIVE field like the theme, read
    /// leniently: an absent value, a value that is not text, and a text that is
    /// not the strict `x.y.z` this app compares versions as
    /// ([`crate::updates::parse`]) are all `None`, never a damaged file - and a
    /// version the app cannot compare is no skip at all, so it hides nothing.
    ///
    /// What a saved file holds is the write shape's decision alone
    /// (`store::document`'s `DocumentRef`), so this field carries no
    /// `skip_serializing_if` of its own.
    #[serde(default, deserialize_with = "skipped_version_or_none")]
    pub skipped_update: Option<String>,
    /// The added workspaces, in the order they were added.
    pub workspaces: Vec<WorkspaceEntry>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            theme: Theme::default(),
            font: Font::default(),
            font_size: FontSize::default(),
            language: None,
            notifications: Notifications::default(),
            phone_access: false,
            phone_push: false,
            window: None,
            panel_widths: PanelWidths::default(),
            terminal: TerminalPrefs::default(),
            editor: EditorPrefs::default(),
            last_run_version: None,
            skipped_update: None,
            workspaces: Vec::new(),
        }
    }
}

/// Reads the stored language through [`Language::parse`], the one reader of a
/// stored tag: case-insensitive, ignoring surrounding spaces, and answering
/// `None` for anything that is not `en`/`es`.
///
/// Never the derived deserializer: a value this version does not know must read
/// as "no preference yet" instead of turning the whole document into a damaged
/// one, so the workspaces under it survive and the version does not move. Only
/// text is a tag: a number, a flag, a list or an object reads as nothing stored.
fn language_or_none<'de, D>(deserializer: D) -> Result<Option<Language>, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .and_then(Language::parse))
}

/// `version` as the skip stores it: trimmed, and only while it is the strict
/// `x.y.z` the comparison reads.
fn stored_version(version: &str) -> Option<String> {
    let version = version.trim();
    crate::updates::parse(version).map(|_| version.to_owned())
}

/// Reads the stored skipped version through [`crate::updates::parse`], the one
/// reader of a version this app compares: a strict `x.y.z` (trimmed) is kept,
/// and anything else - a number, a flag, a list, an empty string, `v2.0.5`,
/// `2.0.5-beta.1`, a word - reads as "nothing skipped". A skip this version
/// cannot compare must hide no update, and it must not turn the document into a
/// damaged one either, so the workspaces under it survive what the field holds.
fn skipped_version_or_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .and_then(stored_version))
}

/// One folder the user added, with its state in the sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceEntry {
    /// The canonical spelling of the folder: what the user picked, with the
    /// Windows verbatim prefix and any trailing separator removed.
    pub path: String,
    /// Whether its chats are folded away in the sidebar.
    pub collapsed: bool,
}

impl AppConfig {
    /// Sets the chosen theme. Answers whether it changed: the same theme again
    /// changes nothing, so nothing is saved and no revision moves.
    pub fn set_theme(&mut self, theme: Theme) -> bool {
        if self.theme == theme {
            return false;
        }
        self.theme = theme;
        true
    }

    /// Sets the family the whole window is drawn in. Answers whether it changed:
    /// the same family again changes nothing, so nothing is saved and no revision
    /// moves.
    pub fn set_font(&mut self, font: Font) -> bool {
        if self.font == font {
            return false;
        }
        self.font = font;
        true
    }

    /// Sets one step of the base text size. Answers whether it changed: the same
    /// step again changes nothing, so nothing is saved and no revision moves.
    pub fn set_font_size(&mut self, font_size: FontSize) -> bool {
        if self.font_size == font_size {
            return false;
        }
        self.font_size = font_size;
        true
    }

    /// Sets the language the app's own words are written in. Answers whether it
    /// changed: the same language again changes nothing, so nothing is saved and
    /// no revision moves. The choice is the user's from here on, which is why
    /// nothing re-detects the system language once this stored value exists.
    pub fn set_language(&mut self, language: Language) -> bool {
        if self.language == Some(language) {
            return false;
        }
        self.language = Some(language);
        true
    }

    /// Sets the resizable panel widths. Answers whether it changed: the same
    /// widths again change nothing, so nothing is saved and no revision moves.
    /// Every member is clamped into its panel's range before it is stored.
    pub fn set_panel_widths(&mut self, widths: PanelWidths) -> bool {
        let widths = widths.clamped();
        if self.panel_widths == widths {
            return false;
        }
        self.panel_widths = widths;
        true
    }

    /// Sets the Terminal preferences. Answers whether they changed: the same
    /// clamped preferences again change nothing, so nothing is saved and no
    /// revision moves.
    pub fn set_terminal_prefs(&mut self, prefs: TerminalPrefs) -> bool {
        let prefs = prefs.clamped();
        if self.terminal == prefs {
            return false;
        }
        self.terminal = prefs;
        true
    }

    /// Resets the Terminal preferences to their defaults. Answers whether they
    /// changed: already-default preferences change nothing and save nothing.
    pub fn reset_terminal_prefs(&mut self) -> bool {
        self.set_terminal_prefs(TerminalPrefs::default())
    }

    /// Sets the Files / Editor preferences. Answers whether they changed: the
    /// same clamped preferences again change nothing, so nothing is saved and no
    /// revision moves.
    pub fn set_editor_prefs(&mut self, prefs: EditorPrefs) -> bool {
        let prefs = prefs.clamped();
        if self.editor == prefs {
            return false;
        }
        self.editor = prefs;
        true
    }

    /// Resets the Files / Editor preferences to their defaults. Answers whether
    /// they changed: already-default preferences change nothing and save nothing.
    pub fn reset_editor_prefs(&mut self) -> bool {
        self.set_editor_prefs(EditorPrefs::default())
    }

    /// Sets when the app notifies the user. Answers whether it changed: the same
    /// mode again changes nothing, so nothing is saved and no revision moves.
    pub fn set_notifications(&mut self, mode: Notifications) -> bool {
        if self.notifications == mode {
            return false;
        }
        self.notifications = mode;
        true
    }

    /// Turns the phone's loopback server on or off (phone-access S2, T1b).
    /// Answers whether it changed: the same switch again changes nothing, so
    /// nothing is saved and no revision moves, and the running server is left
    /// exactly as it is.
    pub fn set_phone_access(&mut self, on: bool) -> bool {
        if self.phone_access == on {
            return false;
        }
        self.phone_access = on;
        true
    }

    /// Turns the phone's Web Push routing and subscription store on or off
    /// (web-push S3, T3). Answers whether it changed: the same switch again
    /// changes nothing, so nothing is saved and no revision moves. There is no
    /// UI here (that is T5); while the flag is OFF the push routes refuse and
    /// nothing is stored.
    pub fn set_phone_push(&mut self, on: bool) -> bool {
        if self.phone_push == on {
            return false;
        }
        self.phone_push = on;
        true
    }

    /// Stores `version` as the version the last run of the app was. Answers
    /// whether it changed: the same version again changes nothing, so nothing is
    /// saved and no revision moves.
    pub fn set_last_run_version(&mut self, version: &str) -> bool {
        if self.last_run_version.as_deref() == Some(version) {
            return false;
        }
        self.last_run_version = Some(version.to_owned());
        true
    }

    /// Skips `version`: what the Updates pane's "Skip this version" stores, so
    /// the check that runs when the app opens stops offering it (S2).
    ///
    /// Answers whether it changed: the same version again changes nothing, so
    /// nothing is saved and no revision moves, and a value that is not the
    /// strict `x.y.z` this app compares versions as stores nothing at all
    /// ([`stored_version`]) - the same rule the stored value is read with.
    pub fn set_skipped_update(&mut self, version: &str) -> bool {
        let Some(version) = stored_version(version) else {
            return false;
        };
        if self.skipped_update.as_deref() == Some(version.as_str()) {
            return false;
        }
        self.skipped_update = Some(version);
        true
    }

    /// Stops skipping: the pane's "Stop skipping", so the next check offers that
    /// version again. Answers whether there was a skip to stop: a second stop
    /// changes nothing, so nothing is saved and no revision moves.
    pub fn clear_skipped_update(&mut self) -> bool {
        if self.skipped_update.is_none() {
            return false;
        }
        self.skipped_update = None;
        true
    }

    /// The workspace of `path`, matched by [`folder_key`] so any spelling of the
    /// folder answers it.
    pub fn workspace(&self, path: &str) -> Option<&WorkspaceEntry> {
        let key = folder_key(path);
        self.workspaces
            .iter()
            .find(|entry| folder_key(&entry.path) == key)
    }

    /// Adds `path` as a workspace, expanded, unless the same folder is already
    /// there. Answers whether a workspace was added: an empty or blank path
    /// adds nothing, and adding the same folder again changes nothing.
    pub fn add_workspace(&mut self, path: &str) -> bool {
        if path.trim().is_empty() || self.workspace(path).is_some() {
            return false;
        }
        self.workspaces.push(WorkspaceEntry {
            path: canonical_path(path),
            collapsed: false,
        });
        true
    }

    /// Forgets the workspace of `path`, matched by [`folder_key`] so any
    /// spelling of the folder answers it. This is the last step of removing a
    /// workspace, taken once its chats are gone: it touches the config and
    /// nothing on disk. Answers whether the config held that folder; every
    /// other workspace keeps its place and its fold, in the order it had.
    pub fn remove_workspace(&mut self, path: &str) -> bool {
        if self.workspace(path).is_none() {
            return false;
        }
        let key = folder_key(path);
        self.workspaces
            .retain(|entry| folder_key(&entry.path) != key);
        true
    }

    /// Folds or unfolds the chats of `path` in the sidebar. Answers whether the
    /// folder was a known workspace; an unknown folder changes nothing.
    pub fn set_collapsed(&mut self, path: &str, collapsed: bool) -> bool {
        let key = folder_key(path);
        let Some(entry) = self
            .workspaces
            .iter_mut()
            .find(|entry| folder_key(&entry.path) == key)
        else {
            return false;
        };
        entry.collapsed = collapsed;
        true
    }
}

/// The spelling a workspace is stored with, and the one the sidebar shows: `path`
/// with the Windows verbatim prefix removed and without a trailing separator (a
/// root keeps its own), so the same folder is stored and shown the same way
/// however it was reported.
pub(crate) fn canonical_path(path: &str) -> String {
    // `\\?\C:` and `\??\C:` mean `C:`, and the verbatim form of a share,
    // `\\?\UNC\srv\share`, means `\\srv\share`.
    let stripped = match verbatim_rest(path) {
        Some(rest) => match unc_share(rest) {
            Some(share) => format!(r"\\{}", share),
            None => rest.to_owned(),
        },
        None => path.to_owned(),
    };
    let trimmed = stripped.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        // A folder of separators is a root: it has nothing to trim.
        stripped
    } else if trimmed.ends_with(':') {
        // `C:` is a drive, not a folder: its root separator stays.
        format!("{trimmed}\\")
    } else {
        trimmed.to_owned()
    }
}

/// What follows a verbatim prefix (`\\?\` or `\??\`), `None` when there is no
/// such prefix.
fn verbatim_rest(path: &str) -> Option<&str> {
    path.strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\??\"))
}

/// The share part of a verbatim `UNC\srv\share`, `None` for anything else: the
/// letters alone are a folder name unless a separator follows them, and only the
/// verbatim form writes a share that way.
fn unc_share(rest: &str) -> Option<&str> {
    let after = rest
        .strip_prefix("UNC")
        .or_else(|| rest.strip_prefix("unc"))?;
    let share = after.strip_prefix(['\\', '/'])?;
    Some(share.trim_start_matches(['\\', '/']))
}

/// The key two spellings of one folder share: both separators treated alike,
/// empty parts dropped (so a trailing or doubled separator does not matter),
/// and the letter case folded on Windows.
pub fn folder_key(path: &str) -> String {
    let path = canonical_path(path);
    let parts: Vec<String> = path
        .split(['\\', '/'])
        .filter(|part| !part.is_empty())
        .map(fold)
        .collect();
    parts.join("/")
}

/// Windows paths are case-insensitive: `C:\Home` and `c:\home` are one place.
#[cfg(windows)]
fn fold(part: &str) -> String {
    part.to_lowercase()
}

#[cfg(not(windows))]
fn fold(part: &str) -> String {
    part.to_owned()
}

#[cfg(test)]
mod tests;
