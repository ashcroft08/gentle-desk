//! The push sender (web-push S2, S3, T4): encrypt per subscription, sign a
//! fresh VAPID header, POST the one record through the existing reqwest stack,
//! and apply the response rules without ever logging the endpoint or payload.
//!
//! Response rules:
//!
//! - `201` is the only success: `last_push_at` is recorded then, and only then;
//! - `404` / `410` mean the subscription is gone: it is removed permanently
//!   through the store's own `unsubscribe`;
//! - `429` backs that endpoint off for [`RATE_LIMIT_BACKOFF`]; there is no
//!   retry loop, and `last_push_at` is not recorded;
//! - every other 4xx/5xx is a silent refusal: the subscription stays, nothing
//!   is recorded and no log line names the endpoint, the payload or the status.
//!
//! The real transport pins redirects to `none`: the SSRF endpoint allowlist
//! already admits only known push-service https origins, and a redirect could
//! otherwise turn that POST into a request to any host. It also bounds the
//! request with [`PUSH_TIMEOUT`] and never reads the response body.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_runtime::clock::now_ms;
use serde::Serialize;

use super::encrypt::encrypt_aes128gcm;
use super::moments::Moment;
use super::{PushError, PushStore};

/// How long a push service should keep an undelivered notification (12 h).
pub const PUSH_TTL_SECS: u32 = 43_200;

/// The RFC 8188 content coding and the generic binary body type.
pub const PUSH_CONTENT_TYPE: &str = "application/octet-stream";
pub const PUSH_CONTENT_ENCODING: &str = "aes128gcm";

/// How much of a chat title may enter the small push payload. The title is
/// bounded by characters (never bytes, so UTF-8 is never cut in mid-scalar).
pub const MAX_PUSH_TITLE_CHARS: usize = 120;

/// How long one endpoint is skipped after a `429`.
pub const RATE_LIMIT_BACKOFF: Duration = Duration::from_secs(60);

/// How long one real POST may take, connection included.
const PUSH_TIMEOUT: Duration = Duration::from_secs(10);

/// One prepared push POST, as the transport seam sees it.
///
/// No `Debug` derive on purpose: `authorization` is a signed VAPID assertion
/// and `body` is the encrypted record; neither belongs in an accidental log
/// line. The real transport never logs the request either.
#[derive(Clone, PartialEq, Eq)]
pub struct PushPost {
    pub endpoint: String,
    pub content_type: &'static str,
    pub content_encoding: &'static str,
    pub ttl: u32,
    pub authorization: String,
    pub body: Vec<u8>,
}

/// The one network seam of the sender. The shipped implementation is
/// [`HttpTransport`]; tests name a fake that records posts and answers status
/// codes without touching a socket. Errors are ignored by the sender (a failed
/// request is a silent refusal, never a retry loop).
pub trait PushTransport: Send + Sync {
    fn post(&self, post: &PushPost) -> Result<u16, String>;
}

/// The real transport: the existing reqwest blocking stack, rustls + ring,
/// bounded timeout, no redirects, response body never read.
pub struct HttpTransport;

impl HttpTransport {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HttpTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl PushTransport for HttpTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        crate::release::install_tls_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(PUSH_TIMEOUT)
            // Security: never follow a redirect; the endpoint allowlist is
            // enforced before the request and a redirect could bypass it.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_error| "push transport unavailable".to_owned())?;
        let response = client
            .post(&post.endpoint)
            .header(reqwest::header::CONTENT_TYPE, post.content_type)
            .header(reqwest::header::CONTENT_ENCODING, post.content_encoding)
            .header("TTL", post.ttl.to_string())
            .header(reqwest::header::AUTHORIZATION, &post.authorization)
            .body(post.body.clone())
            .send()
            .map_err(|_error| "push request failed".to_owned())?;
        // The status alone decides; the body is never read or echoed.
        Ok(response.status().as_u16())
    }
}

