//! Adversarial probe for Web Push T4 (suggested landing file for the
//! independent security verifier): the properties the committed suite does not
//! spell out as negative cases.
//!
//! - a tampered record or a wrong auth secret fails the AES-128-GCM tag;
//! - signing fails closed when the VAPID key is missing or damaged, without
//!   creating/rewriting the key or dropping the stored subscription, and sends
//!   nothing;
//! - a huge chat title is bounded in the encrypted payload (pushes stay small).
//!
//! Every test uses a fresh temporary folder outside the worktree and only the
//! public `phone` surface. No socket and no real network.

use std::path::Path;
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use gentle_desk_lib::phone::{
    encrypt_aes128gcm, Moment, MomentKind, PushPost, PushSender, PushStore, PushTransport,
    MAX_PUSH_MESSAGE_CHARS, MAX_PUSH_TITLE_CHARS, MAX_PUSH_WORKSPACE_CHARS,
    PUSH_SUBSCRIPTIONS_FILE, VAPID_KEY_FILE,
};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::hkdf::{self, HKDF_SHA256};
use ring::rand::{SecureRandom, SystemRandom};

struct Len(usize);

impl hkdf::KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

fn expand(prk: &hkdf::Prk, info: &[&[u8]], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    prk.expand(info, Len(len))
        .expect("expand")
        .fill(&mut out)
        .expect("fill");
    out
}

struct Receiver {
    private: Option<EphemeralPrivateKey>,
    public: Vec<u8>,
    auth: Vec<u8>,
}

impl Receiver {
    fn new() -> Self {
        let rng = SystemRandom::new();
        let private = EphemeralPrivateKey::generate(&ECDH_P256, &rng).expect("key");
        let public = private
            .compute_public_key()
            .expect("public")
            .as_ref()
            .to_vec();
        let mut auth = vec![0u8; 16];
        rng.fill(&mut auth).expect("auth");
        Self {
            private: Some(private),
            public,
            auth,
        }
    }

    fn p256dh(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.public)
    }

    fn auth_encoded(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.auth)
    }

    /// Open one record with the receiver's private key; `auth` is the secret
    /// used in the RFC 8291 HKDF extraction (the real one, or a wrong one).
    fn open(&mut self, record: &[u8], auth: &[u8]) -> Result<Vec<u8>, ()> {
        if record.len() <= 21 + 65 + 16 {
            return Err(());
        }
        let salt = &record[0..16];
        let ephemeral_public = &record[21..86];
        let mut ciphertext = record[86..].to_vec();
        let private = self.private.take().ok_or(())?;
        let shared = agreement::agree_ephemeral(
            private,
            &UnparsedPublicKey::new(&ECDH_P256, ephemeral_public),
            |secret| secret.to_vec(),
        )
        .map_err(|_| ())?;
        let prk_key = hkdf::Salt::new(HKDF_SHA256, auth).extract(&shared);
        let key_info = [
            b"WebPush: info\x00".as_slice(),
            self.public.as_slice(),
            ephemeral_public,
        ];
        let ikm = expand(&prk_key, &key_info, 32);
        let prk = hkdf::Salt::new(HKDF_SHA256, salt).extract(&ikm);
        let cek = expand(&prk, &[b"Content-Encoding: aes128gcm\x00".as_slice()], 16);
        let nonce_bytes = expand(&prk, &[b"Content-Encoding: nonce\x00".as_slice()], 12);
        let nonce: [u8; 12] = nonce_bytes.try_into().map_err(|_| ())?;
        let key = LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &cek).map_err(|_| ())?);
        let plaintext = key
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::empty(),
                &mut ciphertext,
            )
            .map_err(|_| ())?;
        if plaintext.last() != Some(&0x02) {
            return Err(());
        }
        Ok(plaintext[..plaintext.len() - 1].to_vec())
    }
}

struct FakeTransport {
    posts: Mutex<Vec<PushPost>>,
}

impl FakeTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            posts: Mutex::new(Vec::new()),
        })
    }

    fn posts(&self) -> Vec<PushPost> {
        self.posts.lock().expect("lock").clone()
    }
}

impl PushTransport for FakeTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        self.posts.lock().expect("lock").push(post.clone());
        Ok(201)
    }
}

fn fresh_store(dir: &Path) -> PushStore {
    std::fs::create_dir_all(dir).expect("dir");
    PushStore::open(dir).expect("store")
}

fn subscribed(store: &PushStore, endpoint: &str, receiver: &Receiver) {
    store
        .subscribe(
            endpoint,
            &receiver.p256dh(),
            &receiver.auth_encoded(),
            Some("Android Chrome"),
        )
        .expect("subscription");
}

#[test]
fn a_tampered_record_and_a_wrong_auth_secret_fail_the_aead_tag() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let store = fresh_store(&tmp.path().join("phone"));
    store.public_key().expect("key");

    let mut tampered_receiver = Receiver::new();
    let first = store
        .subscribe(
            "https://fcm.googleapis.com/fcm/send/tamper",
            &tampered_receiver.p256dh(),
            &tampered_receiver.auth_encoded(),
            None,
        )
        .expect("sub");
    let mut record = encrypt_aes128gcm(&first, b"probe payload").expect("encrypt");
    let last = record.last_mut().expect("tag byte");
    *last ^= 0x01;
    let tampered_auth = tampered_receiver.auth.clone();
    assert!(
        tampered_receiver.open(&record, &tampered_auth).is_err(),
        "a flipped tag byte must not authenticate"
    );

    let mut wrong_auth_receiver = Receiver::new();
    let second = store
        .subscribe(
            "https://fcm.googleapis.com/fcm/send/wrong-auth",
            &wrong_auth_receiver.p256dh(),
            &wrong_auth_receiver.auth_encoded(),
            None,
        )
        .expect("sub");
    let record = encrypt_aes128gcm(&second, b"probe payload").expect("encrypt");
    let mut wrong_auth = wrong_auth_receiver.auth.clone();
    wrong_auth[0] ^= 0xff;
    assert!(
        wrong_auth_receiver.open(&record, &wrong_auth).is_err(),
        "a wrong auth secret derives a wrong key and must not authenticate"
    );
}

