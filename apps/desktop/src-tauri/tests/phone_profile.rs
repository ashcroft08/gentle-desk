//! Per-chat profiles on the phone bridge (pwa-parity S11, T13c): read-only
//! projection of a chat's profile, plus the closed refresh/apply/confirm routes
//! with the confirmation token kept Rust-side.
//!
//! Every request goes through real loopback sockets. The profile answers arrive
//! through the same shell notes a desktop child's answer takes
//! (`note_chat_profile` / `note_chat_apply`), so what is asserted is the exact
//! profile view the phone snapshot publishes and the exact commands the routes
//! hand to the chat's own child.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::i18n::Language;
use gentle_core::rpc::config_store::{self, StoreId, StoreValue};
use gentle_core::rpc::profile_apply::{
    ApplyMode, ApplyProfileOutcome, ConfirmationToken, NoteLevel, ProfileApply,
    ProfileConfirmation, ProfileNote,
};
use gentle_core::rpc::DesktopError;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::phone::{Config, Limits, ServeRead, ServeStatus, Service, Tailnet, Topic};
use gentle_desk_lib::settings::FileRead;
use gentle_runtime::chat_runtime::{ChatConfigRead, ChatProfileApply, PinsRead, StoreRead};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};
use serde_json::json;

const A: &str = "/sessions/a.jsonl";
const B: &str = "/sessions/b.jsonl";

const FRAMES: &str =
    include_str!("../../../../crates/gentle-core/tests/fixtures/desktop-rpc-profiles.json");
const SESSION: &str =
    include_str!("../../../../crates/runtime/tests/fixtures/session-profile.jsonl");
const CLEARED: &str = concat!(
    r#"{"type":"custom","customType":"gentle-pi.session-profile/v1","data":{"kind":"clear"}}"#,
    "\n",
);

fn chat(path: &str) -> ChatId {
    ChatId::of_session(path)
}

fn frames() -> serde_json::Value {
    serde_json::from_str(FRAMES).expect("the documented frames are JSON")
}

fn typed<T>(
    value: &serde_json::Value,
    store: StoreId,
    of: impl FnOnce(StoreValue) -> Option<T>,
) -> StoreRead<T> {
    let parsed = config_store::parse_store_value(store, value).expect("a documented value");
    StoreRead::Read(of(parsed).expect("the value of the store that was asked for"))
}

fn pins_frame() -> serde_json::Value {
    let mut answer = frames()["pins_value"].clone();
    answer["writeTargets"] = json!([]);
    answer
}

fn pins_of(answer: &serde_json::Value) -> StoreRead<PinsRead> {
    let projection =
        config_store::parse_config_projection(answer).expect("a documented pins projection");
    let Some(StoreValue::Pins(value)) = projection.value.clone() else {
        panic!("the pins store answered a pins value");
    };
    StoreRead::Read(PinsRead::of(value, &projection))
}

/// The documented read: profiles, fallback chains and pins all answered.
fn documented() -> ChatConfigRead {
    let frames = frames();
    ChatConfigRead {
        profiles: typed(
            &frames["profiles_data"],
            StoreId::Profiles,
            |value| match value {
                StoreValue::Profiles(document) => Some(document),
                _ => None,
            },
        ),
        fallbacks: typed(
            &frames["fallbacks_data"],
            StoreId::ProfileFallbacks,
            |value| match value {
                StoreValue::Fallbacks(document) => Some(document),
                _ => None,
            },
        ),
        pins: pins_of(&pins_frame()),
    }
}

/// A second chat's own profile document, so two chats can be told apart.
fn documented_as(active: &str) -> ChatConfigRead {
    let mut frames = frames();
    frames["profiles_data"]["active"] = json!(active);
    frames["profiles_data"]["profiles"] = json!({
        active: { "orchestrator": { "model": "provider/other" } }
    });
    frames["profiles_data"]["workflow"] = json!({});
    ChatConfigRead {
        profiles: typed(
            &frames["profiles_data"],
            StoreId::Profiles,
            |value| match value {
                StoreValue::Profiles(document) => Some(document),
                _ => None,
            },
        ),
        ..ChatConfigRead::unasked()
    }
}

fn session_files() -> FileRead {
    Arc::new(move |path: &Path, _language: Language| {
        let text = if path.to_string_lossy().contains("a.jsonl") {
            CLEARED
        } else {
            SESSION
        };
        Ok(Some(text.to_owned()))
    })
}

