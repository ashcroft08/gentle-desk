//! The machine-to-machine entry point a hub calls on an agent (ADR 0006, T2).
//!
//! A hub reaches an agent on the SAME loopback server the phone uses, but under
//! [`HUB_PATH_PREFIX`] instead of the phone's secret prefix. Every request there
//! is authenticated with the machine's pairing token in
//! `Authorization: Bearer <token>`, compared in constant time; a missing,
//! malformed or unknown token answers the phone's bare `404 not found` and
//! changes nothing. The phone's secret prefix and the hub token are separate
//! credentials and neither entry point accepts the other's.
//!
//! The token is the 32-byte hex value the hub generated (`crates/hub` token
//! format): 64 lowercase hex characters. Tests inject it through [`HubAuth`];
//! the app loads it from `<phone folder>/hub-agent-token`, the owner-only file
//! beside the secret prefix, through [`HubAuth::from_prefix`].
//!
//! The agent's own token lifecycle is here too: [`generate_agent_token`] draws
//! 32 bytes from the OS CSPRNG in the same 64-hex format, [`save_agent_token`]
//! writes it atomically and owner-only to `<phone folder>/hub-agent-token`,
//! [`read_agent_token`] reads it through [`gentle_hub::PairingToken`] (redacted
//! from `Debug`, parsed strictly), and [`clear_agent_token`] removes it.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gentle_hub::{HubError, PairingToken};

use super::admission;
use super::head::Head;
use super::prefix::{constant_time_eq, write_atomic, PrefixStore, PREFIX_LEN};

/// The path prefix of the machine-to-machine surface. It never overlaps the
/// phone's secret prefix: the latter is 64 hex characters, this is literal.
pub const HUB_PATH_PREFIX: &str = "/hub/v1";

/// The file the agent's pairing token is kept in, inside the phone folder.
pub const HUB_AGENT_TOKEN_FILE: &str = "hub-agent-token";

/// Where one hub request's pairing token comes from.
///
/// The source is a small closure so tests can inject a fixed token and the app
/// can read the owner-only file beside the secret prefix. `Debug` never reveals
/// the token.
#[derive(Clone)]
pub struct HubAuth {
    source: Arc<dyn Fn() -> Option<String> + Send + Sync>,
}

impl fmt::Debug for HubAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HubAuth(<redacted>)")
    }
}

impl HubAuth {
    /// A source that never admits a request: a server with no paired token.
    pub fn deny() -> Self {
        Self {
            source: Arc::new(|| None),
        }
    }

    /// A fixed token, for tests. A value that is not one token denies every
    /// request rather than accepting a malformed credential.
    pub fn fixed(token: &str) -> Self {
        let token = is_token(token).then(|| token.to_owned());
        Self {
            source: Arc::new(move || token.clone()),
        }
    }

    /// The token file inside `dir`, read on every check so a later pairing
    /// exchange takes effect without restarting the server.
    pub fn from_dir(dir: impl Into<PathBuf>) -> Self {
        let path = dir.into().join(HUB_AGENT_TOKEN_FILE);
        Self::from_path(path)
    }

    /// The token file beside the phone's secret prefix: `<phone folder>/prefix`
    /// and `<phone folder>/hub-agent-token` share the folder.
    pub fn from_prefix(prefix: &PrefixStore) -> Self {
        match prefix.path().parent() {
            Some(dir) => Self::from_dir(dir),
            None => Self::deny(),
        }
    }

    /// The token file at `path`, read on every check.
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self {
            source: Arc::new(move || load_token(&path)),
        }
    }

    /// Whether `head` carries the expected token as `Authorization: Bearer`.
    ///
    /// The header must appear exactly once, name the Bearer scheme and carry a
    /// token whose bytes equal the expected one in constant time. A missing or
    /// malformed header is not an error of its own: the caller answers the same
    /// bare 404 as an unknown token.
    pub fn authorized(&self, head: &Head) -> bool {
        let Some(expected) = (self.source)() else {
            return false;
        };
        let Some(value) = admission::unique(head, "authorization").ok().flatten() else {
            return false;
        };
        let Some((scheme, given)) = value.split_once(' ') else {
            return false;
        };
        if !scheme.eq_ignore_ascii_case("bearer") {
            return false;
        }
        constant_time_eq(&expected, given)
    }
}

