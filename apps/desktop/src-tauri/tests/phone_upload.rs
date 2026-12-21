//! The phone's image upload action (phone-attachments S3, S5; T2).
//!
//! Every test drives the real loopback server over the real admission pipeline
//! and the real bridge fold: images land in the same `Images` store the desktop
//! composer uses, and the later `api/send` for that chat carries them to the
//! child. No file is ever written for an uploaded image.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_core::rpc::{base64, ImageContent, RpcCommand};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::commands::{run_chat_commands, Bridge as AppBridge, Emit};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{ChatActivityMark, UiIntent, ViewState};
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, MAX_BODY_BYTES, MAX_UPLOAD_BODY_BYTES,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const A: &str = "C:/dev/gentle/a.json";
const B: &str = "C:/dev/gentle/b.json";

/// A valid PNG header followed by arbitrary bytes: the phone route validates the
/// magic bytes and the size, not the image codec.
fn png_bytes(len: usize) -> Vec<u8> {
    let mut bytes = vec![0x55; len.max(8)];
    bytes[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    bytes
}

fn jpeg_bytes() -> Vec<u8> {
    let mut bytes = vec![0x77; 32];
    bytes[..3].copy_from_slice(&[0xff, 0xd8, 0xff]);
    bytes
}

fn webp_bytes() -> Vec<u8> {
    let mut bytes = vec![0x66; 32];
    bytes[..4].copy_from_slice(b"RIFF");
    bytes[8..12].copy_from_slice(b"WEBP");
    bytes
}

fn html_bytes() -> Vec<u8> {
    b"<html><script>alert(1)</script></html>".to_vec()
}

fn exe_bytes() -> Vec<u8> {
    b"MZ\x90\x00\x03\x00\x00\x00this is not a png".to_vec()
}

fn upload_body(chat: &str, kind: &str, name: &str, data: &[u8]) -> String {
    let encoded = base64::encode(data);
    serde_json::json!({
        "chat": chat,
        "kind": kind,
        "name": name,
        "data": encoded,
    })
    .to_string()
}

fn upload_body_base64(chat: &str, kind: &str, name: &str, encoded: &str) -> String {
    serde_json::json!({
        "chat": chat,
        "kind": kind,
        "name": name,
        "data": encoded,
    })
    .to_string()
}

/// The loopback port helper drops its probe before the server binds, so two
/// tests starting a server at the same instant can race for the same port.
static PHONE_SERIAL: Mutex<()> = Mutex::new(());

struct Phone {
    _serial: MutexGuard<'static, ()>,
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    dir: tempfile::TempDir,
}

impl Phone {
    fn start() -> Self {
        Self::with(Limits {
            action_burst: 0,
            ..Limits::default()
        })
    }

    fn with(limits: Limits) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        Self::with_dir(dir, limits)
    }

    fn with_dir(dir: tempfile::TempDir, limits: Limits) -> Self {
        let serial = PHONE_SERIAL
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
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
            sink.lock().expect("the recorder").extend(batch);
        }));
        gentle_desk_lib::bridge::arm_phone_actions(&holder);
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        let phone = Self {
            _serial: serial,
            holder,
            service,
            port,
            prefix,
            commands,
            dir,
        };
        phone.open_chats();
        phone
    }

    fn open_chats(&self) {
        for path in [B, A] {
            let chat = ChatId::of_session(path);
            self.holder.dispatch(UiIntent::OpenChat {
                chat_id: path.to_owned(),
            });
            self.holder.fold_input(Input::ChatOpened { chat });
        }
    }

    fn id(path: &str) -> String {
        ChatId::of_session(path).as_str().to_owned()
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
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

    fn upload(&self, chat: &str, name: &str, bytes: &[u8]) -> String {
        self.post("/api/upload", &upload_body(chat, "image", name, bytes))
    }

    fn upload_document(&self, chat: &str, name: &str, bytes: &[u8]) -> String {
        self.post("/api/upload", &upload_body(chat, "document", name, bytes))
    }

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    fn pending(&self, path: &str) -> usize {
        self.holder.images().pending(&Phone::id(path)).len()
    }

    fn phone_dir(&self) -> PathBuf {
        self.dir.path().join("phone")
    }

    fn attachments_dir(&self) -> PathBuf {
        self.phone_dir().join("attachments")
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

fn uploaded_id(answer: &str) -> String {
    uploaded_kind_id(answer, "image").0
}

fn uploaded_kind_id(answer: &str, expected_kind: &str) -> (String, String) {
    let body: serde_json::Value =
        serde_json::from_str(body_of(answer)).expect("an upload answer is JSON");
    assert_eq!(
        body["kind"], expected_kind,
        "the answer names the kind: `{answer}`"
    );
    (
        body["id"]
            .as_str()
            .expect("the answer carries the attachment id")
            .to_owned(),
        body["kind"]
            .as_str()
            .expect("the kind is a string")
            .to_owned(),
    )
}

fn pdf_bytes(extra: usize) -> Vec<u8> {
    let mut bytes = b"%PDF-1.7\n".to_vec();
    bytes.resize(bytes.len() + extra, b'x');
    bytes
}

fn zip_document_bytes() -> Vec<u8> {
    let mut bytes = b"PK\x03\x04".to_vec();
    bytes.extend_from_slice(b"\x14\x00\x00\x00\x08\x00");
    bytes.extend_from_slice(b"[Content_Types].xml");
    bytes.extend_from_slice(&[0u8; 64]);
    bytes
}

fn set_age(path: &Path, age: Duration) {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file is writable");
    let when = SystemTime::now()
        .checked_sub(age)
        .expect("the clock is past the fake age");
    file.set_times(std::fs::FileTimes::new().set_modified(when))
        .expect("the mtime is settable");
}

fn is_uuid_name(name: &str, extension: &str) -> bool {
    let Some(stem) = name.strip_suffix(&format!(".{extension}")) else {
        return false;
    };
    if stem.len() != 36 {
        return false;
    }
    stem.chars().enumerate().all(|(at, glyph)| {
        if [8, 13, 18, 23].contains(&at) {
            glyph == '-'
        } else {
            glyph.is_ascii_hexdigit()
        }
    })
}

fn files_under(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("a readable entry").path();
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                out.push(
                    path.strip_prefix(root)
                        .expect("inside the root")
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

// ------------------------------------------------------------- the route bound

#[test]
fn only_the_upload_route_gets_the_large_body_bound() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        body_deadline: Duration::from_secs(30),
        ..Limits::default()
    });
    let chat = Phone::id(B);

    // Every existing route keeps the 16 KiB bound.
    for tail in ["/api/send", "/api/upload/remove"] {
        let refused = phone.post_with(
            tail,
            "",
            &[("Content-Length", &(MAX_BODY_BYTES + 1).to_string())],
            &[],
        );
        assert_eq!(status_of(&refused), 413, "`{tail}`: `{refused}`");
        assert_eq!(
            body_of(&refused),
            "the body is larger than this bridge accepts"
        );
    }

    // The upload route accepts a ~10 MiB JSON body carrying one image, far over
    // the small routes' 16 KiB bound and under the 64 MiB decoded cap.
    let decoded = 7_864_320; // 10 MiB of base64, ~7.5 MiB decoded
    let large = png_bytes(decoded);
    let body = upload_body(&chat, "image", "large.png", &large);
    assert!(
        body.len() > 10 * 1024 * 1024,
        "the body is over 10 MiB: {}",
        body.len()
    );
    let accepted = phone.post("/api/upload", &body);
    assert_eq!(
        status_of(&accepted),
        200,
        "`{}`",
        &accepted[..accepted.len().min(200)]
    );
    assert!(!uploaded_id(&accepted).is_empty());
    assert_eq!(phone.pending(B), 1);

    // The upload's own bound is still finite, and large enough for one 64 MiB
    // attachment's base64 plus its JSON fields (phone-attachments S4; S8).
    let over = phone.post_with(
        "/api/upload",
        "",
        &[("Content-Length", &(MAX_UPLOAD_BODY_BYTES + 1).to_string())],
        &[],
    );
    assert_eq!(status_of(&over), 413, "`{over}`");
}

// ------------------------------------------------------------- magic bytes

#[test]
fn magic_bytes_decide_the_type_and_everything_else_is_refused() {
    let phone = Phone::start();
    let chat = Phone::id(B);

    for (name, bytes) in [
        ("evil.png", html_bytes()),
        ("program.png", exe_bytes()),
        ("animation.png", b"GIF89a restriction not allowed".to_vec()),
    ] {
        let refused = phone.upload(&chat, name, &bytes);
        assert_eq!(status_of(&refused), 400, "`{name}`: `{refused}`");
        assert_eq!(body_of(&refused), "the body is not what this action takes");
        assert_eq!(phone.pending(B), 0, "`{name}` attached nothing");
    }

    // PNG, JPEG and WebP are all accepted, regardless of the display name.
    for (name, bytes) in [
        ("picture.bin", png_bytes(32)),
        ("photo.dat", jpeg_bytes()),
        ("image", webp_bytes()),
    ] {
        let accepted = phone.upload(&chat, name, &bytes);
        assert_eq!(status_of(&accepted), 200, "`{name}`: `{accepted}`");
    }
    assert_eq!(phone.pending(B), 3);
}

#[test]
fn a_decoded_image_over_the_desktop_cap_is_refused_with_413() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        body_deadline: Duration::from_secs(60),
        ..Limits::default()
    });
    let chat = Phone::id(B);
    // pwa-parity S8: the desktop's own 64 MiB cap, not the phone's old 8 MiB.
    let too_big = png_bytes(gentle_desk_lib::images::MAX_TOTAL as usize + 1);
    let body = upload_body(&chat, "image", "huge.png", &too_big);
    assert!(
        body.len() < gentle_desk_lib::phone::MAX_UPLOAD_BODY_BYTES,
        "the body fits the route's bound so the decoded cap is what refuses it"
    );

    let refused = phone.post("/api/upload", &body);

    assert_eq!(status_of(&refused), 413, "`{refused}`");
    assert_eq!(
        body_of(&refused),
        "the body is larger than this bridge accepts"
    );
    assert_eq!(phone.pending(B), 0);
}

