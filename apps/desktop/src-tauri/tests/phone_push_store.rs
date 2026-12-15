//! Tests of Web Push's subscription store (web-push S3, T3): validation,
//! endpoint allowlist, bounds, dedupe, labels, cap, unsubscribe, F2 ordering,
//! and restart persistence.
//!
//! Every test works in a fresh temporary folder outside the worktree. The push
//! keys and subscriptions are always inspected through the module's public
//! interface (`PushStore`, `Subscription`) or over a real loopback socket.

mod phone_seam;

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_desk_lib::phone::{
    device_label, Config, Limits, PushStore, ServeRead, ServeStatus, Service, Subscription,
    Tailnet, MAX_BODY_BYTES, MAX_ENDPOINT_BYTES, MAX_SUBSCRIPTIONS, PUSH_SUBSCRIPTIONS_FILE,
    VAPID_KEY_FILE,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

/// One running phone service over a scratch folder, with push either enabled or
/// left off exactly as the config flag would leave it.
struct Phone {
    service: Service,
    port: u16,
    prefix: String,
    _tmp: tempfile::TempDir,
}

impl Phone {
    fn start(push_on: bool) -> Self {
        Self::start_with(push_on, Limits::default())
    }

    fn start_with(push_on: bool, limits: Limits) -> Self {
        let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
        let dir = tmp.path().join("phone");
        let (service, port) = start_on_free_port(|port| {
            let service = Service::new(
                Some(dir.clone()),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config { port, limits },
            );
            service.set_push(push_on);
            service.start()?;
            Ok(service)
        });
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        Self {
            service,
            port,
            prefix,
            _tmp: tmp,
        }
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn ask(&self, written: &str) -> String {
        ask(self.port, written)
    }

    fn post(&self, tail: &str, body: &str, user_agent: Option<&str>) -> String {
        self.post_at(&self.path(tail), body, user_agent, (&[], &[]))
    }

    fn post_at(
        &self,
        path: &str,
        body: &str,
        user_agent: Option<&str>,
        (extra, omit): (&[(&str, &str)], &[&str]),
    ) -> String {
        let mut headers: Vec<(String, String)> = Vec::new();
        let named = |name: &str| extra.iter().any(|(added, _)| *added == name);
        for (name, value) in [("Host", DNS), ("Tailscale-User-Login", OWNER)] {
            if !omit.contains(&name) && !named(name) {
                headers.push((name.to_owned(), value.to_owned()));
            }
        }
        if !omit.contains(&"Sec-Fetch-Site") && !named("Sec-Fetch-Site") {
            headers.push(("Sec-Fetch-Site".to_owned(), "same-origin".to_owned()));
        }
        if !omit.contains(&"Content-Type") && !named("Content-Type") {
            headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        if !omit.contains(&"Content-Length") && !named("Content-Length") {
            headers.push(("Content-Length".to_owned(), body.len().to_string()));
        }
        let headers: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let mut with_extra = headers.clone();
        with_extra.extend_from_slice(extra);
        let mut written = request("POST", path, &with_extra);
        if let Some(ua) = user_agent {
            // Inserted before the empty line that `request` already wrote.
            let split = written
                .rfind("\r\n\r\n")
                .expect("request() always ends with the header terminator");
            written.insert_str(split, &format!("\r\nUser-Agent: {ua}"));
        }
        written.push_str(body);
        self.ask(&written)
    }

    fn subscriptions(&self) -> Vec<Subscription> {
        self.service
            .push_store()
            .expect("the push store is open")
            .subscriptions()
            .expect("the store is readable")
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

/// A fresh, valid subscription key pair: an uncompressed P-256 point and a
/// 16-byte auth secret, both base64url without padding as the browser sends them.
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

fn endpoint(n: u32) -> String {
    format!("https://fcm.googleapis.com/fcm/send/token-{n}")
}

fn subscribe_body(endpoint: &str, p256dh: &str, auth: &str) -> String {
    serde_json::json!({
        "endpoint": endpoint,
        "keys": { "p256dh": p256dh, "auth": auth }
    })
    .to_string()
}

#[test]
fn regenerating_a_damaged_key_clears_subscriptions_before_writing_the_new_key() {
    // F2: the empty subscription list is persisted BEFORE the replacement key,
    // so a crash or a failed write between the two never leaves subscriptions
    // paired with a key that replaced the one they were created for.
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    let damaged = b"not a PKCS#8 document";
    std::fs::write(dir.join(VAPID_KEY_FILE), damaged).expect("the damaged key");
    // A directory where the subscription list is persisted makes that persist
    // fail after its temporary file is removed.
    std::fs::create_dir(dir.join(PUSH_SUBSCRIPTIONS_FILE)).expect("the blocked store path");

    let store = PushStore::open(&dir).expect("the store opens");
    let error = store
        .public_key()
        .expect_err("persisting the empty list fails");
    assert!(
        error.contains("push subscriptions"),
        "the failure names the store that could not be written: {error}"
    );
    assert_eq!(
        std::fs::read(dir.join(VAPID_KEY_FILE)).expect("the key file"),
        damaged,
        "the new key must not be written before the empty subscription list"
    );
}

// ---------------------------------------------------------------- validation

#[test]
fn every_invalid_subscription_is_refused_and_leaves_the_store_unchanged() {
    // The push write bucket is not what this test pins: leave it unbounded so
    // every validation case is reached, exactly like the action suite does.
    let phone = Phone::start_with(
        true,
        Limits {
            push_burst: 0,
            ..Limits::default()
        },
    );
    let (good_p256dh, good_auth) = valid_keys();
    let seed = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(0), &good_p256dh, &good_auth),
        Some("Android Chrome"),
    );
    assert_eq!(status_of(&seed), 200);
    let before = phone.subscriptions();
    assert_eq!(before.len(), 1);

    // A 65-byte value starting 0x04 that is not a point on P-256.
    let mut zero_point = [0u8; 65];
    zero_point[0] = 0x04;
    let off_curve = URL_SAFE_NO_PAD.encode(zero_point);
    let short_auth = URL_SAFE_NO_PAD.encode([0u8; 15]);
    let long_endpoint = format!(
        "https://fcm.googleapis.com/{}",
        "a".repeat(MAX_ENDPOINT_BYTES + 1)
    );
    let huge_body = format!(
        r#"{{"endpoint":"https://fcm.googleapis.com/{}","keys":{{"p256dh":"{good_p256dh}","auth":"{good_auth}"}}}}"#,
        "a".repeat(MAX_BODY_BYTES + 100)
    );

    let cases: Vec<(&str, String, u16)> = vec![
        (
            "non-https",
            subscribe_body("http://fcm.googleapis.com/x", &good_p256dh, &good_auth),
            400,
        ),
        (
            "unknown host",
            subscribe_body("https://evil.example/push", &good_p256dh, &good_auth),
            400,
        ),
        (
            "lookalike suffix",
            subscribe_body(
                "https://evilpush.services.mozilla.com/x",
                &good_p256dh,
                &good_auth,
            ),
            400,
        ),
        (
            "bad p256dh shape",
            subscribe_body(&endpoint(2), "AAAA", &good_auth),
            400,
        ),
        (
            "p256dh off the curve",
            subscribe_body(&endpoint(2), &off_curve, &good_auth),
            400,
        ),
        (
            "bad auth",
            subscribe_body(&endpoint(2), &good_p256dh, &short_auth),
            400,
        ),
        (
            "endpoint over the field bound",
            subscribe_body(&long_endpoint, &good_p256dh, &good_auth),
            400,
        ),
        ("body over the body bound", huge_body, 413),
        (
            "unknown field",
            serde_json::json!({
                "endpoint": endpoint(2),
                "keys": { "p256dh": good_p256dh, "auth": good_auth },
                "label": "forged"
            })
            .to_string(),
            400,
        ),
    ];

    for (what, body, expected) in cases {
        let answer = phone.post("/api/push/subscribe", &body, None);
        assert_eq!(
            status_of(&answer),
            expected,
            "{what} answered `{}`",
            body_of(&answer)
        );
        assert_eq!(
            phone.subscriptions(),
            before,
            "{what} must leave the store exactly as it was"
        );
    }
}

#[test]
fn the_known_push_services_are_the_only_endpoint_hosts_accepted() {
    let phone = Phone::start_with(
        true,
        Limits {
            push_burst: 0,
            ..Limits::default()
        },
    );
    let (p256dh, auth) = valid_keys();
    let accepted = [
        "https://fcm.googleapis.com/fcm/send/a",
        "https://updates.push.services.mozilla.com/wpush/v2/a",
        "https://updates.push.services.mozilla.com/wpush/v2/b?x=1",
        "https://foo.push.services.mozilla.com/a",
        "https://web.push.apple.com/a",
        "https://abc.notify.windows.com/a",
    ];
    for (index, url) in accepted.iter().enumerate() {
        let answer = phone.post(
            "/api/push/subscribe",
            &subscribe_body(url, &p256dh, &auth),
            None,
        );
        assert_eq!(status_of(&answer), 200, "{url} should be accepted");
        // Keep below the cap so every accepted host gets checked.
        if index >= MAX_SUBSCRIPTIONS {
            break;
        }
    }
    for rejected in [
        "https://fcm.googleapis.com.evil.example/a",
        "https://notify.windows.com/a",
        "https://push.services.mozilla.com/a",
        "http://web.push.apple.com/a",
        "https://fcm.googleapis.com:8443/a",
        "https://user:pass@fcm.googleapis.com/a",
    ] {
        let answer = phone.post(
            "/api/push/subscribe",
            &subscribe_body(rejected, &p256dh, &auth),
            None,
        );
        assert_eq!(status_of(&answer), 400, "{rejected} should be refused");
    }
}

// --------------------------------------------------------- dedupe, label, cap

#[test]
fn subscribing_the_same_endpoint_again_replaces_it_and_never_stores_the_raw_ua() {
    let phone = Phone::start(true);
    let (first_p256dh, first_auth) = valid_keys();
    let (second_p256dh, second_auth) = valid_keys();
    let android_chrome = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 \
        (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";

    let first = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(7), &first_p256dh, &first_auth),
        Some(android_chrome),
    );
    assert_eq!(status_of(&first), 200);
    let stored = phone.subscriptions();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].endpoint, endpoint(7));
    assert_eq!(stored[0].keys.p256dh, first_p256dh);
    assert_eq!(stored[0].keys.auth, first_auth);
    assert_eq!(stored[0].label, "Android · Chrome");
    assert_eq!(
        stored[0].last_push_at, None,
        "a fresh entry was never pushed"
    );
    assert!(stored[0].created_at > 0);

    let iphone_safari = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) \
        AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
    let second = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(7), &second_p256dh, &second_auth),
        Some(iphone_safari),
    );
    assert_eq!(status_of(&second), 200);
    let stored = phone.subscriptions();
    assert_eq!(
        stored.len(),
        1,
        "the same endpoint is replaced, not duplicated"
    );
    assert_eq!(stored[0].keys.p256dh, second_p256dh);
    assert_eq!(stored[0].keys.auth, second_auth);
    assert_eq!(stored[0].label, "iOS · Safari");
    assert!(
        !serde_json::to_string(&stored).unwrap().contains("Pixel 8"),
        "the raw User-Agent is never persisted"
    );
    assert_eq!(
        device_label(Some("curl/8.0")),
        "Other · Other",
        "an unknown program is one fixed label, never its text"
    );
    assert_eq!(
        device_label(Some(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0"
        )),
        "Windows · Edge"
    );
    assert_eq!(device_label(None), "Other · Other");
}

