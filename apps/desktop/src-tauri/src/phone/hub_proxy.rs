//! The hub's phone-facing machine routes (ADR 0006, T3): `GET api/machines`
//! and `api/m/<id>/...`, proxied to a paired agent over the tailnet with its
//! pairing token and a bounded deadline.
//!
//! The hub's own phone server keeps the same secret prefix, tailnet owner and
//! closed allowlist as always. Two new routes exist only for the hub role:
//!
//! - `GET api/machines` answers the paired machine list from the hub core's
//!   view model (`id`, `name`, `online`, `last_seen`) and nothing else: no
//!   path, base URL, secret prefix or token ever enters it.
//! - `api/m/<machine-id>/<rest>` resolves with [`gentle_hub::route`], then
//!   forwards the phone's method, `/hub/v1/<rest>` path and query, bounded body
//!   and the headers the agent's own admission requires to that machine's
//!   tailnet base URL. The forwarded request carries the machine's pairing
//!   token as `Authorization: Bearer <token>`, a bounded deadline, and is
//!   answered to the phone with the agent's status, content type and bounded
//!   body. The token, base URL and any OS error text never cross back.
//!
//! Unknown machine ids and malformed routes are the phone's same bare 404. A
//! known machine that is offline, unpaired or has no usable token answers a
//! fixed typed 503, a transport timeout a fixed typed 504, an over-sized answer
//! or a non-final status a fixed 502 (each with its own fixed line); none of
//! them names the machine, its URL or the error.
//!
//! Single-machine mode is simply a missing or empty `hub-machines.json`: the
//! directory is empty, `api/machines` answers `[]`, every machine route is an
//! unknown 404, and every existing phone route answers exactly as before.
//!
//! The production directory loads [`HUB_MACHINES_FILE`] from the phone state
//! folder (owner-only on Unix, strict schema, redacted `Debug`) and the
//! production forwarder uses the app's existing blocking reqwest/rustls stack
//! on the connection's own thread. Tests inject a [`HubDirectory`] and a
//! [`HubForwarder`] through [`HubProxy::new`] and never touch the network.

use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gentle_hub::time::{is_online, Timestamp};
use gentle_hub::{
    route, HubError, MachineId, MachineRegistry, MachineRow, PairingToken, TailnetUrl,
};
use serde::{Deserialize, Serialize};

use super::head::Head;
use super::hub_agent::HUB_PATH_PREFIX;
use super::prefix::{constant_time_eq, write_atomic};
use super::response::Response;

/// The longest display name the directory accepts.
const MAX_MACHINE_NAME_CHARS: usize = 80;

/// Serializes the read-modify-write mutations of every directory instance in
/// this process so two pairings cannot lose each other's write.
static MACHINE_MUTATIONS: Mutex<()> = Mutex::new(());

/// The owner-only file the hub's paired machine directory lives in, inside the
/// phone state folder beside the secret prefix and the agent token.
pub const HUB_MACHINES_FILE: &str = "hub-machines.json";

/// The only schema version this loader accepts.
pub const HUB_MACHINES_VERSION: u32 = 1;

/// The most machines one directory file may carry.
pub const MAX_HUB_MACHINES: usize = 64;

/// The largest directory file this loader reads.
pub const MAX_HUB_MACHINES_FILE_BYTES: usize = 256 * 1024;

/// How long one forwarded hub request may take, connection and body included.
pub const FORWARD_TIMEOUT: Duration = Duration::from_secs(10);

/// The most bytes of one agent's answer the hub relays to the phone.
pub const MAX_FORWARD_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// The fixed refusal of a known machine that cannot be called: offline, not
/// paired, or without a usable token.
pub const MACHINE_UNAVAILABLE_STATUS: u16 = 503;
pub const MACHINE_UNAVAILABLE_BODY: &str = "the machine is offline or not paired";

/// The fixed refusal when the agent did not answer inside the deadline.
pub const MACHINE_TIMEOUT_STATUS: u16 = 504;
pub const MACHINE_TIMEOUT_BODY: &str = "the machine did not answer in time";

/// The fixed refusal when the agent's answer is over this hub's body bound.
pub const MACHINE_RESPONSE_TOO_LARGE_STATUS: u16 = 502;
pub const MACHINE_RESPONSE_TOO_LARGE_BODY: &str =
    "the machine answered with more than this hub accepts";

/// The fixed refusal when the agent's answer carries a status that is not a
/// final HTTP status (an interim 1xx or a value outside 100..=599).
pub const MACHINE_INVALID_RESPONSE_STATUS: u16 = 502;
pub const MACHINE_INVALID_RESPONSE_BODY: &str = "the machine answered with an invalid status";

