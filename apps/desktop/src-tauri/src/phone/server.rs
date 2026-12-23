//! The loopback server itself (phone-access S2, S4): `127.0.0.1` on one port, and
//! `[::1]` on the same port when this machine has an IPv6 loopback — plain std
//! sockets and one thread per connection, and bounds on everything a client can
//! make it hold.
//!
//! It exists only while the Settings switch is on: [`Server::start`] is what opens
//! the port, [`Server::stop`] is what closes it, and `OFF` is simply the absence of
//! a `Server`. Nothing binds `0.0.0.0` and nothing binds a wildcard address: the
//! phone reaches this server through `tailscale serve`, which is the user's own
//! step (S2), so every peer the accept loop sees is on this machine.
//!
//! Stopping is prompt and observable: the accept threads poll a flag every
//! [`ACCEPT_POLL`] and exit, dropping their listeners, the publisher thread and
//! every live stream poll the same flag and end within [`STREAM_POLL`], and
//! [`Server::stop`] waits for all of them before it returns — so when it returns
//! the port is free, every stream is closed, and a test can bind it again.
//!
//! Requests never share a connection: the server answers one head and closes. That
//! is one more bound (no keep-alive state) and one less thing to get wrong. The
//! status codes of the bounds are [`Refusal`]'s: 431 for a head over the bound or
//! too many headers, 408 for a head or a body that does not finish inside the
//! deadline, 411 and 413 for a body's length, 415 for a body that is not JSON, 400
//! for bytes that are not HTTP, 405 for a method a route does not take, 409 for a
//! chat that cannot take the action, 429 for more actions than the phone may spend,
//! and 503 when every connection slot is taken.
//!
//! Every deadline here is a budget for the WHOLE of what it covers, never one
//! timeout per read: the head has [`HEAD_DEADLINE`] counted from the moment the
//! connection was accepted and the body has [`BODY_DEADLINE`] counted from the
//! moment the head was read - a client that sends one byte just inside each read's
//! timeout would otherwise keep its slot for as long as it liked, and sixteen of
//! them would deny the phone (L9's slowloris). Both the head's read and the polite
//! close compute what is LEFT of their budget before each read and stop when it is
//! spent.
//!
//! A live stream is the one connection that outlives its head (S4), and the budget
//! stays what it was: [`HEAD_DEADLINE`] covers the HEAD and nothing else. What
//! bounds a stream instead is its own write deadline — a client that stops reading
//! is closed, never buffered — the hub's one-slot queue (a stream that falls behind
//! is closed, `live::STREAM_SLOTS`), the connection cap it occupies like any other
//! connection, and its [`KEEP_ALIVE`] tick (a comment plus the named `ping`
//! event), which lets the phone tell a silent connection from a dead one.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::access::{Access, Route};
use super::head::{parse_head, Head};
use super::live::{Live, Next, Published};
use super::refusal::Refusal;
use super::response::Response;

/// The one port the bridge ever uses, and the one the Settings switch prints in
/// the `tailscale serve --bg http://127.0.0.1:<port>/<prefix>` line.
pub const PORT: u16 = 47480;

/// How large a request head may be, request line and headers together.
pub const MAX_HEAD_BYTES: usize = 8 * 1024;

/// How many headers one request may carry.
pub const MAX_HEADERS: usize = 64;

/// How large a declared body may be. The actions of S6 P2 and `continue` are the
/// only routes that read one (T4), and their bodies are one chat id, one prompt and
/// an
/// answer: [`MAX_TEXT_CHARS`](super::action::MAX_TEXT_CHARS) characters of prompt
/// fit with room to spare, so this is what keeps a `Content-Length` from naming a
/// buffer this app would have to allocate at all.
pub const MAX_BODY_BYTES: usize = 16 * 1024;