/// The dialog a child answers to an apply of `team` as default, with its own
/// token.
fn asking(
    profile: &str,
    mode: ApplyMode,
    title: &str,
    message: &str,
    token: &str,
) -> ChatProfileApply {
    ChatProfileApply {
        result: ApplyProfileOutcome::ConfirmationRequired(ProfileConfirmation {
            profile: profile.to_owned(),
            mode,
            title: title.to_owned(),
            message: message.to_owned(),
            token: ConfirmationToken::parse(token).expect("a valid token"),
        }),
        read: None,
    }
}

fn applied(notes: &[&str]) -> ChatProfileApply {
    ChatProfileApply {
        result: ApplyProfileOutcome::Applied(ProfileApply {
            profile: "team".to_owned(),
            mode: ApplyMode::Default,
            notes: notes
                .iter()
                .map(|text| ProfileNote {
                    level: NoteLevel::Info,
                    text: (*text).to_owned(),
                })
                .collect(),
        }),
        read: Some(documented()),
    }
}

fn not_applied(notes: &[&str]) -> ChatProfileApply {
    ChatProfileApply {
        result: ApplyProfileOutcome::NotApplied(ProfileApply {
            profile: "team".to_owned(),
            mode: ApplyMode::Default,
            notes: notes
                .iter()
                .map(|text| ProfileNote {
                    level: NoteLevel::Warning,
                    text: (*text).to_owned(),
                })
                .collect(),
        }),
        read: None,
    }
}

fn refused(code: &str) -> ChatProfileApply {
    ChatProfileApply {
        result: ApplyProfileOutcome::UnknownProfile(DesktopError {
            code: code.to_owned(),
            message: "fixed".to_owned(),
        }),
        read: None,
    }
}

struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    _dir: tempfile::TempDir,
}

impl Phone {
    fn start() -> Self {
        Self::with(Limits::default())
    }