/// Why a directory mutation, list or probe was refused. `Display` carries a
/// fixed message: never a filesystem path, base URL or token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubMachinesError {
    /// The display name is empty, too long or carries a control character.
    InvalidName,
    /// The base URL is not an `https://` origin without a path.
    InvalidBaseUrl,
    /// The token is not 64 lowercase hex characters.
    InvalidToken,
    /// Another machine already carries this host.
    DuplicateHost,
    /// No machine carries this id.
    UnknownMachine,
    /// The directory already holds [`MAX_HUB_MACHINES`].
    TooManyMachines,
    /// The probe did not confirm the machine.
    ProbeFailed,
    /// The existing file is not the strict schema, not owner-only or not a
    /// bounded regular file; a mutation never overwrites it with an empty one.
    FileInvalid,
    /// The existing file could not be read.
    FileUnreadable,
    /// This directory has no state folder to persist to.
    StoreUnavailable,
    /// Writing the directory file failed.
    WriteFailed,
    /// The OS CSPRNG could not produce a machine id.
    RandomUnavailable,
}

impl HubMachinesError {
    /// The fixed English wording of this refusal.
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidName => "machine name is empty or invalid",
            Self::InvalidBaseUrl => "machine base url must be an https origin",
            Self::InvalidToken => "invalid pairing token",
            Self::DuplicateHost => "a machine with this host is already paired",
            Self::UnknownMachine => "unknown machine",
            Self::TooManyMachines => "too many paired machines",
            Self::ProbeFailed => "the machine did not answer the probe",
            Self::FileInvalid => "the hub machines file is invalid",
            Self::FileUnreadable => "the hub machines file could not be read",
            Self::StoreUnavailable => "no phone folder is configured",
            Self::WriteFailed => "the hub machines file could not be written",
            Self::RandomUnavailable => "the operating system random source is unavailable",
        }
    }
}

impl fmt::Display for HubMachinesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for HubMachinesError {}

/// One paired machine as the hub's own views see it: no base URL and no token.
#[derive(Clone, PartialEq, Eq)]
pub struct HubMachineView {
    pub id: MachineId,
    pub name: String,
    pub paired: bool,
    pub last_seen: Option<Timestamp>,
}

impl fmt::Debug for HubMachineView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubMachineView")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("paired", &self.paired)
            .field("last_seen", &self.last_seen)
            .finish()
    }
}

/// One paired machine as the DESKTOP Settings page draws it (phone-hub T5b):
/// unlike the phone's [`MachineRow`], it carries the tailnet base URL the user
/// may inspect. The pairing token never enters this shape, and `Debug` still
/// redacts the URL.
#[derive(Clone, PartialEq, Eq)]
pub struct HubMachineSummary {
    pub id: MachineId,
    pub name: String,
    pub base_url: String,
    pub online: bool,
    pub last_seen: Option<Timestamp>,
}

impl fmt::Debug for HubMachineSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubMachineSummary")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("base_url", &"<redacted>")
            .field("online", &self.online)
            .field("last_seen", &self.last_seen)
            .finish()
    }
}

/// Why one machine id did not resolve to a callable target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubLookupError {
    /// No machine carries this opaque id: the bare 404.
    Unknown,
    /// The machine is registered but its pairing was never consumed.
    NotPaired,
    /// The machine is paired but has no usable token.
    NoToken,
}

/// What a hub directory resolves one machine id to. `Debug` never reveals the
/// base URL or the pairing token.
#[derive(Clone, PartialEq, Eq)]
pub struct HubTarget {
    pub name: String,
    pub base_url: String,
    pub token: Option<String>,
    pub online: bool,
}

impl fmt::Debug for HubTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubTarget")
            .field("name", &self.name)
            .field("base_url", &"<redacted>")
            .field("token", &"<redacted>")
            .field("online", &self.online)
            .finish()
    }
}

/// Where the hub's paired machines come from. The production source reads the
/// state file; tests inject a stub.
pub trait HubDirectory: Send + Sync {
    /// The paired machines' public view model at `now`, never their URL or
    /// token.
    fn rows(&self, now: Timestamp) -> Vec<MachineRow>;

    /// Resolve one opaque id to its callable target at `now`.
    fn resolve(&self, id: &MachineId, now: Timestamp) -> Result<HubTarget, HubLookupError>;