#[test]
fn signing_fails_closed_without_creating_or_replacing_the_key_or_dropping_the_subscription() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let source = fresh_store(&tmp.path().join("source"));
    source.public_key().expect("key");
    let receiver = Receiver::new();
    subscribed(
        &source,
        "https://fcm.googleapis.com/fcm/send/kept",
        &receiver,
    );
    let subscriptions = std::fs::read(source_path(&tmp, "source").join(PUSH_SUBSCRIPTIONS_FILE))
        .expect("stored subscriptions");
    let moment = Moment {
        kind: MomentKind::Done,
        chat_id: "session:C:/x".to_owned(),
        title: "Listo".to_owned(),
        workspace: None,
        message: None,
    };

    // Missing key: signing refuses, no key file appears, the subscription stays.
    let missing_dir = tmp.path().join("missing");
    std::fs::create_dir_all(&missing_dir).expect("dir");
    std::fs::write(missing_dir.join(PUSH_SUBSCRIPTIONS_FILE), &subscriptions).expect("copy");
    let store = PushStore::open(&missing_dir).expect("store");
    assert!(store
        .vapid_authorization("https://fcm.googleapis.com/fcm/send/kept", 1)
        .is_err());
    let transport = FakeTransport::new();
    PushSender::new(transport.clone())
        .send_moment(&store, &moment)
        .expect("send loop");
    assert!(transport.posts().is_empty(), "nothing leaves without a key");
    assert_eq!(store.subscriptions().expect("readable").len(), 1);
    assert!(
        !missing_dir.join(VAPID_KEY_FILE).exists(),
        "signing never materializes a key"
    );

    // Damaged key: still fail closed, no regeneration, same bytes, same subscription.
    let damaged_dir = tmp.path().join("damaged");
    std::fs::create_dir_all(&damaged_dir).expect("dir");
    std::fs::write(damaged_dir.join(PUSH_SUBSCRIPTIONS_FILE), &subscriptions).expect("copy");
    std::fs::write(damaged_dir.join(VAPID_KEY_FILE), b"damaged").expect("damaged key");
    let store = PushStore::open(&damaged_dir).expect("store");
    assert!(store
        .vapid_authorization("https://fcm.googleapis.com/fcm/send/kept", 1)
        .is_err());
    let transport = FakeTransport::new();
    PushSender::new(transport.clone())
        .send_moment(&store, &moment)
        .expect("send loop");
    assert!(
        transport.posts().is_empty(),
        "nothing leaves with a bad key"
    );
    assert_eq!(store.subscriptions().expect("readable").len(), 1);
    assert_eq!(
        std::fs::read(damaged_dir.join(VAPID_KEY_FILE)).expect("key file"),
        b"damaged",
        "signing never replaces a damaged key"
    );
}

fn source_path(tmp: &tempfile::TempDir, name: &str) -> std::path::PathBuf {
    tmp.path().join(name)
}

#[test]
fn a_huge_chat_title_is_bounded_in_the_encrypted_payload() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let store = fresh_store(&tmp.path().join("phone"));
    store.public_key().expect("key");
    let mut receiver = Receiver::new();
    let subscription = store
        .subscribe(
            "https://fcm.googleapis.com/fcm/send/small",
            &receiver.p256dh(),
            &receiver.auth_encoded(),
            None,
        )
        .expect("sub");
    assert_eq!(
        store.subscriptions().expect("readable")[0].endpoint,
        subscription.endpoint
    );
    let transport = FakeTransport::new();
    let sender = PushSender::new(transport.clone());
    sender
        .send_moment(
            &store,
            &Moment {
                kind: MomentKind::Question,
                chat_id: "session:C:/x".to_owned(),
                title: "T".repeat(100_000),
                workspace: Some("W".repeat(100_000)),
                message: Some("M".repeat(100_000)),
            },
        )
        .expect("send loop");
    let posts = transport.posts();
    assert_eq!(posts.len(), 1);
    let auth = receiver.auth.clone();
    let plaintext = receiver.open(&posts[0].body, &auth).expect("decrypts");
    assert!(
        plaintext.len() < 1024,
        "the encrypted payload stays small: {} bytes",
        plaintext.len()
    );
    let payload: serde_json::Value = serde_json::from_slice(&plaintext).expect("JSON payload");
    assert_eq!(payload["kind"], "question");
    assert!(
        payload["chat"].as_str().expect("title").chars().count() <= MAX_PUSH_TITLE_CHARS,
        "the title is cut to the bound"
    );
    assert!(
        payload["workspace"]
            .as_str()
            .expect("workspace")
            .chars()
            .count()
            <= MAX_PUSH_WORKSPACE_CHARS,
        "the workspace label is cut to the bound"
    );
    assert!(
        payload["message"]
            .as_str()
            .expect("message")
            .chars()
            .count()
            <= MAX_PUSH_MESSAGE_CHARS,
        "the message is cut to the bound"
    );
}
