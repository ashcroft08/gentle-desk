//! Independent verifier probes for pwa-parity T9 (S9): strict review-route bodies,
//! cross-chat confirmation isolation, token absence and 429 leaving state intact.

mod phone_seam;

use std::sync::{Arc, Mutex};

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::phone::{Config, Limits, ServeRead, ServeStatus, Service, Tailnet, Topic};
use phone_seam::{
    body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};
use serde_json::json;

const A: &str = "C:/dev/gentle/a.json";
const B: &str = "C:/dev/gentle/b.json";

fn desktop_answer(request_id: &str, data: serde_json::Value) -> RpcEvent {
    let payload = json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
        "requestId": request_id, "ok": true,
        "data": data,
    });
    let raw = json!({
        "type": "extension_ui_request", "id": "ui-review", "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc", "widgetLines": [payload.to_string()],
    });
    match decode_line(&raw.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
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
    fn start(limits: Limits) -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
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
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("recorder").extend(batch);
        }));
        gentle_desk_lib::bridge::arm_phone_actions(&holder);
        let prefix = service.view(true).prefix.expect("prefix");
        let phone = Self {
            holder,
            service,
            port,
            prefix,
            commands,
            _dir: dir,
        };
        for path in [B, A] {
            let chat = ChatId::of_session(path);
            phone.holder.dispatch(UiIntent::OpenChat {
                chat_id: path.to_owned(),
            });
            phone.holder.fold_input(Input::ChatOpened { chat });
        }
        phone
    }

    fn id(path: &str) -> String {
        ChatId::of_session(path).as_str().to_owned()
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn post(&self, tail: &str, body: &str) -> String {
        let headers = [
            ("Host".to_owned(), DNS.to_owned()),
            ("Tailscale-User-Login".to_owned(), OWNER.to_owned()),
            ("Sec-Fetch-Site".to_owned(), "same-origin".to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
            ("Content-Length".to_owned(), body.len().to_string()),
        ];
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        phone_seam::ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &pairs)),
        )
    }

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("recorder"))
    }

    fn snapshot(&self, path: &str) -> String {
        self.holder
            .phone_snapshot(&Topic::Chat(Self::id(path)))
            .expect("chat open")
    }

    fn foreground(&self) -> Option<String> {
        self.holder.view().foreground_chat.clone()
    }

    fn fold(&self, path: &str, request_id: &str, data: serde_json::Value) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: desktop_answer(request_id, data),
        });
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