    /// The display name of the paired machine whose stored pairing token equals
    /// `token` in constant time, or `None` for an unknown token. The default is
    /// no machine, so a directory that is not the production registry admits
    /// nothing on the hub events entry point unless it opt in.
    fn machine_for_token(&self, _token: &str) -> Option<String> {
        None
    }
}

/// One forwarded request as the transport seam sees it. `Debug` never reveals
/// the base URL, headers, token or body.
#[derive(Clone, PartialEq, Eq)]
pub struct ForwardRequest {
    pub method: String,
    /// The agent's validated tailnet base URL, without a trailing slash.
    pub base_url: String,
    /// The agent path under `/hub/v1`, starting with `/` and carrying its query.
    pub agent_path: String,
    /// The complete set of headers sent to the agent, including Host, the
    /// owner login, the machine token and the synthesized JSON admission.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timeout: Duration,
}

impl ForwardRequest {
    /// The full URL the transport sends (`<base_url>/hub/v1/<rest>`).
    pub fn url(&self) -> String {
        format!(
            "{}{}{}",
            self.base_url.trim_end_matches('/'),
            HUB_PATH_PREFIX,
            self.agent_path
        )
    }
}

impl fmt::Debug for ForwardRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForwardRequest")
            .field("method", &self.method)
            .field("base_url", &"<redacted>")
            .field("agent_path", &self.agent_path)
            .field(
                "headers",
                &format_args!("<{} redacted>", self.headers.len()),
            )
            .field("body_bytes", &self.body.len())
            .field("timeout", &self.timeout)
            .finish()
    }
}

/// One agent answer, ready to relay to the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardResponse {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

/// Why the transport could not produce an agent answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardError {
    /// The deadline passed before the agent answered.
    Timeout,
    /// The connection or request failed before any HTTP answer arrived.
    Offline,
    /// The answer body passed [`MAX_FORWARD_RESPONSE_BYTES`].
    TooLarge,
}

/// The transport seam of the hub proxy. Tests name a stub; production uses
/// [`ReqwestForwarder`]. A closure with the same shape works too.
pub trait HubForwarder: Send + Sync {
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError>;
}

impl<F> HubForwarder for F
where
    F: Fn(&ForwardRequest) -> Result<ForwardResponse, ForwardError> + Send + Sync,
{
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
        self(request)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MachinesFile {
    version: u32,
    machines: Vec<MachineEntry>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MachineEntry {
    id: String,
    name: String,
    base_url: String,
    #[serde(default)]
    token: Option<String>,
    paired: bool,
    #[serde(default)]
    last_seen: Option<Timestamp>,
}

struct LoadedMachine {
    id: MachineId,
    name: String,
    base_url: TailnetUrl,
    token: Option<PairingToken>,
    paired: bool,
    last_seen: Option<Timestamp>,
}

impl fmt::Debug for LoadedMachine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedMachine")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("base_url", &"<redacted>")
            .field("token", &"<redacted>")
            .field("paired", &self.paired)
            .field("last_seen", &self.last_seen)
            .finish()
    }
}

/// The production [`HubDirectory`]: `hub-machines.json` in the phone state
/// folder (or a path a test names). Read on every lookup so a later pairing or
/// unpairing takes effect without restarting the server.
pub struct FileHubDirectory {
    path: Option<PathBuf>,
}

impl fmt::Debug for FileHubDirectory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileHubDirectory")
            .field("path", &"<redacted>")
            .finish()
    }
}

