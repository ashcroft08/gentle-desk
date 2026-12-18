//! Windowless test of the bundled Node runtime seam (gentle-shell-machine,
//! S1-S5): `GENTLE_DESK_BUNDLED_RUNTIME` points at a fake runtime/shell tree
//! carrying portable Node only. The app resolves the machine's global
//! `gentle-shell` shim, gives its children the bundled Node/npm environment
//! and the global npm prefix, and the installer runs that bundled npm against
//! the same global prefix. One test in this file because it sets a process-wide
//! environment variable.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use gentle_backend::launcher::{bundled_runtime, resolve_for, LauncherEnv};
use gentle_desk_lib::shell_install::CommandInstaller;

const NPM_SHIM: &str = "@ECHO off\r\nGOTO start\r\n:start\r\nSETLOCAL\r\nIF EXIST \"%dp0%\\node.exe\" (\r\n  SET \"_prog=%dp0%\\node.exe\"\r\n) ELSE (\r\n  SET \"_prog=node\"\r\n)\r\nendLocal & goto #_undefined_# 2>NUL || title %COMSPEC% & \"%_prog%\"  \"%dp0%\\node_modules\\gentle-pi\\bin\\gentle-shell.mjs\" %*\r\n";

fn fake_bundled_runtime(root: &Path) {
    let node = root.join("node");
    fs::create_dir_all(node.join("node_modules/npm/bin")).unwrap();
    fs::write(node.join("node.exe"), "").unwrap();
    fs::write(node.join("node_modules/npm/bin/npm-cli.js"), "").unwrap();
}

fn fake_global_prefix() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("gentle-shell.cmd"), NPM_SHIM).unwrap();
    let bin = dir.path().join("node_modules/gentle-pi/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("gentle-shell.mjs"), "").unwrap();
    dir
}

#[test]
fn the_bundled_runtime_seam_resolves_the_global_shim_and_installs_into_the_global_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let runtime = dir.path().join("runtime/shell");
    fake_bundled_runtime(&runtime);
    let global = fake_global_prefix();

    std::env::set_var("GENTLE_DESK_BUNDLED_RUNTIME", &runtime);
    assert_eq!(
        LauncherEnv::from_process().bundled_runtime.as_deref(),
        Some(runtime.as_path())
    );

    let env = LauncherEnv {
        gentle_shell_bin: None,
        path: None,
        extra_dirs: vec![global.path().to_path_buf()],
        bundled_runtime: Some(runtime.clone()),
    };

    let launcher = resolve_for(&env, true).expect("the global gentle-shell shim resolves");
    assert_eq!(launcher.program, runtime.join("node").join("node.exe"));
    assert_eq!(
        launcher.args,
        vec![OsString::from(
            global
                .path()
                .join("node_modules")
                .join("gentle-pi")
                .join("bin")
                .join("gentle-shell.mjs")
        )],
        "the global gentle-shell shim runs, not a bundled app"
    );
    let launcher_env: BTreeMap<OsString, OsString> = launcher.env.iter().cloned().collect();
    let path = launcher_env
        .get(&OsString::from("PATH"))
        .expect("the bundled node directory is on PATH");
    let parts: Vec<PathBuf> = std::env::split_paths(path).collect();
    assert_eq!(parts, vec![runtime.join("node")]);
    assert_eq!(
        launcher_env.get(&OsString::from("npm_config_prefix")),
        Some(&global.path().to_path_buf().into_os_string()),
        "children of the global launcher update the global prefix"
    );

    let installer = CommandInstaller::npm_with(&env);
    assert_eq!(
        installer.program(),
        runtime.join("node").join("node.exe").as_os_str()
    );
    let expected = vec![
        runtime
            .join("node")
            .join("node_modules")
            .join("npm")
            .join("bin")
            .join("npm-cli.js")
            .into_os_string(),
        OsString::from("install"),
        OsString::from("-g"),
        OsString::from("gentle-pi"),
        OsString::from("--prefix"),
        global.path().to_path_buf().into_os_string(),
    ];
    assert_eq!(installer.args(), expected.as_slice());
    let installer_env: BTreeMap<OsString, OsString> = installer.env().iter().cloned().collect();
    assert_eq!(
        installer_env.get(&OsString::from("npm_config_prefix")),
        Some(&global.path().to_path_buf().into_os_string())
    );

    std::env::remove_var("GENTLE_DESK_BUNDLED_RUNTIME");
}

#[test]
fn env_additions_without_a_prefix_add_path_but_no_npm_config_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let runtime_root = dir.path().join("runtime/shell");
    fake_bundled_runtime(&runtime_root);
    let env = LauncherEnv {
        bundled_runtime: Some(runtime_root.clone()),
        ..LauncherEnv::default()
    };
    let runtime = bundled_runtime(&env).expect("the fake runtime is detected");

    let additions: BTreeMap<OsString, OsString> =
        runtime.env_additions(None, None).into_iter().collect();

    assert_eq!(
        additions.get(&OsString::from("PATH")),
        Some(&runtime_root.join("node").into_os_string())
    );
    assert!(
        !additions.contains_key(&OsString::from("npm_config_prefix")),
        "without a global prefix no npm_config_prefix is added"
    );
}

#[test]
fn npm_with_empty_extra_dirs_has_no_prefix_arg_and_no_terminal_setup() {
    let dir = tempfile::tempdir().unwrap();
    let runtime_root = dir.path().join("runtime/shell");
    fake_bundled_runtime(&runtime_root);
    let env = LauncherEnv {
        gentle_shell_bin: None,
        path: None,
        extra_dirs: Vec::new(),
        bundled_runtime: Some(runtime_root.clone()),
    };

    let installer = CommandInstaller::npm_with(&env);

    assert_eq!(
        installer.program(),
        runtime_root.join("node").join("node.exe").as_os_str()
    );
    let expected = vec![
        runtime_root
            .join("node")
            .join("node_modules")
            .join("npm")
            .join("bin")
            .join("npm-cli.js")
            .into_os_string(),
        OsString::from("install"),
        OsString::from("-g"),
        OsString::from("gentle-pi"),
    ];
    assert_eq!(
        installer.args(),
        expected.as_slice(),
        "no --prefix is passed when there is no global npm folder"
    );
    let installer_env: BTreeMap<OsString, OsString> = installer.env().iter().cloned().collect();
    assert!(installer_env.contains_key(&OsString::from("PATH")));
    assert!(
        !installer_env.contains_key(&OsString::from("npm_config_prefix")),
        "no npm_config_prefix is added without a global npm folder"
    );
}
