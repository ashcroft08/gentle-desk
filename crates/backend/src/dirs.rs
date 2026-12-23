//! Per-user base folders of the app on every platform.
//!
//! On Windows the app uses `APPDATA` for roaming config/state and
//! `LOCALAPPDATA` for local data; on Unix neither variable exists, so when the
//! legacy variable is unset or empty this module follows the XDG base
//! directory specification:
//!
//! - [`DirEnv::config_root`]: `$XDG_CONFIG_HOME` else `$HOME/.config`
//! - [`DirEnv::cache_root`]: `$XDG_CACHE_HOME` else `$HOME/.cache`
//! - [`DirEnv::data_root`] and [`DirEnv::roaming_data_root`]: `$XDG_DATA_HOME`
//!   else `$HOME/.local/share`
//!
//! A legacy variable that is set and non-empty still wins on any platform, so
//! Windows stays byte-identical and tests that export `APPDATA`/`LOCALAPPDATA`
//! keep resolving exactly where they did. On Windows with the legacy variable
//! absent there is no XDG fallback: the answer stays `None`, as before.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

/// The environment inputs of the base directory rules, injectable so precedence
/// is testable without touching the process environment.
#[derive(Debug, Clone, Default)]
pub struct DirEnv {
    pub appdata: Option<OsString>,
    pub local_app_data: Option<OsString>,
    pub xdg_config_home: Option<OsString>,
    pub xdg_cache_home: Option<OsString>,
    pub xdg_data_home: Option<OsString>,
    pub home: Option<OsString>,
    /// Whether the target is Windows (`cfg!(windows)` in production).
    pub windows: bool,
}

impl DirEnv {
    pub fn from_process() -> Self {
        Self {
            appdata: std::env::var_os("APPDATA"),
            local_app_data: std::env::var_os("LOCALAPPDATA"),
            xdg_config_home: std::env::var_os("XDG_CONFIG_HOME"),
            xdg_cache_home: std::env::var_os("XDG_CACHE_HOME"),
            xdg_data_home: std::env::var_os("XDG_DATA_HOME"),
            home: std::env::var_os("HOME"),
            windows: cfg!(windows),
        }
    }

    /// The roaming config root: `APPDATA` on Windows (and wherever exported),
    /// else `$XDG_CONFIG_HOME` / `$HOME/.config` on Unix. Used for the app
    /// config file.
    pub fn config_root(&self) -> Option<PathBuf> {
        legacy(self.appdata.as_deref())
            .or_else(|| self.unix_fallback(&self.xdg_config_home, &[".config"]))
    }

    /// The cache root: `LOCALAPPDATA` on Windows (and wherever exported), else
    /// `$XDG_CACHE_HOME` / `$HOME/.cache` on Unix. Used for regenerable files
    /// (session index, notification sound cache).
    pub fn cache_root(&self) -> Option<PathBuf> {
        legacy(self.local_app_data.as_deref())
            .or_else(|| self.unix_fallback(&self.xdg_cache_home, &[".cache"]))
    }

    /// The local data root: `LOCALAPPDATA` on Windows (and wherever exported),
    /// else `$XDG_DATA_HOME` / `$HOME/.local/share` on Unix. Used for durable
    /// app-owned folders (bundled skills).
    pub fn data_root(&self) -> Option<PathBuf> {
        legacy(self.local_app_data.as_deref())
            .or_else(|| self.unix_fallback(&self.xdg_data_home, &[".local", "share"]))
    }

    /// The app-data root for state stored under `APPDATA` on Windows (phone
    /// secret, attachments, push state), else `$XDG_DATA_HOME` /
    /// `$HOME/.local/share` on Unix: durable data, not a cache and not
    /// user-edited config.
    pub fn roaming_data_root(&self) -> Option<PathBuf> {
        legacy(self.appdata.as_deref())
            .or_else(|| self.unix_fallback(&self.xdg_data_home, &[".local", "share"]))
    }

    /// The Unix fallback when the legacy variable is unset/empty: an XDG
    /// variable if set and non-empty, else `$HOME` plus the platform's dot
    /// folder. Windows never falls back: it keeps the legacy resolution.
    fn unix_fallback(&self, xdg: &Option<OsString>, home_parts: &[&str]) -> Option<PathBuf> {
        if self.windows {
            return None;
        }
        if let Some(dir) = xdg
            .as_deref()
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
        {
            return Some(dir);
        }
        let home = self.home.as_deref().filter(|value| !value.is_empty())?;
        Some(
            home_parts
                .iter()
                .fold(PathBuf::from(home), |path, part| path.join(part)),
        )
    }
}

/// The roaming config root of this process (`APPDATA`, else XDG on Unix).
pub fn config_root() -> Option<PathBuf> {
    DirEnv::from_process().config_root()
}

/// The cache root of this process (`LOCALAPPDATA`, else XDG on Unix).
pub fn cache_root() -> Option<PathBuf> {
    DirEnv::from_process().cache_root()
}

/// The local data root of this process (`LOCALAPPDATA`, else XDG on Unix).
pub fn data_root() -> Option<PathBuf> {
    DirEnv::from_process().data_root()
}

/// The app-data root of this process for state kept under `APPDATA` on
/// Windows (`APPDATA`, else XDG data on Unix).
pub fn roaming_data_root() -> Option<PathBuf> {
    DirEnv::from_process().roaming_data_root()
}

fn legacy(value: Option<&OsStr>) -> Option<PathBuf> {
    value
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests;
