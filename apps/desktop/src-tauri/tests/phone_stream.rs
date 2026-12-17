//! The phone's streams over real loopback sockets (phone-access S4, T2): the
//! three GET routes, the snapshot a stream starts with, the change it pushes
//! next, its keep-alive, its 404, and the stop that closes it.
//!
//! The tailnet is a fake, the prefix lives in a scratch folder outside the
//! worktree, and the port is one the operating system just said was free - the
//! same harness the S2/S3 socket tests use, so nothing here touches a real
//! `tailscale`, the shipped [`PORT`] or the user's own secret.
//!
//! [`PORT`]: gentle_desk_lib::phone::PORT

mod phone_seam;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input, Intent};
use gentle_core::rpc::RpcEvent;
use gentle_desk_lib::bridge::{arm_phone_live, AppStateHolder};
use gentle_desk_lib::contract::{PhoneChatDetailView, PhoneInboxView, PhoneMarkView};
use gentle_desk_lib::phone::{Access, Config, Limits, Server, Tailnet, Topic};
use phone_seam::{request, start_on_free_port, store, FakeTailnet, DNS, OWNER};

const SESSION: &str = "/sessions/stream.jsonl";

/// One started server over a holder with one open chat, and what a test needs to
/// address it.
struct Running {
    server: Server,
    port: u16,
    prefix: String,
    holder: Arc<AppStateHolder>,
    chat: ChatId,
    _dir: tempfile::TempDir,
}

impl Running {
    fn started(limits: Limits) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix = store(dir.path());
        let current = prefix.current();
        let holder = Arc::new(AppStateHolder::default());
        let chat = ChatId::of_session(SESSION);
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        arm_phone_live(&holder);
        let (server, port) = start_on_free_port(|port| {
            let access = Arc::new(Access::with_live(
                Arc::clone(holder.phone().live_hub()),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                Arc::clone(&prefix),
                limits,
            ));
            Server::start(Config { port, limits }, access)
        });
        Self {
            server,
            port,
            prefix: current,
            holder,
            chat,
            _dir: dir,
        }
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    /// One event of that chat's child, folded the way the pump folds it: this is
    /// a real state change, so it raises the phone's own signal.
    fn happened(&self, event: RpcEvent) {
        self.holder.fold_input(Input::ChatEvent {
            chat: self.chat.clone(),
            event,
        });
    }
}

/// One open event stream: the head it answered, and whatever has arrived but not
/// been handed out yet.
struct Sse {
    socket: TcpStream,
    buffer: Vec<u8>,
    head: String,
}

impl Sse {
    /// Send one admitted GET and read its head. `None` when the server answered
    /// nothing a head could be read from.
    fn open(port: u16, path: &str) -> Option<Self> {
        let mut socket =
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("the server listens");
        socket
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("a timeout");
        let written = request(
            "GET",
            path,
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        );
        socket
            .write_all(written.as_bytes())
            .expect("the request is writable");
        let mut buffer = Vec::new();
        let head = loop {
            if let Some(head) = take_through(&mut buffer, b"\r\n\r\n") {
                break String::from_utf8(head).expect("a head is UTF-8");
            }
            if !fill(&mut socket, &mut buffer) {
                return None;
            }
        };
        Some(Self {
            socket,
            buffer,
            head,
        })
    }

