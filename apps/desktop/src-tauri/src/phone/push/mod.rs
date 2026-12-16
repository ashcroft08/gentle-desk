//! Web Push's own VAPID key pair and subscription store (web-push S3, T3).
//!
//! Everything here lives beside the phone's secret prefix in
//! `<roaming app data>/gentle-desk/phone`, written atomically and owner-only by
//! [`super::prefix::write_atomic`]. Two files, both new persisted formats:
//!
//! - `vapid-key`: the app's own P-256 ECDSA signing key, stored as raw PKCS#8
//!   DER. It is generated once from the OS CSPRNG through `ring`, never shared
//!   with another installation and never hard-coded (S3). Only its 65-byte
//!   uncompressed public point leaves this module, base64url without padding;
//!   the private document is never logged, printed or serialized into any
//!   answer or view (there is no `Debug` derive on the store or key material).
//! - `push-subscriptions.json`: at most [`MAX_SUBSCRIPTIONS`] subscriptions,
//!   each carrying only the browser's `endpoint`, `keys.p256dh`, `keys.auth`,
//!   a short label from a fixed vocabulary, `created_at` and `last_push_at`
//!   (null until the sender of T4 records a delivery).
//!
//! Every value that could become a network target or a cryptographic input is
//! validated BOTH when it arrives and when it is read back from disk. That is
//! deliberate defense in depth: the endpoint allowlist is the SSRF guard for
//! the future sender (T4) and must not depend on how the file was produced.
//!
//! - `endpoint` must be an `https` URL, without userinfo, a non-443 port or a
//!   fragment, whose host is one of the known push services: exact
//!   `fcm.googleapis.com`, `updates.push.services.mozilla.com`,
//!   `web.push.apple.com`, or a dot-bounded subdomain of
//!   `push.services.mozilla.com` / `notify.windows.com`. It is parsed with the
//!   same `url` crate `reqwest` uses, so validation and the eventual POST parse
//!   one URL grammar; nothing can name an arbitrary host.
//! - `p256dh` must decode (base64url, padded or not) to a 65-byte uncompressed
//!   P-256 point starting `0x04`, and `ring`'s ECDH with a fresh ephemeral key
//!   must accept it as a valid curve point (length and prefix alone are not a
//!   point check).
//! - `auth` must decode to exactly 16 bytes, the RFC 8291 authentication
//!   secret.
//! - The device label is derived from the request's `User-Agent` through a
//!   closed vocabulary (e.g. `Android · Chrome`); the raw header is never
//!   stored, echoed or logged.
//! - Same endpoint = replace, never duplicate; past the cap the oldest entry
//!   (smallest `created_at`, earliest position on ties) is evicted.
//! - A damaged or missing signing key is regenerated as a fresh key and every
//!   subscription is dropped with it, because a subscription created for the
//!   previous VAPID public key cannot receive pushes signed by the new one.

mod encrypt;
mod keys;
mod moments;
mod send;
mod subscriptions;
mod vapid;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;

pub use encrypt::{encrypt_aes128gcm, AES128GCM_RECORD_SIZE};
use keys::KeyMaterial;
pub(crate) use moments::{
    dialog_kind, dialog_kinds, dialog_message, event_signal, EventMoment, FoldMoments,
};
pub use moments::{Moment, MomentKind};
pub use send::{
    HttpTransport, PushPost, PushSender, PushTransport, MAX_PUSH_MESSAGE_CHARS,
    MAX_PUSH_TITLE_CHARS, MAX_PUSH_WORKSPACE_CHARS, PUSH_CONTENT_ENCODING, PUSH_CONTENT_TYPE,
    PUSH_TTL_SECS, PUSH_URGENCY_HIGH, PUSH_URGENCY_NORMAL, RATE_LIMIT_BACKOFF,
};
pub use subscriptions::{
    device_label, NetworkErrorKind, PushAttempt, PushOutcome, Subscription, SubscriptionKeys,
};
pub use vapid::{VAPID_EXPIRY_SECS, VAPID_SUBJECT};

