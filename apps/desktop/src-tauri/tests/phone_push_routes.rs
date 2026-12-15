//! Socket tests of Web Push's admitted routes (web-push S3, T3): every test
//! that needs a running `Service`/socket — routes, the flag OFF, admission,
//! rotation, F1 and F3.
//!
//! Every test works in a fresh temporary folder outside the worktree. The push
//! keys and subscriptions are always inspected through the module's public
//! interface (`PushStore`, `Subscription`) or over a real loopback socket.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{PhonePushOutcomeView, UiIntent};
use gentle_desk_lib::phone::{
    Config, Limits, PushOutcome, PushStore, Refusal, ServeRead, ServeStatus, Service, Subscription,
    Tailnet, MAX_SUBSCRIPTIONS, PUSH_SUBSCRIPTIONS_FILE, VAPID_KEY_FILE,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

/// One running phone service over a scratch folder, with push either enabled or
/// left off exactly as the config flag would leave it.
struct Phone {
    service: Arc<Service>,
    port: u16,
    prefix: String,
    /// The phone folder itself (`.../phone`), where the prefix and push files live.
    dir: PathBuf,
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
            let service = Arc::new(Service::new(
                Some(dir.clone()),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config { port, limits },
            ));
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
            dir,
            _tmp: tmp,
        }
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn ask(&self, written: &str) -> String {
        ask(self.port, written)
    }

    fn get(&self, tail: &str) -> String {
        let path = self.path(tail);
        self.ask(&request(
            "GET",
            &path,
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ))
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

    /// The Settings bridge over this service, with Web Push switched on.
    fn holder(&self) -> AppStateHolder {
        let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &self._tmp.path().join("config.json"),
        )));
        holder.set_phone_service(Arc::clone(&self.service));
        holder.set_phone_push(true);
        holder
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

fn public_key_of(answer: &str) -> String {
    let document: serde_json::Value =
        serde_json::from_str(body_of(answer)).expect("the key route answers JSON");
    document["publicKey"]
        .as_str()
        .expect("the answer names the public key")
        .to_owned()
}

fn is_65_byte_uncompressed_point(key: &str) -> bool {
    assert!(
        !key.contains('='),
        "the public key is base64url without padding"
    );
    match URL_SAFE_NO_PAD.decode(key) {
        Ok(bytes) => bytes.len() == 65 && bytes[0] == 0x04,
        Err(_) => false,
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the scratch folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn the_get_key_route_answers_the_same_65_byte_public_key() {
    let phone = Phone::start(true);

    let answer = phone.get("/api/push/key");

    assert_eq!(status_of(&answer), 200);
    assert_eq!(
        body_of(&answer),
        format!(r#"{{"publicKey":"{}"}}"#, public_key_of(&answer)),
        "only the public key travels, in one small JSON object"
    );
    assert!(
        is_65_byte_uncompressed_point(&public_key_of(&answer)),
        "the route exposes the uncompressed P-256 point the browser expects"
    );
}

#[test]
fn the_phone_view_lists_subscribed_devices_with_label_and_times() {
    let phone = Phone::start(true);
    let (p256dh, auth) = valid_keys();
    let answer = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(1), &p256dh, &auth),
        Some("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/120.0 Safari/537.36"),
    );
    assert_eq!(status_of(&answer), 200);

    let view = phone.service.view(true);
    assert!(view.push, "the view carries the enabled push flag");
    assert_eq!(view.push_devices.len(), 1);
    assert_eq!(view.push_devices[0].label, "Android \u{b7} Chrome");
    assert!(view.push_devices[0].created_at > 0.0);
    assert_eq!(view.push_devices[0].last_push_at, None);

    let off = Phone::start(false);
    let off_view = off.service.view(true);
    assert!(!off_view.push);
    assert!(off_view.push_devices.is_empty());
}

#[test]
fn the_phone_view_exposes_the_last_send_attempt_outcome_without_keys() {
    let phone = Phone::start(true);
    let (p256dh, auth) = valid_keys();
    let answer = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(1), &p256dh, &auth),
        Some("Android Chrome"),
    );
    assert_eq!(status_of(&answer), 200);
    let store = phone.service.push_store().expect("the push store opens");
    let when = 1_700_000_000_000u64;
    store
        .record_result(&endpoint(1), when, PushOutcome::Refused { status: 403 })
        .expect("the attempt is stored");

    let view = phone.service.view(true);
    let device = &view.push_devices[0];
    assert_eq!(device.last_push_at, None);
    let last = device
        .last_result
        .as_ref()
        .expect("the last attempt travels");
    assert_eq!(last.outcome, PhonePushOutcomeView::Refused);
    assert_eq!(last.status, Some(403));
    assert_eq!(last.network, None);
    assert_eq!(last.at_ms, when as f64);
    let json = serde_json::to_string(&view).expect("the view serializes");
    assert!(
        !json.contains(&p256dh),
        "the browser public key never travels"
    );
    assert!(!json.contains(&auth), "the auth secret never travels");
    assert!(!json.contains(&endpoint(1)), "the endpoint never travels");
}

