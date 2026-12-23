//! The agent side of the hub moment push (ADR 0006, T4): the owner-only
//! `hub-client.json` store and the reporting seam.
//!
//! A machine that is paired as an agent can report each finished reply to its
//! hub's `POST /hub-events/v1/moment` endpoint. The connection is one small
//! owner-only file beside the secret prefix and the agent token:
//!
//! - `hub-client.json` carries the hub events URL and the agent's own pairing
//!   token (the value `hub-agent-token` holds). The schema is strict (version
//!   1, no unknown fields), the file is bounded and owner-only on Unix, and a
//!   missing, damaged or wrongly-permissioned file reads as "not configured"
//!   (fail-closed). `Debug` of [`HubClient`] and every report redacts the URL
//!   and the token.
//! - [`HubMomentReporter`] encrypts nothing (the hub owns VAPID and the
//!   subscriptions) and POSTs `{"kind":"done","chat_title":"…"}` to the hub
//!   with `Authorization: Bearer <token>` through an injectable
//!   [`HubMomentTransport`], bounded by [`HUB_CLIENT_REPORT_TIMEOUT`]. Failures
//!   are silent: no URL, token or transport text is logged or returned to the
//!   UI.

use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gentle_hub::{PairingToken, TailnetUrl};
use serde::{Deserialize, Serialize};

use super::hub_agent::read_agent_token;
use super::hub_events::{HUB_EVENTS_MOMENT_PATH, MAX_HUB_MOMENT_CHAT_TITLE_CHARS};
use super::prefix::write_atomic;

/// The owner-only file the hub connection lives in, inside the phone folder.
pub const HUB_CLIENT_FILE: &str = "hub-client.json";

/// The only schema version this loader accepts.
pub const HUB_CLIENT_VERSION: u32 = 1;

/// The largest hub-client file this loader reads.
pub const MAX_HUB_CLIENT_FILE_BYTES: usize = 16 * 1024;

/// The longest hub events URL this store accepts, in bytes.
pub const MAX_HUB_CLIENT_URL_BYTES: usize = 2048;

/// How long one moment report may take, connection and body included.
pub const HUB_CLIENT_REPORT_TIMEOUT: Duration = Duration::from_secs(5);

/// Why a hub-client read, save or clear was refused. `Display` carries a fixed
/// message: never a path, URL or token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubClientError {
    /// The URL is not one `https://<host>/hub-events/v1/moment` target.
    InvalidUrl,
    /// The token is not one 64-hex pairing token.
    InvalidToken,
    /// This machine has no agent token yet, so it cannot connect to a hub.
    MissingToken,
    /// The existing file is not the strict schema, not owner-only or over the
    /// bound; a save never overwrites it.
    FileInvalid,
    /// The existing file could not be read.
    FileUnreadable,
    /// Writing or removing the file failed.
    WriteFailed,
}

impl HubClientError {
    /// The fixed English wording of this refusal.
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidUrl => "the hub events URL is invalid",
            Self::InvalidToken => "invalid pairing token",
            Self::MissingToken => "generate this computer's pairing token first",
            Self::FileInvalid => "the hub client file is invalid",
            Self::FileUnreadable => "the hub client file could not be read",
            Self::WriteFailed => "the hub client file could not be written",
        }
    }
}

impl fmt::Display for HubClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for HubClientError {}

/// One configured hub connection. `Debug` never reveals the URL or the token.
#[derive(Clone, PartialEq, Eq)]
pub struct HubClient {
    pub events_url: String,
    pub token: PairingToken,
}

impl fmt::Debug for HubClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubClient")
            .field("events_url", &"<redacted>")
            .field("token", &"<redacted>")
            .finish()
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct HubClientFile {
    version: u32,
    events_url: String,
    token: String,
}

/// Read the stored hub connection, or `None` when the file is missing or fails
/// every strict check (fail-closed).
pub fn read_hub_client(dir: &Path) -> Option<HubClient> {
    load(dir).ok().flatten()
}