    fn with(limits: Limits) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let config = dir.path().join("config.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config,
        ))));
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(dir.path().join("phone")),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config { port, limits },
            ));
            service.start()?;
            Ok(service)
        });
        holder.set_phone_service(Arc::clone(&service));
        holder.arm_session_files(session_files(), PathBuf::from("/sessions"));
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("the recorder").extend(batch);
        }));
        gentle_desk_lib::bridge::arm_phone_actions(&holder);
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        let phone = Self {
            holder,
            service,
            port,
            prefix,
            commands,
            _dir: dir,
        };
        phone.open_chats();
        phone
    }

    /// Two chats open, `A` in front: the phone acts on `B` while the window stays.
    fn open_chats(&self) {
        for path in [B, A] {
            let chat = chat(path);
            self.holder.dispatch(UiIntent::OpenChat {
                chat_id: path.to_owned(),
            });
            self.holder.fold_input(Input::ChatOpened { chat });
        }
    }

    fn id(path: &str) -> String {
        chat(path).as_str().to_owned()
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn post(&self, tail: &str, body: &str) -> String {
        self.post_with(tail, body, &[], &[])
    }

    fn post_with(&self, tail: &str, body: &str, extra: &[(&str, &str)], omit: &[&str]) -> String {
        let headers = self.headers(extra, omit, body);
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        self.ask(&format!(
            "{}{body}",
            request("POST", &self.path(tail), &pairs)
        ))
    }

    fn headers(&self, extra: &[(&str, &str)], omit: &[&str], body: &str) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = Vec::new();
        let named = |name: &str| extra.iter().any(|(added, _)| *added == name);
        for (name, value) in [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
        ] {
            if omit.contains(&name) || named(name) {
                continue;
            }
            headers.push((name.to_owned(), value.to_owned()));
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
        headers
    }

    fn ask(&self, written: &str) -> String {
        ask(self.port, written)
    }

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    fn snapshot_raw(&self, path: &str) -> String {
        self.holder
            .phone_snapshot(&Topic::Chat(Self::id(path)))
            .expect("the chat is open")
    }

    fn snapshot(&self, path: &str) -> serde_json::Value {
        serde_json::from_str(&self.snapshot_raw(path)).expect("one JSON document")
    }

    fn note_profile(
        &self,
        path: &str,
        read: &ChatConfigRead,
    ) -> gentle_desk_lib::contract::ViewState {
        self.holder
            .note_chat_profile(&chat(path), read)
            .expect("an open chat's read is noted")
    }

    fn note_apply(
        &self,
        path: &str,
        attempt: &ChatProfileApply,
    ) -> gentle_desk_lib::contract::ViewState {
        self.holder
            .note_chat_apply(&chat(path), attempt)
            .expect("an open chat's apply answer is noted")
    }

    fn foreground(&self) -> Option<String> {
        self.holder.view().foreground_chat.clone()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

fn has_token_key(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(object) => {
            object.contains_key("token") || object.values().any(has_token_key)
        }
        serde_json::Value::Array(items) => items.iter().any(has_token_key),
        _ => false,
    }
}

#[test]
fn the_projection_carries_each_chats_own_profile_and_never_the_token() {
    let phone = Phone::start();

    // Before any read, a chat's profile is absent.
    assert!(phone.snapshot(B).get("profile").is_none());
    assert!(phone.snapshot(A).get("profile").is_none());

    phone.note_profile(B, &documented());
    phone.note_profile(A, &documented_as("other"));

    let b = phone.snapshot(B);
    let profile_b = b["profile"].as_object().expect("B's own profile");
    assert_eq!(profile_b["chat_id"], Phone::id(B));
    assert_eq!(profile_b["bound"], "team");
    assert_eq!(profile_b["bound_from_session_file"], true);
    assert_eq!(profile_b["bound_origin"], "local");
    assert_eq!(profile_b["default_profile"], "team");
    assert_eq!(profile_b["profiles"][0]["name"], "team");
    assert!(
        profile_b["pins"]["layers"]
            .as_array()
            .is_some_and(|layers| !layers.is_empty()),
        "the chat's own pin layers travel"
    );
    assert_eq!(profile_b["stores"]["profiles"], "read");
    assert_eq!(profile_b["stores"]["fallbacks"], "read");
    assert_eq!(profile_b["stores"]["pins"], "read");
    assert_eq!(profile_b["applying"], false);

    // A is the foreground chat and carries its OWN profile, not B's.
    let a = phone.snapshot(A);
    let profile_a = a["profile"].as_object().expect("A's own profile");
    assert_eq!(profile_a["chat_id"], Phone::id(A));
    assert!(profile_a["bound"].is_null());
    assert_eq!(profile_a["bound_from_session_file"], false);
    assert_eq!(profile_a["default_profile"], "other");
    assert_eq!(profile_a["profiles"][0]["name"], "other");

    // A pending confirmation reaches B's snapshot verbatim, tokenless.
    let secret = "secret-token-1";
    phone.note_apply(
        B,
        &asking(
            "team",
            ApplyMode::Default,
            "Apply team?",
            "Writes defaults.",
            secret,
        ),
    );
    let raw = phone.snapshot_raw(B);
    assert!(!raw.contains(secret), "the token never leaves Rust: {raw}");
    let b = phone.snapshot(B);
    let confirmation = &b["profile"]["apply_confirmation"];
    assert_eq!(confirmation["profile"], "team");
    assert_eq!(confirmation["mode"], "default");
    assert_eq!(confirmation["title"], "Apply team?");
    assert_eq!(confirmation["message"], "Writes defaults.");
    assert!(confirmation.get("token").is_none());
    assert!(!has_token_key(&b), "no nested token anywhere: {b}");
    assert!(phone.snapshot(A)["profile"]["apply_confirmation"].is_null());
}

#[test]
fn refreshing_and_projecting_chat_b_never_moves_the_desktop_foreground() {
    let phone = Phone::start();
    phone.note_profile(A, &documented_as("other"));
    let desktop_before = phone.holder.view().chat_profile.clone();
    assert_eq!(
        desktop_before.as_ref().map(|view| view.chat_id.clone()),
        Some(Phone::id(A)),
        "the window draws A's own profile"
    );

    let answer = phone.post(
        "/api/profile/refresh",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::ReadChatProfile { chat: chat(B) }],
        "the read goes to B's own child"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window stays on A"
    );

    phone.note_profile(B, &documented());
    let _ = phone.snapshot(B);
    let desktop_after = phone.holder.view().chat_profile.clone();
    assert_eq!(
        desktop_after, desktop_before,
        "a read or projection of B never changes what the desktop shows for A"
    );
    assert_eq!(
        phone.snapshot(A)["profile"]["default_profile"],
        "other",
        "A's phone profile stays its own"
    );
    assert_eq!(phone.snapshot(B)["profile"]["default_profile"], "team");
}