/// How large a declared body may be on the phone route that carries ONE
/// attachment: `POST api/upload` (phone-attachments S5; T2, T3). 90 MiB leaves
/// room for one 64 MiB decoded attachment's base64 (about 85.3 MiB; pwa-parity
/// S8, the desktop's own cap) and the JSON fields around it, and every other
/// route - `api/upload/remove` and a new chat without attachments included -
/// keeps [`MAX_BODY_BYTES`].
pub const MAX_UPLOAD_BODY_BYTES: usize = 90 * 1024 * 1024;

/// How large a declared body may be on a new chat that carries its attachments
/// (phone-polish S7; T4): up to 8 attachments under the message's 64 MiB decoded
/// envelope. 90 MiB fits that envelope's base64 (about 85.3 MiB) with room for
/// the names and JSON fields, and every route that does not carry attachments
/// keeps its own smaller bound.
pub const MAX_NEW_BODY_BYTES: usize = 90 * 1024 * 1024;

/// How many connections may be open at once. A live stream holds one of these for
/// as long as it lives (S4): the cap is what keeps a phone from costing the bridge
/// more than a handful of threads.
pub const MAX_CONNECTIONS: usize = 16;

/// How long a client has to finish sending its head, counted from the moment the
/// connection was accepted: ONE budget for the whole head, not one per read. A
/// stream's lifetime is not part of it (S4).
pub const HEAD_DEADLINE: Duration = Duration::from_secs(10);

/// How long a client has to send the body it declared, counted from the moment the
/// head was read: the second half of the connection's ONE total budget, and one
/// budget for the whole body rather than one per read, for the reason
/// [`HEAD_DEADLINE`] is (L9's slowloris). A stream's lifetime is not part of it.
pub const BODY_DEADLINE: Duration = Duration::from_secs(10);

/// How often an idle stream writes its keep-alive tick (S4): often enough that
/// a phone which lost the connection learns the stream is dead from its watchdog,
/// seldom enough to cost nothing.
pub const KEEP_ALIVE: Duration = Duration::from_secs(15);

/// The named SSE event an idle stream writes on every [`KEEP_ALIVE`] tick (S4):
/// `EventSource` ignores comments, so a real named event is what the phone's
/// watchdog can observe. Data snapshots stay unnamed exactly as they always were.
const PING_EVENT: &[u8] = b"event: ping\ndata: {}\n\n";

/// How often a stream looks at the server's stop flag between two snapshots, so
/// turning the switch off closes every stream promptly.
pub const STREAM_POLL: Duration = Duration::from_millis(100);

/// How long stopping waits for one stream to finish after the flag is set. A
/// stream blocked writing to a client that stopped reading is closed by its own
/// write deadline, and the switch does not wait for that.
const STOP_BUDGET: Duration = Duration::from_millis(500);

/// How often an accept thread looks at the stop flag. Small enough that turning
/// the switch off closes the port at once, large enough to cost nothing while on.
const ACCEPT_POLL: Duration = Duration::from_millis(10);

/// One read of a request.
const READ_CHUNK: usize = 1024;

/// How long one response write may take before the client is given up on. It
/// bounds a stream's writes too: a client that cannot take one snapshot inside it
/// is one that stopped reading, and its connection is closed (S4).
const WRITE_DEADLINE: Duration = Duration::from_secs(5);

/// How long a connection whose answer is already written is given to finish
/// sending whatever it is still sending, so the answer is not lost to a reset.
/// Short, and one budget for the whole close rather than one per read: the answer
/// is out, and a connection slot is worth more than a stalled client's courtesy.
const LINGER: Duration = Duration::from_millis(250);

/// How much of that is discarded, at most.
const LINGER_BYTES: usize = 64 * 1024;

