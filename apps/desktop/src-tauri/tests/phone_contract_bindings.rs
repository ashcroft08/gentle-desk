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

use gentle_desk_lib::{phone_contract_builder, phone_typescript};

const COMMITTED: &str = "../src/phone/contract.ts";

#[test]
fn the_committed_phone_contract_matches_the_rust_types() {
    let scratch_dir =
        std::env::temp_dir().join(format!("gentle-desk-phone-ts-{}", std::process::id()));
    std::fs::create_dir_all(&scratch_dir).expect("failed to create scratch directory");
    let regenerated_path = scratch_dir.join("contract.ts");

    phone_contract_builder()
        .export(phone_typescript(), &regenerated_path)
        .expect("failed to generate the phone contract into a scratch directory");

    // The regen switch writes the fresh file over the committed one; the run
    // without it is the guard itself and never writes into src.
    if std::env::var("GENTLE_DESK_REGEN_PHONE_CONTRACT").as_deref() == Ok("1") {
        // The PWA's own folder is created by the first regeneration: nothing else
        // in this slice writes there (the PWA itself is S5's build).
        if let Some(parent) = std::path::Path::new(COMMITTED).parent() {
            std::fs::create_dir_all(parent).expect("failed to create the PWA's contract folder");
        }
        std::fs::copy(&regenerated_path, COMMITTED)
            .expect("failed to write the committed phone contract");
    }

    let result = check(&regenerated_path);

    let _ = std::fs::remove_file(&regenerated_path);
    let _ = std::fs::remove_dir(&scratch_dir);

    result.expect(
        "src/phone/contract.ts is out of date: regenerate it from the Rust types \
         (GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test \
         phone_contract_bindings)",
    );
}

fn check(regenerated_path: &std::path::Path) -> Result<(), String> {
    let committed = std::fs::read_to_string(COMMITTED).map_err(|error| {
        format!("the committed phone contract is missing or unreadable: {error}")
    })?;
    let regenerated = std::fs::read_to_string(regenerated_path)
        .map_err(|error| format!("the regenerated contract is unreadable: {error}"))?;
    // A Windows checkout may convert the committed file to CRLF; compare content,
    // not line endings.
    let normalize = |text: &str| text.replace("\r\n", "\n");
    if normalize(&committed) == normalize(&regenerated) {
        return Ok(());
    }
    Err(format!(
        "committed {COMMITTED} differs from the freshly generated phone contract"
    ))
}

/// The PWA reads three snapshots, so the file must carry them by name: a
/// generator run that silently exported nothing would otherwise pass this guard
/// against a committed file the build stopped compiling.
#[test]
fn the_phone_contract_carries_the_three_snapshots() {
    let committed = std::fs::read_to_string(COMMITTED).unwrap_or_default();
    for name in [
        "PhoneInboxView",
        "PhoneChatDetailView",
        "PhoneAgentThreadView",
    ] {
        assert!(
            committed.contains(&format!("export type {name}")),
            "the phone's contract states {name}"
        );
    }
}
