//! The phone's saved sessions over real loopback sockets (phone-sessions S1, S2,
//! S3, S8): the list, the READ-ONLY transcript of one stored session, and the
//! workspace filter.
//!
//! Every request here is one a browser on the phone would write, and every
//! assertion is made where the phone really is: the status code, the JSON body,
//! and the file the answer was built from. The tailnet is the fake behind its
//! trait, the prefix lives in a scratch folder outside the worktree, the sessions
//! live in one too, and each server binds a port the operating system just said
//! was free.
//!
//! The three rules this file exists for. ONE: the phone never sees or sends a
//! path - a row carries an opaque id, and a path written where an id goes is the
//! bare 404 an unknown route is. TWO: an id the app's index does not hold is
//! refused before a file is touched. THREE: what a file answers is bounded and
//! honest - the tail the open thread draws, a cap that is never guessed past, and
//! the two states that say why there is nothing.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use gentle_app::{ChatId, Input, SessionItem};
use gentle_core::chat::SESSION_FILE_MAX_BYTES;
use gentle_desk_lib::bridge::{arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{
    LanguageView, PhoneChatDetailView, PhoneInboxView, PhoneSavedThreadView, PhoneSavedView,
    PhoneTranscriptStateView, PhoneWorkspaceView, MAX_PHONE_WORKSPACES, MAX_SAVED,
};
use gentle_desk_lib::phone::{
    workspace, Config, Files, Limits, SavedIndexView, SavedSession, ServeRead, ServeStatus,
    Service, Tailnet, Topic, ID_HEX_LEN,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

/// The header a page load and a fetch of this bridge both send.
const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

/// One running phone bridge over an app that really folds: the holder, the
/// server the switch would start, the secret, and the scratch store its sessions
/// live in.
struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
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
        // The session-file seam the Profile tab reads through, armed here with the
        // store this test owns: the phone's reader asks for exactly this.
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
        // The projection and the saved-session source the bridge arms at startup.
        arm_phone_live(&holder);
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        Self {
            holder,
            service,
            port,
            prefix,
            dir,
        }
    }

    fn store(&self) -> PathBuf {
        self.dir.path().join("sessions")
    }

    /// One session file inside the store, written with `text`.
    fn write(&self, project: &str, name: &str, text: &str) -> PathBuf {
        let folder = self.store().join(project);
        std::fs::create_dir_all(&folder).expect("the project folder");
        let path = folder.join(name);
        std::fs::write(&path, text).expect("the session file");
        path
    }

    /// The sessions the app lists, as [`Input::SessionsLoaded`] carries them.
    fn listed(&self, sessions: Vec<SessionItem>) {
        self.holder.fold_input(Input::SessionsLoaded(sessions));
    }

    /// Opens one of them on the computer, as the desktop's own intent does.
    fn open(&self, path: &Path) {
        let path = path.to_string_lossy().into_owned();
        self.holder
            .dispatch(gentle_desk_lib::contract::UiIntent::OpenChat {
                chat_id: path.clone(),
            });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(&path),
        });
    }

    /// One admitted `GET`, answered whole: the status and the body.
    fn get(&self, tail: &str) -> (u16, String) {
        let answer = ask(self.port, &request("GET", &self.path(tail), &HEADERS));
        (status_of(&answer), body_of(&answer).to_owned())
    }

    /// The same, into the contract's own shape.
    fn saved(&self, tail: &str) -> PhoneSavedView {
        let (status, body) = self.get(tail);
        assert_eq!(status, 200, "the saved list answers: {body}");
        serde_json::from_str(&body).expect("the list is the contract's own shape")
    }

    /// The newest page of one row's transcript, into the contract's own shape.
    fn transcript(&self, id: &str) -> PhoneSavedThreadView {
        self.transcript_from(id, 0)
    }

    /// One page of the transcript, `before` messages older than the newest.
    fn transcript_from(&self, id: &str, before: u32) -> PhoneSavedThreadView {
        let tail = if before == 0 {
            format!("/api/session?id={id}")
        } else {
            format!("/api/session?id={id}&before={before}")
        };
        let (status, body) = self.get(&tail);
        assert_eq!(status, 200, "the transcript answers: {body}");
        serde_json::from_str(&body).expect("the transcript is the contract's own shape")
    }

    /// The snapshot the phone's inbox stream carries now, built from the app's
    /// state exactly as the stream builds it.
    fn inbox(&self) -> PhoneInboxView {
        let body = self
            .holder
            .phone_snapshot(&Topic::Inbox)
            .expect("the inbox of an app with a chat open");
        serde_json::from_str(&body).expect("the inbox is the contract's own shape")
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    /// One admitted `POST`, with the evidence a change must carry (S3): without it
    /// the same-site layer refuses before any route is reached.
    fn post(&self, tail: &str, body: &str) -> String {
        let length = body.len().to_string();
        ask(
            self.port,
            &format!(
                "{}{body}",
                request(
                    "POST",
                    &self.path(tail),
                    &[
                        ("Host", DNS),
                        ("Tailscale-User-Login", OWNER),
                        ("Sec-Fetch-Site", "same-origin"),
                        ("Content-Type", "application/json"),
                        ("Content-Length", &length),
                    ],
                )
            ),
        )
    }
}

/// The chat id text of one stored session: the round trip the phone's routes make.
fn id_text(path: &Path) -> String {
    ChatId::of_session(&path.to_string_lossy())
        .as_str()
        .to_owned()
}

/// One stored session as the app's list holds it: `cwd` is the workspace it
/// belongs to.
fn session(path: &Path, title: &str, cwd: &str, modified_ms: u64) -> SessionItem {
    SessionItem {
        path: path.to_string_lossy().into_owned(),
        title: title.to_owned(),
        cwd: cwd.to_owned(),
        modified_ms,
        message_count: 3,
    }
}