// ------------------------------------------------------------------ rotation

#[test]
fn rotating_the_prefix_replaces_the_key_and_drops_every_subscription() {
    let phone = Phone::start(true);
    let before = public_key_of(&phone.get("/api/push/key"));
    let (p256dh, auth) = valid_keys();
    let answer = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(1), &p256dh, &auth),
        Some("Android Chrome"),
    );
    assert_eq!(status_of(&answer), 200);
    assert_eq!(phone.subscriptions().len(), 1);

    let new_prefix = phone
        .service
        .rotate()
        .expect("the scratch folder is writable");
    assert_ne!(new_prefix, phone.prefix, "the secret prefix really rotated");

    let after_answer = phone.ask(&request(
        "GET",
        &format!("/{new_prefix}/api/push/key"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&after_answer), 200);
    let after = public_key_of(&after_answer);
    assert_ne!(after, before, "rotation replaces the VAPID key pair");
    assert!(is_65_byte_uncompressed_point(&after));
    assert!(
        phone.subscriptions().is_empty(),
        "rotation drops every subscription"
    );

    // The next run sees both effects too.
    let reopened = PushStore::open(&phone.dir).expect("the store reopens");
    assert_eq!(reopened.public_key().expect("the new key loads"), after);
    assert!(
        reopened.subscriptions().expect("readable").is_empty(),
        "no subscription survives rotation on disk"
    );
}

#[test]
fn rotating_the_secret_while_push_is_off_writes_no_push_file() {
    // F1: the secret is its own capability and rotates whether or not Web Push
    // was ever turned on; with push OFF and nothing stored, rotation must leave
    // the phone folder holding only the prefix.
    let phone = Phone::start(false);

    let new_prefix = phone.service.rotate().expect("the rotation answers");
    assert_ne!(new_prefix, phone.prefix, "the secret prefix really rotated");
    assert_eq!(
        names(&phone.dir),
        vec!["prefix".to_owned()],
        "with push OFF a rotation materializes no push file"
    );
    assert!(!phone.dir.join(VAPID_KEY_FILE).exists());
    assert!(!phone.dir.join(PUSH_SUBSCRIPTIONS_FILE).exists());
}

#[test]
fn push_writes_spend_their_own_token_bucket_and_answer_429() {
    // F3: subscribe and unsubscribe share a dedicated bucket (capacity 8,
    // refilling about one a second), separate from the four app actions' burst.
    let phone = Phone::start(true);
    let (p256dh, auth) = valid_keys();
    let subscribe = subscribe_body(&endpoint(1), &p256dh, &auth);
    let unsubscribe = serde_json::json!({ "endpoint": endpoint(1) }).to_string();

    for round in 0..4 {
        let wrote = phone.post("/api/push/subscribe", &subscribe, None);
        assert_eq!(
            status_of(&wrote),
            200,
            "subscribe {round} is inside the push burst"
        );
        let removed = phone.post("/api/push/unsubscribe", &unsubscribe, None);
        assert_eq!(
            status_of(&removed),
            200,
            "unsubscribe {round} is inside the push burst"
        );
    }
    let spent = phone.post("/api/push/subscribe", &subscribe, None);
    assert_eq!(
        status_of(&spent),
        429,
        "the ninth push write is refused while the bucket is spent"
    );
    let spent_unsub = phone.post("/api/push/unsubscribe", &unsubscribe, None);
    assert_eq!(
        status_of(&spent_unsub),
        429,
        "unsubscribe spends the same push bucket"
    );

    let action = phone.post("/api/stop", r#"{"chat":"c"}"#, None);
    assert_ne!(
        status_of(&action),
        429,
        "the four app actions keep their own budget, untouched by push writes"
    );
    assert!(
        phone.subscriptions().is_empty(),
        "the refused push writes did not store anything"
    );
}

// ----------------------------------------------------- flag OFF and admission

#[test]
fn while_the_push_flag_is_off_the_routes_refuse_and_nothing_is_stored() {
    let phone = Phone::start(false);
    let (p256dh, auth) = valid_keys();

    let key = phone.get("/api/push/key");
    assert_eq!(status_of(&key), 403);
    assert_eq!(body_of(&key), Refusal::PushOff.reason());
    assert_eq!(Refusal::PushOff.status(), 403);

    let subscribe = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(1), &p256dh, &auth),
        None,
    );
    assert_eq!(status_of(&subscribe), 403);
    assert_eq!(body_of(&subscribe), Refusal::PushOff.reason());

    let unsubscribe = phone.post(
        "/api/push/unsubscribe",
        &serde_json::json!({ "endpoint": endpoint(1) }).to_string(),
        None,
    );
    assert_eq!(status_of(&unsubscribe), 403);
    assert_eq!(
        names(&phone.dir),
        vec!["prefix".to_owned()],
        "with push off the only file in the phone folder is the secret prefix"
    );
}

