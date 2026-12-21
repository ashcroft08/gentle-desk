//! The phone's new-chat and close-chat powers (phone-new-chat T2, T2b, S2, S3,
//! S5) plus the read that lists every workspace the app knows.
//!
//! Every request goes through real loopback sockets and the app really folds:
//! the tailnet is the fake behind its trait, the prefix lives in a scratch
//! folder outside the worktree, the workspaces live in scratch folders too, and
//! the per-chat commands are recorded where the child runner would receive them.
//! The assertions are the phone's contract: the known workspaces match the
//! desktop sidebar's own grouping, no answer ever carries a filesystem path, a
//! new chat resolves an opaque workspace id to a real folder and queues its first
//! message until the chat leaves Opening (delivered exactly once), and a close
//! refuses a busy chat without `force` while never moving the desktop's
//! foreground to another chat.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use gentle_app::{ChatCommand, ChatId, Input, Intent, SessionItem};
use gentle_core::chat::limits::MAX_LIVE;
use gentle_core::rpc::{base64, ImageContent, RpcCommand, RpcEvent, UiRequest};
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{UiIntent, MAX_PHONE_WORKSPACES};
use gentle_desk_lib::images::with_attachments;
use gentle_desk_lib::pending::PendingFolders;
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, Topic, MAX_TEXT_CHARS,
};
use gentle_runtime::workspaces;
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const A: &str = "C:/dev/gentle/a.jsonl";
const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    folders: Arc<PendingFolders>,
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
        // The same pending-folder table the real bridge shares with the
        // executor: the new-chat action puts the workspace folder here.
        let folders = Arc::new(PendingFolders::default());
        holder.set_folders(Arc::clone(&folders));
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
            commands,
            folders,
            dir,
        };
        phone.open_desktop_chat(A);
        phone
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn get(&self, tail: &str) -> String {
        ask(self.port, &request("GET", &self.path(tail), &HEADERS))
    }

    fn post(&self, tail: &str, body: &str) -> String {
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
            ("Content-Length", &body.len().to_string()),
        ];
        let headers: Vec<(&str, &str)> = headers.to_vec();
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &headers)),
        )
    }

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    fn workspace(&self, path: &Path) -> String {
        self.holder
            .update_config(|config| config.add_workspace(&path.to_string_lossy()));
        self.holder
            .config_value()
            .workspace(&path.to_string_lossy())
            .expect("the workspace was added")
            .path
            .clone()
    }

    fn workspaces(&self) -> serde_json::Value {
        let answer = self.get("/api/workspaces");
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        serde_json::from_str(body_of(&answer)).expect("the workspaces answer is JSON")
    }

    fn workspace_id(&self, label: &str) -> String {
        self.workspaces()["workspaces"]
            .as_array()
            .expect("a workspaces array")
            .iter()
            .find(|workspace| workspace["label"].as_str() == Some(label))
            .and_then(|workspace| workspace["id"].as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("no workspace labelled `{label}`"))
    }

    fn new_chat(&self, workspace: &str, text: &str) -> String {
        let body = serde_json::json!({ "workspace": workspace, "text": text }).to_string();
        self.post("/api/new", &body)
    }

    fn new_chat_attachments(
        &self,
        workspace: &str,
        text: &str,
        attachments: serde_json::Value,
    ) -> String {
        let body = serde_json::json!({
            "workspace": workspace,
            "text": text,
            "attachments": attachments,
        })
        .to_string();
        self.post("/api/new", &body)
    }

    fn pending(&self, chat: &str) -> usize {
        self.holder.images().pending(chat).len()
    }

    fn attachments_dir(&self) -> PathBuf {
        self.dir.path().join("phone").join("attachments")
    }

    fn close_chat(&self, chat: &str, force: bool) -> String {
        let body = if force {
            serde_json::json!({ "chat": chat, "force": true }).to_string()
        } else {
            serde_json::json!({ "chat": chat }).to_string()
        };
        self.post("/api/close", &body)
    }

    fn listed(&self, sessions: Vec<SessionItem>) {
        self.holder.fold_input(Input::SessionsLoaded(sessions));
    }

    fn open_desktop_chat(&self, path: &str) {
        self.holder.dispatch(UiIntent::OpenChat {
            chat_id: path.to_owned(),
        });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }

    fn working(&self, path: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::AgentStart,
        });
    }

    fn asking(&self, path: &str, dialog: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::UiRequest(UiRequest::Select {
                id: dialog.to_owned(),
                title: "¿Sí o No?".to_owned(),
                options: vec!["Sí".to_owned(), "No".to_owned()],
                timeout: None,
            }),
        });
    }

    fn open_ids(&self) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Inbox)
            .expect("the inbox is always a topic");
        let inbox: serde_json::Value =
            serde_json::from_str(&json).expect("a snapshot is one JSON document");
        inbox["chats"]
            .as_array()
            .expect("the inbox carries a list")
            .iter()
            .map(|row| row["id"].as_str().expect("a chat id").to_owned())
            .collect()
    }

    fn said(&self, chat: &str) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&Topic::Chat(chat.to_owned()))
            .expect("the chat is open");
        let snapshot: serde_json::Value = serde_json::from_str(&json).expect("a snapshot");
        snapshot["items"]
            .as_array()
            .expect("a snapshot carries items")
            .iter()
            .filter(|row| row["kind"].as_str() == Some("Message"))
            .map(|row| row["data"]["text"].as_str().expect("a text row").to_owned())
            .collect()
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

fn json_of(answer: &str) -> serde_json::Value {
    serde_json::from_str(body_of(answer))
        .unwrap_or_else(|error| panic!("`{answer}` is not JSON: {error}"))
}