#[test]
fn the_store_cap_evicts_the_oldest_device_first() {
    // The cap test needs nine writes in a burst; the bucket has its own test.
    let phone = Phone::start_with(
        true,
        Limits {
            push_burst: 0,
            ..Limits::default()
        },
    );
    let (p256dh, auth) = valid_keys();
    for index in 0..MAX_SUBSCRIPTIONS as u32 {
        let answer = phone.post(
            "/api/push/subscribe",
            &subscribe_body(&endpoint(index), &p256dh, &auth),
            None,
        );
        assert_eq!(status_of(&answer), 200, "subscription {index}");
    }
    let full = phone.subscriptions();
    assert_eq!(full.len(), MAX_SUBSCRIPTIONS);
    let oldest = full[0].endpoint.clone();

    let ninth = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(99), &p256dh, &auth),
        None,
    );
    assert_eq!(status_of(&ninth), 200);
    let after = phone.subscriptions();
    assert_eq!(after.len(), MAX_SUBSCRIPTIONS);
    assert!(
        !after.iter().any(|entry| entry.endpoint == oldest),
        "the oldest subscription was evicted"
    );
    assert!(after.iter().any(|entry| entry.endpoint == endpoint(99)));
    for index in 1..MAX_SUBSCRIPTIONS as u32 {
        assert!(
            after.iter().any(|entry| entry.endpoint == endpoint(index)),
            "subscription {index} stayed"
        );
    }
}