impl FileHubDirectory {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
        }
    }

    pub(super) fn from_phone_dir(dir: Option<&Path>) -> Self {
        Self {
            path: dir.map(|dir| dir.join(HUB_MACHINES_FILE)),
        }
    }

    /// Pair one new machine and persist the directory atomically and
    /// owner-only. The existing file is loaded strictly first: an unreadable or
    /// invalid file answers a typed error and is never overwritten with an
    /// empty one. A host already paired is refused.
    pub fn add_machine(
        &self,
        name: &str,
        base_url: &str,
        token: &str,
    ) -> Result<MachineId, HubMachinesError> {
        let name = valid_machine_name(name)?;
        let base_url = machine_origin(base_url)?;
        let token = PairingToken::parse(token).map_err(|_| HubMachinesError::InvalidToken)?;
        let _guard = lock_mutations();
        self.require_path()?;
        let mut machines = self.load()?;
        if machines.len() >= MAX_HUB_MACHINES {
            return Err(HubMachinesError::TooManyMachines);
        }
        let candidate_host = host_key(base_url.as_str());
        if machines
            .iter()
            .any(|machine| host_key(machine.base_url.as_str()) == candidate_host)
        {
            return Err(HubMachinesError::DuplicateHost);
        }
        let id = loop {
            let candidate =
                MachineId::generate().map_err(|_| HubMachinesError::RandomUnavailable)?;
            if !machines.iter().any(|machine| machine.id == candidate) {
                break candidate;
            }
        };
        machines.push(LoadedMachine {
            id: id.clone(),
            name,
            base_url,
            token: Some(token),
            paired: true,
            last_seen: None,
        });
        self.write(&machines)?;
        Ok(id)
    }

    /// Remove one paired machine by its opaque id and persist the directory.
    /// Unknown ids and an unreadable or invalid file are typed refusals that
    /// leave the file untouched.
    pub fn remove_machine(&self, id: &MachineId) -> Result<(), HubMachinesError> {
        let _guard = lock_mutations();
        self.require_path()?;
        let mut machines = self.load()?;
        let Some(index) = machines.iter().position(|machine| &machine.id == id) else {
            return Err(HubMachinesError::UnknownMachine);
        };
        machines.remove(index);
        self.write(&machines)
    }

    /// The paired machines' safe view: id, display name, paired flag and last
    /// seen, never a base URL or token. An invalid existing file is a typed
    /// error instead of silently reading as empty.
    pub fn list(&self) -> Result<Vec<HubMachineView>, HubMachinesError> {
        let mut machines = self.load()?;
        machines.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(machines
            .into_iter()
            .map(|machine| HubMachineView {
                id: machine.id,
                name: machine.name,
                paired: machine.paired,
                last_seen: machine.last_seen,
            })
            .collect())
    }

    /// The paired machines as the desktop Settings page draws them: id, name,
    /// base URL, online (derived from `last_seen` at `now`) and last seen. Only
    /// paired rows are listed, the token never travels, and an invalid file is
    /// the same typed error as [`list`](Self::list).
    pub fn desktop_rows(&self, now: Timestamp) -> Result<Vec<HubMachineSummary>, HubMachinesError> {
        let mut machines = self.load()?;
        machines.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(machines
            .into_iter()
            .filter(|machine| machine.paired)
            .map(|machine| HubMachineSummary {
                id: machine.id,
                name: machine.name,
                base_url: machine.base_url.as_str().to_owned(),
                online: is_online(machine.last_seen, now),
                last_seen: machine.last_seen,
            })
            .collect())
    }

    fn load(&self) -> Result<Vec<LoadedMachine>, HubMachinesError> {
        let Some(path) = &self.path else {
            return Ok(Vec::new());
        };
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(HubMachinesError::FileUnreadable),
        };
        if !metadata.is_file() || metadata.len() > MAX_HUB_MACHINES_FILE_BYTES as u64 {
            return Err(HubMachinesError::FileInvalid);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err(HubMachinesError::FileInvalid);
            }
        }
        let text = fs::read_to_string(path).map_err(|_| HubMachinesError::FileUnreadable)?;
        parse_machines(&text)
    }

    fn require_path(&self) -> Result<&PathBuf, HubMachinesError> {
        self.path.as_ref().ok_or(HubMachinesError::StoreUnavailable)
    }

    fn write(&self, machines: &[LoadedMachine]) -> Result<(), HubMachinesError> {
        let path = self.require_path()?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|_| HubMachinesError::WriteFailed)?;
            }
        }
        let file = MachinesFile {
            version: HUB_MACHINES_VERSION,
            machines: machines
                .iter()
                .map(|machine| MachineEntry {
                    id: machine.id.as_str().to_owned(),
                    name: machine.name.clone(),
                    base_url: machine.base_url.as_str().to_owned(),
                    token: machine
                        .token
                        .as_ref()
                        .map(|token| token.expose().to_owned()),
                    paired: machine.paired,
                    last_seen: machine.last_seen,
                })
                .collect(),
        };
        let mut bytes = serde_json::to_vec(&file).map_err(|_| HubMachinesError::WriteFailed)?;
        bytes.push(b'\n');
        write_atomic(path, &bytes, "hub machines").map_err(|_| HubMachinesError::WriteFailed)
    }
}

