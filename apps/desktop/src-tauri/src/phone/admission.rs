//! The admission layers of S3, one pure function each (phone-access S3).
//!
//! Every rule is a function of the parsed request ([`Head`]) and the facts the
//! caller already read, so every accept and every reject is tested without a
//! socket, a CLI or a window. The order they are applied in lives in
//! [`Access::check`], not here.
//!
//! [`Access::check`]: super::Access::check
//!
//! What S3 asks for, and where each piece is:
//!
//! - loopback peer only — [`peer`];
//! - `Host` allowlist: loopback names plus this machine's MagicDNS name —
//!   [`Hosts`], [`host`];
//! - `Tailscale-User-Login` is the tailnet owner — [`login`];
//! - the 64-hex secret path prefix, compared in constant time — [`prefix_allows`];
//! - same-site for anything that can change something — [`samesite`];
//! - bounded bodies, JSON only — [`content_type`], [`body_length`].
//!
//! L6 shapes [`samesite`]: the maintainer's phone arrived as a top-level
//! navigation carrying `sec-fetch-site: cross-site`, so a page load is never
//! gated on that header. The rule applies to the methods that can change
//! something, and a page load's `Origin` is not consulted either. A change must
//! carry same-origin evidence — one of the two headers, naming this page — and a
//! change that carries neither is refused (L9's F3).

use std::net::IpAddr;

use super::access::Route;
use super::head::Head;
use super::prefix::constant_time_eq;
use super::refusal::Refusal;
use super::server::Limits;

/// The names a `Host` header may carry: the loopback names this server binds, and
/// this machine's MagicDNS name as `tailscale status --json` reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosts {
    magic_dns: String,
}

impl Hosts {
    /// The allowlist for a machine whose MagicDNS name is `magic_dns`. The name
    /// is kept in one case and without the trailing dot a DNS name carries, so a
    /// `Host` header is compared in the form a browser sends it.
    pub fn new(magic_dns: &str) -> Self {
        Self {
            magic_dns: magic_dns.trim().trim_end_matches('.').to_ascii_lowercase(),
        }
    }

    /// The MagicDNS name this allowlist admits, in the form it is compared in.
    pub fn magic_dns(&self) -> &str {
        &self.magic_dns
    }

    /// Whether `host` — the raw `Host` header value, port and brackets included —
    /// names this machine.
    pub fn allows(&self, host: &str) -> bool {
        let host = normalized_host(host);
        if host.is_empty() {
            return false;
        }
        matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") || host == self.magic_dns
    }
}

/// Only this computer may reach the bridge. A listener bound to the two loopback
/// addresses can see no other peer, so this layer is the assertion of that, and
/// the one place a future non-loopback bind would be caught.
pub fn peer(peer: IpAddr) -> Result<(), Refusal> {
    if peer.is_loopback() {
        Ok(())
    } else {
        Err(Refusal::Peer)
    }
}

/// `Host` must name this machine, exactly once.
pub fn host(head: &Head, hosts: &Hosts) -> Result<(), Refusal> {
    match unique(head, "host")? {
        Some(value) if hosts.allows(value) => Ok(()),
        _ => Err(Refusal::Host),
    }
}

/// `Tailscale-User-Login`, which `tailscale serve` adds for the tailnet user who
/// opened the address, must be the tailnet owner — exactly, once. An owner the
/// CLI could not name (`""`) admits nobody.
pub fn login(head: &Head, owner: &str) -> Result<(), Refusal> {
    match unique(head, "tailscale-user-login")? {
        Some(login) if !owner.is_empty() && login == owner => Ok(()),
        _ => Err(Refusal::Login),
    }
}

/// The path must carry the secret prefix: `/<secret>` or `/<secret>/…`, compared
/// in constant time. Nothing else reaches a route, and the refusal is the bare
/// 404 an unknown route is answered with.
pub fn prefix_allows(head: &Head, expected: &str) -> Result<(), Refusal> {
    let Some(rest) = head.path().strip_prefix('/') else {
        return Err(Refusal::Prefix);
    };
    let segment = rest.split('/').next().unwrap_or_default();
    if expected.is_empty() || !constant_time_eq(expected, segment) {
        return Err(Refusal::Prefix);
    }
    Ok(())
}

