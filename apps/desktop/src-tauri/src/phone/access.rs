//! The whole admission pipeline, in the order S3 lists it, and the one route this
//! slice ships (phone-access S2, S3).
//!
//! [`check`](Access::check) is the single place the layers are applied, and it
//! answers a typed [`Route`] or the [`Refusal`] that stopped the request, so a test
//! pins which layer refused what without a socket. [`answer`](Access::answer) is
//! the same decision as the bytes a client receives.
//!
//! The tailnet facts are read through the seam and cached for
//! [`re_read`](Access::re_read_every): `tailscale status --json` is a process
//! spawn, and a request every few hundred milliseconds must not start one. The
//! cache holds a failed read too, so a machine with no Tailscale installed is not
//! asked about once per request either; the interval is what a user who just
//! installed it waits for.
//!
//! The read happens OUTSIDE the cache's lock. The CLI is time-boxed by its own
//! deadline, and no request may wait behind another request's child: two requests
//! that arrive together may both spawn one, which is cheaper than a queue and
//! still bounded by the deadline.

use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::admission::{self, Hosts};
use super::head::Head;
use super::prefix::PrefixStore;
use super::refusal::Refusal;
use super::response::Response;
use super::server::Limits;
use super::tailnet::{Tailnet, TailnetFacts};

/// How long the CLI's answer is reused before the next request reads it again:
/// long enough that a page's few requests cost one spawn, short enough that a
/// machine that joins a tailnet is usable a minute later without a restart.
pub const RE_READ: Duration = Duration::from_secs(60);

/// What one admitted request is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /<prefix>/api/ping`: the live check the Settings switch and the PWA's
    /// shell both make.
    Ping,
    /// Any other path: answered as a bare 404, inside the secret or outside it.
    NotFound,
}

/// Everything one request is judged against: the tailnet seam, the secret prefix,
/// the bounds, and the cached facts.
pub struct Access {
    tailnet: Arc<dyn Tailnet>,
    prefix: Arc<PrefixStore>,
    limits: Limits,
    re_read: Duration,
    cached: Mutex<Option<(Instant, Result<TailnetFacts, String>)>>,
}

impl Access {
    /// The admission state of one server: where the facts come from, the secret it
    /// compares, and the bounds it enforces.
    pub fn new(tailnet: Arc<dyn Tailnet>, prefix: Arc<PrefixStore>, limits: Limits) -> Self {
        Self {
            tailnet,
            prefix,
            limits,
            re_read: RE_READ,
            cached: Mutex::new(None),
        }
    }

    /// How long the tailnet facts are reused. Nothing ships with anything but
    /// [`RE_READ`]; the setter exists so a test can watch the re-read happen
    /// without waiting a minute.
    pub fn re_read_every(mut self, interval: Duration) -> Self {
        self.re_read = interval;
        self
    }

    /// The bounds this server enforces.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// The secret prefix the running server compares against, so the caller can
    /// show it in the address the phone opens and rotate it from Settings.
    pub fn prefix(&self) -> &PrefixStore {
        &self.prefix
    }

    /// The whole admission pipeline, in S3's order: peer, then the tailnet facts
    /// (which the `Host` allowlist and the owner check both come from), then
    /// `Host`, then the owner, then the secret, then the same-site rule, then the
    /// body's type and length. What survives all of them reaches a route.
    pub fn check(&self, peer: IpAddr, head: &Head) -> Result<Route, Refusal> {
        admission::peer(peer)?;

        let facts = self.facts()?;
        let hosts = Hosts::new(&facts.dns_name);

        admission::host(head, &hosts)?;
        admission::login(head, &facts.login)?;

        let prefix = self.prefix.current();
        admission::prefix_allows(head, &prefix)?;

        admission::samesite(head, &hosts)?;
        admission::content_type(head)?;
        admission::body_length(head, &self.limits)?;

        Ok(route(head.method(), head.path(), &prefix))
    }

    /// The bytes a client receives for `head` from `peer`.
    pub fn answer(&self, peer: IpAddr, head: &Head) -> Response {
        let response = match self.check(peer, head) {
            Ok(Route::Ping) => Response::ping(),
            Ok(Route::NotFound) => Response::not_found(),
            Err(refusal) => Response::refusal(&refusal),
        };
        if head.method() == "HEAD" {
            response.without_body()
        } else {
            response
        }
    }

    /// The facts of this machine, or the cached answer while it is still fresh.
    ///
    /// The lock is taken to read the cache and again to store the new answer, never
    /// across the read itself: `tailscale status --json` may take its whole
    /// deadline, and a request must not be held open by another request's child.
    fn facts(&self) -> Result<TailnetFacts, Refusal> {
        let now = Instant::now();
        if let Some(answer) = self.within_re_read(now) {
            return answer.map_err(Refusal::Tailnet);
        }
        let answer = self.tailnet.facts();
        *lock(&self.cached) = Some((now, answer.clone()));
        answer.map_err(Refusal::Tailnet)
    }

    /// The cached answer while it is younger than the re-read interval.
    fn within_re_read(&self, now: Instant) -> Option<Result<TailnetFacts, String>> {
        let cached = lock(&self.cached);
        let (read_at, answer) = cached.as_ref()?;
        if now.duration_since(*read_at) < self.re_read {
            Some(answer.clone())
        } else {
            None
        }
    }
}

/// What the one route of this slice answers with, from an admitted request.
///
/// The path is compared as it arrived, never percent-decoded: `/<secret>/api/ping`
/// is the only target, and an encoding trick can only fail to match it.
fn route(method: &str, path: &str, prefix: &str) -> Route {
    if !matches!(method, "GET" | "HEAD") {
        return Route::NotFound;
    }
    if path == format!("/{prefix}/api/ping") {
        Route::Ping
    } else {
        Route::NotFound
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// bridge from answering.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
