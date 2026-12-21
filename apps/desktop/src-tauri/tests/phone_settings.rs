//! Settings, account status, safe data export/import and phone push controls on
//! the phone bridge (pwa-parity S11, T13a).
//!
//! Every request goes through real loopback sockets. The tailnet and serve
//! answers are the test seams, the scratch folder holds the config, the phone
//! state and the seeded auth store outside the worktree, and no test runs a
//! shell, starts a real push request or touches the user's own files. The whole
//! file serializes on one environment lock because the settings seams resolve
//! their paths from the process environment, exactly as the desktop's do.

mod phone_seam;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::i18n::Language;
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::phone::{
    Config, Limits, PushPost, PushTransport, ServeRead, ServeStatus, Service, Tailnet,
};
use gentle_desk_lib::settings_commands::export_settings_from;
use gentle_runtime::app_config::{
    EditorPrefs, Font, FontSize, MarkdownView, Notifications, TerminalCursorStyle, TerminalPrefs,
    TerminalRightClick, TerminalShell, Theme,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const A: &str = "C:/dev/gentle/a.jsonl";
const ENV_NAMES: [&str; 5] = [
    "APPDATA",
    "LOCALAPPDATA",
    "GENTLE_SHELL_HOME",
    "GENTLE_PI_CONFIG_HOME",
    "GENTLE_SHELL_CONFIG_HOME",
];
const EXTRA_ENV: [&str; 1] = ["GENTLE_SHELL_BIN"];

static ENV_LOCK: Mutex<()> = Mutex::new(());

const WAIT: Duration = Duration::from_secs(5);

/// A transport that records every POST instead of reaching the network.
#[derive(Default)]
struct FakeTransport {
    posts: Mutex<Vec<PushPost>>,
}

impl FakeTransport {
    fn len(&self) -> usize {
        self.posts.lock().expect("the recorder").len()
    }
}

impl PushTransport for FakeTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        self.posts.lock().expect("the recorder").push(post.clone());
        Ok(201)
    }
}

/// One running phone bridge over an isolated environment and a scratch config.
struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    config_path: PathBuf,
    auth_path: PathBuf,
    root: PathBuf,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    _dir: tempfile::TempDir,
    _serial: MutexGuard<'static, ()>,
}

impl Phone {
    fn start() -> Self {
        Self::with(Limits::default())
    }

    fn with(limits: Limits) -> Self {
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let root = dir.path().to_path_buf();
        let home = root.join("home");
        let config_home = root.join("config");
        for folder in [
            root.join("appdata"),
            root.join("localappdata"),
            home.clone(),
            config_home.clone(),
        ] {
            std::fs::create_dir_all(&folder).expect("the scratch directory is creatable");
        }
        std::env::set_var("APPDATA", root.join("appdata"));
        std::env::set_var("LOCALAPPDATA", root.join("localappdata"));
        std::env::set_var("GENTLE_SHELL_HOME", &home);
        std::env::set_var("GENTLE_PI_CONFIG_HOME", &config_home);
        std::env::remove_var("GENTLE_SHELL_CONFIG_HOME");
        // A missing launcher makes a provider check fail without starting a
        // process; the phone answer must sanitize that reason.
        std::env::set_var("GENTLE_SHELL_BIN", root.join("no-such-shell"));

        let config_path = root.join("config.json");
        let auth_path = home.join("auth.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config_path,
        ))));
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(root.join("phone")),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config { port, limits },
            ));
            service.start()?;
            Ok(service)
        });
        holder.set_phone_service(Arc::clone(&service));
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("the recorder").extend(batch);
        }));
        arm_phone_live(&holder);
        arm_phone_actions(&holder);
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        let phone = Self {
            holder,
            service,
            port,
            prefix,
            config_path,
            auth_path,
            root,
            commands,
            _dir: dir,
            _serial: serial,
        };
        phone.open_desktop_chat(A);
        phone.taken();
        phone
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn get(&self, tail: &str) -> String {
        let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
        ask(self.port, &request("GET", &self.path(tail), &headers))
    }

    fn head(&self, tail: &str) -> String {
        let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
        ask(self.port, &request("HEAD", &self.path(tail), &headers))
    }

    fn post(&self, tail: &str, body: &str) -> String {
        self.post_at(tail, body, &[], &[])
    }

    fn post_at(&self, tail: &str, body: &str, extra: &[(&str, &str)], omit: &[&str]) -> String {
        let mut headers: Vec<(String, String)> = Vec::new();
        let named = |name: &str| extra.iter().any(|(added, _)| *added == name);
        for (name, value) in [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
        ] {
            if !omit.contains(&name) && !named(name) {
                headers.push((name.to_owned(), value.to_owned()));
            }
        }
        if !omit.contains(&"Content-Type") && !named("Content-Type") {
            headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        if !omit.contains(&"Content-Length") && !named("Content-Length") {
            headers.push(("Content-Length".to_owned(), body.len().to_string()));
        }
        for (name, value) in extra {
            headers.push(((*name).to_owned(), (*value).to_owned()));
        }
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &pairs)),
        )
    }

    fn seed_auth(&self, body: &str) {
        std::fs::write(&self.auth_path, body).expect("the scratch auth store is writable");
    }

    fn json(&self, tail: &str) -> serde_json::Value {
        let answer = self.get(tail);
        assert_eq!(status_of(&answer), 200, "`{tail}`: `{answer}`");
        serde_json::from_str(body_of(&answer)).expect("a JSON answer")
    }

    fn open_desktop_chat(&self, path: &str) {
        self.holder.dispatch(UiIntent::OpenChat {
            chat_id: path.to_owned(),
        });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }

    fn foreground(&self) -> Option<String> {
        self.holder.view().foreground_chat.clone()
    }

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
        for name in ENV_NAMES.iter().chain(EXTRA_ENV.iter()) {
            std::env::remove_var(name);
        }
    }
}

