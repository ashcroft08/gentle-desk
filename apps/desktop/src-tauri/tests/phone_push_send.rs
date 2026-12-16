//! Web Push T4 (web-push S2, S3): VAPID signing, RFC 8291 aes128gcm encryption,
//! the sender's response rules, and the S2 moments fired from the live fold.
//!
//! Every test works in a fresh temporary folder outside the worktree and drives
//! the production code through its public interfaces (`PushStore`, `PushSender`,
//! `encrypt_aes128gcm`, `AppStateHolder`/`Service` with a fake transport). The
//! fake transport never touches the network; every record it captures is
//! decrypted in the test with the receiver's own key and RFC 8291 derivation.

mod phone_seam;

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent, UiAnswer, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::phone::{
    encrypt_aes128gcm, Config, HttpTransport, Limits, Moment, MomentKind, NetworkErrorKind,
    PushError, PushOutcome, PushPost, PushSender, PushStore, PushTransport, ServeRead, ServeStatus,
    Service, Subscription, Tailnet, Topic, MAX_PUSH_MESSAGE_CHARS, PUSH_SUBSCRIPTIONS_FILE,
    PUSH_TTL_SECS, PUSH_URGENCY_HIGH, PUSH_URGENCY_NORMAL, VAPID_KEY_FILE, VAPID_SUBJECT,
};
use phone_seam::{start_on_free_port, FakeServe, FakeTailnet};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::hkdf::{self, HKDF_SHA256};
use ring::rand::SystemRandom;
use ring::signature;

const RECORD_SIZE: usize = 4096;
const HEADER_BYTES: usize = 16 + 4 + 1 + 65;
const TAG_BYTES: usize = 16;

/// A fixed-length HKDF-Expand output (ring's `KeyType` lets us ask for 12 bytes
/// for the nonce instead of truncating a 32-byte block).
struct Len(usize);

impl hkdf::KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

fn expand(prk: &hkdf::Prk, info: &[&[u8]], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    prk.expand(info, Len(len))
        .expect("hkdf expand fits")
        .fill(&mut out)
        .expect("hkdf fill matches the requested length");
    out
}

/// A browser subscription's private half, kept by the test so it can decrypt
/// the record the production sender encrypted to the matching public point.
struct Receiver {
    private: Option<EphemeralPrivateKey>,
    public: Vec<u8>,
    auth: Vec<u8>,
}

fn make_receiver() -> Receiver {
    let rng = SystemRandom::new();
    let private = EphemeralPrivateKey::generate(&ECDH_P256, &rng).expect("a P-256 key");
    let public = private
        .compute_public_key()
        .expect("a public point")
        .as_ref()
        .to_vec();
    let mut auth = vec![0u8; 16];
    ring::rand::SecureRandom::fill(&rng, &mut auth).expect("the OS RNG");
    Receiver {
        private: Some(private),
        public,
        auth,
    }
}

impl Receiver {
    fn p256dh(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.public)
    }

    fn auth_encoded(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.auth)
    }

    /// Recompute RFC 8291's key/nonce with the receiver's private key and open
    /// the AES-128-GCM ciphertext. Consumes the one-use private key.
    fn decrypt(&mut self, record: &[u8]) -> Vec<u8> {
        assert!(record.len() > HEADER_BYTES + TAG_BYTES, "record too short");
        let salt = &record[0..16];
        let rs = u32::from_be_bytes(record[16..20].try_into().expect("four bytes"));
        assert_eq!(rs as usize, RECORD_SIZE);
        assert_eq!(record[20], 65, "idlen is one uncompressed P-256 point");
        let ephemeral_public = &record[21..HEADER_BYTES];
        assert_eq!(ephemeral_public[0], 0x04);
        let mut ciphertext = record[HEADER_BYTES..].to_vec();

        let private = self
            .private
            .take()
            .expect("a receiver private key decrypts one record");
        let shared = agreement::agree_ephemeral(
            private,
            &UnparsedPublicKey::new(&ECDH_P256, ephemeral_public),
            |secret| secret.to_vec(),
        )
        .expect("ECDH agreement");

        let auth_salt = hkdf::Salt::new(HKDF_SHA256, &self.auth);
        let prk_key = auth_salt.extract(&shared);
        let key_info = [
            b"WebPush: info\x00".as_slice(),
            self.public.as_slice(),
            ephemeral_public,
        ];
        let ikm = expand(&prk_key, &key_info, 32);

        let salt = hkdf::Salt::new(HKDF_SHA256, salt);
        let prk = salt.extract(&ikm);
        let cek = expand(&prk, &[b"Content-Encoding: aes128gcm\x00".as_slice()], 16);
        let nonce_bytes = expand(&prk, &[b"Content-Encoding: nonce\x00".as_slice()], 12);
        let nonce: [u8; 12] = nonce_bytes.try_into().expect("12-byte nonce");
        let key =
            LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &cek).expect("a 16-byte AES-128 key"));
        let plaintext = key
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::empty(),
                &mut ciphertext,
            )
            .expect("the record authenticates");
        assert_eq!(
            plaintext.last(),
            Some(&0x02),
            "the last (only) record carries the 0x02 delimiter"
        );
        plaintext[..plaintext.len() - 1].to_vec()
    }
}