fn parse_machines(text: &str) -> Result<Vec<LoadedMachine>, HubMachinesError> {
    let file: MachinesFile =
        serde_json::from_str(text).map_err(|_| HubMachinesError::FileInvalid)?;
    if file.version != HUB_MACHINES_VERSION {
        return Err(HubMachinesError::FileInvalid);
    }
    if file.machines.len() > MAX_HUB_MACHINES {
        return Err(HubMachinesError::FileInvalid);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut loaded = Vec::with_capacity(file.machines.len());
    for entry in file.machines {
        let id = MachineId::parse(&entry.id).map_err(|_| HubMachinesError::FileInvalid)?;
        if !seen.insert(id.clone()) {
            return Err(HubMachinesError::FileInvalid);
        }
        if entry.name.chars().any(char::is_control) {
            return Err(HubMachinesError::FileInvalid);
        }
        let name = entry.name.trim();
        if name.is_empty() || name.chars().count() > MAX_MACHINE_NAME_CHARS {
            return Err(HubMachinesError::FileInvalid);
        }
        let base_url =
            TailnetUrl::parse(&entry.base_url).map_err(|_| HubMachinesError::FileInvalid)?;
        let token = match entry.token {
            None => None,
            Some(raw) => {
                Some(PairingToken::parse(&raw).map_err(|_| HubMachinesError::FileInvalid)?)
            }
        };
        loaded.push(LoadedMachine {
            id,
            name: name.to_owned(),
            base_url,
            token,
            paired: entry.paired,
            last_seen: entry.last_seen,
        });
    }
    Ok(loaded)
}

fn lock_mutations() -> std::sync::MutexGuard<'static, ()> {
    MACHINE_MUTATIONS
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

fn valid_machine_name(name: &str) -> Result<String, HubMachinesError> {
    if name.chars().any(char::is_control) {
        return Err(HubMachinesError::InvalidName);
    }
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_MACHINE_NAME_CHARS {
        return Err(HubMachinesError::InvalidName);
    }
    Ok(trimmed.to_owned())
}

/// Validate a machine's tailnet origin: `https://<host>` (optional port) with no
/// path, query, fragment or credentials.
fn machine_origin(raw: &str) -> Result<TailnetUrl, HubMachinesError> {
    let url = TailnetUrl::parse(raw).map_err(|_| HubMachinesError::InvalidBaseUrl)?;
    let authority = url.as_str().strip_prefix("https://").unwrap_or_default();
    if authority.is_empty()
        || authority.contains('/')
        || authority.contains('?')
        || authority.contains('#')
        || authority.ends_with(':')
    {
        return Err(HubMachinesError::InvalidBaseUrl);
    }
    Ok(url)
}

/// The host of a validated tailnet URL, lowercased and without a terminal dot,
/// so duplicate detection ignores spelling of the same host.
fn host_key(url: &str) -> String {
    let authority = url
        .strip_prefix("https://")
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or_default();
    let host = authority.split(':').next().unwrap_or(authority);
    host.trim_end_matches('.').to_ascii_lowercase()
}

/// Validate one new machine's inputs without touching storage: the display name,
/// the tailnet origin (`https://<host>` only) and the 64-hex pairing token. The
/// desktop's AddMachine action checks this before probing so invalid input never
/// waits on a network round trip or touches the file.
pub fn validate_machine_input(
    name: &str,
    base_url: &str,
    token: &str,
) -> Result<(), HubMachinesError> {
    valid_machine_name(name)?;
    machine_origin(base_url)?;
    PairingToken::parse(token).map_err(|_| HubMachinesError::InvalidToken)?;
    Ok(())
}

/// Validate one agent's base URL and pairing token and ask `probe` whether the
/// machine answers. The seam never performs network IO: the settings wiring
/// supplies the real probe and tests a stub. Nothing is stored here; a failed
/// probe answers [`HubMachinesError::ProbeFailed`] and leaves storage untouched.
pub fn verify_machine(
    base_url: &str,
    token: &str,
    probe: impl Fn(&str, &str) -> bool,
) -> Result<(), HubMachinesError> {
    let url = machine_origin(base_url)?;
    let token = PairingToken::parse(token).map_err(|_| HubMachinesError::InvalidToken)?;
    if !probe(url.as_str(), token.expose()) {
        return Err(HubMachinesError::ProbeFailed);
    }
    Ok(())
}

/// Probe one machine's agent endpoint through the existing [`HubForwarder`]
/// seam: `GET <base_url>/hub/v1/api/ping` with `Authorization: Bearer <token>`,
/// the machine's own Host, and the bounded [`FORWARD_TIMEOUT`]. Only a `200`
/// confirms the machine; every transport failure or other status is `false`.
pub fn probe_machine(forwarder: &dyn HubForwarder, base_url: &str, token: &str) -> bool {
    let request = ForwardRequest {
        method: "GET".to_owned(),
        base_url: base_url.trim_end_matches('/').to_owned(),
        agent_path: "/api/ping".to_owned(),
        headers: vec![
            ("Host".to_owned(), forwarded_host(base_url)),
            ("Authorization".to_owned(), format!("Bearer {token}")),
        ],
        body: Vec::new(),
        timeout: FORWARD_TIMEOUT,
    };
    matches!(forwarder.forward(&request), Ok(response) if response.status == 200)
}

impl HubDirectory for FileHubDirectory {
    fn rows(&self, now: Timestamp) -> Vec<MachineRow> {
        let Ok(machines) = self.load() else {
            return Vec::new();
        };
        let mut machines = machines;
        machines.sort_by(|left, right| left.id.cmp(&right.id));
        machines
            .into_iter()
            .filter(|machine| machine.paired)
            .map(|machine| MachineRow {
                id: machine.id,
                name: machine.name,
                online: is_online(machine.last_seen, now),
                last_seen: machine.last_seen,
            })
            .collect()
    }

    fn resolve(&self, id: &MachineId, now: Timestamp) -> Result<HubTarget, HubLookupError> {
        let Ok(machines) = self.load() else {
            return Err(HubLookupError::Unknown);
        };
        let Some(machine) = machines.into_iter().find(|machine| &machine.id == id) else {
            return Err(HubLookupError::Unknown);
        };
        if !machine.paired {
            return Err(HubLookupError::NotPaired);
        }
        let Some(token) = machine.token else {
            return Err(HubLookupError::NoToken);
        };
        Ok(HubTarget {
            name: machine.name,
            base_url: machine.base_url.as_str().to_owned(),
            token: Some(token.expose().to_owned()),
            online: is_online(machine.last_seen, now),
        })
    }

    fn machine_for_token(&self, token: &str) -> Option<String> {
        let machines = self.load().ok()?;
        let mut matched = None;
        for machine in machines {
            if !machine.paired {
                continue;
            }
            let Some(stored) = machine.token else {
                continue;
            };
            if constant_time_eq(stored.expose(), token) && matched.is_none() {
                matched = Some(machine.name);
            }
        }
        matched
    }
}

/// The production [`HubForwarder`]: the app's existing blocking reqwest client
/// (rustls + ring), no redirects, the request's own deadline and a bounded
/// answer body. It runs on the phone connection's own thread, never on the
/// app's thread.
#[derive(Debug, Clone, Copy)]
pub struct ReqwestForwarder {
    /// An additional deadline of the forwarder itself. `Duration::MAX` means no
    /// cap beyond the request's own timeout, so the production proxy's
    /// [`FORWARD_TIMEOUT`] request deadline is kept and an explicitly configured
    /// longer proxy deadline is not truncated.
    timeout: Duration,
}

impl Default for ReqwestForwarder {
    fn default() -> Self {
        Self {
            timeout: Duration::MAX,
        }
    }
}

impl ReqwestForwarder {
    pub fn new() -> Self {
        Self::default()
    }

    /// The forwarder with its own deadline that caps every request. The default
    /// forwarder has no deadline of its own and uses each request's timeout;
    /// tests name a short one here to reach the timeout path without waiting.
    pub fn with_timeout(timeout: Duration) -> Self {
        Self { timeout }
    }
}

impl HubForwarder for ReqwestForwarder {
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
        crate::release::install_tls_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(request.timeout.min(self.timeout))
            // Security: never follow a redirect; the bearer token is bound to
            // the paired machine and must never travel to a redirect target.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ForwardError::Offline)?;
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|_| ForwardError::Offline)?;
        let mut builder = client.request(method, request.url());
        for (name, value) in &request.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        let mut response = builder
            .body(request.body.clone())
            .send()
            .map_err(classify_reqwest)?;
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_owned();
        let mut body = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let read = response.read(&mut chunk).map_err(classify_io)?;
            if read == 0 {
                break;
            }
            if body.len().saturating_add(read) > MAX_FORWARD_RESPONSE_BYTES {
                return Err(ForwardError::TooLarge);
            }
            body.extend_from_slice(&chunk[..read]);
        }
        Ok(ForwardResponse {
            status,
            content_type,
            body,
        })
    }
}