fn json_of(answer: &str) -> serde_json::Value {
    serde_json::from_str(body_of(answer))
        .unwrap_or_else(|error| panic!("`{answer}` is not JSON: {error}"))
}

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn valid_keys() -> (String, String) {
    let rng = SystemRandom::new();
    let private = ring::agreement::EphemeralPrivateKey::generate(&ring::agreement::ECDH_P256, &rng)
        .expect("ring generates a P-256 key");
    let public = private
        .compute_public_key()
        .expect("the public point is computable");
    let p256dh = URL_SAFE_NO_PAD.encode(public.as_ref());
    let mut auth = [0u8; 16];
    ring::rand::SecureRandom::fill(&rng, &mut auth).expect("the OS RNG answers");
    (p256dh, URL_SAFE_NO_PAD.encode(auth))
}

fn push_device_id(label: &str, created_at: f64) -> String {
    format!("{label}|{}", created_at as u64)
}

fn assert_no_machine_paths(phone: &Phone, answer: &str) {
    let root = phone.root.to_string_lossy();
    let raw = body_of(answer);
    assert!(
        !raw.contains(root.as_ref()),
        "the settings answer carries the scratch root path: `{answer}`"
    );
    assert!(
        !raw.contains(&phone.prefix),
        "the settings answer carries the secret prefix: `{answer}`"
    );
    assert!(
        !raw.contains(&phone.config_path.to_string_lossy().into_owned()),
        "the settings answer carries the config path: `{answer}`"
    );
}

/// The expected default Terminal/Editor shapes, from the config itself.
fn default_terminal() -> serde_json::Value {
    let prefs = TerminalPrefs::default();
    serde_json::json!({
        "shell": "auto",
        "font_size": prefs.font_size,
        "scrollback": prefs.scrollback,
        "cursor_blink": prefs.cursor_blink,
        "cursor_style": "block",
        "right_click": "smart"
    })
}

fn default_editor() -> serde_json::Value {
    let prefs = EditorPrefs::default();
    serde_json::json!({
        "markdown_view": "preview",
        "font_size": prefs.font_size,
        "tab_size": prefs.tab_size,
        "word_wrap": prefs.word_wrap,
        "highlight_limit_kb": prefs.highlight_limit_kb
    })
}

// ------------------------------------------------------------------ reading

#[test]
fn settings_get_answers_only_the_safe_preferences_and_phone_push() {
    let phone = Phone::start();
    phone.holder.update_config(|config| {
        config.add_workspace(r"C:\Users\me\secret-project");
        config.set_phone_access(true);
        config.set_skipped_update("9.9.9");
        true
    });

    let answer = phone.get("/api/settings");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let object = body.as_object().expect("one settings object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "account",
            "editor",
            "font",
            "font_size",
            "language",
            "notifications",
            "phone_push",
            "terminal",
            "theme"
        ],
        "only the settings view's fields travel"
    );
    assert_eq!(body["theme"], serde_json::json!("system"));
    assert_eq!(body["font"], serde_json::json!("system"));
    assert_eq!(body["font_size"], serde_json::json!("100"));
    assert_eq!(body["language"], serde_json::Value::Null);
    assert_eq!(body["notifications"], serde_json::json!("when-unfocused"));
    assert_eq!(body["terminal"], default_terminal());
    assert_eq!(body["editor"], default_editor());
    assert_eq!(
        body["account"],
        serde_json::json!([]),
        "no auth store is a ready account list with no providers"
    );
    assert_eq!(
        body["phone_push"],
        serde_json::json!({ "enabled": false, "devices": [] })
    );
    let raw = body_of(&answer);
    for forbidden in [
        "config_folder",
        "phone_access",
        "secret-project",
        "9.9.9",
        "prefix",
        "vapid",
        "endpoint",
        "p256dh",
    ] {
        assert!(
            !raw.contains(forbidden),
            "the safe settings view never carries `{forbidden}`: {raw}"
        );
    }
    assert_no_machine_paths(&phone, &answer);

    let head = phone.head("/api/settings");
    assert_eq!(status_of(&head), 200, "`{head}`");
    assert_eq!(body_of(&head), "", "HEAD carries no body");
}