/// Whether `path` belongs to the hub entry point: exactly [`HUB_PATH_PREFIX`] or
/// one of its subtree, and never a sibling that merely starts with the same
/// bytes.
pub fn is_hub_path(path: &str) -> bool {
    path == HUB_PATH_PREFIX
        || path
            .strip_prefix(HUB_PATH_PREFIX)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Draw a fresh agent pairing token from the OS CSPRNG: 32 bytes as 64
/// lowercase hex characters. Its `Debug` never reveals the value; show it once
/// with [`PairingToken::expose`] and store it with [`save_agent_token`].
pub fn generate_agent_token() -> Result<PairingToken, HubError> {
    PairingToken::generate()
}

/// Save `token` to `<dir>/hub-agent-token` atomically and owner-only, the file
/// [`HubAuth::from_prefix`] already reads. A failed write leaves the previous
/// token intact and returns a fixed message without the path or token.
pub fn save_agent_token(dir: &Path, token: &PairingToken) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|_| "the hub agent token could not be saved".to_owned())?;
    write_atomic(
        &dir.join(HUB_AGENT_TOKEN_FILE),
        format!("{}\n", token.expose()).as_bytes(),
        "hub agent token",
    )
    .map_err(|_| "the hub agent token could not be saved".to_owned())
}

/// Read the stored agent token from `<dir>/hub-agent-token`, or `None` when the
/// file is missing, damaged or not one 64-hex token.
pub fn read_agent_token(dir: &Path) -> Option<PairingToken> {
    load_token(&dir.join(HUB_AGENT_TOKEN_FILE)).and_then(|raw| PairingToken::parse(&raw).ok())
}

/// Remove `<dir>/hub-agent-token`; clearing an absent token is not an error.
pub fn clear_agent_token(dir: &Path) -> Result<(), String> {
    match std::fs::remove_file(dir.join(HUB_AGENT_TOKEN_FILE)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("the hub agent token could not be cleared".to_owned()),
    }
}

/// One stored token, or `None` when the file is missing or damaged. Only a
/// 32-byte hex token (64 lowercase hex characters) is one this server generated.
fn load_token(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let token = text.trim();
    is_token(token).then(|| token.to_owned())
}

