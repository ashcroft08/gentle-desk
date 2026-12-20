//! Images attached to a chat: the paths the drop names are read and validated
//! HERE, held per chat, and merged into that chat's send when the executor runs
//! it. Nothing of an image ever travels the other way: the web side sends paths
//! and the shell answers with a preview URL and a name.
//!
//! Windowless: the store, the merge and the preview scheme are plain items, so
//! every refusal is asserted on the value the bridge pushes. The one test that
//! needs a live child drives the REAL executor against the stand-in
//! (`tools/fake-gentle-shell/fake.mjs` via `GENTLE_SHELL_BIN`), so what is
//! asserted is the prompt the child actually received.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::i18n::Language;
use gentle_core::rpc::{encode_command, ImageContent, RpcCommand, RpcEvent};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::commands::{Bridge as AppBridge, Emit};
use gentle_desk_lib::contract::{ChatActivityMark, MessageRole, UiIntent, ViewState};
use gentle_desk_lib::effects::ChatExecutor;
use gentle_desk_lib::images::{self, Images};
use gentle_runtime::chat_runtime::Outcome;

/// A chat id the store is asked about: the bridge keys attachments by the text
/// `ViewState::foreground_chat` carries.
const CHAT: &str = "/sessions/a.jsonl";

/// The bytes of a "png" for these tests: the store never decodes an image, it
/// reads it and validates its extension, so the content is whatever the test
/// writes.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\none";

fn chat_id() -> ChatId {
    ChatId::of_session(CHAT)
}

/// A temp directory of the system tempdir, removed when the test ends.
struct Scratch(tempfile::TempDir);

impl Scratch {
    fn new() -> Self {
        Self(tempfile::tempdir().expect("a temp dir outside the worktree"))
    }

    /// A file of `name` holding `bytes`, as the drop would name it.
    fn file(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.0.path().join(name);
        std::fs::write(&path, bytes).expect("the file is writable");
        text(&path)
    }

    /// A file of `name` that CLAIMS `size` bytes without writing them.
    fn sparse(&self, name: &str, size: u64) -> String {
        let path = self.0.path().join(name);
        let file = std::fs::File::create(&path).expect("the file is creatable");
        file.set_len(size).expect("the file takes its length");
        text(&path)
    }
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// The store and the merge.

#[test]
fn a_dropped_png_is_read_once_and_held_for_its_chat() {
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let images = Images::default();

    images.attach(Language::En, CHAT, &[path]);

    let held = images.pending(CHAT);
    assert_eq!(held.len(), 1, "the drop attaches one image");
    assert_eq!(held[0].name, "shot.png", "the name is the file's own");
    assert!(
        held[0].preview_url.ends_with(&held[0].id),
        "the preview URL names the image: {}",
        held[0].preview_url
    );
    assert!(
        !held[0].preview_url.contains("shot.png"),
        "the URL carries no filesystem path: {}",
        held[0].preview_url
    );

    let taken = images.take(CHAT);
    assert_eq!(taken.len(), 1, "the send takes what waited");
    assert_eq!(
        taken[0].data,
        gentle_core::rpc::base64::encode(PNG),
        "the file is read here, once, and base64 encoded for pi's field"
    );
    assert_eq!(taken[0].mime.essence(), "image/png");
    assert!(images.pending(CHAT).is_empty(), "a taken image is gone");
}

#[test]
fn a_file_that_is_not_an_image_is_refused_with_a_plain_reason_and_nothing_attaches() {
    let scratch = Scratch::new();
    let notes = scratch.file("notes.txt", b"not an image");
    let images = Images::default();

    images.attach(Language::En, CHAT, &[notes]);

    assert!(images.pending(CHAT).is_empty(), "nothing is attached");
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.is_ascii(), "got {notice:?}");
    assert!(notice.contains("notes.txt"), "names the file: {notice:?}");
    assert!(
        notice.contains("was not attached"),
        "says nothing happened: {notice:?}"
    );
    assert!(
        notice.contains("png"),
        "says what would have worked: {notice:?}"
    );
}

