//! Route-level security probes for Web Push T3: the cases that need a running
//! `Service`/socket.
//!
//! - the shared flag can be turned OFF at runtime on a running server: the push
//!   routes refuse and an existing subscription is not removed or rewritten;
//! - an invalid endpoint on `unsubscribe` is refused and changes nothing;
//! - rotating the secret while `phone_push` is OFF writes no push file.
//!
//! Every test uses a fresh temporary folder outside the worktree.

mod phone_seam;

use std::path::PathBuf;
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_desk_lib::phone::{
    Config, Limits, Refusal, ServeRead, ServeStatus, Service, Tailnet, PUSH_SUBSCRIPTIONS_FILE,
    VAPID_KEY_FILE,
};
use phone_seam::{
    body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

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

fn names(dir: &std::path::Path) -> Vec<String> {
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
fn toggling_push_off_at_runtime_refuses_without_rewriting_the_store() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir: PathBuf = tmp.path().join("phone");
    let (service, port) = start_on_free_port(|port| {
        let service = Service::new(
            Some(dir.clone()),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port,
                limits: Limits::default(),
            },
        );
        service.set_push(true);
        service.start()?;
        Ok(service)
    });
    let prefix = service.view(true).prefix.expect("a prefix");
    let (p256dh, auth) = valid_keys();
    let body = serde_json::json!({
        "endpoint": "https://fcm.googleapis.com/fcm/send/a",
        "keys": { "p256dh": p256dh, "auth": auth }
    })
    .to_string();
    let headers = [
        ("Host", DNS),
        ("Tailscale-User-Login", OWNER),
        ("Sec-Fetch-Site", "same-origin"),
        ("Content-Type", "application/json"),
    ];
    let mut post = request("POST", &format!("/{prefix}/api/push/subscribe"), &headers);
    post = post.replacen(
        "\r\n\r\n",
        &format!("\r\nContent-Length: {}\r\n\r\n", body.len()),
        1,
    );
    post.push_str(&body);
    let stored = phone_seam::ask(port, &post);
    assert_eq!(status_of(&stored), 200);
    let before = std::fs::read(dir.join(PUSH_SUBSCRIPTIONS_FILE)).expect("the file");

    service.set_push(false);
    let key = phone_seam::ask(
        port,
        &request(
            "GET",
            &format!("/{prefix}/api/push/key"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(status_of(&key), 403);
    assert_eq!(body_of(&key), Refusal::PushOff.reason());
    let refused = phone_seam::ask(port, &post);
    assert_eq!(status_of(&refused), 403);
    assert_eq!(
        std::fs::read(dir.join(PUSH_SUBSCRIPTIONS_FILE)).expect("the file"),
        before,
        "the refused route did not rewrite the subscription store"
    );
    assert_eq!(
        service.push_store().unwrap().subscriptions().unwrap().len(),
        1
    );

    service.stop();
}

#[test]
fn an_invalid_endpoint_on_unsubscribe_is_refused_and_changes_nothing() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let (service, port) = start_on_free_port(|port| {
        let service = Service::new(
            Some(dir.clone()),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port,
                limits: Limits::default(),
            },
        );
        service.set_push(true);
        service.start()?;
        Ok(service)
    });
    let prefix = service.view(true).prefix.expect("a prefix");
    let (p256dh, auth) = valid_keys();

    let post = |route: &str, body: String| {
        let mut written = request(
            "POST",
            &format!("/{prefix}/api/push/{route}"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
            ],
        );
        written = written.replacen(
            "\r\n\r\n",
            &format!("\r\nContent-Length: {}\r\n\r\n", body.len()),
            1,
        );
        written.push_str(&body);
        phone_seam::ask(port, &written)
    };

    let seed = post(
        "subscribe",
        serde_json::json!({
            "endpoint": "https://fcm.googleapis.com/fcm/send/a",
            "keys": { "p256dh": p256dh, "auth": auth }
        })
        .to_string(),
    );
    assert_eq!(status_of(&seed), 200, "{:?}", body_of(&seed));
    assert_eq!(
        service.push_store().unwrap().subscriptions().unwrap().len(),
        1
    );

    for (what, body) in [
        ("http endpoint", r#"{"endpoint":"http://evil.com/a"}"#),
        ("arbitrary host", r#"{"endpoint":"https://evil.com/a"}"#),
        ("not a URL", r#"{"endpoint":"not a url"}"#),
        ("wrong type", r#"{"endpoint":42}"#),
    ] {
        let answer = post("unsubscribe", body.to_owned());
        assert_eq!(status_of(&answer), 400, "{what}: {:?}", body_of(&answer));
        assert_eq!(
            service.push_store().unwrap().subscriptions().unwrap().len(),
            1,
            "{what} must not remove the valid subscription"
        );
    }
    let answer = post(
        "unsubscribe",
        serde_json::json!({"endpoint": "https://fcm.googleapis.com/fcm/send/a"}).to_string(),
    );
    assert_eq!(status_of(&answer), 200);
    assert!(service
        .push_store()
        .unwrap()
        .subscriptions()
        .unwrap()
        .is_empty());
    let again = post(
        "unsubscribe",
        r#"{"endpoint":"https://fcm.googleapis.com/fcm/send/a"}"#.to_owned(),
    );
    assert_eq!(
        status_of(&again),
        200,
        "unsubscribing a gone endpoint is a no-op"
    );
    service.stop();
    assert_eq!(
        Refusal::PushOff.status(),
        403,
        "the OFF refusal keeps its status"
    );
}

#[test]
fn rotating_the_secret_while_push_is_off_writes_no_push_file() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let (service, _port) = start_on_free_port(|port| {
        let service = Service::new(
            Some(dir.clone()),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port,
                limits: Limits::default(),
            },
        );
        service.set_push(false);
        service.start()?;
        Ok(service)
    });
    service.view(true).prefix.expect("a prefix");

    service.rotate().expect("the rotation answers");

    let found = names(&dir);
    assert_eq!(
        found,
        vec!["prefix".to_owned()],
        "with push OFF a rotation must not materialize a VAPID key: {found:?}"
    );
    assert!(
        !dir.join(VAPID_KEY_FILE).exists() && !dir.join(PUSH_SUBSCRIPTIONS_FILE).exists(),
        "no push file while the feature is off"
    );
    service.stop();
}