/// One session-file line, as the session reader projects it.
fn line(text: &str) -> String {
    format!(
        "{{\"type\":\"message\",\"message\":{{\"role\":\"user\",\"content\":{}}}}}\n",
        serde_json::to_string(text).expect("a JSON string")
    )
}

/// A whole path written where an id goes, encoded the way the PWA's
/// `encodeURIComponent` would.
fn encoded(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Whether `text` holds any path separator, which nothing the phone carries may.
fn separated(text: &str) -> bool {
    text.contains('/') || text.contains('\\')
}

#[test]
fn the_saved_list_is_what_is_not_open_and_carries_no_path() {
    let phone = Phone::start();
    let first = phone.write("p", "first.jsonl", &line("hola"));
    let second = phone.write("p", "second.jsonl", &line("chau"));
    let open = phone.write("p", "open.jsonl", &line("abierta"));
    phone.listed(vec![
        session(
            &first,
            "Seguimos con gentle-desk",
            "/home/me/gentle-desk",
            1_000,
        ),
        session(&second, "Revisá la migración", "/home/me/curriculum", 2_000),
        session(&open, "La que está abierta", "/home/me/gentle-desk", 3_000),
    ]);
    phone.open(&open);

    let (status, body) = phone.get("/api/saved");
    assert_eq!(status, 200);
    let list: PhoneSavedView = serde_json::from_str(&body).expect("the contract's shape");
    assert_eq!(list.total, 2, "the open chat is not listed twice");
    assert_eq!(list.rows.len(), 2);
    assert_eq!(
        list.rows[0].title, "Revisá la migración",
        "most recent first"
    );
    assert_eq!(list.rows[1].title, "Seguimos con gentle-desk");
    assert_eq!(list.chrome.language, LanguageView::En);

    // No path of any kind, in any field, and no file name either.
    let store = phone.store().to_string_lossy().into_owned();
    assert!(!body.contains(&store), "the store path never travels");
    assert!(!body.contains(".jsonl"), "no file name travels");
    for row in &list.rows {
        assert_eq!(row.id.len(), ID_HEX_LEN);
        assert!(!separated(&row.id));
        assert!(!row.id.contains(".."));
        assert!(!separated(row.workspace.as_deref().unwrap_or_default()));
    }
    assert!(list.rows[0].age_ms.is_some(), "the age is the index's own");
}

#[test]
fn a_title_is_cut_as_the_sidebar_cuts_it() {
    let phone = Phone::start();
    let path = phone.write("p", "long.jsonl", &line("hola"));
    let long = "Un título larguísimo que no entra en la columna del sidebar";
    phone.listed(vec![session(&path, long, "/home/me/gentle-desk", 1_000)]);

    let list = phone.saved("/api/saved");
    let title = &list.rows[0].title;
    assert_ne!(title, long, "the row does not carry the whole title");
    assert_eq!(title.chars().count(), 33, "32 characters and the cut mark");
    assert!(title.ends_with('…'));
}

#[test]
fn the_rows_are_bounded_at_fifty_with_the_real_total() {
    let phone = Phone::start();
    let sessions: Vec<SessionItem> = (0..60)
        .map(|index| {
            let path = phone.write("p", &format!("s{index}.jsonl"), &line("hola"));
            session(
                &path,
                &format!("Sesión {index}"),
                "/home/me/gentle-desk",
                1_000 + index,
            )
        })
        .collect();
    phone.listed(sessions);

    let list = phone.saved("/api/saved");
    assert_eq!(list.rows.len(), MAX_SAVED);
    assert_eq!(list.total, 60);
    assert_eq!(list.rows[0].title, "Sesión 59", "most recent first");
}

#[test]
fn a_saved_session_reads_its_tail_without_starting_anything() {
    let phone = Phone::start();
    let mut text = String::new();
    for index in 0..55 {
        text.push_str(&line(&format!("mensaje {index}")));
    }
    let path = phone.write("p", "thread.jsonl", &text);
    phone.listed(vec![session(
        &path,
        "Hilo guardado",
        "/home/me/gentle-desk",
        1_000,
    )]);
    let id = phone.saved("/api/saved").rows[0].id.clone();

    let view = phone.transcript(&id);
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    assert_eq!(
        view.items.len(),
        50,
        "the same window the open thread draws"
    );
    assert!(view.more, "five older messages exist before this page");
    assert_eq!(view.chat.id, id);
    assert_eq!(view.chat.title, "Hilo guardado");
    // Nothing was started: the app still holds no chat for that session.
    assert!(phone.holder.phone_snapshot(&Topic::Chat(id)).is_none());
}

#[test]
fn an_older_page_continues_the_transcript_and_the_last_page_says_no_more() {
    // pwa-parity S4: a saved session is read in parts - the newest page first,
    // then older pages with `before = items already loaded`.
    let phone = Phone::start();
    let mut text = String::new();
    for index in 0..55 {
        text.push_str(&line(&format!("mensaje {index}")));
    }
    let path = phone.write("p", "thread.jsonl", &text);
    phone.listed(vec![session(
        &path,
        "Hilo guardado",
        "/home/me/gentle-desk",
        1_000,
    )]);
    let id = phone.saved("/api/saved").rows[0].id.clone();

    let newest = phone.transcript(&id);
    assert_eq!(newest.items.len(), 50);
    assert!(newest.more);

    let older = phone.transcript_from(&id, 50);
    assert_eq!(older.items.len(), 5, "the rest of the file");
    assert!(!older.more, "the oldest page has nothing before it");
    let first = match older.items.first().expect("the oldest row") {
        gentle_desk_lib::contract::ChatItemView::Message(message) => message,
        other => panic!("a file row is a message: {other:?}"),
    };
    assert_eq!(first.text, "mensaje 0", "the page is oldest first");

    let past = phone.transcript_from(&id, 55);
    assert!(
        past.items.is_empty(),
        "an offset past the end draws nothing"
    );
    assert!(!past.more);
}

#[test]
fn a_file_past_the_cap_reads_its_pages_and_a_missing_file_says_unreadable() {
    // pwa-parity S4: past the whole-file cap the session is no dead end - its
    // newest page is read from the end of the file and older pages follow.
    let phone = Phone::start();
    let mut text = String::new();
    let mut count = 0u64;
    while text.len() <= SESSION_FILE_MAX_BYTES {
        text.push_str(&line(&format!("{}-{count}", "x".repeat(2000))));
        count += 1;
    }
    let huge = phone.write("p", "huge.jsonl", &text);
    let gone = phone.store().join("p").join("gone.jsonl");
    phone.listed(vec![
        session(&huge, "Enorme", "/home/me/gentle-desk", 2_000),
        session(&gone, "Borrada", "/home/me/gentle-desk", 1_000),
    ]);
    let list = phone.saved("/api/saved");

    let long = phone.transcript(&list.rows[0].id);
    assert_eq!(long.state, PhoneTranscriptStateView::Ready);
    assert_eq!(long.items.len(), MAX_SAVED, "one bounded page");
    assert!(long.more, "older pages are still there to ask for");

    let unreadable = phone.transcript(&list.rows[1].id);
    assert_eq!(unreadable.state, PhoneTranscriptStateView::Unreadable);
    assert!(unreadable.items.is_empty());
}

#[test]
fn a_malformed_before_is_the_bare_404() {
    let phone = Phone::start();
    let path = phone.write("p", "thread.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Hilo", "/home/me/gentle-desk", 1_000)]);
    let id = phone.saved("/api/saved").rows[0].id.clone();

    for tail in [
        format!("/api/session?id={id}&before=abc"),
        format!("/api/session?id={id}&before=-1"),
        format!("/api/session?id={id}&before="),
        format!("/api/session?id={id}&before=%2050"),
        format!("/api/session?id={id}&before=50&before=60"),
    ] {
        let (status, body) = phone.get(&tail);
        assert_eq!(status, 404, "`{tail}`: `{body}`");
        assert_eq!(body, "not found");
    }
}

