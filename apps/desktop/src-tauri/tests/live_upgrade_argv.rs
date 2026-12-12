//! A live check of the one thing a simulated test cannot prove (updates-by-home
//! T1, S3): that the REAL `gentle-shell` on this machine reads the verb the app
//! puts first. `upgrade` is only recognised as the first argument - with the home
//! flags in front the shell hands it to pi, which opens a chat and types
//! "upgrade" (the maintainer's report on 0.9.1).
//!
//! `--help` stands in for the run so nothing is upgraded: the shell prints its own
//! upgrade usage when it reads the verb, and pi's help when it does not.
//!
//! `#[ignore]`d: it runs the real `gentle-shell`. Run it by hand with
//! `cargo test -j 2 -p gentle-desk-app --test live_upgrade_argv -- --ignored --nocapture`.

use std::process::Command;

/// `gentle-shell` is a `.cmd` shim on Windows, which a direct spawn does not find,
/// so it runs through `cmd /C` - the same way the app's own probe reaches `pi`.
fn shell(args: &[&str]) -> String {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "gentle-shell"]);
        command
    } else {
        Command::new("gentle-shell")
    };
    let output = command
        .args(args)
        .output()
        .expect("gentle-shell is on this machine's PATH");
    // The usage lines are written to stderr, so both streams are read.
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The shell's own upgrade usage, printed only when it read the verb as its first
/// argument. The top-level help ALSO lists "gentle-shell upgrade" in its usage
/// list, so the discriminator is the subcommand's own usage line.
const SHELL_UPGRADE: &str = "gentle-shell upgrade: upgrade-usage";

/// What the app builds for "Upgrade Gentle Shell" on the Separado home: the verb
/// first, then the home flags (see `terminal::command_for`).
#[test]
#[ignore = "runs the real `gentle-shell` on this machine; run by hand"]
fn the_real_shell_reads_the_verb_the_app_puts_first() {
    let text = shell(&["upgrade", "--isolated", "--help"]);
    println!("--- upgrade --isolated --help\n{text}");
    assert!(
        text.contains(SHELL_UPGRADE),
        "the shell read its own upgrade and printed its usage, not {text:?}"
    );

    // The order the app used to build: the same verb behind the home flags. It is
    // NOT the shell's upgrade - it is pi, which is why the button opened a chat and
    // typed "upgrade". This half documents the bug and must stay true of the shell.
    let before = shell(&["--isolated", "upgrade", "--help"]);
    println!("--- --isolated upgrade --help\n{before}");
    assert!(
        !before.contains(SHELL_UPGRADE) && !before.contains("upgrade-usage"),
        "flags first does not reach the shell's upgrade; if this now holds, the \
         reorder in command_for is no longer required and should be re-measured"
    );
}
