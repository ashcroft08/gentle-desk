//! Independent verifier probes for `POST /api/continue` (phone-sessions T2,
//! S4, S5): the cases the delivery suite does not pin. Every probe runs over a
//! real loopback socket against an app that really folds, with a recorder where
//! the child's runner would be.
//!
//! P3/P4/P7/P9/P10 pin the command a continue asks for as the BACKGROUND one
//! (`OpenProcessBackground`): the host's own foreground mark is what its reap
//! rules protect, so the command the phone emits is the one that leaves it alone.
//! The host's mark itself is pinned where it lives, in the backend's and the
//! runtime's own test binaries (T2's verifier findings F1 and F2).

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use gentle_app::{ChatCommand, ChatId, Input, Intent, SessionItem};
use gentle_core::chat::limits::MAX_LIVE;
use gentle_core::rpc::RpcEvent;
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{ChatActivityMark, ChatActivityView, UiIntent};
use gentle_desk_lib::effects::{self, ChatExecutor};
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, ID_HEX_LEN,
};
use gentle_runtime::chat_runtime::Outcome;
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
            dir,
        };
        phone.open_desktop_chat(A);
        phone
    }

    fn store(&self) -> PathBuf {
        self.dir.path().join("sessions")
    }

    fn write(&self, name: &str) -> PathBuf {
        let folder = self.store().join("p");
        std::fs::create_dir_all(&folder).expect("the project folder");
        let path = folder.join(name);
        std::fs::write(&path, "").expect("the session file");
        path
    }

    fn session(&self, path: &Path, index: u64) -> SessionItem {
        SessionItem {
            path: path.to_string_lossy().into_owned(),
            title: format!("Sesión guardada {index}"),
            cwd: "/home/me/gentle-desk".to_owned(),
            modified_ms: 1_000 + index,
            message_count: 3,
        }
    }

    fn listed(&self, sessions: Vec<SessionItem>) {
        self.holder.fold_input(Input::SessionsLoaded(sessions));
    }

    fn working(&self, path: &str) {
        self.holder.fold_input(Input::ChatEvent {
            chat: ChatId::of_session(path),
            event: RpcEvent::AgentStart,
        });
    }

    /// One chat's child died unexpectedly (the death path of
    /// `Input::ChatClosed { expected: false }`, which is what marks it ended).
    fn died(&self, path: &str) {
        self.holder.fold_input(Input::ChatClosed {
            chat: ChatId::of_session(path),
            expected: false,
        });
    }

    fn open_desktop_chat(&self, path: &str) {
        self.holder
            .dispatch(gentle_desk_lib::contract::UiIntent::OpenChat {
                chat_id: path.to_owned(),
            });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }

    fn close_desktop_chat(&self, path: &str) {
        self.holder
            .fold_input(Input::Intent(Intent::CloseChat(ChatId::of_session(path))));
    }

    /// One chat ALLOCATED but its child never asked for (welcome-screen T4, R2):
    /// the desktop's own `OpenNewChat` before the composer's first keystroke.
    fn allocate_chat(&self) {
        self.holder.fold_input(Input::Intent(Intent::OpenNewChat));
    }

    /// One list the phone read, from which every opaque id in this test comes.
    fn opaque_ids(&self) -> Vec<(String, String)> {
        let answer = ask(
            self.port,
            &request("GET", &self.path("/api/saved"), &HEADERS),
        );
        assert_eq!(status_of(&answer), 200, "`{answer}`");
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

    fn continue_id(&self, id: &str) -> String {
        let body = serde_json::json!({ "id": id }).to_string();
        self.post("/api/continue", &body)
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
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &pairs)),
        )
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

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    fn open_ids(&self) -> Vec<String> {
        let json = self
            .holder
            .phone_snapshot(&gentle_desk_lib::phone::Topic::Inbox)
            .expect("the inbox is always a topic");
        let inbox: serde_json::Value = serde_json::from_str(&json).expect("a snapshot");
        inbox["chats"]
            .as_array()
            .expect("the inbox carries chats")
            .iter()
            .map(|row| row["id"].as_str().expect("an id").to_owned())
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

fn chat_of(path: &Path) -> ChatId {
    ChatId::of_session(&path.to_string_lossy())
}

// ---------------------------------------------------------------- the ids

/// PROBE P1 (S3): an id of the RIGHT length in UPPERCASE hex is not a name this
/// run issues (`id_shaped` is lowercase only) - the same bare 404, nothing touched.
#[test]
fn an_uppercase_hex_id_is_the_same_bare_404() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let known = phone.opaque_id(&saved, 1);
    phone.taken();

    let upper = known.to_ascii_uppercase();
    assert_eq!(upper.len(), ID_HEX_LEN);
    let answer = phone.continue_id(&upper);

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(phone.taken(), Vec::new(), "nothing was started");
    assert_eq!(
        phone.foreground(),
        Some(ChatId::of_session(A).as_str().to_owned())
    );
}

