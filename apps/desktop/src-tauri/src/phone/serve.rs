//! Whether this server's access is already published on the user's tailnet
//! (phone-access L7, S2), read from `tailscale serve status --json` and nowhere
//! else.
//!
//! `tailscale serve` itself is the USER's step, run once with the line Settings
//! prints (S2). This module only READS, and only to answer the one question the
//! approved artboard's third state asks: are the setup steps still needed? Once
//! a serve entry proxies this server's port at this server's secret prefix the
//! access IS published, so the section draws the address and folds the steps
//! under "Ver cómo se configuró"; rotating the prefix makes the old entry stop
//! matching, and the steps come back (L7).
//!
//! The document the installed CLI (1.106.4) writes, read-only on the maintainer's
//! Windows machine while this fix was written, after the app's own line
//! `tailscale serve --bg http://127.0.0.1:47480/<prefix>`:
//!
//! ```json
//! {
//!   "TCP": { "443": { "HTTPS": true } },
//!   "Web": {
//!     "desk.tail1234.ts.net:443": {
//!       "Handlers": {
//!         "/": { "Proxy": "http://127.0.0.1:47480/<prefix>" }
//!       }
//!     }
//!   }
//! }
//! ```
//!
//! `Web` is keyed by `<machine>:<port>`, each section's `Handlers` by the MOUNT a
//! browser asks for - normally `/`, the root - and each handler either a `Proxy`
//! whose TARGET carries the secret prefix as its path, or a `Text` / `Path` body
//! this app never published. **The prefix is the proxy's path, not the handler's
//! key**: Tailscale mounts the root and hands the path it names to the server,
//! which is why the phone opens the root address and the server still sees the
//! secret. The host is not compared: the document is the serve config of THIS
//! machine, so a proxy to this port at this prefix is this server's access
//! whatever MagicDNS name it was published under.
//!
//! The read is TIME-BOXED like the status read the admission already makes
//! ([`TIMEOUT`]), and the budget covers the WHOLE read: the process AND the pipe its
//! answer arrives on. A hung `tailscaled` is a refusal, never a section that never
//! answers; the child is killed and reaped when it outlives its deadline; and a
//! descendant that keeps the stdout pipe open after the CLI exits is refused the
//! same way instead of holding the read (L9's F2).

use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// One serve entry that proxies something: the mount a browser asks for, and the
/// target URL the CLI will hand that request to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeEntry {
    /// The MOUNT, exactly as the CLI reports it: `/` for the root, `/phone/` for
    /// a sub-mount.
    pub path: String,
    /// The target, whose path is what this app matches: `http://127.0.0.1:47480/<prefix>`,
    /// `http+insecure://localhost:3000/<prefix>`.
    pub proxy: String,
}

/// Everything one `tailscale serve status --json` document serves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServeStatus {
    entries: Vec<ServeEntry>,
}

impl ServeStatus {
    /// The entries the document holds, in the order the CLI lists them.
    pub fn entries(&self) -> &[ServeEntry] {
        &self.entries
    }

    /// Whether any entry publishes THIS server: a loopback target of `port` whose
    /// own path is the secret prefix, whatever mount it is reached through.
    ///
    /// Both halves must hold, which is what makes a rotation flip the answer: the
    /// port stays the same, so only the proxy's path stops matching (L7).
    pub fn publishes(&self, port: u16, prefix: &str) -> bool {
        !prefix.is_empty()
            && self.entries.iter().any(|entry| {
                path_is(proxy_path(&entry.proxy), prefix) && proxies_loopback(&entry.proxy, port)
            })
    }
}

/// Where the serve status comes from. A read that does not answer is the `Err`,
/// worded for the user.
pub trait ServeRead: Send + Sync + 'static {
    /// What this machine serves right now.
    fn read(&self) -> Result<ServeStatus, String>;
}

/// How long `tailscale serve status --json` has to answer, the process included:
/// the same bound the tailnet facts read keeps.
pub const TIMEOUT: Duration = Duration::from_secs(3);

/// How often the child is looked at while it runs.
const POLL: Duration = Duration::from_millis(10);

/// The real read: `tailscale serve status --json`, and never the `serve` command
/// without `status` - this app publishes nothing by itself (S2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliServe {
    program: String,
    deadline: Duration,
}

impl CliServe {
    /// The CLI this app calls: `tailscale`, from this process's PATH.
    pub fn new() -> Self {
        Self::with_program("tailscale")
    }

    /// The same read from another program name. Nothing ships with anything but
    /// [`new`](CliServe::new); the parameter exists so a test can prove what a
    /// missing CLI says without uninstalling anything.
    pub fn with_program(program: &str) -> Self {
        Self {
            program: program.to_owned(),
            deadline: TIMEOUT,
        }
    }

    /// The same read with another deadline, so a test can witness the kill
    /// without waiting the shipped three seconds.
    pub fn with_deadline(mut self, deadline: Duration) -> Self {
        self.deadline = deadline;
        self
    }

