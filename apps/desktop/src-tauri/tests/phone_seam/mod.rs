//! The fixtures the phone-access tests share (S2, S3): the tailnet facts a test
//! answers for, the request text a browser would send, and the one loopback
//! socket helper.
//!
//! No real `tailscale` run, no port of the shipped [`PORT`] and no Tauri window
//! is ever part of these tests: the tailnet is a fake behind the trait, and each
//! server test binds a port the operating system just said was free.
//!
//! [`PORT`]: gentle_desk_lib::phone::PORT
#![allow(dead_code)] // each test binary uses one part of it

use std::io::{Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gentle_desk_lib::phone::{
    parse_head, parse_serve_status, Head, Limits, PrefixStore, ServeRead, ServeStatus, Tailnet,
    TailnetFacts,
};

/// The tailnet owner `tailscale status --json` reports on this machine.
pub const OWNER: &str = "owner@example.com";

/// This machine's MagicDNS name, as the CLI's `Self.DNSName` carries it minus the
/// trailing dot L6 saw arrive in `Host`.
pub const DNS: &str = "desk.tail1234.ts.net";

/// One 64-hex secret prefix, for the rules that are about the prefix's shape.
pub const PREFIX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// How long one socket read of a test may wait.
pub const READ: Duration = Duration::from_secs(5);

/// What `tailscale status --json` would answer, as the trait's seam: a test names
/// the facts, or the reason the read fails, and the counter proves the cache.
///
/// The answer is behind a lock since T1b: a "Volver a comprobar" test changes
/// what the machine reports between two reads (Tailscale installed, the tailnet
/// joined), and that is the whole point of reading again.
pub struct FakeTailnet {
    answer: std::sync::Mutex<Result<TailnetFacts, String>>,
    asked: AtomicUsize,
}

impl FakeTailnet {
    /// A machine on a tailnet owned by [`OWNER`], with [`DNS`] as its name.
    pub fn answering() -> Arc<Self> {
        Self::with(DNS, OWNER)
    }

    /// The same machine, named and owned as the test says.
    pub fn with(dns_name: &str, login: &str) -> Arc<Self> {
        Self::answering_with(Ok(TailnetFacts {
            dns_name: dns_name.to_owned(),
            login: login.to_owned(),
        }))
    }

    /// A machine whose facts cannot be read at all: no CLI, or a tagged node.
    pub fn failing(reason: &str) -> Arc<Self> {
        Self::answering_with(Err(reason.to_owned()))
    }

    /// The same fake over any answer, so a test can name the whole result.
    pub fn answering_with(answer: Result<TailnetFacts, String>) -> Arc<Self> {
        Arc::new(Self {
            answer: std::sync::Mutex::new(answer),
            asked: AtomicUsize::new(0),
        })
    }

    /// What the next read answers: the machine as it is NOW, which is what a
    /// re-read asks about.
    pub fn answer_now(&self, answer: Result<TailnetFacts, String>) {
        *self.answer.lock().unwrap() = answer;
    }

    /// How many times the facts were asked for.
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Tailnet for FakeTailnet {
    fn facts(&self) -> Result<TailnetFacts, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer.lock().unwrap().clone()
    }
}

/// What `tailscale serve status --json` would answer, as the trait's seam: a
/// test names what the machine publishes, or the reason the read fails, and the
/// counter proves a re-read really happened. Nothing here runs `tailscale serve`.
pub struct FakeServe {
    answer: std::sync::Mutex<Result<ServeStatus, String>>,
    asked: AtomicUsize,
}

impl FakeServe {
    /// The same fake over any answer.
    pub fn answering_with(answer: Result<ServeStatus, String>) -> Arc<Self> {
        Arc::new(Self {
            answer: std::sync::Mutex::new(answer),
            asked: AtomicUsize::new(0),
        })
    }

    /// A machine that publishes nothing, or one whose CLI cannot answer.
    pub fn failing(reason: &str) -> Arc<Self> {
        Self::answering_with(Err(reason.to_owned()))
    }

    /// What the next read answers: the serve config as it is NOW.
    pub fn answer_now(&self, answer: Result<ServeStatus, String>) {
        *self.answer.lock().unwrap() = answer;
    }

    /// How many times the serve status was asked for.
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl ServeRead for FakeServe {
    fn read(&self) -> Result<ServeStatus, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer.lock().unwrap().clone()
    }
}

/// One serve status that proxies `port` at `prefix`, read through the shipped
/// parser from a document of the real shape: `/` is the mount and the secret
/// prefix is the PROXY target's path.
pub fn serving(port: u16, prefix: &str) -> ServeStatus {
    parse_serve_status(&serve_document(&format!(
        r#""/": {{"Proxy": "http://127.0.0.1:{port}/{prefix}"}}"#
    )))
    .expect("the fixture is a serve status")
}

/// A whole `tailscale serve status --json` document over `handlers`, in the shape
/// the installed CLI writes.
pub fn serve_document(handlers: &str) -> String {
    format!(
        r#"{{"TCP":{{"443":{{"HTTPS":true}}}},"Web":{{"{DNS}:443":{{"Handlers":{{{handlers}}}}}}},"AllowFunnel":{{}}}}"#
    )
}

/// One request as a browser writes it, header order kept.
pub fn request(method: &str, path: &str, headers: &[(&str, &str)]) -> String {
    let mut out = format!("{method} {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str("\r\n");
    out
}

/// The head [`request`] writes, parsed with the shipped limits.
pub fn head_of(written: &str) -> Head {
    head_with(written, &Limits::default())
}

/// The head `written` holds, parsed with `limits`.
pub fn head_with(written: &str, limits: &Limits) -> Head {
    match parse_head(written.as_bytes(), limits) {
        Ok(Some((head, _used))) => head,
        other => panic!("the fixture head must parse as a whole head: {other:?}"),
    }
}

/// A secret prefix store the test owns, under `dir`.
pub fn store(dir: &Path) -> Arc<PrefixStore> {
    Arc::new(PrefixStore::open(dir).expect("the scratch folder takes a prefix"))
}

/// A port that is free on the IPv4 and the IPv6 loopback right now.
pub fn free_port() -> u16 {
    for _ in 0..32 {
        let Ok(four) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else {
            continue;
        };
        let port = four.local_addr().expect("a bound port has one").port();
        if TcpListener::bind((Ipv6Addr::LOCALHOST, port)).is_ok() {
            drop(four);
            return port;
        }
        drop(four);
    }
    panic!("the machine has no port free on both loopback addresses");
}

/// How many ports a harness tries when a bind loses a race to a sibling test.
pub const PORT_ATTEMPTS: usize = 5;

/// Whether `error` is the operating system refusing a bind because another
/// process holds the address (EADDRINUSE: `os error 98` on Unix, `os error
/// 10048` on Windows).
pub fn port_taken(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    error.contains("os error 10048")
        || error.contains("os error 98")
        || error.contains("address already in use")
        || error.contains("only one usage of each socket address")
}

/// Up to [`PORT_ATTEMPTS`] ports the operating system just said were free.
pub fn candidate_ports() -> impl Iterator<Item = u16> {
    (0..PORT_ATTEMPTS).map(|_| free_port())
}

/// Run `start` over `ports`, returning the first success with the port it bound.
/// A port-taken error moves on to the next candidate; any other error returns at
/// once.
pub fn start_on_ports<T>(
    ports: impl IntoIterator<Item = u16>,
    mut start: impl FnMut(u16) -> Result<T, String>,
) -> Result<(T, u16), String> {
    let mut last = None;
    for port in ports {
        match start(port) {
            Ok(value) => return Ok((value, port)),
            Err(error) if port_taken(&error) => last = Some((port, error)),
            Err(error) => return Err(error),
        }
    }
    Err(match last {
        Some((port, error)) => {
            format!("every candidate port was taken; last was 127.0.0.1:{port}: {error}")
        }
        None => "no candidate ports were offered".to_owned(),
    })
}

/// Run `start` on a fresh free port, retrying on another test taking the port
/// between the probe and the bind. Panics with the last error after
/// [`PORT_ATTEMPTS`] taken ports.
pub fn start_on_free_port<T>(mut start: impl FnMut(u16) -> Result<T, String>) -> (T, u16) {
    match start_on_ports(candidate_ports(), &mut start) {
        Ok(started) => started,
        Err(error) => panic!("the server could not start: {error}"),
    }
}

/// A port and the IPv4 loopback listener holding it: for tests that prove what
/// a taken port answers, with no window for a sibling test to take it first.
pub fn held_port() -> (u16, TcpListener) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .expect("the machine has a free IPv4 loopback port");
    let port = listener
        .local_addr()
        .expect("a bound listener has an address")
        .port();
    (port, listener)
}

/// One whole request over a fresh IPv4 loopback connection, answered to EOF.
pub fn ask(port: u16, written: &str) -> String {
    ask_at(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), written)
}

