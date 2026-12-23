use super::{is_online, ONLINE_WINDOW_SECS};

#[test]
fn never_seen_is_offline() {
    assert!(!is_online(None, 1_000));
}

#[test]
fn online_only_inside_the_window() {
    assert!(is_online(Some(1_000), 1_000));
    assert!(is_online(Some(1_000), 1_000 + ONLINE_WINDOW_SECS));
    assert!(!is_online(Some(1_000), 1_000 + ONLINE_WINDOW_SECS + 1));
}