/// PROBE P2 (S4's id answer, S3's no-new-exposure): the ids are NOT
/// interchangeable. A CHAT id (`session:<path>`, the id the inbox ships) is not a
/// name `continue` accepts, and the one chat id the answer carries is exactly the
/// id the inbox already ships - no second name for the same chat is issued.
#[test]
fn a_chat_id_is_not_a_continue_id_and_the_answer_carries_the_inbox_id() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);

    let wrong_shape = phone.continue_id(chat.as_str());
    assert_eq!(status_of(&wrong_shape), 404, "`{wrong_shape}`");
    assert_eq!(phone.taken(), Vec::new(), "the chat id started nothing");

    let answer = phone.continue_id(&id);
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        json_of(&answer)["chat"].as_str(),
        Some(chat.as_str()),
        "the chat id of the answer is the one the inbox ships"
    );
    assert!(
        phone.open_ids().contains(&chat.as_str().to_owned()),
        "the inbox lists that chat under exactly that id"
    );
    // And the opaque name is gone from the wire: the answer never echoes it.
    assert!(!body_of(&answer).contains(&id));
}

/// PROBE P3 (S4's reopen rule, process safety): a session the app holds whose
/// child DIED answers `opened` again - exactly one fresh child asked for, the
/// desktop's own restart rule - and the desktop's foreground never moves.
#[test]
fn a_continue_on_a_session_whose_child_died_reopens_it_with_one_child() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);

    // The desktop opens it (its own open commands run on the window's path,
    // which the harness does not arm) and then its child dies.
    phone.open_desktop_chat(&saved.to_string_lossy());
    phone.taken();
    phone.died(&saved.to_string_lossy());

    // The desktop itself is on that chat (its open moved it); the continue must
    // leave the foreground exactly where the desktop put it.
    let before = phone.foreground();
    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        json_of(&answer),
        serde_json::json!({ "chat": chat.as_str(), "state": "opened" }),
        "a dead child is not `already_open`: the app's own rule reopens it"
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat: chat.clone() }],
        "exactly ONE fresh child was asked for"
    );
    assert_eq!(phone.foreground(), before, "the reopen moved no foreground");
}

/// PROBE P4 (the list-to-continue race): a session that was listed, then opened
/// AND closed on the computer before the continue arrives, answers `opened` -
/// the app's own reopen rule - never a 404 and never an orphan ask.
#[test]
fn a_session_opened_and_closed_between_list_and_continue_reopens() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);
    phone.open_desktop_chat(&saved.to_string_lossy());
    phone.taken();
    phone.close_desktop_chat(&saved.to_string_lossy());
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        json_of(&answer)["state"].as_str(),
        Some("opened"),
        "a closed session is a stored session again: the open is a fresh one"
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat }],
        "one child, through the app's own intent path"
    );
}

/// PROBE P5 (S5): a session the desktop opened and a LATER list pruned the name
/// of - the id no longer exists in the app's issued set, so the same bare 404
/// answers, and nothing is started for a name the app no longer issued.
#[test]
fn a_name_a_later_list_pruned_is_the_bare_404() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    phone.open_desktop_chat(&saved.to_string_lossy());
    phone.taken();
    // The list the phone reads again after the open: the row is gone, and with it
    // every name the list no longer carries (`Saved::keep`).
    phone.opaque_ids();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 404, "`{answer}`");
    assert_eq!(body_of(&answer), "not found");
    assert_eq!(phone.taken(), Vec::new(), "nothing was started");
}

// --------------------------------------------------------------- the caps