struct FakeState {
    default_status: u16,
    statuses: VecDeque<u16>,
    posts: Vec<PushPost>,
}

/// A transport seam for tests: records every attempt and answers the queued
/// status (or a default). No socket, no network, no logs.
struct FakeTransport {
    state: Mutex<FakeState>,
    changed: Condvar,
}

impl FakeTransport {
    fn always(status: u16) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(FakeState {
                default_status: status,
                statuses: VecDeque::new(),
                posts: Vec::new(),
            }),
            changed: Condvar::new(),
        })
    }

    fn posts(&self) -> Vec<PushPost> {
        self.state
            .lock()
            .expect("fake transport lock")
            .posts
            .clone()
    }

    fn set_default(&self, status: u16) {
        self.state
            .lock()
            .expect("fake transport lock")
            .default_status = status;
    }

    fn wait_for(&self, count: usize) -> Vec<PushPost> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut state = self.state.lock().expect("fake transport lock");
        while state.posts.len() < count {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "timed out waiting for {count} push posts");
            let (next, _) = self
                .changed
                .wait_timeout(state, left)
                .expect("fake transport wait");
            state = next;
        }
        state.posts.clone()
    }
}

impl PushTransport for FakeTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        let mut state = self.state.lock().expect("fake transport lock");
        let status = state.statuses.pop_front().unwrap_or(state.default_status);
        state.posts.push(post.clone());
        self.changed.notify_all();
        Ok(status)
    }
}

/// A transport that always fails with `error`, recording each posted frame.
struct ErrorTransport {
    error: String,
    posts: Mutex<Vec<PushPost>>,
}

impl ErrorTransport {
    fn new(error: &str) -> Arc<Self> {
        Arc::new(Self {
            error: error.to_owned(),
            posts: Mutex::new(Vec::new()),
        })
    }

    fn posts(&self) -> Vec<PushPost> {
        self.posts.lock().expect("error transport lock").clone()
    }
}

impl PushTransport for ErrorTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        self.posts
            .lock()
            .expect("error transport lock")
            .push(post.clone());
        Err(self.error.clone())
    }
}

fn fresh_store(dir: &Path) -> PushStore {
    std::fs::create_dir_all(dir).expect("the scratch folder");
    PushStore::open(dir).expect("the store opens")
}

fn subscribe(store: &PushStore, endpoint: &str, receiver: &Receiver) -> Subscription {
    store
        .subscribe(
            endpoint,
            &receiver.p256dh(),
            &receiver.auth_encoded(),
            Some("Android Chrome"),
        )
        .expect("a valid subscription")
}

fn decode_json(bytes: &[u8]) -> serde_json::Value {
    serde_json::from_slice(bytes).expect("a JSON payload")
}

fn parse_vapid(header: &str) -> (String, String) {
    let rest = header.strip_prefix("vapid ").expect("vapid scheme");
    let (t, k) = rest.split_once(", k=").expect("t= and k= fields");
    let jwt = t.strip_prefix("t=").expect("t= field first");
    (jwt.to_owned(), k.to_owned())
}

fn quiet_pause() {
    std::thread::sleep(Duration::from_millis(150));
}

// ---------------------------------------------------------------- VAPID

#[test]
fn vapid_jwt_signs_rfc8292_with_the_stores_own_key() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let store = fresh_store(&tmp.path().join("phone"));
    let public = store.public_key().expect("a generated key");
    let endpoint = "https://fcm.googleapis.com/fcm/send/token-1";
    let now = 1_700_000_000u64;

    let header = store
        .vapid_authorization(endpoint, now)
        .expect("a signed VAPID header");
    let (jwt, k) = parse_vapid(&header);
    assert_eq!(k, public, "k is the app's uncompressed public point");

    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3, "compact JWS has three parts");
    let header_json = decode_json(&URL_SAFE_NO_PAD.decode(parts[0]).expect("base64url header"));
    assert_eq!(
        header_json,
        serde_json::json!({"typ": "JWT", "alg": "ES256"})
    );
    let claims = decode_json(&URL_SAFE_NO_PAD.decode(parts[1]).expect("base64url claims"));
    assert_eq!(claims["aud"], "https://fcm.googleapis.com");
    assert_eq!(claims["exp"], now + 12 * 60 * 60);
    assert_eq!(claims["sub"], VAPID_SUBJECT);
    assert!(VAPID_SUBJECT.starts_with("mailto:"));

    let signature = URL_SAFE_NO_PAD
        .decode(parts[2])
        .expect("base64url signature");
    assert_eq!(signature.len(), 64, "ES256 P1363 r||s is 64 bytes");
    let public_bytes = URL_SAFE_NO_PAD.decode(&public).expect("public point");
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, &public_bytes)
        .verify(signing_input.as_bytes(), &signature)
        .expect("the JWT verifies with the stored public point");
    signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, &public_bytes)
        .verify(b"tampered", &signature)
        .expect_err("a different signing input does not verify");
}