/// The bounds of one server. Nothing ships with anything but [`Limits::default`];
/// a test names smaller ones to reach a bound without filling a socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// See [`MAX_HEAD_BYTES`].
    pub max_head_bytes: usize,
    /// See [`MAX_HEADERS`].
    pub max_headers: usize,
    /// See [`MAX_BODY_BYTES`].
    pub max_body_bytes: usize,
    /// See [`MAX_CONNECTIONS`].
    pub max_connections: usize,
    /// See [`HEAD_DEADLINE`].
    pub head_deadline: Duration,
    /// See [`BODY_DEADLINE`].
    pub body_deadline: Duration,
    /// How many actions one client may spend in a burst before the refill catches
    /// up (S6 P2, T4): `0` is no bound.
    pub action_burst: u32,
    /// How long one spent action takes to come back.
    pub action_refill: Duration,
    /// How many Web Push writes (subscribe/unsubscribe) one client may spend in
    /// a burst before the refill catches up (web-push S3, T3): `0` is no bound.
    pub push_burst: u32,
    /// How long one spent Web Push write takes to come back.
    pub push_refill: Duration,
    /// How long a burst of app changes collapses into one snapshot (S4): at most
    /// one publication per window, per topic.
    pub coalesce: Duration,
    /// How often an idle stream writes its keep-alive tick (S4).
    pub keep_alive: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_head_bytes: MAX_HEAD_BYTES,
            max_headers: MAX_HEADERS,
            max_body_bytes: MAX_BODY_BYTES,
            max_connections: MAX_CONNECTIONS,
            head_deadline: HEAD_DEADLINE,
            body_deadline: BODY_DEADLINE,
            action_burst: super::action::ACTION_BURST,
            action_refill: super::action::ACTION_REFILL,
            push_burst: super::push::PUSH_WRITE_BURST,
            push_refill: super::push::PUSH_WRITE_REFILL,
            coalesce: super::live::COALESCE,
            keep_alive: KEEP_ALIVE,
        }
    }
}

/// What one bridge listens as. Nothing ships with anything but [`Config::default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// The port of [`PORT`]. Not configurable by the user: the Settings switch
    /// prints the one serve line, so there is one number to print. A test binds its
    /// own so no two servers fight over a suite's port.
    pub port: u16,
    /// The bounds of [`Limits::default`].
    pub limits: Limits,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: PORT,
            limits: Limits::default(),
        }
    }
}

/// The live stream threads of one server, so stopping joins them and no stream
/// outlives the switch that turned it on.
type Streams = Arc<Mutex<Vec<JoinHandle<()>>>>;

/// One running bridge: the two listeners' threads, the phone's publisher, and
/// what they share.
///
/// Dropping it stops it exactly as [`stop`](Server::stop) does, so a start that
/// fails later in its caller can never leave a port open.
#[derive(Debug)]
pub struct Server {
    port: u16,
    addresses: Vec<SocketAddr>,
    stop: Arc<AtomicBool>,
    accept: Vec<JoinHandle<()>>,
    /// The phone's own thread (S4): the one that builds what the streams carry,
    /// so the app's folding thread never does.
    publisher: Option<JoinHandle<()>>,
    streams: Streams,
    live: Arc<Live>,
}

