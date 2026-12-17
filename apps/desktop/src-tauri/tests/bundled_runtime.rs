//! Windowless test of the bundled runtime test seam (gentle-shell-only T2, S2):
//! `GENTLE_DESK_BUNDLED_RUNTIME` points the real process environment at a fake
//! runtime/shell tree, and `launcher::resolve` prefers it with the env additions
//! every spawn path needs. One test in this file because it sets a process-wide
//! environment variable.

use std::fs;
use std::path::Path;

use gentle_backend::launcher::{resolve, LauncherEnv};
use gentle_desk_lib::shell_install::CommandInstaller;

fn fake_bundled_runtime(root: &Path) {
    let node = root.join("node");
    fs::create_dir_all(node.join("node_modules/npm/bin")).unwrap();
    fs::write(node.join("node.exe"), "").unwrap();
    fs::write(node.join("node_modules/npm/bin/npm-cli.js"), "").unwrap();
    let package = root.join("app/node_modules/gentle-pi");
    fs::create_dir_all(package.join("bin")).unwrap();
    fs::write(package.join("bin/gentle-shell.mjs"), "").unwrap();
    fs::write(
        package.join("package.json"),
        r#"{"name":"gentle-pi","version":"5.4.0","bin":{"gentle-shell":"bin/gentle-shell.mjs"}}"#,
    )
    .unwrap();
}

#[test]
fn the_bundled_runtime_seam_resolves_the_node_entrypoint_and_env() {
    let dir = tempfile::tempdir().unwrap();
    let runtime = dir.path().join("runtime/shell");
    fake_bundled_runtime(&runtime);

    std::env::set_var("GENTLE_DESK_BUNDLED_RUNTIME", &runtime);
    let env = LauncherEnv::from_process();
    let launcher = resolve(&env).expect("the fake bundled runtime resolves");

    assert_eq!(env.bundled_runtime.as_deref(), Some(runtime.as_path()));
    assert_eq!(launcher.program, runtime.join("node/node.exe"));
    assert_eq!(
        launcher.args,
        vec![std::ffi::OsString::from(
            runtime
                .join("app")
                .join("node_modules")
                .join("gentle-pi")
                .join("bin")
                .join("gentle-shell.mjs")
        )]
    );
    let env_map: std::collections::BTreeMap<_, _> = launcher.env.iter().cloned().collect();
    assert_eq!(
        env_map.get(&std::ffi::OsString::from("npm_config_prefix")),
        Some(&runtime.join("app").into_os_string())
    );

    // The install command prefers the bundled npm/node when no GENTLE_DESK_NPM
    // stand-in is set (this dedicated test binary leaves it unset).
    let installer = CommandInstaller::npm();
    assert_eq!(installer.program(), launcher.program.as_os_str());
    let expected = vec![
        runtime
            .join("node")
            .join("node_modules")
            .join("npm")
            .join("bin")
            .join("npm-cli.js")
            .into_os_string(),
        std::ffi::OsString::from("install"),
        std::ffi::OsString::from("-g"),
        std::ffi::OsString::from("gentle-pi"),
        std::ffi::OsString::from("--prefix"),
        runtime.join("app").into_os_string(),
    ];
    assert_eq!(installer.args(), expected.as_slice());

    std::env::remove_var("GENTLE_DESK_BUNDLED_RUNTIME");
}