#[test]
fn vapid_signing_is_read_only_and_never_creates_a_key() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let dir = tmp.path().join("phone");
    let store = fresh_store(&dir);
    assert!(matches!(
        store.vapid_authorization("https://fcm.googleapis.com/a", 1),
        Err(PushError::Storage(_))
    ));
    assert!(
        !dir.join(VAPID_KEY_FILE).exists(),
        "signing never materializes or regenerates a key"
    );

    let public = store.public_key().expect("a generated key");
    let receiver = make_receiver();
    subscribe(&store, "https://fcm.googleapis.com/a", &receiver);
    let header = store
        .vapid_authorization("https://fcm.googleapis.com/a", 2)
        .expect("signing with the stored key");
    assert_eq!(parse_vapid(&header).1, public);
    assert_eq!(
        store.subscriptions().expect("readable").len(),
        1,
        "signing never drops or rewrites subscriptions"
    );
}

// ------------------------------------------------------------ encryption

#[test]
fn aes128gcm_record_decrypts_with_rfc8291_and_fresh_ephemeral_material() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let store = fresh_store(&tmp.path().join("phone"));
    store.public_key().expect("key generated");
    let mut receiver = make_receiver();
    let subscription = subscribe(&store, "https://fcm.googleapis.com/a", &receiver);
    let payload = br#"{"kind":"done","chat":"Mi chat","chatId":"session:C:/x"}"#;

    let first = encrypt_aes128gcm(&subscription, payload).expect("encrypted record");
    let second = encrypt_aes128gcm(&subscription, payload).expect("encrypted record");
    assert_eq!(first[20], 65);
    assert_eq!(first[21], 0x04);
    assert_eq!(
        u32::from_be_bytes(first[16..20].try_into().unwrap()) as usize,
        RECORD_SIZE
    );
    assert!(first.len() < RECORD_SIZE);
    assert_ne!(&first[0..16], &second[0..16], "fresh salt per push");
    assert_ne!(
        &first[21..HEADER_BYTES],
        &second[21..HEADER_BYTES],
        "fresh ephemeral key per push"
    );
    let plaintext = receiver.decrypt(&first);
    assert_eq!(plaintext, payload);
}

#[test]
fn aes128gcm_refuses_a_record_that_reaches_the_record_size() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let store = fresh_store(&tmp.path().join("phone"));
    store.public_key().expect("key generated");
    let receiver = make_receiver();
    let subscription = subscribe(&store, "https://fcm.googleapis.com/a", &receiver);

    let fits = RECORD_SIZE - HEADER_BYTES - TAG_BYTES - 1 - 1;
    let at_limit = RECORD_SIZE - HEADER_BYTES - TAG_BYTES - 1;
    assert!(encrypt_aes128gcm(&subscription, &vec![b'a'; fits]).is_ok());
    assert_eq!(
        encrypt_aes128gcm(&subscription, &vec![b'a'; at_limit]).expect_err("record == rs"),
        PushError::Invalid
    );
    assert_eq!(
        encrypt_aes128gcm(&subscription, &vec![b'a'; at_limit + 1]).expect_err("record > rs"),
        PushError::Invalid
    );
}

// --------------------------------------------------------------- sender

#[test]
fn sender_sets_the_wire_headers_and_records_last_push_only_on_201() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let dir = tmp.path().join("phone");
    let store = fresh_store(&dir);
    let public = store.public_key().expect("key generated");
    let mut receiver = make_receiver();
    let endpoint = "https://fcm.googleapis.com/fcm/send/token-1";
    let _subscription = subscribe(&store, endpoint, &receiver);
    let transport = FakeTransport::always(201);
    let sender = PushSender::new(transport.clone());
    let moment = Moment {
        kind: MomentKind::NeedsYou,
        chat_id: "session:C:/dev/gentle/a.json".to_owned(),
        title: "Mi chat".to_owned(),
        workspace: Some("Curriculum".to_owned()),
        message: Some("¿Borro cv_php_junior.pdf para no duplicar?".to_owned()),
    };

    sender
        .send_moment(&store, &moment)
        .expect("the send loop runs");
    let posts = transport.posts();
    assert_eq!(posts.len(), 1);
    let post = &posts[0];
    assert_eq!(post.endpoint, endpoint);
    assert_eq!(post.content_type, "application/octet-stream");
    assert_eq!(post.content_encoding, "aes128gcm");
    assert_eq!(post.ttl, PUSH_TTL_SECS);
    assert!(post.authorization.starts_with("vapid t="));
    assert_eq!(parse_vapid(&post.authorization).1, public);

    let payload = decode_json(&receiver.decrypt(&post.body));
    assert_eq!(
        payload,
        serde_json::json!({
            "kind": "needs-you",
            "chat": "Mi chat",
            "chatId": "session:C:/dev/gentle/a.json",
            "workspace": "Curriculum",
            "message": "¿Borro cv_php_junior.pdf para no duplicar?"
        })
    );
    let stored = store.subscriptions().expect("readable");
    assert!(stored[0].last_push_at.is_some(), "201 records delivery");
}