#[test]
fn an_unknown_id_and_a_path_written_where_an_id_goes_are_both_a_404() {
    let phone = Phone::start();
    let path = phone.write("p", "real.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Real", "/home/me/gentle-desk", 1_000)]);
    let known = phone.saved("/api/saved").rows[0].id.clone();

    // A name of the right shape this run never issued.
    let unknown = "0".repeat(ID_HEX_LEN);
    assert_ne!(unknown, known);
    for value in [
        unknown.clone(),
        encoded(&path.to_string_lossy()),
        encoded(&format!(
            "{}/../real.jsonl",
            phone.store().join("p").to_string_lossy()
        )),
        encoded(".."),
        encoded(&phone.store().to_string_lossy()),
    ] {
        let (status, body) = phone.get(&format!("/api/session?id={value}"));
        assert_eq!(status, 404, "`{value}` is not an id");
        assert_eq!(body, "not found", "the same bare 404 an unknown route is");
    }
    // The real one still answers, so the refusals above are about the value.
    assert_eq!(
        phone.transcript(&known).state,
        PhoneTranscriptStateView::Ready
    );
}

#[test]
fn an_unknown_name_is_refused_before_a_file_is_touched() {
    // The seams are installed here, over the real routes: the index names one
    // session and the reader counts every file it is asked for, so "nothing was
    // read" is a number and not a hope.
    let phone = Phone::start();
    let path = phone.write("p", "counted.jsonl", &line("hola"));
    let opens = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&opens);
    let store = phone.store();
    let index_path = path.to_string_lossy().into_owned();
    phone
        .service
        .saved()
        .arm_index(Arc::new(move || SavedIndexView {
            sessions: vec![SavedSession {
                path: index_path.clone(),
                title: "Contada".to_owned(),
                workspace: Some("gentle-desk".to_owned()),
                workspace_key: Some("home/me/gentle-desk".to_owned()),
                modified_ms: 1_000,
                message_count: 1,
            }],
            language: gentle_core::i18n::Language::En,
        }));
    // The counted seam is the OPENER (A1): one read opens its file once and
    // measures and reads that same handle, so the opener's count is the read count.
    phone.service.saved().arm_files(Arc::new(move || {
        let counter = Arc::clone(&counter);
        let store = store.clone();
        Some(Files {
            store,
            open: Arc::new(move |path: &Path| {
                counter.fetch_add(1, Ordering::SeqCst);
                std::fs::File::open(path)
                    .map(Some)
                    .map_err(|error| error.to_string())
            }),
        })
    }));

    let list = phone.saved("/api/saved");
    assert_eq!(opens.load(Ordering::SeqCst), 0, "listing opens no file");
    let unknown = "1".repeat(ID_HEX_LEN);
    let (status, _body) = phone.get(&format!("/api/session?id={unknown}"));
    assert_eq!(status, 404);
    assert_eq!(
        opens.load(Ordering::SeqCst),
        0,
        "an unknown id opens no file at all"
    );
    // The name the index does hold opens exactly one file, once.
    assert_eq!(
        phone.transcript(&list.rows[0].id).state,
        PhoneTranscriptStateView::Ready
    );
    assert_eq!(opens.load(Ordering::SeqCst), 1);
}

#[test]
fn a_session_the_desktop_opens_leaves_the_saved_list_and_its_name_dies() {
    let phone = Phone::start();
    let path = phone.write("p", "leaving.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Se va", "/home/me/gentle-desk", 1_000)]);
    let id = phone.saved("/api/saved").rows[0].id.clone();
    assert_eq!(phone.transcript(&id).state, PhoneTranscriptStateView::Ready);

    phone.open(&path);
    let list = phone.saved("/api/saved");
    assert_eq!(list.total, 0, "the open chat keeps its own card");
    assert!(list.rows.is_empty());
    let (status, _body) = phone.get(&format!("/api/session?id={id}"));
    assert_eq!(status, 404, "the name of a session that left is gone");
}