/// Save the hub connection atomically and owner-only. The URL and token are
/// validated first; an existing invalid file is refused and never overwritten.
pub fn save_hub_client(
    dir: &Path,
    events_url: &str,
    token: &PairingToken,
) -> Result<(), HubClientError> {
    let events_url = validate_events_url(events_url)?;
    match load(dir) {
        Ok(_) => {}
        Err(error) => return Err(error),
    }
    std::fs::create_dir_all(dir).map_err(|_| HubClientError::WriteFailed)?;
    let file = HubClientFile {
        version: HUB_CLIENT_VERSION,
        events_url,
        token: token.expose().to_owned(),
    };
    let mut bytes = serde_json::to_vec(&file).map_err(|_| HubClientError::WriteFailed)?;
    bytes.push(b'\n');
    write_atomic(&dir.join(HUB_CLIENT_FILE), &bytes, "hub client")
        .map_err(|_| HubClientError::WriteFailed)
}

/// Connect this machine to a hub using its own stored agent token: the token
/// from `<dir>/hub-agent-token` is copied into the hub-client store beside the
/// validated events URL. Without an agent token nothing is written.
pub fn connect_hub_client(dir: &Path, events_url: &str) -> Result<(), HubClientError> {
    let token = read_agent_token(dir).ok_or(HubClientError::MissingToken)?;
    save_hub_client(dir, events_url, &token)
}

/// Remove the stored hub connection; clearing an absent file is not an error.
pub fn clear_hub_client(dir: &Path) -> Result<(), HubClientError> {
    match std::fs::remove_file(dir.join(HUB_CLIENT_FILE)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(HubClientError::WriteFailed),
    }
}

fn load(dir: &Path) -> Result<Option<HubClient>, HubClientError> {
    let path = dir.join(HUB_CLIENT_FILE);
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(HubClientError::FileUnreadable),
    };
    if !metadata.is_file() || metadata.len() > MAX_HUB_CLIENT_FILE_BYTES as u64 {
        return Err(HubClientError::FileInvalid);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(HubClientError::FileInvalid);
        }
    }
    let text = std::fs::read_to_string(&path).map_err(|_| HubClientError::FileUnreadable)?;
    let file: HubClientFile =
        serde_json::from_str(&text).map_err(|_| HubClientError::FileInvalid)?;
    if file.version != HUB_CLIENT_VERSION {
        return Err(HubClientError::FileInvalid);
    }
    let events_url =
        validate_events_url(&file.events_url).map_err(|_| HubClientError::FileInvalid)?;
    let token = PairingToken::parse(&file.token).map_err(|_| HubClientError::FileInvalid)?;
    Ok(Some(HubClient { events_url, token }))
}

fn validate_events_url(raw: &str) -> Result<String, HubClientError> {
    if raw.is_empty() || raw.len() > MAX_HUB_CLIENT_URL_BYTES {
        return Err(HubClientError::InvalidUrl);
    }
    let url = TailnetUrl::parse(raw).map_err(|_| HubClientError::InvalidUrl)?;
    let rest = url
        .as_str()
        .strip_prefix("https://")
        .ok_or(HubClientError::InvalidUrl)?;
    let authority = rest.split('/').next().unwrap_or_default();
    if &rest[authority.len()..] != HUB_EVENTS_MOMENT_PATH {
        return Err(HubClientError::InvalidUrl);
    }
    Ok(url.as_str().to_owned())
}

/// One prepared agent-to-hub report, as the transport seam sees it. `Debug`
/// never reveals the URL, the bearer token or the body.
#[derive(Clone, PartialEq, Eq)]
pub struct HubMomentPost {
    pub url: String,
    pub authorization: String,
    pub body: Vec<u8>,
    pub timeout: Duration,
}