/// The same over the IPv6 loopback, which is the listener the phone's requests
/// would never reach but S2 requires all the same.
pub fn ask_v6(port: u16, written: &str) -> String {
    ask_at(SocketAddr::from((Ipv6Addr::LOCALHOST, port)), written)
}

/// `written` sent to `at`, with the answer read to EOF.
pub fn ask_at(at: SocketAddr, written: &str) -> String {
    let mut stream = TcpStream::connect(at).expect("the server listens");
    stream.set_read_timeout(Some(READ)).expect("a timeout");
    stream
        .write_all(written.as_bytes())
        .expect("the request is writable");
    let mut answer = Vec::new();
    stream
        .read_to_end(&mut answer)
        .expect("the answer is readable to its end");
    String::from_utf8(answer).expect("every answer of this server is UTF-8")
}

/// The status line's code, for the many tests that care about it alone.
pub fn status_of(answer: &str) -> u16 {
    answer
        .split("\r\n")
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or_else(|| panic!("`{answer}` starts with no status line"))
}

/// The body of one whole answer (everything after the empty line).
pub fn body_of(answer: &str) -> &str {
    answer
        .split_once("\r\n\r\n")
        .map(|(_head, body)| body)
        .unwrap_or_else(|| panic!("`{answer}` has no body"))
}

