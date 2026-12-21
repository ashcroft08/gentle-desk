//! The phone's three actions over real loopback sockets (phone-access S6 P2, T4):
//! sending a prompt, stopping a turn, and answering a pending question.
//!
//! Every request here is one a browser on the phone would write, and every
//! assertion is made where the app really is: on the per-chat commands the fold
//! answered (the runner the bridge arms at startup records them instead of writing
//! to a child) and on the state the holder holds. The tailnet is the fake behind
//! its trait, so nothing runs `tailscale` and nothing reaches a network, and each
//! server binds a port the operating system just said was free.
//!
//! The slice's two rules are the spine of this file. ONE: each action reaches the
//! chat it names and nothing else - the desktop keeps the chat it was on, because
//! the phone never moves it. TWO: the allowlist is closed - three paths, `POST`
//! only, and every other path and method is refused before anything is read.

mod phone_seam;

use std::sync::{Arc, Mutex};

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::rpc::{
    base64, decode_line, Decoded, ImageContent, RpcCommand, RpcEvent, RpcResponse, UiRequest,
};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::images::with_attachments;
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, Topic, MAX_BODY_BYTES, MAX_TEXT_CHARS,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};
use serde_json::json;

/// The session files of the two chats every test has open. `A` is the one the
/// desktop is on; `B` is the one the phone acts on, and never the other way round.
const A: &str = "C:/dev/gentle/a.json";
const B: &str = "C:/dev/gentle/b.json";

/// Every wait of these tests: a fold, a recorder, a socket read.
use std::time::Duration;
const READ: Duration = Duration::from_secs(5);

/// Folds one child response of `chat`, as its child's rpc answer would arrive.
fn fold_response(
    phone: &Phone,
    chat: &ChatId,
    command: &str,
    outcome: Result<serde_json::Value, &str>,
) {
    phone.holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::Response(RpcResponse {
            id: None,
            command: command.to_owned(),
            outcome: outcome.map_err(str::to_owned),
        }),
    });
}

/// The `gentle-agents` widget frame a child publishes: one task per pair, the
/// same frame `chat_helper_stop.rs` opens its helpers with.
fn widget(tasks: &[(&str, &str)]) -> RpcEvent {
    let tasks: Vec<serde_json::Value> = tasks
        .iter()
        .map(|(id, status)| {
            json!({"summary": {"id": id, "status": status, "createdAt": "2026-09-22T10:00:00.000Z"}})
        })
        .collect();
    let lines = json!({
        "schema": "gentle-agents.activity/v1",
        "summary": {"running": tasks.len(), "queued": 0, "waiting": 0, "finished": 0},
        "tasks": tasks,
    });
    let raw = json!({
        "type": "extension_ui_request", "id": "w", "method": "setWidget",
        "widgetKey": "gentle-agents", "widgetLines": [lines.to_string()],
    });
    match decode_line(&raw.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    }
}

/// One desk-rpc response the child pushes as a `setWidget` frame.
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

/// One running phone bridge over an app that really folds: the holder, the server
/// the switch would start, the secret, and what the per-chat commands answered.
struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    /// Every command the fold answered, in order, exactly as the runner the bridge
    /// arms at startup would have received them.
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    /// Kept alive for the whole test: the scratch folder the secret lives in.
    _dir: tempfile::TempDir,
}

impl Phone {
    /// The phone of a test that never changed a bound.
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
        // The runner the bridge installs at startup (`Bridge::arm_events`), with a
        // recorder in place of the child's pipe: what an action answers is exactly
        // what would have been written.
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("the recorder").extend(batch);
        }));
        // The actor the app arms: the holder's own fold of the three intents.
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

    /// Two chats open, `A` in front: the shape every test needs, because the act
    /// must reach `B` while the window stays on `A`.
    fn open_chats(&self) {
        for path in [B, A] {
            let chat = ChatId::of_session(path);
            self.holder.dispatch(UiIntent::OpenChat {
                chat_id: path.to_owned(),
            });
            self.holder.fold_input(Input::ChatOpened { chat });
        }
    }

    /// `name`'s chat starts a turn, as its child's `agent_start` would.
    fn working(&self, path: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::AgentStart,
        });
    }

    /// `path`'s chat publishes `tasks` as its helper panel, as its child's
    /// `gentle-agents` widget frame would.
    fn helpers(&self, path: &str, tasks: &[(&str, &str)]) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: widget(tasks),
        });
    }

    /// `path`'s chat child died unexpectedly: `ended` in the app state.
    fn died(&self, path: &str) {
        self.holder.fold_input(Input::ChatClosed {
            chat: ChatId::of_session(path),
            expected: false,
        });
    }

    /// `name`'s chat asks a question, as its child's `ui_request` would.
    fn asking(&self, path: &str, dialog: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::UiRequest(UiRequest::Select {
                id: dialog.to_owned(),
                title: "¿Marco Sí o No?".to_owned(),
                options: vec!["Sí".to_owned(), "No".to_owned()],
                timeout: None,
            }),
        });
    }

    /// The phone's id of one session's chat, as its snapshots name it.
    fn id(path: &str) -> String {
        ChatId::of_session(path).as_str().to_owned()
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    /// One POST of an action, written the way the PWA writes it.
    fn post(&self, tail: &str, body: &str) -> String {
        self.post_with(tail, body, &[], &[])
    }

    /// The same, with the headers a test adds or leaves out: the admission layers
    /// of every other route are asked of an action too.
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

    /// The headers one admitted POST carries: what the phone's browser sends, minus
    /// what a test leaves out, plus what it adds or replaces.
    fn headers(&self, extra: &[(&str, &str)], omit: &[&str], body: &str) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = Vec::new();
        let named = |name: &str| extra.iter().any(|(added, _)| *added == name);
        // The headers the phone's own browser sends: the MagicDNS name, the
        // tailnet owner `tailscale serve` vouches for, and the same-origin evidence
        // F3 requires of a change.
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

    /// One whole request over a fresh loopback connection, answered to EOF.
    fn ask(&self, written: &str) -> String {
        ask(self.port, written)
    }

    /// What the fold answered since the last call, taken and cleared.
    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    /// One chat's snapshot, as the phone's own stream would carry it: the thread
    /// the chat really holds, read through the projection the PWA draws.
    fn snapshot(&self, path: &str) -> serde_json::Value {
        let json = self
            .holder
            .phone_snapshot(&Topic::Chat(Phone::id(path)))
            .expect("the app has that chat open");
        serde_json::from_str(&json).expect("a snapshot is one JSON document")
    }

    /// The inbox snapshot: the chats the app has open, in its own order.
    fn open_ids(&self) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Inbox)
            .expect("the inbox is always a topic");
        let inbox: serde_json::Value =
            serde_json::from_str(&json).expect("a snapshot is one JSON document");
        inbox["chats"]
            .as_array()
            .expect("the inbox carries a list of chats")
            .iter()
            .map(|row| {
                row["id"]
                    .as_str()
                    .expect("every row names its chat")
                    .to_owned()
            })
            .collect()
    }

    /// Every text row of one chat's thread, oldest first.
    fn said(&self, path: &str) -> Vec<String> {
        self.rows(path, "Message")
    }

    /// Every text row of one chat's thread by raw id text, oldest first.
    fn said_by_id(&self, id: &str) -> Vec<String> {
        self.rows_by_id(id, "Message")
    }

    /// The text of every row of one kind by raw id text.
    fn rows_by_id(&self, id: &str, kind: &str) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Chat(id.to_owned()))
            .expect("the app has that chat open");
        let snapshot: serde_json::Value =
            serde_json::from_str(&json).expect("a snapshot is one JSON document");
        snapshot["items"]
            .as_array()
            .expect("a chat snapshot carries its rows")
            .iter()
            .filter(|row| row["kind"].as_str() == Some(kind))
            .map(|row| {
                row["data"]["text"]
                    .as_str()
                    .expect("a text row carries its text")
                    .to_owned()
            })
            .collect()
    }

    /// The text of every row of one kind the projection carries.
    fn rows(&self, path: &str, kind: &str) -> Vec<String> {
        let snapshot = self.snapshot(path);
        snapshot["items"]
            .as_array()
            .expect("a chat snapshot carries its rows")
            .iter()
            .filter(|row| row["kind"].as_str() == Some(kind))
            .map(|row| {
                row["data"]["text"]
                    .as_str()
                    .expect("a text row carries its text")
                    .to_owned()
            })
            .collect()
    }

    /// How many questions that chat still waits on. The snapshot carries the FIRST
    /// one, which is the one an answer must name (T4).
    fn dialog(&self, path: &str) -> Option<String> {
        self.snapshot(path)["dialog"]["id"]
            .as_str()
            .map(str::to_owned)
    }

    /// The chat the desktop is on.
    fn foreground(&self) -> Option<String> {
        self.holder.view().foreground_chat.clone()
    }

    /// Folds one desk-rpc response of `path`'s child, as its widget frame would.
    fn review_answer(&self, path: &str, request_id: &str, data: serde_json::Value) {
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
fn an_action_on_the_pre_rekey_id_reaches_the_rekeyed_chat() {
    let phone = Phone::start();
    let fresh_text = phone
        .holder
        .fold_input(Input::Intent(gentle_app::Intent::OpenNewChat))
        .foreground_chat
        .expect("a new chat is in front");
    let fresh = ChatId::of_text(&fresh_text).expect("a fresh chat id");
    let stored = ChatId::of_session("C:/dev/gentle/rekeyed.jsonl");
    phone.holder.fold_input(Input::ChatRekeyed {
        from: fresh,
        to: stored.clone(),
    });
    phone.holder.fold_input(Input::ChatOpened {
        chat: stored.clone(),
    });
    // The desktop is back on A, so the action's own effect can be told apart from
    // the new-chat allocation having moved the foreground.
    phone.holder.dispatch(UiIntent::OpenChat {
        chat_id: A.to_owned(),
    });
    phone.taken();

    let answer = phone.post(
        "/api/send",
        &format!(
            r#"{{"chat":"{}","text":"borrador escrito en la ruta vieja"}}"#,
            fresh_text
        ),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":false}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: stored.clone(),
            rpc: RpcCommand::Prompt {
                message: "borrador escrito en la ruta vieja".to_owned(),
            },
        }],
        "an action on the old id acts on the rekeyed chat"
    );
    assert_eq!(
        phone.said_by_id(&fresh_text),
        vec!["borrador escrito en la ruta vieja".to_owned()],
        "the old id's snapshot resolves to the rekeyed chat's thread"
    );
    assert_eq!(phone.foreground().as_deref(), Some(Phone::id(A).as_str()));
}