fn png_bytes(len: usize) -> Vec<u8> {
    let mut bytes = vec![0x55; len.max(8)];
    bytes[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    bytes
}

fn pdf_bytes(extra: usize) -> Vec<u8> {
    let mut bytes = b"%PDF-1.7\n".to_vec();
    bytes.resize(bytes.len() + extra, b'x');
    bytes
}

fn attachment(kind: &str, name: &str, bytes: &[u8]) -> serde_json::Value {
    serde_json::json!({
        "kind": kind,
        "name": name,
        "data": base64::encode(bytes),
    })
}

fn attachment_base64(kind: &str, name: &str, data: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": kind,
        "name": name,
        "data": data,
    })
}

fn files_under(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    out.sort();
    out
}

fn is_uuid_name(name: &str, extension: &str) -> bool {
    let Some(stem) = name.strip_suffix(&format!(".{extension}")) else {
        return false;
    };
    stem.len() == 36
        && stem.chars().enumerate().all(|(at, glyph)| {
            if [8, 13, 18, 23].contains(&at) {
                glyph == '-'
            } else {
                glyph.is_ascii_hexdigit()
            }
        })
}

fn sorted_open(phone: &Phone) -> Vec<String> {
    let mut ids = phone.open_ids();
    ids.sort();
    ids
}

// ---------------------------------------------------------- the workspaces read

#[test]
fn the_workspaces_read_matches_the_desktop_sidebar_and_never_carries_a_path() {
    let phone = Phone::start();
    let configured = phone.dir.path().join("configured-space");
    let configured_path = phone.workspace(&configured);
    let derived_cwd = "/home/me/session-derived-space";
    let derived_path = phone.dir.path().join("derived.jsonl");
    phone.listed(vec![SessionItem {
        path: derived_path.to_string_lossy().into_owned(),
        title: "Una guardada".to_owned(),
        cwd: derived_cwd.to_owned(),
        modified_ms: 1_000,
        message_count: 1,
    }]);

    let answer = phone.get("/api/workspaces");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = body_of(&answer);
    assert!(
        !body.contains(&configured_path),
        "the configured folder's raw path never travels: `{body}`"
    );
    assert!(
        !body.contains(derived_cwd),
        "the session-derived folder's raw path never travels: `{body}`"
    );
    let list: serde_json::Value = serde_json::from_str(body).expect("JSON");
    let sessions = vec![SessionItem {
        path: derived_path.to_string_lossy().into_owned(),
        title: "Una guardada".to_owned(),
        cwd: derived_cwd.to_owned(),
        modified_ms: 1_000,
        message_count: 1,
    }];
    let expected = workspaces::build(&phone.holder.config_value(), &sessions);
    let expected_labels: Vec<String> = expected
        .workspaces
        .iter()
        .map(|space| gentle_desk_lib::phone::workspace::label(&space.label))
        .collect();
    assert_eq!(
        list["total"].as_u64(),
        Some(2),
        "the configured and the session-derived workspace are both known"
    );
    let labels: Vec<&str> = list["workspaces"]
        .as_array()
        .expect("a workspaces array")
        .iter()
        .map(|workspace| workspace["label"].as_str().expect("a label"))
        .collect();
    assert_eq!(
        labels,
        expected_labels
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    for (workspace, expected) in list["workspaces"]
        .as_array()
        .expect("a workspaces array")
        .iter()
        .zip(&expected.workspaces)
    {
        assert_eq!(
            workspace["id"].as_str(),
            gentle_desk_lib::phone::workspace::id_of(&expected.key).as_deref(),
            "the id is the existing opaque SHA-256 id of the sidebar key"
        );
        assert_eq!(
            workspace.as_object().expect("an object").len(),
            2,
            "each entry carries id and label only"
        );
        let label = workspace["label"].as_str().expect("a label");
        assert!(
            !label.contains('/') && !label.contains('\\'),
            "no label is a path: {label:?}"
        );
    }
    let _ = phone.workspace_id("configured-space");
}

#[test]
fn the_workspaces_read_is_bounded_like_the_saved_chips() {
    let phone = Phone::start();
    let base = phone.dir.path().join("many");
    std::fs::create_dir_all(&base).expect("the scratch base");
    for index in 0..(MAX_PHONE_WORKSPACES + 4) {
        let path = base.join(format!("w{index}"));
        std::fs::create_dir_all(&path).expect("a workspace folder");
        phone.workspace(&path);
    }

    let answer = phone.get("/api/workspaces");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let list: serde_json::Value = serde_json::from_str(body_of(&answer)).expect("JSON");
    assert_eq!(
        list["workspaces"].as_array().expect("a list").len(),
        MAX_PHONE_WORKSPACES
    );
    assert_eq!(
        list["total"].as_u64(),
        Some((MAX_PHONE_WORKSPACES + 4) as u64),
        "total is the real known count"
    );
    assert!(
        !body_of(&answer).contains(&base.to_string_lossy().into_owned()),
        "no raw path in the bounded list either"
    );
}

// ------------------------------------------------------------------- new chat

#[test]
fn a_new_chat_opens_in_its_known_workspace_and_delivers_the_first_message_once() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("alpha");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    let folder_path = phone.workspace(&folder);
    let id = phone.workspace_id("alpha");
    let prompt = "arrancá con la tarea nueva";

    let answer = phone.new_chat(&id, prompt);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let chat = body["chat"].as_str().expect("the chat id").to_owned();
    assert!(chat.starts_with("new-"), "a fresh chat id: `{chat}`");
    assert_eq!(body["state"].as_str(), Some("opened"));
    assert!(
        !body_of(&answer).contains(&folder_path),
        "the answer never carries the workspace path: `{answer}`"
    );
    let chat_id = ChatId::of_text(&chat).expect("the chat id round-trips");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground {
            chat: chat_id.clone()
        }],
        "the child is asked for in the background, like continue"
    );
    assert_eq!(
        phone.folders.take(&chat),
        Some(PathBuf::from(&folder_path)),
        "the executor receives the resolved workspace folder"
    );
    assert_eq!(
        phone.holder.view().foreground_folder.map(|f| f.path),
        Some(folder_path.clone()),
        "the new chat's folder hint names the workspace"
    );
    assert_eq!(
        phone.said(&chat),
        Vec::<String>::new(),
        "the first message waits while the chat is Opening"
    );

    // The first completion ends Opening and the queued prompt goes out once.
    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: chat_id.clone(),
            rpc: RpcCommand::Prompt {
                message: prompt.to_owned()
            },
        }],
        "the first message is delivered through the app's own send path"
    );
    assert_eq!(phone.said(&chat), vec![prompt.to_owned()]);

    // A second completion (a duplicate OpenProcessBackground answer) must not
    // send it again.
    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a second completion sends nothing"
    );
    assert_eq!(
        phone.said(&chat),
        vec![prompt.to_owned()],
        "the user message appears exactly once"
    );
}

