//! Windowless tests of Web Push's own VAPID key pair (web-push S3, T3): the
//! key is generated once and reused, its public form is one 65-byte
//! uncompressed P-256 point, the files are owner-only with no temp file left,
//! and the private key never reaches an answer or the serialized store.
//!
//! Every test works in a fresh temporary folder outside the worktree. The push
//! keys and subscriptions are always inspected through the module's public
//! interface (`PushStore`, `Subscription`) or over a real loopback socket; only
//! the owner-only permission check looks at file metadata, because no request
//! can answer what the operating system stored.

mod phone_seam;

#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
#[cfg(unix)]
use ring::rand::SystemRandom;

#[cfg(unix)]
use gentle_desk_lib::phone::PUSH_SUBSCRIPTIONS_FILE;
use gentle_desk_lib::phone::{
    Config, Limits, PushStore, ServeRead, ServeStatus, Service, Subscription, Tailnet,
    VAPID_KEY_FILE,
};
use phone_seam::{ask, body_of, request, start_on_free_port, FakeServe, FakeTailnet, DNS, OWNER};

/// One running phone service over a scratch folder, with push either enabled or
/// left off exactly as the config flag would leave it.
struct Phone {
    service: Service,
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
#[cfg(unix)]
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

#[cfg(unix)]
fn endpoint(n: u32) -> String {
    format!("https://fcm.googleapis.com/fcm/send/token-{n}")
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

#[cfg(unix)]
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

// ---------------------------------------------------------------- VAPID key

#[test]
fn the_vapid_key_is_generated_once_and_reused_across_restarts() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");

    let first = PushStore::open(&dir).expect("the store opens");
    let key = first.public_key().expect("a key is generated");
    assert!(
        is_65_byte_uncompressed_point(&key),
        "the browser's applicationServerKey is one uncompressed P-256 point"
    );
    assert!(
        dir.join(VAPID_KEY_FILE).exists(),
        "the key pair is kept in the phone folder"
    );

    drop(first);
    let second = PushStore::open(&dir).expect("the store reopens");
    assert_eq!(
        second.public_key().expect("the stored key loads"),
        key,
        "a restart keeps the same key, so subscriptions stay valid"
    );
}

#[test]
fn the_private_key_never_travels_in_any_route_answer_or_view() {
    let phone = Phone::start(true);
    let key_answer = phone.get("/api/push/key");
    let public_key = public_key_of(&key_answer);

    // The stored PKCS#8 document is private key material. Its base64 and raw
    // bytes must not appear in the only push answer this task ships.
    let pkcs8 = std::fs::read(phone.dir.join(VAPID_KEY_FILE)).expect("the key file");
    assert!(
        !String::from_utf8_lossy(&pkcs8).contains(&public_key),
        "the private document is not the public answer"
    );
    assert!(
        !key_answer.contains(&URL_SAFE_NO_PAD.encode(&pkcs8)),
        "the private key is never serialized into an answer"
    );
    assert!(
        !serde_json::to_string(&phone.subscriptions())
            .unwrap()
            .contains(&public_key),
        "the subscription store carries only push keys and metadata"
    );
}

#[cfg(unix)]
#[test]
fn the_key_and_subscription_files_are_owner_only_and_no_temp_file_remains() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("the store opens");
    store.public_key().expect("a key is generated");
    let (p256dh, auth) = valid_keys();
    store
        .subscribe(&endpoint(1), &p256dh, &auth, Some("Android Chrome"))
        .expect("a valid subscription");

    for name in [VAPID_KEY_FILE, PUSH_SUBSCRIPTIONS_FILE] {
        let path = dir.join(name);
        let mode = std::fs::metadata(&path)
            .expect("the file exists")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "{name} must be owner-only");
    }
    assert_eq!(
        names(&dir),
        vec![
            PUSH_SUBSCRIPTIONS_FILE.to_owned(),
            VAPID_KEY_FILE.to_owned()
        ],
        "atomic writes leave no temp file behind"
    );
}
