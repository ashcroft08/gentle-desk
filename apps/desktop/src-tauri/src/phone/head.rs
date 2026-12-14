//! The request head, parsed with a strict bound (phone-access S3).
//!
//! Only the head is parsed: the request line and the headers. Nothing of this
//! slice reads a body (`api/ping` answers from the head), and
//! [`admission::body_length`] bounds one before any route could.
//!
//! [`admission::body_length`]: super::admission::body_length
//!
//! The parse is `httparse`'s, which is already in `Cargo.lock` through the hyper
//! the Tauri stack brings: a hand-written request-line/header split would be the
//! one piece of this server nobody has fuzzed. What this module adds is the
//! bound: a head that does not fit [`Limits::max_head_bytes`], or that carries
//! more than [`Limits::max_headers`] headers, is refused as
//! [`Refusal::HeadTooLarge`] — 431 — and never buffered further.

use httparse::Status;

use super::refusal::Refusal;
use super::server::Limits;

/// One parsed request head: everything the admission layers and the router read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    method: String,
    target: String,
    version: u8,
    headers: Vec<(String, Vec<u8>)>,
}

impl Head {
    /// The method, exactly as the client spelled it: HTTP's methods are
    /// case-sensitive.
    pub fn method(&self) -> &str {
        &self.method
    }

    /// The request target as the client sent it, query included.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The target's path: the request target without its query. This is what the
    /// prefix and the router read, and it is NOT percent-decoded — an encoded
    /// prefix never matches, which is the point.
    pub fn path(&self) -> &str {
        self.target.split('?').next().unwrap_or_default()
    }

    /// The HTTP version's minor digit (`1` for HTTP/1.1).
    pub fn version(&self) -> u8 {
        self.version
    }

    /// The first value of `name`, whatever case the client wrote it in, or `None`
    /// when the header is absent or its value is not UTF-8.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(found, _value)| found.eq_ignore_ascii_case(name))
            .and_then(|(_found, value)| std::str::from_utf8(value).ok())
    }

    /// How many headers carry `name`. A header that appears twice is not a value
    /// to pick from: [`admission::unique`] refuses the request instead.
    ///
    /// [`admission::unique`]: super::admission::unique
    pub fn header_count(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|(found, _value)| found.eq_ignore_ascii_case(name))
            .count()
    }
}

/// Parse one request head out of `bytes`.
///
/// `Ok(Some((head, used)))` is a whole head, with `used` the number of bytes it
/// occupied. `Ok(None)` is a head still arriving: the caller reads more. `Err` is
/// the refusal the client is answered with — 431 for a head over the bound, 400
/// for bytes that are not a whole request head.
pub fn parse_head(bytes: &[u8], limits: &Limits) -> Result<Option<(Head, usize)>, Refusal> {
    if bytes.len() > limits.max_head_bytes {
        return Err(Refusal::HeadTooLarge);
    }

    let mut slots = vec![httparse::EMPTY_HEADER; limits.max_headers];
    let mut request = httparse::Request::new(&mut slots);
    let used = match request.parse(bytes) {
        Ok(Status::Complete(used)) => used,
        Ok(Status::Partial) => return Ok(None),
        Err(httparse::Error::TooManyHeaders) => return Err(Refusal::HeadTooLarge),
        Err(_) => return Err(Refusal::Malformed),
    };

    let (Some(method), Some(target)) = (request.method, request.path) else {
        return Err(Refusal::Malformed);
    };
    let version = request.version.ok_or(Refusal::Malformed)?;
    let headers = request
        .headers
        .iter()
        .map(|header| (header.name.to_owned(), header.value.to_vec()))
        .collect();

    Ok(Some((
        Head {
            method: method.to_owned(),
            target: target.to_owned(),
            version,
            headers,
        },
        used,
    )))
}