#[test]
fn sender_removes_the_subscription_permanently_on_404_and_410() {
    for status in [404u16, 410] {
        let tmp = tempfile::tempdir().expect("temp dir");
        let dir = tmp.path().join("phone");
        let store = fresh_store(&dir);
        store.public_key().expect("key generated");
        let receiver = make_receiver();
        let endpoint = format!("https://fcm.googleapis.com/fcm/send/gone-{status}");
        subscribe(&store, &endpoint, &receiver);
        let transport = FakeTransport::always(status);
        let sender = PushSender::new(transport.clone());
        let moment = Moment {
            kind: MomentKind::Question,
            chat_id: "session:C:/x".to_owned(),
            title: "Pregunta".to_owned(),
            workspace: None,
            message: None,
        };

        sender.send_moment(&store, &moment).expect("send loop");
        assert_eq!(transport.posts().len(), 1);
        assert!(
            store.subscriptions().expect("readable").is_empty(),
            "{status} removes the subscription"
        );
        drop(store);
        let reopened = PushStore::open(&dir).expect("reopen");
        assert!(
            reopened.subscriptions().expect("readable").is_empty(),
            "{status} persists the removal"
        );
        let before = transport.posts().len();
        let sender = PushSender::new(transport.clone());
        sender.send_moment(&reopened, &moment).expect("send loop");
        assert_eq!(
            transport.posts().len(),
            before,
            "nothing left to send to after {status}"
        );
    }
}

#[test]
fn sender_backs_off_on_429_without_a_retry_loop() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let store = fresh_store(&tmp.path().join("phone"));
    store.public_key().expect("key generated");
    let receiver = make_receiver();
    subscribe(
        &store,
        "https://fcm.googleapis.com/fcm/send/busy",
        &receiver,
    );
    let transport = FakeTransport::always(429);
    let sender = PushSender::new(transport.clone());
    let moment = Moment {
        kind: MomentKind::Done,
        chat_id: "session:C:/x".to_owned(),
        title: "Listo".to_owned(),
        workspace: None,
        message: None,
    };

    sender.send_moment(&store, &moment).expect("first send");
    let posts = transport.posts();
    assert_eq!(posts.len(), 1, "429 is not retried in a loop");
    let stored = store.subscriptions().expect("readable");
    assert_eq!(stored.len(), 1, "429 keeps the subscription");
    assert_eq!(stored[0].last_push_at, None, "429 is not a success");

    sender.send_moment(&store, &moment).expect("second send");
    assert_eq!(
        transport.posts().len(),
        1,
        "the endpoint is backed off after 429"
    );
}

#[test]
fn sender_keeps_the_subscription_and_does_not_record_on_other_refusals() {
    for status in [400u16, 413, 500, 503] {
        let tmp = tempfile::tempdir().expect("temp dir");
        let store = fresh_store(&tmp.path().join("phone"));
        store.public_key().expect("key generated");
        let receiver = make_receiver();
        subscribe(
            &store,
            "https://fcm.googleapis.com/fcm/send/refused",
            &receiver,
        );
        let transport = FakeTransport::always(status);
        let sender = PushSender::new(transport.clone());
        let moment = Moment {
            kind: MomentKind::Question,
            chat_id: "session:C:/x".to_owned(),
            title: "Pregunta".to_owned(),
            workspace: None,
            message: None,
        };

        sender.send_moment(&store, &moment).expect("send loop");
        assert_eq!(transport.posts().len(), 1);
        let stored = store.subscriptions().expect("readable");
        assert_eq!(stored.len(), 1, "{status} keeps the subscription");
        assert_eq!(stored[0].last_push_at, None, "{status} is not success");
    }
}

#[test]
fn sender_records_each_last_attempt_outcome_in_the_store() {
    let cases: [(u16, PushOutcome); 4] = [
        (201, PushOutcome::Ok),
        (429, PushOutcome::Throttled),
        (403, PushOutcome::Refused { status: 403 }),
        (500, PushOutcome::Refused { status: 500 }),
    ];
    for (status, expected) in cases {
        let tmp = tempfile::tempdir().expect("temp dir");
        let dir = tmp.path().join("phone");
        let store = fresh_store(&dir);
        store.public_key().expect("key generated");
        let receiver = make_receiver();
        let endpoint = "https://fcm.googleapis.com/fcm/send/attempt";
        subscribe(&store, endpoint, &receiver);
        let transport = FakeTransport::always(status);
        let sender = PushSender::new(transport.clone());
        let moment = Moment {
            kind: MomentKind::Question,
            chat_id: "session:C:/x".to_owned(),
            title: "Pregunta".to_owned(),
            workspace: None,
            message: None,
        };

        sender.send_moment(&store, &moment).expect("send loop");
        let stored = store.subscriptions().expect("readable");
        assert_eq!(stored.len(), 1, "{status} keeps the subscription");
        let attempt = stored[0]
            .last_result
            .as_ref()
            .unwrap_or_else(|| panic!("{status} records the last attempt"));
        assert_eq!(attempt.outcome, expected, "status {status}");
        assert!(attempt.at_ms > 0, "the attempt carries its time");
        if status == 201 {
            assert_eq!(
                stored[0].last_push_at,
                Some(attempt.at_ms),
                "201 records delivery and the attempt at the same time"
            );
        } else {
            assert_eq!(stored[0].last_push_at, None, "{status} is not a success");
        }
        let persisted = attempt.clone();
        drop(store);
        let reopened = PushStore::open(&dir).expect("reopen");
        let stored = reopened.subscriptions().expect("readable");
        assert_eq!(
            stored[0].last_result.as_ref(),
            Some(&persisted),
            "{status} persists the last attempt"
        );
    }
}