impl fmt::Debug for HubMomentPost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubMomentPost")
            .field("url", &"<redacted>")
            .field("authorization", &"<redacted>")
            .field("body_bytes", &self.body.len())
            .field("timeout", &self.timeout)
            .finish()
    }
}

/// The one network seam of the reporter. The shipped implementation is
/// [`HttpHubMomentTransport`]; tests record posts and answer status codes
/// without touching a socket.
pub trait HubMomentTransport: Send + Sync {
    fn post(&self, post: &HubMomentPost) -> Result<u16, String>;
}

/// The real transport: the existing blocking reqwest stack (rustls + ring), the
/// report's bounded timeout, no redirects and no response body read.
#[derive(Debug, Clone, Copy, Default)]
pub struct HttpHubMomentTransport;

impl HttpHubMomentTransport {
    pub fn new() -> Self {
        Self
    }
}

impl HubMomentTransport for HttpHubMomentTransport {
    fn post(&self, post: &HubMomentPost) -> Result<u16, String> {
        crate::release::install_tls_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(post.timeout)
            // Security: never follow a redirect; the bearer token is bound to
            // the configured hub URL and must not travel to another host.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "the report could not be sent".to_owned())?;
        let response = client
            .post(&post.url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::AUTHORIZATION, &post.authorization)
            .body(post.body.clone())
            .send()
            .map_err(|_| "the report could not be sent".to_owned())?;
        Ok(response.status().as_u16())
    }
}

/// The reporting seam: builds one bounded `done` moment report and hands it to
/// its transport. Failures are silent at the caller (never a chat turn).
pub struct HubMomentReporter {
    transport: Arc<dyn HubMomentTransport>,
    timeout: Duration,
}

impl HubMomentReporter {
    pub fn new(transport: Arc<dyn HubMomentTransport>) -> Self {
        Self {
            transport,
            timeout: HUB_CLIENT_REPORT_TIMEOUT,
        }
    }

