//! `POST /<prefix>/api/continue` over real loopback sockets (phone-sessions S4,
//! S5, S6): the one action that starts work on the computer from the phone.
//!
//! Every request here is one a browser on the phone would write, and every
//! assertion is made where the app really is: on the per-chat commands the fold
//! answered (the runner the bridge arms at startup records them instead of writing
//! to a child) and on the state the holder holds. The tailnet is the fake behind
//! its trait and each server binds a port the operating system just said was free.
//!
//! The five rules this file exists for.
//!
//! ONE: a continue opens the stored session as a chat in the BACKGROUND - the
//! child is asked for through the app's own intent path, and the desktop keeps the
//! chat it was on (L3).
//! TWO: it is idempotent and it is not a race - the id is the session path, so two
//! rapid continues (or a continue of a session the desktop just opened) answer one
//! `opened` and one `already_open`, and exactly ONE child is ever asked for.
//! THREE: the refusals are typed - an id the app's index does not hold is the bare
//! 404 an unknown route is, the live cap is a 409 the PWA can name, and a run that
//! cannot start a child at all is a 502. A refusal never answers 200 with nothing
//! opened.
//! FOUR: it is one action of the closed allowlist - same-origin JSON `POST` only,
//! bounded body, through the same admission layers and the same budget as
//! send/stop/answer.
//! FIVE: it changes nothing else - the 0.9.4 routes stay byte-identical (their own
//! suite, `phone_actions.rs`, is untouched) and the desktop's sidebar and voice and
//! profile channels are never reached from here.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use gentle_app::{ChatCommand, ChatId, Input, SessionItem};
use gentle_core::chat::limits::MAX_LIVE;
use gentle_core::rpc::{base64, RpcCommand, RpcEvent};
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::images::with_attachments;
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, Topic, ID_HEX_LEN,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

/// The session the desktop has in front through every test; the ones the phone
/// continues are stored ones.
const A: &str = "C:/dev/gentle/a.jsonl";

/// The headers a `GET` of this bridge carries.
const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