/// The file the VAPID PKCS#8 key pair is kept in, inside the phone folder.
pub const VAPID_KEY_FILE: &str = "vapid-key";

/// The file the bounded subscription list is kept in, inside the phone folder.
pub const PUSH_SUBSCRIPTIONS_FILE: &str = "push-subscriptions.json";

/// The version of the subscription file's document shape.
pub const PUSH_STORE_VERSION: u32 = 1;

/// How many devices one computer remembers: the oldest is evicted past this.
pub const MAX_SUBSCRIPTIONS: usize = 8;

/// How long one push endpoint URL may be, in bytes.
pub const MAX_ENDPOINT_BYTES: usize = 2048;

/// How many push writes (subscribe/unsubscribe) the server may spend in a
/// burst before [`PUSH_WRITE_REFILL`] catches up (web-push S3, T3). This is a
/// bucket of its own, separate from the four app actions' burst.
pub const PUSH_WRITE_BURST: u32 = 8;

/// How long one spent push write takes to come back: about one a second.
pub const PUSH_WRITE_REFILL: Duration = Duration::from_secs(1);

/// How long one encoded key string may be before decoding. A P-256 point is 87
/// base64url characters and a 16-byte auth secret 22; this leaves room for
/// padding and nothing more to allocate.
const MAX_KEY_CHARS: usize = 256;

/// The uncompressed P-256 point length and its first byte.
const P256_POINT_BYTES: usize = 65;
const P256_UNCOMPRESSED: u8 = 0x04;

/// The RFC 8291 authentication secret's length.
const AUTH_BYTES: usize = 16;

/// How one subscription's device label is joined: two fixed-vocabulary words.
const LABEL_SEPARATOR: &str = " · ";

/// The closed operating-system vocabulary of a device label.
const KNOWN_OS: [&str; 7] = [
    "Android", "iOS", "Windows", "macOS", "ChromeOS", "Linux", "Other",
];

/// The closed browser vocabulary of a device label.
const KNOWN_BROWSERS: [&str; 5] = ["Chrome", "Firefox", "Safari", "Edge", "Other"];

/// Why a subscription operation did not happen.
///
/// `Invalid` is a refused input and never touches the store; `Storage` is the
/// computer failing to read or write its own file, and carries a generic reason
/// that never contains key material or the request body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushError {
    /// The endpoint, keys or label shape is not one this store accepts.
    Invalid,
    /// The file could not be read, generated or written.
    Storage(String),
}

/// Callback invoked with each endpoint that leaves the store (unsubscribe or
/// key rotation), so the sender can drop its 429 backoff (F-3).
type RemovedHook = Arc<dyn Fn(&str) + Send + Sync>;

/// What is loaded lazily for one store. Nothing is read or written until a push
/// route runs while the flag is ON, so an OFF switch leaves no push file behind.
#[derive(Default)]
struct State {
    key: Option<KeyMaterial>,
    subscriptions: Option<Vec<Subscription>>,
}

/// The VAPID key pair and subscription list of one phone folder.
///
/// Not `Debug`: the signing key must never reach a log line by accident.
pub struct PushStore {
    key_path: PathBuf,
    subscriptions_path: PathBuf,
    state: Mutex<State>,
    /// Callbacks run when an endpoint leaves the store (unsubscribe or key
    /// rotation), so the sender can drop its per-endpoint 429 backoff (F-3).
    removed: Mutex<Vec<RemovedHook>>,
}