    /// Run the CLI and answer what it printed.
    ///
    /// The answer is read on a thread of its own: a document big enough to fill
    /// the pipe would otherwise keep the child from ever exiting, and the deadline
    /// would be blamed for a read that was only waiting for us. That thread hands
    /// its answer over a channel, so the wait for it is the SAME budget as the wait
    /// for the child: a descendant holding the pipe open is not an answer either.
    fn run(&self) -> Result<Vec<u8>, String> {
        let mut command = Command::new(&self.program);
        command
            .args(["serve", "status", "--json"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // A background read: it must never flash a console window over the app
        // (Windows only, a no-op elsewhere).
        crate::settings::without_console(&mut command);

        let mut child = command.spawn().map_err(|_error| no_cli())?;
        let stdout = child.stdout.take();
        let (finished, answer) = mpsc::channel();
        thread::spawn(move || {
            let mut read = Vec::new();
            if let Some(mut stdout) = stdout {
                let _ = stdout.read_to_end(&mut read);
            }
            // The receiver may be long gone: the budget was spent and the section
            // was answered without this read.
            let _ = finished.send(read);
        });

        let until = Instant::now() + self.deadline;
        let status = wait_within(&mut child, until)?;
        // Only a CLI that exited is read, and only for what is LEFT of the one
        // deadline: joining a reader whose pipe a killed process's descendant still
        // holds would give back the wait the deadline exists to refuse.
        let answer = answer
            .recv_timeout(remaining_until(until))
            .map_err(|_error| no_answer())?;
        if !status.success() {
            return Err(no_answer());
        }
        Ok(answer)
    }
}

impl Default for CliServe {
    fn default() -> Self {
        Self::new()
    }
}

impl ServeRead for CliServe {
    fn read(&self) -> Result<ServeStatus, String> {
        let output = self.run()?;
        parse_serve_status(&String::from_utf8_lossy(&output))
    }
}

/// Wait for `child` to exit, for at most the budget that ends at `until`. A child
/// that outlives it is killed and reaped before the failure is answered.
fn wait_within(child: &mut Child, until: Instant) -> Result<ExitStatus, String> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if Instant::now() >= until {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(no_answer());
                }
                thread::sleep(POLL);
            }
            Err(_error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(no_answer());
            }
        }
    }
}

/// What is left of the budget that ends at `until`, zero once it is spent.
fn remaining_until(until: Instant) -> Duration {
    until.saturating_duration_since(Instant::now())
}

/// The serve entries out of one `tailscale serve status --json` document.
///
/// Pure, so every shape is pinned without a CLI. A machine that serves nothing
/// answers `{}`, a document with an empty `Web`, or `null`, and all three are an
/// empty [`ServeStatus`] rather than a refusal: nothing published is the state
/// the setup steps are for.
pub fn parse_serve_status(json: &str) -> Result<ServeStatus, String> {
    let document: serde_json::Value = serde_json::from_str(json).map_err(|_error| cannot_read())?;
    if document.is_null() {
        return Ok(ServeStatus::default());
    }
    let object = document.as_object().ok_or_else(cannot_read)?;
    let Some(web) = object.get("Web") else {
        return Ok(ServeStatus::default());
    };
    let web = web.as_object().ok_or_else(cannot_read)?;

    let mut entries = Vec::new();
    for section in web.values() {
        let Some(handlers) = section
            .get("Handlers")
            .and_then(serde_json::Value::as_object)
        else {
            continue;
        };
        for (path, handler) in handlers {
            // A handler that serves its own body (`Text`, `Path`) proxies
            // nothing, so it publishes no server of ours.
            let Some(proxy) = handler.get("Proxy").and_then(serde_json::Value::as_str) else {
                continue;
            };
            entries.push(ServeEntry {
                path: path.clone(),
                proxy: proxy.to_owned(),
            });
        }
    }
    Ok(ServeStatus { entries })
}

/// Whether `path` is the secret prefix's path, with or without the trailing
/// slash the serve line's own spelling decides.
fn path_is(path: &str, prefix: &str) -> bool {
    path.trim_end_matches('/') == format!("/{prefix}")
}

/// The path of one `Proxy` target: `/` and everything after the authority, or
/// the empty string when the target names no path at all.
fn proxy_path(proxy: &str) -> &str {
    let target = target_of(proxy);
    match target.find('/') {
        Some(at) => &target[at..],
        None => "",
    }
}

/// The target one `Proxy` names with its scheme stripped.
fn target_of(proxy: &str) -> &str {
    proxy
        .split_once("://")
        .map_or(proxy, |(_scheme, rest)| rest)
}

/// Whether `proxy` targets a loopback name of `port`.
///
/// The target's path is not the port's business (it is the prefix's, matched by
/// [`path_is`]); anything that is not loopback is not this app's server, which S2
/// binds to `127.0.0.1` and `[::1]` only.
fn proxies_loopback(proxy: &str, port: u16) -> bool {
    let target = target_of(proxy);
    let authority = target.split('/').next().unwrap_or(target);
    // Userinfo never appears in a serve target, but an address must not be read
    // as one if it does.
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    match split_authority(authority) {
        Some((host, Some(named))) => named == port && is_loopback(host),
        _ => false,
    }
}

/// The host and the port of one URL authority, the port being optional.
fn split_authority(authority: &str) -> Option<(&str, Option<u16>)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        return Some((host, port_of(after)));
    }
    match authority.rsplit_once(':') {
        Some((host, port)) => Some((host, Some(port.parse::<u16>().ok()?))),
        None => Some((authority, None)),
    }
}

/// The port a URL authority names after its host, `None` when there is none.
fn port_of(after: &str) -> Option<u16> {
    after.strip_prefix(':')?.parse::<u16>().ok()
}

/// Whether `host` is one of the loopback names this server binds.
fn is_loopback(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

/// Why nothing could be read: the CLI printed no document this app recognizes.
fn cannot_read() -> String {
    "phone access could not read what Tailscale serves: `tailscale serve status --json` printed no document"
        .to_owned()
}

/// Why nothing could be read when the CLI does not answer: a hung `tailscaled`,
/// a refusal, an error.
fn no_answer() -> String {
    "phone access could not read what Tailscale serves: tailscale did not answer".to_owned()
}

/// Why nothing could be read when the CLI cannot be run at all.
fn no_cli() -> String {
    "phone access needs Tailscale on this computer: the `tailscale` command could not be run"
        .to_owned()
}
