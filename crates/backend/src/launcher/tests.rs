use super::*;
use std::fs;

const NPM_SHIM: &str = "@ECHO off\r\nGOTO start\r\n:start\r\nSETLOCAL\r\nIF EXIST \"%dp0%\\node.exe\" (\r\n  SET \"_prog=%dp0%\\node.exe\"\r\n) ELSE (\r\n  SET \"_prog=node\"\r\n)\r\nendLocal & goto #_undefined_# 2>NUL || title %COMSPEC% & \"%_prog%\"  \"%dp0%\\node_modules\\gentle-pi\\bin\\gentle-shell.mjs\" %*\r\n";

const ENTRY: &str = "node_modules\\gentle-pi\\bin\\gentle-shell.mjs";

/// A fake npm global dir: the shim, plus the entry it points at when asked.
fn npm_dir(with_entry: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("gentle-shell.cmd"), NPM_SHIM).unwrap();
    if with_entry {
        let bin = dir.path().join("node_modules/gentle-pi/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("gentle-shell.mjs"), "").unwrap();
    }
    dir
}

fn on_path(dirs: &[&Path]) -> LauncherEnv {
    LauncherEnv {
        gentle_shell_bin: None,
        path: Some(std::env::join_paths(dirs).unwrap()),
        extra_dirs: Vec::new(),
        bundled_runtime: None,
    }
}

fn with_bin(bin: &Path) -> LauncherEnv {
    LauncherEnv {
        gentle_shell_bin: Some(bin.into()),
        path: None,
        extra_dirs: Vec::new(),
        bundled_runtime: None,
    }
}

fn searching(path: &[&Path], extra: &[&Path]) -> LauncherEnv {
    LauncherEnv {
        gentle_shell_bin: None,
        path: Some(std::env::join_paths(path).unwrap()),
        extra_dirs: extra.iter().map(|d| d.to_path_buf()).collect(),
        bundled_runtime: None,
    }
}

/// A fake runtime/shell tree: portable Node only (node.exe and bundled npm),
/// never a private gentle-pi copy.
fn bundled_node_runtime() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let node = dir.path().join("node");
    fs::create_dir_all(&node).unwrap();
    fs::write(node.join("node.exe"), "").unwrap();
    let npm = node.join("node_modules/npm/bin");
    fs::create_dir_all(&npm).unwrap();
    fs::write(npm.join("npm-cli.js"), "").unwrap();
    dir
}