/// PROBE P6 (S5, the loop-the-cap probe): continues over MANY DISTINCT ids at a
/// full, protected cap are every one refused, and a looping client can spend the
/// whole budget without one more child being asked for.
#[test]
fn looping_continues_over_many_ids_at_a_full_cap_start_nothing_and_exhaust_the_budget() {
    let phone = Phone::with(Limits {
        action_burst: 12,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    // One list carries all of them: a second list would prune every name the
    // previous one held, and the ids die with it.
    let mut listed = Vec::new();
    for index in 0..10 {
        let saved = phone.write(&format!("cap{index}.jsonl"));
        listed.push(phone.session(&saved, index as u64 + 1));
    }
    phone.listed(listed);
    let ids: Vec<String> = phone
        .opaque_ids()
        .into_iter()
        .map(|(_title, id)| id)
        .collect();
    assert_eq!(ids.len(), 10, "every saved row carries its own id");
    // The cap: `A` plus MAX_LIVE - 1 more, every one of them running a turn, so
    // none of them may be stopped to make room.
    phone.working(A);
    for index in 0..MAX_LIVE - 1 {
        let path = format!("C:/dev/gentle/live{index}.jsonl");
        phone.open_desktop_chat(&path);
        phone.working(&path);
    }
    phone.taken();
    let before = phone.open_ids().len();

    let mut refused = 0;
    for id in &ids {
        let answer = phone.continue_id(id);
        assert_eq!(status_of(&answer), 409, "`{id}`: `{answer}`");
        assert_eq!(
            body_of(&answer),
            "your computer has no room for another chat right now"
        );
        refused += 1;
    }
    assert_eq!(refused, ids.len(), "every looping continue is refused");
    assert_eq!(phone.taken(), Vec::new(), "and not one child was asked for");
    assert_eq!(
        phone.open_ids().len(),
        before,
        "the open set did not grow by one entry"
    );
}

/// PROBE P7 (S5, the replica's honesty): chats ALLOCATED but never started
/// (the desktop's welcome-screen open, whose child is asked for only on the
/// composer's first keystroke) hold NO child, so the cap's pre-check must not
/// count them: a continue still answers `opened`.
#[test]
fn a_chat_allocated_but_never_started_takes_no_room_in_the_cap() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);
    // Three chats the desktop allocated and never started a child for.
    for _ in 0..3 {
        phone.allocate_chat();
    }

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(json_of(&answer)["state"].as_str(), Some("opened"));
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat }],
        "the never-started allocations consumed none of the cap"
    );
}

/// PROBE P8 (the budget): a continue is one spend like any other action - a
/// loop of distinct continues exhausts the burst and the rest answer 429.
#[test]
fn a_loop_of_distinct_continues_exhausts_the_action_budget() {
    let phone = Phone::with(Limits {
        action_burst: 3,
        action_refill: std::time::Duration::from_secs(3600),
        ..Limits::default()
    });
    let mut listed = Vec::new();
    for index in 0..5 {
        let saved = phone.write(&format!("burst{index}.jsonl"));
        listed.push(phone.session(&saved, index as u64 + 1));
    }
    phone.listed(listed);
    let ids: Vec<String> = phone
        .opaque_ids()
        .into_iter()
        .map(|(_title, id)| id)
        .collect();
    assert_eq!(ids.len(), 5);
    for id in ids.iter().take(3) {
        assert_eq!(status_of(&phone.continue_id(id)), 200, "`{id}`");
    }
    assert_eq!(phone.taken().len(), 3);
    for id in ids.iter().skip(3) {
        let answer = phone.continue_id(id);
        assert_eq!(status_of(&answer), 429, "`{id}`: `{answer}`");
        assert_eq!(body_of(&answer), "too many actions at once");
    }
    assert_eq!(phone.taken().len(), 0, "the refused ones started nothing");
}

// --------------------------------------------------------------- the races

/// PROBE P9 (S4's idempotence under a wider race): FOUR racing continues of one
/// session answer exactly one `opened`, and the app is asked for exactly one
/// child. The fold is the critical section, so the plan's stale reads can never
/// produce a second `OpenProcessBackground`.
#[test]
fn four_racing_continues_of_one_session_ask_for_exactly_one_child() {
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

    let start = std::sync::Barrier::new(4);
    let answers: Vec<String> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..4 {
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
        assert_eq!(status_of(answer), 200, "`{answer}`");
        assert_eq!(json_of(answer)["chat"].as_str(), Some(chat.as_str()));
        match json_of(answer)["state"].as_str() {
            Some("opened") => opened += 1,
            Some("already_open") => {}
            other => panic!("`{answer}` carries no state: {other:?}"),
        }
    }
    assert_eq!(opened, 1, "exactly one of the four opened it");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat }],
        "exactly one child behind four racing taps"
    );
}

// ------------------------------------------------------- the failed open

/// A host that cannot start the child an open asks for, in the words a real
/// spawn failure carries. It answers every command the same way, because the
/// one command this probe hands it is an open.
struct Failing {
    chat: ChatId,
}