impl Server {
    /// Open the loopback listeners and start accepting.
    ///
    /// `127.0.0.1` is required: it is the address the Settings line tells
    /// `tailscale serve` to proxy to, so a bridge without it is no bridge. `[::1]`
    /// is bound when the machine has an IPv6 loopback and its absence is NOT an
    /// error — a machine with IPv6 switched off must still serve the phone, and
    /// [`addresses`](Server::addresses) says what was actually bound.
    pub fn start(config: Config, access: Arc<Access>) -> Result<Self, String> {
        let four = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port)).map_err(|error| {
            format!(
                "the phone bridge could not listen on 127.0.0.1:{}: {error}",
                config.port
            )
        })?;
        let mut listeners = vec![four];
        if let Ok(six) = TcpListener::bind((Ipv6Addr::LOCALHOST, config.port)) {
            listeners.push(six);
        }

        let stop = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicUsize::new(0));
        let streams: Streams = Arc::new(Mutex::new(Vec::new()));
        let live = Arc::clone(access.live());
        let mut addresses = Vec::with_capacity(listeners.len());
        let mut accept = Vec::with_capacity(listeners.len());

        for listener in listeners {
            addresses.push(listener.local_addr().map_err(|error| {
                format!("the phone bridge could not read its own address: {error}")
            })?);
            let access = Arc::clone(&access);
            let stop = Arc::clone(&stop);
            let active = Arc::clone(&active);
            let streams = Arc::clone(&streams);
            accept.push(thread::spawn(move || {
                accept_loop(listener, &access, &stop, &active, &streams)
            }));
        }

        // The phone's publisher (S4): the thread that builds snapshots off the
        // app's own push, rate-limited, and never the folding thread.
        let publisher = {
            let live = Arc::clone(&live);
            let stop = Arc::clone(&stop);
            let coalesce = config.limits.coalesce;
            thread::spawn(move || live.publish_loop(&stop, coalesce))
        };

        Ok(Self {
            port: config.port,
            addresses,
            stop,
            accept,
            publisher: Some(publisher),
            streams,
            live,
        })
    }

    /// The port this server listens on.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The addresses actually bound, loopback only: `127.0.0.1` always, `[::1]`
    /// when the machine has it. What S2 means by a loopback-only server, stated by
    /// the server itself.
    pub fn addresses(&self) -> Vec<SocketAddr> {
        self.addresses.clone()
    }

    /// The live hub this server's streams subscribe to (S4).
    pub fn live(&self) -> &Arc<Live> {
        &self.live
    }

    /// Turn the switch off: stop accepting, close both listeners, close every
    /// live stream, and return once the port is free again.
    pub fn stop(mut self) {
        self.shutdown();
    }

    /// Signal the accept threads and the streams, and wait for them to end.
    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // The publisher sleeps on the hub's condvar; this is what makes it see
        // the flag instead of the next signal.
        self.live.wake();
        for handle in self.accept.drain(..) {
            let _ = handle.join();
        }
        let streams = std::mem::take(&mut *lock(&self.streams));
        for handle in streams {
            join_within(handle, STOP_BUDGET);
        }
        if let Some(publisher) = self.publisher.take() {
            let _ = publisher.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Accept until the stop flag is set, handing each connection to its own thread.
///
/// The listener is non-blocking so the flag is seen within [`ACCEPT_POLL`]; the
/// accepted streams are put back to blocking, because a connection is read with a
/// timeout rather than by polling.
fn accept_loop(
    listener: TcpListener,
    access: &Arc<Access>,
    stop: &Arc<AtomicBool>,
    active: &Arc<AtomicUsize>,
    streams: &Streams,
) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let limits = access.limits();

    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        match listener.accept() {
            Ok((stream, peer)) => {
                let _ = stream.set_nonblocking(false);
                if active.fetch_add(1, Ordering::SeqCst) >= limits.max_connections {
                    active.fetch_sub(1, Ordering::SeqCst);
                    // A refusal of its own, so a client that does not read cannot
                    // hold the accept loop.
                    let refusal = Response::refusal(&Refusal::Busy).bytes();
                    thread::spawn(move || {
                        let mut stream = stream;
                        respond(&mut stream, &refusal, LINGER);
                    });
                    continue;
                }
                let access = Arc::clone(access);
                let stop = Arc::clone(stop);
                let active = Arc::clone(active);
                let streams = Arc::clone(streams);
                thread::spawn(move || {
                    let slot = Slot(active);
                    serve(stream, peer.ip(), &access, &stop, &streams, slot);
                });
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => thread::sleep(ACCEPT_POLL),
            // A stopped listener reports its own error; anything else is a
            // connection that failed to arrive, and the next iteration tries again.
            Err(_) if stop.load(Ordering::SeqCst) => break,
            Err(_) => thread::sleep(ACCEPT_POLL),
        }
    }
}

