//! Security probes for Web Push T3, suggested for the independent verifier:
//! the store-level cases the committed `phone_push` suite does not cover.
//!
//! - a tampered subscription file cannot widen the endpoint allowlist or keep a
//!   raw/arbitrary device label;
//! - a damaged VAPID PKCS#8 file is replaced by a fresh key and the stale
//!   subscriptions are dropped with it;
//! - the persisted files never contain a raw User-Agent.
//!
//! Every test uses a fresh temporary folder outside the worktree.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_desk_lib::phone::{PushStore, PUSH_SUBSCRIPTIONS_FILE, VAPID_KEY_FILE};

fn valid_keys() -> (String, String) {
    let rng = SystemRandom::new();
    let private = ring::agreement::EphemeralPrivateKey::generate(&ring::agreement::ECDH_P256, &rng)
        .expect("ring generates a P-256 key");
    let public = private
        .compute_public_key()
        .expect("the public point is computable");
    let p256dh = URL_SAFE_NO_PAD.encode(public.as_ref());
    let mut auth = [0u8; 16];
    ring::rand::SecureRandom::fill(&rng, &mut auth).expect("the OS RNG answers");
    (p256dh, URL_SAFE_NO_PAD.encode(auth))
}

#[test]
fn a_tampered_subscription_file_cannot_widen_the_allowlist_or_keep_an_arbitrary_label() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("the store opens");
    store.public_key().expect("the key file exists");
    let (p256dh, auth) = valid_keys();

    let document = serde_json::json!({
        "version": 1,
        "subscriptions": [
            {
                "endpoint": "https://evil.example/push",
                "keys": { "p256dh": p256dh, "auth": auth },
                "label": "Android · Chrome",
                "created_at": 1,
                "last_push_at": null
            },
            {
                "endpoint": "http://fcm.googleapis.com/x",
                "keys": { "p256dh": p256dh, "auth": auth },
                "label": "Android · Chrome",
                "created_at": 2,
                "last_push_at": null
            },
            {
                "endpoint": "https://fcm.googleapis.com/fcm/send/valid",
                "keys": { "p256dh": "AAAA", "auth": auth },
                "label": "Android · Chrome",
                "created_at": 3,
                "last_push_at": null
            },
            {
                "endpoint": "https://fcm.googleapis.com/fcm/send/kept",
                "keys": { "p256dh": p256dh, "auth": auth },
                "label": "Mozilla/5.0 (secret raw UA)",
                "created_at": 4,
                "last_push_at": null
            }
        ]
    });
    std::fs::write(
        dir.join(PUSH_SUBSCRIPTIONS_FILE),
        serde_json::to_vec(&document).unwrap(),
    )
    .expect("the scratch file");

    let reopened = PushStore::open(&dir).expect("the store reopens");
    let subscriptions = reopened.subscriptions().expect("readable");

    assert_eq!(subscriptions.len(), 1, "invalid entries are skipped");
    assert_eq!(
        subscriptions[0].endpoint,
        "https://fcm.googleapis.com/fcm/send/kept"
    );
    assert_eq!(
        subscriptions[0].label, "Other · Other",
        "a foreign label is replaced by the fixed vocabulary, never rendered"
    );
}

#[test]
fn a_damaged_vapid_key_is_replaced_and_stale_subscriptions_are_dropped() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("the store opens");
    let old_key = store.public_key().expect("a key is generated");
    let (p256dh, auth) = valid_keys();
    store
        .subscribe(
            "https://fcm.googleapis.com/fcm/send/a",
            &p256dh,
            &auth,
            Some("Android Chrome"),
        )
        .expect("a valid subscription");
    drop(store);

    std::fs::write(dir.join(VAPID_KEY_FILE), b"not a PKCS#8 document").expect("the scratch key");

    let reopened = PushStore::open(&dir).expect("the store reopens");
    let new_key = reopened.public_key().expect("a fresh key is generated");
    assert_ne!(new_key, old_key, "a damaged key is never silently kept");
    assert_eq!(
        URL_SAFE_NO_PAD.decode(&new_key).unwrap().len(),
        65,
        "the replacement is a fresh uncompressed P-256 public point"
    );
    assert!(
        reopened.subscriptions().expect("readable").is_empty(),
        "subscriptions of the old key are dropped with it"
    );
    let again = PushStore::open(&dir).expect("the store reopens again");
    assert_eq!(again.public_key().expect("the new key persists"), new_key);
}

#[test]
fn the_persisted_files_never_contain_the_raw_user_agent() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("the store opens");
    store.public_key().expect("a key is generated");
    let (p256dh, auth) = valid_keys();
    let marker = "ProbeUA-Marker-1234567890";
    store
        .subscribe(
            "https://fcm.googleapis.com/fcm/send/a",
            &p256dh,
            &auth,
            Some(&format!(
                "Mozilla/5.0 (Linux; Android 14) Chrome/120.0.0.0 {marker} Safari/537.36"
            )),
        )
        .expect("a valid subscription");

    let subscriptions =
        std::fs::read_to_string(dir.join(PUSH_SUBSCRIPTIONS_FILE)).expect("the subscription file");
    assert!(
        !subscriptions.contains(marker),
        "the raw User-Agent must never be persisted: {subscriptions}"
    );
    assert!(subscriptions.contains("Android · Chrome"));
}