// ------------------------------------------------------------------- sending

#[test]
fn a_send_post_reaches_the_chat_it_names_and_never_echoes_the_prompt() {
    let phone = Phone::start();
    let prompt = "corré los tests del core y decime cuántos pasaron";

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"{prompt}"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":false}"#);
    assert!(
        !answer.contains(prompt),
        "the answer never echoes what was sent: `{answer}`"
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::Prompt {
                message: prompt.to_owned()
            },
        }],
        "the prompt goes to the chat the phone named, as its composer's own send"
    );
    assert_eq!(
        phone.said(B),
        vec![prompt.to_owned()],
        "and the user message is in that chat's thread"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the desktop did not switch chats because the phone acted"
    );
}

#[test]
fn a_send_that_waits_for_a_working_slot_says_so() {
    // S7: over the cap nothing is lost and nothing is refused. The phone reaches
    // the app's own queue, so its answer says the prompt waits.
    let phone = Phone::start();
    phone.holder.fold_input(Input::SetWorkingCap(1));
    phone.working(A);

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"esperá tu turno"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":true}"#);
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "the slot is taken, so nothing goes out yet"
    );
    assert_eq!(
        phone.said(B),
        Vec::<String>::new(),
        "the waiting prompt stays above the composer, not in the thread"
    );
}

#[test]
fn a_send_to_a_chat_that_is_working_is_queued_and_dispatched_when_the_turn_ends() {
    let phone = Phone::start();
    phone.working(B);

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"otra cosa"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":true}"#);
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "the turn is still running, so nothing goes to the child yet"
    );
    assert_eq!(
        phone.said(B),
        Vec::<String>::new(),
        "the waiting message stays out of that chat's thread until release"
    );

    let (_, released) = phone.holder.fold_event(Input::ChatEvent {
        chat: ChatId::of_session(B),
        event: RpcEvent::AgentEnd { will_retry: None },
    });

    assert!(
        released.contains(&ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::Prompt {
                message: "otra cosa".to_owned()
            },
        }),
        "the queued message goes out when the turn ends: {released:?}"
    );
    assert_eq!(
        phone.said(B),
        vec!["otra cosa".to_owned()],
        "the user row lands in the thread at release"
    );
}

#[test]
fn a_send_while_two_prompts_wait_for_a_slot_is_refused_as_working() {
    let phone = Phone::start();
    phone.holder.fold_input(Input::SetWorkingCap(1));
    phone.working(A);
    let first = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"primero"}}"#, Phone::id(B)),
    );
    assert_eq!(body_of(&first), r#"{"ok":true,"queued":true}"#);
    phone.taken();
    let second = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"segundo"}}"#, Phone::id(B)),
    );
    assert_eq!(
        body_of(&second),
        r#"{"ok":true,"queued":true}"#,
        "up to two prompts wait per chat"
    );

    let third = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"tercero"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&third), 423, "`{third}`");
    assert_eq!(
        body_of(&third),
        "the agent is working; try again when the turn ends"
    );
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(phone.said(B), Vec::<String>::new());
}

#[test]
fn a_send_to_an_ended_chat_restarts_it_and_delivers_the_prompt_once() {
    let phone = Phone::start();
    phone.died(B);
    let chat = ChatId::of_session(B);
    let prompt = "seguí donde quedamos";
    phone.taken();

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"{prompt}"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcess { chat: chat.clone() }],
        "the desktop's own RestartChat asks for the child again"
    );
    assert_eq!(
        phone.said(B),
        Vec::<String>::new(),
        "the prompt waits for the fresh child like a new chat's first message"
    );

    phone
        .holder
        .fold_input(Input::ChatOpened { chat: chat.clone() });
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: chat.clone(),
            rpc: RpcCommand::Prompt {
                message: prompt.to_owned(),
            },
        }],
        "the prompt is delivered when the child is up"
    );
    assert_eq!(phone.said(B), vec![prompt.to_owned()]);

    phone.holder.fold_input(Input::ChatOpened { chat });
    assert_eq!(phone.taken(), Vec::new(), "a second open sends nothing");
    assert_eq!(phone.said(B), vec![prompt.to_owned()]);
}

#[test]
fn a_send_with_attachments_to_an_ended_chat_restarts_and_delivers_them() {
    let phone = Phone::start();
    phone.died(B);
    let chat = ChatId::of_session(B);
    let chat_text = chat.as_str().to_owned();
    let mut png = vec![0x55; 32];
    png[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    let uploaded = phone.post(
        "/api/upload",
        &serde_json::json!({
            "chat": chat_text,
            "kind": "image",
            "name": "foto.png",
            "data": base64::encode(&png),
        })
        .to_string(),
    );
    assert_eq!(status_of(&uploaded), 200, "`{uploaded}`");
    phone.taken();

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{chat_text}","text":"mirá esta foto"}}"#),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"queued":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcess { chat: chat.clone() }],
        "the ended chat is restarted through the desktop's RestartChat"
    );

    phone
        .holder
        .fold_input(Input::ChatOpened { chat: chat.clone() });
    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "one send command");
    let attachments = phone.holder.take_images(&chat);
    let merged = with_attachments(
        commands.into_iter().next().expect("one command"),
        attachments,
    );
    assert_eq!(
        merged,
        ChatCommand::Send {
            chat: chat.clone(),
            rpc: RpcCommand::prompt_with_images(
                "mirá esta foto\n\nAttached image: foto.png".to_owned(),
                vec![ImageContent {
                    mime_type: "image/png".to_owned(),
                    data: base64::encode(&png),
                }],
            ),
        }
    );
    assert_eq!(
        phone.holder.images().pending(&chat_text).len(),
        0,
        "the attachment was sent with the prompt"
    );
}

#[test]
fn a_send_to_a_closed_chat_still_refuses_honestly_and_changes_nothing() {
    let phone = Phone::start();
    let closed = phone.post("/api/close", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));
    assert_eq!(status_of(&closed), 200, "`{closed}`");
    phone.taken();

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{}","text":"hola"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(phone.taken(), Vec::new());
}

// ------------------------------------------------------------------- stopping

#[test]
fn a_stop_post_stops_the_chat_it_names() {
    let phone = Phone::start();
    phone.working(B);

    let answer = phone.post("/api/stop", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"stopped":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::Abort,
        }],
        "the one command the desktop's Stop sends"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "and the window keeps the chat it was on"
    );
}

#[test]
fn a_stop_of_a_chat_that_is_not_working_is_a_clear_no_op() {
    let phone = Phone::start();

    let answer = phone.post("/api/stop", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));

    assert_eq!(
        status_of(&answer),
        200,
        "a no-op is not an error: `{answer}`"
    );
    assert_eq!(body_of(&answer), r#"{"ok":true,"stopped":false}"#);
    assert_eq!(phone.taken(), Vec::new());
}

// --------------------------------------- stopping one agent (pwa-parity S1)

#[test]
fn an_agent_stop_reaches_the_named_agent_of_the_named_chat() {
    let phone = Phone::start();
    phone.helpers(B, &[("a1", "running"), ("a2", "running")]);

    let answer = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"a1"}}"#, Phone::id(B)),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"stopped":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::StopHelper {
            chat: ChatId::of_session(B),
            helper_id: "a1".to_owned(),
        }],
        "one stop, for that chat's own child and that one agent"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "and the window keeps the chat it was on"
    );
}

#[test]
fn an_agent_stop_that_stops_nothing_is_a_clear_no_op() {
    let phone = Phone::start();
    phone.helpers(B, &[("a1", "done"), ("b1", "running")]);

    // A helper that is not running cannot be stopped (the desktop's own rule).
    let idle = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"a1"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&idle), 200, "`{idle}`");
    assert_eq!(body_of(&idle), r#"{"ok":true,"stopped":false}"#);

    // Another chat's helper is not this chat's to stop.
    let other = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"b1"}}"#, Phone::id(A)),
    );
    assert_eq!(status_of(&other), 200, "`{other}`");
    assert_eq!(body_of(&other), r#"{"ok":true,"stopped":false}"#);

    assert_eq!(phone.taken(), Vec::new());
}

// ------------------------------------------------------------------ answering

#[test]
fn an_answer_post_resolves_that_chats_question() {
    let phone = Phone::start();
    phone.asking(B, "ask-1");
    assert_eq!(phone.dialog(B).as_deref(), Some("ask-1"));

    let answer = phone.post(
        "/api/answer",
        &format!(
            r#"{{"chat":"{}","dialog":"ask-1","answer":{{"type":"Value","data":{{"value":"Sí"}}}}}}"#,
            Phone::id(B)
        ),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::UiResponse {
                id: "ask-1".to_owned(),
                answer: gentle_core::rpc::UiAnswer::Value("Sí".to_owned()),
            },
        }],
        "the child that asked is answered"
    );
    assert_eq!(phone.dialog(B), None, "and the question is dropped");
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window is still where it was"
    );
}

#[test]
fn a_question_that_is_not_that_chats_first_pending_one_is_refused_with_409() {
    let phone = Phone::start();
    phone.asking(B, "ask-1");

    // A dialog of another chat, a dialog answered already, and the second of two:
    // only the FIRST pending one of the named chat can be answered.
    for dialog in ["ask-2", "ask-0"] {
        let answer = phone.post(
            "/api/answer",
            &format!(
                r#"{{"chat":"{}","dialog":"{dialog}","answer":{{"type":"Cancelled"}}}}"#,
                Phone::id(B)
            ),
        );
        assert_eq!(status_of(&answer), 409, "`{answer}`");
        assert_eq!(body_of(&answer), "that question is no longer waiting");
        assert_eq!(
            phone.dialog(B).as_deref(),
            Some("ask-1"),
            "the waiting question is untouched"
        );
    }

    // And the id that IS pending, asked of the chat that never raised it.
    let foreign = phone.post(
        "/api/answer",
        &format!(
            r#"{{"chat":"{}","dialog":"ask-1","answer":{{"type":"Cancelled"}}}}"#,
            Phone::id(A)
        ),
    );
    assert_eq!(status_of(&foreign), 409, "`{foreign}`");
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(phone.dialog(B).as_deref(), Some("ask-1"));
}

