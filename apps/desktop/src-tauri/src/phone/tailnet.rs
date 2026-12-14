//! The two facts the bridge needs from Tailscale, read from its CLI and nowhere
//! else (phone-access S3): this machine's MagicDNS name, and the login of the
//! tailnet's owner.
//!
//! The app never drives Tailscale: `tailscale serve` is the user's own step (S2),
//! and the one thing this module does is read `tailscale status --json` — the same
//! document the Tailscale app shows. The seam is a trait so every test answers
//! for a machine without a tailnet, and so the CLI can be replaced by a
//! recording fake later without touching the admission rules.
//!
//! Three reads refuse everything, each with the reason the user can act on:
//!
//! - the CLI is not there (Tailscale is not installed, or not on this process's
//!   PATH) — [`no_cli`];
//! - the CLI does not answer: it outlived [`TIMEOUT`], exited non-zero or failed
//!   to run — [`no_answer`];
//! - the machine is a tagged node — it has no user, so there is no owner a
//!   `Tailscale-User-Login` could equal — or the user it names is not in the
//!   document's own `User` map.
//!
//! The read is TIME-BOXED ([`TIMEOUT`]), and the budget covers the WHOLE read: the
//! process AND the pipe its answer arrives on. A hung `tailscaled` must not hold a
//! request open, so the child is spawned, polled, and killed and reaped when it
//! outlives its deadline; and a CLI that exits while a descendant of it keeps the
//! stdout pipe open must not either, so the answer is collected through a channel
//! with what is left of the same deadline and the refusal is answered without
//! waiting for that pipe. Either way the answer is the same clear 503 reason a
//! missing CLI gets, not a request that never returns.
//!
//! Nothing here is cached: [`Access`](super::Access) owns the re-read interval, so
//! this type stays a plain read and a test can call it as often as it likes.

use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// The facts of one machine, as the CLI reports them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailnetFacts {
    /// This machine's MagicDNS name, without the trailing dot a DNS name carries:
    /// `desk.tail1234.ts.net`. This is the `Host` a browser on the phone sends.
    pub dns_name: String,
    /// The tailnet owner's login (`owner@example.com`), which every request's
    /// `Tailscale-User-Login` must equal.
    pub login: String,
}

/// Where the facts come from. A read that does not answer is the `Err`, worded for
/// the user: it is shown to whoever opens the address.
pub trait Tailnet: Send + Sync + 'static {
    /// The facts of this machine right now.
    fn facts(&self) -> Result<TailnetFacts, String>;
}

/// How long `tailscale status --json` has to answer, the process included. Longer
/// than the CLI ever takes on a healthy machine, short enough that a hung one is
/// a refusal rather than a request nobody ever answers.
pub const TIMEOUT: Duration = Duration::from_secs(3);

/// How often the child is looked at while it runs.
const POLL: Duration = Duration::from_millis(10);

/// The real read: `tailscale status --json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliTailnet {
    program: String,
    deadline: Duration,
}

impl CliTailnet {
    /// The CLI this app calls: `tailscale`, from this process's PATH.
    pub fn new() -> Self {
        Self::with_program("tailscale")
    }

    /// The same read from another program name. Nothing ships with anything but
    /// [`new`](CliTailnet::new); the parameter exists so a test can prove what a
    /// missing CLI says without uninstalling anything.
    pub fn with_program(program: &str) -> Self {
        Self {
            program: program.to_owned(),
            deadline: TIMEOUT,
        }
    }

    /// The same read with another deadline. Nothing ships with anything but
    /// [`TIMEOUT`]; the setter exists so a test can witness the kill without
    /// waiting the shipped three seconds.
    pub fn with_deadline(mut self, deadline: Duration) -> Self {
        self.deadline = deadline;
        self
    }

