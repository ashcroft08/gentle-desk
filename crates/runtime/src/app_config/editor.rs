//! The Files / Editor preferences (settings-improvements T1): the default
//! markdown view, editor font size, tab size, word wrap and large-file syntax
//! highlighting threshold.
//!
//! An ADDITIVE field of config version 1, read LENIENTLY like the panel widths:
//! an absent value, one that is not an object, or a member that is not the
//! expected type reads as its default, and a stored number outside its range is
//! clamped (or snapped to the nearest allowed tab size). The rest of the
//! document survives whatever this field holds, the document version does not
//! move, and the key is written only once it is NOT the defaults.

use serde::{Deserialize, Deserializer, Serialize};

/// The font size of the text editor, in CSS pixels.
pub const EDITOR_FONT_SIZE_MIN: u32 = 10;
pub const EDITOR_FONT_SIZE_DEFAULT: u32 = 13;
pub const EDITOR_FONT_SIZE_MAX: u32 = 24;

/// The allowed indentation widths of the editor.
pub const EDITOR_TAB_SIZES: [u32; 3] = [2, 4, 8];
pub const EDITOR_TAB_SIZE_DEFAULT: u32 = 2;

/// The large-file threshold, in kilobytes, above which syntax highlighting is
/// skipped. The current editor skips highlighting past 200,000 characters.
pub const EDITOR_HIGHLIGHT_LIMIT_KB_MIN: u32 = 32;
pub const EDITOR_HIGHLIGHT_LIMIT_KB_DEFAULT: u32 = 200;
pub const EDITOR_HIGHLIGHT_LIMIT_KB_MAX: u32 = 1_024;

/// Which markdown view the file drawer opens in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MarkdownView {
    #[default]
    #[serde(rename = "preview")]
    Preview,
    #[serde(rename = "split")]
    Split,
    #[serde(rename = "edit")]
    Edit,
}

impl MarkdownView {
    pub const ALL: [MarkdownView; 3] = [
        MarkdownView::Preview,
        MarkdownView::Split,
        MarkdownView::Edit,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            MarkdownView::Preview => "preview",
            MarkdownView::Split => "split",
            MarkdownView::Edit => "edit",
        }
    }

    pub fn from_name(name: &str) -> Option<MarkdownView> {
        MarkdownView::ALL
            .into_iter()
            .find(|view| view.as_str() == name)
    }
}

/// The Files / Editor preferences of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorPrefs {
    pub markdown_view: MarkdownView,
    pub font_size: u32,
    pub tab_size: u32,
    pub word_wrap: bool,
    pub highlight_limit_kb: u32,
}

impl Default for EditorPrefs {
    fn default() -> Self {
        Self {
            markdown_view: MarkdownView::default(),
            font_size: EDITOR_FONT_SIZE_DEFAULT,
            tab_size: EDITOR_TAB_SIZE_DEFAULT,
            word_wrap: false,
            highlight_limit_kb: EDITOR_HIGHLIGHT_LIMIT_KB_DEFAULT,
        }
    }
}

impl EditorPrefs {
    /// The same preferences with every numeric member clamped into its range.
    pub fn clamped(self) -> Self {
        Self {
            font_size: self
                .font_size
                .clamp(EDITOR_FONT_SIZE_MIN, EDITOR_FONT_SIZE_MAX),
            tab_size: clamp_tab_size(self.tab_size),
            highlight_limit_kb: self
                .highlight_limit_kb
                .clamp(EDITOR_HIGHLIGHT_LIMIT_KB_MIN, EDITOR_HIGHLIGHT_LIMIT_KB_MAX),
            ..self
        }
    }
}

/// Snaps a stored tab size to one of the allowed widths: 2, 4 or 8.
pub fn clamp_tab_size(value: u32) -> u32 {
    if value <= 2 {
        2
    } else if value <= 4 {
        4
    } else {
        8
    }
}

/// Reads the stored editor preferences leniently: a missing or unknown-shaped
/// value reads as the defaults, and each member of an object is read on its own
/// and clamped into its range, so the rest of the document survives.
pub(crate) fn or_default<'de, D>(deserializer: D) -> Result<EditorPrefs, D::Error>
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