/// One running phone bridge over an app that really folds: the holder, the server
/// the switch would start, the secret, what the per-chat commands answered, and the
/// scratch store the sessions live in.
struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    dir: tempfile::TempDir,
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
        // The session-file seam the Profile tab reads through, armed with the store
        // this test owns: the phone's saved routes ask for exactly this.
        let store = dir.path().join("sessions");
        std::fs::create_dir_all(&store).expect("the scratch store");
        holder.arm_session_files(
            Arc::new(|path: &Path, _language| {
                std::fs::read_to_string(path)
                    .map(Some)
                    .map_err(|error| error.to_string())
            }),
            store,
        );
        // The runner the bridge installs at startup (`Bridge::arm_events`), with a
        // recorder in place of the child's pipe: what a continue asks for is exactly
        // what would have been started.
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("the recorder").extend(batch);
        }));
        // The projection and the saved-session source, then the actor: exactly the
        // steps the bridge takes at startup.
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
            commands,
            dir,
        };
        phone.open_desktop_chat(A);
        phone
    }

    fn store(&self) -> PathBuf {
        self.dir.path().join("sessions")
    }

    /// One stored session file, inside the store the phone reads.
    fn write(&self, name: &str) -> PathBuf {
        let folder = self.store().join("p");
        std::fs::create_dir_all(&folder).expect("the project folder");
        let path = folder.join(name);
        std::fs::write(&path, "").expect("the session file");
        path
    }

    /// One stored session as the app's index holds it, `index` being what tells two
    /// of them apart.
    fn session(&self, path: &Path, index: u64) -> SessionItem {
        SessionItem {
            path: path.to_string_lossy().into_owned(),
            title: format!("Sesión guardada {index}"),
            cwd: "/home/me/gentle-desk".to_owned(),
            modified_ms: 1_000 + index,
            message_count: 3,
        }
    }

    /// The sessions the app's index lists, as [`Input::SessionsLoaded`] carries them.
    fn listed(&self, sessions: Vec<SessionItem>) {
        self.holder.fold_input(Input::SessionsLoaded(sessions));
    }

    /// One chat starts a turn, as its child's `agent_start` would.
    fn working(&self, path: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::AgentStart,
        });
    }

    /// One chat the DESKTOP opened, confirmed and left in front.
    fn open_desktop_chat(&self, path: &str) {
        self.holder.dispatch(UiIntent::OpenChat {
            chat_id: path.to_owned(),
        });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }

    /// The phone's opaque ids of the stored sessions, by the title they were listed
    /// with: read from the list the phone itself reads.
    fn opaque_ids(&self) -> Vec<(String, String)> {
        let answer = ask(
            self.port,
            &request("GET", &self.path("/api/saved"), &HEADERS),
        );
        assert_eq!(
            status_of(&answer),
            200,
            "the saved list answers: `{answer}`"
        );
        let list: serde_json::Value =
            serde_json::from_str(body_of(&answer)).expect("the list is JSON");
        list["rows"]
            .as_array()
            .expect("the list carries rows")
            .iter()
            .map(|row| {
                (
                    row["title"].as_str().expect("a title").to_owned(),
                    row["id"].as_str().expect("an id").to_owned(),
                )
            })
            .collect()
    }

    /// The opaque id of one listed session.
    fn opaque_id(&self, path: &Path, index: u64) -> String {
        let title = self.session(path, index).title;
        self.opaque_ids()
            .into_iter()
            .find(|(named, _id)| *named == title)
            .map(|(_title, id)| id)
            .unwrap_or_else(|| panic!("`{title}` is not in the saved list"))
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    /// One continue, written the way the PWA writes it: one JSON object with the
    /// opaque id, escaped by the JSON writer and never by the caller.
    fn continue_id(&self, id: &str) -> String {
        let body = serde_json::json!({ "id": id }).to_string();
        self.post("/api/continue", &body)
    }

    /// One admitted `POST`, with the evidence a change must carry (S3).
    fn post(&self, tail: &str, body: &str) -> String {
        self.post_with(tail, body, &[], &[])
    }

    /// The same, with the headers a test adds or leaves out.
    fn post_with(&self, tail: &str, body: &str, extra: &[(&str, &str)], omit: &[&str]) -> String {
        let headers = self.headers(extra, omit, body);
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &pairs)),
        )
    }

    /// The headers one admitted POST carries: what the phone's browser sends, minus
    /// what a test leaves out, plus what it adds or replaces.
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

    /// What the fold answered since the last call, taken and cleared.
    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    /// The ids of every chat the app holds open, as the phone's inbox names them.
    fn open_ids(&self) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Inbox)
            .expect("the inbox is always a topic");
        let inbox: serde_json::Value = serde_json::from_str(&json).expect("a snapshot");
        inbox["chats"]
            .as_array()
            .expect("the inbox carries chats")
            .iter()
            .map(|row| {
                row["id"]
                    .as_str()
                    .expect("every chat names its id")
                    .to_owned()
            })
            .collect()
    }

    /// The mark the phone's inbox draws for one chat, `None` when it is not open.
    fn mark_of(&self, chat: &ChatId) -> Option<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Inbox)
            .expect("the inbox is always a topic");
        let inbox: serde_json::Value = serde_json::from_str(&json).expect("a snapshot");
        inbox["chats"]
            .as_array()
            .expect("the inbox carries chats")
            .iter()
            .find(|row| row["id"].as_str() == Some(chat.as_str()))
            .and_then(|row| row["mark"].as_str())
            .map(str::to_owned)
    }

    /// The chat the desktop is on.
    fn foreground(&self) -> Option<String> {
        self.holder.view().foreground_chat.clone()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

/// One answer's JSON body, parsed.
fn json_of(answer: &str) -> serde_json::Value {
    serde_json::from_str(body_of(answer))
        .unwrap_or_else(|error| panic!("`{answer}` is not JSON: {error}"))
}

/// The chat one stored session's path names: the id the desktop's own open gives
/// it, and the id a continue must hand back.
fn chat_of(path: &Path) -> ChatId {
    ChatId::of_session(&path.to_string_lossy())
}

// --------------------------------------------------------------- opening it

#[test]
fn a_continue_opens_the_saved_session_in_the_background_and_answers_its_chat() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    assert_eq!(id.len(), ID_HEX_LEN, "the list names the row opaquely");
    let chat = chat_of(&saved);

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        json_of(&answer),
        serde_json::json!({ "chat": chat.as_str(), "state": "opened" }),
        "the answer names the chat it opened, so the phone can send to it (S4)"
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat: chat.clone() }],
        "one child, asked for through the app's own intent path"
    );
    assert_eq!(
        phone.foreground(),
        Some(ChatId::of_session(A).as_str().to_owned()),
        "the desktop's foreground chat does not change (L3)"
    );
    assert!(
        phone.open_ids().contains(&chat.as_str().to_owned()),
        "the chat is open now: the phone can navigate to it"
    );
    assert_eq!(
        phone.mark_of(&chat).as_deref(),
        Some("Opening"),
        "and it says it is coming up, as a chat the desktop just opened does"
    );
    assert!(
        !body_of(&answer).contains(&id),
        "the answer hands back the CHAT's id, never the opaque name the row carried"
    );
}