fn classify_reqwest(error: reqwest::Error) -> ForwardError {
    if error.is_timeout() {
        ForwardError::Timeout
    } else {
        ForwardError::Offline
    }
}

fn classify_io(error: std::io::Error) -> ForwardError {
    if matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) {
        ForwardError::Timeout
    } else {
        ForwardError::Offline
    }
}

/// The hub proxy cell of one admission: the machine directory and the
/// transport, with the bounded deadline. `Debug` names neither.
#[derive(Clone)]
pub struct HubProxy {
    directory: Arc<dyn HubDirectory>,
    forwarder: Arc<dyn HubForwarder>,
    timeout: Duration,
}

impl fmt::Debug for HubProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubProxy")
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl HubProxy {
    /// A proxy over injected seams (tests): the directory and the transport.
    pub fn new(directory: Arc<dyn HubDirectory>, forwarder: Arc<dyn HubForwarder>) -> Self {
        Self {
            directory,
            forwarder,
            timeout: FORWARD_TIMEOUT,
        }
    }

    /// The production proxy over `hub-machines.json` in `dir` (the phone state
    /// folder) and the blocking reqwest forwarder. A missing `dir` has an empty
    /// directory.
    pub fn production(dir: Option<&Path>) -> Self {
        Self {
            directory: Arc::new(FileHubDirectory::from_phone_dir(dir)),
            forwarder: Arc::new(ReqwestForwarder::new()),
            timeout: FORWARD_TIMEOUT,
        }
    }

    /// The same proxy with another per-request deadline.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The same proxy with another directory, sharing its transport.
    pub fn with_directory(&self, directory: Arc<dyn HubDirectory>) -> Self {
        Self {
            directory,
            forwarder: Arc::clone(&self.forwarder),
            timeout: self.timeout,
        }
    }

    /// The same proxy with another transport, sharing its directory.
    pub fn with_forwarder(&self, forwarder: Arc<dyn HubForwarder>) -> Self {
        Self {
            directory: Arc::clone(&self.directory),
            forwarder,
            timeout: self.timeout,
        }
    }

    /// The display name of the paired machine whose stored token equals `token`
    /// in constant time, or `None`.
    pub fn machine_for_token(&self, token: &str) -> Option<String> {
        self.directory.machine_for_token(token)
    }

    /// `GET api/machines`: the paired machines' public view model as a JSON
    /// array, never a path, URL, prefix or token.
    pub fn machines_response(&self) -> Response {
        #[derive(Serialize)]
        struct MachineListRow {
            id: String,
            name: String,
            online: bool,
            last_seen: Option<Timestamp>,
        }
        let rows: Vec<MachineListRow> = self
            .directory
            .rows(now_secs())
            .into_iter()
            .map(|row| MachineListRow {
                id: row.id.as_str().to_owned(),
                name: row.name,
                online: row.online,
                last_seen: row.last_seen,
            })
            .collect();
        Response::json(serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_owned()))
    }

    /// Forward one admitted `api/m/<id>/...` request and return the phone's
    /// answer. Every failure is a fixed refusal that never names the machine,
    /// its URL, its token or the transport error.
    pub fn forward_answer(&self, method: &str, target: &str, head: &Head, body: &[u8]) -> Response {
        let Some((machine_id, agent_path)) = resolve_machine_route(target) else {
            return Response::not_found();
        };
        let now = now_secs();
        let machine = match self.directory.resolve(&machine_id, now) {
            Ok(machine) => machine,
            Err(HubLookupError::Unknown) => return Response::not_found(),
            Err(HubLookupError::NotPaired | HubLookupError::NoToken) => {
                return machine_unavailable()
            }
        };
        if !machine.online {
            return machine_unavailable();
        }
        let Some(token) = machine
            .token
            .as_deref()
            .filter(|value| !value.is_empty() && !value.chars().any(char::is_control))
        else {
            return machine_unavailable();
        };
        let Ok(base_url) = TailnetUrl::parse(&machine.base_url) else {
            return machine_unavailable();
        };
        let request = build_forward_request(
            method,
            base_url.as_str(),
            agent_path,
            head,
            token,
            body,
            self.timeout,
        );
        match self.forwarder.forward(&request) {
            Ok(response) => {
                if !(200..=599).contains(&response.status) {
                    return response_invalid_status();
                }
                if response.body.len() > MAX_FORWARD_RESPONSE_BYTES {
                    return response_too_large();
                }
                let body = if matches!(response.status, 204 | 304) {
                    Vec::new()
                } else {
                    response.body
                };
                Response::upstream(
                    response.status,
                    upstream_content_type(&response.content_type),
                    body,
                )
            }
            Err(ForwardError::Timeout) => machine_timeout(),
            Err(ForwardError::Offline) => machine_unavailable(),
            Err(ForwardError::TooLarge) => response_too_large(),
        }
    }
}

