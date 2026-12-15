//! Renaming a chat must move EVERY slice of the chat or nothing (the rule
//! `fc3ed0b` pinned for a rekey): the name is one line appended to the session
//! file and the id, the thread, the working mark and the progress stay exactly
//! where they were.
//!
//! The report these tests answer: «Me encontre con un bug cuando renombro un
//! chat todo su contenido se borra» - the desktop, a chat named by hand, its
//! thread empty while its child was still working. So the rename runs HERE the
//! way the row's inline editor runs it (`chat_rename::rename`, the module the
//! `rename_session` command calls, with the real disk seam and the holder's own
//! activity rule), against a real session file in the system temp directory, and
//! the thread is read back from the slice the web side would have received.

use std::path::PathBuf;

use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_backend::session_rename::DiskFiles;
use gentle_core::rpc::{decode_line, Decoded, RpcEvent};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::chat_rename;
use gentle_desk_lib::contract::{ChatItemView, MessageRole, ViewState};
use gentle_desk_lib::workspace_remove::CloseFirst;

/// A scratch directory of the system temp directory, never inside the worktree.
struct Scratch(tempfile::TempDir);

impl Scratch {
    fn new() -> Self {
        Self(tempfile::tempdir().expect("a temp dir outside the worktree"))
    }

    /// The session file of a chat that already holds one exchange, at the path a
    /// pi home would give it: `<scratch>/sessions/--dev-repo--/<name>.jsonl`.
    fn session(&self, name: &str) -> PathBuf {
        let dir = self.0.path().join("sessions").join("--dev-repo--");
        std::fs::create_dir_all(&dir).expect("the project folder is creatable");
        let path = dir.join(name);
        std::fs::write(&path, file()).expect("the session file is writable");
        path
    }
}

/// One `message` line of a session file, the shape the child writes.
fn line(role: &str, text: &str) -> String {
    format!(
        r#"{{"type":"message","id":"m","timestamp":"2026-01-01T00:01:00.000Z","message":{{"role":"{role}","content":[{{"type":"text","text":"{text}"}}]}}}}"#
    )
}

/// The file of one exchange, header included: what a stored chat holds.
fn file() -> String {
    format!(
        "{}\n{}\n{}\n",
        r#"{"type":"session","version":3,"id":"s1","timestamp":"2026-01-01T00:00:00.000Z","cwd":"C:\\dev\\repo"}"#,
        line("user", "a pregunta"),
        line("assistant", "a resposta")
    )
}

/// One row of the session list, as the pass reports the file above.
fn session_item(path: &str) -> SessionItem {
    SessionItem {
        path: path.to_owned(),
        title: "an older name".to_owned(),
        cwd: r"C:\dev\repo".to_owned(),
        modified_ms: 0,
        message_count: 2,
    }
}

/// The chat's history, as its child answers `get_messages`: the one truth of a
/// thread the reducer holds.
fn history(rows: &[(&str, &str)]) -> RpcEvent {
    let messages: Vec<String> = rows
        .iter()
        .map(|(role, text)| {
            format!(r#"{{"role":"{role}","content":[{{"type":"text","text":"{text}"}}]}}"#)
        })
        .collect();
    let text = format!(
        r#"{{"type":"response","command":"get_messages","success":true,"data":{{"messages":[{}]}}}}"#,
        messages.join(",")
    );
    match decode_line(&text) {
        Decoded::Event(event) => event,
        _ => panic!("a `get_messages` answer is an event"),
    }
}

/// One event of that chat's child, as the pump folds it.
fn folded(holder: &AppStateHolder, chat: &ChatId, event: RpcEvent) -> ViewState {
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event,
    })
}

/// The holder with the chat of `path` OPENED the way a click on its row opens
/// it, and its child's history folded: the thread the user is reading.
fn opened(holder: &AppStateHolder, path: &str) -> ChatId {
    let chat = ChatId::of_session(path);
    holder.fold_input(Input::SessionsLoaded(vec![session_item(path)]));
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    folded(
        holder,
        &chat,
        history(&[("user", "a pregunta"), ("assistant", "a resposta")]),
    );
    chat
}

/// The drawn rows as (role, text): what the thread would have drawn.
fn rows(view: &ViewState) -> Vec<(MessageRole, String)> {
    view.items
        .iter()
        .filter_map(|item| match item {
            ChatItemView::Message(message) => Some((message.role, message.text.clone())),
            _ => None,
        })
        .collect()
}