#[test]
fn the_push_routes_go_through_the_whole_admission_pipeline() {
    let phone = Phone::start(true);
    let (p256dh, auth) = valid_keys();
    let body = subscribe_body(&endpoint(1), &p256dh, &auth);
    let key_path = phone.path("/api/push/key");
    let subscribe_path = phone.path("/api/push/subscribe");

    // Without the secret prefix: the same bare 404 an unknown route is.
    let no_prefix = phone.ask(&request(
        "GET",
        "/api/push/key",
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&no_prefix), 404);
    assert_eq!(body_of(&no_prefix), "not found");
    let no_prefix_post = phone.post_at("/api/push/subscribe", &body, None, (&[], &[]));
    assert_eq!(status_of(&no_prefix_post), 404);

    // Wrong tailnet owner and wrong Host are both refused before the route.
    let wrong_owner = phone.ask(&request(
        "GET",
        &key_path,
        &[("Host", DNS), ("Tailscale-User-Login", "other@example.com")],
    ));
    assert_eq!(status_of(&wrong_owner), 403);
    let wrong_host = phone.ask(&request(
        "GET",
        &key_path,
        &[("Host", "evil.example"), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&wrong_host), 403);
    let wrong_owner_post = phone.post_at(
        &subscribe_path,
        &body,
        None,
        (
            &[("Tailscale-User-Login", "other@example.com")],
            &["Tailscale-User-Login"],
        ),
    );
    assert_eq!(status_of(&wrong_owner_post), 403);
    assert!(phone.subscriptions().is_empty(), "nothing was stored");

    // Mutation evidence and JSON content type still gate the two POSTs.
    let no_samesite = phone.post_at(&subscribe_path, &body, None, (&[], &["Sec-Fetch-Site"]));
    assert_eq!(status_of(&no_samesite), 403);
    let no_content_type = phone.post_at(&subscribe_path, &body, None, (&[], &["Content-Type"]));
    assert_eq!(status_of(&no_content_type), 415);
    assert!(phone.subscriptions().is_empty(), "nothing was stored");

    // A GET on a write route and a POST on the reading route are 405.
    let get_write = phone.ask(&request(
        "GET",
        &subscribe_path,
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&get_write), 405);
    let read_path = phone.path("/api/push/key");
    let post_read = phone.post_at(&read_path, "{}", None, (&[], &[]));
    assert_eq!(status_of(&post_read), 405);
}

// ------------------------------------------------------ device removal key

/// A User-Agent per subscription that maps to a distinct closed-vocabulary
/// label, so a device key names exactly one row even when timestamps tie.
fn distinct_ua(index: u32) -> &'static str {
    match index {
        0 => "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/120.0 Safari/537.36",
        1 => "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1 Safari/605.1",
        2 => "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:121.0) Gecko/20100101 Firefox/121.0",
        3 => "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/537.36 Edg/120.0",
        4 => "Mozilla/5.0 (X11; CrOS x86_64) AppleWebKit/537.36 Chrome/120.0 Safari/537.36",
        5 => "Mozilla/5.0 (X11; Linux x86_64; rv:121.0) Gecko/20100101 Firefox/121.0",
        6 => "Mozilla/5.0 (Linux; Android 14; Mobile; rv:121.0) Gecko/121.0 Firefox/121.0",
        7 => "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1 CriOS/120.0",
        8 => "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120.0 Safari/537.36",
        9 => "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0; rv:121.0) Gecko/20100101 Firefox/121.0",
        _ => "Other",
    }
}

