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
//! fixed typed 503, a transport timeout a fixed typed 504 and an over-sized
//! answer a fixed 502; none of them names the machine, its URL or the error.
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
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gentle_hub::time::{is_online, Timestamp};
use gentle_hub::{
    route, HubError, MachineId, MachineRegistry, MachineRow, PairingToken, TailnetUrl,
};
use serde::{Deserialize, Serialize};

use super::head::Head;
use super::hub_agent::HUB_PATH_PREFIX;
use super::response::Response;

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MachinesFile {
    version: u32,
    machines: Vec<MachineEntry>,
}

#[derive(Deserialize)]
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

    fn load(&self) -> Result<Vec<LoadedMachine>, String> {
        let Some(path) = &self.path else {
            return Ok(Vec::new());
        };
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err("the hub machines file could not be read".to_owned()),
        };
        if !metadata.is_file() || metadata.len() > MAX_HUB_MACHINES_FILE_BYTES as u64 {
            return Err("the hub machines file is not a bounded regular file".to_owned());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err("the hub machines file must be owner-only".to_owned());
            }
        }
        let text = fs::read_to_string(path)
            .map_err(|_| "the hub machines file could not be read".to_owned())?;
        parse_machines(&text)
    }
}

fn parse_machines(text: &str) -> Result<Vec<LoadedMachine>, String> {
    let file: MachinesFile = serde_json::from_str(text)
        .map_err(|_| "the hub machines file is not the strict schema".to_owned())?;
    if file.version != HUB_MACHINES_VERSION {
        return Err("the hub machines file has an unknown version".to_owned());
    }
    if file.machines.len() > MAX_HUB_MACHINES {
        return Err("the hub machines file has too many machines".to_owned());
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut loaded = Vec::with_capacity(file.machines.len());
    for entry in file.machines {
        let id = MachineId::parse(&entry.id)
            .map_err(|_| "the hub machines file has an invalid id".to_owned())?;
        if !seen.insert(id.clone()) {
            return Err("the hub machines file repeats a machine id".to_owned());
        }
        if entry.name.chars().any(char::is_control) {
            return Err("the hub machines file has an invalid name".to_owned());
        }
        let name = entry.name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err("the hub machines file has an invalid name".to_owned());
        }
        let base_url = TailnetUrl::parse(&entry.base_url)
            .map_err(|_| "the hub machines file has an invalid base url".to_owned())?;
        let token = match entry.token {
            None => None,
            Some(raw) => Some(
                PairingToken::parse(&raw)
                    .map_err(|_| "the hub machines file has an invalid token".to_owned())?,
            ),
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
}

/// The production [`HubForwarder`]: the app's existing blocking reqwest client
/// (rustls + ring), no redirects, a bounded timeout and a bounded answer body.
/// It runs on the phone connection's own thread, never on the app's thread.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReqwestForwarder;

impl ReqwestForwarder {
    pub fn new() -> Self {
        Self
    }
}

impl HubForwarder for ReqwestForwarder {
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
        crate::release::install_tls_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(request.timeout)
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
                if response.body.len() > MAX_FORWARD_RESPONSE_BYTES
                    || !(100..=599).contains(&response.status)
                {
                    return response_too_large();
                }
                Response::upstream(
                    response.status,
                    upstream_content_type(&response.content_type),
                    response.body,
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
    let host = base_url
        .strip_prefix("https://")
        .unwrap_or(base_url)
        .split('/')
        .next()
        .unwrap_or_default();
    let login = head.header("tailscale-user-login").unwrap_or_default();
    let mut headers = vec![
        ("Host".to_owned(), host.to_owned()),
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

#[cfg(test)]
mod tests;
