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
//!   is recorded as delivered and no log line names the endpoint, the payload
//!   or the status;
//! - every attempt records its closed outcome (status or network kind, never
//!   the endpoint, payload or response body) as the subscription's last result;
//! - needs-you and question pushes carry `Urgency: high` so Android Doze does
//!   not defer them; a finished reply uses `normal`.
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
use super::subscriptions::PushOutcome;
use super::{MomentKind, NetworkErrorKind, PushError, PushStore};

/// How long a push service should keep an undelivered notification (12 h).
pub const PUSH_TTL_SECS: u32 = 43_200;

/// The RFC 8188 content coding and the generic binary body type.
pub const PUSH_CONTENT_TYPE: &str = "application/octet-stream";
pub const PUSH_CONTENT_ENCODING: &str = "aes128gcm";

/// RFC 8030 `Urgency` values this sender uses. Dialog moments are `high` so
/// Android Doze does not hold them back; a finished reply keeps the default.
pub const PUSH_URGENCY_HIGH: &str = "high";
pub const PUSH_URGENCY_NORMAL: &str = "normal";

/// How much of a chat title may enter the small push payload. The title is
/// bounded by characters (never bytes, so UTF-8 is never cut in mid-scalar).
pub const MAX_PUSH_TITLE_CHARS: usize = 120;

/// How much of a workspace label may enter the payload (phone-redesign T5).
pub const MAX_PUSH_WORKSPACE_CHARS: usize = 80;

/// How much of the pending dialog's line may enter the payload (T5). The body
/// is workspace + message, so the message stays one short line.
pub const MAX_PUSH_MESSAGE_CHARS: usize = 200;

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
    pub urgency: &'static str,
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
            .map_err(|_error| NetworkErrorKind::Other.as_str().to_owned())?;
        let response = client
            .post(&post.endpoint)
            .header(reqwest::header::CONTENT_TYPE, post.content_type)
            .header(reqwest::header::CONTENT_ENCODING, post.content_encoding)
            .header("TTL", post.ttl.to_string())
            .header("Urgency", post.urgency)
            .header(reqwest::header::AUTHORIZATION, &post.authorization)
            .body(post.body.clone())
            .send()
            .map_err(|error| network_error_token(&error))?;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    workspace: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'a str>,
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
            let urgency = match moment.kind {
                MomentKind::NeedsYou | MomentKind::Question => PUSH_URGENCY_HIGH,
                MomentKind::Done => PUSH_URGENCY_NORMAL,
            };
            let post = PushPost {
                endpoint: subscription.endpoint.clone(),
                content_type: PUSH_CONTENT_TYPE,
                content_encoding: PUSH_CONTENT_ENCODING,
                ttl: PUSH_TTL_SECS,
                urgency,
                authorization,
                body: record,
            };
            let outcome = match self.transport.post(&post) {
                Ok(201) => PushOutcome::Ok,
                Ok(404) => PushOutcome::Gone { status: 404 },
                Ok(410) => PushOutcome::Gone { status: 410 },
                Ok(429) => PushOutcome::Throttled,
                Ok(status) => PushOutcome::Refused { status },
                Err(error) => PushOutcome::Network {
                    kind: NetworkErrorKind::from_transport_error(&error),
                },
            };
            // Record the closed outcome of this attempt; the transport's own
            // error text never reaches the store.
            let _ = store.record_result(&subscription.endpoint, now, outcome);
            match outcome {
                PushOutcome::Ok => {}
                PushOutcome::Gone { .. } => {
                    // Gone permanently: remove the subscription through the
                    // store's own unsubscribe (memory + atomic disk write).
                    let _ = store.unsubscribe(&subscription.endpoint);
                }
                PushOutcome::Throttled => {
                    if let Ok(mut backoff) = self.backoff.lock() {
                        backoff.insert(
                            subscription.endpoint.clone(),
                            Instant::now() + RATE_LIMIT_BACKOFF,
                        );
                    }
                }
                // Every other refusal or network error: silent, keep the
                // subscription, no retry loop and no log line.
                PushOutcome::Refused { .. } | PushOutcome::Network { .. } => {}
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

/// Map a reqwest failure to the closed network kind vocabulary without ever
/// reading or storing its message text.
fn network_error_token(error: &reqwest::Error) -> String {
    let kind = if error.is_timeout() {
        NetworkErrorKind::Timeout
    } else if error.is_connect() {
        NetworkErrorKind::Connect
    } else {
        NetworkErrorKind::Other
    };
    kind.as_str().to_owned()
}

/// The payload carries the kind, chat title and chat id, plus the optional
/// workspace label and bounded pending-dialog line the phone's notification
/// content draws (phone-redesign T5). No folder path, transcript or model
/// output enters it.
fn payload_json(moment: &Moment) -> Option<Vec<u8>> {
    let title: String = moment.title.chars().take(MAX_PUSH_TITLE_CHARS).collect();
    let workspace = moment
        .workspace
        .as_deref()
        .and_then(|value| bounded_text(value, MAX_PUSH_WORKSPACE_CHARS));
    let message = moment
        .message
        .as_deref()
        .and_then(|value| bounded_text(value, MAX_PUSH_MESSAGE_CHARS));
    serde_json::to_vec(&PushPayload {
        kind: moment.kind.as_str(),
        chat: &title,
        chat_id: &moment.chat_id,
        workspace: workspace.as_deref(),
        message: message.as_deref(),
    })
    .ok()
}

/// A trimmed, bounded optional text field: empty text is omitted, and cutting
/// is by characters so UTF-8 is never split mid-scalar.
fn bounded_text(value: &str, max_chars: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.chars().take(max_chars).collect())
    }
}