    fn status(&self) -> u16 {
        self.head
            .split("\r\n")
            .next()
            .and_then(|line| line.split(' ').nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap_or_else(|| panic!("`{}` starts with no status line", self.head))
    }

    /// The next block of the stream: everything up to and including its own empty
    /// line. `None` at EOF.
    fn block(&mut self) -> Option<String> {
        loop {
            if let Some(block) = take_through(&mut self.buffer, b"\n\n") {
                return Some(String::from_utf8(block).expect("a stream block is UTF-8"));
            }
            if !fill(&mut self.socket, &mut self.buffer) {
                return None;
            }
        }
    }

    /// Blocks until one of them satisfies `wanted`, answering it.
    ///
    /// A stream is whole snapshots, so a change can be preceded by a snapshot a
    /// subscriber had never seen (the app signalled before the phone connected,
    /// and the hub published once it was watching). Skipping those is not
    /// tolerance: it is the rule the client itself follows.
    fn block_until(&mut self, what: &str, mut wanted: impl FnMut(&str) -> bool) -> String {
        loop {
            let block = self
                .block()
                .unwrap_or_else(|| panic!("the stream closed while waiting for {what}"));
            if wanted(&block) {
                return block;
            }
        }
    }

    /// Whether the connection ends inside `budget`: what a closed stream does.
    fn ends_within(&mut self, budget: Duration) -> bool {
        let until = Instant::now() + budget;
        let mut chunk = [0u8; 1024];
        while Instant::now() < until {
            match self.socket.read(&mut chunk) {
                Ok(0) => return true,
                Ok(_read) => {}
                Err(_) => return true,
            }
        }
        false
    }
}

/// The bytes of `buffer` up to and including `marker`, removed from it.
fn take_through(buffer: &mut Vec<u8>, marker: &[u8]) -> Option<Vec<u8>> {
    let at = buffer
        .windows(marker.len())
        .position(|window| window == marker)?;
    let end = at + marker.len();
    let taken = buffer[..end].to_vec();
    buffer.drain(..end);
    Some(taken)
}

/// One read into `buffer`: `false` at EOF (or a timeout, which no assertion here
/// should ever depend on distinguishing).
fn fill(socket: &mut TcpStream, buffer: &mut Vec<u8>) -> bool {
    let mut chunk = [0u8; 1024];
    match socket.read(&mut chunk) {
        Ok(0) => false,
        Ok(read) => {
            buffer.extend_from_slice(&chunk[..read]);
            true
        }
        Err(_) => false,
    }
}

/// The JSON a `data:` block carries.
fn payload(block: &str) -> &str {
    block
        .strip_prefix("data: ")
        .unwrap_or_else(|| panic!("a snapshot block starts with `data: `: {block}"))
        .trim_end()
}

/// What one stream head says, whichever route it answers.
fn must_be_a_stream(head: &str) {
    assert!(
        head.contains("Content-Type: text/event-stream\r\n"),
        "a stream states its own media type: {head}"
    );
    assert!(
        head.contains("Cache-Control: no-store\r\n"),
        "and nothing on the path may cache a snapshot: {head}"
    );
    assert!(
        !head.contains("Content-Length"),
        "a stream has no length to state: {head}"
    );
    assert!(
        !head.to_ascii_lowercase().contains("access-control-"),
        "no CORS header ever leaves this server: {head}"
    );
    // A stream's head is the same head shape as any other answer's (S3): nothing
    // on this server is meant to be framed, and nothing of it is a referrer.
    assert!(
        head.contains("Referrer-Policy: no-referrer\r\n"),
        "a stream states no referrer: {head}"
    );
    assert!(
        head.contains("X-Frame-Options: DENY\r\n"),
        "a stream may not be framed: {head}"
    );
    assert!(
        head.contains("Content-Security-Policy: ") && head.contains("frame-ancestors 'none'"),
        "a stream's policy refuses every frame: {head}"
    );
}

/// The limits these tests run with: the shipped ones, with the two windows the
/// stream's timing lives in shrunk so a test does not wait fifteen seconds.
fn limits() -> Limits {
    Limits {
        coalesce: Duration::from_millis(20),
        keep_alive: Duration::from_millis(80),
        ..Limits::default()
    }
}

#[test]
fn the_inbox_stream_starts_with_a_snapshot_and_pushes_each_change() {
    let running = Running::started(limits());
    let mut stream =
        Sse::open(running.port, &running.path("/api/inbox")).expect("the stream opens");

    assert_eq!(stream.status(), 200);
    must_be_a_stream(&stream.head);

    let first = stream.block().expect("the snapshot on connect");
    let inbox: PhoneInboxView =
        serde_json::from_str(payload(&first)).expect("the contract's shape");
    assert_eq!(inbox.total, 1, "the chat the app has open is listed");
    let row = inbox.chats.first().expect("one row per open chat");
    assert_eq!(row.id, running.chat.as_str());
    assert_eq!(row.mark, PhoneMarkView::Idle);

    // A real change of state: the app folds an event and the stream pushes the
    // state it left.
    running.happened(RpcEvent::AgentStart);
    let second = stream.block_until("the working mark", |block| {
        block.starts_with("data: ") && block.contains("\"mark\":\"Working\"")
    });
    let inbox: PhoneInboxView =
        serde_json::from_str(payload(&second)).expect("the contract's shape");
    assert_eq!(
        inbox.chats[0].mark,
        PhoneMarkView::Working,
        "the phone is told the chat started working"
    );

    running.server.stop();
}

#[test]
fn a_chat_stream_carries_that_chats_whole_state_whether_it_is_on_screen_or_not() {
    let running = Running::started(limits());
    // The desktop moves to another chat: the stream is not about "the chat on
    // screen", it is about the id it asked for.
    running
        .holder
        .fold_input(Input::Intent(Intent::OpenChat(ChatId::of_session(
            "/sessions/other.jsonl",
        ))));

    let mut stream = Sse::open(
        running.port,
        &running.path(&format!("/api/chat?id={}", encoded(running.chat.as_str()))),
    )
    .expect("the stream opens");
    let block = stream.block().expect("the snapshot on connect");
    let chat: PhoneChatDetailView =
        serde_json::from_str(payload(&block)).expect("the contract's shape");
    assert_eq!(chat.chat.id, running.chat.as_str());
    assert!(
        !chat.chat.foreground,
        "the chat the phone asked for is served even though the desktop is elsewhere"
    );

    running.server.stop();
}

#[test]
fn an_agents_stream_carries_that_agents_thread_and_an_unknown_one_is_a_404() {
    let running = Running::started(limits());
    let agents = serde_json::json!({
        "schema": "gentle-agents.activity/v1",
        "summary": {"running": 1, "queued": 0, "waiting": 0, "finished": 0},
        "tasks": [{
            "summary": {
                "id": "h1", "agent": "gentle-ai-worker", "label": "one", "prompt": "p",
                "status": "running", "createdAt": 1_765_000_000_000i64,
                "startedAt": 1_765_000_000_000i64, "endedAt": null,
                "lastStep": "bash · cargo test -p gentle-core",
                "lastActivityAt": 1_765_000_030_000i64, "turns": 4, "toolCalls": 12
            },
            "thread": {"version": 1, "dropped": 0, "items": [{"kind": "text", "text": "hi"}]}
        }]
    });
    let raw = serde_json::json!({
        "type": "extension_ui_request", "id": "w", "method": "setWidget",
        "widgetKey": "gentle-agents", "widgetLines": [agents.to_string()],
    });
    running.happened(RpcEvent::UiRequest(
        gentle_core::rpc::UiRequest::FireAndForget {
            id: "w".to_owned(),
            method: "setWidget".to_owned(),
            raw,
        },
    ));

    let mut stream = Sse::open(
        running.port,
        &running.path(&format!(
            "/api/agent?chat={}&agent=h1",
            encoded(running.chat.as_str())
        )),
    )
    .expect("the stream opens");
    assert_eq!(stream.status(), 200);
    let block = stream.block().expect("the snapshot on connect");
    let thread: gentle_desk_lib::contract::PhoneAgentThreadView =
        serde_json::from_str(payload(&block)).expect("the contract's shape");
    assert_eq!(thread.chat_id, running.chat.as_str());
    assert_eq!(thread.thread.id, "h1");
    assert!(!thread.thread.items.is_empty());

    // An agent that is not in that chat's list is no topic at all.
    let unknown = Sse::open(
        running.port,
        &running.path(&format!(
            "/api/agent?chat={}&agent=nope",
            encoded(running.chat.as_str())
        )),
    )
    .expect("the server answers");
    assert_eq!(unknown.status(), 404, "an unknown agent is a 404");

    running.server.stop();
}

#[test]
fn an_unknown_chat_is_a_404_and_so_is_a_path_outside_the_prefix() {
    let running = Running::started(limits());

    let unknown = Sse::open(
        running.port,
        &running.path("/api/chat?id=session%3A%2Fsessions%2Fnever.jsonl"),
    )
    .expect("the server answers");
    assert_eq!(unknown.status(), 404);
    assert!(
        !unknown.head.contains("text/event-stream"),
        "a 404 is one whole answer, not the head of a stream: {}",
        unknown.head
    );

    let outside = Sse::open(running.port, "/api/inbox").expect("the server answers");
    assert_eq!(
        outside.status(),
        404,
        "a path without the secret is the same 404 an unknown route is"
    );

    running.server.stop();
}

#[test]
fn a_quiet_stream_writes_its_keep_alive() {
    let running = Running::started(limits());
    let mut stream =
        Sse::open(running.port, &running.path("/api/inbox")).expect("the stream opens");
    let _snapshot = stream.block().expect("the snapshot on connect");

    let block = stream.block_until("a keep-alive", |block| block.starts_with(':'));
    assert_eq!(
        block, ": keep-alive\n\n",
        "a stream with nothing to say says it is alive"
    );

    running.server.stop();
}

#[test]
fn stopping_the_server_closes_every_stream() {
    let running = Running::started(limits());
    let mut first = Sse::open(running.port, &running.path("/api/inbox")).expect("the first opens");
    let mut second = Sse::open(
        running.port,
        &running.path(&format!("/api/chat?id={}", encoded(running.chat.as_str()))),
    )
    .expect("the second opens");
    let _ = first.block().expect("the first snapshot");
    let _ = second.block().expect("the second snapshot");

    running.server.stop();

    assert!(
        first.ends_within(Duration::from_secs(2)),
        "the inbox stream is closed by the switch"
    );
    assert!(
        second.ends_within(Duration::from_secs(2)),
        "and so is the chat's"
    );
}

#[test]
fn a_live_stream_holds_a_connection_slot_and_the_cap_still_bites() {
    // Two slots: the two streams below take both, and a third request is the
    // busy refusal S3 already answers for every other connection.
    let running = Running::started(Limits {
        max_connections: 2,
        ..limits()
    });
    let mut first = Sse::open(running.port, &running.path("/api/inbox")).expect("the first opens");
    let _ = first.block().expect("the first snapshot");
    let mut second = Sse::open(
        running.port,
        &running.path(&format!("/api/chat?id={}", encoded(running.chat.as_str()))),
    )
    .expect("the second opens");
    let _ = second.block().expect("the second snapshot");

    let third = Sse::open(running.port, &running.path("/api/inbox")).expect("the server answers");
    assert_eq!(
        third.status(),
        503,
        "a live stream keeps its slot for its lifetime, so the cap covers streams too"
    );

    running.server.stop();
}

#[test]
fn the_head_budget_does_not_bound_a_live_stream() {
    // A head deadline far shorter than the stream's life: the budget is the
    // HEAD's, and a live stream is not re-armed against it (S4).
    let running = Running::started(Limits {
        head_deadline: Duration::from_millis(50),
        keep_alive: Duration::from_millis(60),
        ..limits()
    });
    let mut stream =
        Sse::open(running.port, &running.path("/api/inbox")).expect("the stream opens");
    let _ = stream.block().expect("the snapshot on connect");

    // Several keep-alives later the connection is still the same one and still
    // open: nothing closed it for outliving the head's budget.
    for _ in 0..3 {
        let block = stream.block_until("a keep-alive", |block| block.starts_with(':'));
        assert_eq!(block, ": keep-alive\n\n");
    }

    running.server.stop();
}

#[test]
fn a_stream_opened_for_a_new_chat_follows_its_rekey_and_names_the_stored_id() {
    let running = Running::started(limits());
    let fresh_text = running
        .holder
        .fold_input(Input::Intent(Intent::OpenNewChat))
        .foreground_chat
        .expect("a new chat is in front");
    let fresh = ChatId::of_text(&fresh_text).expect("a fresh chat id");
    let stored = ChatId::of_session("/sessions/rekeyed.jsonl");

    let mut stream = Sse::open(
        running.port,
        &running.path(&format!("/api/chat?id={}", encoded(&fresh_text))),
    )
    .expect("the stream opens");
    assert_eq!(stream.status(), 200);
    let first = stream.block().expect("the snapshot on connect");
    let detail: PhoneChatDetailView =
        serde_json::from_str(payload(&first)).expect("the contract's shape");
    assert_eq!(detail.chat.id, fresh_text);

    running.holder.fold_input(Input::ChatRekeyed {
        from: fresh.clone(),
        to: stored.clone(),
    });
    let rekeyed = stream.block_until("the rekeyed snapshot", |block| {
        block.starts_with("data: ") && block.contains(stored.as_str())
    });
    let detail: PhoneChatDetailView =
        serde_json::from_str(payload(&rekeyed)).expect("the contract's shape");
    assert_eq!(
        detail.chat.id,
        stored.as_str(),
        "the snapshot names the chat's CURRENT id"
    );

    running.holder.fold_input(Input::ChatOpened {
        chat: stored.clone(),
    });
    running.holder.fold_input(Input::ChatEvent {
        chat: stored.clone(),
        event: RpcEvent::AgentStart,
    });
    let working = stream.block_until("a snapshot delivered after the rekey", |block| {
        block.starts_with("data: ") && block.contains("\"working\":true")
    });
    let detail: PhoneChatDetailView =
        serde_json::from_str(payload(&working)).expect("the contract's shape");
    assert_eq!(detail.chat.id, stored.as_str());
    assert!(detail.working);
    assert!(
        !stream.ends_within(Duration::from_millis(120)),
        "the stream stays open across the rekey"
    );

    let old_snapshot = running
        .holder
        .phone_snapshot(&Topic::Chat(fresh_text.clone()))
        .expect("the old id resolves to the rekeyed chat");
    let detail: PhoneChatDetailView =
        serde_json::from_str(&old_snapshot).expect("the contract's shape");
    assert_eq!(detail.chat.id, stored.as_str());

    running.server.stop();
}

/// One id as the PWA writes it into a query: `encodeURIComponent`'s escaping for
/// the characters a session path carries.
fn encoded(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for byte in id.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(char::from(byte)),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The `setWidget` frame pi pushes for one desk panel snapshot carrying a todo.
fn panel_widget(todo: serde_json::Value) -> RpcEvent {
    let payload = serde_json::json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
        "requestId": "desk-panel-get_snapshot-1", "ok": true,
        "data": { "todo": todo },
    });
    let request = serde_json::json!({
        "type": "extension_ui_request", "id": "ui-1", "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()],
    });
    match gentle_core::rpc::decode_line(&request.to_string()) {
        gentle_core::rpc::Decoded::Event(event) => event,
        gentle_core::rpc::Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    }
}

