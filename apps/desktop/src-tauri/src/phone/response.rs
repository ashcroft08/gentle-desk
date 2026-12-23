//! The one response shape this server writes (phone-access S3, S4): status,
//! media type, body — and none of the headers that would let another page read
//! it.
//!
//! Every answer states `Connection: close` because this server answers one request
//! per connection: a keep-alive stream is one more thing to bound, and nothing the
//! PWA does needs it. `Cache-Control: no-store` keeps a stale `ping` — and a stale
//! snapshot — out of any cache on the path, and `X-Content-Type-Options: nosniff`
//! is the one hardening header a byte-for-byte response can carry for free.
//!
//! Three more headers ride on EVERY answer, and they ride on all of them because
//! the checks they serve are not a page's: `X-Frame-Options: DENY` and a
//! `Content-Security-Policy` with `frame-ancestors 'none'` keep this page out of
//! any frame — another site must never draw the phone's Stop and answer buttons
//! and let a thumb press them (clickjacking) — and `Referrer-Policy: no-referrer`
//! keeps the secret prefix out of every `Referer` a page of this bridge could
//! send. The policies themselves are [`API_POLICY`] for an answer a browser never
//! draws, [`SHELL_POLICY`] for the phone's own built shell and
//! [`PLACEHOLDER_POLICY`] for the one page a build with no bundle answers.
//!
//! A static file of the phone's shell is the ONE answer that may be cached, and
//! only by its own rule (`assets::cache_of`): its bytes are the build's and its
//! name may be the hash of its content. `no-store` is the default here and what
//! every other answer keeps, with nothing of the API ever cacheable.
//!
//! One answer is a HEAD without an end: [`event_stream`](Response::event_stream)
//! is the reply to a stream route, and it states NO `Content-Length` because the
//! events are written for as long as the stream lives (S4). Everything else here
//! is written in one piece and states its own length — and every one of them, the
//! stream's head included, states the three hardening headers above.
//!
//! There is deliberately no `Access-Control-Allow-*` header anywhere: no page on
//! another origin may read an answer of this bridge, and the same-site rule that
//! gates changes is the other half of that (S3).

use std::borrow::Cow;

use super::refusal::Refusal;

/// The policy of an answer a browser never draws: the API's JSON, an event
/// stream, a refusal's one line. Nothing of it may load anything at all, and none
/// of it may be framed.
pub const API_POLICY: &str =
    "default-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The policy of the phone's own shell (S5): the built PWA, and nothing more than
/// the build needs.
///
/// Every directive below is satisfied by the real build and was verified against
/// it (`apps/desktop/phone/dist`): its `index.html` carries one external module
/// script and one external stylesheet and no inline `<script>`/`<style>`, the
/// bundle calls no `eval` and builds no `Function`, there is no `new Worker`
/// beyond the service worker itself, the stylesheet has no `@import` and no
/// `url(…)` at all (no font, no image, no `data:`), and the only style a screen
/// writes is a CSS property (`.style.height`), which a policy does not govern. So
/// `style-src` needs no `'unsafe-inline'` and nothing but this origin is named:
/// `default-src 'none'` closes everything the build does not ask for.
/// `img-src` admits `blob:` because the attachment strip paints its downscaled
/// preview from an object URL (`URL.createObjectURL`); no other directive allows a
/// blob, so a blob worker or a blob connection stays closed.
/// `tests/phone_static.rs` guards that: a build that adds any of it fails there
/// rather than at the phone.
pub const SHELL_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
     img-src 'self' blob:; connect-src 'self'; manifest-src 'self'; worker-src 'self'; \
     base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The policy of the placeholder page a build with no bundle answers
/// (`assets::PLACEHOLDER`).
///
/// It is a page of plain text with ONE inline `<style>` block and no script, so it
/// is the one answer of this server whose policy allows an inline style — and it
/// names no script at all, because that page has none.
pub const PLACEHOLDER_POLICY: &str =
    "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// One whole HTTP/1.1 answer, ready to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    status: u16,
    content_type: Cow<'static, str>,
    body: Vec<u8>,
    send_body: bool,
    /// The `Cache-Control` this answer states. `no-store` unless a static file of
    /// the phone's shell says otherwise (`assets::cache_of`).
    cache: &'static str,
    /// The `Content-Security-Policy` this answer states.
    policy: &'static str,
    /// An event stream: the body is not one piece, so the head states no length
    /// and the answer is written in parts (S4).
    stream: bool,
}