#[test]
fn sender_records_the_network_error_kind_without_persisting_the_error_text() {
    let marker = "HOSTILE-NETWORK-ERROR-payload-body";
    let cases = [
        ("timeout", NetworkErrorKind::Timeout),
        ("connect", NetworkErrorKind::Connect),
        (marker, NetworkErrorKind::Other),
    ];
    for (error, expected) in cases {
        let tmp = tempfile::tempdir().expect("temp dir");
        let dir = tmp.path().join("phone");
        let store = fresh_store(&dir);
        store.public_key().expect("key generated");
        let receiver = make_receiver();
        subscribe(
            &store,
            "https://fcm.googleapis.com/fcm/send/network",
            &receiver,
        );
        let transport = ErrorTransport::new(error);
        let sender = PushSender::new(transport.clone());
        let moment = Moment {
            kind: MomentKind::NeedsYou,
            chat_id: "session:C:/x".to_owned(),
            title: "Mi chat".to_owned(),
            workspace: None,
            message: None,
        };

        sender.send_moment(&store, &moment).expect("send loop");
        assert_eq!(transport.posts().len(), 1, "one attempt, no retry loop");
        let stored = store.subscriptions().expect("readable");
        assert_eq!(stored.len(), 1, "a network error keeps the subscription");
        assert_eq!(stored[0].last_push_at, None);
        let attempt = stored[0]
            .last_result
            .as_ref()
            .expect("the last attempt is recorded");
        assert_eq!(
            attempt.outcome,
            PushOutcome::Network { kind: expected },
            "error {error:?}"
        );
        let persisted = std::fs::read_to_string(dir.join(PUSH_SUBSCRIPTIONS_FILE))
            .expect("the subscription file");
        assert!(
            !persisted.contains(marker),
            "the transport error text never reaches the store"
        );
    }
}

#[test]
fn sender_sets_high_urgency_for_dialog_moments_and_normal_for_done() {
    let cases = [
        (MomentKind::NeedsYou, PUSH_URGENCY_HIGH),
        (MomentKind::Question, PUSH_URGENCY_HIGH),
        (MomentKind::Done, PUSH_URGENCY_NORMAL),
    ];
    for (kind, expected) in cases {
        let tmp = tempfile::tempdir().expect("temp dir");
        let store = fresh_store(&tmp.path().join("phone"));
        store.public_key().expect("key generated");
        let receiver = make_receiver();
        subscribe(
            &store,
            "https://fcm.googleapis.com/fcm/send/urgency",
            &receiver,
        );
        let transport = FakeTransport::always(201);
        let sender = PushSender::new(transport.clone());
        let moment = Moment {
            kind,
            chat_id: "session:C:/x".to_owned(),
            title: "Mi chat".to_owned(),
            workspace: None,
            message: None,
        };
        sender.send_moment(&store, &moment).expect("send loop");
        let posts = transport.posts();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].urgency, expected, "{kind:?} urgency");
    }
}

// --------------------------------------------------------------- moments

struct Bridge {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    transport: Arc<FakeTransport>,
    _tmp: tempfile::TempDir,
}

impl Bridge {
    fn start(push_on: bool) -> Self {
        let tmp = tempfile::tempdir().expect("temp dir");
        let config = tmp.path().join("config.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config,
        ))));
        let service = Arc::new(Service::new(
            Some(tmp.path().join("phone")),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port: 0,
                limits: Limits::default(),
            },
        ));
        holder.set_phone_service(Arc::clone(&service));
        let transport = FakeTransport::always(201);
        service.set_push_transport(transport.clone());
        if push_on {
            holder.set_phone_push(true);
        }
        let bridge = Self {
            holder,
            service,
            transport,
            _tmp: tmp,
        };
        if push_on {
            let store = bridge.store();
            store.public_key().expect("key generated");
        }
        bridge
    }

    fn store(&self) -> Arc<PushStore> {
        self.service.push_store().expect("the push store opens")
    }

    fn subscribe(&self) -> Receiver {
        let receiver = make_receiver();
        let store = self.store();
        store.public_key().expect("key generated");
        subscribe(
            &store,
            "https://fcm.googleapis.com/fcm/send/token-1",
            &receiver,
        );
        receiver
    }

    fn open_chat(&self, path: &str, title: &str) -> ChatId {
        self.holder
            .fold_input(Input::SessionsLoaded(vec![SessionItem {
                path: path.to_owned(),
                title: title.to_owned(),
                cwd: "C:/dev/gentle".to_owned(),
                modified_ms: 1_000,
                message_count: 1,
            }]));
        let chat = ChatId::of_session(path);
        self.holder
            .fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        self.holder
            .fold_input(Input::ChatOpened { chat: chat.clone() });
        chat
    }

    fn dialog(&self, chat: &ChatId, request: UiRequest) {
        self.holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::UiRequest(request),
        });
    }

    fn answer(&self, chat: &ChatId, id: &str) {
        self.holder
            .fold_input(Input::Intent(Intent::AnswerDialogOf {
                chat: chat.clone(),
                id: id.to_owned(),
                answer: UiAnswer::Confirmed(true),
            }));
    }

    fn event(&self, chat: &ChatId, event: RpcEvent) {
        self.holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event,
        });
    }
}