#[test]
fn the_workspace_chips_name_the_saved_sessions_of_each_folder() {
    let phone = Phone::start();
    let mut sessions = Vec::new();
    for index in 0..3 {
        let path = phone.write("a", &format!("a{index}.jsonl"), &line("hola"));
        sessions.push(session(
            &path,
            &format!("A {index}"),
            "/home/me/gentle-desk",
            1_000 + index,
        ));
    }
    for index in 0..2 {
        let path = phone.write("b", &format!("b{index}.jsonl"), &line("chau"));
        sessions.push(session(
            &path,
            &format!("B {index}"),
            "/home/me/curriculum",
            2_000 + index,
        ));
    }
    phone.listed(sessions);

    let list = phone.saved("/api/saved");
    assert_eq!(list.total, 5);
    let chips = &list.workspaces;
    assert_eq!(chips.len(), 2, "one chip per workspace with saved sessions");
    // Most recent first: `b` moved last.
    assert_eq!(chips[0].label, "curriculum");
    assert_eq!(chips[0].count, 2);
    assert_eq!(chips[1].label, "gentle-desk");
    assert_eq!(chips[1].count, 3);
    for chip in chips {
        assert!(workspace::id_shaped(&chip.id), "an opaque id: {}", chip.id);
        assert!(!separated(&chip.label));
    }
    assert_ne!(chips[0].id, chips[1].id);

    // The filter reaches the server: one workspace's own sessions, its own total.
    let filtered = phone.saved(&format!("/api/saved?workspace={}", chips[1].id));
    assert_eq!(filtered.total, 3);
    assert_eq!(filtered.rows.len(), 3);
    assert!(filtered
        .rows
        .iter()
        .all(|row| row.workspace.as_deref() == Some("gentle-desk")));
    assert_eq!(
        filtered.workspaces, *chips,
        "a filtered list keeps the chips it answered with"
    );

    // The other workspace, by its own id.
    let other = phone.saved(&format!("/api/saved?workspace={}", chips[0].id));
    assert_eq!(other.total, 2);
    assert!(other
        .rows
        .iter()
        .all(|row| row.workspace.as_deref() == Some("curriculum")));
}

#[test]
fn a_filtered_list_is_still_bounded_and_counted_for_its_workspace() {
    let phone = Phone::start();
    let mut sessions = Vec::new();
    for index in 0..60 {
        let path = phone.write("a", &format!("a{index}.jsonl"), &line("hola"));
        sessions.push(session(
            &path,
            &format!("A {index}"),
            "/home/me/gentle-desk",
            1_000 + index,
        ));
    }
    let elsewhere = phone.write("b", "b.jsonl", &line("chau"));
    sessions.push(session(&elsewhere, "B", "/home/me/curriculum", 9_000));
    phone.listed(sessions);

    let chips = phone.saved("/api/saved").workspaces;
    let a = chips
        .iter()
        .find(|chip| chip.label == "gentle-desk")
        .expect("the workspace of sixty sessions");
    assert_eq!(a.count, 60, "the chip counts what it filters");
    let filtered = phone.saved(&format!("/api/saved?workspace={}", a.id));
    assert_eq!(filtered.rows.len(), MAX_SAVED);
    assert_eq!(filtered.total, 60, "the real total for that filter");
}

#[test]
fn two_workspaces_with_the_same_folder_name_are_two_chips() {
    let phone = Phone::start();
    let left = phone.write("l", "left.jsonl", &line("izquierda"));
    let right = phone.write("r", "right.jsonl", &line("derecha"));
    phone.listed(vec![
        session(&left, "Izquierda", "/home/me/work/gentle-desk", 1_000),
        session(&right, "Derecha", "/home/me/copy/gentle-desk", 2_000),
    ]);

    let list = phone.saved("/api/saved");
    assert_eq!(list.workspaces.len(), 2, "same name, two workspaces");
    let [newer, older] = &list.workspaces[..] else {
        panic!("two chips");
    };
    assert_ne!(newer.id, older.id, "same name, two ids");
    assert_ne!(
        newer.label, older.label,
        "same name, distinguishable labels"
    );
    // The app's own rule extends the repeated name with the parent segment, and
    // the phone writes it without a separator.
    assert_eq!(newer.label, "copy · gentle-desk");
    assert_eq!(older.label, "work · gentle-desk");
    for chip in [newer, older] {
        assert!(!separated(&chip.label), "`{}` carries no path", chip.label);
    }

    let filtered = phone.saved(&format!("/api/saved?workspace={}", newer.id));
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.rows[0].title, "Derecha");
    assert_eq!(
        filtered.rows[0].workspace.as_deref(),
        Some("copy · gentle-desk")
    );
}

#[test]
fn an_unknown_workspace_id_answers_an_empty_list_and_a_path_is_refused() {
    let phone = Phone::start();
    let path = phone.write("p", "one.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Una", "/home/me/gentle-desk", 1_000)]);

    // A well-shaped id this list does not hold: the truth is that there is
    // nothing to show, and the chips still come back so the PWA can refresh them.
    let unknown = "f".repeat(workspace::WORKSPACE_ID_HEX);
    let empty: PhoneSavedView =
        serde_json::from_str(&phone.get(&format!("/api/saved?workspace={unknown}")).1)
            .expect("the contract's shape");
    assert_eq!(empty.total, 0);
    assert!(empty.rows.is_empty());
    assert_eq!(
        empty.workspaces.len(),
        1,
        "the chips are still the real ones"
    );

    // A value that is not an id at all is the bare 404: no path, no `..`, no empty
    // value is silently read as "no filter".
    for value in [
        encoded("/home/me/gentle-desk"),
        encoded(".."),
        encoded(&format!("{}/../p", phone.store().to_string_lossy())),
        String::new(),
        "xyz".to_owned(),
        "0".repeat(workspace::WORKSPACE_ID_HEX + 1),
    ] {
        let (status, body) = phone.get(&format!("/api/saved?workspace={value}"));
        assert_eq!(status, 404, "`{value}` is not a workspace id");
        assert_eq!(body, "not found");
    }
}

