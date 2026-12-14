//! The one response shape this server writes (phone-access S3): status, media
//! type, body — and none of the headers that would let another page read it.
//!
//! Every answer states `Connection: close` because this server answers one request
//! per connection: a keep-alive stream is one more thing to bound, and nothing the
//! PWA does needs it. `Cache-Control: no-store` keeps a stale `ping` out of any
//! cache on the path, and `X-Content-Type-Options: nosniff` is the one hardening
//! header a byte-for-byte response can carry for free.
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
}

impl Response {
    /// An answer with a body.
    pub fn new(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            status,
            content_type,
            body,
            send_body: true,
        }
    }

    /// The one route of this slice: `GET /<prefix>/api/ping` is alive.
    pub fn ping() -> Self {
        Self::new(200, "application/json", br#"{"ok":true}"#.to_vec())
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

    /// The body as it would be sent by the same request without `HEAD`.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The whole answer as bytes: the head, an empty line, then the body unless
    /// this is the answer to a `HEAD`.
    ///
    /// `Content-Length` states the body's length either way, which is what a
    /// `HEAD` is for.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(160 + self.body.len());
        out.extend_from_slice(
            format!("HTTP/1.1 {} {}\r\n", self.status, phrase(self.status)).as_bytes(),
        );
        out.extend_from_slice(format!("Content-Type: {}\r\n", self.content_type).as_bytes());
        out.extend_from_slice(format!("Content-Length: {}\r\n", self.body.len()).as_bytes());
        out.extend_from_slice(b"Connection: close\r\n");
        out.extend_from_slice(b"Cache-Control: no-store\r\n");
        out.extend_from_slice(b"X-Content-Type-Options: nosniff\r\n");
        out.extend_from_slice(b"\r\n");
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
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Error",
    }
}