fn answered() -> Vec<(MessageRole, String)> {
    vec![
        (MessageRole::User, "a pregunta".to_owned()),
        (MessageRole::Assistant, "a resposta".to_owned()),
    ]
}

/// The closes a rename asks for, recorded: these files are healthy ones, so a
/// close here would be the bug (only a rename that HEALS a detached file stops
/// that chat's child).
#[derive(Default)]
struct Closes {
    closed: std::sync::Mutex<Vec<String>>,
}

impl Closes {
    fn closed(&self) -> Vec<String> {
        self.closed
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl CloseFirst for Closes {
    fn close(&self, session: &str) {
        self.closed
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .push(session.to_owned());
    }
}

/// The rename the row's inline editor sends, through the module the command
/// calls, with the real disk seam, the holder's own activity rule and a recorded
/// close.
fn rename(holder: &AppStateHolder, path: &str, name: &str) -> chat_rename::Renamed {
    let close = Closes::default();
    let renamed = chat_rename::rename(holder, &DiskFiles, holder, &close, path, name);
    assert_eq!(
        close.closed(),
        Vec::<String>::new(),
        "a healthy session file is renamed without stopping its child"
    );
    renamed
}

#[test]
fn renaming_a_chat_that_has_a_thread_keeps_every_row_of_it() {
    let scratch = Scratch::new();
    let path = scratch.session("2026_s1.jsonl");
    let path = path.to_string_lossy().into_owned();
    let holder = AppStateHolder::default();
    let chat = opened(&holder, &path);
    assert_eq!(rows(&holder.view()), answered(), "the thread to start from");

    let renamed = rename(&holder, &path, "Ejemplo 1");
    assert!(renamed.written, "the append ran");

    assert_eq!(
        rows(&renamed.view),
        answered(),
        "the rename erased the thread of the chat it renamed"
    );
    assert_eq!(
        renamed.view.foreground_chat.as_deref(),
        Some(chat.as_str()),
        "a rename moves no id: the same chat is still the one on screen"
    );
}

#[test]
fn the_name_arrives_with_the_next_push_and_the_thread_is_still_there() {
    let scratch = Scratch::new();
    let path = scratch.session("2026_s2.jsonl");
    let path = path.to_string_lossy().into_owned();
    let holder = AppStateHolder::default();
    let chat = opened(&holder, &path);
    assert_eq!(
        holder.view().foreground_title.as_deref(),
        Some("an older name"),
        "the list's own title before the rename"
    );

    let renamed = rename(&holder, &path, "Ejemplo 1");
    assert!(renamed.written, "the append ran");

    // The pass the command asks for reads the file back and answers the list
    // with the name it now holds: the very next push, with no path change.
    holder.fold_input(Input::SessionsLoaded(vec![SessionItem {
        title: "Ejemplo 1".to_owned(),
        ..session_item(&path)
    }]));
    let view = holder.view();
    assert_eq!(view.foreground_title.as_deref(), Some("Ejemplo 1"));
    assert_eq!(
        view.foreground_chat.as_deref(),
        Some(chat.as_str()),
        "the title moved and the chat did not"
    );
    assert_eq!(rows(&view), answered(), "the list's pass erased the thread");
}

#[test]
fn a_working_chat_is_refused_and_keeps_its_thread_and_its_progress() {
    let scratch = Scratch::new();
    let path = scratch.session("2026_s3.jsonl");
    let path = path.to_string_lossy().into_owned();
    let holder = AppStateHolder::default();
    let chat = opened(&holder, &path);
    // The turn the screenshot shows: the child started one and has been working.
    let working = folded(&holder, &chat, RpcEvent::AgentStart);
    assert_eq!(
        working.activity.first().map(|mark| mark.activity),
        Some(gentle_desk_lib::contract::ChatActivityMark::Working),
        "the chat is mid-turn"
    );

    let renamed = rename(&holder, &path, "Ejemplo 1");
    assert!(!renamed.written, "a working chat is never renamed");
    assert_eq!(
        rows(&renamed.view),
        answered(),
        "the refusal took the thread with it"
    );
    assert_eq!(
        renamed.view.activity.first().map(|mark| mark.activity),
        Some(gentle_desk_lib::contract::ChatActivityMark::Working),
        "and the working mark, which is the progress row's own"
    );
}