#[test]
fn a_file_that_is_no_longer_there_is_refused() {
    let scratch = Scratch::new();
    let gone = text(&scratch.0.path().join("gone.png"));
    let images = Images::default();

    images.attach(Language::En, CHAT, &[gone]);

    assert!(images.pending(CHAT).is_empty());
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.is_ascii(), "got {notice:?}");
    assert!(notice.contains("gone.png"), "names the file: {notice:?}");
}

#[test]
fn a_folder_is_refused_even_when_it_is_named_like_an_image() {
    let scratch = Scratch::new();
    let folder = scratch.0.path().join("shot.png");
    std::fs::create_dir(&folder).unwrap();
    let images = Images::default();

    images.attach(Language::En, CHAT, &[text(&folder)]);

    assert!(images.pending(CHAT).is_empty());
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.is_ascii(), "got {notice:?}");
    assert!(notice.contains("folder"), "got {notice:?}");
}

#[test]
fn a_message_holds_at_most_eight_images() {
    let scratch = Scratch::new();
    let paths: Vec<String> = (0..10)
        .map(|at| scratch.file(&format!("shot-{at}.png"), PNG))
        .collect();
    let images = Images::default();

    images.attach(Language::En, CHAT, &paths);

    assert_eq!(
        images.pending(CHAT).len(),
        images::MAX_IMAGES,
        "the cap is the eight a message takes"
    );
    let notice = images.notice().expect("the ninth is refused with a reason");
    assert!(notice.is_ascii(), "got {notice:?}");
    assert!(notice.contains("8 images"), "got {notice:?}");
    assert!(
        notice.contains("shot-8.png"),
        "names the first file the cap refused: {notice:?}"
    );
}

#[test]
fn a_message_holds_at_most_the_64_mb_of_the_cap() {
    let scratch = Scratch::new();
    let big = scratch.sparse("big.png", images::MAX_TOTAL / 2 + 1);
    let second = scratch.sparse("second.png", images::MAX_TOTAL / 2 + 1);
    let images = Images::default();

    images.attach(Language::En, CHAT, &[big, second]);

    assert_eq!(
        images.pending(CHAT).len(),
        1,
        "the file that would pass the cap is refused"
    );
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.is_ascii(), "got {notice:?}");
    assert!(notice.contains("second.png"), "got {notice:?}");
    assert!(notice.contains("64 MB"), "got {notice:?}");
}

#[test]
fn a_file_larger_than_the_whole_cap_is_refused_without_being_read() {
    let scratch = Scratch::new();
    let huge = scratch.sparse("huge.png", images::MAX_TOTAL + 1);
    let images = Images::default();

    images.attach(Language::En, CHAT, &[huge]);

    assert!(images.pending(CHAT).is_empty());
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.contains("64 MB"), "got {notice:?}");
}

#[test]
fn removing_an_image_takes_it_away_and_its_send_no_longer_carries_it() {
    let scratch = Scratch::new();
    let one = scratch.file("one.png", PNG);
    let two = scratch.file("two.png", PNG);
    let images = Images::default();
    images.attach(Language::En, CHAT, &[one, two]);
    let first = images.pending(CHAT)[0].id.clone();

    let removed = images.remove(&first);

    assert!(removed, "the composer's remove names an image it holds");
    let left = images.pending(CHAT);
    assert_eq!(left.len(), 1, "one image is left");
    assert_eq!(left[0].name, "two.png");
    assert!(!images.remove(&first), "a removed id is gone");
}

// The move a New session chat makes (composer-dock L12).

