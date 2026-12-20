//! The Terminal preferences (settings-improvements T1): default shell, font
//! size, scrollback, cursor blink and cursor style.
//!
//! An ADDITIVE field of config version 1, read LENIENTLY like the panel widths:
//! an absent value, one that is not an object, or a member that is not the
//! expected type reads as its default, and a stored number outside its range is
//! clamped into it. The rest of the document survives whatever this field holds,
//! the document version does not move, and the key is written only once it is
//! NOT the defaults.

use serde::{Deserialize, Deserializer, Serialize};

/// The font size of the terminal grid, in CSS pixels.
pub const TERMINAL_FONT_SIZE_MIN: u32 = 10;
pub const TERMINAL_FONT_SIZE_DEFAULT: u32 = 13;
pub const TERMINAL_FONT_SIZE_MAX: u32 = 24;

/// How many lines the terminal keeps above the visible grid.
pub const TERMINAL_SCROLLBACK_MIN: u32 = 100;
pub const TERMINAL_SCROLLBACK_DEFAULT: u32 = 1_000;
pub const TERMINAL_SCROLLBACK_MAX: u32 = 10_000;

/// Which shell a new terminal starts, named the way the config file and the
/// contract carry it. `Auto` keeps the platform discovery order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TerminalShell {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "pwsh")]
    Pwsh,
    #[serde(rename = "windows-powershell")]
    WindowsPowerShell,
    #[serde(rename = "cmd")]
    Cmd,
    #[serde(rename = "git-bash")]
    GitBash,
}

impl TerminalShell {
    pub const ALL: [TerminalShell; 5] = [
        TerminalShell::Auto,
        TerminalShell::Pwsh,
        TerminalShell::WindowsPowerShell,
        TerminalShell::Cmd,
        TerminalShell::GitBash,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            TerminalShell::Auto => "auto",
            TerminalShell::Pwsh => "pwsh",
            TerminalShell::WindowsPowerShell => "windows-powershell",
            TerminalShell::Cmd => "cmd",
            TerminalShell::GitBash => "git-bash",
        }
    }

    pub fn from_name(name: &str) -> Option<TerminalShell> {
        TerminalShell::ALL
            .into_iter()
            .find(|shell| shell.as_str() == name)
    }
}

/// The cursor shape the terminal draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TerminalCursorStyle {
    #[default]
    #[serde(rename = "block")]
    Block,
    #[serde(rename = "underline")]
    Underline,
    #[serde(rename = "bar")]
    Bar,
}

impl TerminalCursorStyle {
    pub const ALL: [TerminalCursorStyle; 3] = [
        TerminalCursorStyle::Block,
        TerminalCursorStyle::Underline,
        TerminalCursorStyle::Bar,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            TerminalCursorStyle::Block => "block",
            TerminalCursorStyle::Underline => "underline",
            TerminalCursorStyle::Bar => "bar",
        }
    }

    pub fn from_name(name: &str) -> Option<TerminalCursorStyle> {
        TerminalCursorStyle::ALL
            .into_iter()
            .find(|style| style.as_str() == name)
    }
}

/// What a right click inside the terminal does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TerminalRightClick {
    /// Copy the selection when there is one, else paste the clipboard.
    #[default]
    #[serde(rename = "smart")]
    Smart,
    #[serde(rename = "paste")]
    Paste,
    #[serde(rename = "copy")]
    Copy,
}

impl TerminalRightClick {
    pub const ALL: [TerminalRightClick; 3] = [
        TerminalRightClick::Smart,
        TerminalRightClick::Paste,
        TerminalRightClick::Copy,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            TerminalRightClick::Smart => "smart",
            TerminalRightClick::Paste => "paste",
            TerminalRightClick::Copy => "copy",
        }
    }

    pub fn from_name(name: &str) -> Option<TerminalRightClick> {
        TerminalRightClick::ALL
            .into_iter()
            .find(|action| action.as_str() == name)
    }
}

/// The Terminal preferences of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalPrefs {
    pub shell: TerminalShell,
    pub font_size: u32,
    pub scrollback: u32,
    pub cursor_blink: bool,
    pub cursor_style: TerminalCursorStyle,
    pub right_click: TerminalRightClick,
}

impl Default for TerminalPrefs {
    fn default() -> Self {
        Self {
            shell: TerminalShell::default(),
            font_size: TERMINAL_FONT_SIZE_DEFAULT,
            scrollback: TERMINAL_SCROLLBACK_DEFAULT,
            cursor_blink: true,
            cursor_style: TerminalCursorStyle::default(),
            right_click: TerminalRightClick::default(),
        }
    }
}

impl TerminalPrefs {
    /// The same preferences with every numeric member clamped into its range.
    pub fn clamped(self) -> Self {
        Self {
            font_size: self
                .font_size
                .clamp(TERMINAL_FONT_SIZE_MIN, TERMINAL_FONT_SIZE_MAX),
            scrollback: self
                .scrollback
                .clamp(TERMINAL_SCROLLBACK_MIN, TERMINAL_SCROLLBACK_MAX),
            ..self
        }
    }
}

