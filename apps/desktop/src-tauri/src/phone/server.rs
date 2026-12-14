//! The loopback server itself (phone-access S2): `127.0.0.1` on one port, and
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
//! [`ACCEPT_POLL`] and exit, dropping their listeners, and [`Server::stop`] joins
//! both before it returns — so when it returns the port is free and a test can bind
//! it again. A connection already accepted finishes on its own, bounded by the
//! deadline it was given.
//!
//! Requests never share a connection: the server answers one head and closes. That
//! is one more bound (no keep-alive state) and one less thing to get wrong. The
//! status codes of the bounds are [`Refusal`]'s: 431 for a head over the bound or
//! too many headers, 408 for a head that does not finish inside the deadline, 411
//! and 413 for a body's length, 415 for a body that is not JSON, 400 for bytes that
//! are not HTTP, and 503 when every connection slot is taken.
//!
//! Every deadline here is a budget for the WHOLE connection, counted from the
//! moment it was accepted, never one timeout per read: a client that sends one byte
//! just inside each read's timeout would otherwise keep its slot for as long as it
//! liked, and sixteen of them would deny the phone (L9's slowloris). Both the head's
//! read and the polite close compute what is LEFT of their budget before each read
//! and stop when it is spent.
//!
//! Nothing of this slice READS a body: `api/ping` is answered from the head alone,
//! so a body is bounded before anything would ever allocate one (411, 413) and
//! then discarded by the close. The one read deadline is the head's; the brief
//! read after an answer is the polite close, not a body read.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::access::Access;
use super::head::{parse_head, Head};
use super::refusal::Refusal;
use super::response::Response;

/// The one port the bridge ever uses, and the one the Settings switch prints in
/// the `tailscale serve --bg http://127.0.0.1:<port>/<prefix>` line.
pub const PORT: u16 = 47480;

/// How large a request head may be, request line and headers together.
pub const MAX_HEAD_BYTES: usize = 8 * 1024;

/// How many headers one request may carry.
pub const MAX_HEADERS: usize = 64;

/// How large a declared body may be. Nothing of this slice reads a body; the bound
/// is what keeps a `Content-Length` from naming a buffer this app would have to
/// allocate one day.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

/// How many connections may be open at once.
pub const MAX_CONNECTIONS: usize = 16;

/// How long a client has to finish sending its head, counted from the moment the
/// connection was accepted: ONE budget for the whole head, not one per read.
pub const HEAD_DEADLINE: Duration = Duration::from_secs(10);

/// How often an accept thread looks at the stop flag. Small enough that turning
/// the switch off closes the port at once, large enough to cost nothing while on.
const ACCEPT_POLL: Duration = Duration::from_millis(10);

/// One read of a request.
const READ_CHUNK: usize = 1024;

/// How long one response write may take before the client is given up on.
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
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_head_bytes: MAX_HEAD_BYTES,
            max_headers: MAX_HEADERS,
            max_body_bytes: MAX_BODY_BYTES,
            max_connections: MAX_CONNECTIONS,
            head_deadline: HEAD_DEADLINE,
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

/// One running bridge: the two listeners' threads, and what they share.
///
/// Dropping it stops it exactly as [`stop`](Server::stop) does, so a start that
/// fails later in its caller can never leave a port open.
#[derive(Debug)]
pub struct Server {
    port: u16,
    addresses: Vec<SocketAddr>,
    stop: Arc<AtomicBool>,
    accept: Vec<JoinHandle<()>>,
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
        let mut addresses = Vec::with_capacity(listeners.len());
        let mut accept = Vec::with_capacity(listeners.len());

        for listener in listeners {
            addresses.push(listener.local_addr().map_err(|error| {
                format!("the phone bridge could not read its own address: {error}")
            })?);
            let access = Arc::clone(&access);
            let stop = Arc::clone(&stop);
            let active = Arc::clone(&active);
            accept.push(thread::spawn(move || {
                accept_loop(listener, &access, &stop, &active)
            }));
        }

        Ok(Self {
            port: config.port,
            addresses,
            stop,
            accept,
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

    /// Turn the switch off: stop accepting, close both listeners, and return once
    /// the port is free again.
    pub fn stop(mut self) {
        self.shutdown();
    }

    /// Signal the accept threads and wait for them to drop their listeners.
    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        for handle in self.accept.drain(..) {
            let _ = handle.join();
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
                let active = Arc::clone(active);
                thread::spawn(move || {
                    let _slot = Slot(active);
                    serve(stream, peer.ip(), &access);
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

/// Answer one connection: read its head, judge it, write the answer, close.
fn serve(mut stream: TcpStream, peer: IpAddr, access: &Access) {
    let limits = access.limits();
    // The head's one budget, fixed now and never re-armed: every read below waits
    // only what is left of it.
    let head_until = Instant::now() + limits.head_deadline;
    let _ = stream.set_write_timeout(Some(WRITE_DEADLINE));

    let answer = match read_head(&mut stream, &limits, head_until) {
        Ok(head) => access.answer(peer, &head),
        Err(refusal) => Response::refusal(&refusal),
    };

    respond(&mut stream, &answer.bytes(), LINGER);
}

/// Write one answer and close the connection the polite way: the sending side is
/// shut first so the client sees the whole answer's end, then whatever it is still
/// sending is discarded for a moment. Closing on top of unread bytes is how an
/// answer already written reaches the wire as a reset instead.
fn respond(stream: &mut TcpStream, answer: &[u8], budget: Duration) {
    let _ = stream.write_all(answer);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);
    // One budget for the whole close: a client that keeps dribbling bytes must not
    // keep the slot it no longer needs, so each read waits only what is left.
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
fn read_head(stream: &mut TcpStream, limits: &Limits, until: Instant) -> Result<Head, Refusal> {
    let mut head = Vec::with_capacity(READ_CHUNK.min(limits.max_head_bytes));
    let mut chunk = [0u8; READ_CHUNK];

    loop {
        if let Some((parsed, _used)) = parse_head(&head, limits)? {
            return Ok(parsed);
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

/// One occupied connection slot, released when the connection's thread ends,
/// however it ends.
struct Slot(Arc<AtomicUsize>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