    /// Run the CLI and answer what it printed.
    ///
    /// The child's answer is read on a thread of its own: a document big enough to
    /// fill the pipe would otherwise keep the child from ever exiting, and the
    /// deadline would be blamed for a read that was only waiting for us. That thread
    /// hands its answer over a channel, so the wait for it is the SAME budget as the
    /// wait for the child: a descendant holding the pipe open is not an answer either
    /// (L9's F2).
    fn run(&self) -> Result<Vec<u8>, String> {
        let mut command = Command::new(&self.program);
        command
            .args(["status", "--json"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // The read is a background read: it must never flash a console window over
        // the app (Windows only, a no-op elsewhere).
        crate::settings::without_console(&mut command);

        let mut child = command.spawn().map_err(|_error| no_cli())?;
        let stdout = child.stdout.take();
        let (finished, answer) = mpsc::channel();
        thread::spawn(move || {
            let mut read = Vec::new();
            if let Some(mut stdout) = stdout {
                let _ = stdout.read_to_end(&mut read);
            }
            // The receiver may be long gone: the budget was spent and the request
            // was answered without this read, which is the whole point.
            let _ = finished.send(read);
        });

        let until = Instant::now() + self.deadline;
        let status = wait_within(&mut child, until)?;
        // Only a CLI that exited is read, and only for what is LEFT of the one
        // deadline: a killed process's children may still hold the pipe open, and a
        // CLI whose descendant does outlives the answer it printed. Joining that read
        // would give back exactly the wait the deadline exists to refuse.
        let answer = answer
            .recv_timeout(remaining_until(until))
            .map_err(|_error| no_answer())?;
        if !status.success() {
            return Err(no_answer());
        }
        Ok(answer)
    }
}

impl Default for CliTailnet {
    fn default() -> Self {
        Self::new()
    }
}

impl Tailnet for CliTailnet {
    fn facts(&self) -> Result<TailnetFacts, String> {
        let output = self.run()?;
        parse_status(&String::from_utf8_lossy(&output))
    }
}

/// Wait for `child` to exit, for at most the budget that ends at `until`.
///
/// A child that outlives the budget is killed and reaped before the failure is
/// answered, so a hung `tailscaled` leaves no process behind the 503.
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

/// The MagicDNS name and the owner's login out of one `tailscale status --json`
/// document.
///
/// Pure, so the document shapes are pinned without a CLI: `Self.DNSName` (with its
/// trailing dot) and `Self.UserID` pointing into `User`'s `LoginName`.
pub fn parse_status(json: &str) -> Result<TailnetFacts, String> {
    let document: serde_json::Value = serde_json::from_str(json).map_err(|_error| {
        "phone access could not read Tailscale's answer: `tailscale status --json` printed no document"
            .to_owned()
    })?;

    let dns_name = document
        .pointer("/Self/DNSName")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if dns_name.is_empty() {
        return Err(
            "phone access needs this computer's MagicDNS name, and `tailscale status` reported none"
                .to_owned(),
        );
    }

    let user_id = document
        .pointer("/Self/UserID")
        .and_then(user_key)
        .ok_or_else(no_owner)?;
    let login = document
        .pointer(&format!("/User/{user_id}/LoginName"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    if login.is_empty() {
        return Err(no_owner());
    }

    Ok(TailnetFacts {
        dns_name,
        login: login.to_owned(),
    })
}

/// The user a `Self.UserID` names, as the key `User`'s map uses. `None` for a
/// missing id, a zero id (a tagged node, which has no user) or a value that is not
/// an id at all.
fn user_key(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Number(number) if number.as_u64().is_some_and(|id| id != 0) => {
            Some(number.to_string())
        }
        serde_json::Value::String(text) if !text.trim().is_empty() && text.trim() != "0" => {
            Some(text.trim().to_owned())
        }
        _ => None,
    }
}

/// Why nothing is served on a machine with nobody to compare against.
fn no_owner() -> String {
    "phone access needs a tailnet owned by you: Tailscale reports no owner for this computer"
        .to_owned()
}

/// Why nothing is served when the CLI does not answer: not installed is
/// [`no_cli`], and this is the rest — a hung `tailscaled`, a refusal, an error.
fn no_answer() -> String {
    "phone access needs Tailscale on this computer: tailscale did not answer".to_owned()
}

/// Why nothing is served when the CLI cannot be run at all. It names Tailscale and
/// not the program path, because that is what the user has to install.
fn no_cli() -> String {
    "phone access needs Tailscale on this computer: the `tailscale` command could not be run"
        .to_owned()
}