#[test]
fn a_workspace_id_is_never_a_path_or_a_separator() {
    let phone = Phone::start();
    let path = phone.write("p", "one.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Una", "/home/me/gentle-desk", 1_000)]);
    let (status, body) = phone.get("/api/saved");
    assert_eq!(status, 200);
    let store = phone.store().to_string_lossy().into_owned();
    assert!(!body.contains(&store));
    assert!(!body.contains(".jsonl"));
    let list: PhoneSavedView = serde_json::from_str(&body).expect("the contract");
    for chip in &list.workspaces {
        assert!(!chip.id.contains('/'));
        assert!(!chip.id.contains('\\'));
        assert!(!chip.id.contains('.'));
        assert!(!separated(&chip.label));
    }
}

#[test]
fn an_open_chat_carries_the_same_workspace_id_as_its_chip() {
    let phone = Phone::start();
    let two = phone.write("p2", "two.jsonl", &line("dos"));
    let one = phone.write("p", "one.jsonl", &line("uno"));
    phone.listed(vec![
        session(&two, "Dos", "/home/me/curriculum", 2_000),
        session(&one, "Una", "/home/me/gentle-desk", 1_000),
    ]);
    phone.open(&two);

    // The saved list names the folder of the session that is still stored...
    let list = phone.saved("/api/saved");
    let chip = list
        .workspaces
        .iter()
        .find(|chip| chip.label == "gentle-desk")
        .expect("one chip for the not-open session");
    assert_eq!(chip.count, 1);
    // ...and the open chat's card names its own folder by the same kind of id, so
    // the PWA can filter the cards it already draws.
    let inbox = phone.inbox();
    let card = inbox
        .chats
        .iter()
        .find(|row| row.title == "Dos")
        .expect("the open chat");
    let carried = card.workspace_id.as_deref().expect("an id, not a path");
    assert!(workspace::id_shaped(carried));
    assert_ne!(
        carried, chip.id,
        "two folders, two ids - the card and the chip are different workspaces"
    );
    // The id is the app's own workspace key, hashed: the same one the chip of that
    // folder would carry.
    assert_eq!(carried, workspace::id_of("home/me/curriculum").unwrap());
    assert_eq!(chip.id, workspace::id_of("home/me/gentle-desk").unwrap());
}

#[test]
fn the_saved_routes_are_under_the_same_admission() {
    let phone = Phone::start();
    let path = phone.write("p", "one.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Una", "/home/me/gentle-desk", 1_000)]);

    // Without the secret in the path: the same bare 404 an unknown route is.
    let answer = ask(phone.port, &request("GET", "/api/saved", &HEADERS));
    assert_eq!(status_of(&answer), 404);

    // A `POST` of a reading route: the method, and nothing read.
    assert_eq!(status_of(&phone.post("/api/saved", "{}")), 405);
    assert_eq!(status_of(&phone.post("/api/session?id=x", "{}")), 405);

    // An unknown route is still the bare 404, whatever the method.
    assert_eq!(phone.get("/api/nope").0, 404);
    assert_eq!(status_of(&phone.post("/api/nope", "{}")), 404);
    // No id at all is not a session.
    assert_eq!(phone.get("/api/session").0, 404);

    // Another machine's `Host` never reaches a route, the new ones included.
    let answer = ask(
        phone.port,
        &request(
            "GET",
            &phone.path("/api/saved"),
            &[
                ("Host", "evil.example.com"),
                ("Tailscale-User-Login", OWNER),
            ],
        ),
    );
    assert_eq!(status_of(&answer), 403);
}

#[test]
fn the_chips_are_bounded_and_most_recent_first() {
    let phone = Phone::start();
    let mut sessions = Vec::new();
    for index in 0..(MAX_PHONE_WORKSPACES + 4) {
        let folder = format!("w{index}");
        let path = phone.write(&folder, "one.jsonl", &line("hola"));
        sessions.push(session(
            &path,
            &format!("Sesión {index}"),
            &format!("/home/me/{folder}"),
            1_000 + index as u64,
        ));
    }
    phone.listed(sessions);

    let list: PhoneSavedView = serde_json::from_str(&phone.get("/api/saved").1).expect("shape");
    assert_eq!(list.workspaces.len(), MAX_PHONE_WORKSPACES);
    assert_eq!(
        list.workspaces[0].label,
        format!("w{}", MAX_PHONE_WORKSPACES + 3),
        "the newest workspace first"
    );
    assert_eq!(
        list.total,
        MAX_PHONE_WORKSPACES as u32 + 4,
        "the rows are not capped"
    );
}

/// The chips a detail view of an open chat carries: the PWA filters the cards it
/// already draws by `workspace_id`, so both routes must name one folder one way.
#[test]
fn a_chat_detail_carries_the_workspace_id_of_its_folder() {
    let phone = Phone::start();
    let path = phone.write("p", "detail.jsonl", &line("hola"));
    phone.listed(vec![session(
        &path,
        "Detalle",
        "/home/me/gentle-desk",
        1_000,
    )]);
    phone.open(&path);

    let body = phone
        .holder
        .phone_snapshot(&Topic::Chat(id_text(&path)))
        .expect("the open chat's own snapshot");
    let detail: PhoneChatDetailView = serde_json::from_str(&body).expect("the contract's shape");
    assert_eq!(
        detail.chat.workspace_id.as_deref(),
        workspace::id_of("home/me/gentle-desk").as_deref(),
        "the same id the chips carry"
    );
    assert_eq!(detail.chat.workspace.as_deref(), Some("gentle-desk"));
}