#[test]
fn the_queued_first_message_follows_a_rekey_and_goes_out_on_the_first_child_event() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("rekey-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("rekey-space");
    let answer = phone.new_chat(&id, "seguí después del rekey");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let fresh = json_of(&answer)["chat"]
        .as_str()
        .expect("a chat")
        .to_owned();
    let fresh_id = ChatId::of_text(&fresh).expect("a chat id");
    let stored = ChatId::of_session("C:/dev/gentle/stored.jsonl");
    phone.taken();

    phone.holder.fold_input(Input::ChatRekeyed {
        from: fresh_id,
        to: stored.clone(),
    });
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "a rekey while still Opening sends nothing"
    );
    assert_eq!(phone.said(stored.as_str()), Vec::<String>::new());

    phone.holder.fold_input(Input::ChatEvent {
        chat: stored.clone(),
        event: RpcEvent::AgentSettled,
    });
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: stored.clone(),
            rpc: RpcCommand::Prompt {
                message: "seguí después del rekey".to_owned()
            },
        }],
        "the queued first message follows the chat to its stored id and goes out when Opening ends"
    );
    phone.holder.fold_input(Input::ChatEvent {
        chat: stored.clone(),
        event: RpcEvent::AgentSettled,
    });
    assert_eq!(phone.taken(), Vec::new(), "no duplicate on a later event");
}

#[test]
fn a_queued_first_message_survives_another_new_chat_fold_and_goes_out_once() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("two-spaces");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("two-spaces");

    let first_answer = phone.new_chat(&id, "primero");
    assert_eq!(status_of(&first_answer), 200, "`{first_answer}`");
    let first = json_of(&first_answer)["chat"]
        .as_str()
        .expect("a chat")
        .to_owned();
    let first_id = ChatId::of_text(&first).expect("a chat id");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground {
            chat: first_id.clone()
        }]
    );

    // The second new chat's `OpenNewChat` fold sees the first chat's queued
    // first message still waiting: leaving Opening is what delivers it, not
    // another new chat's fold, and that fold must neither drop it nor flush it
    // early.
    let second_answer = phone.new_chat(&id, "segundo");
    assert_eq!(status_of(&second_answer), 200, "`{second_answer}`");
    let second = json_of(&second_answer)["chat"]
        .as_str()
        .expect("a chat")
        .to_owned();
    let second_id = ChatId::of_text(&second).expect("a chat id");
    assert_ne!(first, second, "each new chat gets its own id");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground {
            chat: second_id.clone()
        }],
        "the second fold starts the second chat and flushes nothing early"
    );
    assert_eq!(phone.said(&first), Vec::<String>::new());
    assert_eq!(phone.said(&second), Vec::<String>::new());

    phone.holder.fold_input(Input::ChatOpened {
        chat: first_id.clone(),
    });
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: first_id.clone(),
            rpc: RpcCommand::Prompt {
                message: "primero".to_owned()
            },
        }],
        "the first chat's message still goes out on its own completion"
    );
    phone.holder.fold_input(Input::ChatOpened {
        chat: second_id.clone(),
    });
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::Send {
            chat: second_id.clone(),
            rpc: RpcCommand::Prompt {
                message: "segundo".to_owned()
            },
        }],
        "the second chat's message goes out once on its own completion"
    );
    assert_eq!(phone.said(&first), vec!["primero".to_owned()]);
    assert_eq!(phone.said(&second), vec!["segundo".to_owned()]);
}