/// Answer one connection: read its head, judge it, and either answer it in one
/// write or hand it to a stream.
///
/// The connection's slot is `slot`: the one-write answers release it when this
/// function returns, and a stream carries it into the thread that streams, so the
/// cap counts a live stream exactly like any other connection (S4).
fn serve(
    mut stream: TcpStream,
    peer: IpAddr,
    access: &Arc<Access>,
    stop: &Arc<AtomicBool>,
    streams: &Streams,
    slot: Slot,
) {
    let limits = access.limits();
    // The head's one budget, fixed now and never re-armed: every read below waits
    // only what is left of it.
    let head_until = Instant::now() + limits.head_deadline;
    let _ = stream.set_write_timeout(Some(WRITE_DEADLINE));

    let head = match read_head(&mut stream, &limits, head_until) {
        Ok(read) => read,
        Err(refusal) => {
            respond(&mut stream, &Response::refusal(&refusal).bytes(), LINGER);
            return;
        }
    };
    let (head, leftover) = head;

    match access.check(peer, &head) {
        Ok(route) if route.is_stream() => {
            let access = Arc::clone(access);
            let stop = Arc::clone(stop);
            let handle = thread::spawn(move || {
                let _slot = slot;
                stream_live(stream, &head, route, &access, &stop);
            });
            let mut open = lock(streams);
            // A stream that already ended leaves nothing to wait for, and its
            // handle must not pile up over a phone's many reconnects.
            open.retain(|handle| !handle.is_finished());
            open.push(handle);
        }
        // Web Push's two writes refuse while their config flag is OFF before any
        // body is read or any key/subscription is stored (web-push S3, T3).
        Ok(route) if route.is_push_write() && !access.push_enabled() => {
            respond(
                &mut stream,
                &Response::refusal(&Refusal::PushOff).bytes(),
                LINGER,
            );
        }
        // The agent-to-hub moment report (phone-hub T4): a bounded body read
        // without spending the phone's action budget.
        Ok(route) if route.is_hub_moment() => {
            let answer = action_answer(
                &mut stream,
                access,
                peer,
                &head,
                &leftover,
                &route,
                Spend::None,
            );
            respond(&mut stream, &answer.bytes(), LINGER);
        }
        // The actions of S6 P2 (T4) and `continue` are the routes that read a
        // bounded body and SPEND the action budget; Web Push's two writes also
        // read a bounded body (same length, deadline and connection bounds) but
        // are not app actions, so they do not consume the four actions' burst.
        Ok(route) if route.is_action() => {
            let answer = action_answer(
                &mut stream,
                access,
                peer,
                &head,
                &leftover,
                &route,
                Spend::Actions,
            );
            respond(&mut stream, &answer.bytes(), LINGER);
        }
        Ok(route) if route.is_push_write() => {
            let answer = action_answer(
                &mut stream,
                access,
                peer,
                &head,
                &leftover,
                &route,
                Spend::Push,
            );
            respond(&mut stream, &answer.bytes(), LINGER);
        }
        _ => respond(&mut stream, &access.answer(peer, &head).bytes(), LINGER),
    }
}

/// Which budget a body-reading write spends before its body is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spend {
    /// One of the four app actions (T4): the actions' burst, 429 when spent.
    Actions,
    /// One Web Push write (web-push S3, T3): the push writes' own bucket, 429
    /// when spent and never touching the actions' burst.
    Push,
    /// A hub moment report (phone-hub T4): bounded body only, no app budget.
    None,
}