fn intent_json(label: &str, created_at: f64) -> serde_json::Value {
    serde_json::json!({
        "type": "RemovePhonePushDevice",
        "data": { "label": label, "created_at": created_at }
    })
}

#[test]
fn removing_a_push_device_matches_label_and_created_at_after_the_list_shifts() {
    let phone = Phone::start(true);
    let holder = phone.holder();
    let (p256dh, auth) = valid_keys();
    let store = phone.service.push_store().expect("the push store is open");

    // Fill the cap through the store directly so the route's write budget is
    // still available for the re-subscribe that evicts the oldest device.
    for n in 0..MAX_SUBSCRIPTIONS as u32 {
        store
            .subscribe(&endpoint(n + 1), &p256dh, &auth, Some(distinct_ua(n)))
            .expect("a valid subscription");
    }
    let before = holder.phone_view();
    assert_eq!(before.push_devices.len(), MAX_SUBSCRIPTIONS);
    let oldest = before.push_devices[0].clone();
    let target = before.push_devices[1].clone();
    assert_eq!(oldest.label, "Android \u{b7} Chrome");
    assert_eq!(target.label, "iOS \u{b7} Safari");

    // A re-subscribe at the cap evicts the oldest: the device that was rendered
    // at position 1 is now at position 0, and the old position names another row.
    let evicting = phone.post(
        "/api/push/subscribe",
        &subscribe_body(&endpoint(MAX_SUBSCRIPTIONS as u32 + 1), &p256dh, &auth),
        Some(distinct_ua(MAX_SUBSCRIPTIONS as u32)),
    );
    assert_eq!(status_of(&evicting), 200);
    let shifted = holder.phone_view();
    assert_eq!(shifted.push_devices.len(), MAX_SUBSCRIPTIONS);
    assert!(
        shifted.push_devices.iter().all(|d| d.label != oldest.label),
        "the oldest device was evicted at the cap"
    );
    assert_eq!(shifted.push_devices[0].label, target.label);
    assert_eq!(shifted.push_devices[0].created_at, target.created_at);

    let intent: UiIntent = serde_json::from_value(intent_json(&target.label, target.created_at))
        .expect("the removal intent carries the stable key, never an index");
    let after = holder.dispatch(intent);
    assert_eq!(after.phone.push_devices.len(), MAX_SUBSCRIPTIONS - 1);
    assert!(
        after
            .phone
            .push_devices
            .iter()
            .all(|d| d.label != target.label),
        "the exact device the view showed was removed"
    );
    let labels: Vec<String> = phone
        .subscriptions()
        .into_iter()
        .map(|entry| entry.label)
        .collect();
    assert!(!labels.contains(&target.label));
    assert!(
        labels.iter().any(|label| label == "macOS \u{b7} Edge"),
        "the device that moved into the old position was left alone"
    );

    // No entry matches: the stale key removed nothing and is not an error.
    let stable: Vec<String> = labels.clone();
    let stale: UiIntent = serde_json::from_value(intent_json(&target.label, target.created_at))
        .expect("a stale key still deserializes");
    let unchanged = holder.dispatch(stale);
    assert_eq!(unchanged.phone.push_devices.len(), stable.len());
    let after_stale: Vec<String> = phone
        .subscriptions()
        .into_iter()
        .map(|entry| entry.label)
        .collect();
    assert_eq!(after_stale, stable, "a missing entry changes nothing");

    // Wrong timestamp on an existing label also matches nothing.
    let survivor = after_stale[0].clone();
    let present = phone
        .subscriptions()
        .into_iter()
        .find(|entry| entry.label == survivor)
        .expect("the surviving entry");
    let wrong_time: UiIntent =
        serde_json::from_value(intent_json(&present.label, present.created_at as f64 + 1.0))
            .expect("a mismatched timestamp deserializes");
    let after_wrong_time = holder.dispatch(wrong_time);
    assert_eq!(after_wrong_time.phone.push_devices.len(), stable.len());
    let after_wrong: Vec<String> = phone
        .subscriptions()
        .into_iter()
        .map(|entry| entry.label)
        .collect();
    assert_eq!(
        after_wrong, stable,
        "a mismatched timestamp changes nothing"
    );
}