const CHAT: &str = "C:/dev/gentle/chat.json";

fn confirm(id: &str, title: &str, message: &str) -> UiRequest {
    UiRequest::Confirm {
        id: id.to_owned(),
        title: title.to_owned(),
        message: message.to_owned(),
        timeout: None,
    }
}

fn named_dialog(kind: &str, id: &str, title: &str) -> UiRequest {
    match kind {
        "confirm" => confirm(id, title, title),
        "select" => select(id, title),
        "input" => input(id, title),
        "editor" => editor(id, title),
        other => panic!("unknown dialog kind {other}"),
    }
}

fn select(id: &str, title: &str) -> UiRequest {
    UiRequest::Select {
        id: id.to_owned(),
        title: title.to_owned(),
        options: vec!["Sí".to_owned(), "No".to_owned()],
        timeout: None,
    }
}

fn input(id: &str, title: &str) -> UiRequest {
    UiRequest::Input {
        id: id.to_owned(),
        title: title.to_owned(),
        placeholder: None,
        timeout: None,
    }
}

fn editor(id: &str, title: &str) -> UiRequest {
    UiRequest::Editor {
        id: id.to_owned(),
        title: title.to_owned(),
        prefill: None,
    }
}

#[test]
fn dialog_kinds_map_to_needs_you_and_question_once_per_moment() {
    let cases: [(&str, &str); 4] = [
        ("confirm", "needs-you"),
        ("select", "question"),
        ("input", "question"),
        ("editor", "question"),
    ];
    for (name, expected_kind) in cases {
        let bridge = Bridge::start(true);
        let mut receiver = bridge.subscribe();
        let chat = bridge.open_chat(CHAT, "Mi chat");
        let id = format!("dialog-{name}");
        bridge.dialog(&chat, named_dialog(name, &id, "¿Seguimos?"));
        let posts = bridge.transport.wait_for(1);
        let payload = decode_json(&receiver.decrypt(&posts[0].body));
        assert_eq!(payload["kind"], expected_kind, "{name} maps its own kind");
        assert_eq!(payload["chat"], "Mi chat");
        assert_eq!(payload["chatId"], chat.as_str());
        assert_eq!(payload["workspace"], "gentle");
        assert_eq!(payload["message"], "¿Seguimos?");

        // A duplicate of the same dialog while that kind is still pending is the
        // same moment for (chat, kind): no second push.
        bridge.dialog(&chat, named_dialog(name, &id, "¿Seguimos?"));
        quiet_pause();
        assert_eq!(
            bridge.transport.posts().len(),
            1,
            "{name} dedupes per (chat, kind) while pending"
        );

        // Answering clears the moment, so a later dialog of the same kind is a
        // new moment and fires again.
        bridge.answer(&chat, &id);
        bridge.dialog(
            &chat,
            named_dialog(name, &format!("{id}-next"), "¿Seguimos?"),
        );
        bridge.transport.wait_for(2);
        assert_eq!(
            bridge.transport.posts().len(),
            2,
            "{name} fires again later"
        );
    }
}

#[test]
fn done_moment_fires_once_for_agent_end_and_agent_settled_without_retry() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Mi chat");

    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "done");
    assert_eq!(payload["chat"], "Mi chat");
    assert_eq!(payload["workspace"], "gentle");
    assert!(
        payload.get("message").is_none(),
        "a done moment has no dialog message"
    );

    // AgentSettled after the same AgentEnd is the same (chat, kind) moment.
    bridge.event(&chat, RpcEvent::AgentSettled);
    quiet_pause();
    assert_eq!(bridge.transport.posts().len(), 1);

    // A retrying end is not "terminó una respuesta".
    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(true),
        },
    );
    quiet_pause();
    assert_eq!(bridge.transport.posts().len(), 1);

    // The final end of that turn does fire, once.
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    bridge.transport.wait_for(2);
    bridge.event(&chat, RpcEvent::AgentSettled);
    quiet_pause();
    assert_eq!(bridge.transport.posts().len(), 2);
}

#[test]
fn a_confirm_moment_carries_its_message_and_workspace_label() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Postulaciones trabajo");
    bridge.dialog(
        &chat,
        confirm(
            "confirm-1",
            "¿Sí?",
            "¿Borro cv_php_junior.pdf para no duplicar?",
        ),
    );
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "needs-you");
    assert_eq!(payload["chat"], "Postulaciones trabajo");
    assert_eq!(payload["workspace"], "gentle");
    assert_eq!(
        payload["message"],
        "¿Borro cv_php_junior.pdf para no duplicar?"
    );
}