/// Answer one action (S6 P2, T4) or push write (web-push S3, T3): the budget,
/// then the body it declared, then the action or store change itself.
///
/// The order is the whole of the bound: the write is SPENT first, so a flood of
/// half-sent bodies costs the flooder rather than the phone; the body's own budget
/// is fixed here and never re-armed, so a body that trickles one byte at a time
/// ends when the budget ends; and nothing reaches the app until the bytes are the
/// ones the client declared, in UTF-8. A body that never arrives in full is never a
/// half-run action or a half-sent subscription.
fn action_answer(
    stream: &mut TcpStream,
    access: &Arc<Access>,
    peer: IpAddr,
    head: &Head,
    leftover: &[u8],
    route: &Route,
    spend: Spend,
) -> Response {
    let spent = match spend {
        Spend::Actions if !access.spend_action() => Some(Refusal::TooManyActions),
        Spend::Push if !access.spend_push_write() => Some(Refusal::TooManyPushes),
        Spend::Actions | Spend::Push | Spend::None => None,
    };
    if let Some(refusal) = spent {
        return Response::refusal(&refusal);
    }
    let limits = access.limits();
    let declared = match super::admission::route_body_length(head, route, &limits) {
        Ok(declared) => declared,
        Err(refusal) => return Response::refusal(&refusal),
    };
    // The body's own one budget, counted from the moment the head was read.
    let until = Instant::now() + limits.body_deadline;
    let body = match read_body(stream, leftover, declared, until) {
        Ok(body) => body,
        Err(refusal) => return Response::refusal(&refusal),
    };
    let Ok(body) = String::from_utf8(body) else {
        // The only bytes this server reads are JSON, which is UTF-8 by definition.
        return Response::refusal(&Refusal::Body);
    };
    access.act(peer, head, &body)
}

/// Read exactly `declared` bytes of body, bounded by the ONE deadline `until`.
///
/// `leftover` is what the head's own read already took out of the socket: a client
/// that writes its head and its body in one go must not lose the body to a second
/// read. A stream that ends before the declared length is [`Refusal::Malformed`]
/// (400) and never a half body; a stream that stops arriving is
/// [`Refusal::Timeout`] (408).
fn read_body(
    stream: &mut TcpStream,
    leftover: &[u8],
    declared: usize,
    until: Instant,
) -> Result<Vec<u8>, Refusal> {
    let mut body = Vec::with_capacity(declared);
    let taken = leftover.len().min(declared);
    body.extend_from_slice(&leftover[..taken]);
    let mut chunk = [0u8; READ_CHUNK];

    while body.len() < declared {
        let remaining = remaining_until(until);
        if remaining.is_zero() {
            return Err(Refusal::Timeout);
        }
        if stream.set_read_timeout(Some(remaining)).is_err() {
            return Err(Refusal::Malformed);
        }
        let room = (declared - body.len()).min(chunk.len());
        match stream.read(&mut chunk[..room]) {
            Ok(0) => return Err(Refusal::Malformed),
            Ok(read) => body.extend_from_slice(&chunk[..read]),
            Err(error) if is_timeout(&error) => return Err(Refusal::Timeout),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(Refusal::Malformed),
        }
    }
    Ok(body)
}

/// Serve one admitted stream (phone-access S4): the head, the snapshot of this
/// moment, then every change until the stream closes.
///
/// The close is always a close, never a pause: a stream that fell behind
/// (`Next::Closed`), or whose client stopped reading (`WRITE_DEADLINE`), is closed
/// and the client reconnects for a fresh snapshot. A topic that stops existing - a
/// chat that was closed - ends its stream the same way, so the reconnect gets the
/// 404 that says the chat is gone.
fn stream_live(
    mut socket: TcpStream,
    head: &Head,
    route: Route,
    access: &Access,
    stop: &AtomicBool,
) {
    let Some(topic) = route.topic() else {
        return;
    };
    let _ = socket.set_write_timeout(Some(WRITE_DEADLINE));
    let opened = access.live().open(&topic);
    let Some(initial) = opened.initial else {
        // Nothing by that id: the same 404 an unknown route is answered with.
        respond(&mut socket, &Response::not_found().bytes(), LINGER);
        return;
    };
    if socket
        .write_all(&Response::event_stream().head_bytes())
        .is_err()
    {
        return;
    }
    // A `HEAD` asks for the head alone, exactly as it does on every other route.
    if head.method() == "HEAD" {
        let _ = socket.shutdown(Shutdown::Write);
        consume(&mut socket, LINGER);
        return;
    }
    if write_event(&mut socket, &initial).is_err() {
        return;
    }

    let mut stream = opened.stream;
    let mut keep_alive_at = Instant::now() + access.limits().keep_alive;
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let wait = STREAM_POLL.min(remaining_until(keep_alive_at));
        match stream.next(wait) {
            Next::Snapshot(published) => {
                if write_event(&mut socket, &published).is_err() {
                    return;
                }
            }
            // Nothing changed: the periodic tick below is the only thing written.
            Next::Idle => {}
            Next::Closed => break,
        }
        if Instant::now() >= keep_alive_at {
            if write_idle(&mut socket).is_err() {
                return;
            }
            keep_alive_at = Instant::now() + access.limits().keep_alive;
        }
    }
    let _ = socket.flush();
    let _ = socket.shutdown(Shutdown::Both);
}