#[test]
fn settings_reads_are_get_head_only_through_admission_and_spend_no_action() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

    for tail in ["/api/settings", "/api/settings/export"] {
        let post = phone.post(tail, "{}");
        assert_eq!(status_of(&post), 405, "POST `{tail}`: `{post}`");
        assert_eq!(body_of(&post), "this path does not take that method");
        for missing in [
            format!("{tail}/"),
            format!("{tail}/other"),
            format!("{tail}/s"),
        ] {
            let near = phone.get(&missing);
            assert_eq!(status_of(&near), 404, "`{missing}`: `{near}`");
            assert_eq!(body_of(&near), "not found");
        }
    }

    // The whole admission pipeline still gates the reads.
    let outside = ask(phone.port, &request("GET", "/api/settings", &headers));
    assert_eq!(status_of(&outside), 404, "`{outside}`");
    let wrong_owner = ask(
        phone.port,
        &request(
            "GET",
            &phone.path("/api/settings"),
            &[("Host", DNS), ("Tailscale-User-Login", "other@example.com")],
        ),
    );
    assert_eq!(status_of(&wrong_owner), 403, "`{wrong_owner}`");
    let wrong_host = ask(
        phone.port,
        &request(
            "GET",
            &phone.path("/api/settings"),
            &[("Host", "evil.example"), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(status_of(&wrong_host), 403, "`{wrong_host}`");

    // Reads are never charged to the action budget: one action is still there
    // after several settings reads.
    for _ in 0..3 {
        assert_eq!(status_of(&phone.get("/api/settings")), 200);
        assert_eq!(status_of(&phone.get("/api/settings/export")), 200);
    }
    let first = phone.post("/api/settings/theme", r#"{"theme":"dark"}"#);
    assert_eq!(status_of(&first), 200, "`{first}`");
    let spent = phone.post("/api/settings/font", r#"{"font":"arial","size":"90"}"#);
    assert_eq!(status_of(&spent), 429, "`{spent}`");
    assert_eq!(
        phone.holder.config_value().font,
        Font::System,
        "the refused action changed nothing"
    );
}

#[test]
fn settings_account_lists_provider_names_without_values_or_paths() {
    let phone = Phone::start();
    phone.seed_auth(
        r#"{
            "anthropic": {"type": "oauth", "access": "sk-ANT-SECRET", "refresh": "rt-REFRESH-SECRET"},
            "commandcode": {"type": "api_key", "key": "cc-KEY-SECRET"}
        }"#,
    );

    let answer = phone.get("/api/settings");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let account = body["account"].as_array().expect("an account list");
    let names: Vec<&str> = account
        .iter()
        .map(|row| row["name"].as_str().expect("a provider name"))
        .collect();
    assert_eq!(names, ["anthropic", "commandcode"]);
    for row in account {
        let keys: Vec<&str> = row
            .as_object()
            .expect("a provider row")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys.len(),
            3,
            "the row carries name, status and reason only"
        );
        assert!(row.get("name").is_some());
        assert!(row.get("status").is_some());
        assert!(row.get("reason").is_some());
    }
    let raw = body_of(&answer);
    for secret in [
        "sk-ANT-SECRET",
        "rt-REFRESH-SECRET",
        "cc-KEY-SECRET",
        "api_key",
        "oauth",
    ] {
        assert!(
            !raw.contains(secret),
            "the account answer never carries `{secret}`: {raw}"
        );
    }
    assert_no_machine_paths(&phone, &answer);
}

#[test]
fn settings_phone_push_lists_enabled_and_devices_without_endpoint_or_keys() {
    let phone = Phone::start();
    phone.holder.set_phone_push(true);
    let (p256dh, auth) = valid_keys();
    let endpoint = "https://fcm.googleapis.com/fcm/send/token-settings";
    phone
        .service
        .push_store()
        .expect("the push store opens")
        .subscribe(
            endpoint,
            &p256dh,
            &auth,
            Some("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/120.0 Safari/537.36"),
        )
        .expect("a valid subscription");

    let body = phone.json("/api/settings");
    assert_eq!(body["phone_push"]["enabled"], serde_json::json!(true));
    let devices = body["phone_push"]["devices"]
        .as_array()
        .expect("a devices list");
    assert_eq!(devices.len(), 1);
    let device = devices[0].as_object().expect("one device row");
    let mut keys: Vec<&str> = device.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["created_at", "label", "last_push_at", "last_result"],
        "only the safe device fields travel"
    );
    assert_eq!(device["label"], serde_json::json!("Android · Chrome"));
    let raw = serde_json::to_string(&body).unwrap();
    assert!(!raw.contains(endpoint), "the endpoint never travels: {raw}");
    assert!(
        !raw.contains(&p256dh),
        "the browser key never travels: {raw}"
    );
    assert!(!raw.contains(&auth), "the auth secret never travels: {raw}");
    assert_no_machine_paths(&phone, &phone.get("/api/settings"));

    phone.holder.set_phone_push(false);
    let off = phone.json("/api/settings");
    assert_eq!(off["phone_push"]["enabled"], serde_json::json!(false));
    assert_eq!(off["phone_push"]["devices"], serde_json::json!([]));
}

// ------------------------------------------------------------------ actions

#[test]
fn settings_theme_font_language_and_notifications_apply_and_reflect() {
    let phone = Phone::start();
    let foreground = phone.foreground();
    let theme = phone.post("/api/settings/theme", r#"{"theme":"Gentle"}"#);
    assert_eq!(status_of(&theme), 200, "`{theme}`");
    assert_eq!(body_of(&theme), r#"{"ok":true}"#);
    assert_eq!(phone.holder.config_value().theme, Theme::Gentle);

    let font = phone.post(
        "/api/settings/font",
        r#"{"font":"georgia","font_size":"110"}"#,
    );
    assert_eq!(status_of(&font), 200, "`{font}`");
    assert_eq!(phone.holder.config_value().font, Font::Georgia);
    assert_eq!(phone.holder.config_value().font_size, FontSize::S110);
    // `size` is the compact spelling of the same body field.
    let alias = phone.post("/api/settings/font", r#"{"font":"verdana","size":"125"}"#);
    assert_eq!(status_of(&alias), 200, "`{alias}`");
    assert_eq!(phone.holder.config_value().font, Font::Verdana);
    assert_eq!(phone.holder.config_value().font_size, FontSize::S125);

    let spanish = phone.post("/api/settings/language", r#"{"language":"es"}"#);
    assert_eq!(status_of(&spanish), 200, "`{spanish}`");
    assert_eq!(phone.holder.config_value().language, Some(Language::Es));
    let cleared = phone.post("/api/settings/language", r#"{"language":null}"#);
    assert_eq!(status_of(&cleared), 200, "`{cleared}`");
    assert_eq!(phone.holder.config_value().language, None);

    let notifications = phone.post("/api/settings/notifications", r#"{"mode":"off"}"#);
    assert_eq!(status_of(&notifications), 200, "`{notifications}`");
    assert_eq!(
        phone.holder.config_value().notifications,
        Notifications::Off
    );

    let body = phone.json("/api/settings");
    assert_eq!(body["theme"], serde_json::json!("Gentle"));
    assert_eq!(body["font"], serde_json::json!("verdana"));
    assert_eq!(body["font_size"], serde_json::json!("125"));
    assert_eq!(body["language"], serde_json::Value::Null);
    assert_eq!(body["notifications"], serde_json::json!("off"));
    assert_eq!(
        phone.foreground(),
        foreground,
        "a settings action never moves the foreground chat"
    );
    assert_eq!(phone.taken(), Vec::new(), "no chat command is emitted");
    assert_no_machine_paths(&phone, &phone.get("/api/settings"));
}

#[test]
fn settings_terminal_and_editor_apply_and_reset() {
    let phone = Phone::start();
    let terminal = phone.post(
        "/api/settings/terminal",
        r#"{"shell":"pwsh","font_size":15,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#,
    );
    assert_eq!(status_of(&terminal), 200, "`{terminal}`");
    assert_eq!(
        phone.holder.config_value().terminal,
        TerminalPrefs {
            shell: TerminalShell::Pwsh,
            font_size: 15,
            scrollback: 2000,
            cursor_blink: false,
            cursor_style: TerminalCursorStyle::Underline,
            right_click: TerminalRightClick::Paste,
        }
    );
    let editor = phone.post(
        "/api/settings/editor",
        r#"{"markdown_view":"edit","font_size":16,"tab_size":4,"word_wrap":true,"highlight_limit_kb":512}"#,
    );
    assert_eq!(status_of(&editor), 200, "`{editor}`");
    assert_eq!(
        phone.holder.config_value().editor,
        EditorPrefs {
            markdown_view: MarkdownView::Edit,
            font_size: 16,
            tab_size: 4,
            word_wrap: true,
            highlight_limit_kb: 512,
        }
    );
    let body = phone.json("/api/settings");
    assert_eq!(body["terminal"]["shell"], serde_json::json!("pwsh"));
    assert_eq!(body["terminal"]["font_size"], serde_json::json!(15));
    assert_eq!(body["editor"]["markdown_view"], serde_json::json!("edit"));
    assert_eq!(body["editor"]["highlight_limit_kb"], serde_json::json!(512));

    let reset_terminal = phone.post("/api/settings/terminal/reset", "{}");
    assert_eq!(status_of(&reset_terminal), 200, "`{reset_terminal}`");
    assert_eq!(body_of(&reset_terminal), r#"{"ok":true}"#);
    assert_eq!(
        phone.holder.config_value().terminal,
        TerminalPrefs::default()
    );
    let reset_editor = phone.post("/api/settings/editor/reset", "{}");
    assert_eq!(status_of(&reset_editor), 200, "`{reset_editor}`");
    assert_eq!(phone.holder.config_value().editor, EditorPrefs::default());

    let body = phone.json("/api/settings");
    assert_eq!(body["terminal"], default_terminal());
    assert_eq!(body["editor"], default_editor());
}

#[test]
fn settings_actions_reject_bad_bodies_and_leave_the_config_untouched() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    phone.holder.update_config(|config| {
        config.set_theme(Theme::Light);
        config.set_font(Font::Arial);
        true
    });
    let before = phone.holder.config_value();
    let cases: Vec<(&str, Vec<String>)> = vec![
        (
            "/api/settings/theme",
            vec![
                r#"{"theme":"neon"}"#.to_owned(),
                r#"{"theme":"dark","extra":1}"#.to_owned(),
                r#"{"theme":1}"#.to_owned(),
                r#"{}"#.to_owned(),
                r#"{"theme":"dark","theme":"dark"}"#.to_owned(),
                r#"{"theme":"da\u0000rk"}"#.to_owned(),
                r#"{"theme":"dark"} trailing"#.to_owned(),
            ],
        ),
        (
            "/api/settings/font",
            vec![
                r#"{"font":"comic","size":"100"}"#.to_owned(),
                r#"{"font":"arial","size":"150"}"#.to_owned(),
                r#"{"font":"arial","size":"100","extra":true}"#.to_owned(),
                r#"{"font":"arial"}"#.to_owned(),
                r#"{"font":1,"size":"100"}"#.to_owned(),
                r#"{"font":"arial","size":100}"#.to_owned(),
                r#"{"font":"arial","size":"100","font_size":"110"}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/language",
            vec![
                r#"{"language":"fr"}"#.to_owned(),
                r#"{"language":1}"#.to_owned(),
                r#"{"language":"es","extra":1}"#.to_owned(),
                r#"{}"#.to_owned(),
                "[]".to_owned(),
                r#"{"language":"e\u0000s"}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/notifications",
            vec![
                r#"{"mode":"always"}"#.to_owned(),
                r#"{"mode":"off","extra":true}"#.to_owned(),
                r#"{"mode":true}"#.to_owned(),
                r#"{}"#.to_owned(),
                r#"{"mode":"o\u0000ff"}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/terminal",
            vec![
                r#"{"shell":"fish","font_size":15,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":9,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":25,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":99,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":10001,"cursor_blink":false,"cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":2000,"cursor_blink":false,"cursor_style":"wave","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":2000,"cursor_blink":"no","cursor_style":"underline","right_click":"paste"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline"}"#.to_owned(),
                r#"{"shell":"pwsh","font_size":15,"scrollback":2000,"cursor_blink":false,"cursor_style":"underline","right_click":"paste","extra":1}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/editor",
            vec![
                r#"{"markdown_view":"reader","font_size":16,"tab_size":4,"word_wrap":true,"highlight_limit_kb":512}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":9,"tab_size":4,"word_wrap":true,"highlight_limit_kb":512}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":16,"tab_size":3,"word_wrap":true,"highlight_limit_kb":512}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":16,"tab_size":4,"word_wrap":true,"highlight_limit_kb":31}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":16,"tab_size":4,"word_wrap":true,"highlight_limit_kb":1025}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":16,"tab_size":4,"word_wrap":"yes","highlight_limit_kb":512}"#.to_owned(),
                r#"{"markdown_view":"edit","font_size":16,"tab_size":4,"word_wrap":true,"highlight_limit_kb":512,"extra":1}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/terminal/reset",
            vec![r#"{"extra":1}"#.to_owned(), r#"{"x":true}"#.to_owned(), "null".to_owned()],
        ),
        (
            "/api/settings/editor/reset",
            vec![r#"{"extra":1}"#.to_owned(), r#"[]"#.to_owned(), "true".to_owned()],
        ),
        (
            "/api/settings/push",
            vec![
                r#"{"enabled":"yes"}"#.to_owned(),
                r#"{"enabled":true,"extra":1}"#.to_owned(),
                r#"{"on":true}"#.to_owned(),
                r#"{}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/push/remove",
            vec![
                r#"{"id":""}"#.to_owned(),
                r#"{"id":"a\u0000b"}"#.to_owned(),
                r#"{"id":1}"#.to_owned(),
                r#"{"id":"x","extra":1}"#.to_owned(),
                r#"{}"#.to_owned(),
            ],
        ),
        (
            "/api/settings/push/test",
            vec![r#"{"extra":1}"#.to_owned(), "[]".to_owned(), "true".to_owned()],
        ),
    ];
    for (tail, bodies) in cases {
        for body in bodies {
            let answer = phone.post(tail, &body);
            assert_eq!(status_of(&answer), 400, "`{tail}` `{body}`: `{answer}`");
            assert_eq!(
                body_of(&answer),
                "the body is not what this action takes",
                "`{tail}` `{body}`"
            );
            assert_eq!(
                phone.holder.config_value(),
                before,
                "`{tail}` `{body}` changed the config"
            );
        }
    }
}

#[test]
fn settings_actions_are_post_only_admitted_and_budgeted() {
    let phone = Phone::start();
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
    let actions = [
        "/api/settings/import",
        "/api/settings/theme",
        "/api/settings/font",
        "/api/settings/language",
        "/api/settings/notifications",
        "/api/settings/terminal",
        "/api/settings/terminal/reset",
        "/api/settings/editor",
        "/api/settings/editor/reset",
        "/api/settings/push",
        "/api/settings/push/remove",
        "/api/settings/push/test",
    ];
    for tail in actions {
        for method in ["GET", "HEAD"] {
            let answer = ask(phone.port, &request(method, &phone.path(tail), &headers));
            assert_eq!(status_of(&answer), 405, "{method} `{tail}`: `{answer}`");
        }
        for near in [
            format!("{tail}/"),
            format!("{tail}/extra"),
            format!("{tail}s"),
        ] {
            let answer = phone.post(&near, "{}");
            assert_eq!(status_of(&answer), 404, "`{near}`: `{answer}`");
        }
    }
    for tail in [
        "/api/settings",
        "/api/settings/export",
        "/api/settings/other",
        "/api/settings/terminal/other",
    ] {
        let answer = phone.post(tail, "{}");
        let expected = if matches!(tail, "/api/settings" | "/api/settings/export") {
            405
        } else {
            404
        };
        assert_eq!(status_of(&answer), expected, "POST `{tail}`: `{answer}`");
    }

    // Admission layers still gate each settings action.
    let theme_body = r#"{"theme":"dark"}"#;
    let no_samesite = phone.post_at("/api/settings/theme", theme_body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_samesite), 403, "`{no_samesite}`");
    assert_eq!(phone.holder.config_value().theme, Theme::System);
    let no_content_type = phone.post_at("/api/settings/theme", theme_body, &[], &["Content-Type"]);
    assert_eq!(status_of(&no_content_type), 415, "`{no_content_type}`");
    assert_eq!(phone.holder.config_value().theme, Theme::System);
    let wrong_owner = phone.post_at(
        "/api/settings/theme",
        theme_body,
        &[("Tailscale-User-Login", "other@example.com")],
        &["Tailscale-User-Login"],
    );
    assert_eq!(status_of(&wrong_owner), 403, "`{wrong_owner}`");
    assert_eq!(phone.holder.config_value().theme, Theme::System);
}

#[test]
fn settings_import_refuses_a_document_with_duplicate_keys_and_changes_nothing() {
    let phone = Phone::start();
    let before = export_settings_from(&phone.holder.config_value()).expect("the export builds");
    let duplicate_top = before.replace(r#""schema": 1,"#, r#""schema": 1, "schema": 1,"#);
    let duplicate_nested = before.replace(r#""terminal": {"#, r#""terminal": { "font_size": 15,"#);
    assert_ne!(duplicate_top, before);
    assert_ne!(duplicate_nested, before);
    for document in [duplicate_top, duplicate_nested] {
        let answer = phone.post("/api/settings/import", &document);
        assert_eq!(status_of(&answer), 400, "`{answer}`");
        let after = export_settings_from(&phone.holder.config_value()).expect("the export builds");
        assert_eq!(after, before, "a refused import changes nothing");
    }
}

// ------------------------------------------------------------ export / import

#[test]
fn settings_export_matches_the_desktop_document_and_import_roundtrips() {
    let phone = Phone::start();
    phone.holder.update_config(|config| {
        config.set_theme(Theme::Gentle);
        config.set_font(Font::Georgia);
        config.set_font_size(FontSize::S110);
        config.set_language(Language::Es);
        config.set_notifications(Notifications::Off);
        config.set_terminal_prefs(TerminalPrefs {
            shell: TerminalShell::Pwsh,
            font_size: 15,
            scrollback: 2000,
            cursor_blink: false,
            cursor_style: TerminalCursorStyle::Underline,
            right_click: TerminalRightClick::Paste,
        });
        config.set_editor_prefs(EditorPrefs {
            markdown_view: MarkdownView::Edit,
            font_size: 16,
            tab_size: 4,
            word_wrap: true,
            highlight_limit_kb: 512,
        });
        config.add_workspace(r"C:\Users\me\keep-me");
        config.set_phone_access(true);
        config.set_phone_push(true);
        config.set_skipped_update("1.2.3");
        true
    });

    let export = phone.get("/api/settings/export");
    assert_eq!(status_of(&export), 200, "`{export}`");
    let expected = export_settings_from(&phone.holder.config_value()).expect("the export builds");
    assert_eq!(
        body_of(&export),
        expected,
        "the phone export is the desktop's own document"
    );
    let document: serde_json::Value = serde_json::from_str(body_of(&export)).unwrap();
    for unsafe_key in [
        "workspaces",
        "phone",
        "phone_access",
        "phone_push",
        "window",
        "panel_widths",
        "credentials",
        "auth",
    ] {
        assert!(
            !document.to_string().contains(unsafe_key),
            "the export carries no `{unsafe_key}`"
        );
    }
    assert!(!body_of(&export).contains("keep-me"));
    assert_no_machine_paths(&phone, &export);

    // Change the safe prefs, then import the exported document back.
    phone.holder.update_config(|config| {
        config.set_theme(Theme::Dark);
        config.set_font(Font::Arial);
        config.set_font_size(FontSize::S90);
        config.language = None;
        config.set_notifications(Notifications::WhenUnfocused);
        config.terminal = TerminalPrefs::default();
        config.editor = EditorPrefs::default();
        true
    });
    let body = body_of(&export).to_owned();
    let imported = phone.post("/api/settings/import", &body);
    assert_eq!(status_of(&imported), 200, "`{imported}`");
    assert_eq!(body_of(&imported), r#"{"ok":true}"#);
    let after = phone.holder.config_value();
    assert_eq!(after.theme, Theme::Gentle);
    assert_eq!(after.font, Font::Georgia);
    assert_eq!(after.font_size, FontSize::S110);
    assert_eq!(after.language, Some(Language::Es));
    assert_eq!(after.notifications, Notifications::Off);
    assert_eq!(after.terminal.shell, TerminalShell::Pwsh);
    assert_eq!(after.editor.markdown_view, MarkdownView::Edit);
    assert_eq!(after.workspaces.len(), 1, "import never touches workspaces");
    assert_eq!(after.workspaces[0].path, r"C:\Users\me\keep-me");
    assert!(after.phone_access, "import never turns phone access off");
    assert!(after.phone_push, "import never touches the push flag");
    assert_eq!(after.skipped_update.as_deref(), Some("1.2.3"));

    let view = phone.json("/api/settings");
    assert_eq!(view["theme"], serde_json::json!("Gentle"));
    assert_eq!(view["font"], serde_json::json!("georgia"));
    assert_eq!(view["font_size"], serde_json::json!("110"));
    assert_eq!(view["language"], serde_json::json!("es"));
}

#[test]
fn settings_import_rejects_unsafe_or_invalid_documents_and_keeps_the_config() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    phone.holder.update_config(|config| {
        config.set_theme(Theme::Light);
        config.add_workspace(r"C:\dev\keep");
        true
    });
    let before = phone.holder.config_value();
    let valid: serde_json::Value = serde_json::from_str(
        &export_settings_from(&phone.holder.config_value()).expect("the export builds"),
    )
    .unwrap();

    let mut cases: Vec<String> = Vec::new();
    for (key, value) in [
        ("workspaces", serde_json::json!([])),
        ("phone", serde_json::json!({"on": false})),
        ("window", serde_json::json!(null)),
        ("panel_widths", serde_json::json!({})),
        ("credentials", serde_json::json!({"anthropic": "sk-SECRET"})),
        ("unknown", serde_json::json!(true)),
    ] {
        let mut doc = valid.clone();
        doc[key] = value;
        cases.push(doc.to_string());
    }
    for (section, field, value) in [
        ("terminal", "font_size", serde_json::json!(99)),
        ("terminal", "scrollback", serde_json::json!(1)),
        ("terminal", "shell", serde_json::json!("fish")),
        ("editor", "font_size", serde_json::json!(1)),
        ("editor", "tab_size", serde_json::json!(3)),
        ("editor", "highlight_limit_kb", serde_json::json!(99999)),
        ("editor", "markdown_view", serde_json::json!("reader")),
    ] {
        let mut doc = valid.clone();
        doc[section][field] = value;
        cases.push(doc.to_string());
    }
    for (field, value) in [
        ("kind", serde_json::json!("something-else")),
        ("schema", serde_json::json!(2)),
        ("schema", serde_json::json!("1")),
        ("theme", serde_json::json!("neon")),
        ("font", serde_json::json!("comic")),
        ("font_size", serde_json::json!("150")),
        ("language", serde_json::json!("fr")),
        ("notifications", serde_json::json!("always")),
    ] {
        let mut doc = valid.clone();
        doc[field] = value;
        cases.push(doc.to_string());
    }
    let mut missing = valid.clone();
    missing.as_object_mut().unwrap().remove("theme");
    cases.push(missing.to_string());
    cases.push("{ not json".to_owned());
    cases.push("[]".to_owned());
    cases.push(String::new());

    for body in cases {
        let answer = phone.post("/api/settings/import", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(
            body_of(&answer),
            "the body is not what this action takes",
            "`{body}`"
        );
        assert_eq!(
            phone.holder.config_value(),
            before,
            "`{body}` changed the config"
        );
    }
}

// ------------------------------------------------------------------ push

#[test]
fn settings_push_toggles_removes_and_sends_a_test_without_network() {
    let phone = Phone::start();
    let transport = Arc::new(FakeTransport::default());
    phone
        .service
        .set_push_transport(Arc::clone(&transport) as Arc<dyn PushTransport>);

    // Off stays a clear no-op test: nothing is stored or sent.
    let off_test = phone.post("/api/settings/push/test", "{}");
    assert_eq!(status_of(&off_test), 200, "`{off_test}`");
    assert_eq!(body_of(&off_test), r#"{"ok":true}"#);
    assert_eq!(transport.len(), 0, "push off sends no test notification");

    let enabled = phone.post("/api/settings/push", r#"{"enabled":true}"#);
    assert_eq!(status_of(&enabled), 200, "`{enabled}`");
    assert!(phone.holder.config_value().phone_push);
    assert!(
        !phone.holder.config_value().phone_access,
        "the push action never changes phone access"
    );
    assert!(phone.service.push_enabled());

    let (p256dh, auth) = valid_keys();
    let endpoint = "https://fcm.googleapis.com/fcm/send/token-settings-test";
    let store = phone.service.push_store().expect("the push store opens");
    store.public_key().expect("the VAPID key is generated");
    store
        .subscribe(
            endpoint,
            &p256dh,
            &auth,
            Some("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/120.0 Safari/537.36"),
        )
        .expect("a valid subscription");

    let settings = phone.json("/api/settings");
    assert_eq!(settings["phone_push"]["enabled"], serde_json::json!(true));
    let device = &settings["phone_push"]["devices"][0];
    let label = device["label"].as_str().expect("a device label");
    let created_at = device["created_at"].as_f64().expect("a device timestamp");
    let id = push_device_id(label, created_at);
    let raw = serde_json::to_string(&settings).unwrap();
    assert!(!raw.contains(endpoint), "the endpoint never travels");
    assert!(!raw.contains(&p256dh), "the p256dh key never travels");
    assert!(!raw.contains(&auth), "the auth secret never travels");

    let test = phone.post("/api/settings/push/test", "{}");
    assert_eq!(status_of(&test), 200, "`{test}`");
    wait_for("the test push to reach the fake transport", || {
        (transport.len() == 1).then_some(())
    });

    let unknown = phone.post(
        "/api/settings/push/remove",
        r#"{"id":"Android \u00b7 Chrome|1"}"#,
    );
    assert_eq!(status_of(&unknown), 404, "`{unknown}`");
    assert_eq!(body_of(&unknown), "not found");
    assert_eq!(
        phone
            .service
            .push_store()
            .expect("the push store opens")
            .subscriptions()
            .expect("readable")
            .len(),
        1,
        "an unknown id removes nothing"
    );

    let removed = phone.post(
        "/api/settings/push/remove",
        &serde_json::json!({ "id": id }).to_string(),
    );
    assert_eq!(status_of(&removed), 200, "`{removed}`");
    assert_eq!(body_of(&removed), r#"{"ok":true}"#);
    assert!(
        phone
            .service
            .push_store()
            .expect("the push store opens")
            .subscriptions()
            .expect("readable")
            .is_empty(),
        "the matching device is removed"
    );
    let after = phone.json("/api/settings");
    assert_eq!(
        after["phone_push"]["devices"],
        serde_json::json!([]),
        "the removed device leaves the settings view"
    );

    let disabled = phone.post("/api/settings/push", r#"{"enabled":false}"#);
    assert_eq!(status_of(&disabled), 200, "`{disabled}`");
    assert!(!phone.holder.config_value().phone_push);
    assert!(!phone.service.push_enabled());
    assert!(!phone.holder.config_value().phone_access);
    assert_eq!(phone.taken(), Vec::new(), "no chat command is emitted");
}