impl PushStore {
    /// Open the push store of `dir` without creating any push file yet.
    pub fn open(dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("the phone folder could not be created: {error}"))?;
        Ok(Self {
            key_path: dir.join(VAPID_KEY_FILE),
            subscriptions_path: dir.join(PUSH_SUBSCRIPTIONS_FILE),
            state: Mutex::new(State::default()),
            removed: Mutex::new(Vec::new()),
        })
    }

    /// Register a callback for endpoints removed from the store. It runs after
    /// the subscription change is persisted and without the state lock held.
    pub fn on_removed(&self, hook: RemovedHook) {
        lock(&self.removed).push(hook);
    }

    /// Report endpoints that just left the store (subscriber hook, F-3).
    pub(super) fn notify_removed(&self, endpoints: &[String]) {
        if endpoints.is_empty() {
            return;
        }
        let hooks: Vec<_> = lock(&self.removed).clone();
        for hook in &hooks {
            for endpoint in endpoints {
                hook(endpoint);
            }
        }
    }

    /// The VAPID public key as the browser's `applicationServerKey`: the
    /// 65-byte uncompressed P-256 point, base64url without padding.
    pub fn public_key(&self) -> Result<String, String> {
        let mut state = lock(&self.state);
        keys::ensure_key(self, &mut state).map_err(|error| match error {
            PushError::Storage(reason) => reason,
            PushError::Invalid => "the push signing key is not usable".to_owned(),
        })?;
        let material = state.key.as_ref().expect("ensure_key installed the key");
        Ok(URL_SAFE_NO_PAD.encode(material.public_key))
    }

    /// A copy of the stored subscriptions, validated on the way in.
    pub fn subscriptions(&self) -> Result<Vec<Subscription>, PushError> {
        let mut state = lock(&self.state);
        subscriptions::ensure_subscriptions(self, &mut state);
        Ok(state
            .subscriptions
            .as_ref()
            .expect("ensure_subscriptions loaded the list")
            .clone())
    }

    /// Validate and store one subscription, replacing the same endpoint or
    /// evicting the oldest entry at the cap.
    ///
    /// The input is validated BEFORE anything is loaded or written, so a
    /// rejected request leaves the store's memory and disk unchanged.
    pub fn subscribe(
        &self,
        endpoint: &str,
        p256dh: &str,
        auth: &str,
        user_agent: Option<&str>,
    ) -> Result<Subscription, PushError> {
        subscriptions::subscribe(self, endpoint, p256dh, auth, user_agent)
    }

    /// Remove the subscription of `endpoint`, if present. Unsubscribing a gone
    /// endpoint is a no-op; an invalid endpoint is refused like any other.
    pub fn unsubscribe(&self, endpoint: &str) -> Result<(), PushError> {
        subscriptions::unsubscribe(self, endpoint)
    }

    /// Build the RFC 8292 `Authorization: vapid ...` header value for one
    /// endpoint, signing with the store's existing VAPID key. Read-only: it
    /// never generates, rotates or writes the key and never touches the
    /// subscriptions. A missing or damaged key is a generic refusal.
    pub fn vapid_authorization(&self, endpoint: &str, now_secs: u64) -> Result<String, PushError> {
        vapid::authorization(self, endpoint, now_secs)
    }

    /// Record the outcome of the last send attempt for one subscription. A
    /// gone endpoint is a no-op; only the sender calls this.
    pub fn record_result(
        &self,
        endpoint: &str,
        at_ms: u64,
        outcome: PushOutcome,
    ) -> Result<(), PushError> {
        subscriptions::record_result(self, endpoint, at_ms, outcome)
    }

    /// Record a successful (`201`) delivery on one stored subscription.
    pub fn record_delivery(&self, endpoint: &str, when_ms: u64) -> Result<(), PushError> {
        subscriptions::record_delivery(self, endpoint, when_ms)
    }

    /// Replace the VAPID key pair with a fresh one and drop every subscription.
    ///
    /// The empty subscription list is written before the new key, so a crash
    /// between the two leaves no subscription paired with the old key; no step
    /// ever exposes an old private key or a subscription without its key.
    pub fn rotate(&self) -> Result<(), PushError> {
        keys::rotate_key(self)
    }

    /// Whether either push file exists on disk. A secret rotation checks this so
    /// turning Web Push OFF (or never using it) leaves no push file behind.
    pub fn has_files(&self) -> bool {
        self.key_path.exists() || self.subscriptions_path.exists()
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// bridge from answering.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