#[test]
fn a_continued_chat_takes_pending_attachments_and_sends_them_with_the_message() {
    // T5 (phone-polish S8): once continue named the chat, the resume composer
    // uploads through the existing validated /api/upload route and the ordinary
    // send carries those pending attachments with the typed message.
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let answer = phone.continue_id(&id);
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let chat = json_of(&answer)["chat"]
        .as_str()
        .expect("the chat id")
        .to_owned();
    let chat_id = ChatId::of_text(&chat).expect("a chat id");
    phone.taken();

    let mut png = vec![0x55; 32];
    png[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    let pdf = b"%PDF-1.7\nphone resume".to_vec();
    let image = phone.post(
        "/api/upload",
        &serde_json::json!({
            "chat": chat,
            "kind": "image",
            "name": "foto.png",
            "data": base64::encode(&png),
        })
        .to_string(),
    );
    assert_eq!(status_of(&image), 200, "`{image}`");
    let document = phone.post(
        "/api/upload",
        &serde_json::json!({
            "chat": chat,
            "kind": "document",
            "name": "nota.pdf",
            "data": base64::encode(&pdf),
        })
        .to_string(),
    );
    assert_eq!(status_of(&document), 200, "`{document}`");

    // The child opens, then the message is sent: the existing send picks the
    // chat's pending attachments up, exactly like the chat composer's send.
    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    phone.taken();
    let sent = phone.post(
        "/api/send",
        &serde_json::json!({ "chat": chat, "text": "mirá esto" }).to_string(),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");
    assert_eq!(body_of(&sent), r#"{"ok":true,"queued":false}"#);
    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "one send command");
    let attachments = phone.holder.take_images(&chat_id);
    let merged = with_attachments(
        commands.into_iter().next().expect("one command"),
        attachments,
    );
    let gentle_app::ChatCommand::Send { chat: named, rpc } = merged else {
        panic!("the send is a chat command");
    };
    assert_eq!(named, chat_id);
    let text = rpc.prompt_text().expect("a prompt");
    assert!(text.contains("mirá esto"), "`{text}`");
    assert!(text.contains("Attached image: foto.png"), "`{text}`");
    assert!(text.contains("Attached file:"), "`{text}`");
    assert!(text.contains(".pdf"), "`{text}`");
    let RpcCommand::PromptWithImages { images, .. } = rpc else {
        panic!("the prompt carries the uploaded image");
    };
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].mime_type, "image/png");
    assert_eq!(images[0].data, base64::encode(&png));
}

