//! The bounded subscription store and its input validation (web-push S3, T3):
//! endpoint allowlist, browser-key checks, device labels, load/persist, dedupe
//! and cap.

use std::path::Path;

use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::rand::SystemRandom;
use serde::{Deserialize, Serialize};
use url::Url;

use gentle_runtime::clock::now_ms;

use super::super::prefix::write_atomic;
use super::{
    lock, PushError, PushStore, State, AUTH_BYTES, KNOWN_BROWSERS, KNOWN_OS, LABEL_SEPARATOR,
    MAX_ENDPOINT_BYTES, MAX_KEY_CHARS, MAX_SUBSCRIPTIONS, P256_POINT_BYTES, P256_UNCOMPRESSED,
    PUSH_STORE_VERSION,
};

/// One subscription's browser keys, exactly as the browser hands them over
/// (canonical base64url without padding in the store).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubscriptionKeys {
    pub p256dh: String,
    pub auth: String,
}

/// The closed set of network error kinds stored for a failed push attempt.
/// Only these tokens ever reach the subscription file: a transport's own error
/// text is never persisted, because it could carry the endpoint or payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkErrorKind {
    /// The request ran out of its timeout budget.
    Timeout,
    /// The connection could not be established (DNS, TCP or TLS).
    Connect,
    /// Any other transport failure, kept as the closed `other` kind.
    Other,
}

impl NetworkErrorKind {
    /// The stable token a transport uses to name a kind of failure.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Connect => "connect",
            Self::Other => "other",
        }
    }

    /// Read a transport failure into the closed vocabulary. Anything that is
    /// not one of the two known tokens is `Other`, so raw error text can never
    /// be stored or shown.
    pub fn from_transport_error(error: &str) -> Self {
        match error {
            "timeout" => Self::Timeout,
            "connect" => Self::Connect,
            _ => Self::Other,
        }
    }
}

/// The outcome of one send attempt, never carrying the endpoint, payload or
/// response body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum PushOutcome {
    /// The push service accepted the notification (`201`).
    Ok,
    /// The subscription is gone (`404` or `410`).
    Gone { status: u16 },
    /// The push service throttled this endpoint (`429`).
    Throttled,
    /// Any other HTTP status refused the attempt.
    Refused { status: u16 },
    /// The request failed before an HTTP response arrived.
    Network { kind: NetworkErrorKind },
}

/// One recorded send attempt: when it happened and what it answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PushAttempt {
    /// Epoch milliseconds of the attempt.
    pub at_ms: u64,
    /// The closed outcome of that attempt.
    pub outcome: PushOutcome,
}

/// One stored push subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subscription {
    /// The push service URL the sender will POST to (validated known host).
    pub endpoint: String,
    /// The browser's content-encryption keys (RFC 8291).
    pub keys: SubscriptionKeys,
    /// Fixed-vocabulary label derived from the User-Agent, e.g. `Android · Chrome`.
    pub label: String,
    /// When this entry was created or replaced, epoch milliseconds.
    pub created_at: u64,
    /// When a push last succeeded, `None` until T4 records one; serialized as null.
    #[serde(default)]
    pub last_push_at: Option<u64>,
    /// The outcome of the LAST send attempt for this subscription, `None`
    /// until the sender runs one. Only the closed outcome and its time travel.
    #[serde(default)]
    pub last_result: Option<PushAttempt>,
}

/// The whole persisted subscription document.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SubscriptionsFile {
    version: u32,
    subscriptions: Vec<Subscription>,
}