impl ChatExecutor for Failing {
    fn execute(&self, _command: ChatCommand) -> Outcome {
        Outcome::OpenFailed {
            chat: self.chat.clone(),
            message: "cannot spawn".to_owned(),
        }
    }
}

/// PROBE P10 (F2): an open whose child cannot be started is a DEATH and not a
/// failed command. The chat is ended, so a send to it refuses instead of being
/// appended behind a child that never existed, and the phone's next tap reopens
/// it instead of answering `already_open` for ever.
#[test]
fn a_failed_open_marks_the_chat_ended_so_the_next_tap_reopens_and_a_send_refuses() {
    let phone = Phone::start();
    let saved = phone.write("saved.jsonl");
    phone.listed(vec![phone.session(&saved, 1)]);
    let id = phone.opaque_id(&saved, 1);
    let chat = chat_of(&saved);

    // The phone's tap asks for the child; the shell runs that ask through a host
    // that cannot start one.
    let opened = phone.continue_id(&id);
    assert_eq!(status_of(&opened), 200, "`{opened}`");
    let asked = phone.taken();
    assert_eq!(
        asked,
        vec![ChatCommand::OpenProcessBackground { chat: chat.clone() }],
        "the tap asked for exactly one child"
    );

    let ran = effects::run_one(asked[0].clone(), &Failing { chat: chat.clone() });
    let after = phone.holder.fold_inputs(ran.inputs);

    assert_eq!(
        after.activity,
        vec![ChatActivityView {
            chat_id: chat.as_str().to_owned(),
            activity: ChatActivityMark::Ended,
        }],
        "a start that never happened ends the chat, exactly as a dead child does"
    );

    // A send to a chat whose child never came up is refused, and it writes
    // nothing: the prompt is not appended behind a child that is not there.
    let body = serde_json::json!({ "chat": chat.as_str(), "text": "hola" }).to_string();
    let sent = phone.post("/api/send", &body);
    assert_eq!(status_of(&sent), 409, "`{sent}`");
    assert_eq!(
        phone.taken(),
        Vec::new(),
        "no prompt was handed to any child"
    );

    // And the next tap is a fresh open, not `already_open`: the session is
    // stored again, and the app's own reopen rule asks for one child.
    let again = phone.continue_id(&id);
    assert_eq!(status_of(&again), 200, "`{again}`");
    assert_eq!(
        json_of(&again)["state"].as_str(),
        Some("opened"),
        "a chat whose start failed is not `already_open`"
    );
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground { chat }],
        "exactly one fresh child for the second tap"
    );
}

// ------------------------------------------------------- the foreground

/// PROBE P11 (F1's essence at the one level this harness can observe): the two
/// opens are two commands. The desktop's own `OpenChat` still asks for the
/// FOREGROUND one, so the chat it names is the one the host protects, and a
/// phone continue asks for the BACKGROUND one, so the chat the desktop is on
/// keeps that protection and the window's foreground never moves (L3).
///
/// The host's own mark - `foreground()` in `chat_host::host::open`, which its
/// reap rules read - is not reachable from here: this harness records commands
/// and never builds a host. It is pinned where it lives, in the backend and
/// runtime test binaries, by `a_background_open_...` and
/// `opening_over_the_live_cap_reaps_the_phone_opened_chat_and_never_the_desktops`.
#[test]
fn a_phone_continue_asks_for_a_background_open_and_the_desktops_own_open_stays_foreground() {
    let phone = Phone::start();
    let desktop = phone.write("desktop.jsonl");
    let continued = phone.write("continued.jsonl");
    phone.listed(vec![
        phone.session(&desktop, 1),
        phone.session(&continued, 2),
    ]);
    let id = phone.opaque_id(&continued, 2);
    let desktop_chat = chat_of(&desktop);
    let continued_chat = chat_of(&continued);

    // The window's own open: the foreground command, unchanged from 0.9.4.
    let (_, commands) = phone.holder.dispatch_commands(UiIntent::OpenChat {
        chat_id: desktop.to_string_lossy().into_owned(),
    });
    assert_eq!(
        commands,
        vec![ChatCommand::OpenProcess {
            chat: desktop_chat.clone()
        }],
        "the desktop's own open still takes the foreground"
    );
    phone.taken();

    let answer = phone.continue_id(&id);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(
        phone.taken(),
        vec![ChatCommand::OpenProcessBackground {
            chat: continued_chat
        }],
        "the phone's open is the one that leaves the host's foreground alone"
    );
    assert_eq!(
        phone.foreground(),
        Some(desktop_chat.as_str().to_owned()),
        "the window is still on the chat the desktop opened"
    );
}