/// Whether `value` is one pairing token: 32 bytes as 64 lowercase hex characters.
fn is_token(value: &str) -> bool {
    value.len() == PREFIX_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::{HubAuth, HUB_AGENT_TOKEN_FILE, HUB_PATH_PREFIX};
    use crate::phone::access::Access;
    use crate::phone::live::Live;
    use crate::phone::prefix::PrefixStore;
    use crate::phone::server::{Config, Limits, Server};
    use crate::phone::tailnet::{Tailnet, TailnetFacts};
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    const DNS: &str = "desk.tail1234.ts.net";
    const OWNER: &str = "owner@example.com";
    const TOKEN: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
    const WRONG: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    struct CountingTailnet {
        asked: AtomicUsize,
    }

    impl CountingTailnet {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                asked: AtomicUsize::new(0),
            })
        }

        fn asked(&self) -> usize {
            self.asked.load(Ordering::SeqCst)
        }
    }

    impl Tailnet for CountingTailnet {
        fn facts(&self) -> Result<TailnetFacts, String> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            Ok(TailnetFacts {
                dns_name: DNS.to_owned(),
                login: OWNER.to_owned(),
            })
        }
    }

    struct Running {
        server: Server,
        port: u16,
        prefix: String,
        tailnet: Arc<CountingTailnet>,
        _dir: tempfile::TempDir,
    }

    impl Running {
        fn start(limits: Limits, inject: Option<HubAuth>) -> Self {
            let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
            let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
            let secret = prefix.current();
            let tailnet = CountingTailnet::new();
            let access = Access::with_live(
                Arc::new(Live::new()),
                Arc::clone(&tailnet) as Arc<dyn Tailnet>,
                Arc::clone(&prefix),
                limits,
            );
            let access = match inject {
                Some(auth) => access.with_hub_agent(auth),
                None => access,
            };
            let server = Server::start(Config { port: 0, limits }, Arc::new(access))
                .expect("the server starts");
            let port = server
                .addresses()
                .into_iter()
                .find(|address| address.is_ipv4())
                .expect("the IPv4 loopback is bound")
                .port();
            Self {
                server,
                port,
                prefix: secret,
                tailnet,
                _dir: dir,
            }
        }

        fn ask(&self, written: &str) -> String {
            let mut socket =
                TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).expect("the server listens");
            let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
            socket
                .write_all(written.as_bytes())
                .expect("the request is writable");
            let mut answer = String::new();
            let _ = socket.read_to_string(&mut answer);
            answer
        }
    }

    fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> String {
        let mut out = format!("{method} {path} HTTP/1.1\r\n");
        for (name, value) in headers {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
        if !body.is_empty() {
            out.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        out.push_str("\r\n");
        out.push_str(body);
        out
    }

    fn get(path: &str, headers: &[(&str, &str)]) -> String {
        request("GET", path, headers, "")
    }

    fn post(path: &str, headers: &[(&str, &str)], body: &str) -> String {
        request("POST", path, headers, body)
    }

    fn status(answer: &str) -> u16 {
        answer
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .expect("a status line")
    }

    fn body(answer: &str) -> &str {
        answer
            .split_once("\r\n\r\n")
            .map_or("", |(_head, body)| body)
    }

    fn bearer(token: &str) -> String {
        format!("Bearer {token}")
    }

    #[test]
    fn hub_path_without_token_is_the_phone_404_and_changes_nothing() {
        let running = Running::start(
            Limits {
                action_burst: 1,
                ..Limits::default()
            },
            Some(HubAuth::fixed(TOKEN)),
        );

        let unauthorized = running.ask(&get(
            &format!("{HUB_PATH_PREFIX}/api/ping"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(status(&unauthorized), 404);
        assert_eq!(body(&unauthorized), "not found");
        assert_eq!(
            running.tailnet.asked(),
            0,
            "an unauthenticated hub path does not read tailnet facts or cache anything"
        );

        // A would-be action spends no budget and reads no body when the token is
        // missing: the one action the bridge may spend is still there afterwards.
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
        ];
        let action = running.ask(&post(
            &format!("{HUB_PATH_PREFIX}/api/send"),
            &headers,
            r#"{"chat":"c","text":"hola"}"#,
        ));
        assert_eq!(status(&action), 404);
        assert_eq!(body(&action), "not found");
        assert_eq!(running.tailnet.asked(), 0);

        let auth = bearer(TOKEN);
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Authorization", auth.as_str()),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
        ];
        let admitted = running.ask(&post(
            &format!("{HUB_PATH_PREFIX}/api/send"),
            &headers,
            r#"{"chat":"c","text":"hola"}"#,
        ));
        assert_eq!(
            status(&admitted),
            503,
            "the action budget from the unauthenticated request is untouched: {admitted}"
        );
        assert_eq!(
            body(&admitted),
            "the app is not ready for the phone's actions yet"
        );

        running.server.stop();
    }

    #[test]
    fn wrong_or_malformed_tokens_are_the_same_phone_404() {
        let running = Running::start(Limits::default(), Some(HubAuth::fixed(TOKEN)));
        let phone_miss = running.ask(&get(
            "/0000000000000000000000000000000000000000000000000000000000000000/api/ping",
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(status(&phone_miss), 404);
        assert_eq!(body(&phone_miss), "not found");
        let facts_read = running.tailnet.asked();

        let wrong = bearer(WRONG);
        let malformed_bearer = bearer("not-a-token");
        let basic = format!("Basic {TOKEN}");
        let good = bearer(TOKEN);
        let extra = bearer(&format!("{TOKEN} extra"));
        let cases: Vec<Vec<(&str, &str)>> = vec![
            vec![("Host", DNS), ("Tailscale-User-Login", OWNER)],
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", wrong.as_str()),
            ],
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", malformed_bearer.as_str()),
            ],
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", basic.as_str()),
            ],
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", good.as_str()),
                ("Authorization", good.as_str()),
            ],
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", extra.as_str()),
            ],
        ];
        for headers in cases {
            let answer = running.ask(&get(&format!("{HUB_PATH_PREFIX}/api/ping"), &headers));
            assert_eq!(
                answer, phone_miss,
                "an unauthenticated hub request is byte-identical to a phone 404: {headers:?}"
            );
            assert!(!answer.contains(TOKEN), "the token is never echoed");
        }
        assert_eq!(
            running.tailnet.asked(),
            facts_read,
            "failed hub auth reads no tailnet facts"
        );

        running.server.stop();
    }

    #[test]
    fn the_right_token_reaches_the_same_handlers_as_the_phone_route() {
        let running = Running::start(Limits::default(), Some(HubAuth::fixed(TOKEN)));
        let auth = bearer(TOKEN);
        let hub_headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Authorization", auth.as_str()),
        ];
        let phone_headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

        let hub_ping = running.ask(&get(&format!("{HUB_PATH_PREFIX}/api/ping"), &hub_headers));
        let phone_ping = running.ask(&get(
            &format!("/{}/api/ping", running.prefix),
            &phone_headers,
        ));
        assert_eq!(status(&hub_ping), 200);
        assert_eq!(body(&hub_ping), r#"{"ok":true}"#);
        assert_eq!(
            hub_ping, phone_ping,
            "the hub route reaches the same handler with the same answer"
        );
        assert!(!hub_ping.contains(TOKEN));

        let hub_saved = running.ask(&get(&format!("{HUB_PATH_PREFIX}/api/saved"), &hub_headers));
        let phone_saved = running.ask(&get(
            &format!("/{}/api/saved", running.prefix),
            &phone_headers,
        ));
        assert_eq!(status(&hub_saved), 503);
        assert_eq!(body(&hub_saved), body(&phone_saved));
        assert_eq!(hub_saved, phone_saved);

        running.server.stop();
    }

    #[test]
    fn the_two_entry_points_do_not_accept_each_others_credential() {
        let running = Running::start(Limits::default(), Some(HubAuth::fixed(TOKEN)));
        let auth = bearer(TOKEN);
        let secret_auth = bearer(&running.prefix);

        // The phone secret is not the hub's bearer token.
        let secret_on_hub = running.ask(&get(
            &format!("{HUB_PATH_PREFIX}/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", secret_auth.as_str()),
            ],
        ));
        assert_eq!(status(&secret_on_hub), 404);
        assert_eq!(body(&secret_on_hub), "not found");

        // The hub token is not the phone's secret path prefix.
        let token_as_prefix = running.ask(&get(
            &format!("/{TOKEN}/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", auth.as_str()),
            ],
        ));
        assert_eq!(status(&token_as_prefix), 404);
        assert_eq!(body(&token_as_prefix), "not found");

        // Nesting the phone prefix under the hub path does not reach the phone
        // dispatcher either.
        let nested = running.ask(&get(
            &format!("{HUB_PATH_PREFIX}/{}/api/ping", running.prefix),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", auth.as_str()),
            ],
        ));
        assert_eq!(status(&nested), 404);
        assert_eq!(body(&nested), "not found");

        // Each credential still works on its own entry point.
        let phone = running.ask(&get(
            &format!("/{}/api/ping", running.prefix),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(status(&phone), 200);
        let hub = running.ask(&get(
            &format!("{HUB_PATH_PREFIX}/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", auth.as_str()),
            ],
        ));
        assert_eq!(status(&hub), 200);

        running.server.stop();
    }

    #[test]
    fn traversal_and_control_bytes_never_reach_a_route() {
        let running = Running::start(Limits::default(), Some(HubAuth::fixed(TOKEN)));
        let auth = bearer(TOKEN);
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Authorization", auth.as_str()),
        ];
        let paths = [
            format!("{HUB_PATH_PREFIX}/../{}/api/ping", running.prefix),
            format!("{HUB_PATH_PREFIX}/api/../api/ping"),
            format!(
                "{HUB_PATH_PREFIX}/api/session?id=%2E%2E%2F{}",
                running.prefix
            ),
            format!("{HUB_PATH_PREFIX}/api/saved?q=%0a"),
            format!("{HUB_PATH_PREFIX}/api/file?workspace=0123456789abcdef0123456789abcdef&path=../../etc/passwd"),
            format!("{HUB_PATH_PREFIX}/%2e%2e/{}/api/ping", running.prefix),
        ];
        for path in &paths {
            let answer = running.ask(&get(path, &headers));
            assert_eq!(status(&answer), 404, "`{path}` is refused: {answer}");
            assert_eq!(body(&answer), "not found");
            assert!(!answer.contains(&running.prefix));
            assert!(!answer.contains(TOKEN));
        }

        let raw = format!(
            "GET {HUB_PATH_PREFIX}/api/%01ping HTTP/1.1\r\nHost: {DNS}\r\nTailscale-User-Login: {OWNER}\r\nAuthorization: {auth}\r\n\r\n"
        );
        let refused = running.ask(&raw);
        assert!(
            matches!(status(&refused), 400 | 404),
            "a raw control byte is refused: {refused}"
        );
        assert!(!refused.contains(&running.prefix));
        assert!(!refused.contains(TOKEN));

        // The same credential still reaches ping when the path is clean.
        let ping = running.ask(&get(&format!("{HUB_PATH_PREFIX}/api/ping"), &headers));
        assert_eq!(status(&ping), 200);

        running.server.stop();
    }

    #[test]
    fn the_phone_entry_point_keeps_its_prefix_and_needs_no_hub_header() {
        let running = Running::start(Limits::default(), Some(HubAuth::fixed(TOKEN)));
        let ping = running.ask(&get(
            &format!("/{}/api/ping", running.prefix),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(status(&ping), 200);
        assert_eq!(body(&ping), r#"{"ok":true}"#);
        let without_prefix = running.ask(&get(
            "/api/ping",
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(status(&without_prefix), 404);
        assert_eq!(body(&without_prefix), "not found");
        running.server.stop();
    }

    #[test]
    fn the_token_is_loaded_from_the_phone_folder_beside_the_prefix() {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
        assert_eq!(
            prefix.path().parent(),
            Some(dir.path()),
            "the token shares the phone folder with the secret prefix"
        );
        crate::phone::prefix::write_atomic(
            &dir.path().join(HUB_AGENT_TOKEN_FILE),
            format!("{TOKEN}\n").as_bytes(),
            "hub agent token",
        )
        .expect("the token file is owner-only");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join(HUB_AGENT_TOKEN_FILE))
                .expect("the token file exists")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }

        let tailnet: Arc<dyn Tailnet> = CountingTailnet::new();
        let access = Access::with_live(
            Arc::new(Live::new()),
            tailnet,
            Arc::clone(&prefix),
            Limits::default(),
        );
        let server = Server::start(
            Config {
                port: 0,
                limits: Limits::default(),
            },
            Arc::new(access),
        )
        .expect("the server starts");
        let port = server
            .addresses()
            .into_iter()
            .find(|address| address.is_ipv4())
            .expect("the IPv4 loopback is bound")
            .port();
        let ask = |written: &str| {
            let mut socket =
                TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("the server listens");
            let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
            socket
                .write_all(written.as_bytes())
                .expect("the request is writable");
            let mut answer = String::new();
            let _ = socket.read_to_string(&mut answer);
            answer
        };

        let auth = bearer(TOKEN);
        let answer = ask(&get(
            &format!("{HUB_PATH_PREFIX}/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Authorization", auth.as_str()),
            ],
        ));
        assert_eq!(status(&answer), 200);
        assert_eq!(body(&answer), r#"{"ok":true}"#);
        server.stop();
    }

    #[test]
    fn agent_token_generate_save_read_and_clear_roundtrip_owner_only() {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));

        let token = super::generate_agent_token().expect("a generated token");
        let other = super::generate_agent_token().expect("another generated token");
        assert_ne!(token.expose(), other.expose());
        assert_eq!(token.expose().len(), 64);
        assert!(token
            .expose()
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
        assert!(
            !format!("{token:?}").contains(token.expose()),
            "Debug never reveals the token"
        );

        let path = dir.path().join(HUB_AGENT_TOKEN_FILE);
        super::save_agent_token(dir.path(), &token).expect("the token is saved");
        assert!(path.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path)
                .expect("the token file exists")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        assert_eq!(super::read_agent_token(dir.path()), Some(token.clone()));

        let auth = HubAuth::from_prefix(&prefix);
        let head = crate::phone::parse_head(
            format!(
                "GET {HUB_PATH_PREFIX}/api/ping HTTP/1.1\r\nHost: {DNS}\r\nTailscale-User-Login: {OWNER}\r\nAuthorization: Bearer {}\r\n\r\n",
                token.expose()
            )
            .as_bytes(),
            &Limits::default(),
        )
        .expect("a valid head")
        .expect("a complete head")
        .0;
        assert!(auth.authorized(&head));

        super::clear_agent_token(dir.path()).expect("the token is cleared");
        assert!(!path.exists());
        assert_eq!(super::read_agent_token(dir.path()), None);
        assert!(!auth.authorized(&head));
        super::clear_agent_token(dir.path()).expect("clearing an absent token is fine");
    }
}
