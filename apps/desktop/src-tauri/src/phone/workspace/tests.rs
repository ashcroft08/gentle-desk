//! The workspace id and label (phone-sessions S8): the digest the id is built
//! from, the shape the boundary accepts, and the two rules the phone's chips rely
//! on.

use super::*;

/// The digest as its whole hex spelling, for the vectors below.
fn full_hex(input: &str) -> String {
    Sha256::digest(input.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The digest this module builds the id from, checked against FIPS 180-4's own
/// examples, so the one hash the phone's chips depend on is the one the
/// specification names and not whatever a version happened to compile.
#[test]
fn the_digest_is_the_one_the_specification_names() {
    // The empty input and `abc`: the two examples the standard prints in full.
    assert_eq!(
        full_hex(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        full_hex("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn an_id_is_a_truncated_digest_and_names_one_workspace() {
    // The truncation this module applies, against a vector the standard prints:
    // the first sixteen bytes of the `abc` digest, in lowercase hex.
    assert_eq!(
        id_of("abc").as_deref(),
        Some("ba7816bf8f01cfea414140de5dae2223")
    );

    let first = id_of("home/me/gentle-desk").expect("a key names an id");
    let second = id_of("home/me/curriculum").expect("another key, another id");
    assert_eq!(first.len(), WORKSPACE_ID_HEX);
    assert!(id_shaped(&first));
    assert_ne!(first, second, "two folders never share a name");
    // Stable: the same key always has the same name, which is what lets a chip
    // survive a reload.
    assert_eq!(
        id_of("home/me/gentle-desk").as_deref(),
        Some(first.as_str())
    );
    // Truncated from the digest, not a second scheme.
    assert_eq!(
        first,
        full_hex("home/me/gentle-desk")[..WORKSPACE_ID_HEX].to_owned()
    );
}

#[test]
fn two_folders_with_the_same_name_get_two_ids_and_two_labels() {
    // The app's own naming rule already extends a repeated name with the parent
    // segments it takes to tell the two apart; the two labels below are what the
    // runtime answers for these two paths.
    let left = id_of("home/me/work/gentle-desk").expect("an id");
    let right = id_of("home/me/copy/gentle-desk").expect("an id");
    assert_ne!(left, right, "same name, two identities");
    assert_ne!(label("work/gentle-desk"), label("copy/gentle-desk"));
}

#[test]
fn a_label_never_carries_a_path_separator() {
    for runtime_label in [
        "gentle-desk",
        "work/gentle-desk",
        "copy/gentle-desk",
        r"home\me\gentle-desk",
        "a/b/c/gentle-desk",
    ] {
        let drawn = label(runtime_label);
        assert!(!drawn.contains('/'), "`{drawn}` has no separator");
        assert!(!drawn.contains('\\'), "`{drawn}` has no separator");
        assert!(!drawn.is_empty());
    }
    // What the runtime joins is kept, and only its separator changes.
    assert_eq!(label("work/gentle-desk"), "work · gentle-desk");
    assert_eq!(label("gentle-desk"), "gentle-desk");
}

#[test]
fn a_blank_key_has_no_id_and_a_path_is_never_one() {
    assert_eq!(id_of(""), None);
    for value in [
        "home/me/gentle-desk",
        "..",
        "../gentle-desk",
        &"A".repeat(WORKSPACE_ID_HEX),
        &"g".repeat(WORKSPACE_ID_HEX),
        &"0".repeat(WORKSPACE_ID_HEX + 1),
        &"0".repeat(WORKSPACE_ID_HEX - 1),
    ] {
        assert!(!id_shaped(value), "`{value}` is not a workspace id");
    }
}