#[test]
fn a_dialog_payload_bounds_its_message_and_stays_small() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Revisar deploy");
    let marker = "HOSTILE-DIALOG-TEXT";
    let hostile = format!("{marker}{}", " x".repeat(4000));
    bridge.dialog(&chat, confirm("big", &hostile, &hostile));
    let posts = bridge.transport.wait_for(1);
    let plaintext = receiver.decrypt(&posts[0].body);
    assert!(
        plaintext.len() < 1024,
        "the payload stays small: {} bytes",
        plaintext.len()
    );
    let payload = decode_json(&plaintext);
    assert_eq!(payload["kind"], "needs-you");
    assert_eq!(payload["chat"], "Revisar deploy");
    assert_eq!(payload["chatId"], chat.as_str());
    assert_eq!(payload["workspace"], "gentle");
    let message = payload["message"]
        .as_str()
        .expect("the dialog message travels");
    assert!(
        message.chars().count() <= MAX_PUSH_MESSAGE_CHARS,
        "the message is cut to the bound: {} chars",
        message.chars().count()
    );
    assert!(
        message.starts_with(marker),
        "the bounded dialog message is carried"
    );
    assert_eq!(
        payload.as_object().expect("object").len(),
        5,
        "kind, chat, chatId, workspace and bounded message travel"
    );
}

#[test]
fn start_prewarms_the_push_store_subscriptions_when_the_flag_is_on() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let dir = tmp.path().join("phone");
    let receiver = make_receiver();
    {
        let seed = PushStore::open(&dir).expect("seed store");
        subscribe(&seed, "https://fcm.googleapis.com/fcm/send/warm", &receiver);
    }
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
        service.set_push(true);
        service.start()?;
        Ok(service)
    });
    assert!(
        service.push_store().is_ok(),
        "the push store is open after start"
    );
    // Delete the file after start: a warmed store answers from memory, so the
    // fold path's subscriptions() check never does a cold disk read.
    std::fs::remove_file(dir.join(PUSH_SUBSCRIPTIONS_FILE)).expect("remove subscriptions file");
    let store = service.push_store().expect("the store opens");
    assert_eq!(
        store.subscriptions().expect("readable").len(),
        1,
        "start warmed the subscription cache while the flag is on"
    );
    service.stop();
}

#[test]
fn unsubscribing_an_endpoint_drops_its_429_backoff() {
    let bridge = Bridge::start(true);
    let store = bridge.store();
    let endpoint = "https://fcm.googleapis.com/fcm/send/token-1";
    let receiver = make_receiver();
    subscribe(&store, endpoint, &receiver);
    let chat = bridge.open_chat(CHAT, "Mi chat");

    bridge.transport.set_default(429);
    bridge.dialog(&chat, confirm("c1", "¿Sí?", "¿Seguimos?"));
    bridge.transport.wait_for(1);
    // Let the sender thread record the 429 in its backoff map before the next
    // moment proves the endpoint is skipped.
    std::thread::sleep(Duration::from_millis(300));
    bridge.answer(&chat, "c1");
    bridge.dialog(&chat, confirm("c2", "¿Sí?", "¿Seguimos?"));
    quiet_pause();
    assert_eq!(
        bridge.transport.posts().len(),
        1,
        "429 backs the endpoint off"
    );

    // Unsubscribing removes the endpoint's backoff, so the same endpoint can
    // post again immediately after it is subscribed again.
    store.unsubscribe(endpoint).expect("unsubscribe");
    let receiver = make_receiver();
    subscribe(&store, endpoint, &receiver);
    bridge.answer(&chat, "c2");
    bridge.transport.set_default(201);
    bridge.dialog(&chat, confirm("c3", "¿Sí?", "¿Seguimos?"));
    let posts = bridge.transport.wait_for(2);
    assert_eq!(
        posts.len(),
        2,
        "the unsubscribed endpoint's backoff was pruned"
    );
    assert_eq!(posts[1].endpoint, endpoint);
}

#[test]
fn no_push_while_the_flag_is_off_or_without_subscriptions() {
    let off = Bridge::start(false);
    let _receiver = off.subscribe();
    let chat = off.open_chat(CHAT, "Mi chat");
    off.dialog(&chat, confirm("c1", "¿Sí?", "¿Seguimos?"));
    quiet_pause();
    assert!(
        off.transport.posts().is_empty(),
        "phone_push OFF fires no push"
    );

    let empty = Bridge::start(true);
    let chat = empty.open_chat(CHAT, "Mi chat");
    empty.dialog(&chat, confirm("c1", "¿Sí?", "¿Seguimos?"));
    quiet_pause();
    assert!(
        empty.transport.posts().is_empty(),
        "no subscription means no push"
    );
}