#[derive(Serialize)]
struct PushPayload<'a> {
    kind: &'a str,
    chat: &'a str,
    #[serde(rename = "chatId")]
    chat_id: &'a str,
}

/// One sender over a transport with its own per-endpoint `429` backoff map.
/// Not `Debug`: it holds no endpoint in any printable field by accident.
pub struct PushSender {
    transport: Arc<dyn PushTransport>,
    backoff: Mutex<HashMap<String, Instant>>,
}

impl PushSender {
    pub fn new(transport: Arc<dyn PushTransport>) -> Self {
        Self {
            transport,
            backoff: Mutex::new(HashMap::new()),
        }
    }

    /// Encrypt and POST one moment to every stored subscription. One
    /// subscription's failure never stops the others; storage failures are
    /// returned as a generic [`PushError`] with no key or payload material.
    pub fn send_moment(&self, store: &PushStore, moment: &Moment) -> Result<(), PushError> {
        let subscriptions = store.subscriptions()?;
        if subscriptions.is_empty() {
            return Ok(());
        }
        let payload = payload_json(moment).ok_or(PushError::Invalid)?;
        let now = now_ms();
        let now_secs = now / 1000;
        for subscription in subscriptions {
            if self.is_backed_off(&subscription.endpoint) {
                continue;
            }
            let record = match encrypt_aes128gcm(&subscription, &payload) {
                Ok(record) => record,
                Err(_) => continue,
            };
            let authorization = match store.vapid_authorization(&subscription.endpoint, now_secs) {
                Ok(authorization) => authorization,
                Err(_) => continue,
            };
            let post = PushPost {
                endpoint: subscription.endpoint.clone(),
                content_type: PUSH_CONTENT_TYPE,
                content_encoding: PUSH_CONTENT_ENCODING,
                ttl: PUSH_TTL_SECS,
                authorization,
                body: record,
            };
            let status = match self.transport.post(&post) {
                Ok(status) => status,
                // A transport error is a silent refusal: no log, no retry loop.
                Err(_) => continue,
            };
            match status {
                201 => {
                    // Record delivery only on the one success status.
                    let _ = store.record_delivery(&subscription.endpoint, now);
                }
                404 | 410 => {
                    // Gone permanently: remove the subscription through the
                    // store's own unsubscribe (memory + atomic disk write).
                    let _ = store.unsubscribe(&subscription.endpoint);
                }
                429 => {
                    if let Ok(mut backoff) = self.backoff.lock() {
                        backoff.insert(
                            subscription.endpoint.clone(),
                            Instant::now() + RATE_LIMIT_BACKOFF,
                        );
                    }
                }
                // Every other 4xx/5xx: silent refusal, keep subscription, no
                // last_push_at, no retry, no log line.
                _ => {}
            }
        }
        Ok(())
    }

    /// Drop the 429 backoff of an endpoint that left the store (web-push T4,
    /// F-3), so a later subscription of the same endpoint starts unblocked.
    pub fn forget(&self, endpoint: &str) {
        if let Ok(mut backoff) = self.backoff.lock() {
            backoff.remove(endpoint);
        }
    }

    fn is_backed_off(&self, endpoint: &str) -> bool {
        let Ok(mut backoff) = self.backoff.lock() else {
            return false;
        };
        let now = Instant::now();
        if let Some(until) = backoff.get(endpoint).copied() {
            if until > now {
                return true;
            }
            backoff.remove(endpoint);
        }
        false
    }
}

/// The payload is deliberately only three fields: kind, chat title and chat
/// id. No dialog text, message text, model output or folder path enters it.
fn payload_json(moment: &Moment) -> Option<Vec<u8>> {
    let title: String = moment.title.chars().take(MAX_PUSH_TITLE_CHARS).collect();
    serde_json::to_vec(&PushPayload {
        kind: moment.kind.as_str(),
        chat: &title,
        chat_id: &moment.chat_id,
    })
    .ok()
}
