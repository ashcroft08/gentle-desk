//! A live check of the one thing the simulated tests cannot prove (pi-health S1,
//! S2): that the REAL `pi --version` this machine answers is read by the app's own
//! probe, through the same seam the update buttons' pre-flight uses.
//!
//! `#[ignore]`d: it runs the user's real `pi`. Run it by hand with
//! `cargo test -j 2 -p gentle-desk-app --test live_pi_probe -- --ignored --nocapture`.

use gentle_core::i18n::Language;
use gentle_desk_lib::contract::ToolKind;
use gentle_desk_lib::settings::{SettingsSeams, ToolAnswer};

#[test]
#[ignore = "runs the real `pi --version` on this machine; run by hand"]
fn the_real_pi_answers_a_version_or_says_why_not() {
    let seams = SettingsSeams::new(None);

    let answer = seams.tools.as_ref()(ToolKind::Pi, Language::En);

    println!("pi probe: {answer:?}");
    if let ToolAnswer::Installed(version) = answer {
        assert!(
            version.contains('.') && version.chars().all(|c| c.is_ascii_digit() || c == '.'),
            "a version is digits and dots, not {version:?}"
        );
    }
}