/// Validate and store one subscription, replacing the same endpoint or
/// evicting the oldest entry at the cap.
///
/// The input is validated BEFORE anything is loaded or written, so a
/// rejected request leaves the store's memory and disk unchanged.
pub(super) fn subscribe(
    store: &PushStore,
    endpoint: &str,
    p256dh: &str,
    auth: &str,
    user_agent: Option<&str>,
) -> Result<Subscription, PushError> {
    let endpoint = validate_endpoint(endpoint).ok_or(PushError::Invalid)?;
    let point = validate_p256dh(p256dh).ok_or(PushError::Invalid)?;
    let secret = validate_auth(auth).ok_or(PushError::Invalid)?;
    let entry = Subscription {
        endpoint,
        keys: SubscriptionKeys {
            p256dh: URL_SAFE_NO_PAD.encode(point),
            auth: URL_SAFE_NO_PAD.encode(secret),
        },
        label: device_label(user_agent),
        created_at: now_ms(),
        last_push_at: None,
        last_result: None,
    };

    let mut state = lock(&store.state);
    ensure_subscriptions(store, &mut state);
    let current = state
        .subscriptions
        .as_ref()
        .expect("ensure_subscriptions loaded the list");
    let mut next = current.clone();
    if let Some(slot) = next
        .iter_mut()
        .find(|stored| stored.endpoint == entry.endpoint)
    {
        *slot = entry.clone();
    } else {
        if next.len() >= MAX_SUBSCRIPTIONS {
            let mut victim = 0usize;
            for index in 1..next.len() {
                if next[index].created_at < next[victim].created_at {
                    victim = index;
                }
            }
            next.remove(victim);
        }
        next.push(entry.clone());
    }
    persist_subscriptions(&store.subscriptions_path, &next).map_err(PushError::Storage)?;
    state.subscriptions = Some(next);
    Ok(entry)
}

/// Remove the subscription of `endpoint`, if present. Unsubscribing a gone
/// endpoint is a no-op; an invalid endpoint is refused like any other.
pub(super) fn unsubscribe(store: &PushStore, endpoint: &str) -> Result<(), PushError> {
    let endpoint = validate_endpoint(endpoint).ok_or(PushError::Invalid)?;
    let mut state = lock(&store.state);
    ensure_subscriptions(store, &mut state);
    let current = state
        .subscriptions
        .as_ref()
        .expect("ensure_subscriptions loaded the list");
    let next: Vec<Subscription> = current
        .iter()
        .filter(|stored| stored.endpoint != endpoint)
        .cloned()
        .collect();
    if next.len() == current.len() {
        return Ok(());
    }
    persist_subscriptions(&store.subscriptions_path, &next).map_err(PushError::Storage)?;
    state.subscriptions = Some(next);
    drop(state);
    store.notify_removed(std::slice::from_ref(&endpoint));
    Ok(())
}

/// Record the outcome of the last send attempt for one stored subscription.
/// A gone endpoint is a no-op; nothing is created, and the same atomic writer
/// the rest of the store uses persists the change. `Ok` also records
/// `last_push_at`, and only `Ok` does.
pub(super) fn record_result(
    store: &PushStore,
    endpoint: &str,
    at_ms: u64,
    outcome: PushOutcome,
) -> Result<(), PushError> {
    let endpoint = validate_endpoint(endpoint).ok_or(PushError::Invalid)?;
    let mut state = lock(&store.state);
    ensure_subscriptions(store, &mut state);
    let current = state
        .subscriptions
        .as_ref()
        .expect("ensure_subscriptions loaded the list");
    let mut next = current.clone();
    let Some(slot) = next.iter_mut().find(|stored| stored.endpoint == endpoint) else {
        return Ok(());
    };
    let mut changed = false;
    if outcome == PushOutcome::Ok && slot.last_push_at != Some(at_ms) {
        slot.last_push_at = Some(at_ms);
        changed = true;
    }
    let attempt = PushAttempt { at_ms, outcome };
    if slot.last_result.as_ref() != Some(&attempt) {
        slot.last_result = Some(attempt);
        changed = true;
    }
    if !changed {
        return Ok(());
    }
    persist_subscriptions(&store.subscriptions_path, &next).map_err(PushError::Storage)?;
    state.subscriptions = Some(next);
    Ok(())
}

/// Record a successful delivery (`201`) on one stored subscription.
pub(super) fn record_delivery(
    store: &PushStore,
    endpoint: &str,
    when_ms: u64,
) -> Result<(), PushError> {
    record_result(store, endpoint, when_ms, PushOutcome::Ok)
}