#[test]
fn apply_posts_send_the_profile_and_mode_without_a_confirmation() {
    for (wire, expected) in [
        ("session", ApplyMode::Session),
        ("default", ApplyMode::Default),
    ] {
        let phone = Phone::start();
        phone.note_profile(B, &documented());
        let answer = phone.post(
            "/api/profile/apply",
            &format!(
                r#"{{"chat":"{}","profile":"team","mode":"{wire}"}}"#,
                Phone::id(B)
            ),
        );
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        assert_eq!(body_of(&answer), r#"{"ok":true}"#);
        assert_eq!(
            phone.taken(),
            vec![ChatCommand::ApplyChatProfile {
                chat: chat(B),
                profile: "team".to_owned(),
                mode: expected,
                confirmation: None,
            }]
        );
        assert_eq!(phone.snapshot(B)["profile"]["applying"], true);
        assert_eq!(
            phone.foreground().as_deref(),
            Some(Phone::id(A).as_str()),
            "the window keeps the chat it was on"
        );
    }
}

#[test]
fn a_second_read_or_apply_in_flight_is_dropped_by_the_chat_slot() {
    let phone = Phone::start();
    phone.note_profile(B, &documented());

    let first = phone.post(
        "/api/profile/refresh",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&first), 200, "`{first}`");
    assert_eq!(phone.taken().len(), 1);
    let dropped = phone.post(
        "/api/profile/refresh",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&dropped), 200, "`{dropped}`");
    assert!(phone.taken().is_empty(), "the second read is dropped");
    // Another chat's read is not blocked by B's slot.
    let other = phone.post(
        "/api/profile/refresh",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(A)),
    );
    assert_eq!(status_of(&other), 200, "`{other}`");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::ReadChatProfile { chat: chat(A) }]
    );

    let apply = phone.post(
        "/api/profile/apply",
        &format!(
            r#"{{"chat":"{}","profile":"team","mode":"default"}}"#,
            Phone::id(B)
        ),
    );
    assert_eq!(status_of(&apply), 200, "`{apply}`");
    assert_eq!(phone.taken().len(), 1);
    let second = phone.post(
        "/api/profile/apply",
        &format!(
            r#"{{"chat":"{}","profile":"team","mode":"session"}}"#,
            Phone::id(B)
        ),
    );
    assert_eq!(status_of(&second), 200, "`{second}`");
    assert!(phone.taken().is_empty(), "the second apply is dropped");
    phone.note_apply(B, &refused("unknown_profile"));
    let next = phone.post(
        "/api/profile/apply",
        &format!(
            r#"{{"chat":"{}","profile":"team","mode":"session"}}"#,
            Phone::id(B)
        ),
    );
    assert_eq!(status_of(&next), 200, "`{next}`");
    assert_eq!(phone.taken().len(), 1, "the answer freed the slot");
}

#[test]
fn confirm_resends_the_rust_held_token_to_that_chat_only() {
    let phone = Phone::start();
    let secret = "secret-token-1";
    phone.note_profile(B, &documented());
    phone.note_apply(
        B,
        &asking(
            "team",
            ApplyMode::Default,
            "Apply team?",
            "Writes defaults.",
            secret,
        ),
    );

    let answer = phone.post(
        "/api/profile/confirm",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert!(!answer.contains(secret), "the response never carries it");
    assert!(!phone.snapshot_raw(B).contains(secret));

    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "one confirmed resend: {commands:?}");
    let ChatCommand::ApplyChatProfile {
        chat: named,
        profile,
        mode,
        confirmation,
    } = &commands[0]
    else {
        panic!("confirm must resend an apply: {commands:?}");
    };
    assert_eq!(named, &chat(B));
    assert_eq!(profile, "team");
    assert_eq!(*mode, ApplyMode::Default);
    assert_eq!(
        confirmation.as_ref().map(ConfirmationToken::as_str),
        Some(secret)
    );
    let debug = format!("{commands:?}");
    assert_eq!(
        debug.matches(secret).count(),
        1,
        "the token appears once, in the command only: {debug}"
    );
    assert_eq!(phone.foreground().as_deref(), Some(Phone::id(A).as_str()));
    assert!(!phone.snapshot_raw(B).contains(secret));
}

