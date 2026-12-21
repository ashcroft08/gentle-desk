//! Drift guard for the PHONE PWA's contract (phone-access S4, T2): the committed
//! `apps/desktop/src/phone/contract.ts` must match what the generator produces
//! from the phone's Rust definitions in `src/contract.rs`.
//!
//! It is a guard of its own, and not a second half of `contract_bindings.rs`, for
//! the reason the PWA is a build of its own: the window's surface and the phone's
//! are two contracts (`lib.rs`'s `contract_builder` and `phone_contract_builder`),
//! and a type either one stops exporting must fail HERE rather than silently
//! disappear from the other's file.
//!
//! Regenerate with `GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p
//! gentle-desk-app --test phone_contract_bindings`.

use std::sync::OnceLock;

use gentle_desk_lib::{phone_contract_builder, phone_typescript};

const COMMITTED: &str = "../src/phone/contract.ts";

/// What the generator produces for this run of the test binary, produced ONCE.
///
/// The two tests below read the same text, and the regeneration the switch writes
/// happens here and only here. It is also what keeps them from racing: they name
/// each other's file, so a test that read the committed file while the switch was
/// still copying it would fail on a file that was about to be right (and the
/// documented regen command would exit non-zero for no reason). Both tests ask for
/// this FIRST, and only then read the committed file.
fn generated() -> &'static str {
    static FRESH: OnceLock<String> = OnceLock::new();
    FRESH.get_or_init(|| {
        let scratch_dir =
            std::env::temp_dir().join(format!("gentle-desk-phone-ts-{}", std::process::id()));
        std::fs::create_dir_all(&scratch_dir).expect("failed to create scratch directory");
        let regenerated_path = scratch_dir.join("contract.ts");

        phone_contract_builder()
            .export(phone_typescript(), &regenerated_path)
            .expect("failed to generate the phone contract into a scratch directory");
        let fresh = std::fs::read_to_string(&regenerated_path)
            .expect("the regenerated contract is unreadable");

        // The regen switch writes the fresh file over the committed one; the run
        // without it is the guard itself and never writes into src.
        if std::env::var("GENTLE_DESK_REGEN_PHONE_CONTRACT").as_deref() == Ok("1") {
            // The PWA's own folder is created by the first regeneration: nothing else
            // in this slice writes there (the PWA itself is S5's build).
            if let Some(parent) = std::path::Path::new(COMMITTED).parent() {
                std::fs::create_dir_all(parent)
                    .expect("failed to create the PWA's contract folder");
            }
            std::fs::copy(&regenerated_path, COMMITTED)
                .expect("failed to write the committed phone contract");
        }

        let _ = std::fs::remove_file(&regenerated_path);
        let _ = std::fs::remove_dir(&scratch_dir);
        fresh
    })
}

#[test]
fn the_committed_phone_contract_matches_the_rust_types() {
    let fresh = generated();
    let committed = std::fs::read_to_string(COMMITTED)
        .map_err(|error| format!("the committed phone contract is missing or unreadable: {error}"));
    // A Windows checkout may convert the committed file to CRLF; compare content,
    // not line endings.
    let normalize = |text: &str| text.replace("\r\n", "\n");
    let result = committed.and_then(|committed| {
        if normalize(&committed) == normalize(fresh) {
            Ok(())
        } else {
            Err(format!(
                "committed {COMMITTED} differs from the freshly generated phone contract"
            ))
        }
    });
    result.expect(
        "src/phone/contract.ts is out of date: regenerate it from the Rust types \
         (GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test \
         phone_contract_bindings)",
    );
}

/// The PWA reads five snapshots, so the file must carry them by name: a generator
/// run that silently exported nothing would otherwise pass this guard against a
/// committed file the build stopped compiling.
///
/// The history's two are here for the same reason the three streams are
/// (phone-sessions S1, S2, T3): the screens that draw them import these names, so
/// a builder that stopped exporting them must fail HERE, before a page does.
#[test]
fn the_phone_contract_carries_the_file_views() {
    let _ = generated();
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in ["PhoneTreeView", "PhoneFoldersView", "WorkspaceFileView"] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}

/// The workspace code search (pwa-parity S10, T11): the path-free result and the
/// match row it reuses from the desktop search are named in the phone contract.
#[test]
fn the_phone_contract_carries_the_search_view() {
    let _ = generated();
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in ["PhoneSearchView", "WorkspaceSearchMatchView"] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}

#[test]
fn the_phone_contract_carries_the_five_snapshots() {
    // The generation above runs first, so a regenerating run is judged on the file
    // it just wrote and a guard run on the one that is committed.
    let _ = generated();
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in [
        "PhoneInboxView",
        "PhoneChatDetailView",
        "PhoneAgentThreadView",
        "PhoneSavedView",
        "PhoneSavedThreadView",
    ] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}

/// The safe settings contract (pwa-parity S11, T13a): the view, its account rows
/// and the phone push slice are named in the generated phone contract.
#[test]
fn the_phone_contract_carries_the_settings_views() {
    let _ = generated();
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in [
        "PhoneSettingsView",
        "PhoneAccountView",
        "PhonePushSettingsView",
    ] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}

/// The per-chat profile view (pwa-parity S11, T13c): the phone's tokenless
/// profile projection and its tokenless confirmation prompt are named in the
/// generated phone contract, and no token field is exported for them.
#[test]
fn the_phone_contract_carries_the_profile_views() {
    let _ = generated();
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in ["PhoneProfileView", "PhoneProfileApplyConfirmationView"] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}