#[test]
fn a_rekey_moves_the_images_the_chat_holds_and_the_thumbnails_it_sent() {
    // The child answers `get_state` a few seconds after the first send, so the
    // images of that window are still this chat's: the attachment the composer
    // holds and the thumbnails the thread already draws travel with it, and the
    // id the chat left keeps nothing.
    let scratch = Scratch::new();
    let sent_path = scratch.file("one.png", PNG);
    let held_path = scratch.file("two.png", PNG);
    let images = Images::default();
    let new_chat = "new-1";

    images.attach(Language::En, new_chat, &[sent_path]);
    let sent = images.take(new_chat);
    images.bind(new_chat, "msg-1", &sent);
    // Attached between the send and the child's reply.
    images.attach(Language::En, new_chat, &[held_path]);

    images.rekey(new_chat, CHAT);

    let held = images.pending(CHAT);
    assert_eq!(
        held.len(),
        1,
        "the attachment made mid-move is still its own"
    );
    assert_eq!(held[0].name, "two.png");
    assert!(
        images.pending(new_chat).is_empty(),
        "the id the chat left keeps nothing"
    );
    let thumbnails = images.sent(CHAT);
    assert_eq!(
        thumbnails.get("msg-1").map(Vec::len),
        Some(1),
        "the sent message keeps its thumbnails"
    );
    assert!(
        images.sent(new_chat).is_empty(),
        "the id the chat left keeps no thumbnail"
    );
}

// What the send carries (S3, S5).

#[test]
fn the_send_carries_the_path_as_text_and_the_image_in_pis_field() {
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let images = Images::default();
    images.attach(Language::En, CHAT, std::slice::from_ref(&path));
    let attachments = images.take(CHAT);

    let sent = images::with_attachments(
        ChatCommand::Send {
            chat: chat_id(),
            rpc: RpcCommand::prompt("look at this"),
        },
        attachments,
    );

    let ChatCommand::Send { rpc, .. } = sent else {
        panic!("a send stays a send");
    };
    assert_eq!(
        rpc,
        RpcCommand::prompt_with_images(
            format!("look at this\n\nAttached image: {path}"),
            vec![ImageContent {
                mime_type: "image/png".to_owned(),
                data: gentle_core::rpc::base64::encode(PNG),
            }],
        ),
        "the transcript reads the same and pi's own field carries the image"
    );
    // The exact line the child is written, so the shape is pinned to pi's.
    let line = encode_command(&rpc);
    assert!(
        line.contains("\"mimeType\":\"image/png\""),
        "pi's own image shape: {line}"
    );
    assert!(
        line.contains(&path.replace('\\', "\\\\")),
        "the path is text"
    );
}

#[test]
fn a_send_with_no_images_is_the_prompt_it_always_was() {
    // PRESERVE: a chat that attached nothing sends the line it always sent, so
    // every existing prompt stays byte identical.
    let command = ChatCommand::Send {
        chat: chat_id(),
        rpc: RpcCommand::Prompt {
            message: "hola".to_owned(),
        },
    };

    let sent = images::with_attachments(command.clone(), Vec::new());

    assert_eq!(sent, command);
    let ChatCommand::Send { rpc, .. } = &sent else {
        panic!("a send stays a send");
    };
    assert_eq!(
        encode_command(rpc),
        "{\"message\":\"hola\",\"type\":\"prompt\"}\n"
    );
}

#[test]
fn a_send_for_another_chat_carries_no_images() {
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let images = Images::default();
    images.attach(Language::En, CHAT, &[path]);

    let other = images.take("/sessions/b.jsonl");

    assert!(other.is_empty(), "another chat's send takes nothing");
    assert_eq!(
        images.pending(CHAT).len(),
        1,
        "the chat they were attached to still holds them"
    );
}

// The preview the web draws (S2), served by the shell and never sent up.

#[test]
fn the_preview_scheme_serves_the_dropped_files_and_nothing_else() {
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let images = Images::default();
    images.attach(Language::En, CHAT, &[path]);
    let id = images.pending(CHAT)[0].id.clone();

    let served = images.read(&id).expect("the dropped file is served");

    assert_eq!(served.0, "image/png", "with the type the browser needs");
    assert_eq!(served.1, PNG, "the bytes are the file's");
    assert!(
        images.read("img-9999").is_none(),
        "an id this run never attached is not served"
    );
    assert!(
        images.read("../config.json").is_none(),
        "a path is never a key: only ids the user's own drops created"
    );
}