// ------------------------------------------------------------- the chat and caps

#[test]
fn upload_resolves_the_chat_like_send_and_refuses_an_unknown_one() {
    let phone = Phone::start();
    let missing = Phone::id("C:/dev/gentle/nope.json");

    let refused = phone.upload(&missing, "shot.png", &png_bytes(32));
    assert_eq!(status_of(&refused), 404, "`{refused}`");
    assert_eq!(body_of(&refused), "not found");

    let removed = phone.post(
        "/api/upload/remove",
        &format!(r#"{{"chat":"{missing}","id":"img-1"}}"#),
    );
    assert_eq!(status_of(&removed), 404, "`{removed}`");
    assert_eq!(body_of(&removed), "not found");

    // An old id of a rekeyed chat resolves to the chat it became, like `send`.
    let fresh_text = phone
        .holder
        .fold_input(Input::Intent(gentle_app::Intent::OpenNewChat))
        .foreground_chat
        .expect("a new chat is in front");
    let stored_path = "C:/dev/gentle/rekeyed-upload.jsonl";
    let stored = ChatId::of_session(stored_path);
    phone.holder.fold_input(Input::ChatRekeyed {
        from: ChatId::of_text(&fresh_text).expect("a fresh id"),
        to: stored.clone(),
    });
    phone.holder.fold_input(Input::ChatOpened {
        chat: stored.clone(),
    });
    phone.holder.dispatch(UiIntent::OpenChat {
        chat_id: A.to_owned(),
    });

    let accepted = phone.upload(&fresh_text, "shot.png", &png_bytes(32));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    assert_eq!(
        phone.holder.images().pending(stored.as_str()).len(),
        1,
        "the upload attached to the rekeyed chat"
    );
}

#[test]
fn a_chat_holds_at_most_eight_pending_images() {
    let phone = Phone::start();
    let chat = Phone::id(B);

    for at in 0..8 {
        let accepted = phone.upload(&chat, &format!("shot-{at}.png"), &png_bytes(32));
        assert_eq!(status_of(&accepted), 200, "image {at}: `{accepted}`");
    }
    assert_eq!(phone.pending(B), 8);

    let ninth = phone.upload(&chat, "shot-8.png", &png_bytes(32));
    assert_eq!(status_of(&ninth), 409, "`{ninth}`");
    assert_eq!(
        body_of(&ninth),
        "this message already has the most attachments it may carry"
    );
    assert_eq!(phone.pending(B), 8, "the refused ninth attached nothing");

    // The cap is per chat.
    let other = phone.upload(&Phone::id(A), "other.png", &png_bytes(32));
    assert_eq!(status_of(&other), 200, "`{other}`");
    assert_eq!(phone.pending(A), 1);
}

// ------------------------------------------------------------- remove

#[test]
fn removing_a_pending_image_removes_it_from_that_chat_only() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let a = Phone::id(A);

    let first = uploaded_id(&phone.upload(&b, "one.png", &png_bytes(32)));
    let second = uploaded_id(&phone.upload(&b, "two.png", &png_bytes(32)));
    let other = uploaded_id(&phone.upload(&a, "other.png", &png_bytes(32)));
    assert_ne!(first, second);
    assert_eq!(phone.pending(B), 2);
    assert_eq!(phone.pending(A), 1);

    let removed = phone.post(
        "/api/upload/remove",
        &format!(r#"{{"chat":"{b}","id":"{first}"}}"#),
    );
    assert_eq!(status_of(&removed), 200, "`{removed}`");
    assert_eq!(body_of(&removed), r#"{"ok":true}"#);
    assert_eq!(phone.pending(B), 1, "one image is left on B");
    assert_eq!(phone.pending(A), 1, "A's image is untouched");

    // Removing it again, or naming A's image with chat B, is the same bare 404.
    for (chat, id) in [(b.as_str(), first.as_str()), (b.as_str(), other.as_str())] {
        let missing = phone.post(
            "/api/upload/remove",
            &format!(r#"{{"chat":"{chat}","id":"{id}"}}"#),
        );
        assert_eq!(status_of(&missing), 404, "`{missing}`");
        assert_eq!(body_of(&missing), "not found");
    }
    assert_eq!(phone.pending(B), 1);
    assert_eq!(phone.pending(A), 1);
}

// ------------------------------------------------------------- send picks them up

#[test]
fn the_phones_send_carries_the_pending_images_and_the_text() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let png = png_bytes(64);
    let jpeg = jpeg_bytes();

    let one = phone.upload(&b, "../evil/\u{0007}shot.png", &png);
    assert_eq!(status_of(&one), 200, "`{one}`");
    let two = phone.upload(&b, "foto.jpg", &jpeg);
    assert_eq!(status_of(&two), 200, "`{two}`");

    let names: Vec<String> = phone
        .holder
        .images()
        .pending(&Phone::id(B))
        .into_iter()
        .map(|image| image.name)
        .collect();
    assert_eq!(
        names,
        vec!["shot.png".to_owned(), "foto.jpg".to_owned()],
        "the display names are stripped of paths and control characters"
    );

    let sent = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{b}","text":"mirá esto"}}"#),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");
    assert_eq!(body_of(&sent), r#"{"ok":true,"queued":false}"#);

    let commands = phone.taken();
    assert_eq!(
        commands,
        vec![ChatCommand::Send {
            chat: ChatId::of_session(B),
            rpc: RpcCommand::Prompt {
                message: "mirá esto".to_owned(),
            },
        }],
        "the phone's send reaches the chat with the typed text"
    );
    // The executor takes the chat's pending images on that send and merges them
    // into the prompt (effects/runtime.rs's `with_images`).
    let chat = ChatId::of_session(B);
    let attachments = phone.holder.take_images(&chat);
    let merged = gentle_desk_lib::images::with_attachments(
        commands.into_iter().next().expect("one command"),
        attachments,
    );
    assert_eq!(
        merged,
        ChatCommand::Send {
            chat,
            rpc: RpcCommand::prompt_with_images(
                "mirá esto\n\nAttached image: shot.png\nAttached image: foto.jpg".to_owned(),
                vec![
                    ImageContent {
                        mime_type: "image/png".to_owned(),
                        data: base64::encode(&png),
                    },
                    ImageContent {
                        mime_type: "image/jpeg".to_owned(),
                        data: base64::encode(&jpeg),
                    },
                ],
            ),
        },
        "the prompt carries both images and the text"
    );
    assert_eq!(phone.pending(B), 0, "the send took the pending images");
}

// -------------------------------------------------- the real executor send

const LIVE_WAIT: Duration = Duration::from_secs(15);

/// The environment is process-global, so only one live-child test runs at a
/// time and every path the real bridge reads is scratch.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn node_on_path() -> bool {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

/// A minimal RPC child that logs every command LINE verbatim, so the test can
/// assert what the executor really wrote (`images` included) rather than only
/// the command the fold produced.
const LIVE_CHILD: &str = r#"
import fs from 'node:fs';
import readline from 'node:readline';
const log = process.env.PHONE_UPLOAD_LOG;
const session = process.env.PHONE_UPLOAD_SESSION;
function send(value) { process.stdout.write(JSON.stringify(value) + '\n'); }
const input = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
input.on('line', (line) => {
  if (!line.trim()) return;
  fs.appendFileSync(log, line + '\n');
  let command;
  try { command = JSON.parse(line); } catch { return; }
  if (command.type === 'get_state') {
    send({ type: 'response', command: 'get_state', success: true, data: { sessionFile: session } });
  } else if (command.type === 'prompt') {
    send({ type: 'response', command: 'prompt', success: true, data: { disposition: 'started' } });
    send({ type: 'agent_start' });
    send({ type: 'message_start', message: { role: 'assistant', content: [] } });
    send({ type: 'message_end', message: { role: 'assistant', content: [{ type: 'text', text: 'ok' }], stopReason: 'stop' } });
    send({ type: 'agent_end', messages: [], willRetry: false });
    send({ type: 'agent_settled' });
  } else {
    send({ type: 'response', command: command.type, success: true, data: {} });
  }
});
input.on('close', () => process.exit(0));
"#;

struct Live {
    _serial: MutexGuard<'static, ()>,
    _phone_serial: MutexGuard<'static, ()>,
    bridge: AppBridge,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    log: PathBuf,
    _dir: tempfile::TempDir,
}

impl Live {
    fn start() -> Option<Self> {
        if !node_on_path() {
            eprintln!("skipping: node is not on PATH, so the stand-in child cannot run");
            return None;
        }
        let serial = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let phone_serial = PHONE_SERIAL
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let root = dir.path();
        for folder in ["home", "appdata", "localappdata", "pi"] {
            std::fs::create_dir_all(root.join(folder)).expect("a scratch folder");
        }
        let log = root.join("commands.log");
        let session = root.join("session.jsonl");
        std::fs::write(&session, "{\"type\":\"session\",\"version\":3}\n")
            .expect("the session file");
        let script = root.join("child.mjs");
        std::fs::write(&script, LIVE_CHILD).expect("the stand-in child");
        std::env::set_var("GENTLE_SHELL_BIN", &script);
        std::env::set_var("GENTLE_SHELL_HOME", root.join("home"));
        std::env::set_var("APPDATA", root.join("appdata"));
        std::env::set_var("LOCALAPPDATA", root.join("localappdata"));
        std::env::set_var("PI_CODING_AGENT_DIR", root.join("pi"));
        std::env::set_var("PHONE_UPLOAD_LOG", &log);
        std::env::set_var("PHONE_UPLOAD_SESSION", &session);

        let emit: Emit = Arc::new(|_view: &ViewState| Ok(()));
        let bridge = AppBridge::new().with_emit(Arc::clone(&emit));
        bridge.pump.arm(Arc::clone(&bridge.gate));
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(root.join("phone")),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config {
                    port,
                    limits: Limits {
                        action_burst: 0,
                        ..Limits::default()
                    },
                },
            ));
            service.start()?;
            Ok(service)
        });
        bridge.holder.set_phone_service(Arc::clone(&service));
        gentle_desk_lib::bridge::arm_phone_actions(&bridge.holder);
        let weak = Arc::downgrade(&bridge.holder);
        let executor = Arc::clone(&bridge.executor);
        let emit_commands = Arc::clone(&emit);
        bridge.holder.arm_chat_commands(Arc::new(move |commands| {
            if let Some(holder) = weak.upgrade() {
                run_chat_commands(&holder, Arc::clone(&executor), &emit_commands, commands);
            }
        }));
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        Some(Self {
            _serial: serial,
            _phone_serial: phone_serial,
            bridge,
            service,
            port,
            prefix,
            log,
            _dir: dir,
        })
    }

    fn commands(&self) -> Vec<serde_json::Value> {
        let Ok(text) = std::fs::read_to_string(&self.log) else {
            return Vec::new();
        };
        text.lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .collect()
    }

    fn post(&self, tail: &str, body: &str) -> String {
        let path = format!("/{}{tail}", self.prefix);
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
        ];
        let length = body.len().to_string();
        let mut pairs: Vec<(&str, &str)> = headers.to_vec();
        pairs.push(("Content-Length", &length));
        ask(
            self.port,
            &format!("{}{body}", request("POST", &path, &pairs)),
        )
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.service.stop();
        for name in [
            "GENTLE_SHELL_BIN",
            "GENTLE_SHELL_HOME",
            "APPDATA",
            "LOCALAPPDATA",
            "PI_CODING_AGENT_DIR",
            "PHONE_UPLOAD_LOG",
            "PHONE_UPLOAD_SESSION",
        ] {
            std::env::remove_var(name);
        }
    }
}

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + LIVE_WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "waited {LIVE_WAIT:?} for {what} and it never came"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_executor_sends_the_uploaded_images_and_the_text_to_the_child() {
    let Some(live) = Live::start() else {
        return;
    };
    let view = live
        .bridge
        .dispatch(UiIntent::OpenNewChat)
        .expect("a new chat is allocated");
    let chat = view
        .foreground_chat
        .clone()
        .expect("the new chat is in front");
    live.bridge
        .dispatch(UiIntent::EnsureStarted {
            chat_id: chat.clone(),
        })
        .expect("the child is asked for");
    wait_for("the child to receive a command", || {
        (!live.commands().is_empty()).then_some(())
    });
    wait_for("the chat to be ready", || {
        live.bridge
            .holder
            .view()
            .activity
            .iter()
            .all(|entry| entry.chat_id != chat || entry.activity != ChatActivityMark::Opening)
            .then_some(())
    });

    let png = png_bytes(64);
    let jpeg = jpeg_bytes();
    let first = live.post(
        "/api/upload",
        &upload_body(&chat, "image", "shot.png", &png),
    );
    assert_eq!(status_of(&first), 200, "`{first}`");
    let second = live.post(
        "/api/upload",
        &upload_body(&chat, "image", "foto.jpg", &jpeg),
    );
    assert_eq!(status_of(&second), 200, "`{second}`");

    let sent = live.post(
        "/api/send",
        &format!(r#"{{"chat":"{chat}","text":"mirá esto"}}"#),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");

    let prompt = wait_for("the prompt to reach the child", || {
        live.commands()
            .into_iter()
            .find(|entry| entry["type"] == "prompt")
    });
    assert_eq!(
        prompt["message"], "mirá esto\n\nAttached image: shot.png\nAttached image: foto.jpg",
        "the child receives the text and both display names"
    );
    let images = prompt["images"]
        .as_array()
        .expect("the prompt carries an images array");
    assert_eq!(images.len(), 2, "both uploaded images reached the child");
    assert_eq!(images[0]["mimeType"], "image/png");
    assert_eq!(images[0]["data"], base64::encode(&png));
    assert_eq!(images[1]["mimeType"], "image/jpeg");
    assert_eq!(images[1]["data"], base64::encode(&jpeg));
    assert_eq!(
        live.bridge
            .holder
            .images()
            .pending(
                &live
                    .bridge
                    .holder
                    .view()
                    .foreground_chat
                    .unwrap_or_default()
            )
            .len(),
        0,
        "the send took the pending images"
    );
    live.bridge.executor.shutdown();
}

// ------------------------------------------------------------- no disk

#[test]
fn an_uploaded_image_never_writes_a_file_under_the_phone_dir() {
    let phone = Phone::start();
    let before_root = files_under(phone.dir.path());
    let before_phone = files_under(&phone.phone_dir());
    let chat = Phone::id(B);

    let first = uploaded_id(&phone.upload(&chat, "shot.png", &png_bytes(256)));
    let second = uploaded_id(&phone.upload(&chat, "foto.jpg", &jpeg_bytes()));
    assert_ne!(first, second);

    assert_eq!(
        files_under(&phone.phone_dir()),
        before_phone,
        "no file was created under the phone folder"
    );
    assert_eq!(
        files_under(phone.dir.path()),
        before_root,
        "no file was created anywhere in the scratch app folder"
    );
}

// ------------------------------------------------------------- documents (S4, T3)

#[test]
fn documents_are_validated_by_type_and_kept_as_raw_bytes() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    let types: Vec<(&str, Vec<u8>)> = vec![
        ("report.pdf", pdf_bytes(64)),
        ("notes.txt", b"hola\n".to_vec()),
        ("readme.md", b"# titulo\n".to_vec()),
        ("data.csv", b"a,b\n1,2\n".to_vec()),
        ("config.json", b"{\"a\":1}\n".to_vec()),
        ("plan.docx", zip_document_bytes()),
        ("sheet.xlsx", zip_document_bytes()),
    ];
    for (name, bytes) in &types {
        let accepted = phone.upload_document(&chat, name, bytes);
        assert_eq!(status_of(&accepted), 200, "`{name}`: `{accepted}`");
        let (id, kind) = uploaded_kind_id(&accepted, "document");
        assert!(!id.is_empty());
        assert_eq!(kind, "document");
    }
    assert_eq!(phone.pending(B), types.len());
    let stored = phone.holder.images().take(&Phone::id(B));
    for (attachment, (_name, bytes)) in stored.iter().zip(types.iter()) {
        let path = attachment
            .path
            .as_ref()
            .expect("a document has a real path");
        assert_eq!(std::fs::read(path).expect("the stored bytes"), *bytes);
    }

    // Type mismatches and unsupported extensions are all 400 and write nothing.
    let bad: Vec<(&str, Vec<u8>)> = vec![
        ("wrong.pdf", png_bytes(32)),
        ("text.pdf", b"not a pdf".to_vec()),
        ("wrong.docx", pdf_bytes(32)),
        (
            "nodirectory.docx",
            b"PK\x03\x04without content types".to_vec(),
        ),
        ("late.docx", {
            let mut bytes = b"PK\x03\x04".to_vec();
            bytes.extend_from_slice(&vec![b'x'; 5000]);
            bytes.extend_from_slice(b"[Content_Types].xml");
            bytes
        }),
        ("bad-utf8.txt", vec![0xff, 0xfe]),
        ("nul.txt", b"hola\x00mundo".to_vec()),
        ("image.txt", png_bytes(32)),
        ("binary.csv", b"a\xff,b".to_vec()),
        ("broken.json", b"{\xff}".to_vec()),
        ("program.exe", pdf_bytes(16)),
        ("photo.png", png_bytes(32)),
    ];
    let before = files_under(&phone.attachments_dir());
    for (name, bytes) in bad {
        let refused = phone.upload_document(&chat, name, &bytes);
        assert_eq!(status_of(&refused), 400, "`{name}`: `{refused}`");
        assert_eq!(body_of(&refused), "the body is not what this action takes");
    }
    assert_eq!(files_under(&phone.attachments_dir()), before);
}

#[test]
fn a_document_at_the_desktop_cap_is_accepted_and_one_byte_more_is_refused_with_413() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        body_deadline: Duration::from_secs(60),
        ..Limits::default()
    });
    let chat = Phone::id(B);
    // pwa-parity S8: the desktop's own 64 MiB cap, not the phone's old 10 MiB.
    let limit = gentle_desk_lib::images::MAX_TOTAL as usize;
    assert_eq!(limit, 64 * 1024 * 1024);

    let exact = pdf_bytes(limit - 9);
    assert_eq!(exact.len(), limit);
    let accepted = phone.upload_document(&chat, "cap.pdf", &exact);
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");

    let over = pdf_bytes(limit - 9 + 1);
    assert_eq!(over.len(), limit + 1);
    let refused = phone.upload_document(&chat, "over.pdf", &over);
    assert_eq!(status_of(&refused), 413, "`{refused}`");
    assert_eq!(
        body_of(&refused),
        "the body is larger than this bridge accepts"
    );
    assert_eq!(phone.pending(B), 1);
    assert_eq!(files_under(&phone.attachments_dir()).len(), 1);
}