#[test]
fn unsubscribing_removes_the_endpoint_and_is_idempotent() {
    let phone = Phone::start(true);
    let (p256dh, auth) = valid_keys();
    let seed = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(1), &p256dh, &auth),
        None,
    );
    assert_eq!(status_of(&seed), 200);

    let body = serde_json::json!({ "endpoint": endpoint(1) }).to_string();
    let first = phone.post("/api/push/unsubscribe", &body, None);
    assert_eq!(status_of(&first), 200);
    assert_eq!(body_of(&first), r#"{"ok":true}"#);
    assert!(phone.subscriptions().is_empty());

    let second = phone.post("/api/push/unsubscribe", &body, None);
    assert_eq!(
        status_of(&second),
        200,
        "removing a gone endpoint is a no-op"
    );
    assert!(phone.subscriptions().is_empty());
}

#[test]
fn a_known_push_service_subscription_is_kept_through_a_restart() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("the store opens");
    let (p256dh, auth) = valid_keys();
    store
        .subscribe(
            &endpoint(3),
            &p256dh,
            &auth,
            Some("Mozilla/5.0 (Linux; Android 14) Chrome/120.0.0.0 Mobile Safari/537.36"),
        )
        .expect("a valid subscription");

    let reopened = PushStore::open(&dir).expect("the store reopens");
    let subscriptions = reopened.subscriptions().expect("readable");
    assert_eq!(subscriptions.len(), 1);
    assert_eq!(subscriptions[0].endpoint, endpoint(3));
    assert_eq!(subscriptions[0].keys.p256dh, p256dh);
    assert_eq!(subscriptions[0].keys.auth, auth);
    assert_eq!(subscriptions[0].label, "Android · Chrome");
    assert_eq!(subscriptions[0].last_push_at, None);
}