#[test]
fn a_chat_stream_pushes_the_todos_folded_snapshot_live() {
    let running = Running::started(limits());
    let mut stream = Sse::open(
        running.port,
        &running.path(&format!("/api/chat?id={}", encoded(running.chat.as_str()))),
    )
    .expect("the stream opens");
    let first = stream.block().expect("the snapshot on connect");
    let initial: PhoneChatDetailView =
        serde_json::from_str(payload(&first)).expect("the contract's shape");
    assert!(initial.todo.is_none(), "no todo has been folded yet");

    let todo = serde_json::json!({
        "items": [
            {"id": 1, "title": "Read it", "state": "done", "note": null},
            {"id": 2, "title": "Wire it", "state": "in_progress", "note": "the channel"}
        ],
        "progress": {"done": 1, "total": 2, "open": 1},
        "current": "Wire it",
        "truncated": false
    });
    running.happened(panel_widget(todo));
    let pushed = stream.block_until("the todo snapshot", |block| {
        block.starts_with("data: ") && block.contains("\"todo\":{")
    });
    let detail: PhoneChatDetailView =
        serde_json::from_str(payload(&pushed)).expect("the contract's shape");
    let todo = detail.todo.expect("the pushed snapshot carries the todo");
    assert_eq!(todo.done, 1);
    assert_eq!(todo.total, 2);
    assert_eq!(todo.open, 1);
    assert_eq!(todo.current.as_deref(), Some("Wire it"));

    let done = serde_json::json!({
        "items": [
            {"id": 1, "title": "Read it", "state": "done", "note": null},
            {"id": 2, "title": "Wire it", "state": "done", "note": null}
        ],
        "progress": {"done": 2, "total": 2, "open": 0},
        "current": null,
        "truncated": false
    });
    running.happened(panel_widget(done));
    let pushed = stream.block_until("the updated todo snapshot", |block| {
        block.starts_with("data: ") && block.contains("\"done\":2")
    });
    let detail: PhoneChatDetailView =
        serde_json::from_str(payload(&pushed)).expect("the contract's shape");
    let todo = detail
        .todo
        .expect("the pushed snapshot still carries the todo");
    assert_eq!(todo.done, 2);
    assert_eq!(todo.current, None);

    running.server.stop();
}