#[test]
fn an_unknown_workspace_id_is_the_bare_404_and_changes_nothing() {
    let phone = Phone::start();
    phone.taken();
    let before: Vec<String> = {
        let mut ids = phone.open_ids();
        ids.sort();
        ids
    };

    for id in [
        "0".repeat(32),
        "C:/dev/gentle".to_owned(),
        "../../etc/passwd".to_owned(),
        String::new(),
    ] {
        let answer = phone.new_chat(&id, "hola");
        assert_eq!(status_of(&answer), 404, "`{id}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert_eq!(phone.taken(), Vec::new());
    let mut after = phone.open_ids();
    after.sort();
    assert_eq!(after, before, "nothing was allocated or opened");
}

#[test]
fn a_new_chat_at_the_live_cap_is_a_typed_409_that_opens_nothing() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("cap-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("cap-space");
    phone.working(A);
    for index in 0..MAX_LIVE - 1 {
        let path = format!("C:/dev/gentle/live{index}.jsonl");
        phone.open_desktop_chat(&path);
        phone.working(&path);
    }
    phone.taken();

    let answer = phone.new_chat(&id, "hola");

    assert_eq!(status_of(&answer), 409, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "your computer has no room for another chat right now"
    );
    assert_eq!(phone.taken(), Vec::new(), "no child was asked for");
    assert!(
        !phone.open_ids().iter().any(|chat| chat.starts_with("new-")),
        "nothing was allocated"
    );
}

#[test]
fn the_new_body_is_read_strictly_and_a_bad_text_is_a_400() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    phone.taken();
    let long = "á".repeat(MAX_TEXT_CHARS + 1);
    let cases = [
        String::new(),
        "no es json".to_owned(),
        r#"{"workspace":"0123456789abcdef0123456789abcdef","text":"hola","extra":1}"#.to_owned(),
        r#"{"workspace":"0123456789abcdef0123456789abcdef"}"#.to_owned(),
        r#"{"workspace":1,"text":"hola"}"#.to_owned(),
        r#"{"workspace":"0123456789abcdef0123456789abcdef","text":"   "}"#.to_owned(),
        format!(r#"{{"workspace":"0123456789abcdef0123456789abcdef","text":"{long}"}}"#),
        r#"{"workspace":"0123456789abcdef0123456789abcdef","text":"a\u0000b"}"#.to_owned(),
        r#"{"workspace":"0123456789abcdef0123456789abcdef","workspace":"0123456789abcdef0123456789abcdef","text":"hola"}"#.to_owned(),
    ];
    for body in cases {
        let answer = phone.post("/api/new", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn a_run_that_cannot_start_a_child_answers_a_distinct_502_for_a_new_chat() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("failing-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("failing-space");
    phone.holder.set_launcher_found(false);
    phone.taken();

    let answer = phone.new_chat(&id, "hola");

    assert_eq!(status_of(&answer), 502, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "the chat could not be started on the computer"
    );
    assert_eq!(phone.taken(), Vec::new());
    assert!(!phone.open_ids().iter().any(|chat| chat.starts_with("new-")));
}

// ------------------------------------------------- new chat with attachments (S7)

#[test]
fn a_new_chat_attaches_validated_images_and_documents_before_its_first_message() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("attach-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("attach-space");
    let png = png_bytes(32);
    let pdf = pdf_bytes(32);

    let answer = phone.new_chat_attachments(
        &id,
        "mirá estos adjuntos",
        serde_json::json!([
            attachment("image", "../evil/foto.png", &png),
            attachment("document", "../../evil/report.pdf", &pdf),
        ]),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let chat = json_of(&answer)["chat"]
        .as_str()
        .expect("the chat id")
        .to_owned();
    let chat_id = ChatId::of_text(&chat).expect("a chat id");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground {
            chat: chat_id.clone()
        }],
        "the child starts once the attachments are already pending"
    );
    assert_eq!(phone.pending(&chat), 2);
    let pending = phone.holder.images().pending(&chat);
    assert_eq!(pending[0].name, "foto.png");
    assert_eq!(pending[1].name, "report.pdf");
    let files = files_under(&phone.attachments_dir());
    assert_eq!(files.len(), 1, "one document stored: {files:?}");
    assert!(
        is_uuid_name(&files[0], "pdf"),
        "stored under a server UUID name: {files:?}"
    );
    let doc_path = phone.attachments_dir().join(&files[0]);
    assert_eq!(std::fs::read(&doc_path).expect("stored bytes"), pdf);
    assert!(
        !phone.dir.path().join("evil").exists(),
        "no phone path became a file"
    );
    assert_eq!(
        phone.said(&chat),
        Vec::<String>::new(),
        "the first message waits while the chat is Opening"
    );

    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    let commands = phone.taken();
    let send = commands
        .into_iter()
        .find(|command| matches!(command, ChatCommand::Send { .. }))
        .expect("the first message is delivered");
    let attachments = phone.holder.take_images(&chat_id);
    let merged = with_attachments(send, attachments);
    assert_eq!(
        merged,
        ChatCommand::Send {
            chat: chat_id,
            rpc: RpcCommand::prompt_with_images(
                format!(
                    "mirá estos adjuntos\n\nAttached image: foto.png\nAttached file: {}",
                    doc_path.display()
                ),
                vec![ImageContent {
                    mime_type: "image/png".to_owned(),
                    data: base64::encode(&png),
                }],
            ),
        },
        "the first prompt carries the image and the document path like the desktop"
    );
    assert_eq!(phone.pending(&chat), 0);
}

#[test]
fn a_new_chat_refuses_bad_attachments_before_creating_anything() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("refuse-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("refuse-space");
    let before_open = sorted_open(&phone);
    phone.taken();

    let bad_cases = vec![
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([attachment("image", "evil.png", b"<html>no</html>")]),
        ),
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([attachment("document", "wrong.pdf", &png_bytes(32))]),
        ),
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([attachment("document", "program.exe", &pdf_bytes(16))]),
        ),
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([attachment_base64("image", "a.png", "not base64!!")]),
        ),
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([attachment("video", "a.mp4", &png_bytes(32))]),
        ),
        (
            400,
            "the body is not what this action takes",
            serde_json::json!([{
                "kind": "image",
                "name": "a.png",
                "data": base64::encode(&png_bytes(32)),
                "extra": 1,
            }]),
        ),
        (
            409,
            "this message already has the most attachments it may carry",
            serde_json::Value::Array(
                (0..9)
                    .map(|at| attachment("image", &format!("shot-{at}.png"), &png_bytes(32)))
                    .collect(),
            ),
        ),
    ];
    for (status, reason, attachments) in bad_cases {
        let answer = phone.new_chat_attachments(&id, "hola", attachments);
        assert_eq!(status_of(&answer), status, "`{answer}`");
        assert_eq!(body_of(&answer), reason);
    }
    assert_eq!(phone.taken(), Vec::new(), "no child was asked for");
    assert_eq!(sorted_open(&phone), before_open, "no chat was created");
    assert_eq!(files_under(&phone.attachments_dir()), Vec::<String>::new());
}

