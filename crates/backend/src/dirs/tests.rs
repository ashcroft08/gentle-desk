use super::*;
use std::path::Path;

fn temp_root(label: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let _ = label;
    dir
}

fn os(dir: &Path) -> Option<OsString> {
    Some(dir.as_os_str().to_os_string())
}

#[test]
fn unix_without_legacy_variables_follows_the_xdg_base_dirs() {
    let root = temp_root("xdg");
    let config = root.path().join("config");
    let cache = root.path().join("cache");
    let data = root.path().join("data");
    let home = root.path().join("home");
    let env = DirEnv {
        appdata: None,
        local_app_data: None,
        xdg_config_home: os(&config),
        xdg_cache_home: os(&cache),
        xdg_data_home: os(&data),
        home: os(&home),
        windows: false,
    };

    assert_eq!(env.config_root(), Some(config));
    assert_eq!(env.cache_root(), Some(cache));
    assert_eq!(env.data_root(), Some(data.clone()));
    assert_eq!(env.roaming_data_root(), Some(data));
}

#[test]
fn unix_without_xdg_uses_the_home_dot_folders() {
    let root = temp_root("home");
    let home = root.path().join("home");
    let env = DirEnv {
        appdata: None,
        local_app_data: None,
        xdg_config_home: None,
        xdg_cache_home: Some(OsString::new()),
        xdg_data_home: None,
        home: os(&home),
        windows: false,
    };

    assert_eq!(env.config_root(), Some(home.join(".config")));
    assert_eq!(env.cache_root(), Some(home.join(".cache")));
    assert_eq!(env.data_root(), Some(home.join(".local").join("share")));
    assert_eq!(
        env.roaming_data_root(),
        Some(home.join(".local").join("share"))
    );
}

#[test]
fn legacy_variables_win_when_set_even_on_unix() {
    let root = temp_root("legacy");
    let appdata = root.path().join("appdata");
    let local = root.path().join("localappdata");
    let env = DirEnv {
        appdata: os(&appdata),
        local_app_data: os(&local),
        xdg_config_home: os(&root.path().join("config")),
        xdg_cache_home: os(&root.path().join("cache")),
        xdg_data_home: os(&root.path().join("data")),
        home: os(&root.path().join("home")),
        windows: false,
    };

    assert_eq!(env.config_root(), Some(appdata.clone()));
    assert_eq!(env.cache_root(), Some(local.clone()));
    assert_eq!(env.data_root(), Some(local));
    assert_eq!(env.roaming_data_root(), Some(appdata));
}

#[test]
fn windows_without_legacy_variables_keeps_the_none_answer() {
    let root = temp_root("windows");
    let env = DirEnv {
        appdata: None,
        local_app_data: Some(OsString::new()),
        xdg_config_home: os(&root.path().join("config")),
        xdg_cache_home: os(&root.path().join("cache")),
        xdg_data_home: os(&root.path().join("data")),
        home: os(&root.path().join("home")),
        windows: true,
    };

    assert_eq!(env.config_root(), None);
    assert_eq!(env.cache_root(), None);
    assert_eq!(env.data_root(), None);
    assert_eq!(env.roaming_data_root(), None);
}