#[test]
fn a_send_while_the_continued_chat_is_opening_waits_and_then_delivers_with_attachments() {
    // S1/S2 (phone-resume-dead): the resume flow continues and sends right away;
    // while the child is still coming up the prompt waits in the new-chat queue
    // and goes out once, with the pending upload, when the child opens.
    let phone = Phone::start();
    let saved = phone.write("opening.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let answer = phone.continue_id(&id);
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let chat = json_of(&answer)["chat"]
        .as_str()
        .expect("the chat id")
        .to_owned();
    let chat_id = ChatId::of_text(&chat).expect("a chat id");
    phone.taken();

    let mut png = vec![0x55; 32];
    png[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    let uploaded = phone.post(
        "/api/upload",
        &serde_json::json!({
            "chat": chat,
            "kind": "image",
            "name": "foto.png",
            "data": base64::encode(&png),
        })
        .to_string(),
    );
    assert_eq!(status_of(&uploaded), 200, "`{uploaded}`");
    phone.taken();

    let sent = phone.post(
        "/api/send",
        &serde_json::json!({ "chat": chat, "text": "mirá esto" }).to_string(),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");
    assert_eq!(body_of(&sent), r#"{"ok":true,"queued":true}"#);
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "the child is still opening, so nothing goes out yet"
    );

    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    let commands = phone.taken();
    assert_eq!(commands.len(), 1, "one send command when the child is up");
    let attachments = phone.holder.take_images(&chat_id);
    let merged = with_attachments(
        commands.into_iter().next().expect("one command"),
        attachments,
    );
    let gentle_app::ChatCommand::Send { chat: named, rpc } = merged else {
        panic!("the send is a chat command");
    };
    assert_eq!(named, chat_id);
    assert!(rpc
        .prompt_text()
        .expect("a prompt")
        .contains("Attached image: foto.png"));
    let RpcCommand::PromptWithImages { images, .. } = rpc else {
        panic!("the prompt carries the uploaded image");
    };
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].data, base64::encode(&png));
}

#[test]
fn a_second_continue_of_the_same_session_is_already_open_and_starts_nothing() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    assert_eq!(status_of(&phone.continue_id(&id)), 200);
    assert_eq!(phone.taken().len(), 1);
    let chat = chat_of(&saved);

    let again = phone.continue_id(&id);

    assert_eq!(status_of(&again), 200, "`{again}`");
    assert_eq!(
        json_of(&again),
        serde_json::json!({ "chat": chat.as_str(), "state": "already_open" }),
        "the same id, one chat, and no second child"
    );
    assert_eq!(phone.taken(), Vec::new(), "the second tap starts nothing");
}

#[test]
fn two_rapid_continues_of_one_session_start_exactly_one_child() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);
    let body = serde_json::json!({ "id": id }).to_string();
    let written = format!(
        "{}{body}",
        request(
            "POST",
            &phone.path("/api/continue"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &body.len().to_string()),
            ],
        )
    );
    let port = phone.port;

    // Two connections, written at once: the second arrives while the first is
    // being folded, which is the race a thumb can produce.
    let start = std::sync::Barrier::new(2);
    let answers: Vec<String> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..2 {
            let written = written.clone();
            let start = &start;
            handles.push(scope.spawn(move || {
                start.wait();
                ask(port, &written)
            }));
        }
        handles
            .into_iter()
            .map(|handle| handle.join().expect("the worker answers"))
            .collect()
    });

    let mut opened = 0;
    for answer in &answers {
        assert_eq!(status_of(answer), 200, "both are answered: `{answer}`");
        assert_eq!(
            json_of(answer)["chat"].as_str(),
            Some(chat.as_str()),
            "both name the one chat of that session"
        );
        match json_of(answer)["state"].as_str() {
            Some("opened") => opened += 1,
            Some("already_open") => {}
            other => panic!("`{answer}` carries no state: {other:?}"),
        }
    }
    assert_eq!(opened, 1, "exactly one of the two opened it");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat }],
        "and the app was asked for exactly ONE child"
    );
}

#[test]
fn a_continue_of_a_session_the_desktop_just_opened_is_already_open() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    // The list named it while it was stored; the desktop opens it first.
    let id = phone.opaque_id(&saved, 1);
    phone.open_desktop_chat(&saved.to_string_lossy());
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(json_of(&answer)["state"].as_str(), Some("already_open"));
    assert_eq!(
        json_of(&answer)["chat"].as_str(),
        Some(chat_of(&saved).as_str()),
        "the id the phone must send to afterwards"
    );
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a session the app holds open is never started twice"
    );
    assert_eq!(
        phone.foreground(),
        Some(chat_of(&saved).as_str().to_owned()),
        "and the desktop stays where it is"
    );
}

// ------------------------------------------------------------- the refusals

