//! Independent security probes for Web Push T3 (verification of commit 5261cea),
//! store-level cases. Written by the independent verifier, NEVER EXECUTED by
//! it. Land as apps/desktop/src-tauri/tests/push_verify_probe.rs.
//!
//! - the SSRF endpoint allowlist survives the adversarial host shapes the
//!   committed suite does not cover (dot-bounded lookalikes, IP literals,
//!   userinfo, ports, uppercase, percent-encoded and IDN hosts);
//! - browser keys are bounded BEFORE decoding and rejected off-curve.

use std::path::Path;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_desk_lib::phone::{PushError, PushStore};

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

fn fresh_store(dir: &Path) -> PushStore {
    std::fs::create_dir_all(dir).expect("the scratch folder");
    PushStore::open(dir).expect("the store opens")
}

fn names(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir)
        .expect("the scratch folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    found.sort();
    found
}

#[test]
fn ssrf_host_tricks_never_reach_the_store() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = fresh_store(&dir);
    let (p256dh, auth) = valid_keys();

    let refused = [
        "https://fcm.googleapis.com.evil.com/a",
        "https://updates.push.services.mozilla.com.evil.com/a",
        "https://evilnotify.windows.com/a",
        "https://evilpush.services.mozilla.com/a",
        "https://NOTIFY.windows.com/a",
        "https://PUSH.services.mozilla.com/a",
        "https://FCM.GOOGLEAPIS.COM.EVIL.COM/a",
        "https://127.0.0.1/a",
        "https://[::1]/a",
        "https://[::ffff:172.16.0.1]/a",
        "https://0x7f.0.0.1/a",
        "https://fcm.googleapis.com@evil.com/a",
        "https://x@fcm.googleapis.com/a",
        "https://fcm.googleapis.com:8443/a",
        "https://fcm.googleapis.com:0444/a",
        "http://fcm.googleapis.com/a",
        "ftp://fcm.googleapis.com/a",
        "https://xn--fcmevil-3y0e.com/a",
        "https://fcm%2Egoogleapis%2Ecom%2Eevil%2Ecom/a",
        "https://fcm.googleapis.com/a#frag",
        "https:///a",
    ];
    for url in refused {
        let error = store
            .subscribe(url, &p256dh, &auth, Some("Android Chrome"))
            .expect_err(url);
        assert_eq!(error, PushError::Invalid, "{url} must be refused");
    }
    assert!(
        store.subscriptions().expect("readable").is_empty(),
        "no refused request ever reached the store"
    );

    let accepted = [
        "https://fcm.googleapis.com/a",
        "https://FCM.GOOGLEAPIS.COM/a",
        "https://fcm.googleapis.com:443/a",
        "https://foo.push.services.mozilla.com/a",
        "https://abc.notify.windows.com/a",
        "https://web.push.apple.com/a",
        "https://updates.push.services.mozilla.com/wpush/v2/x",
    ];
    for url in accepted {
        store
            .subscribe(url, &p256dh, &auth, Some("Android Chrome"))
            .unwrap_or_else(|error| panic!("{url} must be accepted: {error:?}"));
    }
    // NOTE (parent): "fcm.googleapis.com/a", its uppercase form and ":443" may
    // normalize to the SAME endpoint and dedupe; count distinct normalized
    // endpoints rather than accepted.len() if so, and say which in the report.
    assert_eq!(
        store.subscriptions().expect("readable").len(),
        accepted.len(),
        "every accepted URL is a host that really is the push service"
    );
    assert!(
        !names(&dir).iter().any(|name| name.contains(".tmp")),
        "no temp file remains"
    );
}

#[test]
fn browser_keys_are_bounded_and_rejected_off_curve() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = fresh_store(&dir);
    let (p256dh, auth) = valid_keys();

    let sixty_four = URL_SAFE_NO_PAD.encode([0x04u8; 64]);
    let sixty_six = URL_SAFE_NO_PAD.encode([0x04u8; 66]);
    let zero_point = {
        let mut point = [0u8; 65];
        point[0] = 0x04;
        URL_SAFE_NO_PAD.encode(point)
    };
    let oversized = "A".repeat(4096);

    for (what, p256dh_bad, auth_bad) in [
        ("64 bytes", sixty_four.as_str(), auth.as_str()),
        ("66 bytes", sixty_six.as_str(), auth.as_str()),
        ("zero point", zero_point.as_str(), auth.as_str()),
        ("oversized before decode", oversized.as_str(), auth.as_str()),
        ("not base64", "!!!!", auth.as_str()),
        ("empty", "", auth.as_str()),
    ] {
        let error = store
            .subscribe("https://fcm.googleapis.com/a", p256dh_bad, auth_bad, None)
            .expect_err(what);
        assert_eq!(error, PushError::Invalid, "{what} must be refused");
    }
    for (what, auth_bad) in [
        ("15 bytes", URL_SAFE_NO_PAD.encode([0u8; 15])),
        ("17 bytes", URL_SAFE_NO_PAD.encode([0u8; 17])),
        ("empty", String::new()),
    ] {
        let error = store
            .subscribe("https://fcm.googleapis.com/a", &p256dh, &auth_bad, None)
            .expect_err(what);
        assert_eq!(error, PushError::Invalid, "{what} auth must be refused");
    }

    let padded = format!("{}==", auth);
    store
        .subscribe("https://fcm.googleapis.com/a", &p256dh, &padded, None)
        .expect("a padded 16-byte auth is accepted");
    let stored = &store.subscriptions().expect("readable")[0];
    assert_eq!(stored.keys.auth, auth, "the store keeps the canonical form");
    assert!(!stored.keys.auth.contains('='));
}
