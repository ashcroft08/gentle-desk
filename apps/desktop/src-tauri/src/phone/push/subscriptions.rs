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

/// Record a successful delivery (`201`) on one stored subscription. A gone
/// endpoint is a no-op; nothing is created, and the same atomic writer the
/// rest of the store uses persists the change.
pub(super) fn record_delivery(
    store: &PushStore,
    endpoint: &str,
    when_ms: u64,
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
    if slot.last_push_at == Some(when_ms) {
        return Ok(());
    }
    slot.last_push_at = Some(when_ms);
    persist_subscriptions(&store.subscriptions_path, &next).map_err(PushError::Storage)?;
    state.subscriptions = Some(next);
    Ok(())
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
        loaded.push(entry);
    }
    loaded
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
