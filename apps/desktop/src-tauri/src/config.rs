//! The app config as the bridge holds it: one snapshot, read once at startup and
//! written back through one writer (`ConfigWriter`).
//!
//! The file is [`gentle_runtime::app_config`]'s
//! (`<roaming app data>/gentle-desk/config.json`). Reading it is disk I/O, so it
//! happens here, once, BEFORE the holder exists and never under a lock. The
//! holder then keeps the snapshot and replaces it as a whole when the config
//! changes.
//!
//! A run with no config path holds the empty config in memory: nothing is read
//! and nothing is ever saved back, and the run says so once
//! (`NO_PATH_NOTICE`), because a user whose settings folder was not found must
//! never be left thinking their settings are being kept.

use std::path::{Path, PathBuf};

use gentle_runtime::app_config::{self, AppConfig, Loaded};

mod writer;

pub use writer::{ConfigWriter, SaveFailure};

/// The one line a run with no config path shows the user: the settings folder
/// could not be found, so nothing is read and nothing is written this run. It
/// stays for the whole run, because the condition does, and it is a notice
/// (`ViewState::config_notice`), never a failure of what the user asked for.
const NO_PATH_NOTICE: &str =
    "The settings folder could not be found, so gentle-desk started with an empty \
     config and your settings will not persist this run.";

/// The config of this run, and what the user should be told about the file it
/// came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigSnapshot {
    pub config: AppConfig,
    /// The reason the config file could not be used or could not be written, as
    /// [`ConfigNotice::message`] puts it for a file that could not be read: one
    /// line of plain text, `None` when the file was read or was not there and
    /// every save worked.
    ///
    /// [`ConfigNotice::message`]: gentle_runtime::app_config::ConfigNotice::message
    pub notice: Option<String>,
}

impl ConfigSnapshot {
    /// The snapshot of the config file at `path` as it was read, or the empty
    /// config when this run has no config path at all.
    ///
    /// The two cases are told apart: a path whose file is not there yet is the
    /// normal first run and says nothing, while no path means the settings
    /// folder could not be found, which the run reports once
    /// ([`NO_PATH_NOTICE`]) and never by failing.
    pub fn at(path: Option<&Path>) -> Self {
        match path {
            Some(path) => Self::of(app_config::load(path)),
            None => Self {
                config: AppConfig::default(),
                notice: Some(NO_PATH_NOTICE.to_owned()),
            },
        }
    }

    /// The path of the config file of this run, located from the roaming
    /// config base directory ([`gentle_backend::dirs::config_root`]: `APPDATA`
    /// when set, else `$XDG_CONFIG_HOME` / `$HOME/.config` on Unix) through
    /// [`app_config::config_path`]: the one path both the startup read and the
    /// writer use.
    pub fn path_from_env() -> Option<PathBuf> {
        let root = gentle_backend::dirs::config_root();
        app_config::config_path(root.as_deref().map(Path::as_os_str))
    }

    /// The snapshot of the config file of this run.
    pub fn from_env() -> Self {
        Self::at(Self::path_from_env().as_deref())
    }

    fn of(loaded: Loaded) -> Self {
        Self {
            config: loaded.config,
            notice: loaded.notice.map(|notice| notice.message()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gentle_backend::dirs::DirEnv;

    fn os(dir: &Path) -> Option<std::ffi::OsString> {
        Some(dir.as_os_str().to_os_string())
    }

    #[test]
    fn config_path_resolves_under_the_xdg_config_dir_when_legacy_is_unset() {
        let root = tempfile::tempdir().unwrap();
        let xdg_config = root.path().join("config");
        let env = DirEnv {
            appdata: None,
            xdg_config_home: os(&xdg_config),
            home: os(&root.path().join("home")),
            windows: false,
            ..DirEnv::default()
        };
        let root = env.config_root();
        let path = app_config::config_path(root.as_deref().map(Path::as_os_str)).unwrap();
        assert_eq!(path, xdg_config.join("gentle-desk").join("config.json"));
    }

    #[test]
    fn config_path_keeps_using_the_legacy_appdata_when_set() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("appdata");
        let env = DirEnv {
            appdata: os(&legacy),
            xdg_config_home: os(&root.path().join("config")),
            home: os(&root.path().join("home")),
            windows: false,
            ..DirEnv::default()
        };
        let root = env.config_root();
        let path = app_config::config_path(root.as_deref().map(Path::as_os_str)).unwrap();
        assert_eq!(path, legacy.join("gentle-desk").join("config.json"));
    }
}
