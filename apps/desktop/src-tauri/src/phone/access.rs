//! The whole admission pipeline, in the order S3 lists it, and the routes this
//! slice ships (phone-access S2, S3, S4).
//!
//! [`check`](Access::check) is the single place the layers are applied, and it
//! answers a typed [`Route`] or the [`Refusal`] that stopped the request, so a
//! test pins which layer refused what without a socket. [`answer`](Access::answer)
//! is the same decision as the bytes a client receives.
//!
//! Four routes, and every one of them a `GET`:
//!
//! - `GET /<prefix>/api/ping` - the live check the Settings switch and the PWA's
//!   shell both make;
//! - `GET /<prefix>/api/inbox` - an event stream of every chat the app has open
//!   (S4);
//! - `GET /<prefix>/api/chat?id=<chat>` - an event stream of ONE chat, whichever
//!   chat the desktop is on (S4);
//! - `GET /<prefix>/api/agent?chat=<chat>&agent=<agent>` - an event stream of one
//!   agent's thread (S4).
//!
//! And the PWA's own shell (S5), which is not an API: every other path UNDER the
//! secret prefix is one file of the built phone bundle ([`Route::Asset`]), served
//! from the binary by `assets`. Static or not, it is the same admission - a route
//! is only ever reached after every layer of S3 passed, and the router answers
//! `GET`/`HEAD` and nothing else, so no request can change anything.
//!
//! Nothing here can change anything: no route reads a body, and no method but
//! `GET` (or a `HEAD` of the same resource) reaches one. Phase 2's actions are
//! their own tasks, their own routes and their own verifier (S6).
//!
//! A query value is percent-decoded (`encodeURIComponent`, the encoding the PWA
//! uses) and bounded; an id this side cannot read is an unknown topic, which is
//! the same 404 an unknown route is answered with - so a scanner learns nothing
//! about which of the two was wrong.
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
use super::assets::page;
use super::head::Head;
use super::live::{Live, Topic};
use super::prefix::PrefixStore;
use super::refusal::Refusal;
use super::response::Response;
use super::server::Limits;
use super::tailnet::{Tailnet, TailnetFacts};

/// How long the CLI's answer is reused before the next request reads it again:
/// long enough that a page's few requests cost one spawn, short enough that a
/// machine that joins a tailnet is usable a minute later without a restart.
pub const RE_READ: Duration = Duration::from_secs(60);

/// How long one id in a query string may be, in bytes. A session path is the
/// longest id this bridge takes, and no path is a kilobyte.
pub const MAX_QUERY_VALUE_BYTES: usize = 1024;

/// What one admitted request is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// `GET /<prefix>/api/ping`: the live check the Settings switch and the PWA's
    /// shell both make.
    Ping,
    /// `GET /<prefix>/api/inbox`: the event stream of every open chat (S4).
    Inbox,
    /// `GET /<prefix>/api/chat?id=<chat>`: the event stream of one chat (S4).
    Chat(String),
    /// `GET /<prefix>/api/agent?chat=<chat>&agent=<agent>`: one agent's thread
    /// (S4).
    Agent { chat: String, agent: String },
    /// `GET /<prefix>/<path>`: one file of the PWA's shell (S5), `path` being the
    /// part after the prefix (empty for the prefix itself, which is the shell's
    /// entry point). It is looked up in the embedded table and never resolved:
    /// a name the build does not carry answers a 404.
    Asset(String),
    /// Any other path: answered as a bare 404, inside the secret or outside it.
    NotFound,
}

impl Route {
    /// Whether this route answers with an event stream: the three GET routes of
    /// S4, and nothing else.
    pub fn is_stream(&self) -> bool {
        matches!(self, Self::Inbox | Self::Chat(_) | Self::Agent { .. })
    }

    /// What this route streams, `None` for the routes that are not streams.
    pub fn topic(&self) -> Option<Topic> {
        match self {
            Self::Inbox => Some(Topic::Inbox),
            Self::Chat(id) => Some(Topic::Chat(id.clone())),
            Self::Agent { chat, agent } => Some(Topic::Agent {
                chat: chat.clone(),
                agent: agent.clone(),
            }),
            Self::Ping | Self::Asset(_) | Self::NotFound => None,
        }
    }
}

/// Everything one request is judged against: the tailnet seam, the secret prefix,
/// the bounds, the cached facts, and the live hub its stream routes subscribe to.
pub struct Access {
    tailnet: Arc<dyn Tailnet>,
    prefix: Arc<PrefixStore>,
    limits: Limits,
    re_read: Duration,
    cached: Mutex<Option<(Instant, Result<TailnetFacts, String>)>>,
    live: Arc<Live>,
}

impl Access {
    /// The admission state of one server: where the facts come from, the secret it
    /// compares, and the bounds it enforces. The hub is the server's own, since
    /// nothing else can be serving a phone without one.
    pub fn new(tailnet: Arc<dyn Tailnet>, prefix: Arc<PrefixStore>, limits: Limits) -> Self {
        Self::with_live(Arc::new(Live::new()), tailnet, prefix, limits)
    }