/// One SSE event: the snapshot's JSON on one unnamed `data:` event.
///
/// One line is not a guess: serde escapes every newline a string holds, so a
/// serialized snapshot can contain none of its own, and the framing stays a
/// prefix and a terminator.
fn write_event(socket: &mut TcpStream, published: &Published) -> std::io::Result<()> {
    socket.write_all(b"data: ")?;
    socket.write_all(published.body.as_bytes())?;
    socket.write_all(b"\n\n")
}

/// One idle tick: the `: keep-alive` comment first (existing readers and tests
/// still see the block they always did), then the named [`PING_EVENT`] the phone's
/// watchdog listens for. The comment costs one short line every fifteen seconds and
/// keeps every pre-watchdog client's stream identical; the `ping` is what makes a
/// silent stream observable to `EventSource` at all.
fn write_idle(socket: &mut TcpStream) -> std::io::Result<()> {
    socket.write_all(b": keep-alive\n\n")?;
    socket.write_all(PING_EVENT)
}

/// Write one answer and close the connection the polite way: the sending side is
/// shut first so the client sees the whole answer's end, then whatever it is still
/// sending is discarded for a moment. Closing on top of unread bytes is how an
/// answer already written reaches the wire as a reset instead.
fn respond(stream: &mut TcpStream, answer: &[u8], budget: Duration) {
    let _ = stream.write_all(answer);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);
    consume(stream, budget);
}

/// Discard whatever the client is still sending, for `budget` at most: one budget
/// for the whole close, because a client that keeps dribbling bytes must not keep
/// the slot it no longer needs.
fn consume(stream: &mut TcpStream, budget: Duration) {
    let until = Instant::now() + budget;
    let mut sink = [0u8; READ_CHUNK];
    let mut left = LINGER_BYTES;
    while left > 0 {
        let remaining = remaining_until(until);
        if remaining.is_zero() || stream.set_read_timeout(Some(remaining)).is_err() {
            return;
        }
        match stream.read(&mut sink[..left.min(READ_CHUNK)]) {
            Ok(0) | Err(_) => return,
            Ok(read) => left -= read,
        }
    }
}

/// Read one whole request head out of `stream`, bounded by
/// [`Limits::max_head_bytes`] and by the ONE deadline `until` that the whole
/// connection shares.
fn read_head(
    stream: &mut TcpStream,
    limits: &Limits,
    until: Instant,
) -> Result<(Head, Vec<u8>), Refusal> {
    let mut head = Vec::with_capacity(READ_CHUNK.min(limits.max_head_bytes));
    let mut chunk = [0u8; READ_CHUNK];

    loop {
        if let Some((parsed, used)) = parse_head(&head, limits)? {
            // Whatever the client sent after its head is the beginning of its body
            // and is handed on rather than read again (T4: one request, one
            // connection, and the body arrives in the same write as often as not).
            let rest = head.split_off(used);
            return Ok((parsed, rest));
        }
        if head.len() >= limits.max_head_bytes {
            return Err(Refusal::HeadTooLarge);
        }
        // The budget is the connection's, not this read's: a client that sends one
        // byte just inside every timeout spends the same budget a silent one does.
        let remaining = remaining_until(until);
        if remaining.is_zero() {
            return Err(Refusal::Timeout);
        }
        if stream.set_read_timeout(Some(remaining)).is_err() {
            return Err(Refusal::Malformed);
        }
        let room = (limits.max_head_bytes - head.len()).min(chunk.len());
        match stream.read(&mut chunk[..room]) {
            Ok(0) => return Err(Refusal::Malformed),
            Ok(read) => head.extend_from_slice(&chunk[..read]),
            Err(error) if is_timeout(&error) => return Err(Refusal::Timeout),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(Refusal::Malformed),
        }
    }
}

