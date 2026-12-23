//! Where the session index cache lives.

use std::ffi::OsString;
use std::path::PathBuf;

/// The cache file to use when the user's local app data directory is
/// `local_app_data`, or `None` when there is none to write to.
pub fn cache_file(local_app_data: Option<OsString>) -> Option<PathBuf> {
    let root = local_app_data.filter(|value| !value.is_empty())?;
    Some(
        PathBuf::from(root)
            .join("gentle-desk")
            .join("session-index.json"),
    )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod xdg_tests {
    use super::*;
    use gentle_backend::dirs::DirEnv;
    use std::path::Path;

    fn os(dir: &Path) -> Option<OsString> {
        Some(dir.as_os_str().to_os_string())
    }

    #[test]
    fn cache_file_resolves_under_the_xdg_cache_dir_when_legacy_is_unset() {
        let root = tempfile::tempdir().unwrap();
        let xdg_cache = root.path().join("cache");
        let env = DirEnv {
            local_app_data: None,
            xdg_cache_home: os(&xdg_cache),
            home: os(&root.path().join("home")),
            ..DirEnv::default()
        };
        let path = cache_file(env.cache_root().map(PathBuf::into_os_string)).unwrap();
        assert_eq!(
            path,
            xdg_cache.join("gentle-desk").join("session-index.json")
        );
    }

    #[test]
    fn cache_file_keeps_using_the_legacy_local_app_data_when_set() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("localappdata");
        let env = DirEnv {
            local_app_data: os(&legacy),
            xdg_cache_home: os(&root.path().join("cache")),
            home: os(&root.path().join("home")),
            ..DirEnv::default()
        };
        let path = cache_file(env.cache_root().map(PathBuf::into_os_string)).unwrap();
        assert_eq!(
            path,
            legacy.join("gentle-desk").join("session-index.json")
        );
    }
}