#[test]
fn a_storage_refusal_on_a_new_chat_rolls_back_partial_files_and_creates_no_chat() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("full-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("full-space");
    let store = phone.attachments_dir();
    std::fs::create_dir_all(&store).expect("the scratch folder");
    for at in 0..31 {
        std::fs::write(store.join(format!("seed-{at}.txt")), b"x").expect("seed");
    }
    let before_open = sorted_open(&phone);
    phone.taken();

    // The first document fills the 32-file folder; the second is refused, and
    // the first file is rolled back so no partial upload remains.
    let answer = phone.new_chat_attachments(
        &id,
        "hola",
        serde_json::json!([
            attachment("document", "one.pdf", &pdf_bytes(16)),
            attachment("document", "two.pdf", &pdf_bytes(16)),
        ]),
    );

    assert_eq!(status_of(&answer), 507, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "this computer has no room for more uploaded documents right now"
    );
    assert_eq!(phone.taken(), Vec::new(), "no child was asked for");
    assert_eq!(sorted_open(&phone), before_open, "no chat was created");
    assert_eq!(
        files_under(&store).len(),
        31,
        "the part already written was removed"
    );
    assert!(
        files_under(&store)
            .iter()
            .all(|name| name.starts_with("seed-")),
        "no partial stored document remains"
    );
}

#[test]
fn a_new_chat_body_with_attachments_uses_its_own_bounded_limit() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        body_deadline: std::time::Duration::from_secs(30),
        ..Limits::default()
    });
    let folder = phone.dir.path().join("big-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("big-space");

    // Two valid attachments whose combined JSON body is over the 16 KiB small
    // bound and over the 16 MiB single-upload bound.
    let doc = pdf_bytes(10 * 1024 * 1024 - 9);
    let image = png_bytes(8 * 1024 * 1024 - 8);
    let answer = phone.new_chat_attachments(
        &id,
        "grande",
        serde_json::json!([
            attachment("document", "ten.pdf", &doc),
            attachment("image", "eight.png", &image),
        ]),
    );
    assert_eq!(
        status_of(&answer),
        200,
        "`{}`",
        &answer[..answer.len().min(200)]
    );
    let chat = json_of(&answer)["chat"]
        .as_str()
        .expect("a chat")
        .to_owned();
    assert_eq!(phone.pending(&chat), 2);
}

// --------------------------------------------------------------------- close

#[test]
fn closing_an_idle_chat_closes_it_and_leaves_the_desktop_foreground_alone() {
    let phone = Phone::start();
    let b = "C:/dev/gentle/b.jsonl";
    phone.open_desktop_chat(b);
    // Open A again so A is the desktop's foreground and B is the one closed.
    phone.open_desktop_chat(A);
    phone.taken();
    let chat = ChatId::of_session(b).as_str().to_owned();

    let answer = phone.close_chat(&chat, false);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        json_of(&answer),
        serde_json::json!({ "chat": chat, "state": "closed" })
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::CloseProcess {
            chat: ChatId::of_session(b)
        }],
        "the desktop close command is the one run"
    );
    assert!(
        !phone.open_ids().contains(&chat),
        "the chat left the open set"
    );
    assert_eq!(
        phone.foreground().as_deref(),
        Some(ChatId::of_session(A).as_str()),
        "closing another chat never moves the desktop's foreground"
    );
}

#[test]
fn closing_a_busy_chat_refuses_without_force_and_closes_with_it() {
    let phone = Phone::start();
    let b = "C:/dev/gentle/b.jsonl";
    phone.open_desktop_chat(b);
    phone.open_desktop_chat(A);
    phone.working(b);
    phone.taken();
    let chat = ChatId::of_session(b).as_str().to_owned();

    let refused = phone.close_chat(&chat, false);
    assert_eq!(status_of(&refused), 409, "`{refused}`");
    assert_eq!(
        body_of(&refused),
        "this chat cannot take a prompt right now"
    );
    assert_eq!(phone.taken(), Vec::new());
    assert!(phone.open_ids().contains(&chat), "the chat is still open");

    let forced = phone.close_chat(&chat, true);
    assert_eq!(status_of(&forced), 200, "`{forced}`");
    assert_eq!(
        json_of(&forced),
        serde_json::json!({ "chat": chat, "state": "closed" })
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::CloseProcess {
            chat: ChatId::of_session(b)
        }]
    );
    assert!(!phone.open_ids().contains(&chat));
    assert_eq!(
        phone.foreground().as_deref(),
        Some(ChatId::of_session(A).as_str())
    );
}

#[test]
fn closing_a_chat_with_a_pending_question_needs_force_too() {
    let phone = Phone::start();
    let b = "C:/dev/gentle/b.jsonl";
    phone.open_desktop_chat(b);
    phone.open_desktop_chat(A);
    phone.asking(b, "ask-close");
    phone.taken();
    let chat = ChatId::of_session(b).as_str().to_owned();

    let refused = phone.close_chat(&chat, false);
    assert_eq!(status_of(&refused), 409, "`{refused}`");
    assert_eq!(phone.taken(), Vec::new());
    assert!(phone.open_ids().contains(&chat));

    let forced = phone.close_chat(&chat, true);
    assert_eq!(status_of(&forced), 200, "`{forced}`");
    assert!(!phone.open_ids().contains(&chat));
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::CloseProcess {
            chat: ChatId::of_session(b)
        }]
    );
}

#[test]
fn closing_the_desktop_foreground_chat_uses_the_desktop_behaviour() {
    let phone = Phone::start();
    let b = "C:/dev/gentle/b.jsonl";
    phone.open_desktop_chat(b);
    phone.open_desktop_chat(A);
    phone.taken();
    let chat = ChatId::of_session(A).as_str().to_owned();

    let answer = phone.close_chat(&chat, false);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        phone.foreground(),
        None,
        "the desktop's own close of the foreground chat leaves no foreground, never moves it to another chat"
    );
    assert!(phone
        .open_ids()
        .contains(&ChatId::of_session(b).as_str().to_owned()));
}

