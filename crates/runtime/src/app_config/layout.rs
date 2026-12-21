//! The widths of the resizable side panels: the left sidebar, the right status
//! panel, the agent/subagent thread drawer and the terminal view that shares the
//! right panel, in logical pixels.
//!
//! An ADDITIVE field of config version 1, read LENIENTLY like the theme and the
//! window rectangle: an absent value, one that is not an object, or a member
//! that is not a number reads as its default, and a stored number outside its
//! panel's range is clamped into it. The rest of the document (the workspaces,
//! the theme) survives whatever this field holds, and the document version does
//! not move. The key is written only once it is NOT the defaults, through
//! `store::document`'s `DocumentRef`, so an untouched file stays what older
//! builds wrote.

use serde::{Deserialize, Deserializer, Serialize};

/// The left sidebar: 220px minimum, 280px default, 420px maximum.
pub const SIDEBAR_MIN: u32 = 220;
pub const SIDEBAR_DEFAULT: u32 = 280;
pub const SIDEBAR_MAX: u32 = 420;

/// The right status panel: 280px minimum, 320px default, 420px maximum.
pub const STATUS_MIN: u32 = 280;
pub const STATUS_DEFAULT: u32 = 320;
pub const STATUS_MAX: u32 = 420;

/// The agent/subagent thread drawer: 260px minimum, 360px default, 900px maximum.
pub const THREAD_MIN: u32 = 260;
pub const THREAD_DEFAULT: u32 = 360;
pub const THREAD_MAX: u32 = 900;

/// The terminal view of the right panel: 280px minimum, 480px default, 900px
/// maximum. It has its own width because a terminal needs much more room than
/// the status panel, whose own cap stays where it was.
pub const TERMINAL_MIN: u32 = 280;
pub const TERMINAL_DEFAULT: u32 = 480;
pub const TERMINAL_MAX: u32 = 900;

/// The stored widths of the resizable panels, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelWidths {
    pub sidebar: u32,
    pub status: u32,
    pub thread: u32,
    pub terminal: u32,
}

impl Default for PanelWidths {
    fn default() -> Self {
        Self {
            sidebar: SIDEBAR_DEFAULT,
            status: STATUS_DEFAULT,
            thread: THREAD_DEFAULT,
            terminal: TERMINAL_DEFAULT,
        }
    }
}

impl PanelWidths {
    /// The same widths with every member clamped into its own panel's range.
    pub fn clamped(self) -> Self {
        Self {
            sidebar: clamp(self.sidebar, SIDEBAR_MIN, SIDEBAR_MAX),
            status: clamp(self.status, STATUS_MIN, STATUS_MAX),
            thread: clamp(self.thread, THREAD_MIN, THREAD_MAX),
            terminal: clamp(self.terminal, TERMINAL_MIN, TERMINAL_MAX),
        }
    }
}

fn clamp(value: u32, min: u32, max: u32) -> u32 {
    value.clamp(min, max)
}

/// The stored widths, or the defaults for an absent, unknown-shaped or mistyped
/// value, so the rest of the document survives what this field holds. Each
/// stored member is read on its own and clamped to its panel's range; a missing
/// member or one that is not a non-negative integer falls back to its default.
pub(crate) fn or_default<'de, D>(deserializer: D) -> Result<PanelWidths, D::Error>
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

fn parse(value: &serde_json::Value) -> Option<PanelWidths> {
    let object = value.as_object()?;
    Some(PanelWidths {
        sidebar: member(object, "sidebar", SIDEBAR_DEFAULT, SIDEBAR_MIN, SIDEBAR_MAX),
        status: member(object, "status", STATUS_DEFAULT, STATUS_MIN, STATUS_MAX),
        thread: member(object, "thread", THREAD_DEFAULT, THREAD_MIN, THREAD_MAX),
        terminal: member(
            object,
            "terminal",
            TERMINAL_DEFAULT,
            TERMINAL_MIN,
            TERMINAL_MAX,
        ),
    })
}

fn member(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
    default: u32,
    min: u32,
    max: u32,
) -> u32 {
    object
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .map(|value| clamp(value.min(u64::from(u32::MAX)) as u32, min, max))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Holder {
        #[serde(default, deserialize_with = "or_default")]
        widths: PanelWidths,
    }

    fn read(value: serde_json::Value) -> PanelWidths {
        serde_json::from_value::<Holder>(serde_json::json!({ "widths": value }))
            .unwrap()
            .widths
    }

    #[test]
    fn defaults_are_the_documented_widths_and_sit_inside_their_ranges() {
        let defaults = PanelWidths::default();
        assert_eq!(
            (defaults.sidebar, defaults.status, defaults.thread),
            (280, 320, 360)
        );
        assert!(defaults.sidebar >= SIDEBAR_MIN && defaults.sidebar <= SIDEBAR_MAX);
        assert!(defaults.status >= STATUS_MIN && defaults.status <= STATUS_MAX);
        assert!(defaults.thread >= THREAD_MIN && defaults.thread <= THREAD_MAX);
        assert_eq!(defaults.terminal, TERMINAL_DEFAULT);
    }

    #[test]
    fn clamping_applies_each_panels_own_range() {
        assert_eq!(
            PanelWidths {
                sidebar: 1,
                status: 9_999,
                thread: 400,
                terminal: 9_999,
            }
            .clamped(),
            PanelWidths {
                sidebar: SIDEBAR_MIN,
                status: STATUS_MAX,
                thread: 400,
                terminal: TERMINAL_MAX,
            }
        );
        assert_eq!(
            PanelWidths {
                sidebar: 420,
                status: 280,
                thread: 260,
                terminal: 1,
            }
            .clamped(),
            PanelWidths {
                sidebar: SIDEBAR_MAX,
                status: STATUS_MIN,
                thread: THREAD_MIN,
                terminal: TERMINAL_MIN,
            }
        );
    }

    #[test]
    fn a_missing_or_mistyped_value_reads_as_the_defaults() {
        for value in [
            serde_json::json!(null),
            serde_json::json!("wide"),
            serde_json::json!([280, 320]),
            serde_json::json!({ "sidebar": "wide", "status": true, "thread": -4 }),
        ] {
            assert_eq!(read(value), PanelWidths::default());
        }
    }

    #[test]
    fn each_member_is_parsed_and_clamped_on_its_own() {
        assert_eq!(
            read(serde_json::json!({
                "sidebar": 100,
                "status": 600,
                "thread": "tall",
                "terminal": 9_999
            })),
            PanelWidths {
                sidebar: SIDEBAR_MIN,
                status: STATUS_MAX,
                thread: THREAD_DEFAULT,
                terminal: TERMINAL_MAX,
            }
        );
        assert_eq!(
            read(serde_json::json!({ "status": 360 })),
            PanelWidths {
                status: 360,
                ..PanelWidths::default()
            }
        );
    }
}