impl Response {
    /// An answer with a body.
    pub fn new(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            status,
            content_type: Cow::Borrowed(content_type),
            body,
            send_body: true,
            cache: "no-store",
            policy: API_POLICY,
            stream: false,
        }
    }

    /// One answer relayed from an agent machine (ADR 0006, T3): its status,
    /// its own media type and its bounded body, with the same hardening headers
    /// and CSP as every other API answer. `204` and `304` are relayed with no
    /// body at all.
    pub fn upstream(status: u16, content_type: String, body: Vec<u8>) -> Self {
        let bodyless = matches!(status, 204 | 304);
        Self {
            status,
            content_type: Cow::Owned(content_type),
            body: if bodyless { Vec::new() } else { body },
            send_body: !bodyless,
            cache: "no-store",
            policy: API_POLICY,
            stream: false,
        }
    }

    /// The same answer with another `Cache-Control`, for the static files of the
    /// phone's shell and for nothing else: everything the API answers is
    /// `no-store` for the reason the module's own docs give.
    pub fn cache_control(mut self, cache: &'static str) -> Self {
        self.cache = cache;
        self
    }

    /// The same answer with another `Content-Security-Policy`: the phone's own
    /// shell states the policy its build satisfies, and nothing else does.
    pub fn content_policy(mut self, policy: &'static str) -> Self {
        self.policy = policy;
        self
    }

    /// The one route of the ping: `GET /<prefix>/api/ping` is alive.
    pub fn ping() -> Self {
        Self::new(200, "application/json", br#"{"ok":true}"#.to_vec())
    }

    /// One whole JSON body (phone-sessions S1, S2): the saved-session list and
    /// the transcript of one of them. The body is built by the projection, so
    /// what it says is all the phone receives.
    pub fn json(body: String) -> Self {
        Self::new(200, "application/json", body.into_bytes())
    }

    /// One action's answer (phone-access S6 P2, T4; phone-sessions S4): a small
    /// JSON object saying what happened and never the prompt that was sent. The body
    /// is built by [`Outcome::json`](super::action::Outcome::json), so no text of the
    /// phone's ever comes back out of this server - and `continue` is the one answer
    /// that carries an id, the chat's own.
    pub fn action(body: String) -> Self {
        Self::new(200, "application/json", body.into_bytes())
    }

    /// The head of an event stream (phone-access S4): `text/event-stream`, no
    /// length, nothing cacheable. The events themselves are written by the
    /// server, one `data:` line per snapshot, for as long as the stream lives.
    pub fn event_stream() -> Self {
        Self {
            status: 200,
            content_type: Cow::Borrowed("text/event-stream"),
            body: Vec::new(),
            send_body: false,
            cache: "no-store",
            policy: API_POLICY,
            stream: true,
        }
    }

    /// What an unknown route is told — which is exactly what a path outside the
    /// secret is told, so neither answer hints at the other.
    pub fn not_found() -> Self {
        Self::refusal(&Refusal::Prefix)
    }

    /// A refusal: its status code and its one line of plain text.
    pub fn refusal(refusal: &Refusal) -> Self {
        Self::new(
            refusal.status(),
            "text/plain; charset=utf-8",
            refusal.reason().into_bytes(),
        )
    }

    /// The same answer with its headers and without its body, for a `HEAD`.
    pub fn without_body(mut self) -> Self {
        self.send_body = false;
        self
    }

    /// The status code.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// The media type stated in the head.
    pub fn content_type(&self) -> &str {
        self.content_type.as_ref()
    }

    /// The `Cache-Control` this answer states.
    pub fn cache(&self) -> &'static str {
        self.cache
    }

    /// The `Content-Security-Policy` this answer states.
    pub fn policy(&self) -> &'static str {
        self.policy
    }

    /// The body as it would be sent by the same request without `HEAD`.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Whether this answer's body is a stream that outlives the head.
    pub fn is_stream(&self) -> bool {
        self.stream
    }

    /// The head alone: the status line, the headers, and the empty line.
    ///
    /// A stream's head states no `Content-Length`; every other one states exactly
    /// the body's length, whether or not a `HEAD` sends the body.
    pub fn head_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256);
        out.extend_from_slice(
            format!("HTTP/1.1 {} {}\r\n", self.status, phrase(self.status)).as_bytes(),
        );
        out.extend_from_slice(format!("Content-Type: {}\r\n", self.content_type).as_bytes());
        if !self.stream && !matches!(self.status, 204 | 304) {
            out.extend_from_slice(format!("Content-Length: {}\r\n", self.body.len()).as_bytes());
        }
        out.extend_from_slice(b"Connection: close\r\n");
        out.extend_from_slice(format!("Cache-Control: {}\r\n", self.cache).as_bytes());
        out.extend_from_slice(b"X-Content-Type-Options: nosniff\r\n");
        // The three headers every answer states, whatever it draws (S3): no frame
        // may draw this page, nothing of it is a referrer, and its policy says the
        // same in the words a browser reads.
        out.extend_from_slice(b"X-Frame-Options: DENY\r\n");
        out.extend_from_slice(b"Referrer-Policy: no-referrer\r\n");
        out.extend_from_slice(format!("Content-Security-Policy: {}\r\n", self.policy).as_bytes());
        out.extend_from_slice(b"\r\n");
        out
    }

    /// The whole answer as bytes: the head, an empty line, then the body unless
    /// this is the answer to a `HEAD` or the head of a stream.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = self.head_bytes();
        if self.send_body {
            out.extend_from_slice(&self.body);
        }
        out
    }
}

/// The reason phrase of a status code this server can answer with.
fn phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        304 => "Not Modified",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Error",
    }
}