#[test]
fn an_unknown_chat_is_the_bare_404_and_a_bad_close_body_is_a_400() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    phone.taken();

    let missing = phone.close_chat(
        ChatId::of_session("C:/dev/gentle/nope.jsonl").as_str(),
        false,
    );
    assert_eq!(status_of(&missing), 404, "`{missing}`");
    assert_eq!(body_of(&missing), "not found");

    let chat = ChatId::of_session(A).as_str().to_owned();
    for body in [
        String::new(),
        "no es json".to_owned(),
        r#"{"chat":"x","force":"yes"}"#.to_owned(),
        r#"{"chat":"x","extra":1}"#.to_owned(),
        r#"{"force":true}"#.to_owned(),
        format!(r#"{{"chat":"{chat}","chat":"{chat}"}}"#),
        format!(r#"{{"chat":"{chat}","force":true,"force":false}}"#),
    ] {
        let answer = phone.post("/api/close", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.taken(), Vec::new());
}

// --------------------------------------------------------- the closed allowlist

#[test]
fn the_new_routes_and_actions_sit_behind_the_same_admission_and_allowlist() {
    let phone = Phone::start();
    // The read is GET/HEAD only; the two actions are POST only.
    let get_new = ask(
        phone.port,
        &request("GET", &phone.path("/api/new"), &HEADERS),
    );
    assert_eq!(status_of(&get_new), 405, "`{get_new}`");
    let get_close = ask(
        phone.port,
        &request("GET", &phone.path("/api/close"), &HEADERS),
    );
    assert_eq!(status_of(&get_close), 405, "`{get_close}`");
    let post_workspaces = phone.post("/api/workspaces", "{}");
    assert_eq!(status_of(&post_workspaces), 405, "`{post_workspaces}`");

    // The secret prefix gates the workspaces read like every other route.
    let no_secret = ask(phone.port, &request("GET", "/api/workspaces", &HEADERS));
    assert_eq!(status_of(&no_secret), 404, "`{no_secret}`");
    assert_eq!(body_of(&no_secret), "not found");

    // An action outside the secret and a change without same-origin evidence
    // are refused before anything is read.
    let body = serde_json::json!({ "chat": ChatId::of_session(A).as_str() }).to_string();
    let no_origin = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                &phone.path("/api/close"),
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Content-Type", "application/json"),
                    ("Content-Length", &body.len().to_string()),
                ]
            )
        ),
    );
    assert_eq!(status_of(&no_origin), 403, "`{no_origin}`");
    let no_secret_change = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                "/api/close",
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "application/json"),
                    ("Content-Length", &body.len().to_string()),
                ]
            )
        ),
    );
    assert_eq!(status_of(&no_secret_change), 404, "`{no_secret_change}`");
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn one_new_or_close_costs_one_action_of_the_budget() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    let folder = phone.dir.path().join("budget-space");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("budget-space");

    let first = phone.new_chat(&id, "uno");
    assert_eq!(status_of(&first), 200, "`{first}`");
    let second = phone.new_chat(&id, "dos");
    assert_eq!(status_of(&second), 429, "`{second}`");
    assert_eq!(body_of(&second), "too many actions at once");
}

#[test]
fn the_rekey_alias_map_is_bounded_and_evicts_the_oldest() {
    let phone = Phone::start();
    const CAP: usize = 64;
    let mut pairs = Vec::new();
    for index in 0..=CAP {
        let fresh_text = phone
            .holder
            .fold_input(Input::Intent(Intent::OpenNewChat))
            .foreground_chat
            .expect("a new chat is in front");
        let fresh = ChatId::of_text(&fresh_text).expect("a fresh chat id");
        let stored = ChatId::of_session(&format!("C:/dev/gentle/alias-{index}.jsonl"));
        phone.holder.fold_input(Input::ChatRekeyed {
            from: fresh,
            to: stored.clone(),
        });
        pairs.push((fresh_text, stored));
    }

    let (newest_old, newest_target) = pairs.last().expect("the newest pair");
    let snapshot = phone
        .holder
        .phone_snapshot(&Topic::Chat(newest_old.clone()))
        .expect("the newest alias resolves");
    let json: serde_json::Value = serde_json::from_str(&snapshot).expect("a snapshot");
    assert_eq!(json["chat"]["id"].as_str(), Some(newest_target.as_str()));

    let (within_old, within_target) = &pairs[1];
    let snapshot = phone
        .holder
        .phone_snapshot(&Topic::Chat(within_old.clone()))
        .expect("an alias inside the cap resolves");
    let json: serde_json::Value = serde_json::from_str(&snapshot).expect("a snapshot");
    assert_eq!(json["chat"]["id"].as_str(), Some(within_target.as_str()));

    let (oldest_old, oldest_target) = &pairs[0];
    assert!(
        phone
            .holder
            .phone_snapshot(&Topic::Chat(oldest_target.as_str().to_owned()))
            .is_some(),
        "the oldest target chat is still open"
    );
    assert!(
        phone
            .holder
            .phone_snapshot(&Topic::Chat(oldest_old.clone()))
            .is_none(),
        "the oldest alias was evicted at the cap"
    );
}

// --------------------------------------- creating a workspace (pwa-parity S5)