/// A chip nobody's workspace answers is not an id: the help the contract carries
/// is that a workspace id is exactly `WORKSPACE_ID_HEX` hex characters.
#[test]
fn a_workspace_chip_is_a_bounded_row_of_the_contract() {
    let phone = Phone::start();
    let path = phone.write("p", "one.jsonl", &line("hola"));
    phone.listed(vec![session(&path, "Una", "/home/me/gentle-desk", 1_000)]);
    let list = phone.saved("/api/saved");
    let rows: &Vec<PhoneWorkspaceView> = &list.workspaces;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].count, 1);
    assert_eq!(rows[0].id.len(), workspace::WORKSPACE_ID_HEX);
}

// ------------------------------------------- paging and search (pwa-parity S3)

#[test]
fn the_next_page_picks_up_where_the_first_one_stopped() {
    let phone = Phone::start();
    let sessions: Vec<SessionItem> = (0..60)
        .map(|index| {
            let path = phone.write("p", &format!("s{index}.jsonl"), &line("hola"));
            session(
                &path,
                &format!("Sesion {index}"),
                "/home/me/gentle-desk",
                1_000 + index,
            )
        })
        .collect();
    phone.listed(sessions);

    let first = phone.saved("/api/saved");
    let second = phone.saved("/api/saved?offset=50");

    assert_eq!(first.rows.len(), MAX_SAVED);
    assert_eq!(second.rows.len(), 10);
    assert_eq!(second.total, 60, "the real total travels with every page");
    assert_eq!(
        second.rows[0].title, "Sesion 9",
        "the page after the first 50"
    );
    assert_eq!(second.rows[9].title, "Sesion 0");
    let ids: std::collections::HashSet<&str> =
        first.rows.iter().map(|row| row.id.as_str()).collect();
    assert!(
        second.rows.iter().all(|row| !ids.contains(row.id.as_str())),
        "no row is drawn twice across the two pages"
    );
}

#[test]
fn an_offset_past_the_end_answers_no_rows_and_the_real_total() {
    let phone = Phone::start();
    let sessions: Vec<SessionItem> = (0..3)
        .map(|index| {
            let path = phone.write("p", &format!("s{index}.jsonl"), &line("hola"));
            session(
                &path,
                &format!("Sesion {index}"),
                "/home/me/gentle-desk",
                1_000 + index,
            )
        })
        .collect();
    phone.listed(sessions);

    let past = phone.saved("/api/saved?offset=50");
    assert!(past.rows.is_empty());
    assert_eq!(past.total, 3);
}

#[test]
fn the_search_matches_every_stored_session_across_case_accents_and_workspaces() {
    let phone = Phone::start();
    // 50 newer sessions the search must NOT be limited to, then three older ones.
    let mut sessions: Vec<SessionItem> = (0..50)
        .map(|index| {
            let path = phone.write("p", &format!("s{index}.jsonl"), &line("hola"));
            session(
                &path,
                &format!("Reciente {index}"),
                "/home/me/gentle-desk",
                2_000 + index,
            )
        })
        .collect();
    let wallpaper = phone.write("p", "wallpaper.jsonl", &line("vieja"));
    sessions.push(session(
        &wallpaper,
        "Wallpaper Scarlet",
        "/home/me/gentle-desk",
        1_001,
    ));
    let job = phone.write("q", "job.jsonl", &line("vieja"));
    sessions.push(session(
        &job,
        "Postulaciones trabajo",
        "/home/me/curriculum",
        1_002,
    ));
    let deleg = phone.write("q", "deleg.jsonl", &line("vieja"));
    sessions.push(session(
        &deleg,
        "Deleg\u{e1} la tarea",
        "/home/me/curriculum",
        1_003,
    ));
    phone.listed(sessions);

    // Past the first 50 rows in recency, and case-insensitive.
    let found = phone.saved("/api/saved?q=WALLPAPER");
    assert_eq!(found.total, 1);
    assert_eq!(found.rows[0].title, "Wallpaper Scarlet");

    // Accent-insensitive: "delega" finds "Deleg\u{e1}".
    let accent = phone.saved("/api/saved?q=delega");
    assert_eq!(accent.total, 1);
    assert_eq!(accent.rows[0].title, "Deleg\u{e1} la tarea");

    // Every word must match: the title and the workspace label are the key.
    let both = phone.saved("/api/saved?q=wallpaper%20gentle-desk");
    assert_eq!(both.total, 1, "title word and workspace word together");

    // The search and the workspace filter narrow together.
    let chips = phone.saved("/api/saved").workspaces;
    let curriculum = chips
        .iter()
        .find(|chip| chip.label == "curriculum")
        .expect("the curriculum chip");
    let scoped = phone.saved(&format!("/api/saved?workspace={}&q=delega", curriculum.id));
    assert_eq!(scoped.total, 1);
    let none = phone.saved(&format!(
        "/api/saved?workspace={}&q=wallpaper",
        curriculum.id
    ));
    assert_eq!(none.total, 0);
    assert!(none.rows.is_empty());
}