#[test]
fn a_continue_at_the_live_cap_is_a_typed_409_that_opens_nothing() {
    // The live cap can only refuse when EVERY live child is protected - the
    // foreground one, one running a turn, one still starting (`policy::admit`).
    // Six chats running a turn is exactly that state.
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    // `A` is already open; five more make the cap, and every one of the six runs a
    // turn, so none of them may be stopped to make room.
    phone.working(A);
    for index in 0..MAX_LIVE - 1 {
        let path = format!("C:/dev/gentle/live{index}.jsonl");
        phone.open_desktop_chat(&path);
        phone.working(&path);
    }
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 409, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "your computer has no room for another chat right now",
        "the one line the PWA names the cap by"
    );
    assert_eq!(phone.taken(), Vec::new(), "no child was asked for");
    assert!(
        !phone
            .open_ids()
            .contains(&chat_of(&saved).as_str().to_owned()),
        "and nothing was opened, which is what the 409 promises"
    );
}

#[test]
fn at_the_live_cap_a_chat_that_can_be_reaped_is_no_refusal() {
    // The cap is the HOST's own rule: at six live children the least recently used
    // unprotected one makes room, so a continue is only refused when none of them
    // may be stopped. Five busy chats and one idle is the state that proves the
    // rule is reused and not re-invented.
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    // `A` is the one idle chat, and the five opened after it are busy: the window
    // ends up on the last of them, so `A` is unprotected and is the one the host
    // stops to make room.
    for index in 0..MAX_LIVE - 1 {
        let path = format!("C:/dev/gentle/busy{index}.jsonl");
        phone.open_desktop_chat(&path);
        phone.working(&path);
    }
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(json_of(&answer)["state"].as_str(), Some("opened"));
    assert_eq!(phone.taken().len(), 1);
}

#[test]
fn an_id_the_index_does_not_hold_is_the_same_bare_404_as_an_unknown_route() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let known = phone.opaque_id(&saved, 1);
    phone.taken();
    let path = saved.to_string_lossy().into_owned();

    for id in [
        // A name shaped like one of this run's, never issued.
        "0".repeat(ID_HEX_LEN),
        // The shape rules: a whole path, one that climbs, an empty value, a short
        // name, and a name carrying a byte an id never holds.
        path.clone(),
        "../../../etc/passwd".to_owned(),
        String::new(),
        known[..ID_HEX_LEN - 1].to_owned(),
        format!("{}z", &known[..ID_HEX_LEN - 1]),
    ] {
        let answer = phone.continue_id(&id);
        assert_eq!(status_of(&answer), 404, "`{id}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "the bare 404, nothing more");
    }
    assert_eq!(phone.taken(), Vec::new(), "nothing was started");
    assert_eq!(
        phone.foreground(),
        Some(ChatId::of_session(A).as_str().to_owned())
    );
}

#[test]
fn a_session_that_left_the_index_is_not_found() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    // The session list stops holding it: deleted on the computer.
    phone.listed(Vec::new());

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn a_run_that_cannot_start_a_child_answers_a_distinct_502() {
    // The launcher is not on this machine (`launcher_found: false` at startup): no
    // chat can start, so a continue says so BEFORE it folds anything - never a 200
    // with nothing opened.
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    phone.holder.set_launcher_found(false);
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 502, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "the chat could not be started on the computer",
        "a failure of its own, distinct from the cap's 409"
    );
    assert_eq!(phone.taken(), Vec::new(), "and nothing was asked for");
    assert!(
        !phone
            .open_ids()
            .contains(&chat_of(&saved).as_str().to_owned()),
        "nothing was opened"
    );
}

// -------------------------------------------------------- the closed allowlist