/// Anything that can change something must come from this page.
///
/// A page load — `GET`, or `HEAD` for the same resource — is never gated, because
/// L6's real navigation arrived with `sec-fetch-site: cross-site`. For the rest the
/// request must CARRY evidence that this page made it: a `Sec-Fetch-Site` of
/// `same-origin`, or an `Origin` that names this machine. Neither is a request this
/// server cannot tell apart from another site's, so it is refused (L9's F3). When
/// both are present each must hold: a `cross-site` fetch is refused even if it
/// echoes this origin, and an `Origin` that names another site is refused even with
/// a `same-origin` claim. An unknown `Origin` (`null`, another site, a sibling name
/// in someone else's tailnet) is refused.
pub fn samesite(head: &Head, hosts: &Hosts) -> Result<(), Refusal> {
    if !changes_something(head.method()) {
        return Ok(());
    }
    let metadata = match unique(head, "sec-fetch-site")? {
        Some(evidence) if evidence.eq_ignore_ascii_case("same-origin") => true,
        Some(_) => return Err(Refusal::SameSite),
        None => false,
    };
    let named = match unique(head, "origin")? {
        Some(origin) => {
            if !origin_names_this_machine(origin, hosts) {
                return Err(Refusal::Origin);
            }
            true
        }
        None => false,
    };
    if metadata || named {
        Ok(())
    } else {
        Err(Refusal::SameSite)
    }
}

/// A body must be JSON. Only the methods that carry one are asked.
pub fn content_type(head: &Head) -> Result<(), Refusal> {
    if !changes_something(head.method()) {
        return Ok(());
    }
    match unique(head, "content-type")? {
        Some(value) if is_json(value) => Ok(()),
        _ => Err(Refusal::ContentType),
    }
}

/// A body must declare its length, and that length must fit the bound.
///
/// A chunked body is refused with 411 rather than read until the client stops:
/// this slice has no route that reads a body, and an undelimited one has no bound
/// to check. The `Content-Length` a safe method declares is ignored — a page load
/// has no body this server reads.
pub fn body_length(head: &Head, limits: &Limits) -> Result<usize, Refusal> {
    body_length_with_cap(head, limits.max_body_bytes)
}

/// The same rule with the bound one ROUTE gets (phone-attachments S5, T2):
/// `POST api/upload` alone accepts [`Route::body_limit`] bytes, and every other
/// route keeps [`Limits::max_body_bytes`]. The `Content-Length` is still
/// required and still checked before a byte of the body is read.
pub fn route_body_length(head: &Head, route: &Route, limits: &Limits) -> Result<usize, Refusal> {
    body_length_with_cap(head, route.body_limit(limits))
}

fn body_length_with_cap(head: &Head, max_body_bytes: usize) -> Result<usize, Refusal> {
    if !changes_something(head.method()) {
        return Ok(0);
    }
    if unique(head, "transfer-encoding")?.is_some() {
        return Err(Refusal::LengthRequired);
    }
    let Some(declared) = unique(head, "content-length")? else {
        return Err(Refusal::LengthRequired);
    };
    let declared: usize = declared
        .trim()
        .parse()
        .map_err(|_error| Refusal::LengthRequired)?;
    if declared > max_body_bytes {
        return Err(Refusal::BodyTooLarge);
    }
    Ok(declared)
}

/// The one value `name` carries, `None` when it is absent.
///
/// A header that appears twice is [`Refusal::Malformed`] and not a value to pick
/// from: which of two `Host`s, two logins or two lengths a request means is not a
/// guess an admission layer makes. (A value that is not UTF-8 reads as absent,
/// which every layer then refuses on its own terms.)
pub fn unique<'a>(head: &'a Head, name: &str) -> Result<Option<&'a str>, Refusal> {
    match head.header_count(name) {
        0 => Ok(None),
        1 => Ok(head.header(name)),
        _ => Err(Refusal::Malformed),
    }
}

/// Whether `method` is one that can change something, which is the set the
/// same-site and body rules apply to. `GET` and `HEAD` are a page load.
fn changes_something(method: &str) -> bool {
    !matches!(method, "GET" | "HEAD")
}

/// Whether a media type is a JSON body: `application/json`, parameters and
/// spaces allowed, case-insensitive.
fn is_json(value: &str) -> bool {
    value
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .eq_ignore_ascii_case("application/json")
}

/// Whether an `Origin` names this machine: `http(s)://<host>[:port]` whose host is
/// on the allowlist. `null`, an opaque origin or a foreign site is not it.
fn origin_names_this_machine(origin: &str, hosts: &Hosts) -> bool {
    let origin = origin.trim();
    let Some((scheme, rest)) = origin.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    hosts.allows(authority)
}

/// One `Host` value as a bare host name: brackets of an IPv6 literal and an
/// optional port dropped, one case, no trailing dot.
fn normalized_host(raw: &str) -> String {
    let raw = raw.trim();
    let host = if let Some(rest) = raw.strip_prefix('[') {
        match rest.split_once(']') {
            Some((inside, after)) if after.is_empty() || after.starts_with(':') => inside,
            _ => return String::new(),
        }
    } else if let Some((name, port)) = raw.rsplit_once(':') {
        if !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()) {
            name
        } else {
            raw
        }
    } else {
        raw
    };
    host.trim_end_matches('.').to_ascii_lowercase()
}