#[test]
fn a_malformed_saved_query_is_the_bare_404() {
    let phone = Phone::start();
    let path = phone.write("p", "s0.jsonl", &line("hola"));
    phone.listed(vec![session(
        &path,
        "Sesion 0",
        "/home/me/gentle-desk",
        1_000,
    )]);
    let long = "a".repeat(201);
    for tail in [
        "/api/saved?offset=-1".to_owned(),
        "/api/saved?offset=abc".to_owned(),
        "/api/saved?offset=".to_owned(),
        "/api/saved?offset=50&offset=60".to_owned(),
        "/api/saved?offset=99999999999999999999".to_owned(),
        "/api/saved?q=".to_owned(),
        "/api/saved?q=%20%20".to_owned(),
        "/api/saved?q=a%00b".to_owned(),
        format!("/api/saved?q={long}"),
        "/api/saved?workspace=".to_owned(),
        // The value arrives untrimmed: a space or a tab at an edge is refused,
        // never swallowed by a trim (verification finding B1).
        "/api/saved?offset=%2050".to_owned(),
        "/api/saved?offset=%0950".to_owned(),
        "/api/saved?offset=50%20".to_owned(),
        "/api/saved?q=%09alpha".to_owned(),
        "/api/saved?q=alpha%09".to_owned(),
        "/api/saved?q=%0Aalpha".to_owned(),
        "/api/saved?q=alpha%0A".to_owned(),
        "/api/saved?q=%0Dalpha".to_owned(),
        "/api/saved?q=alpha%0D".to_owned(),
        "/api/saved?q=%0Calpha".to_owned(),
        "/api/saved?q=%C2%85alpha".to_owned(),
        "/api/saved?q=%09%0Aalpha%0D".to_owned(),
        "/api/saved?offset=50%09".to_owned(),
        "/api/saved?offset=%0A50".to_owned(),
        "/api/saved?offset=50%0A".to_owned(),
        "/api/saved?offset=%2B50".to_owned(),
        "/api/saved?offset=1e3".to_owned(),
        "/api/saved?offset=500001".to_owned(),
        "/api/saved?q=%0Balpha".to_owned(),
        "/api/saved?q=alpha%0B".to_owned(),
        "/api/saved?q=alpha%0C".to_owned(),
        "/api/saved?q=alpha%C2%85".to_owned(),
        "/api/saved?q=al%09pha".to_owned(),
        "/api/saved?q=al%0Apha".to_owned(),
        "/api/saved?q=%7Falpha".to_owned(),
        "/api/saved?q=alpha&q=alpha".to_owned(),
        "/api/saved?q=%ZZ".to_owned(),
        "/api/saved?q=%C2".to_owned(),
    ] {
        let (status, body) = phone.get(&tail);
        assert_eq!(status, 404, "`{tail}`: `{body}`");
        assert_eq!(body, "not found");
    }
}

#[test]
fn the_saved_query_boundaries_are_accepted_and_a_refusal_touches_nothing() {
    let phone = Phone::start();
    let path = phone.write("p", "s0.jsonl", &line("hola"));
    phone.listed(vec![session(
        &path,
        "Alpha 0",
        "/home/me/gentle-desk",
        1_000,
    )]);
    let past = phone.saved("/api/saved?offset=500000");
    assert!(past.rows.is_empty());
    assert_eq!(
        past.total, 1,
        "an offset past the end still carries the real total"
    );
    for (tail, total) in [
        (format!("/api/saved?q={}", "a".repeat(200)), 0),
        ("/api/saved?q=%20alpha%20".to_owned(), 1),
    ] {
        let (status, body) = phone.get(&tail);
        assert_eq!(status, 200, "`{tail}`: `{body}`");
        let view: PhoneSavedView = serde_json::from_str(&body).expect("shape");
        assert_eq!(view.total, total, "`{tail}`");
    }
    let before = std::fs::read(&path).expect("the session file");
    let (status, body) = phone.get("/api/saved?q=%09alpha");
    assert_eq!(status, 404);
    assert_eq!(body, "not found");
    assert_eq!(std::fs::read(&path).expect("the session file"), before);
}

// --------------------------------------------- paged transcript probes (S4)

fn t4_rows(view: &PhoneSavedThreadView) -> Vec<(String, String)> {
    view.items
        .iter()
        .map(|item| match item {
            gentle_desk_lib::contract::ChatItemView::Message(message) => {
                (message.id.clone(), message.text.clone())
            }
            other => panic!("not a message: {other:?}"),
        })
        .collect()
}

fn t4_texts(view: &PhoneSavedThreadView) -> Vec<String> {
    t4_rows(view).into_iter().map(|(_, text)| text).collect()
}

fn t4_one(phone: &Phone, name: &str, bytes: &[u8]) -> String {
    let folder = phone.store().join("p");
    std::fs::create_dir_all(&folder).expect("the folder");
    let path = folder.join(name);
    std::fs::write(&path, bytes).expect("the session file");
    phone.listed(vec![session(&path, "T4", "/home/me/gentle-desk", 1_000)]);
    phone.saved("/api/saved").rows[0].id.clone()
}

#[test]
fn t4_saved_page_boundaries_and_stable_ids() {
    let phone = Phone::start();
    for count in [0usize, 1, 50, 51, 100] {
        let mut text = String::from("{\"type\":\"session\",\"version\":1}\n");
        for index in 0..count {
            text.push_str(&line(&format!("m{index}")));
        }
        let id = t4_one(&phone, &format!("c{count}.jsonl"), text.as_bytes());
        let base = phone.transcript_from(&id, 0);
        let newest: Vec<String> = if count > 50 {
            (count - 50..count).map(|i| format!("m{i}")).collect()
        } else {
            (0..count).map(|i| format!("m{i}")).collect()
        };
        assert_eq!(t4_texts(&base), newest, "count {count}");
        assert_eq!(base.more, count > 50, "count {count}");
        let older = phone.transcript_from(&id, 50);
        if count > 50 {
            assert_eq!(
                t4_texts(&older),
                (0..count - 50).map(|i| format!("m{i}")).collect::<Vec<_>>()
            );
            assert!(!older.more);
        } else {
            assert!(older.items.is_empty() && !older.more);
        }
        assert!(!phone.transcript_from(&id, count as u32).more);
        assert!(t4_texts(&phone.transcript_from(&id, (count + 5) as u32)).is_empty());
    }
    let mut text = String::new();
    for index in 0..100 {
        text.push_str(&line(&format!("m{index}")));
    }
    let id = t4_one(&phone, "hundred.jsonl", text.as_bytes());
    let a = t4_rows(&phone.transcript_from(&id, 0));
    let b = t4_rows(&phone.transcript_from(&id, 50));
    assert_eq!(a, t4_rows(&phone.transcript_from(&id, 0)));
    let mut ids: Vec<_> = a.iter().chain(b.iter()).map(|(id, _)| id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 100);
    assert!(a
        .iter()
        .chain(b.iter())
        .all(|(id, _)| id.starts_with("prov-r")));
}