    /// The same reporter with another bounded timeout (tests).
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Report one finished reply to the configured hub. The body carries only
    /// the kind and the bounded chat title; the machine name is added by the
    /// hub from its own registry.
    pub fn report_done(&self, client: &HubClient, chat_title: &str) -> Result<(), String> {
        let title: String = chat_title
            .trim()
            .chars()
            .take(MAX_HUB_MOMENT_CHAT_TITLE_CHARS)
            .collect();
        let body = serde_json::to_vec(&serde_json::json!({
            "kind": "done",
            "chat_title": title,
        }))
        .map_err(|_| "the report could not be built".to_owned())?;
        let post = HubMomentPost {
            url: client.events_url.clone(),
            authorization: format!("Bearer {}", client.token.expose()),
            body,
            timeout: self.timeout,
        };
        match self.transport.post(&post) {
            Ok(200) => Ok(()),
            Ok(_) => Err("the hub did not accept the report".to_owned()),
            Err(_) => Err("the report could not be sent".to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        clear_hub_client, connect_hub_client, read_hub_client, save_hub_client, HUB_CLIENT_FILE,
    };
    use crate::phone::hub_agent::{generate_agent_token, save_agent_token};
    use std::path::Path;

    const URL: &str = "https://hub.tail1234.ts.net/hub-events/v1/moment";

    fn write_owner_only(path: &Path, bytes: &[u8]) {
        std::fs::write(path, bytes).expect("write");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                .expect("owner-only");
        }
    }

    #[test]
    fn store_roundtrips_owner_only_and_redacts_debug() {
        let dir = tempfile::tempdir().expect("temp dir");
        let token = generate_agent_token().expect("token");
        save_hub_client(dir.path(), URL, &token).expect("saved");
        let path = dir.path().join(HUB_CLIENT_FILE);
        assert!(path.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        let client = read_hub_client(dir.path()).expect("configured");
        assert_eq!(client.events_url, URL);
        assert_eq!(client.token.expose(), token.expose());
        let debug = format!("{client:?}");
        assert!(!debug.contains(URL));
        assert!(!debug.contains(token.expose()));
        clear_hub_client(dir.path()).expect("cleared");
        assert!(!path.exists());
        assert_eq!(read_hub_client(dir.path()), None);
    }

    #[test]
    fn damaged_wrong_version_unknown_field_and_permissions_fail_closed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let token = generate_agent_token().expect("token");
        let path = dir.path().join(HUB_CLIENT_FILE);
        let cases = [
            "not json".to_owned(),
            format!(
                r#"{{"version":2,"events_url":"{URL}","token":"{}"}}"#,
                token.expose()
            ),
            format!(
                r#"{{"version":1,"events_url":"{URL}","token":"{}","extra":1}}"#,
                token.expose()
            ),
            format!(
                r#"{{"version":1,"events_url":"http://hub/x","token":"{}"}}"#,
                token.expose()
            ),
            format!(r#"{{"version":1,"events_url":"{URL}","token":"short"}}"#),
        ];
        for document in cases {
            write_owner_only(&path, document.as_bytes());
            assert_eq!(read_hub_client(dir.path()), None, "case: {document}");
        }
        let valid = format!(
            r#"{{"version":1,"events_url":"{URL}","token":"{}"}}"#,
            token.expose()
        );
        write_owner_only(&path, valid.as_bytes());
        // The group/other-readable refusal is a Unix rule; Windows has no POSIX
        // mode bits to widen, so the case only exists there.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
                .expect("wide mode");
            assert_eq!(read_hub_client(dir.path()), None);
        }
        #[cfg(not(unix))]
        assert!(
            read_hub_client(dir.path()).is_some(),
            "owner-only stays readable"
        );
    }

    #[test]
    fn connect_copies_the_agent_token_and_refuses_without_one() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(connect_hub_client(dir.path(), URL).is_err());
        assert!(!dir.path().join(HUB_CLIENT_FILE).exists());
        let token = generate_agent_token().expect("token");
        save_agent_token(dir.path(), &token).expect("agent token");
        connect_hub_client(dir.path(), URL).expect("connected");
        let client = read_hub_client(dir.path()).expect("configured");
        assert_eq!(client.token.expose(), token.expose());
        assert_eq!(client.events_url, URL);
    }

    #[test]
    fn invalid_urls_are_refused_and_leave_an_existing_file_untouched() {
        let dir = tempfile::tempdir().expect("temp dir");
        let token = generate_agent_token().expect("token");
        for bad in [
            "",
            "http://hub.tail1234.ts.net/hub-events/v1/moment",
            "https://hub.tail1234.ts.net/other",
            "https://hub.tail1234.ts.net/hub-events/v1/moment?x=1",
            "https://user@hub.tail1234.ts.net/hub-events/v1/moment",
        ] {
            assert!(save_hub_client(dir.path(), bad, &token).is_err(), "{bad}");
        }
        assert!(!dir.path().join(HUB_CLIENT_FILE).exists());
        save_hub_client(dir.path(), URL, &token).expect("saved");
        let before = std::fs::read(dir.path().join(HUB_CLIENT_FILE)).expect("bytes");
        assert!(save_hub_client(dir.path(), "http://wrong", &token).is_err());
        assert_eq!(
            std::fs::read(dir.path().join(HUB_CLIENT_FILE)).expect("bytes"),
            before
        );
        // A damaged file is never overwritten by a save.
        write_owner_only(&dir.path().join(HUB_CLIENT_FILE), b"not json");
        let broken = std::fs::read(dir.path().join(HUB_CLIENT_FILE)).expect("bytes");
        assert!(save_hub_client(dir.path(), URL, &token).is_err());
        assert_eq!(
            std::fs::read(dir.path().join(HUB_CLIENT_FILE)).expect("bytes"),
            broken
        );
    }
}
