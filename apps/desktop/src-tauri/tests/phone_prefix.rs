//! Windowless tests of the secret path prefix (phone-access S3): one 64-hex
//! secret, stored in the app's own data folder, compared in constant time, and
//! rotatable from Settings.
//!
//! Every test works in a temporary folder outside the worktree, so no real app
//! data folder and no other run's secret is ever touched.

use std::ffi::OsStr;
use std::path::Path;

use gentle_desk_lib::phone::{
    constant_time_eq, fresh_prefix, random_bytes, state_dir, PrefixStore, PREFIX_BYTES,
    PREFIX_FILE, PREFIX_LEN,
};

fn is_secret(value: &str) -> bool {
    value.len() == PREFIX_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn stored(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(PREFIX_FILE))
        .expect("the secret file is written")
        .trim()
        .to_owned()
}

#[test]
fn the_first_open_writes_one_64_hex_secret() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let folder = dir.path().join("phone");

    let store = PrefixStore::open(&folder).expect("a folder that can be created");

    assert!(store.current().len() == PREFIX_LEN);
    assert!(
        is_secret(&store.current()),
        "`{}` is not 64 lowercase hex characters",
        store.current()
    );
    assert_eq!(
        stored(&folder),
        store.current(),
        "the file holds exactly the secret the server compares"
    );
    assert_eq!(store.path(), folder.join(PREFIX_FILE));
}

#[test]
fn the_same_secret_comes_back_the_next_time_the_app_opens() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let folder = dir.path().join("phone");

    let first = PrefixStore::open(&folder).expect("a first open").current();
    let second = PrefixStore::open(&folder).expect("a second open").current();

    assert_eq!(
        first, second,
        "the phone's saved address keeps working across restarts"
    );
}

#[test]
fn rotating_names_a_new_secret_and_keeps_neither_the_old_file_nor_the_old_value() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let folder = dir.path().join("phone");
    let store = PrefixStore::open(&folder).expect("a first open");
    let before = store.current();

    let after = store.rotate().expect("a folder that can be written");

    assert!(is_secret(&after));
    assert_ne!(
        after, before,
        "a rotation that repeats itself is no rotation"
    );
    assert_eq!(
        store.current(),
        after,
        "the running server serves the new one"
    );
    assert_eq!(stored(&folder), after, "the file follows the rotation");
    assert_eq!(
        PrefixStore::open(&folder).expect("a later open").current(),
        after,
        "the next run reads the rotated secret"
    );
}

#[test]
fn a_secret_file_that_is_not_a_secret_is_replaced() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let folder = dir.path().join("phone");
    std::fs::create_dir_all(&folder).expect("the scratch folder");
    for damaged in ["", "not-a-secret", &"a".repeat(63), &"A".repeat(64)] {
        std::fs::write(folder.join(PREFIX_FILE), damaged).expect("the scratch file");

        let store = PrefixStore::open(&folder).expect("a damaged file is not a failure");

        assert!(
            is_secret(&store.current()),
            "`{damaged}` was kept as the secret instead of a fresh one"
        );
        assert_eq!(stored(&folder), store.current());
        assert_eq!(
            &store.current(),
            &PrefixStore::open(&folder).expect("readable").current()
        );
    }
}

#[test]
fn the_secret_lives_in_the_apps_own_data_folder() {
    let app_data = OsStr::new(r"C:\Users\ana\AppData\Roaming");

    assert_eq!(
        state_dir(Some(app_data)),
        Some(
            Path::new(r"C:\Users\ana\AppData\Roaming")
                .join("gentle-desk")
                .join("phone")
        ),
        "the folder sits beside config.json, in the app's own roaming data"
    );
    assert_eq!(state_dir(None), None, "no app data folder, no secret");
    assert_eq!(state_dir(Some(OsStr::new(""))), None);
}

#[test]
fn the_compare_answers_true_only_for_the_same_secret() {
    let secret = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    assert!(constant_time_eq(secret, secret));
    assert!(
        constant_time_eq("", ""),
        "two empty secrets are the same secret, which the caller then refuses"
    );

    for other in [
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdee",
        "1123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde",
        "0123456789ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef",
        "",
        "0",
    ] {
        assert!(
            !constant_time_eq(secret, other),
            "`{other}` must not be admitted"
        );
        assert!(
            !constant_time_eq(other, secret),
            "the compare is not one-sided"
        );
    }
}

#[cfg(unix)]
#[test]
fn the_secret_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let folder = dir.path().join("phone");
    let store = PrefixStore::open(&folder).expect("a first open");

    let mode = std::fs::metadata(store.path())
        .expect("the secret file exists")
        .permissions()
        .mode()
        & 0o777;

    assert_eq!(mode, 0o600, "nobody but the user may read the secret");
}

#[test]
fn the_secret_is_32_bytes_from_the_os_random_source() {
    let first = random_bytes().expect("the operating system's random source answers");
    let second = random_bytes().expect("the operating system's random source answers");

    assert_eq!(PREFIX_BYTES, 32, "one prefix is 32 bytes of entropy");
    assert_eq!(first.len(), PREFIX_BYTES);
    assert_eq!(second.len(), PREFIX_BYTES);
    assert_ne!(
        first, second,
        "two reads of the OS source never repeat a secret"
    );
    assert!(
        first.iter().any(|byte| *byte != 0),
        "the OS source fills the buffer instead of leaving it as it was"
    );
}

#[test]
fn each_generation_is_a_new_64_hex_secret() {
    let first = fresh_prefix().expect("a fresh prefix");
    let second = fresh_prefix().expect("a fresh prefix");

    assert!(is_secret(&first), "`{first}` is not 64 lowercase hex");
    assert!(is_secret(&second), "`{second}` is not 64 lowercase hex");
    assert_ne!(first, second, "a generated prefix is never a repeat");
}
