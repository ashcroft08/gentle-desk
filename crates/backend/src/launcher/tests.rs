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

/// A fake runtime/shell tree: node.exe, bundled npm, and the gentle-pi package
/// whose package.json names the entry (the real package's shape).
fn bundled_runtime(bin_rel: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let node = dir.path().join("node");
    fs::create_dir_all(&node).unwrap();
    fs::write(node.join("node.exe"), "").unwrap();
    let npm = node.join("node_modules/npm/bin");
    fs::create_dir_all(&npm).unwrap();
    fs::write(npm.join("npm-cli.js"), "").unwrap();
    let package = dir.path().join("app/node_modules/gentle-pi");
    let entry = package.join(bin_rel);
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::write(&entry, "").unwrap();
    fs::write(
        package.join("package.json"),
        format!(
            r#"{{"name":"gentle-pi","bin":{{"gentle-shell":"{}"}}}}"#,
            bin_rel.replace('\\', "/")
        ),
    )
    .unwrap();
    dir
}

#[test]
fn bundled_runtime_is_preferred_over_env_override_path_and_extra_folders() {
    let bundled = bundled_runtime("bin/gentle-shell.mjs");
    let override_dir = tempfile::tempdir().unwrap();
    let override_entry = override_dir.path().join("override.mjs");
    fs::write(&override_entry, "").unwrap();
    let on_path_dir = npm_dir(true);
    let extra = npm_dir(true);
    let env = LauncherEnv {
        gentle_shell_bin: Some(override_entry.into_os_string()),
        path: Some(std::env::join_paths([on_path_dir.path()]).unwrap()),
        extra_dirs: vec![extra.path().to_path_buf()],
        bundled_runtime: Some(bundled.path().to_path_buf()),
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(launcher.program, bundled.path().join("node/node.exe"));
    assert_eq!(
        launcher.args,
        vec![OsString::from(
            bundled
                .path()
                .join("app")
                .join("node_modules")
                .join("gentle-pi")
                .join("bin")
                .join("gentle-shell.mjs")
        )]
    );
}

#[test]
fn bundled_runtime_reads_the_entry_from_package_json_bin() {
    let bundled = bundled_runtime("dist/custom-shell.mjs");
    let env = LauncherEnv {
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(
        launcher.args,
        vec![OsString::from(
            bundled
                .path()
                .join("app")
                .join("node_modules")
                .join("gentle-pi")
                .join("dist")
                .join("custom-shell.mjs")
        )]
    );
}

#[test]
fn bundled_runtime_builds_path_and_npm_prefix_env_additions() {
    let bundled = bundled_runtime("bin/gentle-shell.mjs");
    let existing = tempfile::tempdir().unwrap();
    let old_path = std::env::join_paths([existing.path()]).unwrap();
    let env = LauncherEnv {
        path: Some(old_path.clone()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };

    let launcher = resolve_for(&env, true).unwrap();
    let values: std::collections::BTreeMap<OsString, OsString> =
        launcher.env.iter().cloned().collect();
    let path_value = values.get(&OsString::from("PATH")).expect("PATH is added");
    let parts: Vec<PathBuf> = std::env::split_paths(path_value).collect();
    assert_eq!(
        parts,
        vec![
            bundled.path().join("node"),
            bundled.path().join("app"),
            existing.path().to_path_buf(),
        ],
        "the bundled node and npm prefix directories come first"
    );
    assert_eq!(
        values.get(&OsString::from("npm_config_prefix")),
        Some(&bundled.path().join("app").into_os_string()),
        "npm installs global packages into the bundled app prefix"
    );
}

#[test]
fn bundled_node_without_the_package_falls_back_to_the_existing_lookup() {
    let bundled = bundled_runtime("bin/gentle-shell.mjs");
    fs::remove_dir_all(bundled.path().join("app")).unwrap();
    let npm = npm_dir(true);
    let env = LauncherEnv {
        path: Some(std::env::join_paths([npm.path()]).unwrap()),
        bundled_runtime: Some(bundled.path().to_path_buf()),
        ..LauncherEnv::default()
    };

    let launcher = resolve_for(&env, true).unwrap();

    assert_eq!(launcher.program, PathBuf::from("node"));
    assert_eq!(launcher.args, vec![OsString::from(npm.path().join(ENTRY))]);
    assert!(
        launcher.env.is_empty(),
        "no packaged runtime means no bundled env additions"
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