/// Resolve `api/m/<id>/<rest>` with `gentle_hub::route`'s validation and return
/// the machine id and agent path. The hub core's registry is empty here because
/// this app's registry is the directory file; `resolve` still validates every
/// shape/traversal/control rule and accepts the valid shape as unknown so the
/// directory lookup can decide membership.
fn resolve_machine_route(target: &str) -> Option<(MachineId, String)> {
    match route::resolve(target, &MachineRegistry::new()) {
        Ok(resolved) => Some((resolved.machine_id, resolved.agent_path)),
        Err(HubError::UnknownMachine) => parse_machine_route(target).ok(),
        Err(_) => None,
    }
}

fn parse_machine_route(target: &str) -> Result<(MachineId, String), HubError> {
    let (raw_path, query) = match target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (target, None),
    };
    let path_only = raw_path.strip_prefix('/').unwrap_or(raw_path);
    let rest = path_only
        .strip_prefix("api/m/")
        .ok_or(HubError::RouteNotMachine)?;
    let (id_segment, tail) = rest.split_once('/').ok_or(HubError::RouteNotMachine)?;
    if id_segment.is_empty() || tail.is_empty() || tail.starts_with('/') {
        return Err(HubError::RouteNotMachine);
    }
    let machine_id = MachineId::parse(id_segment).map_err(|_| HubError::UnknownMachine)?;
    let mut agent_path = format!("/{tail}");
    if let Some(query) = query {
        agent_path.push('?');
        agent_path.push_str(query);
    }
    Ok((machine_id, agent_path))
}