#[test]
fn a_document_lands_in_the_owned_folder_with_a_random_uuid_name_and_0600() {
    let phone = Phone::start();
    let chat = Phone::id(B);

    let accepted = phone.upload_document(&chat, "../../evil/report.pdf", &pdf_bytes(32));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    let (id, _) = uploaded_kind_id(&accepted, "document");
    assert!(!id.is_empty());

    let files = files_under(&phone.attachments_dir());
    assert_eq!(files.len(), 1, "one stored file: {files:?}");
    let name = &files[0];
    assert!(
        is_uuid_name(name, "pdf"),
        "the server generated a random uuid name, never the phone's: {name}"
    );
    assert!(!name.contains("evil") && !name.contains("report"));
    let path = phone.attachments_dir().join(name);
    assert_eq!(std::fs::read(&path).expect("stored bytes"), pdf_bytes(32));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "owner-only like the phone prefix");
    }

    let pending = phone.holder.images().pending(&Phone::id(B));
    assert_eq!(pending[0].name, "report.pdf", "display name sanitized");
    assert!(
        !phone.phone_dir().join("evil").exists()
            && !phone.phone_dir().join("report.pdf").exists()
            && !phone.dir.path().join("evil").exists(),
        "no name from the phone became a path"
    );
}

#[test]
fn documents_and_images_share_the_eight_attachment_cap() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    for at in 0..7 {
        let accepted = phone.upload_document(&chat, &format!("n{at}.txt"), b"hola");
        assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    }
    let image = phone.upload(&chat, "shot.png", &png_bytes(32));
    assert_eq!(status_of(&image), 200, "`{image}`");
    assert_eq!(phone.pending(B), 8);

    let ninth = phone.upload_document(&chat, "ninth.txt", b"hola");
    assert_eq!(status_of(&ninth), 409, "`{ninth}`");
    assert_eq!(
        body_of(&ninth),
        "this message already has the most attachments it may carry"
    );
    assert_eq!(phone.pending(B), 8);
    assert_eq!(files_under(&phone.attachments_dir()).len(), 7);
}

