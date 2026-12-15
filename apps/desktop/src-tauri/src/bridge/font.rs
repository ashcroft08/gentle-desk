//! The typography setting as the holder keeps it (typography S4, S5).
//!
//! One rule, and it is the theme's rule (`bridge::theme`): both choices are
//! fields of the app config, so they are edited through the same ONE step every
//! config change takes ([`AppStateHolder::update_config`]: read, edit and install
//! under the config lock) and saved by the same writer.
//!
//! ONE intent carries the family and the size together, so they travel through
//! ONE edit: the pair the config already holds changes nothing, moves no
//! revision and asks for no save.
//!
//! The window is asked for nothing. The typography is the page's presentation:
//! the values reach it on the re-emitted slice, and `theme/paint.ts`'s sibling
//! paints the body before its first frame. Nothing here touches the OS chrome,
//! which is the theme's business alone.

use gentle_runtime::app_config::{Font, FontSize};

use super::AppStateHolder;
use crate::contract::{FontSizeView, FontView, ViewState};

impl AppStateHolder {
    /// Chooses the family and the base text size of the whole window: one atomic
    /// config edit, saved by the one writer. Answers the slice to push.
    pub fn set_font(&self, font: FontView, font_size: FontSizeView) -> ViewState {
        self.update_config(|config| {
            // Both members are applied before the answers are combined, so a
            // change of one never hides the other: `|` and never `||`.
            let family = config.set_font(config_font(font));
            family | config.set_font_size(config_size(font_size))
        });
        self.push_view()
    }
}

/// The chosen family as the config document keeps it: the same four names.
fn config_font(font: FontView) -> Font {
    match font {
        FontView::System => Font::System,
        FontView::Arial => Font::Arial,
        FontView::Verdana => Font::Verdana,
        FontView::Georgia => Font::Georgia,
    }
}

/// The chosen size as the config document keeps it: the same four steps.
fn config_size(font_size: FontSizeView) -> FontSize {
    match font_size {
        FontSizeView::S90 => FontSize::S90,
        FontSizeView::S100 => FontSize::S100,
        FontSizeView::S110 => FontSize::S110,
        FontSizeView::S125 => FontSize::S125,
    }
}

/// The family the config holds, as the contract names it: the two enums carry the
/// same four names, so the value never travels as a string that could drift from
/// the stylesheet.
pub(super) fn view_font(font: Font) -> FontView {
    match font {
        Font::System => FontView::System,
        Font::Arial => FontView::Arial,
        Font::Verdana => FontView::Verdana,
        Font::Georgia => FontView::Georgia,
    }
}

/// The base text size the config holds, as the contract names it, the same way.
pub(super) fn view_font_size(font_size: FontSize) -> FontSizeView {
    match font_size {
        FontSize::S90 => FontSizeView::S90,
        FontSize::S100 => FontSizeView::S100,
        FontSize::S110 => FontSizeView::S110,
        FontSize::S125 => FontSizeView::S125,
    }
}