fn build_forward_request(
    method: &str,
    base_url: &str,
    agent_path: String,
    head: &Head,
    token: &str,
    body: &[u8],
    timeout: Duration,
) -> ForwardRequest {
    let body_method = !matches!(method, "GET" | "HEAD");
    let host = forwarded_host(base_url);
    let login = head.header("tailscale-user-login").unwrap_or_default();
    let mut headers = vec![
        ("Host".to_owned(), host),
        ("Tailscale-User-Login".to_owned(), login.to_owned()),
        ("Authorization".to_owned(), format!("Bearer {token}")),
    ];
    if body_method {
        headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
        headers.push(("Content-Length".to_owned(), body.len().to_string()));
        // Synthesize same-origin evidence for the agent's own samesite layer:
        // the phone's Origin names the hub, which the agent would refuse.
        headers.push(("Sec-Fetch-Site".to_owned(), "same-origin".to_owned()));
    }
    ForwardRequest {
        method: method.to_owned(),
        base_url: base_url.trim_end_matches('/').to_owned(),
        agent_path,
        headers,
        body: body.to_vec(),
        timeout,
    }
}

fn now_secs() -> Timestamp {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

fn upstream_content_type(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 || trimmed.chars().any(char::is_control) {
        "application/octet-stream".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn machine_unavailable() -> Response {
    Response::new(
        MACHINE_UNAVAILABLE_STATUS,
        "text/plain; charset=utf-8",
        MACHINE_UNAVAILABLE_BODY.as_bytes().to_vec(),
    )
}

fn machine_timeout() -> Response {
    Response::new(
        MACHINE_TIMEOUT_STATUS,
        "text/plain; charset=utf-8",
        MACHINE_TIMEOUT_BODY.as_bytes().to_vec(),
    )
}

fn response_too_large() -> Response {
    Response::new(
        MACHINE_RESPONSE_TOO_LARGE_STATUS,
        "text/plain; charset=utf-8",
        MACHINE_RESPONSE_TOO_LARGE_BODY.as_bytes().to_vec(),
    )
}

fn response_invalid_status() -> Response {
    Response::new(
        MACHINE_INVALID_RESPONSE_STATUS,
        "text/plain; charset=utf-8",
        MACHINE_INVALID_RESPONSE_BODY.as_bytes().to_vec(),
    )
}

/// The authority of a validated base URL, with a canonical trailing dot
/// stripped from the host (a port, when present, is kept).
fn forwarded_host(base_url: &str) -> String {
    let authority = base_url
        .strip_prefix("https://")
        .unwrap_or(base_url)
        .split('/')
        .next()
        .unwrap_or_default();
    match authority.split_once(':') {
        Some((host, port)) => format!("{}:{}", host.trim_end_matches('.'), port),
        None => authority.trim_end_matches('.').to_owned(),
    }
}

#[cfg(test)]
mod tests;