#[test]
fn a_get_of_the_continue_path_is_refused_with_405_and_an_unknown_path_is_404() {
    let phone = Phone::start();
    let headers: Vec<(&str, &str)> = vec![
        ("Host", DNS),
        ("Tailscale-User-Login", OWNER),
        ("Sec-Fetch-Site", "same-origin"),
    ];

    let answer = ask(
        phone.port,
        &request("GET", &phone.path("/api/continue"), &headers),
    );
    assert_eq!(status_of(&answer), 405, "`{answer}`");
    assert_eq!(body_of(&answer), "this path does not take that method");

    // An action is never reachable by another name.
    for tail in ["/api/continues", "/api/open", "/api/resume"] {
        let refused = phone.post(tail, &format!(r#"{{"id":"{}"}}"#, "0".repeat(ID_HEX_LEN)));
        assert_eq!(status_of(&refused), 404, "`{tail}`: `{refused}`");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn the_admission_of_every_other_route_gates_a_continue_too() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let body = serde_json::json!({ "id": &id }).to_string();

    let cross_site = phone.post_with(
        "/api/continue",
        &body,
        &[("Sec-Fetch-Site", "cross-site")],
        &[],
    );
    assert_eq!(status_of(&cross_site), 403, "`{cross_site}`");

    let no_evidence = phone.post_with("/api/continue", &body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_evidence), 403, "`{no_evidence}`");

    let no_type = phone.post_with("/api/continue", &body, &[], &["Content-Type"]);
    assert_eq!(status_of(&no_type), 415, "`{no_type}`");

    let no_length = phone.post_with("/api/continue", &body, &[], &["Content-Length"]);
    assert_eq!(status_of(&no_length), 411, "`{no_length}`");

    let not_the_owner = phone.post_with(
        "/api/continue",
        &body,
        &[("Tailscale-User-Login", "someone-else@example.com")],
        &[],
    );
    assert_eq!(status_of(&not_the_owner), 403, "`{not_the_owner}`");

    let another_host = phone.post_with("/api/continue", &body, &[("Host", "evil.example")], &[]);
    assert_eq!(status_of(&another_host), 403, "`{another_host}`");

    let no_secret = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                &format!("/{}/api/continue", "0".repeat(64)),
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "application/json"),
                    ("Content-Length", &body.len().to_string()),
                ],
            )
        ),
    );
    assert_eq!(status_of(&no_secret), 404, "`{no_secret}`");

    assert_eq!(
        phone.taken(),
        Vec::new(),
        "not one refused request reached the app"
    );
}

#[test]
fn the_continue_body_is_read_strictly() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);

    for body in [
        String::new(),
        "no es json".to_owned(),
        format!(r#"{{"id":"{id}","extra":1}}"#),
        format!(r#"{{"id":{id}}}"#),
        format!(r#"{{"id":"{id}","id":"{id}"}}"#),
        r#"{"chat":"hola"}"#.to_owned(),
        "[]".to_owned(),
    ] {
        let answer = phone.post("/api/continue", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn one_continue_costs_one_action_of_the_budget() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    let first = phone.write("first.jsonl");
    let second = phone.write("second.jsonl");
    phone.listed(vec![phone.session(&first, 1), phone.session(&second, 2)]);
    let first_id = phone.opaque_id(&first, 1);
    let second_id = phone.opaque_id(&second, 2);

    assert_eq!(status_of(&phone.continue_id(&first_id)), 200);
    let refused = phone.continue_id(&second_id);

    assert_eq!(status_of(&refused), 429, "`{refused}`");
    assert_eq!(body_of(&refused), "too many actions at once");
    assert_eq!(
        phone.taken().len(),
        1,
        "the refused one started nothing at all"
    );
}

// ------------------------------------------------------- nothing else moves

#[test]
fn a_continue_leaves_the_other_routes_exactly_as_they_were() {
    // S6: the 0.9.4 routes answer what they always answered. Their own suite
    // (`phone_actions.rs`) is untouched and pins them byte for byte; this is the
    // one assertion that a continue on the wire did not reshape them.
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    assert_eq!(status_of(&phone.continue_id(&id)), 200);
    phone.taken();

    let ping = ask(
        phone.port,
        &request("GET", &phone.path("/api/ping"), &HEADERS),
    );
    assert_eq!(status_of(&ping), 200, "`{ping}`");
    assert_eq!(body_of(&ping), r#"{"ok":true}"#);

    let stop = phone.post(
        "/api/stop",
        &serde_json::json!({ "chat": chat_of(&saved).as_str() }).to_string(),
    );
    assert_eq!(status_of(&stop), 200, "`{stop}`");
    assert_eq!(body_of(&stop), r#"{"ok":true,"stopped":false}"#);
    phone.taken();

    // The chat the phone continued is an ordinary open chat, and the desktop keeps
    // the chat it was on.
    assert_eq!(
        phone.foreground(),
        Some(ChatId::of_session(A).as_str().to_owned())
    );
}