#[test]
fn a_workspace_created_from_the_phone_is_made_added_and_answered_by_its_id() {
    let phone = Phone::start();
    let base = phone.dir.path().join("t5-parent");
    std::fs::create_dir_all(&base).expect("the parent folder");
    phone.workspace(&base);
    let parent_id = phone.workspace_id("t5-parent");
    let foreground_before = phone.holder.push_view().foreground_chat;

    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "Nueva Space" }).to_string(),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body: serde_json::Value = serde_json::from_str(body_of(&answer)).expect("JSON");
    assert_eq!(body["ok"].as_bool(), Some(true));
    let created_id = body["id"].as_str().expect("the new id").to_owned();
    assert_eq!(created_id.len(), 32, "a workspace id is 32 lowercase hex");
    assert_eq!(body["label"].as_str(), Some("Nueva Space"));
    let made = base.join("Nueva Space");
    assert!(made.is_dir(), "the folder is created on the computer");
    assert!(
        phone
            .holder
            .config_value()
            .workspace(&made.to_string_lossy())
            .is_some(),
        "the new folder is a workspace of the app"
    );
    assert!(
        !body_of(&answer).contains(&base.to_string_lossy().to_string()),
        "the answer carries no path: `{}`",
        body_of(&answer)
    );
    let listed = phone.workspaces();
    assert!(
        listed["workspaces"]
            .as_array()
            .expect("a workspaces array")
            .iter()
            .any(|space| space["id"].as_str() == Some(created_id.as_str())
                && space["label"].as_str() == Some("Nueva Space")),
        "the workspaces read lists it with the id the answer carried"
    );
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "no chat is allocated on the computer"
    );
    assert_eq!(
        phone.holder.push_view().foreground_chat,
        foreground_before,
        "and the window keeps the chat it was on"
    );

    let started = phone.new_chat(&created_id, "hola");
    assert_eq!(status_of(&started), 200, "a chat starts in it: `{started}`");
}

#[test]
fn creating_a_workspace_refuses_what_the_desktop_refuses() {
    // A burst of refusals: the rate bound has its own test.
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let base = phone.dir.path().join("t5-refusals");
    std::fs::create_dir_all(&base).expect("the parent folder");
    phone.workspace(&base);
    let parent_id = phone.workspace_id("t5-refusals");

    // A non-empty folder of that name is a conflict, and nothing is overwritten.
    let full = base.join("Llena");
    std::fs::create_dir_all(&full).expect("the folder");
    std::fs::write(full.join("nota.txt"), "quedate").expect("the file");
    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "Llena" }).to_string(),
    );
    assert_eq!(status_of(&answer), 409, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "a folder with that name already exists and is not empty"
    );
    assert_eq!(
        std::fs::read_to_string(full.join("nota.txt")).expect("the file"),
        "quedate"
    );

    // A file of that name is a conflict too.
    std::fs::write(base.join("archivo"), "x").expect("the file");
    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "archivo" }).to_string(),
    );
    assert_eq!(status_of(&answer), 409, "`{answer}`");

    // An EMPTY folder of that name is taken as the workspace (the desktop rule).
    std::fs::create_dir_all(base.join("Vacia")).expect("the folder");
    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "Vacia" }).to_string(),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");

    // A name this computer does not take: separator, trailing space, reserved.
    for name in ["a/b", "nombre ", "CON"] {
        let answer = phone.post(
            "/api/workspace/create",
            &serde_json::json!({ "workspace": parent_id, "name": name }).to_string(),
        );
        assert_eq!(status_of(&answer), 400, "`{name}`: `{answer}`");
        assert_eq!(
            body_of(&answer),
            "that name cannot be a folder on this computer",
            "`{name}`"
        );
    }
    // A blank name is a body this action does not take.
    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "   " }).to_string(),
    );
    assert_eq!(status_of(&answer), 400, "`{answer}`");
    assert_eq!(body_of(&answer), "the body is not what this action takes");

    // A parent the app does not know, or a malformed one, is the bare 404 and
    // nothing is created.
    for parent in ["0".repeat(32), "abc".to_owned()] {
        let answer = phone.post(
            "/api/workspace/create",
            &serde_json::json!({ "workspace": parent, "name": "Otra" }).to_string(),
        );
        assert_eq!(status_of(&answer), 404, "`{parent}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(!base.join("Otra").exists());

    // POST only, and a body with an extra field is not taken.
    let read = phone.get("/api/workspace/create");
    assert_eq!(status_of(&read), 405, "`{read}`");
    let extra = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "workspace": parent_id, "name": "Ok", "extra": 1 }).to_string(),
    );
    assert_eq!(status_of(&extra), 400, "`{extra}`");
}

#[test]
fn a_workspace_created_without_a_parent_lands_in_the_home_folder() {
    // The home folder is the server's own: the phone names no parent and the
    // answer still carries only the new workspace's opaque id and label.
    let home = tempfile::tempdir().expect("a temp home");
    let saved_home = std::env::var_os("HOME");
    let saved_profile = std::env::var_os("USERPROFILE");
    std::env::set_var("HOME", home.path());
    std::env::set_var("USERPROFILE", home.path());
    let phone = Phone::start();
    let answer = phone.post(
        "/api/workspace/create",
        &serde_json::json!({ "name": "Home Space" }).to_string(),
    );

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert!(
        home.path().join("Home Space").is_dir(),
        "the folder is created inside the home folder"
    );
    assert!(
        !body_of(&answer).contains(&home.path().to_string_lossy().to_string()),
        "the answer carries no path: `{}`",
        body_of(&answer)
    );
    let body: serde_json::Value = serde_json::from_str(body_of(&answer)).expect("JSON");
    assert_eq!(body["label"].as_str(), Some("Home Space"));

    match saved_home {
        Some(value) => std::env::set_var("HOME", value),
        None => std::env::remove_var("HOME"),
    }
    match saved_profile {
        Some(value) => std::env::set_var("USERPROFILE", value),
        None => std::env::remove_var("USERPROFILE"),
    }
}