/// Load the subscription file once; a missing or damaged file is an empty
/// list and an invalid entry is skipped, never trusted.
pub(super) fn ensure_subscriptions(store: &PushStore, state: &mut State) {
    if state.subscriptions.is_some() {
        return;
    }
    state.subscriptions = Some(load_subscriptions(&store.subscriptions_path));
}

/// The short device label for `user_agent`, from the closed vocabulary only.
///
/// The raw header is inspected and dropped: only one of the fixed names is
/// returned, so an arbitrary or hostile User-Agent can never reach the store or
/// any later view.
pub fn device_label(user_agent: Option<&str>) -> String {
    let ua = user_agent.unwrap_or_default().to_ascii_lowercase();
    // Order matters: Android and iPhone UAs also contain Linux/macOS tokens, and
    // Edge/Chrome/iOS-browser UAs also contain Safari.
    let os = if ua.contains("android") {
        "Android"
    } else if ua.contains("iphone") || ua.contains("ipad") || ua.contains("ipod") {
        "iOS"
    } else if ua.contains("windows") {
        "Windows"
    } else if ua.contains("macintosh") || ua.contains("mac os x") {
        "macOS"
    } else if ua.contains("cros") {
        "ChromeOS"
    } else if ua.contains("linux") {
        "Linux"
    } else {
        "Other"
    };
    let browser = if ua.contains("edg/") || ua.contains("edga/") || ua.contains("edgios/") {
        "Edge"
    } else if ua.contains("firefox/") || ua.contains("fxios/") {
        "Firefox"
    } else if ua.contains("chrome/") || ua.contains("crios/") {
        "Chrome"
    } else if ua.contains("safari/") {
        "Safari"
    } else {
        "Other"
    };
    format!("{os}{LABEL_SEPARATOR}{browser}")
}

/// Whether `endpoint` is a URL this app may ever POST push messages to.
///
/// The scheme is `https`, userinfo / a non-443 port / a fragment are refused,
/// and the host must be one of the known push services. This is the SSRF guard
/// for T4: no request can turn the desktop into a client for an arbitrary URL.
pub(super) fn validate_endpoint(raw: &str) -> Option<String> {
    if raw.is_empty()
        || raw.len() > MAX_ENDPOINT_BYTES
        || raw
            .chars()
            .any(|glyph| glyph.is_control() || glyph.is_whitespace())
    {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    if url.port().is_some_and(|port| port != 443) {
        return None;
    }
    if url.fragment().is_some() {
        return None;
    }
    let host = url.host_str()?;
    if !is_push_host(host) {
        return None;
    }
    Some(raw.to_owned())
}

/// Whether `host` is one of the known browser push services.
fn is_push_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    matches!(
        host.as_str(),
        "fcm.googleapis.com" | "updates.push.services.mozilla.com" | "web.push.apple.com"
    ) || is_subdomain(&host, "push.services.mozilla.com")
        || is_subdomain(&host, "notify.windows.com")
}

/// `host` is a strict subdomain of `domain`, with the dot boundary required so
/// `evilpush.services.mozilla.com` never matches.
fn is_subdomain(host: &str, domain: &str) -> bool {
    host.len() > domain.len() + 1
        && host.ends_with(domain)
        && host.as_bytes().get(host.len() - domain.len() - 1) == Some(&b'.')
}

/// Decode one base64url value with a bounded input. Padding is accepted on the
/// way in; the store always rewrites the canonical unpadded encoding.
pub(super) fn decode_base64url(value: &str) -> Option<Vec<u8>> {
    if value.is_empty() || value.len() > MAX_KEY_CHARS {
        return None;
    }
    if value.contains('=') {
        URL_SAFE.decode(value).ok()
    } else {
        URL_SAFE_NO_PAD.decode(value).ok()
    }
}

/// A valid `p256dh`: 65-byte uncompressed P-256 point starting `0x04`, and a
/// point `ring` accepts on the curve.
fn validate_p256dh(value: &str) -> Option<Vec<u8>> {
    let bytes = decode_base64url(value)?;
    if bytes.len() != P256_POINT_BYTES || bytes[0] != P256_UNCOMPRESSED {
        return None;
    }
    is_valid_p256_point(&bytes).then_some(bytes)
}

