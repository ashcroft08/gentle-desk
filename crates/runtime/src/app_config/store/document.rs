//! The document itself: the bytes this app writes and the reading of them.
//!
//! Pure JSON work, no path and no file: the version is always
//! [`CONFIG_VERSION`] on the way out, and anything that is not a document of
//! this version comes back as a [`ConfigProblem`].

use serde::Serialize;

use gentle_core::i18n::Language;

use super::super::config::{AppConfig, WorkspaceEntry, CONFIG_VERSION};
use super::super::editor::EditorPrefs;
use super::super::font::{Font, FontSize};
use super::super::layout::PanelWidths;
use super::super::notifications::Notifications;
use super::super::terminal::TerminalPrefs;
use super::super::theme::Theme;
use super::super::window::WindowState;
use super::ConfigProblem;

/// The document as this app writes it: the version is always
/// [`CONFIG_VERSION`], whatever a caller holds.
#[derive(Serialize)]
struct DocumentRef<'a> {
    version: u32,
    theme: Theme,
    /// The family the window is drawn in, written only once it is NOT the
    /// default, for the same reason the notification mode is: a file of a user
    /// who never touched the setting stays byte-for-byte what older builds wrote,
    /// and an absent key reads as the system family.
    #[serde(skip_serializing_if = "is_default_font")]
    font: Font,
    /// The base text size, written only once it is not the default, for the same
    /// reason.
    #[serde(skip_serializing_if = "is_default_size")]
    font_size: FontSize,
    /// Written only once the user chose a language, so a file of a user who
    /// never chose one stays byte-for-byte what older builds wrote: while it is
    /// absent the web side starts from the system's own language.
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<Language>,
    /// Written only once the user turns the alert off, so a file of a user who
    /// never touched the setting stays byte-for-byte what older builds wrote:
    /// while it is absent the mode reads as the default (a tone and a toast
    /// while the window is not in front), exactly like an unset language or an
    /// unchosen home.
    #[serde(skip_serializing_if = "is_default_mode")]
    notifications: Notifications,
    /// Written only once the phone access switch is ON: a file of a user who
    /// never turned it on stays byte-for-byte what older builds wrote, and an
    /// absent key reads as off (phone-access S2, T1b).
    #[serde(skip_serializing_if = "is_phone_access_off")]
    phone_access: bool,
    /// Written only once the Web Push switch is ON, for the same reason: a file
    /// of a user who never enabled push stays byte-for-byte what older builds
    /// wrote, and an absent key reads as off (web-push S3, T3).
    #[serde(skip_serializing_if = "is_phone_push_off")]
    phone_push: bool,
    /// How the window was closed, written only once a close recorded it, for the
    /// same reason: a run that never closed a window writes the document older
    /// builds wrote. It reads back leniently through the field's own
    /// deserializer, like the theme and the home.
    #[serde(skip_serializing_if = "Option::is_none")]
    window: Option<WindowState>,
    /// The resizable panel widths, written only once they are not the defaults,
    /// for the same reason: a file of a user who never resized a panel stays
    /// byte-for-byte what older builds wrote. It reads back leniently through
    /// the field's own deserializer.
    #[serde(skip_serializing_if = "is_default_panel_widths")]
    panel_widths: PanelWidths,
    /// The Terminal preferences, written only once they are not the defaults, so
    /// a file of a user who never touched them stays byte-for-byte what older
    /// builds wrote.
    #[serde(skip_serializing_if = "is_default_terminal")]
    terminal: TerminalPrefs,
    /// The Files / Editor preferences, written only once they are not the
    /// defaults, for the same reason.
    #[serde(skip_serializing_if = "is_default_editor")]
    editor: EditorPrefs,
    /// The version the last run of the app was, written only once a run stored
    /// one, for the same reason: a run that never stored one writes the document
    /// older builds wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    last_run_version: Option<&'a str>,
    /// The version the user skipped, written only once one is skipped, for the
    /// same reason: a run that skipped nothing writes the document older builds
    /// wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    skipped_update: Option<&'a str>,
    workspaces: &'a [WorkspaceEntry],
}

/// Whether the stored mode is the one an absent key reads as (the default), in
/// which case the key is not written at all: `serde`'s answer for
/// `skip_serializing_if` above.
fn is_default_mode(mode: &Notifications) -> bool {
    *mode == Notifications::default()
}

/// The same answer for the phone access switch: an absent key is a closed port,
/// which is what the switch off means (phone-access S2, T1b).
fn is_phone_access_off(on: &bool) -> bool {
    !*on
}

/// The same answer for the Web Push switch: an absent key is no push at all.
fn is_phone_push_off(on: &bool) -> bool {
    !*on
}

/// The same answer for the font family: an absent key is the system family.
fn is_default_font(font: &Font) -> bool {
    *font == Font::default()
}

/// The same answer for the base text size: an absent key is 100%.
fn is_default_size(font_size: &FontSize) -> bool {
    *font_size == FontSize::default()
}

/// The same answer for the panel widths: an absent key is the default widths.
fn is_default_panel_widths(widths: &PanelWidths) -> bool {
    *widths == PanelWidths::default()
}

/// The same answer for the Terminal preferences: an absent key is the defaults.
fn is_default_terminal(prefs: &TerminalPrefs) -> bool {
    *prefs == TerminalPrefs::default()
}

/// The same answer for the Files / Editor preferences: an absent key is the defaults.
fn is_default_editor(prefs: &EditorPrefs) -> bool {
    *prefs == EditorPrefs::default()
}

/// The bytes of `config` as this app writes them.
pub(super) fn bytes(config: &AppConfig) -> std::io::Result<Vec<u8>> {
    let document = DocumentRef {
        version: CONFIG_VERSION,
        theme: config.theme,
        font: config.font,
        font_size: config.font_size,
        language: config.language,
        notifications: config.notifications,
        phone_access: config.phone_access,
        phone_push: config.phone_push,
        window: config.window,
        panel_widths: config.panel_widths,
        terminal: config.terminal,
        editor: config.editor,
        last_run_version: config.last_run_version.as_deref(),
        skipped_update: config.skipped_update.as_deref(),
        workspaces: &config.workspaces,
    };
    serde_json::to_vec(&document)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

/// The config in `data`, or why it is not a document this app writes.
pub(super) fn parse(data: &[u8]) -> Result<AppConfig, ConfigProblem> {
    let value: serde_json::Value =
        serde_json::from_slice(data).map_err(|_| ConfigProblem::Damaged)?;
    let version = value
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .ok_or(ConfigProblem::Damaged)?;
    if version != u64::from(CONFIG_VERSION) {
        return Err(ConfigProblem::UnknownVersion { found: version });
    }
    serde_json::from_value(value).map_err(|_| ConfigProblem::Damaged)
}