#[test]
fn t5_workspace_create_probe_boundary_names_and_budget() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let root = phone.dir.path().join("probe-root");
    let base = root.join("parent");
    std::fs::create_dir_all(&base).expect("parent");
    phone.workspace(&base);
    let id = phone.workspace_id("parent");
    let head = ask(
        phone.port,
        &request("HEAD", &phone.path("/api/workspace/create"), &HEADERS),
    );
    assert_eq!(status_of(&head), 405);
    for tail in [
        "/api/workspace",
        "/api/workspace/",
        "/api/workspace/create/",
        "/api/workspace/createx",
        "/api/workspace/create%2F",
    ] {
        let answer = phone.get(tail);
        assert_eq!(status_of(&answer), 404, "{tail}");
        assert_eq!(body_of(&answer), "not found");
    }
    let root_before = files_under(&root);
    let base_before = files_under(&base);
    for name in ["..", "a/b", "C:\\x", "CON", "nul.txt", "x.", "x "] {
        let answer = phone.post(
            "/api/workspace/create",
            &serde_json::json!({"workspace": id, "name": name}).to_string(),
        );
        assert_eq!(status_of(&answer), 400, "{name}: {answer}");
    }
    assert_eq!(files_under(&root), root_before);
    assert_eq!(files_under(&base), base_before);
    for body in [
        format!(r#"{{"workspace":"{id}","name":"Otra","extra":1}}"#),
        r#"{"workspace":1,"name":"Otra"}"#.to_owned(),
        format!(r#"{{"workspace":"{id}","workspace":"{id}","name":"Otra"}}"#),
        format!(r#"{{"workspace":"{id}","name":"   "}}"#),
        format!(
            r#"{{"workspace":"{id}","name":"{}"}}"#,
            "á".repeat(MAX_TEXT_CHARS + 1)
        ),
        format!(r#"{{"workspace":"{id}","name":"a\u0007b"}}"#),
    ] {
        let answer = phone.post("/api/workspace/create", &body);
        assert_eq!(status_of(&answer), 400, "{body}");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    for bad in [
        "0".repeat(32),
        "abc".to_owned(),
        id.to_uppercase(),
        base.to_string_lossy().into_owned(),
    ] {
        let answer = phone.post(
            "/api/workspace/create",
            &serde_json::json!({"workspace": bad, "name": "Otra"}).to_string(),
        );
        assert_eq!(status_of(&answer), 404, "{bad}");
        assert_eq!(body_of(&answer), "not found");
    }
    assert!(!base.join("Otra").exists());
    let body = r#"{"name":"Adm"}"#;
    let no_site = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                &phone.path("/api/workspace/create"),
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Content-Type", "application/json"),
                    ("Content-Length", "14"),
                ]
            )
        ),
    );
    assert_eq!(status_of(&no_site), 403);
    let bad_ct = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                &phone.path("/api/workspace/create"),
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "text/plain"),
                    ("Content-Length", "14"),
                ]
            )
        ),
    );
    assert_eq!(status_of(&bad_ct), 415);
    let no_secret = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                "/api/workspace/create",
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "application/json"),
                    ("Content-Length", "14"),
                ]
            )
        ),
    );
    assert_eq!(status_of(&no_secret), 404);

    let budget = Phone::with(Limits {
        action_burst: 1,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    let bbase = budget.dir.path().join("bparent");
    std::fs::create_dir_all(&bbase).expect("bparent");
    budget.workspace(&bbase);
    let bid = budget.workspace_id("bparent");
    let one = budget.post(
        "/api/workspace/create",
        &serde_json::json!({"workspace": bid, "name": "Uno"}).to_string(),
    );
    assert_eq!(status_of(&one), 200, "`{one}`");
    let two = budget.post(
        "/api/workspace/create",
        &serde_json::json!({"workspace": bid, "name": "Dos"}).to_string(),
    );
    assert_eq!(status_of(&two), 429, "`{two}`");
    assert!(!bbase.join("Dos").exists());
}

#[test]
fn a_new_chat_first_message_carries_the_chosen_model_and_effort() {
    let phone = Phone::start();
    let folder = phone.dir.path().join("beta");
    std::fs::create_dir_all(&folder).expect("the workspace folder");
    phone.workspace(&folder);
    let id = phone.workspace_id("beta");

    let body = serde_json::json!({
        "workspace": id,
        "text": "hola",
        "model": { "provider": "prov", "model_id": "m2" },
        "effort": "high",
    })
    .to_string();
    let answer = phone.post("/api/new", &body);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let chat = json_of(&answer)["chat"]
        .as_str()
        .expect("the chat id")
        .to_owned();
    let chat_id = ChatId::of_text(&chat).expect("the chat id round-trips");
    let _ = phone.taken();

    phone.holder.fold_input(Input::ChatOpened {
        chat: chat_id.clone(),
    });
    assert_eq!(
        phone.taken(),
        vec![
            ChatCommand::Send {
                chat: chat_id.clone(),
                rpc: RpcCommand::SetModel {
                    provider: "prov".to_owned(),
                    model_id: "m2".to_owned(),
                },
            },
            ChatCommand::Send {
                chat: chat_id.clone(),
                rpc: RpcCommand::SetThinkingLevel {
                    level: "high".to_owned(),
                },
            },
            ChatCommand::Send {
                chat: chat_id.clone(),
                rpc: RpcCommand::Prompt {
                    message: "hola".to_owned(),
                },
            },
        ],
        "the model and effort go out before the first message"
    );

    for bad in [
        serde_json::json!({ "workspace": id, "text": "hola", "model": { "provider": " ", "model_id": "m" } }),
        serde_json::json!({ "workspace": id, "text": "hola", "effort": " " }),
        serde_json::json!({ "workspace": id, "text": "hola", "model": { "provider": "a\tb", "model_id": "m" } }),
        serde_json::json!({ "workspace": id, "text": "hola", "model": { "provider": "p", "model_id": "a\nb" } }),
        serde_json::json!({ "workspace": id, "text": "hola", "effort": "a\rb" }),
    ] {
        let refused = phone.post("/api/new", &bad.to_string());
        assert_eq!(status_of(&refused), 400, "`{bad}`: `{refused}`");
        assert_eq!(body_of(&refused), "the body is not what this action takes");
    }
}