/// What is left of the budget that ends at `until`, zero once it is spent.
fn remaining_until(until: Instant) -> Duration {
    until.saturating_duration_since(Instant::now())
}

/// Whether a read failed because its deadline passed. A socket timeout is
/// reported as `WouldBlock` on one platform and `TimedOut` on another.
fn is_timeout(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Wait for a stream thread to end, up to `budget`. A stream that is blocked
/// writing to a client which stopped reading is closed by its OWN write deadline,
/// and the switch that is stopping must not wait for that: the handle is dropped,
/// which detaches the thread, and it ends at its next deadline.
fn join_within(handle: JoinHandle<()>, budget: Duration) {
    let until = Instant::now() + budget;
    while !handle.is_finished() {
        if Instant::now() >= until {
            return;
        }
        thread::sleep(ACCEPT_POLL);
    }
    let _ = handle.join();
}

/// One occupied connection slot, released when the connection's thread ends,
/// however it ends.
struct Slot(Arc<AtomicUsize>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// switch from working.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::{Config, Limits, Server};
    use crate::phone::access::Access;
    use crate::phone::live::Live;
    use crate::phone::prefix::PrefixStore;
    use crate::phone::tailnet::{Tailnet, TailnetFacts};
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpStream};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    const DNS: &str = "desk.tail1234.ts.net";
    const OWNER: &str = "owner@example.com";

    struct Answering;

    impl Tailnet for Answering {
        fn facts(&self) -> Result<TailnetFacts, String> {
            Ok(TailnetFacts {
                dns_name: DNS.to_owned(),
                login: OWNER.to_owned(),
            })
        }
    }

    #[test]
    fn an_idle_stream_tick_writes_the_named_ping_event() {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
        let secret = prefix.current();
        let live = Arc::new(Live::new());
        live.arm(Arc::new(|_| Some("{}".to_owned())));
        let limits = Limits {
            keep_alive: Duration::from_millis(40),
            ..Limits::default()
        };
        let access = Arc::new(Access::with_live(
            Arc::clone(&live),
            Arc::new(Answering),
            prefix,
            limits,
        ));
        let server = Server::start(Config { port: 0, limits }, access).expect("the server starts");
        let port = server
            .addresses()
            .into_iter()
            .find(|address| address.is_ipv4())
            .expect("the IPv4 loopback is bound")
            .port();
        let mut socket =
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("the server listens");
        let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
        let request = format!(
            "GET /{secret}/api/inbox HTTP/1.1\r\nHost: {DNS}\r\nTailscale-User-Login: {OWNER}\r\nConnection: close\r\n\r\n"
        );
        socket
            .write_all(request.as_bytes())
            .expect("the request is writable");

        let ping = b"event: ping\ndata: {}\n\n";
        let mut seen = Vec::new();
        let mut chunk = [0u8; 1024];
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            match socket.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    seen.extend_from_slice(&chunk[..read]);
                    if seen.windows(ping.len()).any(|window| window == ping) {
                        break;
                    }
                }
                Err(_) => break,
            }
        }

        assert!(
            seen.windows(b"data: {}".len())
                .any(|window| window == b"data: {}"),
            "the stream starts with its unnamed snapshot: {:?}",
            String::from_utf8_lossy(&seen)
        );
        assert!(
            seen.windows(ping.len()).any(|window| window == ping),
            "an idle tick writes the named ping event: {:?}",
            String::from_utf8_lossy(&seen)
        );

        server.stop();
    }
}