/// Reads the stored terminal preferences leniently: a missing or unknown-shaped
/// value reads as the defaults, and each member of an object is read on its own
/// and clamped into its range, so the rest of the document survives.
pub(crate) fn or_default<'de, D>(deserializer: D) -> Result<TerminalPrefs, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(parse)
        .unwrap_or_default()
        .clamped())
}

fn parse(value: &serde_json::Value) -> Option<TerminalPrefs> {
    let object = value.as_object()?;
    Some(TerminalPrefs {
        shell: string_member(object, "shell")
            .and_then(TerminalShell::from_name)
            .unwrap_or_default(),
        font_size: number_member(
            object,
            "font_size",
            TERMINAL_FONT_SIZE_DEFAULT,
            TERMINAL_FONT_SIZE_MIN,
            TERMINAL_FONT_SIZE_MAX,
        ),
        scrollback: number_member(
            object,
            "scrollback",
            TERMINAL_SCROLLBACK_DEFAULT,
            TERMINAL_SCROLLBACK_MIN,
            TERMINAL_SCROLLBACK_MAX,
        ),
        cursor_blink: object
            .get("cursor_blink")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true),
        cursor_style: string_member(object, "cursor_style")
            .and_then(TerminalCursorStyle::from_name)
            .unwrap_or_default(),
        right_click: string_member(object, "right_click")
            .and_then(TerminalRightClick::from_name)
            .unwrap_or_default(),
    })
}

fn string_member<'a>(
    object: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<&'a str> {
    object.get(key).and_then(serde_json::Value::as_str)
}

fn number_member(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
    default: u32,
    min: u32,
    max: u32,
) -> u32 {
    object
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .map(|value| (value.min(u64::from(u32::MAX)) as u32).clamp(min, max))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Holder {
        #[serde(default, deserialize_with = "or_default")]
        prefs: TerminalPrefs,
    }

    fn read(value: serde_json::Value) -> TerminalPrefs {
        serde_json::from_value::<Holder>(serde_json::json!({ "prefs": value }))
            .unwrap()
            .prefs
    }

    #[test]
    fn defaults_are_the_current_terminal_behavior() {
        let defaults = TerminalPrefs::default();
        assert_eq!(defaults.shell, TerminalShell::Auto);
        assert_eq!(defaults.font_size, 13);
        assert_eq!(defaults.scrollback, 1_000);
        assert!(defaults.cursor_blink);
        assert_eq!(defaults.cursor_style, TerminalCursorStyle::Block);
        assert_eq!(defaults.right_click, TerminalRightClick::Smart);
    }

    #[test]
    fn every_shell_and_cursor_style_round_trips_and_reads_its_stored_name() {
        for shell in TerminalShell::ALL {
            assert_eq!(TerminalShell::from_name(shell.as_str()), Some(shell));
        }
        for style in TerminalCursorStyle::ALL {
            assert_eq!(TerminalCursorStyle::from_name(style.as_str()), Some(style));
        }
        for action in TerminalRightClick::ALL {
            assert_eq!(TerminalRightClick::from_name(action.as_str()), Some(action));
        }
        assert_eq!(TerminalShell::from_name("WindowsPowerShell"), None);
        assert_eq!(TerminalCursorStyle::from_name("Block"), None);
    }

    #[test]
    fn a_missing_or_mistyped_value_reads_as_the_defaults() {
        for value in [
            serde_json::json!(null),
            serde_json::json!("pwsh"),
            serde_json::json!([13, 1000]),
            serde_json::json!({
                "shell": "fish",
                "font_size": "big",
                "scrollback": true,
                "cursor_blink": "yes",
                "cursor_style": "beam"
            }),
        ] {
            assert_eq!(read(value), TerminalPrefs::default());
        }
    }

    #[test]
    fn each_member_is_parsed_and_clamped_on_its_own() {
        assert_eq!(
            read(serde_json::json!({
                "shell": "git-bash",
                "font_size": 99,
                "scrollback": 1,
                "cursor_blink": false,
                "cursor_style": "bar",
                "right_click": "copy"
            })),
            TerminalPrefs {
                shell: TerminalShell::GitBash,
                font_size: TERMINAL_FONT_SIZE_MAX,
                scrollback: TERMINAL_SCROLLBACK_MIN,
                cursor_blink: false,
                cursor_style: TerminalCursorStyle::Bar,
                right_click: TerminalRightClick::Copy,
            }
        );
        assert_eq!(
            read(serde_json::json!({ "font_size": 1, "scrollback": 99_999 })),
            TerminalPrefs {
                font_size: TERMINAL_FONT_SIZE_MIN,
                scrollback: TERMINAL_SCROLLBACK_MAX,
                ..TerminalPrefs::default()
            }
        );
    }
}