#[test]
fn confirming_a_chat_without_a_pending_confirmation_sends_nothing() {
    let phone = Phone::start();
    phone.note_profile(B, &documented());
    phone.note_apply(
        B,
        &asking(
            "team",
            ApplyMode::Default,
            "Apply team?",
            "Writes defaults.",
            "token-b",
        ),
    );
    // A has no pending confirmation; B does. Confirming A must send nothing.
    let answer = phone.post(
        "/api/profile/confirm",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(A)),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert!(
        phone.taken().is_empty(),
        "A holds no token, and B's token must not be used for A"
    );
    // B still has its own pending confirmation.
    let b = phone.post(
        "/api/profile/confirm",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&b), 200, "`{b}`");
    let commands = phone.taken();
    assert_eq!(commands.len(), 1);
    let ChatCommand::ApplyChatProfile { confirmation, .. } = &commands[0] else {
        panic!("an apply command");
    };
    assert_eq!(
        confirmation.as_ref().map(ConfirmationToken::as_str),
        Some("token-b")
    );
    // An applied answer clears the pending dialog, so confirm then asks nothing.
    phone.note_apply(B, &applied(&["applied team"]));
    let after = phone.post(
        "/api/profile/confirm",
        &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&after), 200, "`{after}`");
    assert!(phone.taken().is_empty());
}

#[test]
fn apply_notices_and_answers_propagate_verbatim_without_a_token() {
    let phone = Phone::start();
    phone.note_profile(B, &documented());

    phone.note_apply(B, &refused("unknown_profile"));
    let snapshot = phone.snapshot(B);
    assert_eq!(snapshot["profile"]["apply_notice"], "unknown_profile");
    assert!(snapshot["profile"]["apply_answer"].is_null());
    assert!(snapshot["profile"]["apply_confirmation"].is_null());

    let notes = [
        "el Gentleman applied profile \"team\" â€” 0 agents updated.\nNew routing takes effect on the next subagent launch.",
        "anthropic/claude-sonnet-4 is not in the model catalog; this session keeps its current model.",
    ];
    phone.note_apply(B, &applied(&notes));
    let snapshot = phone.snapshot(B);
    assert!(snapshot["profile"]["apply_notice"].is_null());
    assert_eq!(
        snapshot["profile"]["apply_answer"]["notes"],
        json!(notes),
        "the child's own notes travel verbatim"
    );
    let raw = phone.snapshot_raw(B);
    assert!(!has_token_key(
        &serde_json::from_str::<serde_json::Value>(&raw).expect("json")
    ));

    let warning = ["the write rolled back: profile store refused"];
    phone.note_apply(B, &not_applied(&warning));
    let snapshot = phone.snapshot(B);
    assert_eq!(snapshot["profile"]["apply_notice"], "not_applied");
    assert_eq!(snapshot["profile"]["apply_answer"]["notes"], json!(warning));
}