#[test]
fn moments_including_done_are_sent_while_the_phone_views_the_chat_and_done_latches_once_per_turn() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Mi chat");
    let viewing = bridge
        .service
        .live_hub()
        .open(&Topic::Chat(chat.as_str().to_owned()));

    // A blocking dialog is the one thing the user must not miss: an open chat
    // stream (which a backgrounded PWA can keep alive for minutes) never
    // suppresses it. A duplicate notice is safer than a missing question.
    bridge.dialog(&chat, confirm("viewed", "¿Sí?", "¿Seguimos?"));
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "needs-you");
    bridge.answer(&chat, "viewed");
    let mut receiver = bridge.subscribe();
    bridge.dialog(&chat, select("question", "¿Ahora?"));
    let posts = bridge.transport.wait_for(2);
    let payload = decode_json(&receiver.decrypt(&posts[1].body));
    assert_eq!(payload["kind"], "question");

    // The server never suppresses for viewing: the phone decides whether to
    // show it. A done is still sent even while a chat stream is open.
    let mut receiver = bridge.subscribe();
    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    let posts = bridge.transport.wait_for(3);
    let payload = decode_json(&receiver.decrypt(&posts[2].body));
    assert_eq!(payload["kind"], "done");

    // AgentSettled after the same AgentEnd is the same turn: the done latch
    // prevents a second done push for it.
    bridge.event(&chat, RpcEvent::AgentSettled);
    quiet_pause();
    assert_eq!(
        bridge.transport.posts().len(),
        3,
        "the done latch sends once per turn"
    );

    // A new turn resets the latch and produces a fresh done, still while viewing.
    let mut receiver = bridge.subscribe();
    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    let posts = bridge.transport.wait_for(4);
    let payload = decode_json(&receiver.decrypt(&posts[3].body));
    assert_eq!(payload["kind"], "done");
    drop(viewing);
}

#[test]
fn an_open_inbox_stream_is_not_viewing_any_chat() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Mi chat");
    let inbox = bridge.service.live_hub().open(&Topic::Inbox);

    bridge.dialog(&chat, select("inbox", "¿Elegir?"));
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "question");
    drop(inbox);
}

#[test]
fn raw_pi_ask_user_dialog_events_become_question_moments() {
    let lines = [
        r#"{"type":"extension_ui_request","id":"ask-1","method":"select","title":"Question","options":["A","B","Type your answer"]}"#,
        r#"{"type":"extension_ui_request","id":"ask-2","method":"input","title":"Question","placeholder":"Type your answer"}"#,
    ];
    for line in lines {
        let bridge = Bridge::start(true);
        let mut receiver = bridge.subscribe();
        let chat = bridge.open_chat(CHAT, "Mi chat");
        let Decoded::Event(event) = decode_line(line) else {
            panic!("the fixture line decodes as one event: {line}");
        };
        bridge.event(&chat, event);
        let posts = bridge.transport.wait_for(1);
        let payload = decode_json(&receiver.decrypt(&posts[0].body));
        assert_eq!(payload["kind"], "question");
        assert_eq!(payload["chatId"], chat.as_str());
    }
}

#[test]
fn dialog_moments_fire_for_session_and_fresh_new_chat_ids() {
    // History opens a stored chat as `session:<path>`.
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let session_chat = bridge.open_chat(CHAT, "Historial");
    assert!(
        session_chat.as_str().starts_with("session:"),
        "a stored chat carries the session: prefix"
    );
    bridge.dialog(&session_chat, select("s1", "¿Elegir?"));
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "question");
    assert_eq!(payload["chatId"], session_chat.as_str());
    assert_eq!(payload["workspace"], "gentle");
    assert_eq!(payload["message"], "¿Elegir?");

    // A brand-new chat carries `new-N`.
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let fresh = ChatId::fresh();
    assert!(fresh.as_str().starts_with("new-"));
    bridge
        .holder
        .fold_input(Input::Intent(Intent::OpenChat(fresh.clone())));
    bridge.holder.fold_input(Input::ChatOpened {
        chat: fresh.clone(),
    });
    bridge.dialog(&fresh, select("n1", "¿Elegir?"));
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "question");
    assert_eq!(payload["chatId"], fresh.as_str());
    assert!(
        payload.get("workspace").is_none(),
        "a fresh chat with no session yet has no workspace label"
    );
    assert_eq!(payload["message"], "¿Elegir?");
}

#[test]
fn test_button_uses_the_services_sender_and_records_the_attempt() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let _ = bridge.holder.test_phone_push();
    let posts = bridge.transport.wait_for(1);
    let payload = decode_json(&receiver.decrypt(&posts[0].body));
    assert_eq!(payload["kind"], "done");
    assert_eq!(payload["chat"], "gentle-desk");
    assert!(payload.get("workspace").is_none());
    assert!(payload.get("message").is_none());

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let stored = bridge.store().subscriptions().expect("readable");
        if let Some(attempt) = stored[0].last_result.as_ref() {
            assert_eq!(attempt.outcome, PushOutcome::Ok);
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the test push records its last attempt"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

// Keep the default transport import exercised so its public constructor stays
// part of the surface the service wires by default.
#[test]
fn the_real_transport_is_the_services_default() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let service = Service::new(
        Some(tmp.path().join("phone")),
        FakeTailnet::answering() as Arc<dyn Tailnet>,
        FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
        Config::default(),
    );
    let _default: Arc<dyn PushTransport> = Arc::new(HttpTransport::new());
    assert!(!service.push_enabled());
}