#[test]
fn t4_saved_shapes_crossing_crlf_skips_and_over_cap() {
    let phone = Phone::start();
    // A line crossing the 64 KiB window boundary; CRLF; invalid/blank/non-UTF-8;
    // no trailing newline.
    let header = "{\"type\":\"session\",\"version\":1}\r\n";
    let m0 = line("m0").trim_end_matches('\n').to_owned() + "\r\n";
    let target = line("boundary-target");
    let invalid = "not json at all\n";
    let blank = "\n";
    let non_utf8: &[u8] = b"\xff\xfe\n";
    let last = "{\"type\":\"message\",\"message\":{\"role\":\"assistant\",\"content\":\"last\"}}";
    let fixed = invalid.len() + blank.len() + non_utf8.len() + last.len();
    let filler = format!("{}\n", "x".repeat(65531 - fixed - 1));
    let mut bytes = Vec::new();
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(m0.as_bytes());
    bytes.extend_from_slice(target.as_bytes());
    bytes.extend_from_slice(filler.as_bytes());
    bytes.extend_from_slice(invalid.as_bytes());
    bytes.extend_from_slice(blank.as_bytes());
    bytes.extend_from_slice(non_utf8);
    bytes.extend_from_slice(last.as_bytes());
    let id = t4_one(&phone, "shapes.jsonl", &bytes);
    let view = phone.transcript_from(&id, 0);
    assert_eq!(t4_texts(&view), ["m0", "boundary-target", "last"]);
    assert_eq!(
        t4_rows(&view)
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        ["prov-r2", "prov-r1", "prov-r0"]
    );
    assert!(!view.more);

    // A >1 MiB line is skipped whole - and so is a padded one whose leftover
    // prefix would parse as a message on its own (the whole line goes, not just
    // the bytes past the bound).
    let mut text = line("m0");
    text.push_str(&line(&format!("GIANT-{}", "G".repeat(1_200_000))));
    text.push_str(&line("m1"));
    let id = t4_one(&phone, "giant.jsonl", text.as_bytes());
    assert_eq!(t4_texts(&phone.transcript_from(&id, 0)), ["m0", "m1"]);
    let mut padded = line("m0");
    padded.push_str("{\"type\":\"message\",\"message\":{\"role\":\"user\",\"content\":\"GHOST\"}}");
    padded.push_str(&" ".repeat(2_500_000));
    padded.push('\n');
    padded.push_str(&line("m1"));
    let id = t4_one(&phone, "padded.jsonl", padded.as_bytes());
    assert_eq!(t4_texts(&phone.transcript_from(&id, 0)), ["m0", "m1"]);

    // Past 8 MiB: newest and older pages answer.
    let mut text = String::new();
    let mut count = 0usize;
    while text.len() <= SESSION_FILE_MAX_BYTES {
        text.push_str(&line(&format!("m{count}-{}", "x".repeat(1900))));
        count += 1;
    }
    let id = t4_one(&phone, "huge.jsonl", text.as_bytes());
    let newest = phone.transcript_from(&id, 0);
    assert_eq!(newest.items.len(), 50);
    assert!(newest.more);
    let texts = t4_texts(&newest);
    assert!(texts[0].starts_with(&format!("m{}-", count - 50)));
    let older = phone.transcript_from(&id, 50);
    let texts = t4_texts(&older);
    assert!(texts[0].starts_with(&format!("m{}-", count - 100)));
    assert!(older.more);
    let last = phone.transcript_from(&id, (count - 50) as u32);
    assert!(!last.more && t4_texts(&last)[0].starts_with("m0-"));
}

#[test]
fn t4_before_is_strict_and_refused_requests_open_nothing() {
    let phone = Phone::start();
    let path = phone.write("p", "one.jsonl", &line("hola"));
    let path_text = path.to_string_lossy().into_owned();
    let opens = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&opens);
    let store = phone.store();
    phone
        .service
        .saved()
        .arm_index(Arc::new(move || SavedIndexView {
            sessions: vec![SavedSession {
                path: path_text.clone(),
                title: "C".into(),
                workspace: Some("gentle-desk".into()),
                workspace_key: Some("home/me/gentle-desk".into()),
                modified_ms: 1_000,
                message_count: 1,
            }],
            language: gentle_core::i18n::Language::En,
        }));
    phone.service.saved().arm_files(Arc::new(move || {
        let counter = Arc::clone(&counter);
        let store = store.clone();
        Some(Files {
            store,
            open: Arc::new(move |path: &Path| {
                counter.fetch_add(1, Ordering::SeqCst);
                std::fs::File::open(path)
                    .map(Some)
                    .map_err(|e| e.to_string())
            }),
        })
    }));
    let id = phone.saved("/api/saved").rows[0].id.clone();
    assert_eq!(opens.load(Ordering::SeqCst), 0);
    assert_eq!(
        phone.transcript_from(&id, 0).state,
        PhoneTranscriptStateView::Ready
    );
    assert_eq!(opens.load(Ordering::SeqCst), 1);
    assert!(!phone.transcript_from(&id, 500_000).more);
    let opened = opens.load(Ordering::SeqCst);
    for value in [
        "abc", "-1", "+1", "", "1e3", "50.0", "%2050", "%0950", "50%20", "50%0A", "500001",
    ] {
        let (status, body) = phone.get(&format!("/api/session?id={id}&before={value}"));
        assert_eq!(
            (status, body.as_str()),
            (404, "not found"),
            "before={value}"
        );
    }
    for tail in [
        format!("/api/session?id={id}&before=50&before=60"),
        format!("/api/session?id={}&before=0", "0".repeat(ID_HEX_LEN)),
    ] {
        let (status, body) = phone.get(&tail);
        assert_eq!((status, body.as_str()), (404, "not found"));
    }
    assert_eq!(
        opens.load(Ordering::SeqCst),
        opened,
        "refused requests open nothing"
    );
    assert_eq!(
        status_of(&phone.post(&format!("/api/session?id={id}&before=0"), "{}")),
        405
    );
}