/// Whether `bytes` is a valid uncompressed P-256 point: a throwaway ECDH
/// agreement with a fresh ephemeral key rejects the identity, off-curve points
/// and malformed encodings without keeping anything.
fn is_valid_p256_point(bytes: &[u8]) -> bool {
    let Ok(private) = EphemeralPrivateKey::generate(&ECDH_P256, &SystemRandom::new()) else {
        return false;
    };
    let peer = UnparsedPublicKey::new(&ECDH_P256, bytes);
    agreement::agree_ephemeral(private, &peer, |_shared| ()).is_ok()
}

/// A valid `auth`: base64url that decodes to exactly [`AUTH_BYTES`].
fn validate_auth(value: &str) -> Option<Vec<u8>> {
    let bytes = decode_base64url(value)?;
    (bytes.len() == AUTH_BYTES).then_some(bytes)
}

/// Whether a stored label still belongs to the closed vocabulary; a value read
/// from a foreign or damaged file is replaced, never rendered.
fn known_label(label: &str) -> bool {
    let Some((os, browser)) = label.split_once(LABEL_SEPARATOR) else {
        return false;
    };
    KNOWN_OS.contains(&os) && KNOWN_BROWSERS.contains(&browser)
}

/// Read the subscriptions file, keeping only entries that still pass every
/// input validation and capping at [`MAX_SUBSCRIPTIONS`]. A malformed file is
/// an empty list: it can never widen the endpoint allowlist or crash a route.
fn load_subscriptions(path: &Path) -> Vec<Subscription> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(mut document) = serde_json::from_slice::<SubscriptionsFile>(&bytes) else {
        return Vec::new();
    };
    if document.version != PUSH_STORE_VERSION {
        return Vec::new();
    }
    let mut loaded = Vec::new();
    for mut entry in document.subscriptions.drain(..) {
        if loaded.len() >= MAX_SUBSCRIPTIONS {
            break;
        }
        let Some(endpoint) = validate_endpoint(&entry.endpoint) else {
            continue;
        };
        let Some(point) = validate_p256dh(&entry.keys.p256dh) else {
            continue;
        };
        let Some(secret) = validate_auth(&entry.keys.auth) else {
            continue;
        };
        entry.endpoint = endpoint;
        entry.keys.p256dh = URL_SAFE_NO_PAD.encode(point);
        entry.keys.auth = URL_SAFE_NO_PAD.encode(secret);
        if !known_label(&entry.label) {
            entry.label = device_label(None);
        }
        entry.last_result = entry.last_result.and_then(valid_attempt);
        loaded.push(entry);
    }
    loaded
}

/// Keep a stored attempt only when its closed outcome has a valid shape; a
/// damaged value is dropped without discarding the subscription itself.
fn valid_attempt(attempt: PushAttempt) -> Option<PushAttempt> {
    let outcome = match attempt.outcome {
        PushOutcome::Ok => PushOutcome::Ok,
        PushOutcome::Gone { status } if matches!(status, 404 | 410) => PushOutcome::Gone { status },
        PushOutcome::Throttled => PushOutcome::Throttled,
        PushOutcome::Refused { status } if (100..=599).contains(&status) => {
            PushOutcome::Refused { status }
        }
        PushOutcome::Network { kind } => PushOutcome::Network { kind },
        _ => return None,
    };
    Some(PushAttempt {
        at_ms: attempt.at_ms,
        outcome,
    })
}

/// Persist the whole subscription list atomically and owner-only.
pub(super) fn persist_subscriptions(
    path: &Path,
    subscriptions: &[Subscription],
) -> Result<(), String> {
    let document = SubscriptionsFile {
        version: PUSH_STORE_VERSION,
        subscriptions: subscriptions.to_vec(),
    };
    let bytes = serde_json::to_vec(&document)
        .map_err(|error| format!("the push subscriptions could not be written: {error}"))?;
    write_atomic(path, &bytes, "push subscriptions")
}