#[test]
fn the_attachments_folder_is_bounded_to_32_files_and_200_mib() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    std::fs::create_dir_all(phone.attachments_dir()).expect("the folder is creatable");
    // 200 MiB across 20 files is under the file count and exactly at the byte cap.
    for at in 0..20 {
        let path = phone.attachments_dir().join(format!("seed-{at}.txt"));
        let file = std::fs::File::create(&path).expect("seed file");
        file.set_len(10 * 1024 * 1024).expect("sparse size");
    }
    let refused = phone.upload_document(&chat, "over.txt", b"x");
    assert_eq!(status_of(&refused), 507, "`{refused}`");
    assert_eq!(phone.pending(B), 0);
    assert_eq!(files_under(&phone.attachments_dir()).len(), 20);

    // A fresh folder: 32 files is the count cap.
    std::fs::remove_dir_all(phone.attachments_dir()).expect("reset the scratch folder");
    std::fs::create_dir_all(phone.attachments_dir()).expect("the folder is creatable");
    for at in 0..32 {
        std::fs::write(phone.attachments_dir().join(format!("seed-{at}.txt")), b"x")
            .expect("seed file");
    }
    let full = phone.upload_document(&chat, "full.txt", b"x");
    assert_eq!(status_of(&full), 507, "`{full}`");
    assert_eq!(files_under(&phone.attachments_dir()).len(), 32);
}