fn parse(value: &serde_json::Value) -> Option<EditorPrefs> {
    let object = value.as_object()?;
    Some(EditorPrefs {
        markdown_view: object
            .get("markdown_view")
            .and_then(serde_json::Value::as_str)
            .and_then(MarkdownView::from_name)
            .unwrap_or_default(),
        font_size: number_member(
            object,
            "font_size",
            EDITOR_FONT_SIZE_DEFAULT,
            EDITOR_FONT_SIZE_MIN,
            EDITOR_FONT_SIZE_MAX,
        ),
        tab_size: object
            .get("tab_size")
            .and_then(serde_json::Value::as_u64)
            .map(|value| clamp_tab_size(value.min(u64::from(u32::MAX)) as u32))
            .unwrap_or(EDITOR_TAB_SIZE_DEFAULT),
        word_wrap: object
            .get("word_wrap")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        highlight_limit_kb: number_member(
            object,
            "highlight_limit_kb",
            EDITOR_HIGHLIGHT_LIMIT_KB_DEFAULT,
            EDITOR_HIGHLIGHT_LIMIT_KB_MIN,
            EDITOR_HIGHLIGHT_LIMIT_KB_MAX,
        ),
    })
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
        prefs: EditorPrefs,
    }

    fn read(value: serde_json::Value) -> EditorPrefs {
        serde_json::from_value::<Holder>(serde_json::json!({ "prefs": value }))
            .unwrap()
            .prefs
    }

    #[test]
    fn defaults_preserve_the_current_editor_behavior() {
        let defaults = EditorPrefs::default();
        assert_eq!(defaults.markdown_view, MarkdownView::Preview);
        assert_eq!(defaults.font_size, 13);
        assert_eq!(defaults.tab_size, 2);
        assert!(!defaults.word_wrap, "the textarea wraps off today");
        assert_eq!(defaults.highlight_limit_kb, 200);
    }

    #[test]
    fn every_markdown_view_round_trips_and_reads_its_stored_name() {
        for view in MarkdownView::ALL {
            assert_eq!(MarkdownView::from_name(view.as_str()), Some(view));
        }
        assert_eq!(MarkdownView::from_name("Preview"), None);
    }

    #[test]
    fn a_missing_or_mistyped_value_reads_as_the_defaults() {
        for value in [
            serde_json::json!(null),
            serde_json::json!("split"),
            serde_json::json!([2, 4]),
            serde_json::json!({
                "markdown_view": "reader",
                "font_size": "big",
                "tab_size": "four",
                "word_wrap": "yes",
                "highlight_limit_kb": true
            }),
        ] {
            assert_eq!(read(value), EditorPrefs::default());
        }
    }

    #[test]
    fn each_member_is_parsed_and_clamped_on_its_own() {
        assert_eq!(
            read(serde_json::json!({
                "markdown_view": "split",
                "font_size": 99,
                "tab_size": 7,
                "word_wrap": true,
                "highlight_limit_kb": 2
            })),
            EditorPrefs {
                markdown_view: MarkdownView::Split,
                font_size: EDITOR_FONT_SIZE_MAX,
                tab_size: 8,
                word_wrap: true,
                highlight_limit_kb: EDITOR_HIGHLIGHT_LIMIT_KB_MIN,
            }
        );
        assert_eq!(
            read(serde_json::json!({
                "font_size": 1,
                "tab_size": 3,
                "highlight_limit_kb": 9_999
            })),
            EditorPrefs {
                font_size: EDITOR_FONT_SIZE_MIN,
                tab_size: 4,
                highlight_limit_kb: EDITOR_HIGHLIGHT_LIMIT_KB_MAX,
                ..EditorPrefs::default()
            }
        );
    }

    #[test]
    fn tab_sizes_snap_to_the_allowed_widths() {
        assert_eq!(clamp_tab_size(0), 2);
        assert_eq!(clamp_tab_size(2), 2);
        assert_eq!(clamp_tab_size(3), 4);
        assert_eq!(clamp_tab_size(4), 4);
        assert_eq!(clamp_tab_size(5), 8);
        assert_eq!(clamp_tab_size(8), 8);
        assert_eq!(clamp_tab_size(40), 8);
    }
}
