//! Keeps Node's detached shell children from opening a console window.
//!
//! Windows gives a new visible console to a console program started detached
//! with `shell: true` and `windowsHide: true`: `DETACHED_PROCESS` leaves the
//! command shell without a console to pass on, so the program it runs
//! allocates one. ACP agents start long-running background commands that way,
//! and those windows come from the agent, not from this app's own spawns.
//!
//! Every Node process of a chat therefore preloads a small module through
//! `NODE_OPTIONS` that drops `detached` from exactly that spawn shape, so the
//! background command inherits the chat's windowless console instead. The
//! module is a `data:` URL: no file is written and nothing is installed.

use std::ffi::OsString;
use std::process::Command;

const NODE_OPTIONS: &str = "NODE_OPTIONS";

/// Runs before the entry point of every Node process the chat starts and
/// keeps only the window-hiding intent of a detached shell spawn: the command
/// inherits the parent's windowless console and allocates no window.
const PRELOAD: &str = r#"import cp from 'node:child_process';
import { syncBuiltinESMExports } from 'node:module';
const fix = (options) => options && typeof options === 'object' && options.windowsHide === true && options.detached === true && options.shell === true ? { ...options, detached: false } : options;
const wrap = (name) => {
  const original = cp[name];
  cp[name] = function (command, args, options) {
    if (Array.isArray(args)) return original.call(this, command, args, fix(options));
    if (args && typeof args === 'object') return original.call(this, command, fix(args));
    if (args === undefined || args === null) return options === undefined ? original.call(this, command) : original.call(this, command, undefined, fix(options));
    return original.apply(this, arguments);
  };
};
wrap('spawn');
wrap('spawnSync');
syncBuiltinESMExports();
"#;

/// Adds the preload to the child's `NODE_OPTIONS`, keeping the value the
/// spawner, the launcher or this process already set.
pub(super) fn apply(
    command: &mut Command,
    launcher_env: &[(OsString, OsString)],
    options_env: &[(OsString, OsString)],
) {
    let existing = find(options_env)
        .or_else(|| find(launcher_env))
        .or_else(|| std::env::var_os(NODE_OPTIONS));
    command.env(NODE_OPTIONS, merge(existing));
}

/// The value `env` gives `NODE_OPTIONS`, the last entry winning.
fn find(env: &[(OsString, OsString)]) -> Option<OsString> {
    env.iter()
        .rev()
        .find(|(name, _)| name.to_string_lossy().eq_ignore_ascii_case(NODE_OPTIONS))
        .map(|(_, value)| value.clone())
}

/// The value that keeps `existing` and appends the preload import.
fn merge(existing: Option<OsString>) -> OsString {
    let preload = preload_argument();
    match existing {
        Some(existing) if !existing.is_empty() => {
            let mut value = existing;
            value.push(" ");
            value.push(preload);
            value
        }
        _ => OsString::from(preload),
    }
}

/// `--import data:text/javascript,...` with the module percent-encoded: no
/// whitespace, quote or separator that `NODE_OPTIONS` splitting could misread.
fn preload_argument() -> String {
    let mut encoded = String::with_capacity(PRELOAD.len() * 2);
    for byte in PRELOAD.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    format!("--import data:text/javascript,{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preload_is_two_tokens_and_the_url_is_whitespace_free() {
        let argument = preload_argument();
        let (flag, url) = argument.split_once(' ').expect("a flag and its module");
        assert_eq!(flag, "--import");
        assert!(url.starts_with("data:text/javascript,"));
        assert!(!url.chars().any(char::is_whitespace));
        assert!(!url.contains('"') && !url.contains('\''));
    }

    #[test]
    fn an_existing_value_is_kept_before_the_preload() {
        let merged = merge(Some(OsString::from("--max-old-space-size=4096")));
        assert_eq!(
            merged,
            OsString::from(format!("--max-old-space-size=4096 {}", preload_argument()))
        );
    }

    #[test]
    fn no_existing_value_yields_the_preload_alone() {
        assert_eq!(merge(None), OsString::from(preload_argument()));
        assert_eq!(
            merge(Some(OsString::new())),
            OsString::from(preload_argument())
        );
    }
}
