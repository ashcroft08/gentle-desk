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
//! A static file of the phone's shell is the ONE answer that may be cached, and
//! only by its own rule (`assets::cache_of`): its bytes are the build's and its
//! name may be the hash of its content. `no-store` is the default here and what
//! every other answer keeps, with nothing of the API ever cacheable.
//!
//! One answer is a HEAD without an end: [`event_stream`](Response::event_stream)
//! is the reply to a stream route, and it states NO `Content-Length` because the
//! events are written for as long as the stream lives (S4). Everything else here
//! is written in one piece and states its own length.
//!
//! There is deliberately no `Access-Control-Allow-*` header anywhere: no page on
//! another origin may read an answer of this bridge, and the same-site rule that
//! gates changes is the other half of that (S3).

use super::refusal::Refusal;

/// One whole HTTP/1.1 answer, ready to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
    send_body: bool,
    /// The `Cache-Control` this answer states. `no-store` unless a static file of
    /// the phone's shell says otherwise (`assets::cache_of`).
    cache: &'static str,
    /// An event stream: the body is not one piece, so the head states no length
    /// and the answer is written in parts (S4).
    stream: bool,
}

impl Response {
    /// An answer with a body.
    pub fn new(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            status,
            content_type,
            body,
            send_body: true,
            cache: "no-store",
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

    /// The one route of the ping: `GET /<prefix>/api/ping` is alive.
    pub fn ping() -> Self {
        Self::new(200, "application/json", br#"{"ok":true}"#.to_vec())
    }

    /// One action's answer (phone-access S6 P2, T4): a small JSON object saying
    /// what happened and never the prompt that was sent. The body is one of the
    /// fixed strings of [`Outcome::json`](super::action::Outcome::json), so no text
    /// of the phone's ever comes back out of this server.
    pub fn action(body: &'static str) -> Self {
        Self::new(200, "application/json", body.as_bytes().to_vec())
    }

    /// The head of an event stream (phone-access S4): `text/event-stream`, no
    /// length, nothing cacheable. The events themselves are written by the
    /// server, one `data:` line per snapshot, for as long as the stream lives.
    pub fn event_stream() -> Self {
        Self {
            status: 200,
            content_type: "text/event-stream",
            body: Vec::new(),
            send_body: false,
            cache: "no-store",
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
    pub fn content_type(&self) -> &'static str {
        self.content_type
    }

    /// The `Cache-Control` this answer states.
    pub fn cache(&self) -> &'static str {
        self.cache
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
        if !self.stream {
            out.extend_from_slice(format!("Content-Length: {}\r\n", self.body.len()).as_bytes());
        }
        out.extend_from_slice(b"Connection: close\r\n");
        out.extend_from_slice(format!("Cache-Control: {}\r\n", self.cache).as_bytes());
        out.extend_from_slice(b"X-Content-Type-Options: nosniff\r\n");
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
        503 => "Service Unavailable",
        _ => "Error",
    }
}