#[test]
fn attachments_older_than_seven_days_are_pruned_on_start_and_on_upload() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let attachments = dir.path().join("phone").join("attachments");
    std::fs::create_dir_all(&attachments).expect("attachments folder");
    let old = attachments.join("old.pdf");
    let fresh = attachments.join("fresh.pdf");
    std::fs::write(&old, pdf_bytes(16)).expect("old file");
    std::fs::write(&fresh, pdf_bytes(16)).expect("fresh file");
    set_age(&old, Duration::from_secs(8 * 24 * 60 * 60));

    let phone = Phone::with_dir(
        dir,
        Limits {
            action_burst: 0,
            ..Limits::default()
        },
    );
    assert!(!old.exists(), "an 8-day-old file is pruned on server start");
    assert!(fresh.exists(), "a fresh file survives the prune");

    // Pruning also runs with each accepted document upload.
    let old_again = phone.attachments_dir().join("old-again.pdf");
    std::fs::write(&old_again, pdf_bytes(16)).expect("old file again");
    set_age(&old_again, Duration::from_secs(8 * 24 * 60 * 60));
    let accepted = phone.upload_document(&Phone::id(B), "new.pdf", &pdf_bytes(16));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    assert!(!old_again.exists(), "an old file is pruned on upload too");
    assert!(fresh.exists());
    assert_eq!(files_under(&phone.attachments_dir()).len(), 2);
}