#[test]
fn a_preview_url_is_the_scheme_of_this_platform() {
    let url = images::preview_url("img-1");

    if cfg!(windows) {
        assert_eq!(
            url, "http://gentle-image.localhost/img-1",
            "the form Tauri serves a custom scheme under on Windows"
        );
    } else {
        assert_eq!(url, "gentle-image://localhost/img-1");
    }
}

// The send through the executor, against the stand-in child.

/// The stand-in child, relative to the repository root.
const FAKE: &str = "tools/fake-gentle-shell/fake.mjs";

const WAIT: Duration = Duration::from_secs(15);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the workspace root is three levels above apps/desktop/src-tauri")
        .to_path_buf()
}

/// The environment is process-global and the tests must not see each other's
/// child, so only one of them runs at a time.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// One test's isolated world: its own home, its own log, its own app config and
/// cache and pi folder, never the user's.
struct Harness {
    _serial: MutexGuard<'static, ()>,
    root: PathBuf,
    log: PathBuf,
}

impl Harness {
    fn new() -> Option<Self> {
        if !node_on_path() {
            eprintln!("skipping: node is not on PATH, so the fake gentle-shell cannot run");
            return None;
        }
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let root = std::env::temp_dir().join(format!(
            "gentle-desk-chat-images-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(root.join("home")).unwrap();
        std::fs::create_dir_all(root.join("appdata")).unwrap();
        std::fs::create_dir_all(root.join("localappdata")).unwrap();
        let log = root.join("fake.log");
        std::env::set_var("GENTLE_SHELL_BIN", repo_root().join(FAKE));
        std::env::set_var("GENTLE_SHELL_HOME", root.join("home"));
        // The REAL bridge reads its config from `APPDATA`, its session cache
        // from `LOCALAPPDATA` and asks whether pi is there under
        // `PI_CODING_AGENT_DIR`: all three are scratch paths, so nothing of the
        // user's own is read.
        std::env::set_var("APPDATA", root.join("appdata"));
        std::env::set_var("LOCALAPPDATA", root.join("localappdata"));
        std::env::set_var("PI_CODING_AGENT_DIR", root.join("pi"));
        std::env::set_var("FAKE_SHELL_LOG", &log);
        Some(Self {
            _serial: serial,
            root,
            log,
        })
    }

    /// The commands the child received, oldest first.
    fn commands(&self) -> Vec<serde_json::Value> {
        let Ok(text) = std::fs::read_to_string(&self.log) else {
            return Vec::new();
        };
        text.lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|entry| entry["event"] == "command")
            .collect()
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for name in [
            "GENTLE_SHELL_BIN",
            "GENTLE_SHELL_HOME",
            "APPDATA",
            "LOCALAPPDATA",
            "PI_CODING_AGENT_DIR",
            "FAKE_SHELL_LOG",
        ] {
            std::env::remove_var(name);
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn node_on_path() -> bool {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

/// Waits for what a bounded wait is about, failing the test instead of hanging.
/// Opens a new chat the way the window does (welcome-screen T4, R2): the click
/// allocates it and the composer's own ask is what starts its child. Answers the
/// chat's id.
fn started_new_chat(bridge: &Bridge) -> String {
    bridge.dispatch(UiIntent::OpenNewChat);
    let chat = bridge
        .holder
        .view()
        .foreground_chat
        .expect("the new chat is the foreground one");
    bridge.dispatch(UiIntent::EnsureStarted {
        chat_id: chat.clone(),
    });
    chat
}

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "waited {WAIT:?} for {what} and it never came"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The REAL bridge, windowless: `Bridge::new` with a recorder that keeps nothing
/// where the app pushes `state-changed`, and the pump armed the same way. What
/// these tests assert is the state the real intent path folded, never a copy of
/// that loop.
struct Bridge {
    app: AppBridge,
    holder: Arc<AppStateHolder>,
}

impl Bridge {
    fn new() -> Self {
        let emit: Emit = Arc::new(|_view: &ViewState| Ok(()));
        let app = AppBridge::new().with_emit(emit);
        // The child's events come back through the pump, which is armed with
        // the same gate the emit step is installed in (stream-perf S1); this
        // run's emit shows nothing, so a slice has nobody to be shown to.
        app.pump.arm(Arc::clone(&app.gate));
        Self {
            holder: Arc::clone(&app.holder),
            app,
        }
    }

    /// The real intent path, on its own worker threads, with the answer dropped:
    /// these tests read the walked state, not the command's answer.
    fn dispatch(&self, intent: UiIntent) {
        self.app
            .dispatch(intent)
            .expect("an intent is accepted while the run is open");
    }

    /// The real attach command: the paths are read and held here, and a refusal
    /// is the slice it answers with, as the drop's answer carries it.
    fn attach_images(&self, paths: &[String]) {
        self.app
            .attach_images(paths)
            .expect("an attach answers, refused or not");
    }
}

#[test]
fn the_executor_merges_the_chat_images_into_the_send_the_child_receives() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let bridge = Bridge::new();

    let chat = started_new_chat(&bridge);
    wait_for("the child to start", || {
        (!harness.commands().is_empty()).then_some(())
    });
    // The chat is confirmed open only by its own first event, which the stand-in
    // sends at once; a prompt to a chat that is still opening is refused.
    wait_for("the chat to be ready", || {
        bridge
            .holder
            .view()
            .activity
            .iter()
            .all(|entry| entry.chat_id != chat || entry.activity != ChatActivityMark::Opening)
            .then_some(())
    });

    bridge.attach_images(std::slice::from_ref(&path));
    assert_eq!(
        bridge.holder.view().images.len(),
        1,
        "the chat holds the dropped image"
    );
    bridge.dispatch(UiIntent::SendPrompt {
        text: "look".to_owned(),
    });

    let prompts: Vec<String> = wait_for("the prompt to reach the child", || {
        let prompts: Vec<String> = harness
            .commands()
            .into_iter()
            .filter(|entry| entry["type"] == "prompt")
            .map(|entry| entry["message"].as_str().unwrap_or_default().to_owned())
            .collect();
        (!prompts.is_empty()).then_some(prompts)
    });
    assert_eq!(
        prompts,
        vec![format!("look\n\nAttached image: {path}")],
        "the child receives the path as text, as the shell's transcript reads"
    );
    assert!(
        bridge.holder.view().images.is_empty(),
        "the send took the chat's images: they cannot travel twice"
    );
    assert!(
        bridge.holder.view().images_notice.is_none(),
        "nothing was refused"
    );
}

#[test]
fn the_sent_message_carries_the_thumbnails_of_its_images() {
    let Some(_harness) = Harness::new() else {
        return;
    };
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let bridge = Bridge::new();
    started_new_chat(&bridge);
    let chat = wait_for("the chat to be ready", || {
        let view = bridge.holder.view();
        let chat = view.foreground_chat?;
        let opening = view
            .activity
            .iter()
            .any(|entry| entry.chat_id == chat && entry.activity == ChatActivityMark::Opening);
        (!opening).then_some(chat)
    });
    bridge.attach_images(&[path]);
    let held = bridge.holder.view().images;
    assert_eq!(held.len(), 1);
    let id = held[0].id.clone();

    bridge.dispatch(UiIntent::SendPrompt {
        text: "look".to_owned(),
    });

    // The send reaches the child on a worker thread and its outcome is folded
    // back from there, so the thread is read once the images it carried are on
    // its last message.
    let sent = wait_for("the sent message to carry its thumbnail", || {
        bridge
            .holder
            .view()
            .items
            .into_iter()
            .find_map(|item| match item {
                gentle_desk_lib::contract::ChatItemView::Message(message)
                    if message.role == MessageRole::User && !message.images.is_empty() =>
                {
                    Some(message)
                }
                _ => None,
            })
    });
    assert_eq!(
        sent.images.len(),
        1,
        "the sent message draws the image it carried (chat {chat})"
    );
    assert_eq!(
        sent.images[0].id, id,
        "the same image, so the same preview URL"
    );
    assert_eq!(sent.images[0].name, "shot.png");
}

#[test]
fn a_settled_turn_control_prompt_never_steals_the_released_queued_sends_images() {
    let Some(harness) = Harness::new() else {
        return;
    };
    let scratch = Scratch::new();
    let path = scratch.file("shot.png", PNG);
    let bridge = Bridge::new();
    started_new_chat(&bridge);
    let chat = wait_for("the chat to be ready", || {
        let view = bridge.holder.view();
        let chat = view.foreground_chat?;
        let opening = view
            .activity
            .iter()
            .any(|entry| entry.chat_id == chat && entry.activity == ChatActivityMark::Opening);
        (!opening).then_some(chat)
    });
    let chat = ChatId::of_text(&chat).expect("the foreground chat id parses");

    bridge.attach_images(std::slice::from_ref(&path));
    assert_eq!(
        bridge.holder.view().images.len(),
        1,
        "the chat holds the dropped image"
    );
    bridge.holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentStart,
    });
    bridge.dispatch(UiIntent::SendPrompt {
        text: "mirá esto".to_owned(),
    });
    assert_eq!(
        bridge.holder.images().pending(chat.as_str()).len(),
        0,
        "the queued prompt parks its image out of the composer"
    );
    assert!(
        bridge.holder.view().images.is_empty(),
        "and the composer stops drawing it while the prompt waits"
    );

    let (_, settled) = bridge.holder.fold_event(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentSettled,
    });
    let send = settled
        .iter()
        .find(|command| {
            matches!(
                command,
                ChatCommand::Send { rpc, .. } if rpc.prompt_text() == Some("mirá esto")
            )
        })
        .cloned()
        .expect("the queued prompt is released when the turn settles");
    let control = settled
        .iter()
        .find(|command| {
            matches!(
                command,
                ChatCommand::Send { rpc, .. }
                    if rpc
                        .prompt_text()
                        .is_some_and(|text| text.starts_with("/gentle:desktop "))
            )
        })
        .cloned()
        .expect("the settled foreground turn asks its panel over the desktop command");
    let ChatCommand::Send {
        rpc: control_rpc, ..
    } = &control
    else {
        panic!("a control send stays a send");
    };
    let control_plain = control_rpc
        .prompt_text()
        .expect("the control prompt has text")
        .to_owned();

    // The turn-end race: the panel refresh reaches the executor FIRST.
    assert_eq!(
        bridge.app.executor.execute(control),
        Outcome::Sent,
        "the control prompt reaches the live child"
    );
    assert_eq!(
        bridge.holder.images().pending(chat.as_str()).len(),
        0,
        "a control prompt leaves the queued prompt's parked images alone"
    );

    assert_eq!(
        bridge.app.executor.execute(send),
        Outcome::Sent,
        "the released user prompt reaches the live child"
    );

    let prompts = wait_for("both prompts to reach the child", || {
        let prompts: Vec<String> = harness
            .commands()
            .into_iter()
            .filter(|entry| entry["type"] == "prompt")
            .map(|entry| entry["message"].as_str().unwrap_or_default().to_owned())
            .collect();
        (prompts.len() >= 2).then_some(prompts)
    });
    let control_sent = prompts
        .iter()
        .find(|message| message.starts_with("/gentle:desktop "))
        .expect("the control prompt was sent");
    assert_eq!(
        control_sent, &control_plain,
        "the control prompt is sent plain, with no attached-image text"
    );
    let user_sent = prompts
        .iter()
        .find(|message| message.starts_with("mirá esto"))
        .expect("the released user prompt was sent");
    assert_eq!(
        user_sent,
        &format!("mirá esto\n\nAttached image: {path}"),
        "the released user prompt carries the image path and images"
    );
    assert!(
        bridge.holder.images().pending(chat.as_str()).is_empty(),
        "the release leaves no pending images behind"
    );
    assert!(
        bridge.holder.view().images.is_empty(),
        "the composer no longer holds the sent image"
    );
}
