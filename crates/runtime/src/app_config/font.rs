//! The font family and the base text size the whole window is drawn in
//! (typography, `odd/tasks/appearance-typography.md` S4), named exactly as the
//! approved artboard (`design/appearance-typography/01-typography.html`) and the
//! stylesheet name them.
//!
//! One spelling for three places, so nothing has to be translated: the value
//! stored in the config file, the value the contract carries to the web side,
//! and the family list the page paints with. The four families are the ones the
//! system ships, so no choice waits for a font to be installed: Inter is left
//! out on purpose.
//!
//! The size is a UNIT enum and never a float: [`AppConfig`](super::AppConfig)
//! compares with `Eq`, and the four steps of the scale are exactly what the
//! artboard draws over the 14px base.
//!
//! Reading is LENIENT on purpose, like [`Theme`](super::Theme): both are
//! additive fields of a document that also holds the user's workspaces, so a
//! value this version does not know loads as the default instead of turning the
//! whole file into a damaged one (`or_default`, `size_or_default`). Nothing is
//! ever migrated or moved aside for them.

use serde::{Deserialize, Deserializer, Serialize};

/// The family the whole window is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Font {
    /// The reader's own interface font, and the family of a config file that
    /// does not name one.
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "arial")]
    Arial,
    #[serde(rename = "verdana")]
    Verdana,
    #[serde(rename = "georgia")]
    Georgia,
}

impl Font {
    /// The four families in the order the picker draws them.
    pub const ALL: [Font; 4] = [Font::System, Font::Arial, Font::Verdana, Font::Georgia];

    /// The name the file stores, the contract carries and the picker draws.
    pub fn as_str(self) -> &'static str {
        match self {
            Font::System => "system",
            Font::Arial => "arial",
            Font::Verdana => "verdana",
            Font::Georgia => "georgia",
        }
    }

    /// The CSS family list this choice paints, spelled once here and nowhere
    /// else: the system list is exactly the `body` list of
    /// `apps/desktop/src/app.css`, so choosing it draws today's window, and the
    /// other three are the ratified spellings of the approved artboard
    /// (`design/appearance-typography/01-typography.html`).
    pub fn css_stack(self) -> &'static str {
        match self {
            Font::System => {
                "-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
            }
            Font::Arial => "Arial, 'Helvetica Neue', Helvetica, sans-serif",
            Font::Verdana => "Verdana, Geneva, Tahoma, sans-serif",
            Font::Georgia => "Georgia, 'Times New Roman', serif",
        }
    }

    /// The family `name` spells, `None` for anything else. Exact: the names are
    /// the ones the file stores, so `System` names no family.
    pub fn from_name(name: &str) -> Option<Font> {
        Font::ALL.into_iter().find(|font| font.as_str() == name)
    }
}

/// One step of the base text size, over the 14px the window draws today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FontSize {
    #[serde(rename = "90")]
    S90,
    /// The size the window has always been drawn at, and the size of a config
    /// file that names none.
    #[default]
    #[serde(rename = "100")]
    S100,
    #[serde(rename = "110")]
    S110,
    #[serde(rename = "125")]
    S125,
}

impl FontSize {
    /// The four steps in the order the picker draws them. 150% is out by the
    /// approved artboard, so it is not a name this version knows.
    pub const ALL: [FontSize; 4] = [
        FontSize::S90,
        FontSize::S100,
        FontSize::S110,
        FontSize::S125,
    ];

    /// The name the file stores, the contract carries and the picker draws.
    pub fn as_str(self) -> &'static str {
        match self {
            FontSize::S90 => "90",
            FontSize::S100 => "100",
            FontSize::S110 => "110",
            FontSize::S125 => "125",
        }
    }

    /// The step as the percentage of the base text size it is: the unit enum IS
    /// the scale, so no float is stored or compared anywhere.
    pub fn percent(self) -> u32 {
        match self {
            FontSize::S90 => 90,
            FontSize::S100 => 100,
            FontSize::S110 => 110,
            FontSize::S125 => 125,
        }
    }

    /// The step `name` spells, `None` for anything else. Exact: the names are
    /// the ones the file stores, so `100%` names no step.
    pub fn from_name(name: &str) -> Option<FontSize> {
        FontSize::ALL.into_iter().find(|size| size.as_str() == name)
    }
}

/// Reads the stored family: one of the four names, or the default for a value
/// this version does not know - an unknown string, or a value of another type -
/// so the rest of the document (the workspaces) survives what this field holds.
pub(crate) fn or_default<'de, D>(deserializer: D) -> Result<Font, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .and_then(Font::from_name)
        .unwrap_or_default())
}

/// Reads the stored size the same way: one of the four steps, or the default for
/// an unknown string or a value of another type, never a damaged file.
pub(crate) fn size_or_default<'de, D>(deserializer: D) -> Result<FontSize, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .and_then(FontSize::from_name)
        .unwrap_or_default())
}