#[test]
fn global_shim_resolves_over_a_bundled_runtime_with_bundled_node_env() {
    let bundled = bundled_node_runtime();
    let global = npm_dir(true);
    let existing = tempfile::tempdir().unwrap();
    let env = LauncherEnv {
        gentle_shell_bin: None,
        path: Some(std::env::join_paths([existing.path()]).unwrap()),
        extra_dirs: vec![global.path().to_path_buf()],
        bundled_runtime: Some(bundled.path().to_path_buf()),
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(launcher.program, bundled.path().join("node/node.exe"));
    assert_eq!(
        launcher.args,
        vec![OsString::from(global.path().join(ENTRY))],
        "the global shim is resolved, never a bundled app"
    );
    let values: std::collections::BTreeMap<OsString, OsString> =
        launcher.env.iter().cloned().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();
    assert_eq!(
        parts,
        vec![bundled.path().join("node"), existing.path().to_path_buf()],
        "the bundled node directory comes first on PATH"
    );
    assert_eq!(
        values.get(&OsString::from("npm_config_prefix")),
        Some(&global.path().to_path_buf().into_os_string()),
        "npm_config_prefix points at the global npm folder (extra_dirs[0])"
    );

    // A global shim on PATH resolves the same way when the runtime is present.
    let path_shim = npm_dir(true);
    let env = LauncherEnv {
        gentle_shell_bin: None,
        path: Some(std::env::join_paths([path_shim.path()]).unwrap()),
        extra_dirs: vec![global.path().to_path_buf()],
        bundled_runtime: Some(bundled.path().to_path_buf()),
    };
    let launcher = resolve_for(&env, true).unwrap();
    assert_eq!(
        launcher.args,
        vec![OsString::from(path_shim.path().join(ENTRY))]
    );
}

#[test]
fn env_additions_prefix_the_path_and_take_an_optional_npm_prefix() {
    let bundled = bundled_node_runtime();
    let existing = tempfile::tempdir().unwrap();
    let old_path = std::env::join_paths([existing.path()]).unwrap();
    let env = LauncherEnv {
        path: Some(old_path.clone()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };
    let runtime = BundledRuntime::detect(&env, true).expect("the fake runtime is detected");
    let global = Path::new(r"C:\Users\someone\AppData\Roaming\npm");

    let additions = runtime.env_additions(Some(&old_path), Some(global));
    let values: std::collections::BTreeMap<OsString, OsString> = additions.into_iter().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();
    assert_eq!(
        parts,
        vec![bundled.path().join("node"), existing.path().to_path_buf()]
    );
    assert_eq!(
        values.get(&OsString::from("npm_config_prefix")),
        Some(&global.as_os_str().to_os_string())
    );

    let additions = runtime.env_additions(Some(&old_path), None);
    let values: std::collections::BTreeMap<OsString, OsString> = additions.into_iter().collect();
    assert!(values.contains_key(&OsString::from("PATH")));
    assert!(
        !values.contains_key(&OsString::from("npm_config_prefix")),
        "without a prefix no npm_config_prefix is added"
    );
}

#[test]
fn env_additions_do_not_duplicate_the_bundled_node_dir() {
    let bundled = bundled_node_runtime();
    let existing = tempfile::tempdir().unwrap();
    let node_dir = bundled.path().join("node");
    let old_path = std::env::join_paths([existing.path(), node_dir.as_path()]).unwrap();
    let env = LauncherEnv {
        path: Some(old_path.clone()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };
    let runtime = BundledRuntime::detect(&env, true).expect("the fake runtime is detected");

    let additions = runtime.env_additions(Some(&old_path), None);
    let values: std::collections::BTreeMap<OsString, OsString> = additions.into_iter().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();

    assert_eq!(
        parts,
        vec![node_dir.clone(), existing.path().to_path_buf()],
        "the bundled node directory stays first and is not repeated"
    );
    assert_eq!(parts.iter().filter(|part| **part == node_dir).count(), 1);
}

#[test]
fn env_override_global_shim_uses_the_shim_node_and_global_prefix_env() {
    let bundled = bundled_node_runtime();
    let global = npm_dir(true);
    fs::write(global.path().join("node.exe"), "").unwrap();
    let existing = tempfile::tempdir().unwrap();
    let env = LauncherEnv {
        gentle_shell_bin: Some(global.path().join("gentle-shell.cmd").into_os_string()),
        path: Some(std::env::join_paths([existing.path()]).unwrap()),
        extra_dirs: vec![global.path().to_path_buf()],
        bundled_runtime: Some(bundled.path().to_path_buf()),
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(
        launcher.program,
        global.path().join("node.exe"),
        "the node.exe beside the shim is used, not the bundled node"
    );
    assert_eq!(
        launcher.args,
        vec![OsString::from(global.path().join(ENTRY))]
    );
    let values: std::collections::BTreeMap<OsString, OsString> =
        launcher.env.iter().cloned().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();
    assert_eq!(
        parts,
        vec![bundled.path().join("node"), existing.path().to_path_buf()],
        "the bundled node directory comes first on PATH"
    );
    assert_eq!(
        values.get(&OsString::from("npm_config_prefix")),
        Some(&global.path().to_path_buf().into_os_string()),
        "npm_config_prefix points at the global npm folder holding the shim"
    );
}

#[test]
fn global_shim_in_extra_dirs_updates_the_global_prefix() {
    let bundled = bundled_node_runtime();
    let global = npm_dir(true);
    let env = LauncherEnv {
        gentle_shell_bin: None,
        path: None,
        extra_dirs: vec![global.path().to_path_buf()],
        bundled_runtime: Some(bundled.path().to_path_buf()),
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(
        launcher.args,
        vec![OsString::from(global.path().join(ENTRY))]
    );
    let values: std::collections::BTreeMap<OsString, OsString> =
        launcher.env.iter().cloned().collect();
    assert_eq!(
        values.get(&OsString::from("npm_config_prefix")),
        Some(&global.path().to_path_buf().into_os_string()),
        "upgrade/update move the global copy, not a bundled one"
    );
}

#[test]
fn bundled_root_without_node_exe_adds_no_env_and_resolves_nothing() {
    let bundled = bundled_node_runtime();
    fs::remove_file(bundled.path().join("node/node.exe")).unwrap();
    let env = LauncherEnv {
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };

    assert_eq!(BundledRuntime::detect(&env, true), None);
    assert_eq!(
        resolve_for(&env, true).unwrap_err(),
        LauncherError::NotFound,
        "a bundled root without node.exe resolves nothing by itself"
    );

    let global = npm_dir(true);
    let env = LauncherEnv {
        path: Some(std::env::join_paths([global.path()]).unwrap()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };
    let launcher = resolve_for(&env, true).unwrap();
    assert_eq!(
        launcher.args,
        vec![OsString::from(global.path().join(ENTRY))]
    );
    assert!(
        launcher.env.is_empty(),
        "a runtime without node.exe adds no environment"
    );
}

#[test]
fn bundled_runtime_root_uses_the_seam_override_then_runtime_shell_next_to_the_exe() {
    assert_eq!(
        bundled_runtime_root(
            Some(OsString::from("C:/test/runtime")),
            Some(Path::new("C:/install/gentle-desk.exe"))
        ),
        Some(PathBuf::from("C:/test/runtime"))
    );
    assert_eq!(
        bundled_runtime_root(None, Some(Path::new("C:/install/gentle-desk.exe"))),
        Some(PathBuf::from("C:/install/runtime/shell"))
    );
    assert_eq!(bundled_runtime_root(Some(OsString::new()), None), None);
}

#[test]
fn shim_entry_is_extracted() {
    assert_eq!(shim_js_entry(NPM_SHIM).as_deref(), Some(ENTRY));
    assert_eq!(shim_js_entry("@echo off\r\nfoo.exe %*"), None);
}

#[test]
fn cmd_shim_on_path_resolves_to_node_and_the_real_entry() {
    let npm = npm_dir(true);
    let launcher = resolve_for(&on_path(&[npm.path()]), true).unwrap();
    assert_eq!(launcher.program, PathBuf::from("node"));
    assert_eq!(launcher.args, vec![OsString::from(npm.path().join(ENTRY))]);
}

#[test]
fn node_exe_beside_the_shim_is_preferred() {
    let npm = npm_dir(true);
    fs::write(npm.path().join("node.exe"), "").unwrap();
    let launcher = resolve_for(&on_path(&[npm.path()]), true).unwrap();
    assert_eq!(launcher.program, npm.path().join("node.exe"));
}

#[test]
fn unreadable_shim_falls_back_to_cmd_c() {
    let npm = npm_dir(false); // the shim points at an entry that is not there
    let launcher = resolve_for(&on_path(&[npm.path()]), true).unwrap();
    assert_eq!(launcher.program, PathBuf::from("cmd.exe"));
    assert_eq!(
        launcher.args,
        vec![
            OsString::from("/c"),
            OsString::from(npm.path().join("gentle-shell.cmd"))
        ]
    );
}

#[test]
fn env_override_with_js_entry_runs_under_node() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("gentle-shell.mjs");
    fs::write(&entry, "").unwrap();
    let launcher = resolve_for(&with_bin(&entry), false).unwrap();
    assert_eq!(launcher.program, PathBuf::from("node"));
    assert_eq!(launcher.args, vec![OsString::from(entry)]);
}

#[test]
fn env_override_with_cmd_shim_is_resolved_too() {
    let npm = npm_dir(true);
    let launcher = resolve_for(&with_bin(&npm.path().join("gentle-shell.cmd")), true).unwrap();
    assert_eq!(launcher.program, PathBuf::from("node"));
    assert_eq!(launcher.args, vec![OsString::from(npm.path().join(ENTRY))]);
}

#[test]
fn env_override_with_plain_binary_runs_directly() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("gentle-shell");
    fs::write(&bin, "").unwrap();
    assert_eq!(
        resolve_for(&with_bin(&bin), false).unwrap(),
        Launcher {
            program: bin,
            args: vec![],
            env: Vec::new(),
        }
    );
}

#[test]
fn missing_override_is_an_error_naming_the_path() {
    let err = resolve_for(&with_bin(Path::new("nope/gentle-shell.mjs")), false).unwrap_err();
    assert!(matches!(err, LauncherError::BinMissing(_)));
    assert!(err.to_string().contains("nope"));
}

#[test]
fn nothing_found_explains_both_options() {
    let empty = tempfile::tempdir().unwrap();
    let err = resolve_for(&on_path(&[empty.path()]), true).unwrap_err();
    assert_eq!(err, LauncherError::NotFound);
    let text = err.to_string();
    assert!(text.contains("npm install -g gentle-pi") && text.contains("GENTLE_SHELL_BIN"));
}

// The npm global folder is where `npm install -g gentle-pi` puts the shim, and
// on Windows it is not usually on PATH, so it is searched after PATH.
#[test]
fn npm_global_folder_is_searched_after_path() {
    let empty = tempfile::tempdir().unwrap();
    let npm = npm_dir(true);

    let launcher = resolve_for(&searching(&[empty.path()], &[npm.path()]), true).unwrap();

    assert_eq!(launcher.program, PathBuf::from("node"));
    assert_eq!(launcher.args, vec![OsString::from(npm.path().join(ENTRY))]);
}

// The extra folders are an injectable field, filled from APPDATA on Windows
// only, so no test has to touch the process environment.
#[test]
fn extra_dirs_hold_the_npm_global_folder_on_windows_only() {
    let appdata = Path::new(r"C:\Users\someone\AppData\Roaming");

    assert_eq!(
        extra_dirs_from(Some(appdata.as_os_str()), true),
        vec![appdata.join("npm")]
    );
    assert!(extra_dirs_from(Some(OsStr::new("")), true).is_empty());
    assert!(extra_dirs_from(None, true).is_empty());
    assert!(extra_dirs_from(Some(appdata.as_os_str()), false).is_empty());
    assert!(LauncherEnv::default().extra_dirs.is_empty());
}

// The message names every place that was looked in, not just PATH.
#[test]
fn nothing_found_names_the_npm_global_folder_too() {
    let empty = tempfile::tempdir().unwrap();
    let err = resolve_for(&searching(&[empty.path()], &[empty.path()]), true).unwrap_err();

    assert_eq!(err, LauncherError::NotFound);
    let text = err.to_string();
    assert!(text.contains("%APPDATA%\\npm"), "{text}");
    assert!(text.contains("PATH"), "{text}");
}

// Preserved: a hit on PATH still comes before the extra folders, and
// GENTLE_SHELL_BIN still comes before both.
#[test]
fn path_hit_still_wins_over_the_extra_folders() {
    let on_path_dir = npm_dir(true);
    let extra = npm_dir(true);

    let launcher = resolve_for(&searching(&[on_path_dir.path()], &[extra.path()]), true).unwrap();

    assert_eq!(
        launcher.args,
        vec![OsString::from(on_path_dir.path().join(ENTRY))]
    );
}

#[test]
fn the_env_override_still_wins_over_path_and_extra_folders() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("gentle-shell.mjs");
    fs::write(&entry, "").unwrap();
    let on_path_dir = npm_dir(true);
    let extra = npm_dir(true);
    let env = LauncherEnv {
        gentle_shell_bin: Some(entry.clone().into_os_string()),
        path: Some(std::env::join_paths([on_path_dir.path()]).unwrap()),
        extra_dirs: vec![extra.path().to_path_buf()],
        bundled_runtime: None,
    };

    assert_eq!(
        resolve_for(&env, true).unwrap(),
        Launcher {
            program: PathBuf::from("node"),
            args: vec![entry.into()],
            env: Vec::new(),
        }
    );
}

#[test]
fn unix_path_lookup_uses_the_plain_name() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("gentle-shell");
    fs::write(&bin, "").unwrap();
    assert_eq!(
        resolve_for(&on_path(&[dir.path()]), false).unwrap().program,
        bin
    );
}

#[test]
fn env_additions_dedup_ignores_case_and_trailing_separators() {
    if !cfg!(windows) {
        return;
    }
    let bundled = bundled_node_runtime();
    let node_dir = bundled.path().join("node");
    let variant = format!("{}\\", node_dir.to_string_lossy().to_ascii_uppercase());
    let other = bundled.path().join("other");
    let old_path =
        std::env::join_paths([PathBuf::from(&variant), other.clone()]).expect("joinable");
    let env = LauncherEnv {
        path: Some(old_path.clone()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };
    let runtime = BundledRuntime::detect(&env, true).expect("the fake runtime is detected");

    let additions = runtime.env_additions(Some(&old_path), None);
    let values: std::collections::BTreeMap<OsString, OsString> = additions.into_iter().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();

    assert_eq!(
        parts,
        vec![node_dir.clone(), other],
        "the cased/trailing-separator duplicate is dropped, canonical dir first"
    );
    assert_eq!(parts.iter().filter(|part| **part == node_dir).count(), 1);
}