#[test]
fn an_answer_of_the_wrong_shape_for_that_question_is_refused_with_400() {
    let phone = Phone::start();
    phone.asking(B, "ask-1");

    let answer = phone.post(
        "/api/answer",
        &format!(
            r#"{{"chat":"{}","dialog":"ask-1","answer":{{"type":"Confirmed","data":{{"confirmed":true}}}}}}"#,
            Phone::id(B)
        ),
    );

    assert_eq!(status_of(&answer), 400, "`{answer}`");
    assert_eq!(body_of(&answer), "the answer does not match the question");
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(
        phone.dialog(B).as_deref(),
        Some("ask-1"),
        "the question still waits"
    );

    // The kind's own shape, and a cancel, both answer it.
    let cancelled = phone.post(
        "/api/answer",
        &format!(
            r#"{{"chat":"{}","dialog":"ask-1","answer":{{"type":"Cancelled"}}}}"#,
            Phone::id(B)
        ),
    );
    assert_eq!(status_of(&cancelled), 200, "`{cancelled}`");
}

// --------------------------------------------------------------- the chat ids

#[test]
fn an_unknown_chat_is_the_same_bare_404_on_all_three() {
    // Every route once: the rate bound has its own test.
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let missing = Phone::id("C:/dev/gentle/nope.json");

    for (tail, body) in [
        (
            "/api/send",
            format!(r#"{{"chat":"{missing}","text":"hola"}}"#),
        ),
        ("/api/stop", format!(r#"{{"chat":"{missing}"}}"#)),
        ("/api/chat/composer", format!(r#"{{"chat":"{missing}"}}"#)),
        (
            "/api/chat/model",
            format!(r#"{{"chat":"{missing}","provider":"prov","model_id":"m2"}}"#),
        ),
        (
            "/api/chat/effort",
            format!(r#"{{"chat":"{missing}","level":"high"}}"#),
        ),
        (
            "/api/queue/take",
            format!(r#"{{"chat":"{missing}","id":1}}"#),
        ),
        (
            "/api/queue/drop",
            format!(r#"{{"chat":"{missing}","id":1}}"#),
        ),
        (
            "/api/agent/stop",
            format!(r#"{{"chat":"{missing}","agent":"a1"}}"#),
        ),
        (
            "/api/answer",
            format!(r#"{{"chat":"{missing}","dialog":"ask-1","answer":{{"type":"Cancelled"}}}}"#),
        ),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert_eq!(phone.taken(), Vec::new());
    let mut opened = phone.open_ids();
    opened.sort();
    let mut expected = vec![Phone::id(A), Phone::id(B)];
    expected.sort();
    assert_eq!(
        opened, expected,
        "a chat the app does not hold is never invented by an action"
    );
}

// ------------------------------------------------------------- the closed set

#[test]
fn a_get_of_an_action_path_is_refused_with_405() {
    let phone = Phone::start();
    let headers = phone.headers(&[], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();

    for tail in [
        "/api/send",
        "/api/stop",
        "/api/answer",
        "/api/agent/stop",
        "/api/chat/composer",
        "/api/chat/model",
        "/api/chat/effort",
        "/api/queue/take",
        "/api/queue/drop",
        "/api/diagram",
        "/api/profile/refresh",
        "/api/profile/apply",
        "/api/profile/confirm",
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
    ] {
        let answer = phone.ask(&request("GET", &phone.path(tail), &pairs));
        assert_eq!(status_of(&answer), 405, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "this path does not take that method");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn a_post_of_a_reading_route_is_refused_with_405_and_a_post_of_nothing_is_404() {
    let phone = Phone::start();

    for tail in [
        "/api/ping",
        "/api/inbox",
        "/api/chat",
        "/api/agent",
        "/api/settings",
        "/api/settings/export",
    ] {
        let answer = phone.post(tail, "{}");
        assert_eq!(status_of(&answer), 405, "`{tail}`: `{answer}`");
    }
    for tail in ["/api/intent", "/api/config", "/index.html"] {
        let answer = phone.post(tail, "{}");
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
    }
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "no other path changes anything, and none of them runs an action"
    );
}

#[test]
fn an_action_outside_the_secret_is_the_same_404_as_every_other_path() {
    let phone = Phone::start();
    let body = format!(r#"{{"chat":"{}","text":"hola"}}"#, Phone::id(B));
    let headers = phone.headers(&[], &[], &body);
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();

    // Everything of an admitted action but the secret, which is the one layer the
    // phone's address carries.
    let answer = phone.ask(&format!("{}{body}", request("POST", "/api/send", &pairs)));

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn an_action_on_a_run_that_armed_nothing_is_refused_and_does_nothing() {
    // The cell is armed by the setup step, once the runner for the commands a fold
    // answers exists (T4): a server that is already listening but has nothing to run
    // an action with says so instead of appending a message no child would receive.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (service, port) = start_on_free_port(|port| {
        let service = Service::new(
            Some(dir.path().join("phone")),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port,
                limits: Limits::default(),
            },
        );
        service.start()?;
        Ok(service)
    });
    let prefix = service
        .view(true)
        .prefix
        .expect("a running server has a prefix");

    let body = r#"{"chat":"session:C:/dev/gentle/b.json","text":"hola"}"#;
    let written = format!(
        "{}{body}",
        request(
            "POST",
            &format!("/{prefix}/api/send"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &body.len().to_string()),
            ],
        )
    );

    let answer = ask(port, &written);

    assert_eq!(status_of(&answer), 503, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "the app is not ready for the phone's actions yet"
    );
    service.stop();
}

// ------------------------------------------------------------- the body rules

#[test]
fn the_body_is_read_strictly() {
    // The rate bound has its own test: this one spends more bodies than a burst and
    // is about what each of them is told.
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let chat = Phone::id(B);
    let long = "á".repeat(MAX_TEXT_CHARS + 1);

    let cases: Vec<(&str, String)> = vec![
        (
            "/api/send",
            format!(r#"{{"chat":"{chat}","text":"hola","extra":1}}"#),
        ),
        ("/api/send", r#"{"chat":1,"text":"hola"}"#.to_owned()),
        ("/api/send", format!(r#"{{"chat":"{chat}"}}"#)),
        ("/api/send", format!(r#"{{"chat":"{chat}","text":"   "}}"#)),
        (
            "/api/send",
            format!(r#"{{"chat":"{chat}","text":"{long}"}}"#),
        ),
        ("/api/send", "no es json".to_owned()),
        (
            "/api/stop",
            format!(r#"{{"chat":"{chat}","text":"sobra"}}"#),
        ),
        (
            "/api/agent/stop",
            format!(r#"{{"chat":"{chat}","agent":"a1","extra":1}}"#),
        ),
        ("/api/agent/stop", format!(r#"{{"chat":"{chat}"}}"#)),
        (
            "/api/answer",
            format!(r#"{{"chat":"{chat}","dialog":"ask-1"}}"#),
        ),
        (
            "/api/answer",
            format!(r#"{{"chat":"{chat}","dialog":"ask-1","answer":"yes"}}"#),
        ),
        (
            "/api/chat/model",
            format!(r#"{{"chat":"{chat}","provider":"prov"}}"#),
        ),
        (
            "/api/chat/effort",
            format!(r#"{{"chat":"{chat}","level":"   "}}"#),
        ),
        (
            "/api/chat/composer",
            format!(r#"{{"chat":"{chat}","extra":1}}"#),
        ),
        (
            "/api/queue/take",
            format!(r#"{{"chat":"{chat}","id":"1"}}"#),
        ),
        (
            "/api/queue/take",
            format!(r#"{{"chat":"{chat}","id":1,"extra":1}}"#),
        ),
        ("/api/queue/drop", format!(r#"{{"chat":"{chat}"}}"#)),
    ];

    for (tail, body) in cases {
        let answer = phone.post(tail, &body);
        assert_eq!(
            status_of(&answer),
            400,
            "`{tail}` with `{body}`: `{answer}`"
        );
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(phone.said(B), Vec::<String>::new());

    // Bytes that are not UTF-8 are refused the same way, not read as text.
    let invalid = phone.post_raw("/api/send", &[0xff, 0xfe, 0x00]);
    assert_eq!(status_of(&invalid), 400, "`{invalid}`");
}

#[test]
fn the_admission_of_every_other_route_gates_an_action_too() {
    let phone = Phone::start();
    let body = format!(r#"{{"chat":"{}","text":"hola"}}"#, Phone::id(B));

    // The same-site rule (F3): a change carries same-origin evidence or nothing.
    let no_evidence = phone.post_with("/api/send", &body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_evidence), 403, "`{no_evidence}`");

    let cross_site = phone.post_with("/api/send", &body, &[("Sec-Fetch-Site", "cross-site")], &[]);
    assert_eq!(status_of(&cross_site), 403, "`{cross_site}`");

    let other_origin = phone.post_with(
        "/api/send",
        &body,
        &[("Origin", "https://evil.example")],
        &["Sec-Fetch-Site"],
    );
    assert_eq!(status_of(&other_origin), 403, "`{other_origin}`");

    // The body's declared type and length, exactly as the other routes ask them.
    let no_type = phone.post_with("/api/send", &body, &[], &["Content-Type"]);
    assert_eq!(status_of(&no_type), 415, "`{no_type}`");

    let not_json = phone.post_with("/api/send", &body, &[("Content-Type", "text/plain")], &[]);
    assert_eq!(status_of(&not_json), 415, "`{not_json}`");

    let no_length = phone.post_with("/api/send", &body, &[], &["Content-Length"]);
    assert_eq!(status_of(&no_length), 411, "`{no_length}`");

    // The identity an action needs is the one every other route needs, and the
    // host's allowlist is the same one.
    let not_the_owner = phone.post_with(
        "/api/send",
        &body,
        &[("Tailscale-User-Login", "someone-else@example.com")],
        &[],
    );
    assert_eq!(status_of(&not_the_owner), 403, "`{not_the_owner}`");

    let another_host = phone.post_with("/api/send", &body, &[("Host", "evil.example")], &[]);
    assert_eq!(status_of(&another_host), 403, "`{another_host}`");

    let no_login = phone.post_with("/api/send", &body, &[], &["Tailscale-User-Login"]);
    assert_eq!(status_of(&no_login), 403, "`{no_login}`");

    assert_eq!(
        phone.taken(),
        Vec::new(),
        "not one refused request reached the app"
    );
    assert_eq!(phone.said(B), Vec::<String>::new());
}

#[test]
fn a_body_over_the_bound_is_refused_with_413_before_it_is_read() {
    let phone = Phone::start();
    let answer = phone.post_with(
        "/api/send",
        "",
        &[("Content-Length", &(MAX_BODY_BYTES + 1).to_string())],
        &[],
    );

    assert_eq!(status_of(&answer), 413, "`{answer}`");
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(MAX_BODY_BYTES, 16 * 1024, "the small bound of S6's actions");
}

#[test]
fn a_body_that_does_not_arrive_inside_the_budget_is_answered_408() {
    let phone = Phone::with(Limits {
        body_deadline: Duration::from_millis(300),
        ..Limits::default()
    });
    let headers = phone.headers(&[("Content-Length", "40")], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    // The head promises forty bytes and the body stops after a few.
    let written = format!(
        "{}{}",
        request("POST", &phone.path("/api/send"), &pairs),
        r#"{"chat":"#,
    );

    let started = std::time::Instant::now();
    let answer = phone.ask(&written);

    assert_eq!(status_of(&answer), 408, "`{answer}`");
    assert!(
        started.elapsed() < READ * 2,
        "the budget ends it, not a wait: {:?}",
        started.elapsed()
    );
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a half-sent body never runs an action"
    );
    assert_eq!(phone.said(B), Vec::<String>::new());
}

#[test]
fn a_flood_of_actions_is_bounded_and_the_refused_ones_change_nothing() {
    // A buggy client must not be able to hammer a chat: two actions, then 429.
    let phone = Phone::with(Limits {
        action_burst: 2,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let body = format!(r#"{{"chat":"{}"}}"#, Phone::id(B));

    for _ in 0..2 {
        let answer = phone.post("/api/stop", &body);
        assert_eq!(status_of(&answer), 200, "`{answer}`");
    }
    phone.taken();

    let refused = phone.post("/api/stop", &body);

    assert_eq!(status_of(&refused), 429, "`{refused}`");
    assert_eq!(body_of(&refused), "too many actions at once");
    assert_eq!(phone.taken(), Vec::new(), "and it ran nothing");
}

impl Phone {
    /// One POST whose body is bytes rather than text, so a test can send what is
    /// not UTF-8.
    fn post_raw(&self, tail: &str, body: &[u8]) -> String {
        let pairs_owned = self.headers(&[], &[], "");
        let mut pairs: Vec<(&str, &str)> = pairs_owned
            .iter()
            .filter(|(name, _)| name != "Content-Length")
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let length = body.len().to_string();
        pairs.push(("Content-Length", length.as_str()));
        let mut written = request("POST", &self.path(tail), &pairs).into_bytes();
        written.extend_from_slice(body);
        String::from_utf8_lossy(&ask_bytes(self.port, &written)).into_owned()
    }
}

/// One request over a fresh connection, answered to EOF, whose body is bytes.
fn ask_bytes(port: u16, written: &[u8]) -> Vec<u8> {
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, SocketAddr, TcpStream};
    let mut stream = TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .expect("the server listens");
    stream.set_read_timeout(Some(READ)).expect("a timeout");
    stream.write_all(written).expect("the request is writable");
    let mut answer = Vec::new();
    stream
        .read_to_end(&mut answer)
        .expect("the answer is readable to its end");
    answer
}

// ------------------------------------------------ the text a phone may send

impl Phone {
    /// `path`'s chat asks for one line of text, as an extension's Input would.
    fn asking_input(&self, path: &str, dialog: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::UiRequest(UiRequest::Input {
                id: dialog.to_owned(),
                title: "Nombre del nuevo perfil".to_owned(),
                placeholder: Some("mi-perfil-rapido".to_owned()),
                timeout: None,
            }),
        });
    }

    /// `path`'s chat asks for a text to edit, as an extension's Editor would.
    fn asking_editor(&self, path: &str, dialog: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::UiRequest(UiRequest::Editor {
                id: dialog.to_owned(),
                title: "Revisá el mensaje del commit".to_owned(),
                prefill: Some("fix(phone): the composer sends".to_owned()),
            }),
        });
    }
}

#[test]
fn a_prompt_with_a_control_character_is_refused_and_nothing_is_appended() {
    // S6 P2 (L13's verifier): the composer's text is a phone's message, and a NUL
    // or another control is not text a composer writes - the transcript would keep
    // a byte no renderer shows and no reader can delete. The refusal is the body's
    // own 400, and nothing of the chat moves.
    let phone = Phone::start();
    let chat = Phone::id(B);

    for escaped in [
        "\\u0000", "\\u0001", "\\u000b", "\\u001f", "\\u007f", "\\u0085", "\\u009f",
    ] {
        let answer = phone.post(
            "/api/send",
            &format!(r#"{{"chat":"{chat}","text":"a{escaped}b"}}"#),
        );
        assert_eq!(status_of(&answer), 400, "`{escaped}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }

    assert_eq!(phone.taken(), Vec::new(), "no refused text reaches the app");
    assert_eq!(
        phone.said(B),
        Vec::<String>::new(),
        "and no NUL is stored in the chat"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window is still where it was"
    );
}

#[test]
fn the_three_controls_a_composer_writes_stay_text() {
    // A line break, a tab and a carriage return are what a phone's keyboard
    // writes; the rule above must not take them away.
    let phone = Phone::start();
    let chat = Phone::id(B);
    let prompt = "línea 1\nlínea 2\ttab\rfin";

    let answer = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{chat}","text":"línea 1\nlínea 2\ttab\rfin"}}"#),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(phone.said(B), vec![prompt.to_owned()]);
    assert!(matches!(
        phone.taken().as_slice(),
        [ChatCommand::Send { rpc: RpcCommand::Prompt { message }, .. }] if message == prompt
    ));
}

#[test]
fn an_answer_value_with_a_control_character_is_refused_and_the_question_waits() {
    // The same rule for what an Input or an Editor hands the child: the value is
    // typed text, so a control byte is refused before the question is touched.
    let phone = Phone::start();
    let chat = Phone::id(B);
    phone.asking_input(B, "ask-input");
    assert_eq!(phone.dialog(B).as_deref(), Some("ask-input"));

    for escaped in ["\\u0000", "\\u0007", "\\u007f", "\\u0085"] {
        let answer = phone.post(
            "/api/answer",
            &format!(
                r#"{{"chat":"{chat}","dialog":"ask-input","answer":{{"type":"Value","data":{{"value":"a{escaped}b"}}}}}}"#
            ),
        );
        assert_eq!(status_of(&answer), 400, "`{escaped}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }

    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(
        phone.dialog(B).as_deref(),
        Some("ask-input"),
        "a refused answer never drops the question"
    );
}

#[test]
fn an_editors_many_lines_answer_is_text() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    phone.asking_editor(B, "ask-editor");

    let answer = phone.post(
        "/api/answer",
        &format!(
            r#"{{"chat":"{chat}","dialog":"ask-editor","answer":{{"type":"Value","data":{{"value":"fix(phone): uno\n\nsegunda línea"}}}}}}"#
        ),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::UiResponse {
                id: "ask-editor".to_owned(),
                answer: gentle_core::rpc::UiAnswer::Value(
                    "fix(phone): uno\n\nsegunda línea".to_owned()
                ),
            },
        }]
    );
    assert_eq!(phone.dialog(B), None);
}

// ------------------------------------------------------------- the JSON walk

#[test]
fn a_duplicate_json_key_is_refused_with_400() {
    // `serde`'s own parse keeps the last of two equal keys, so one request could
    // mean two different chats. Which of them it means is not a guess this bridge
    // makes (L13's verifier).
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let chat = Phone::id(B);

    for (tail, body) in [
        (
            "/api/send",
            format!(r#"{{"chat":"{chat}","text":"hola","text":"chau"}}"#),
        ),
        (
            "/api/send",
            format!(r#"{{"chat":"{chat}","chat":"{chat}","text":"hola"}}"#),
        ),
        (
            "/api/stop",
            format!(r#"{{"chat":"{chat}","chat":"{chat}"}}"#),
        ),
        (
            "/api/answer",
            format!(
                r#"{{"chat":"{chat}","dialog":"ask-1","answer":{{"type":"Cancelled","type":"Cancelled"}}}}"#
            ),
        ),
        (
            "/api/answer",
            format!(
                r#"{{"chat":"{chat}","dialog":"ask-1","answer":{{"type":"Value","data":{{"value":"Sí","value":"No"}}}}}}"#
            ),
        ),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 400, "`{tail}` `{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }

    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(phone.said(B), Vec::<String>::new());
}

// ---------------------------------------------------------- the whole action

/// What an action must never change when it is refused: no user message, no
/// dropped question, no moved foreground and no command for the app to run.
fn unchanged(phone: &Phone, seen: &(Vec<String>, Option<String>, Option<String>)) {
    assert_eq!(
        (phone.said(B), phone.dialog(B), phone.foreground()),
        seen.clone(),
        "a refused action changed the app"
    );
    assert_eq!(phone.taken(), Vec::new(), "and it recorded no command");
}

#[test]
fn an_action_from_another_page_is_refused_with_403() {
    // S3's same-site layer, over the action routes (L13's verifier): only THIS
    // page may change something, and `null`, a sibling name of the same tailnet
    // and a lookalike are all another page.
    let phone = Phone::start();
    phone.asking(B, "ask-1");
    let body = format!(r#"{{"chat":"{}","text":"hola"}}"#, Phone::id(B));
    let before = (phone.said(B), phone.dialog(B), phone.foreground());

    let refused: Vec<(String, String)> = vec![
        (
            "Origin: null".to_owned(),
            phone.post_with(
                "/api/send",
                &body,
                &[("Origin", "null")],
                &["Sec-Fetch-Site"],
            ),
        ),
        (
            "Sec-Fetch-Site: same-site".to_owned(),
            phone.post_with("/api/send", &body, &[("Sec-Fetch-Site", "same-site")], &[]),
        ),
        (
            "a sibling name of the same tailnet".to_owned(),
            phone.post_with(
                "/api/send",
                &body,
                &[("Origin", "https://other.tail1234.ts.net")],
                &["Sec-Fetch-Site"],
            ),
        ),
        (
            "a lookalike host".to_owned(),
            phone.post_with(
                "/api/send",
                &body,
                &[("Origin", "https://desk.tail1234.ts.net.evil.example")],
                &["Sec-Fetch-Site"],
            ),
        ),
        (
            "a userinfo origin".to_owned(),
            phone.post_with(
                "/api/send",
                &body,
                &[("Origin", "https://desk.tail1234.ts.net@evil.example")],
                &["Sec-Fetch-Site"],
            ),
        ),
        (
            "a foreign origin beside a same-origin claim".to_owned(),
            phone.post_with(
                "/api/send",
                &body,
                &[("Origin", "https://evil.example")],
                &[],
            ),
        ),
    ];

    for (why, answer) in refused {
        assert_eq!(status_of(&answer), 403, "{why}: `{answer}`");
        assert_eq!(body_of(&answer), "a change must come from this page");
        unchanged(&phone, &before);
    }
}

#[test]
fn every_layer_that_refuses_an_action_leaves_the_app_untouched() {
    // One refused action per admission layer, each over a real socket, and the
    // state before and after every one of them (L13's verifier): no appended
    // message, no dropped question, no moved foreground, no command.
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    phone.asking(B, "ask-1");
    let body = format!(r#"{{"chat":"{}","text":"hola"}}"#, Phone::id(B));
    let before = (phone.said(B), phone.dialog(B), phone.foreground());

    let cases: Vec<(&str, String, u16)> = vec![
        (
            "the host allowlist",
            phone.post_with("/api/send", &body, &[("Host", "evil.example")], &[]),
            403,
        ),
        (
            "the owner",
            phone.post_with(
                "/api/send",
                &body,
                &[("Tailscale-User-Login", "x@y.z")],
                &[],
            ),
            403,
        ),
        (
            "the secret",
            phone.ask(&format!(
                "{}{body}",
                request(
                    "POST",
                    &format!("/{}/api/send", "0".repeat(64)),
                    &[
                        ("Host", DNS),
                        ("Tailscale-User-Login", OWNER),
                        ("Sec-Fetch-Site", "same-origin"),
                        ("Content-Type", "application/json"),
                        ("Content-Length", &body.len().to_string()),
                    ],
                )
            )),
            404,
        ),
        (
            "the same-site rule",
            phone.post_with("/api/send", &body, &[], &["Sec-Fetch-Site"]),
            403,
        ),
        (
            "the body's type",
            phone.post_with("/api/send", &body, &[("Content-Type", "text/plain")], &[]),
            415,
        ),
        (
            "the declared length",
            phone.post_with("/api/send", &body, &[], &["Content-Length"]),
            411,
        ),
        (
            "the body's bound",
            phone.post_with(
                "/api/send",
                "",
                &[("Content-Length", &(MAX_BODY_BYTES + 1).to_string())],
                &[],
            ),
            413,
        ),
        (
            "the body's shape",
            phone.post("/api/send", "no es json"),
            400,
        ),
        (
            "a field the action does not take",
            phone.post(
                "/api/send",
                &format!(r#"{{"chat":"{}","text":"hola","extra":1}}"#, Phone::id(B)),
            ),
            400,
        ),
        (
            "the method",
            phone.ask(&request(
                "GET",
                &phone.path("/api/send"),
                &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
            )),
            405,
        ),
        (
            "the chat",
            phone.post(
                "/api/send",
                r#"{"chat":"session:C:/dev/gentle/gone.json","text":"hola"}"#,
            ),
            404,
        ),
        (
            "the question",
            phone.post(
                "/api/answer",
                &format!(
                    r#"{{"chat":"{}","dialog":"ask-9","answer":{{"type":"Cancelled"}}}}"#,
                    Phone::id(B)
                ),
            ),
            409,
        ),
    ];

    for (layer, answer, expected) in cases {
        assert_eq!(status_of(&answer), expected, "{layer}: `{answer}`");
        unchanged(&phone, &before);
    }

    // The action budget is a layer too, and its own server: two spends, then a
    // third request answered 429 with nothing changed.
    let budgeted = Phone::with(Limits {
        action_burst: 2,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    budgeted.asking(B, "ask-1");
    let kept = (budgeted.said(B), budgeted.dialog(B), budgeted.foreground());
    for _ in 0..2 {
        let stop = budgeted.post("/api/stop", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));
        assert_eq!(status_of(&stop), 200, "`{stop}`");
    }
    budgeted.taken();
    let flooded = budgeted.post("/api/stop", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));
    assert_eq!(status_of(&flooded), 429, "`{flooded}`");
    assert_eq!(
        (budgeted.said(B), budgeted.dialog(B), budgeted.foreground()),
        kept
    );
    assert_eq!(budgeted.taken(), Vec::new(), "429 records no command");
}

#[test]
fn a_second_request_pipelined_after_a_body_is_never_served() {
    // One request per connection (S3): the bytes of a second POST that arrive in
    // the same write are never read as another action, so one connection can
    // change the app at most once.
    let phone = Phone::start();
    let first = format!(r#"{{"chat":"{}","text":"el primero"}}"#, Phone::id(B));
    let second = format!(r#"{{"chat":"{}","text":"el segundo"}}"#, Phone::id(B));
    let headers = phone.headers(&[], &[], &first);
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let written = format!(
        "{}{first}{}{second}",
        request("POST", &phone.path("/api/send"), &pairs),
        request("POST", &phone.path("/api/send"), &pairs),
    );

    let answer = phone.ask(&written);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        phone.said(B),
        vec!["el primero".to_owned()],
        "exactly one prompt was appended"
    );
    assert_eq!(
        phone.taken().len(),
        1,
        "and the app ran exactly one command"
    );
}

#[test]
fn a_body_of_exactly_the_bound_is_read_and_one_byte_more_is_refused() {
    // `MAX_BODY_BYTES` is the small bound of S6's actions (T4): the boundary is
    // exact, so a 16 KiB body is one the server reads and the next byte is a 413.
    let phone = Phone::start();
    let chat = Phone::id(B);
    phone.asking(B, "ask-1");

    let head = format!(
        r#"{{"chat":"{chat}","dialog":"ask-1","answer":{{"type":"Value","data":{{"value":""#
    );
    let tail = "\"}}}";
    let pad = MAX_BODY_BYTES - head.len() - tail.len();
    let body = format!("{head}{}{tail}", "x".repeat(pad));
    assert_eq!(body.len(), MAX_BODY_BYTES, "the body is the bound, exactly");

    let answer = phone.post("/api/answer", &body);
    assert_eq!(
        status_of(&answer),
        200,
        "a body of the bound is read: `{}`",
        &answer[..64]
    );
    assert_eq!(phone.taken().len(), 1);
    assert_eq!(
        phone.dialog(B),
        None,
        "the question the body answered is gone"
    );

    // One byte more is refused before a single byte of it is read.
    phone.asking(B, "ask-2");
    let over = phone.post_with(
        "/api/answer",
        "",
        &[("Content-Length", &(MAX_BODY_BYTES + 1).to_string())],
        &[],
    );
    assert_eq!(status_of(&over), 413, "`{over}`");
    assert_eq!(phone.dialog(B).as_deref(), Some("ask-2"));
    assert_eq!(phone.taken(), Vec::new());
}

// ------------------------------------------- the state moving under an action

#[test]
fn a_stop_of_a_chat_that_is_gone_when_the_fold_answers_is_a_404() {
    // The plan reads the app, the fold runs, and only then is the answer decided
    // (L13's verifier). A chat that closed in between leaves no command behind, so
    // it must never be answered `stopped:true`: it is the same bare 404 an unknown
    // chat is, and it ran nothing.
    //
    // The close is made deterministic by the one seam the action has after its
    // fold: the push that shows the window what the fold produced. Whatever the
    // plan saw, the answer comes from the state the action left.
    let phone = Phone::start();
    assert!(
        phone.open_ids().contains(&Phone::id(B)),
        "the chat starts open"
    );

    let holder = Arc::clone(&phone.holder);
    let chat = Phone::id(B);
    let pending = Arc::new(Mutex::new(true));
    let once = Arc::clone(&pending);
    phone.holder.arm_phone_push(Arc::new(move || {
        let mut pending = once.lock().expect("the switch");
        if !*pending {
            return;
        }
        *pending = false;
        holder.dispatch(UiIntent::CloseChat {
            chat_id: chat.clone(),
        });
    }));

    let answer = phone.post("/api/stop", &format!(r#"{{"chat":"{}"}}"#, Phone::id(B)));

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a stop with nothing left to stop never answers stopped:true"
    );
    assert!(
        !phone.open_ids().contains(&Phone::id(B)),
        "the chat really left the open set"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "and the window is still on the chat it was on"
    );
}

// ------------------------------------------------- T1 probes (independent verify)

#[test]
fn t1_the_agent_stop_path_takes_post_only_and_no_near_miss_is_a_route() {
    let phone = Phone::start();
    let headers = phone.headers(&[], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    for method in ["GET", "HEAD"] {
        let answer = phone.ask(&request(method, &phone.path("/api/agent/stop"), &pairs));
        assert_eq!(status_of(&answer), 405, "{method}: `{answer}`");
    }
    let body = format!(r#"{{"chat":"{}","agent":"a1"}}"#, Phone::id(B));
    for tail in [
        "/api/agent/stops",
        "/api/agent/stop/",
        "/api/agent/stop/x",
        "/api/agents/stop",
        "/api/agent/stop%2Fx",
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert_eq!(status_of(&phone.post("/api/agent", &body)), 405);
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn t1_agent_stop_body_refuses_duplicate_keys_and_missing_fields() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let chat = Phone::id(B);
    phone.helpers(B, &[("a1", "running")]);
    let cases = [
        format!(r#"{{"chat":"{chat}","chat":"{chat}","agent":"a1"}}"#),
        format!(r#"{{"chat":"{chat}","agent":"a1","agent":"a1"}}"#),
        r#"{"agent":"a1"}"#.to_owned(),
        format!(r#"{{"chat":"{chat}","agent":1}}"#),
        format!(r#"{{"chat":"{chat}","agent":"a1"}} x"#),
    ];
    for body in cases {
        let answer = phone.post("/api/agent/stop", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn t1_agent_stop_is_scoped_to_the_named_chat_and_the_running_helper() {
    let phone = Phone::start();
    phone.helpers(A, &[("a1", "running"), ("aq", "queued")]);
    phone.helpers(B, &[("b1", "running")]);
    for (chat_path, agent) in [(A, "b1"), (B, "a1"), (A, "aq"), (A, "ghost")] {
        let answer = phone.post(
            "/api/agent/stop",
            &format!(r#"{{"chat":"{}","agent":"{agent}"}}"#, Phone::id(chat_path)),
        );
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        assert_eq!(body_of(&answer), r#"{"ok":true,"stopped":false}"#);
    }
    assert_eq!(phone.taken(), Vec::new());

    let answer = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"b1"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true,"stopped":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::StopHelper {
            chat: ChatId::of_session(B),
            helper_id: "b1".to_owned(),
        }]
    );
    assert_eq!(phone.foreground().as_deref(), Some(Phone::id(A).as_str()));
}

#[test]
fn t1_agent_stop_spends_the_action_budget() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    phone.helpers(B, &[("a1", "running"), ("a2", "running")]);
    let first = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"a1"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&first), 200, "`{first}`");
    let second = phone.post(
        "/api/agent/stop",
        &format!(r#"{{"chat":"{}","agent":"a2"}}"#, Phone::id(B)),
    );
    assert_eq!(status_of(&second), 429, "`{second}`");
    assert_eq!(phone.taken().len(), 1);
}

// --------------------------------------- rename and delete a chat (pwa-parity S2)

#[test]
fn a_chat_delete_whose_file_is_gone_answers_the_disk_refusal() {
    let phone = Phone::start();
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_session(&dir, "gone");
    let chat = open_session(&phone, &path);
    // The file disappears on the computer after the chat was opened: the delete
    // reaches the disk rule and it refuses, never claiming it removed anything.
    std::fs::remove_file(&path).expect("the scratch file is removed");

    let answer = phone.post(
        "/api/chat/delete",
        &serde_json::json!({"chat": chat}).to_string(),
    );

    assert_eq!(status_of(&answer), 500, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "the chat's session file could not be changed"
    );
    assert!(
        phone.open_ids().contains(&chat),
        "a refused delete leaves the chat open"
    );
}

/// One real session file in a scratch dir, the shape `chat_rename.rs` uses: a
/// header and one message, so a rename's `session_info` line attaches to it.
fn scratch_session(dir: &tempfile::TempDir, stem: &str) -> std::path::PathBuf {
    let path = dir.path().join(format!("{stem}.jsonl"));
    let text = concat!(
        r#"{"type":"session","version":3,"id":"s1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"C:\dev\p"}"#,
        "\n",
        r#"{"type":"message","id":"m","timestamp":"2026-01-01T00:01:00.000Z","message":{"role":"user","content":"first chat"}}"#,
        "\n"
    );
    std::fs::write(&path, text).expect("a scratch session file");
    path
}

/// Opens one stored chat at a real path and leaves the window on `A`, the chat
/// every test already put in front. Answers the chat's phone id.
fn open_session(phone: &Phone, path: &std::path::Path) -> String {
    let session = path.to_string_lossy().to_string();
    let chat = ChatId::of_session(&session);
    phone
        .holder
        .dispatch(UiIntent::OpenChat { chat_id: session });
    phone
        .holder
        .fold_input(Input::ChatOpened { chat: chat.clone() });
    let chat_id = chat.as_str().to_owned();
    phone.holder.dispatch(UiIntent::OpenChat {
        chat_id: A.to_owned(),
    });
    phone.holder.fold_input(Input::ChatOpened {
        chat: ChatId::of_session(A),
    });
    chat_id
}

#[test]
fn a_chat_rename_writes_the_desktop_rename_entry_into_its_session_file() {
    let phone = Phone::start();
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_session(&dir, "renamed");
    let chat = open_session(&phone, &path);
    let body = serde_json::json!({"chat": chat, "name": "  Carta nueva  "}).to_string();

    let answer = phone.post("/api/chat/rename", &body);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    let text = std::fs::read_to_string(&path).expect("the session file is still there");
    let last = text.lines().last().expect("an appended line");
    let entry: serde_json::Value = serde_json::from_str(last).expect("one JSON line");
    assert_eq!(
        entry.get("type").and_then(|kind| kind.as_str()),
        Some("session_info"),
        "the desktop rename's own entry: {entry}"
    );
    assert_eq!(
        entry.get("name").and_then(|name| name.as_str()),
        Some("Carta nueva"),
        "the name trimmed, never echoed back to the phone"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "and the window keeps the chat it was on"
    );
}

#[test]
fn a_chat_delete_removes_the_session_file_and_closes_the_chat() {
    let phone = Phone::start();
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_session(&dir, "deleted");
    let chat = open_session(&phone, &path);
    assert!(path.exists());

    let answer = phone.post(
        "/api/chat/delete",
        &serde_json::json!({"chat": chat}).to_string(),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert!(!path.exists(), "the session file is removed");
    assert!(
        !phone.open_ids().contains(&chat),
        "and the chat leaves the open set, like the desktop's own Close chat"
    );
    assert!(
        phone.taken().iter().any(|command| matches!(
            command,
            ChatCommand::CloseProcess { chat: named } if named.as_str() == chat
        )),
        "the close reached the chat's child through the runner"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window keeps the chat it was on"
    );
}

#[test]
fn a_chat_rename_or_delete_refuses_what_the_desktop_refuses_typed() {
    let phone = Phone::start();
    // A fresh chat: no session file yet.
    let fresh = phone
        .holder
        .fold_input(Input::Intent(gentle_app::Intent::OpenNewChat))
        .foreground_chat
        .expect("a new chat is in front");
    for (tail, body) in [
        (
            "/api/chat/rename",
            serde_json::json!({"chat": fresh, "name": "Nuevo"}).to_string(),
        ),
        (
            "/api/chat/delete",
            serde_json::json!({"chat": fresh}).to_string(),
        ),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 409, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "this chat has no session file yet");
    }

    // A stored chat that is mid-turn.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_session(&dir, "working");
    let session = path.to_string_lossy().to_string();
    let chat = open_session(&phone, &path);
    phone.working(&session);
    for (tail, body) in [
        (
            "/api/chat/rename",
            serde_json::json!({"chat": chat, "name": "Nuevo"}).to_string(),
        ),
        (
            "/api/chat/delete",
            serde_json::json!({"chat": chat}).to_string(),
        ),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 423, "`{tail}`: `{answer}`");
        assert_eq!(
            body_of(&answer),
            "the agent is working; try again when the turn ends"
        );
    }
    assert!(
        path.exists(),
        "a refused delete leaves the file where it is"
    );

    // An unknown chat: the same bare 404 an unknown route is.
    let missing = Phone::id("C:/dev/gentle/nope.json");
    for (tail, body) in [
        (
            "/api/chat/rename",
            serde_json::json!({"chat": missing, "name": "Nuevo"}).to_string(),
        ),
        (
            "/api/chat/delete",
            serde_json::json!({"chat": missing}).to_string(),
        ),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
}

#[test]
fn the_chat_option_paths_take_post_only_with_a_strict_body() {
    let phone = Phone::start();
    let headers = phone.headers(&[], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    for tail in ["/api/chat/rename", "/api/chat/delete"] {
        let answer = phone.ask(&request("GET", &phone.path(tail), &pairs));
        assert_eq!(status_of(&answer), 405, "`{tail}`: `{answer}`");
    }
    let chat = Phone::id(B);
    for body in [
        serde_json::json!({"chat": chat, "name": "   "}).to_string(),
        serde_json::json!({"chat": chat, "name": "x", "extra": 1}).to_string(),
        serde_json::json!({"chat": chat}).to_string(),
        serde_json::json!({"chat": chat, "name": "a\u{0007}b"}).to_string(),
        // A duplicated key is a body this action does not take, never one of the two.
        format!(r#"{{"chat":"{chat}","chat":"{chat}","name":"x"}}"#,),
        format!(r#"{{"chat":"{chat}","name":"x","name":"y"}}"#),
    ] {
        let answer = phone.post("/api/chat/rename", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    for body in [
        serde_json::json!({"chat": chat, "extra": 1}).to_string(),
        serde_json::json!({}).to_string(),
    ] {
        let answer = phone.post("/api/chat/delete", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
    }
    for tail in [
        "/api/chat/renames",
        "/api/chat/delete/x",
        "/api/chats/rename",
        "/api/chat/rename%2Fx",
    ] {
        let answer = phone.post(tail, &serde_json::json!({"chat": chat}).to_string());
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
}

// --------------------------------------- composer controls (pwa-parity S6)

#[test]
fn the_composer_posts_reach_the_chat_they_name_and_never_move_the_window() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let chat_b = ChatId::of_session(B);

    let model = phone.post(
        "/api/chat/model",
        &format!(r#"{{"chat":"{b}","provider":"prov","model_id":"m2"}}"#),
    );
    assert_eq!(status_of(&model), 200, "`{model}`");
    assert_eq!(body_of(&model), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: chat_b.clone(),
            rpc: RpcCommand::SetModel {
                provider: "prov".to_owned(),
                model_id: "m2".to_owned(),
            },
        }]
    );

    let effort = phone.post(
        "/api/chat/effort",
        &format!(r#"{{"chat":"{b}","level":"high"}}"#),
    );
    assert_eq!(status_of(&effort), 200, "`{effort}`");
    assert_eq!(body_of(&effort), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: chat_b.clone(),
            rpc: RpcCommand::SetThinkingLevel {
                level: "high".to_owned(),
            },
        }]
    );

    let ask = phone.post("/api/chat/composer", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&ask), 200, "`{ask}`");
    assert_eq!(body_of(&ask), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        vec![
            ChatCommand::Send {
                chat: chat_b.clone(),
                rpc: RpcCommand::GetState,
            },
            ChatCommand::Send {
                chat: chat_b.clone(),
                rpc: RpcCommand::GetAvailableModels,
            },
            ChatCommand::Send {
                chat: chat_b.clone(),
                rpc: RpcCommand::GetAvailableThinkingLevels,
            },
        ]
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window keeps the chat it was on"
    );
}

#[test]
fn the_chat_snapshot_carries_its_own_composer_options_and_context() {
    let phone = Phone::start();
    let chat_b = ChatId::of_session(B);
    fold_response(
        &phone,
        &chat_b,
        "get_state",
        Ok(serde_json::json!({
            "model": {"id": "m2", "name": "Model Two", "provider": "prov", "reasoning": true},
            "thinkingLevel": "high",
        })),
    );
    fold_response(
        &phone,
        &chat_b,
        "get_available_models",
        Ok(serde_json::json!({
            "models": [{"id": "m2", "name": "Model Two", "provider": "prov"}],
        })),
    );
    fold_response(
        &phone,
        &chat_b,
        "get_available_thinking_levels",
        Ok(serde_json::json!({ "levels": ["low", "high"] })),
    );
    fold_response(
        &phone,
        &chat_b,
        "get_session_stats",
        Ok(serde_json::json!({
            "contextUsage": {"tokens": 24000, "contextWindow": 200000, "percent": 12.0},
        })),
    );

    let snapshot = phone.snapshot(B);
    assert_eq!(snapshot["composer"]["model"]["name"], "Model Two");
    assert_eq!(snapshot["composer"]["model"]["provider"], "prov");
    assert_eq!(snapshot["composer"]["model"]["model_id"], "m2");
    assert_eq!(snapshot["composer"]["thinking_level"], "high");
    assert_eq!(
        snapshot["composer"]["thinking_levels"],
        serde_json::json!(["low", "high"])
    );
    assert_eq!(snapshot["composer"]["models"][0]["model_id"], "m2");
    assert_eq!(snapshot["composer"]["context"]["tokens"], 24000.0);
    assert_eq!(snapshot["composer"]["context"]["window"], 200000.0);
    assert_eq!(snapshot["composer"]["context"]["percent"], 12.0);

    let other = phone.snapshot(A);
    assert!(
        other["composer"]["model"].is_null(),
        "another chat's child never fills this chat's composer"
    );
}

#[test]
fn control_bytes_in_composer_names_are_refused_as_a_bad_body() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let chat = Phone::id(B);
    for control in [
        "\t", "\n", "\r", "\u{0000}", "\u{0007}", "\u{007f}", "\u{0085}",
    ] {
        let name = format!("a{control}b");
        for (tail, body) in [
            (
                "/api/chat/model",
                serde_json::json!({"chat": chat, "provider": name, "model_id": "m"}),
            ),
            (
                "/api/chat/model",
                serde_json::json!({"chat": chat, "provider": "p", "model_id": name}),
            ),
            (
                "/api/chat/effort",
                serde_json::json!({"chat": chat, "level": name}),
            ),
        ] {
            let answer = phone.post(tail, &body.to_string());
            assert_eq!(status_of(&answer), 400, "`{tail}` `{body}`: `{answer}`");
            assert_eq!(body_of(&answer), "the body is not what this action takes");
        }
    }
    assert_eq!(phone.taken(), Vec::new());
}

// --------------------------------------- queued prompts (pwa-parity S7)

#[test]
fn a_queued_prompt_is_listed_taken_and_dropped_from_the_phone() {
    let phone = Phone::start();
    let b = Phone::id(B);
    phone.working(B);
    for text in ["primero", "segundo"] {
        let answer = phone.post("/api/send", &format!(r#"{{"chat":"{b}","text":"{text}"}}"#));
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        assert_eq!(body_of(&answer), r#"{"ok":true,"queued":true}"#);
    }
    let _ = phone.taken();

    let snapshot = phone.snapshot(B);
    assert_eq!(snapshot["queued_prompts"], 2);
    let queued = snapshot["queued"].as_array().expect("the queued list");
    assert_eq!(queued.len(), 2);
    assert_eq!(queued[0]["text"], "primero");
    assert_eq!(queued[1]["text"], "segundo");
    let first = queued[0]["id"].as_u64().expect("an id");
    let second = queued[1]["id"].as_u64().expect("an id");

    let taken = phone.post(
        "/api/queue/take",
        &format!(r#"{{"chat":"{b}","id":{first}}}"#),
    );
    assert_eq!(status_of(&taken), 200, "`{taken}`");
    assert_eq!(body_of(&taken), r#"{"ok":true,"text":"primero"}"#);
    let snapshot = phone.snapshot(B);
    assert_eq!(snapshot["queued"].as_array().map(Vec::len), Some(1));
    assert_eq!(snapshot["queued"][0]["text"], "segundo");

    let dropped = phone.post(
        "/api/queue/drop",
        &format!(r#"{{"chat":"{b}","id":{second}}}"#),
    );
    assert_eq!(status_of(&dropped), 200, "`{dropped}`");
    assert_eq!(body_of(&dropped), r#"{"ok":true}"#);
    assert_eq!(
        phone.snapshot(B)["queued"].as_array().map(Vec::len),
        Some(0)
    );

    // The same id again is the bare 404, and nothing of the child moved: a
    // queued prompt is taken in the app, never sent.
    let again = phone.post(
        "/api/queue/take",
        &format!(r#"{{"chat":"{b}","id":{first}}}"#),
    );
    assert_eq!(status_of(&again), 404, "`{again}`");
    assert_eq!(body_of(&again), "not found");
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn a_taken_or_dropped_prompt_is_not_dispatched_when_the_turn_ends() {
    let phone = Phone::start();
    let b = Phone::id(B);
    phone.working(B);
    for text in ["primero", "segundo"] {
        let answer = phone.post("/api/send", &format!(r#"{{"chat":"{b}","text":"{text}"}}"#));
        assert_eq!(status_of(&answer), 200, "`{answer}`");
    }
    let snapshot = phone.snapshot(B);
    let first = snapshot["queued"][0]["id"].as_u64().expect("an id");

    let taken = phone.post(
        "/api/queue/take",
        &format!(r#"{{"chat":"{b}","id":{first}}}"#),
    );
    assert_eq!(status_of(&taken), 200, "`{taken}`");
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a take sends nothing to the child"
    );

    let (_, released) = phone.holder.fold_event(Input::ChatEvent {
        chat: ChatId::of_session(B),
        event: RpcEvent::AgentEnd { will_retry: None },
    });

    assert!(
        released.contains(&ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::Prompt {
                message: "segundo".to_owned()
            },
        }),
        "the prompt left in the queue goes out: {released:?}"
    );
    assert!(
        !released.iter().any(|command| matches!(
            command,
            ChatCommand::Send {
                rpc: RpcCommand::Prompt { message },
                ..
            } if message == "primero"
        )),
        "the taken prompt never goes out: {released:?}"
    );
    assert_eq!(phone.said(B), vec!["segundo".to_owned()]);
}

// --------------------------------------- panel review mode (pwa-parity S9)

/// The chat and the `/gentle:desktop` request one review command carries.
fn desktop_request(command: &ChatCommand) -> (ChatId, serde_json::Value) {
    let ChatCommand::Send { chat, rpc } = command else {
        panic!("a desk request travels as one chat's prompt: {command:?}");
    };
    let message = rpc.prompt_text().expect("the desk request is a prompt");
    let body = message
        .strip_prefix("/gentle:desktop ")
        .expect("the desk channel prefix");
    let request = serde_json::from_str(body).expect("one JSON envelope");
    (chat.clone(), request)
}

#[test]
fn a_review_mode_post_reaches_the_chat_it_names_and_nothing_else() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let chat_b = ChatId::of_session(B);

    for (enabled, scope) in [(true, "clone"), (false, "global")] {
        let answer = phone.post(
            "/api/review/mode",
            &format!(r#"{{"chat":"{b}","enabled":{enabled},"scope":"{scope}"}}"#),
        );
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        assert_eq!(body_of(&answer), r#"{"ok":true}"#);
        let commands = phone.taken();
        assert_eq!(commands.len(), 1, "one request, to one child: {commands:?}");
        let (chat, request) = desktop_request(&commands[0]);
        assert_eq!(
            chat, chat_b,
            "the named chat's child, never the foreground one"
        );
        assert_eq!(request["method"], "set_review_mode");
        assert_eq!(request["requestId"], "desk-review-set-1");
        assert_eq!(
            request["params"],
            serde_json::json!({"enabled": enabled, "scope": scope})
        );
        assert_eq!(
            phone.foreground().as_deref(),
            Some(Phone::id(A).as_str()),
            "the window keeps the chat it was on"
        );
    }
}

#[test]
fn a_review_confirm_resends_the_pending_change_of_that_chat_only() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let chat_b = ChatId::of_session(B);
    phone.review_answer(
        B,
        "desk-panel-get_review_mode-1",
        json!({
            "effective": "enabled",
            "source": "clone",
            "scopes": {"global": "unset", "clone": "enabled"}
        }),
    );
    phone.review_answer(
        B,
        "desk-review-set-1",
        json!({
            "status": "confirmation_required",
            "enabled": true,
            "scope": "clone",
            "confirmation": {
                "title": "Turn on review?",
                "message": "Writes the clone setting.",
                "token": "token-secret-1"
            }
        }),
    );
    let snapshot = phone.snapshot(B);
    assert_eq!(
        snapshot["review"]["change"]["status"],
        "confirmation-required"
    );
    assert_eq!(snapshot["review"]["change"]["title"], "Turn on review?");
    assert!(
        snapshot["review"]["change"].get("token").is_none(),
        "the confirmation token never leaves Rust"
    );
    assert!(
        phone.snapshot(A).get("review").is_none(),
        "the other chat's panel is untouched"
    );
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "folding the answer sends nothing"
    );

    let answer = phone.post("/api/review/confirm", &format!(r#"{{"chat":"{b}"}}"#));

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert!(!answer.contains("token-secret-1"), "`{answer}`");
    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "one confirmed resend: {commands:?}");
    let (chat, request) = desktop_request(&commands[0]);
    assert_eq!(chat, chat_b);
    assert_eq!(request["method"], "set_review_mode");
    assert_eq!(request["requestId"], "desk-review-set-2");
    assert_eq!(
        request["params"],
        json!({"enabled": true, "scope": "clone", "confirmationToken": "token-secret-1"})
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window keeps the chat it was on"
    );
}

#[test]
fn a_review_confirm_or_mode_with_nothing_pending_asks_the_child_nothing() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let confirm = phone.post("/api/review/confirm", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&confirm), 200, "`{confirm}`");
    assert_eq!(body_of(&confirm), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "no pending confirmation asks nothing"
    );

    phone.review_answer(
        B,
        "desk-review-set-1",
        json!({"status": "applied", "enabled": true, "scope": "clone", "changed": true}),
    );
    assert_eq!(phone.taken(), Vec::new());
    let after = phone.post("/api/review/confirm", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&after), 200, "`{after}`");
    assert_eq!(body_of(&after), r#"{"ok":true}"#);
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "an applied change leaves no confirmation to resend"
    );
}

#[test]
fn review_routes_are_post_only_and_no_near_miss_is_a_route() {
    let phone = Phone::start();
    let headers = phone.headers(&[], &[], "");
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    for tail in ["/api/review/mode", "/api/review/confirm"] {
        let get = phone.ask(&request("GET", &phone.path(tail), &pairs));
        assert_eq!(status_of(&get), 405, "GET `{tail}`: `{get}`");
        assert_eq!(body_of(&get), "this path does not take that method");
        let head = phone.ask(&request("HEAD", &phone.path(tail), &pairs));
        assert_eq!(status_of(&head), 405, "HEAD `{tail}`: `{head}`");
        assert_eq!(body_of(&head), "", "HEAD carries no body");
    }
    let body = format!(
        r#"{{"chat":"{}","enabled":true,"scope":"clone"}}"#,
        Phone::id(B)
    );
    for tail in [
        "/api/review/modes",
        "/api/review/confirm/",
        "/api/reviews/mode",
        "/api/review",
        "/api/review/mode%2Fx",
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn review_bodies_are_strict_and_control_bytes_are_refused() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let b = Phone::id(B);
    let mode_cases = [
        json!({"chat": b, "enabled": true, "scope": "repo"}),
        json!({"chat": b, "enabled": true}),
        json!({"chat": b, "scope": "clone"}),
        json!({"enabled": true, "scope": "clone"}),
        json!({"chat": b, "enabled": true, "scope": "clone", "extra": 1}),
        json!({"chat": b, "enabled": "true", "scope": "clone"}),
        json!({"chat": 1, "enabled": true, "scope": "clone"}),
        json!({"chat": b, "enabled": true, "scope": null}),
        json!({"chat": b, "enabled": true, "scope": "cl\u{0000}ne"}),
        json!({"chat": "a\u{0000}b", "enabled": true, "scope": "clone"}),
        json!({"chat": "a\u{0007}b", "enabled": true, "scope": "global"}),
    ];
    for body in mode_cases {
        let text = body.to_string();
        let answer = phone.post("/api/review/mode", &text);
        assert_eq!(status_of(&answer), 400, "`{text}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    for raw in [
        format!(r#"{{"chat":"{b}","chat":"{b}","enabled":true,"scope":"clone"}}"#),
        format!(r#"{{"chat":"{b}","enabled":true,"scope":"clone","scope":"global"}}"#),
        format!(r#"{{"chat":"{b}","enabled":true,"scope":"clone"}} x"#),
    ] {
        let answer = phone.post("/api/review/mode", &raw);
        assert_eq!(status_of(&answer), 400, "`{raw}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }

    let confirm_cases = [
        json!({}),
        json!({"chat": b, "extra": 1}),
        json!({"chat": 1}),
        json!({"chat": "a\u{0000}b"}),
        json!({"chat": "a\u{0085}b"}),
    ];
    for body in confirm_cases {
        let text = body.to_string();
        let answer = phone.post("/api/review/confirm", &text);
        assert_eq!(status_of(&answer), 400, "`{text}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    for raw in [
        format!(r#"{{"chat":"{b}","chat":"{b}"}}"#),
        format!(r#"{{"chat":"{b}"}} x"#),
    ] {
        let answer = phone.post("/api/review/confirm", &raw);
        assert_eq!(status_of(&answer), 400, "`{raw}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn t10_file_routes_are_get_only_and_adopt_is_post_only() {
    let phone = Phone::start();
    let get_headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
    for tail in ["/api/tree", "/api/file", "/api/folders", "/api/search"] {
        let post = phone.post(tail, "{}");
        assert_eq!(status_of(&post), 405, "POST `{tail}`: `{post}`");
    }
    let get_adopt = phone.ask(&request(
        "GET",
        &phone.path("/api/workspace/adopt"),
        &get_headers,
    ));
    assert_eq!(status_of(&get_adopt), 405, "`{get_adopt}`");
    let head_adopt = phone.ask(&request(
        "HEAD",
        &phone.path("/api/workspace/adopt"),
        &get_headers,
    ));
    assert_eq!(status_of(&head_adopt), 405, "`{head_adopt}`");
    for tail in [
        "/api/tree/",
        "/api/filex",
        "/api/folders/",
        "/api/searc",
        "/api/search/",
        "/api/search/x",
        "/api/workspace/adopt/",
        "/api/workspace/adoptx",
    ] {
        let answer = phone.ask(&request("GET", &phone.path(tail), &get_headers));
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{tail}`");
    }
    let missing = phone.ask(&request("GET", &phone.path("/api/tree"), &get_headers));
    assert_eq!(status_of(&missing), 404, "`{missing}`");
    assert_eq!(body_of(&missing), "not found");

    let body = r#"{"path":"x"}"#;
    let no_site = phone.post_with("/api/workspace/adopt", body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_site), 403, "`{no_site}`");
    let wrong_type = phone.post_with(
        "/api/workspace/adopt",
        body,
        &[("Content-Type", "text/plain")],
        &[],
    );
    assert_eq!(status_of(&wrong_type), 415, "`{wrong_type}`");
    let length = body.len().to_string();
    let no_secret = phone.ask(&format!(
        "{}{body}",
        request(
            "POST",
            "/api/workspace/adopt",
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &length),
            ]
        )
    ));
    assert_eq!(status_of(&no_secret), 404, "`{no_secret}`");
}

#[test]
fn review_routes_answer_a_bare_404_for_an_unknown_chat() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let missing = Phone::id("C:/dev/gentle/nope.json");
    for (tail, body) in [
        (
            "/api/review/mode",
            format!(r#"{{"chat":"{missing}","enabled":true,"scope":"clone"}}"#),
        ),
        ("/api/review/confirm", format!(r#"{{"chat":"{missing}"}}"#)),
    ] {
        let answer = phone.post(tail, &body);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert_eq!(phone.taken(), Vec::new());
    assert_eq!(
        phone.foreground().as_deref(),
        Some(Phone::id(A).as_str()),
        "the window keeps the chat it was on"
    );
}

#[test]
fn review_routes_share_the_action_budget_and_the_admission_layers() {
    // The budget is one for every action: two spends (a review mode and another
    // action) leave the third request answered 429 with nothing run.
    let phone = Phone::with(Limits {
        action_burst: 2,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let b = Phone::id(B);
    let mode = format!(r#"{{"chat":"{b}","enabled":true,"scope":"clone"}}"#);
    let first = phone.post("/api/review/mode", &mode);
    assert_eq!(status_of(&first), 200, "`{first}`");
    let second = phone.post("/api/stop", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&second), 200, "`{second}`");
    phone.taken();
    let third = phone.post("/api/review/confirm", &format!(r#"{{"chat":"{b}"}}"#));
    assert_eq!(status_of(&third), 429, "`{third}`");
    assert_eq!(body_of(&third), "too many actions at once");
    assert_eq!(phone.taken(), Vec::new());

    // The whole admission pipeline gates the review routes as it gates every
    // other action: not one refused request reaches the app.
    let phone = Phone::start();
    for (tail, body) in [
        ("/api/review/mode", mode.clone()),
        ("/api/review/confirm", format!(r#"{{"chat":"{b}"}}"#)),
    ] {
        let no_evidence = phone.post_with(tail, &body, &[], &["Sec-Fetch-Site"]);
        assert_eq!(status_of(&no_evidence), 403, "`{tail}`: `{no_evidence}`");
        let wrong_type = phone.post_with(tail, &body, &[("Content-Type", "text/plain")], &[]);
        assert_eq!(status_of(&wrong_type), 415, "`{tail}`: `{wrong_type}`");
        let no_length = phone.post_with(tail, &body, &[], &["Content-Length"]);
        assert_eq!(status_of(&no_length), 411, "`{tail}`: `{no_length}`");
        let not_owner = phone.post_with(
            tail,
            &body,
            &[("Tailscale-User-Login", "someone-else@example.com")],
            &[],
        );
        assert_eq!(status_of(&not_owner), 403, "`{tail}`: `{not_owner}`");
    }
    assert_eq!(phone.taken(), Vec::new());
}