#[test]
fn t9_probe_review_bodies_cross_chat_confirmation_and_token() {
    let phone = Phone::start(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let a = Phone::id(A);
    let b = Phone::id(B);
    let chat_b = ChatId::of_session(B);

    // Boundary scope spellings and empty chat ids.
    for scope in [
        "",
        "Clone",
        "GLOBAL",
        " clone",
        "clone ",
        "clone\t",
        "clone\u{0000}",
    ] {
        let body = json!({"chat": b, "enabled": true, "scope": scope}).to_string();
        let answer = phone.post("/api/review/mode", &body);
        assert_eq!(status_of(&answer), 400, "{scope:?}: {answer}");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    for chat in ["", " "] {
        let answer = phone.post("/api/review/confirm", &json!({"chat": chat}).to_string());
        assert_eq!(status_of(&answer), 404, "{chat:?}: {answer}");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(phone.taken().is_empty());

    // Projection: B's own changes/jobs/review, A foreground empty.
    phone.fold(
        B,
        "desk-panel-get_changes-1",
        json!({
            "roots": [{"id": "r1", "label": "probe"}],
            "files": [{"root": "r1", "path": "x.ts", "status": "added", "added": 1, "deleted": 0}],
            "truncated": false, "countsPending": true
        }),
    );
    phone.fold(
        B,
        "desk-panel-get_review_mode-1",
        json!({"effective": "disabled", "source": "default", "scopes": {"global": "unset", "clone": "unset"}}),
    );
    let snap_b: serde_json::Value = serde_json::from_str(&phone.snapshot(B)).expect("json");
    let snap_a: serde_json::Value = serde_json::from_str(&phone.snapshot(A)).expect("json");
    assert_eq!(snap_b["changes"]["count"], 1);
    assert_eq!(snap_b["review"]["effective"], "disabled");
    assert!(snap_a.get("changes").is_none());
    assert!(snap_a.get("review").is_none());

    // B has a pending confirmation; confirming A must not resend B's token.
    phone.fold(
        B,
        "desk-review-set-1",
        json!({
            "status": "confirmation_required", "enabled": true, "scope": "clone",
            "confirmation": {"title": "T", "message": "M", "token": "tok-probe-secret"}
        }),
    );
    assert!(!phone.snapshot(B).contains("token"));
    assert!(!phone.snapshot(B).contains("tok-probe-secret"));
    let wrong = phone.post("/api/review/confirm", &json!({"chat": a}).to_string());
    assert_eq!(status_of(&wrong), 200, "{wrong}");
    assert!(phone.taken().is_empty(), "A has no pending confirmation");
    let still: serde_json::Value = serde_json::from_str(&phone.snapshot(B)).expect("json");
    assert_eq!(still["review"]["change"]["status"], "confirmation-required");

    let confirm_b = phone.post("/api/review/confirm", &json!({"chat": b}).to_string());
    assert_eq!(status_of(&confirm_b), 200, "{confirm_b}");
    assert!(!confirm_b.contains("tok-probe-secret"));
    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "{commands:?}");
    let ChatCommand::Send { chat, rpc } = &commands[0] else {
        panic!("expected one chat send: {commands:?}");
    };
    assert_eq!(*chat, chat_b);
    let message = rpc.prompt_text().expect("desk prompt");
    let envelope: serde_json::Value =
        serde_json::from_str(message.strip_prefix("/gentle:desktop ").expect("prefix"))
            .expect("json");
    assert_eq!(envelope["method"], "set_review_mode");
    assert_eq!(envelope["requestId"], "desk-review-set-2");
    assert_eq!(
        envelope["params"],
        json!({"enabled": true, "scope": "clone", "confirmationToken": "tok-probe-secret"})
    );
    assert_eq!(phone.foreground().as_deref(), Some(a.as_str()));
}

#[test]
fn t9_probe_review_429_leaves_state_and_children_untouched() {
    let phone = Phone::start(Limits {
        action_burst: 1,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    let b = Phone::id(B);
    let mode = json!({"chat": b, "enabled": true, "scope": "global"}).to_string();
    let first = phone.post("/api/review/mode", &mode);
    assert_eq!(status_of(&first), 200, "{first}");
    assert_eq!(body_of(&first), r#"{"ok":true}"#);
    assert_eq!(phone.taken().len(), 1);
    let before_b: serde_json::Value = serde_json::from_str(&phone.snapshot(B)).expect("json");
    let before_a: serde_json::Value = serde_json::from_str(&phone.snapshot(A)).expect("json");
    let second = phone.post("/api/review/mode", &mode);
    assert_eq!(status_of(&second), 429, "{second}");
    assert_eq!(body_of(&second), "too many actions at once");
    assert!(phone.taken().is_empty(), "429 sends no command");
    let after_b: serde_json::Value = serde_json::from_str(&phone.snapshot(B)).expect("json");
    let after_a: serde_json::Value = serde_json::from_str(&phone.snapshot(A)).expect("json");
    let strip = |mut v: serde_json::Value| {
        if let Some(o) = v.as_object_mut() {
            o.remove("at_ms");
        }
        v
    };
    assert_eq!(strip(after_b), strip(before_b));
    assert_eq!(strip(after_a), strip(before_a));
    assert_eq!(phone.foreground().as_deref(), Some(Phone::id(A).as_str()));
}
