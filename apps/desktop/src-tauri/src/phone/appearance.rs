//! What the phone's chrome draws with (phone-access S5): the theme this run
//! paints, and the language this app's words are written in.
//!
//! Both are the DESKTOP's choice and neither is invented here. The language is
//! already on the app state (`AppState::language`, the same field the window's
//! notices are worded through), so the projection reads it with every snapshot.
//! The theme is NOT on the app state: it lives in the app config, which is the
//! holder's, and the phone's projection is built from the state alone. So the
//! app hands the projection its one read of it once at startup
//! ([`watch_theme`], armed by `run`'s setup step) and every snapshot that is
//! built asks that read again - a theme the user changes reaches the phone with
//! the next snapshot, and there is never a second copy to disagree with the
//! config (`theme/paint.ts` says the same thing about the web side).
//!
//! A run that armed nothing (a test, a shell with no config) draws `system`,
//! which is exactly the theme of a run that chose none.

use std::sync::{Arc, OnceLock};

use gentle_core::i18n::Language;
use gentle_runtime::app_config::Theme;

use crate::contract::{LanguageView, PhoneChromeView, ThemeView};

/// How the app answers "which theme does this run hold right now".
pub type ThemeSource = Arc<dyn Fn() -> Theme + Send + Sync>;

/// The app's one read of the theme, armed once at startup.
static THEME: OnceLock<ThemeSource> = OnceLock::new();

/// Arms the read of this run's theme. The first call wins: the theme has one
/// source for the life of the process, and what changes is its answer.
pub fn watch_theme(source: ThemeSource) {
    let _ = THEME.set(source);
}

/// The theme this run holds, as the contract names it.
pub fn theme() -> ThemeView {
    match THEME.get() {
        Some(source) => view_theme(source()),
        // No source armed: the theme of a run that chose none (`theme.css`'s
        // `system`, which is the config's own default).
        None => ThemeView::System,
    }
}

/// The theme as the contract names it: the two enums carry the same six names,
/// so the value never travels as a string that could drift from the stylesheet.
pub fn view_theme(theme: Theme) -> ThemeView {
    match theme {
        Theme::System => ThemeView::System,
        Theme::Dark => ThemeView::Dark,
        Theme::Gentle => ThemeView::Gentle,
        Theme::GentlemanCute => ThemeView::GentlemanCute,
        Theme::GentlemanSexy => ThemeView::GentlemanSexy,
        Theme::Light => ThemeView::Light,
    }
}

/// The language as the contract names it: the two tags the config stores and the
/// web's dictionaries are keyed by.
pub fn view_language(language: Language) -> LanguageView {
    match language {
        Language::En => LanguageView::En,
        Language::Es => LanguageView::Es,
    }
}

/// The chrome every phone snapshot carries (S5).
pub fn chrome(language: Language) -> PhoneChromeView {
    PhoneChromeView {
        language: view_language(language),
        theme: theme(),
    }
}