#[test]
fn pruning_on_server_start_drops_pending_references_to_deleted_files() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    let accepted = phone.upload_document(&chat, "old.pdf", &pdf_bytes(32));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    assert_eq!(phone.pending(B), 1);
    let file = phone
        .attachments_dir()
        .join(&files_under(&phone.attachments_dir())[0]);
    set_age(&file, Duration::from_secs(8 * 24 * 60 * 60));

    phone.service.stop();
    phone.service.start().expect("the server restarts");
    assert!(!file.exists(), "the old file is pruned on server start");
    assert_eq!(
        phone.pending(B),
        0,
        "the pending reference to the pruned file is dropped too"
    );
}

#[test]
fn removing_a_pending_document_deletes_its_file_from_disk() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    let accepted = phone.upload_document(&chat, "report.pdf", &pdf_bytes(32));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    let (id, _) = uploaded_kind_id(&accepted, "document");
    let files = files_under(&phone.attachments_dir());
    assert_eq!(files.len(), 1);
    let path = phone.attachments_dir().join(&files[0]);
    assert!(path.exists());

    let removed = phone.post(
        "/api/upload/remove",
        &format!(r#"{{"chat":"{chat}","id":"{id}"}}"#),
    );
    assert_eq!(status_of(&removed), 200, "`{removed}`");
    assert_eq!(body_of(&removed), r#"{"ok":true}"#);
    assert_eq!(phone.pending(B), 0);
    assert!(!path.exists(), "remove deletes the stored file too");
    assert!(files_under(&phone.attachments_dir()).is_empty());
}

#[test]
fn the_phones_send_carries_pending_documents_with_their_real_path() {
    let phone = Phone::start();
    let b = Phone::id(B);
    let document = phone.upload_document(&b, "report.pdf", &pdf_bytes(64));
    assert_eq!(status_of(&document), 200, "`{document}`");
    let image = phone.upload(&b, "shot.png", &png_bytes(32));
    assert_eq!(status_of(&image), 200, "`{image}`");

    let sent = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{b}","text":"mirá esto"}}"#),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");
    let commands = phone.taken();
    let chat = ChatId::of_session(B);
    let attachments = phone.holder.take_images(&chat);
    let doc_path = attachments[0]
        .path
        .as_ref()
        .expect("the document carries its real path")
        .display()
        .to_string();
    assert!(
        Path::new(&doc_path).starts_with(phone.attachments_dir()),
        "the path is inside the owned folder: {doc_path}"
    );
    assert!(Path::new(&doc_path).exists());
    let merged = gentle_desk_lib::images::with_attachments(
        commands.into_iter().next().expect("one command"),
        attachments,
    );
    assert_eq!(
        merged,
        ChatCommand::Send {
            chat,
            rpc: RpcCommand::prompt_with_images(
                format!("mirá esto\n\nAttached file: {doc_path}\nAttached image: shot.png"),
                vec![ImageContent {
                    mime_type: "image/png".to_owned(),
                    data: base64::encode(&png_bytes(32)),
                }],
            ),
        }
    );
}

#[test]
fn a_chat_rekey_moves_pending_documents_with_their_file() {
    let phone = Phone::start();
    let fresh_text = phone
        .holder
        .fold_input(Input::Intent(gentle_app::Intent::OpenNewChat))
        .foreground_chat
        .expect("a new chat is in front");
    let accepted = phone.upload_document(&fresh_text, "plan.pdf", &pdf_bytes(32));
    assert_eq!(status_of(&accepted), 200, "`{accepted}`");
    assert_eq!(phone.holder.images().pending(&fresh_text).len(), 1);

    let stored_path = "C:/dev/gentle/rekeyed-doc.jsonl";
    let stored = ChatId::of_session(stored_path);
    phone.holder.fold_input(Input::ChatRekeyed {
        from: ChatId::of_text(&fresh_text).expect("a fresh id"),
        to: stored.clone(),
    });
    assert_eq!(
        phone.holder.images().pending(&fresh_text).len(),
        0,
        "the old id keeps no pending document"
    );
    let pending = phone.holder.images().pending(stored.as_str());
    assert_eq!(pending.len(), 1, "the rekey moved the pending document");
    let kept = phone.holder.images().take(stored.as_str());
    let path = kept[0].path.as_ref().expect("still has its real path");
    assert!(path.exists(), "the rekey does not move or delete the file");
}

// ------------------------------------------------------------- strict body

#[test]
fn the_upload_bodies_are_strict() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    let valid = base64::encode(&png_bytes(32));

    let cases: Vec<(&str, String)> = vec![
        (
            "/api/upload",
            format!(r#"{{"chat":"{chat}","kind":"image","name":"a.png"}}"#),
        ),
        (
            "/api/upload",
            format!(
                r#"{{"chat":"{chat}","kind":"image","name":"a.png","data":"{valid}","extra":1}}"#
            ),
        ),
        (
            "/api/upload",
            upload_body(&chat, "video", "a.png", &png_bytes(32)),
        ),
        (
            "/api/upload",
            upload_body_base64(&chat, "image", "a.png", "not base64!!"),
        ),
        (
            "/api/upload",
            upload_body_base64(&chat, "image", "a.png", "Zg"),
        ),
        (
            "/api/upload",
            upload_body_base64(&chat, "image", "a.png", "Zm9v\n"),
        ),
        (
            "/api/upload",
            upload_body_base64(&chat, "image", "a.png", "AB=="),
        ),
        (
            "/api/upload/remove",
            format!(r#"{{"chat":"{chat}","id":"img-1","extra":1}}"#),
        ),
        ("/api/upload/remove", format!(r#"{{"chat":"{chat}"}}"#)),
        (
            "/api/upload/remove",
            format!(r#"{{"chat":"{chat}","id":1}}"#),
        ),
    ];

    for (tail, body) in cases {
        let refused = phone.post(tail, &body);
        assert_eq!(status_of(&refused), 400, "`{tail}` `{body}`: `{refused}`");
        assert_eq!(body_of(&refused), "the body is not what this action takes");
    }
    assert_eq!(phone.pending(B), 0);
}

// ------------------------------------------------------------- admission and budget

#[test]
fn the_upload_routes_pass_the_same_admission_and_closed_methods() {
    let phone = Phone::start();
    let chat = Phone::id(B);
    let body = upload_body(&chat, "image", "shot.png", &png_bytes(32));

    let get = phone.ask(&request(
        "GET",
        &phone.path("/api/upload"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&get), 405, "`{get}`");
    assert_eq!(body_of(&get), "this path does not take that method");

    let get_remove = phone.ask(&request(
        "GET",
        &phone.path("/api/upload/remove"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(status_of(&get_remove), 405, "`{get_remove}`");

    let no_evidence = phone.post_with("/api/upload", &body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_evidence), 403, "`{no_evidence}`");

    let not_json = phone.post_with("/api/upload", &body, &[("Content-Type", "text/plain")], &[]);
    assert_eq!(status_of(&not_json), 415, "`{not_json}`");

    let no_length = phone.post_with("/api/upload", "", &[], &["Content-Length"]);
    assert_eq!(status_of(&no_length), 411, "`{no_length}`");

    assert_eq!(phone.pending(B), 0);
}

#[test]
fn an_upload_spends_the_shared_action_budget() {
    let phone = Phone::with(Limits {
        action_burst: 2,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let chat = Phone::id(B);

    let first = phone.upload(&chat, "one.png", &png_bytes(32));
    assert_eq!(status_of(&first), 200, "`{first}`");
    let sent = phone.post(
        "/api/send",
        &format!(r#"{{"chat":"{chat}","text":"hola"}}"#),
    );
    assert_eq!(status_of(&sent), 200, "`{sent}`");
    phone.taken();

    // Both actions spent the one burst of two: the next upload is refused.
    let over = phone.upload(&chat, "two.png", &png_bytes(32));
    assert_eq!(status_of(&over), 429, "`{over}`");
    assert_eq!(body_of(&over), "too many actions at once");
    // The recording sink does not run the executor, so the first upload's image is
    // still pending; the refused upload added nothing.
    assert_eq!(phone.pending(B), 1);
}

// Keep the unused A constant referenced if future edits trim a test.
#[allow(dead_code)]
fn _a_is_open() -> &'static str {
    A
}