/// A program that ignores its arguments and takes far longer than the bridge
/// waits: the CLI a user meets when `tailscaled` is hung.
///
/// It is a script, so it is a real child process on every platform: a batch file
/// driven by `cmd` on Windows, a `sh` script elsewhere.
pub fn slow_program(dir: &Path) -> PathBuf {
    #[cfg(windows)]
    let path = dir.join("slow-tailscale.bat");
    #[cfg(unix)]
    let path = dir.join("slow-tailscale.sh");
    #[cfg(windows)]
    const SCRIPT: &str = "@echo off\r\nping -n 6 127.0.0.1 > nul\r\n";
    #[cfg(unix)]
    const SCRIPT: &str = "#!/bin/sh\nsleep 5\n";

    script_program(&path, SCRIPT)
}

/// A program that prints `document` and exits 0: the healthy CLI, which answers
/// inside any deadline the bridge keeps.
pub fn document_program(dir: &Path, document: &str) -> PathBuf {
    #[cfg(windows)]
    let path = dir.join("answering-tailscale.bat");
    #[cfg(unix)]
    let path = dir.join("answering-tailscale.sh");
    #[cfg(windows)]
    let script = format!("@echo off\r\necho {document}\r\nexit /b 0\r\n");
    #[cfg(unix)]
    let script = format!("#!/bin/sh\nprintf '%s\\n' '{document}'\nexit 0\n");

    script_program(&path, &script)
}

/// A program that prints a whole Tailscale document, exits 0, and leaves a
/// descendant of its own holding the stdout pipe open: what a CLI whose helper
/// process outlives it looks like from the read (L9's F2).
///
/// The descendant writes nothing: it inherits the pipe and keeps it open far
/// longer than any deadline of the bridge, which is exactly the wait the read
/// must not enter.
#[cfg(windows)]
pub fn pipe_holding_program(dir: &Path) -> PathBuf {
    let path = dir.join("pipe-holding-tailscale.bat");
    // `start /b` launches the descendant and returns: the batch exits 0 at once,
    // and the descendant holds the inherited pipe for its own lifetime.
    let script = format!(
        "@echo off\r\necho {}\r\nstart /b ping -n 8 127.0.0.1 >nul 2>&1\r\nexit /b 0\r\n",
        status_document()
    );
    script_program(&path, &script)
}

/// The same on Unix: the document is printed, the shell exits, and the
/// backgrounded child keeps the pipe open.
#[cfg(unix)]
pub fn pipe_holding_program(dir: &Path) -> PathBuf {
    let path = dir.join("pipe-holding-tailscale.sh");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' '{}'\nsleep 8 &\nexit 0\n",
        status_document()
    );
    script_program(&path, &script)
}

/// One whole `tailscale status --json` document, in the shape the CLI writes it.
pub fn status_document() -> String {
    r#"{"Self": {"DNSName": "desk.tail1234.ts.net.", "UserID": 7}, "User": {"7": {"LoginName": "owner@example.com"}}}"#
        .to_owned()
}

/// Write `script` at `path` and make it executable where that means something.
fn script_program(path: &Path, script: &str) -> PathBuf {
    std::fs::write(path, script).expect("the scratch program");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path).expect("the program").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(path, permissions).expect("an executable program");
    }
    path.to_path_buf()
}