    /// The same, over the hub a run shares with the bridge that feeds it (S4):
    /// the switch's service keeps ONE [`Live`] for the whole run, so a stream
    /// survives a server that is stopped and started again only as a topic -
    /// which is exactly what the client's reconnect rule assumes.
    pub fn with_live(
        live: Arc<Live>,
        tailnet: Arc<dyn Tailnet>,
        prefix: Arc<PrefixStore>,
        limits: Limits,
    ) -> Self {
        Self {
            tailnet,
            prefix,
            limits,
            re_read: RE_READ,
            cached: Mutex::new(None),
            live,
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

    /// The live hub the streams subscribe to.
    pub fn live(&self) -> &Arc<Live> {
        &self.live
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

        Ok(route(head.method(), head.path(), query_of(head), &prefix))
    }

    /// The bytes a client receives for `head` from `peer`, for the routes that are
    /// answered in one write.
    ///
    /// A stream route answers its HEAD alone here: the events are written by the
    /// server for as long as the stream lives (see `server::stream_live`).
    pub fn answer(&self, peer: IpAddr, head: &Head) -> Response {
        let response = match self.check(peer, head) {
            Ok(Route::Ping) => Response::ping(),
            Ok(Route::Asset(path)) => page(&path),
            Ok(route) if route.is_stream() => Response::event_stream(),
            Ok(_) => Response::not_found(),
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

/// What the routes of this slice answer with, from an admitted request.
///
/// The path is compared as it arrived, never percent-decoded: `/<secret>/api/...`
/// is the only target, and an encoding trick can only fail to match it. The
/// QUERY is decoded, because it carries the ids the phone asks about.
///
/// Beyond the API the prefix names the PWA's own files (S5). The prefix is the
/// only door: a path that does not start with it is a 404 whatever it names, and
/// what it names after the prefix is a LOOKUP in the embedded table (`assets`),
/// so `..` and an absolute path resolve to nothing rather than to a file.
fn route(method: &str, path: &str, query: &str, prefix: &str) -> Route {
    if !matches!(method, "GET" | "HEAD") {
        return Route::NotFound;
    }
    let under = format!("/{prefix}");
    // The whole `api` subtree belongs to the API, and never to a file the bundle
    // could be built with: a name under it that is no route is the same bare 404,
    // whatever the bundle holds.
    if path == format!("{under}/api") {
        return Route::NotFound;
    }
    if let Some(rest) = path.strip_prefix(&format!("{under}/api/")) {
        return api(rest, query);
    }
    // The prefix itself is the shell's entry point, spelled either way a client
    // arrives at it: `/prefix` (what a copied address may be) and `/prefix/`.
    if path == under {
        return Route::Asset(String::new());
    }
    match path.strip_prefix(&format!("{under}/")) {
        Some(file) => Route::Asset(file.to_owned()),
        None => Route::NotFound,
    }
}

/// One API route, by its name under `/<prefix>/api/`.
fn api(rest: &str, query: &str) -> Route {
    match rest {
        "ping" => Route::Ping,
        "inbox" => Route::Inbox,
        "chat" => query_value(query, "id").map_or(Route::NotFound, Route::Chat),
        "agent" => match (query_value(query, "chat"), query_value(query, "agent")) {
            (Some(chat), Some(agent)) => Route::Agent { chat, agent },
            _ => Route::NotFound,
        },
        _ => Route::NotFound,
    }
}

/// The query string of a request, without its `?`: the one thing the router takes
/// from the target besides the path.
fn query_of(head: &Head) -> &str {
    head.target()
        .split_once('?')
        .map(|(_path, query)| query)
        .unwrap_or_default()
}

/// The value of `name` in `query`, percent-decoded, or `None` when it is absent,
/// repeated, empty, or longer than [`MAX_QUERY_VALUE_BYTES`].
///
/// A repeated name is refused rather than picked from, for the reason
/// [`admission::unique`] refuses a repeated header: which of two ids a request
/// means is not a guess the router makes.
fn query_value(query: &str, name: &str) -> Option<String> {
    let mut found: Option<&str> = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key != name {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(value);
    }
    let decoded = percent_decode(found?)?;
    let decoded = decoded.trim().to_owned();
    (!decoded.is_empty() && decoded.len() <= MAX_QUERY_VALUE_BYTES).then_some(decoded)
}

/// Percent-decode one query value: the encoding `encodeURIComponent` produces,
/// which is what the PWA writes. `+` stays a literal plus, because that is what
/// the same encoder leaves it as.
///
/// A malformed escape, or bytes that are not UTF-8, answer `None`: an id this side
/// cannot read is a topic that does not exist.
fn percent_decode(raw: &str) -> Option<String> {
    if !raw.contains('%') {
        return Some(raw.to_owned());
    }
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3)?;
            let hex = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// bridge from answering.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