#[test]
fn profile_routes_are_post_only_and_no_editing_or_near_miss_route_exists() {
    let phone = Phone::start();
    let headers = phone.headers(&[], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    for tail in [
        "/api/profile/refresh",
        "/api/profile/apply",
        "/api/profile/confirm",
    ] {
        let get = phone.ask(&request("GET", &phone.path(tail), &pairs));
        assert_eq!(status_of(&get), 405, "GET `{tail}`: `{get}`");
        assert_eq!(body_of(&get), "this path does not take that method");
        let head = phone.ask(&request("HEAD", &phone.path(tail), &pairs));
        assert_eq!(status_of(&head), 405, "HEAD `{tail}`: `{head}`");
        assert_eq!(body_of(&head), "", "HEAD carries no body");
    }
    let b = Phone::id(B);
    let body = format!(r#"{{"chat":"{b}","profile":"team","mode":"default"}}"#);
    for tail in [
        "/api/profile",
        "/api/profiles/refresh",
        "/api/profile/refresh/",
        "/api/profile/applyx",
        "/api/profile/confirm/",
        "/api/profile/mode",
        "/api/profile/save",
        "/api/profile/pin",
        "/api/profile/new",
        "/api/profile/rename",
        "/api/profile/duplicate",
        "/api/profile/delete",
        "/api/profile/refresh%2Fx",
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(phone.taken().is_empty());
}

#[test]
fn profile_bodies_are_strict_and_stay_bounded() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let b = Phone::id(B);
    let strict = "the body is not what this action takes";

    for tail in ["/api/profile/refresh", "/api/profile/confirm"] {
        for body in [
            json!({}),
            json!({"chat": b, "extra": 1}),
            json!({"chat": 1}),
            json!({"chat": "a\u{0000}b"}),
            json!({"chat": "a\u{0007}b"}),
            json!({"chat": "a\u{0085}b"}),
        ] {
            let text = body.to_string();
            let answer = phone.post(tail, &text);
            assert_eq!(status_of(&answer), 400, "`{tail}` `{text}`: `{answer}`");
            assert_eq!(body_of(&answer), strict);
        }
        for raw in [
            format!(r#"{{"chat":"{b}","chat":"{b}"}}"#),
            format!(r#"{{"chat":"{b}"}} x"#),
        ] {
            let answer = phone.post(tail, &raw);
            assert_eq!(status_of(&answer), 400, "`{tail}` `{raw}`: `{answer}`");
            assert_eq!(body_of(&answer), strict);
        }
        for chat in ["", "   "] {
            let answer = phone.post(tail, &json!({"chat": chat}).to_string());
            assert_eq!(status_of(&answer), 404, "`{tail}` `{chat:?}`: `{answer}`");
            assert_eq!(body_of(&answer), "not found");
        }
    }

    let long = "p".repeat(201);
    let apply_cases = [
        json!({}),
        json!({"chat": b, "profile": "team"}),
        json!({"chat": b, "mode": "default"}),
        json!({"profile": "team", "mode": "default"}),
        json!({"chat": b, "profile": "team", "mode": "default", "extra": 1}),
        json!({"chat": b, "profile": 1, "mode": "default"}),
        json!({"chat": b, "profile": "team", "mode": 1}),
        json!({"chat": b, "profile": "team", "mode": null}),
        json!({"chat": b, "profile": "", "mode": "default"}),
        json!({"chat": b, "profile": "   ", "mode": "default"}),
        json!({"chat": b, "profile": "a\u{0000}b", "mode": "default"}),
        json!({"chat": b, "profile": "a\tb", "mode": "default"}),
        json!({"chat": b, "profile": "a\u{0085}b", "mode": "default"}),
        json!({"chat": b, "profile": long, "mode": "default"}),
        json!({"chat": b, "profile": "team", "mode": "Session"}),
        json!({"chat": b, "profile": "team", "mode": "global"}),
        json!({"chat": b, "profile": "team", "mode": "default\t"}),
        json!({"chat": "a\u{0000}b", "profile": "team", "mode": "default"}),
        json!({"chat": "a\u{0085}b", "profile": "team", "mode": "default"}),
    ];
    for body in apply_cases {
        let text = body.to_string();
        let answer = phone.post("/api/profile/apply", &text);
        assert_eq!(status_of(&answer), 400, "`{text}`: `{answer}`");
        assert_eq!(body_of(&answer), strict);
    }
    for raw in [
        format!(r#"{{"chat":"{b}","chat":"{b}","profile":"team","mode":"default"}}"#),
        format!(r#"{{"chat":"{b}","profile":"team","profile":"team","mode":"default"}}"#),
        format!(r#"{{"chat":"{b}","profile":"team","mode":"default","mode":"session"}}"#),
        format!(r#"{{"chat":"{b}","profile":"team","mode":"default"}} x"#),
    ] {
        let answer = phone.post("/api/profile/apply", &raw);
        assert_eq!(status_of(&answer), 400, "`{raw}`: `{answer}`");
        assert_eq!(body_of(&answer), strict);
    }
    for chat in ["", "   "] {
        let answer = phone.post(
            "/api/profile/apply",
            &json!({"chat": chat, "profile": "team", "mode": "default"}).to_string(),
        );
        assert_eq!(status_of(&answer), 404, "`{chat:?}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(phone.taken().is_empty(), "no bad body reaches a child");

    // The 200-character boundary and the two exact mode names are accepted.
    let exactly = "p".repeat(200);
    let accepted = phone.post(
        "/api/profile/apply",
        &json!({"chat": b, "profile": exactly, "mode": "session"}).to_string(),
    );
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    assert_eq!(phone.taken().len(), 1);
}

#[test]
fn profile_routes_answer_a_bare_404_for_an_unknown_or_unopened_chat() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let missing = Phone::id("/sessions/never-opened.jsonl");
    for (tail, body) in [
        ("/api/profile/refresh", json!({"chat": missing})),
        (
            "/api/profile/apply",
            json!({"chat": missing, "profile": "team", "mode": "default"}),
        ),
        ("/api/profile/confirm", json!({"chat": missing})),
    ] {
        let answer = phone.post(tail, &body.to_string());
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(phone.taken().is_empty());
    assert_eq!(phone.foreground().as_deref(), Some(Phone::id(A).as_str()));
}

#[test]
fn profile_routes_share_the_action_budget_and_the_admission_layers() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let b = Phone::id(B);
    phone.note_profile(B, &documented());
    phone.note_apply(
        B,
        &asking(
            "team",
            ApplyMode::Default,
            "Apply team?",
            "Writes defaults.",
            "token-b",
        ),
    );
    phone.taken();

    let refresh = phone.post("/api/profile/refresh", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&refresh), 200, "`{refresh}`");
    phone.taken();
    let spent = phone.post("/api/profile/confirm", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&spent), 429, "`{spent}`");
    assert_eq!(body_of(&spent), "too many actions at once");
    assert!(phone.taken().is_empty(), "a refused confirm sends no token");
    assert_eq!(
        phone.snapshot(B)["profile"]["apply_confirmation"]["title"],
        "Apply team?"
    );

    let phone = Phone::start();
    let b = Phone::id(B);
    let bodies = [
        ("/api/profile/refresh", format!(r#"{{"chat":"{b}"}}"#)),
        (
            "/api/profile/apply",
            format!(r#"{{"chat":"{b}","profile":"team","mode":"default"}}"#),
        ),
        ("/api/profile/confirm", format!(r#"{{"chat":"{b}"}}"#)),
    ];
    for (tail, body) in &bodies {
        let no_evidence = phone.post_with(tail, body, &[], &["Sec-Fetch-Site"]);
        assert_eq!(status_of(&no_evidence), 403, "`{tail}`: `{no_evidence}`");
        let wrong_type = phone.post_with(tail, body, &[("Content-Type", "text/plain")], &[]);
        assert_eq!(status_of(&wrong_type), 415, "`{tail}`: `{wrong_type}`");
        let no_length = phone.post_with(tail, body, &[], &["Content-Length"]);
        assert_eq!(status_of(&no_length), 411, "`{tail}`: `{no_length}`");
        let not_owner = phone.post_with(
            tail,
            body,
            &[("Tailscale-User-Login", "someone-else@example.com")],
            &[],
        );
        assert_eq!(status_of(&not_owner), 403, "`{tail}`: `{not_owner}`");
        let other_host = phone.post_with(tail, body, &[("Host", "evil.example")], &[]);
        assert_eq!(status_of(&other_host), 403, "`{tail}`: `{other_host}`");
        let no_login = phone.post_with(tail, body, &[], &["Tailscale-User-Login"]);
        assert_eq!(status_of(&no_login), 403, "`{tail}`: `{no_login}`");
    }
    assert!(phone.taken().is_empty());
}

#[test]
fn a_pending_confirmation_reaches_the_projection_even_before_a_base_read() {
    let phone = Phone::start();
    let secret = "secret-token-early";
    phone.note_apply(
        B,
        &asking(
            "team",
            ApplyMode::Default,
            "Apply team?",
            "Writes defaults.",
            secret,
        ),
    );
    let raw = phone.snapshot_raw(B);
    assert!(!raw.contains(secret));
    let b = phone.snapshot(B);
    let profile = b["profile"]
        .as_object()
        .expect("the apply state is carried");
    assert_eq!(profile["chat_id"], Phone::id(B));
    assert_eq!(profile["applying"], false);
    assert!(profile["profiles"].as_array().is_some_and(Vec::is_empty));
    assert_eq!(profile["apply_confirmation"]["title"], "Apply team?");
    assert_eq!(profile["apply_confirmation"]["message"], "Writes defaults.");
    assert!(profile["apply_confirmation"].get("token").is_none());
    assert!(phone.snapshot(A).get("profile").is_none());
}
