//! The independent security verifier's probes for phone-sessions T1, landed beside
//! the committed suite: the cases `--test phone_saved` does not already cover.
//!
//! - the read slot is released after a request times out and the worker lives on;
//! - a Windows JUNCTION pointing out of the store is refused;
//! - hardlinks: one inside the store that points outside it (the ACCEPTED residual,
//!   pinned), and a swap between the OPEN and the read (the window A1 closed);
//! - duplicate/empty/malformed query params over the real socket;
//! - no path and no opener error text in any answer;
//! - an id issued by a PREVIOUS run never resolves;
//! - looping GETs never leak read slots;
//! - the two new routes sit behind the owner check and the secret prefix.
//!
//! Adapted to the worktree's seams after T1's hardening (A1): the seam the saved
//! reader takes is now an OPENER - `Files { open, store }`, one `File` per read that
//! is measured and then read - so every probe here hands over a handle instead of
//! text, and the two counts that used to be "reads" are "opens". The swap probe is
//! re-based on that seam: it pins what the fix changed (a swap after the open cannot
//! change what is read) instead of what the old seam allowed.
//!
//! Runtime: ~16 s total (the one slow test); hardlink/junction probes degrade to a
//! printed `UNVERIFIED PROBE: ...` where the platform refuses link creation.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_app::{Input, SessionItem};
use gentle_desk_lib::bridge::{arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{PhoneSavedThreadView, PhoneSavedView, PhoneTranscriptStateView};
use gentle_desk_lib::phone::{
    confined, Config, Files, Limits, Refusal, Saved, SavedIndexView, SavedSession, ServeRead,
    ServeStatus, Service, Tailnet, ID_HEX_LEN,
};
use phone_seam::{
    body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

/// The opener seam as `Files` takes it: the module's `FileOpen` is not re-exported by
/// `phone` (the bridge builds the opener itself), so the probe names the same shape.
type Opener = Arc<dyn Fn(&Path) -> Result<Option<std::fs::File>, String> + Send + Sync>;

/// The header a page load and a fetch of this bridge both send.
const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

/// One session-file line, as the session reader projects it.
fn line(text: &str) -> String {
    format!(
        "{{\"type\":\"message\",\"message\":{{\"role\":\"user\",\"content\":{}}}}}\n",
        serde_json::to_string(text).expect("a JSON string")
    )
}

/// The real opener: the handle itself, `None` for a path that is not there, and the
/// operating system's message for one that cannot be opened.
fn real_open(path: &Path) -> Result<Option<std::fs::File>, String> {
    match std::fs::File::open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn plain_opener() -> Opener {
    Arc::new(real_open)
}

// ---------------------------------------------------------------- unit harness

struct Cell {
    saved: Arc<Saved>,
    sessions: Arc<Mutex<Vec<SavedSession>>>,
    /// Every call of the opener seam: one read opens its file once.
    opens: Arc<AtomicUsize>,
    _dir: tempfile::TempDir,
}

impl Cell {
    fn over(
        open: impl Fn(&Path) -> Result<Option<std::fs::File>, String> + Send + Sync + 'static,
    ) -> Self {
        let dir = tempfile::tempdir().expect("scratch tempdir");
        let store = dir.path().join("sessions");
        std::fs::create_dir_all(&store).expect("store");
        let saved = Arc::new(Saved::new());
        let sessions: Arc<Mutex<Vec<SavedSession>>> = Arc::new(Mutex::new(Vec::new()));
        let answer = Arc::clone(&sessions);
        saved.arm_index(Arc::new(move || SavedIndexView {
            sessions: answer.lock().expect("index").clone(),
            language: gentle_core::i18n::Language::En,
        }));
        let opens = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&opens);
        let store_for_read = store.clone();
        let open = Arc::new(open);
        saved.arm_files(Arc::new(move || {
            let counter = Arc::clone(&counter);
            let open = Arc::clone(&open);
            let store = store_for_read.clone();
            Some(Files {
                store,
                open: Arc::new(move |path: &Path| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    open(path)
                }),
            })
        }));
        Self {
            saved,
            sessions,
            opens,
            _dir: dir,
        }
    }

    fn store(&self) -> PathBuf {
        self._dir.path().join("sessions")
    }

    fn list(&self) -> PhoneSavedView {
        let body = self.saved.list(None, None, 0).expect("the list answers");
        serde_json::from_str(&body).expect("the list is the contract's shape")
    }

    fn transcript(&self, id: &str, before: u32) -> Result<String, Refusal> {
        Arc::clone(&self.saved).transcript(id, before)
    }

    fn add(&self, path: &Path, title: &str) {
        self.sessions.lock().expect("index").push(SavedSession {
            path: path.to_string_lossy().into_owned(),
            title: title.to_owned(),
            workspace: None,
            workspace_key: None,
            modified_ms: 5_000,
            message_count: 1,
        });
    }
}

fn until(what: &str, budget: Duration, mut probe: impl FnMut() -> bool) {
    let end = Instant::now() + budget;
    while !probe() {
        assert!(Instant::now() < end, "waited for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// One session file listed by a fresh cell, and the name the cell issued for it.
fn named(cell: &Cell) -> (PathBuf, String) {
    std::fs::create_dir_all(cell.store()).expect("store dir");
    let path = cell.store().join("one.jsonl");
    std::fs::write(&path, line("hola")).expect("the file");
    cell.add(&path, "Uno");
    (path, cell.list().rows[0].id.clone())
}

/// PROBE: a worker that outlives its request keeps the slot until it ends, and
/// gives it back when it ends. A third request during the window is 503 at once.
///
/// The slow opener answers only the two requests that must outlive their wait: the
/// last one is served from the cache and has to be free to reach the wire at once.
#[test]
fn a_worker_that_outlives_its_request_holds_the_slot_then_releases_it() {
    const WORK: Duration = Duration::from_secs(16);
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let cell = Cell::over(move |path| {
        if counted.fetch_add(1, Ordering::SeqCst) < 2 {
            std::thread::sleep(WORK);
        }
        real_open(path)
    });
    let (_path, id) = named(&cell);

    let first = {
        let saved = Arc::clone(&cell.saved);
        let id = id.clone();
        std::thread::spawn(move || {
            let at = Instant::now();
            let answer = saved.transcript(&id, 0).err();
            (at.elapsed(), answer)
        })
    };
    let second = {
        let saved = Arc::clone(&cell.saved);
        let id = id.clone();
        std::thread::spawn(move || saved.transcript(&id, 0).err())
    };
    until("two reads in flight", Duration::from_secs(5), || {
        cell.saved.in_flight() == 2
    });

    let refused_at = Instant::now();
    assert_eq!(cell.transcript(&id, 0).err(), Some(Refusal::ReadBusy));
    assert!(
        refused_at.elapsed() < Duration::from_secs(2),
        "the bound refuses at once, not after a wait"
    );

    let (elapsed, err_first) = first.join().expect("the first request thread");
    assert_eq!(err_first, Some(Refusal::ReadBusy));
    assert!(
        elapsed >= Duration::from_secs(9) && elapsed <= Duration::from_secs(15),
        "the request answers at the read deadline, not before ({elapsed:?})"
    );
    assert_eq!(
        second.join().expect("the second thread"),
        Some(Refusal::ReadBusy)
    );

    // The workers still read. When they end, BOTH slots come back.
    until("both slots released", Duration::from_secs(20), || {
        cell.saved.in_flight() == 0
    });
    let view: PhoneSavedThreadView =
        serde_json::from_str(&cell.transcript(&id, 0).expect("the slot is free again"))
            .expect("shape");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
}

/// PROBE: a Windows junction inside the store that points OUT of it is refused
/// (canonical resolution), whatever its .jsonl name - and it is refused before the
/// file is opened at all.
#[test]
fn a_junction_out_of_the_store_is_refused() {
    let cell = Cell::over(real_open);
    let outside = cell._dir.path().join("outside");
    std::fs::create_dir_all(&outside).expect("outside dir");
    std::fs::write(outside.join("real.jsonl"), line("fuera")).expect("outside file");
    std::fs::create_dir_all(cell.store().join("proj")).expect("project dir");
    let junction = cell.store().join("proj-out");
    let made = std::process::Command::new("cmd")
        .args([
            "/C",
            "mklink",
            "/J",
            junction.to_str().expect("path"),
            outside.to_str().expect("path"),
        ])
        .output()
        .expect("cmd runs");
    if !made.status.success() {
        eprintln!(
            "UNVERIFIED PROBE: junction creation refused: {}",
            String::from_utf8_lossy(&made.stderr)
        );
        return;
    }
    let link = junction.join("real.jsonl");
    assert!(
        !confined(&cell.store(), &link),
        "a link out of the store is not a session file of it"
    );
    cell.add(&link, "Enlazada");
    let id = cell.list().rows[0].id.clone();
    assert_eq!(
        cell.transcript(&id, 0).err().map(|r| r.status()),
        Some(404),
        "a junction out of the store is the bare 404"
    );
    assert_eq!(
        cell.opens.load(Ordering::SeqCst),
        0,
        "nothing was opened for it"
    );
}

/// PROBE, PINNING AN ACCEPTED RESIDUAL: a file inside the store that IS a hardlink
/// to a file outside it is read. Canonicalize sees spelling, not file identity, so
/// no path rule can refuse it - and it is not refused. The residual is accepted
/// because it needs a same-user local process, which already holds the whole store
/// and the bridge's own prefix file (`odd/tasks/phone-access.md` L9).
#[test]
fn a_hardlink_inside_the_store_is_read_an_accepted_residual() {
    let cell = Cell::over(real_open);
    let outside = cell._dir.path().join("outside.jsonl");
    std::fs::write(&outside, line("de fuera")).expect("outside file");
    std::fs::create_dir_all(cell.store()).expect("store dir");
    let link = cell.store().join("inside.jsonl");
    if std::fs::hard_link(&outside, &link).is_err() {
        eprintln!("UNVERIFIED PROBE: hardlink refused (different volumes?)");
        return;
    }
    assert!(
        confined(&cell.store(), &link),
        "canonicalize cannot tell a hardlink apart: the spelling is inside"
    );
    cell.add(&link, "Enlazada");
    let id = cell.list().rows[0].id.clone();
    let body = cell.transcript(&id, 0).expect("it is read");
    let view: PhoneSavedThreadView = serde_json::from_str(&body).expect("shape");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    assert!(
        body.contains("de fuera"),
        "the outside content came through the transcript"
    );
    assert_eq!(cell.opens.load(Ordering::SeqCst), 1);
}

/// PROBE: the window T1's hardening closed. The file is replaced - here by a
/// hardlink to a file outside the store - AFTER the open and BEFORE the read: with
/// one handle the swap cannot change what is read, because the cap and the
/// transcript are the same instance and the path is only ever resolved once.
#[test]
fn a_file_swapped_between_the_open_and_the_read_cannot_change_what_is_read() {
    let outside = tempfile::tempdir().expect("scratch tempdir");
    let target = outside.path().join("secret.jsonl");
    std::fs::write(&target, line("secreta")).expect("outside file");
    let link_possible =
        std::fs::hard_link(&target, outside.path().join("probe-possible.jsonl")).is_ok();
    let _ = std::fs::remove_file(outside.path().join("probe-possible.jsonl"));

    let target_for_seam = target.clone();
    let cell = Cell::over(move |path| {
        // The ONE open comes first: this handle is what the module measures and
        // reads. The swap happens after it - the window the old seam left open.
        let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
        let _ = std::fs::remove_file(path);
        if let Err(error) = std::fs::hard_link(&target_for_seam, path) {
            eprintln!("UNVERIFIED PROBE: swap refused: {error}");
        }
        Ok(Some(file))
    });
    std::fs::create_dir_all(cell.store()).expect("store dir");
    let path = cell.store().join("swapped.jsonl");
    std::fs::write(&path, line("original")).expect("the file");
    cell.add(&path, "Cambiada");
    let id = cell.list().rows[0].id.clone();
    let body = cell.transcript(&id, 0).expect("the read answers");
    let view: PhoneSavedThreadView = serde_json::from_str(&body).expect("shape");
    assert_eq!(view.state, PhoneTranscriptStateView::Ready);
    assert!(
        body.contains("original"),
        "the file the handle opened was read: {body}"
    );
    if link_possible {
        assert!(
            !body.contains("secreta"),
            "a swap after the open changed nothing of what was read: {body}"
        );
    }
}

/// PROBE: an id issued by a PREVIOUS run never resolves on this one, and it opens
/// nothing.
#[test]
fn an_id_from_another_run_is_a_404_that_reads_nothing() {
    let cell_a = Cell::over(real_open);
    let (_path, id_a) = named(&cell_a);

    // A fresh cell (what a new app run is) over the same store and index.
    let cell_b = Cell::over(real_open);
    let (_path_b, id_b) = named(&cell_b);
    assert_ne!(id_a, id_b, "two runs never share a name");
    assert_eq!(
        cell_b.transcript(&id_a, 0).err().map(|r| r.status()),
        Some(404)
    );
    assert_eq!(
        cell_b.transcript(&id_a, 0).err().map(|r| r.status()),
        Some(404),
        "the old id stays a 404"
    );
    assert_eq!(cell_b.opens.load(Ordering::SeqCst), 0, "nothing was opened");
}

// -------------------------------------------------------------- socket harness

struct Phone {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    port: u16,
    prefix: String,
    _dir: tempfile::TempDir,
}

impl Phone {
    fn start(open: Opener) -> Self {
        let dir = tempfile::tempdir().expect("scratch tempdir");
        let config = dir.path().join("config.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config,
        ))));
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(dir.path().join("phone")),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config {
                    port,
                    limits: Limits::default(),
                },
            ));
            service.start()?;
            Ok(service)
        });
        holder.set_phone_service(Arc::clone(&service));
        let store = dir.path().join("sessions");
        std::fs::create_dir_all(&store).expect("store");
        // The store a stored session must stay inside comes from the session-file
        // seam the Profile tab arms; the OPENER a phone read measures and reads is
        // this probe's own, armed on the cell after the bridge arms its own (A1).
        holder.arm_session_files(
            Arc::new(|path: &Path, _language| {
                std::fs::read_to_string(path)
                    .map(Some)
                    .map_err(|error| error.to_string())
            }),
            store.clone(),
        );
        arm_phone_live(&holder);
        let reader_store = store.clone();
        service.saved().arm_files(Arc::new(move || {
            Some(Files {
                store: reader_store.clone(),
                open: Arc::clone(&open),
            })
        }));
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        Self {
            holder,
            service,
            port,
            prefix,
            _dir: dir,
        }
    }

    fn store(&self) -> PathBuf {
        self._dir.path().join("sessions")
    }

    fn get(&self, tail: &str) -> (u16, String) {
        let answer = phone_seam::ask(self.port, &request("GET", &self.path(tail), &HEADERS));
        (status_of(&answer), body_of(&answer).to_owned())
    }

    fn ask(&self, target: &str, headers: &[(&str, &str)]) -> (u16, String) {
        let answer = phone_seam::ask(self.port, &request("GET", target, headers));
        (status_of(&answer), body_of(&answer).to_owned())
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn listed(&self, sessions: Vec<SessionItem>) {
        self.holder.fold_input(Input::SessionsLoaded(sessions));
    }

    fn session(&self, path: &Path, title: &str, cwd: &str) -> SessionItem {
        SessionItem {
            path: path.to_string_lossy().into_owned(),
            title: title.to_owned(),
            cwd: cwd.to_owned(),
            modified_ms: 1_000,
            message_count: 3,
        }
    }
}

/// PROBE: the query layer over the real socket: duplicate, empty, uppercase,
/// off-by-one-length, encoded traversal, bare key - every one a bare 404.
#[test]
fn duplicate_and_shaped_query_values_are_all_the_bare_404() {
    let phone = Phone::start(plain_opener());
    let path = phone.store().join("p").join("one.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    std::fs::write(&path, line("hola")).expect("file");
    phone.listed(vec![phone.session(&path, "Una", "/home/me/gentle-desk")]);
    let (status, body) = phone.get("/api/saved");
    assert_eq!(status, 200, "{body}");
    let list: PhoneSavedView = serde_json::from_str(&body).expect("shape");
    let id = list.rows[0].id.clone();
    let chip = list.workspaces[0].id.clone();

    for tail in [
        format!("/api/session?id={id}&id={id}"),
        format!("/api/session?id={id}&id="),
        "/api/session?id=".to_owned(),
        "/api/session".to_owned(),
        format!("/api/session?id={}", id.to_uppercase()),
        format!("/api/session?id={}&f", &id[..ID_HEX_LEN - 1]),
        format!("/api/session?id={id}f"),
        "/api/session?id=%2e%2e".to_owned(),
        "/api/session?id=..".to_owned(),
        format!("/api/saved?workspace={chip}&workspace={chip}"),
        "/api/saved?workspace".to_owned(),
        "/api/saved?workspace=".to_owned(),
        "/api/saved?workspace=..".to_owned(),
        format!("/api/saved?workspace={chip}&workspace=x"),
    ] {
        let (status, body) = phone.get(&tail);
        assert_eq!(status, 404, "`{tail}` is not a query this router takes");
        assert_eq!(body, "not found", "`{tail}` says nothing about why");
    }

    let (status, _) = phone.get(&format!("/api/session?id={id}&_=1"));
    assert_eq!(status, 200, "an extra benign parameter is not a refusal");
}

/// PROBE: no path, no store, no file name and no opener error text in ANY answer:
/// the list, the transcript of a file that cannot be opened, and a refusal.
#[test]
fn no_answer_carries_a_path_or_the_reader_s_error_text() {
    let phone = Phone::start(Arc::new(|path: &Path| {
        // An error that NAMES the path, as the real opener's message does.
        Err::<Option<std::fs::File>, String>(format!(
            "no se pudo leer {} porque esta ocupado",
            path.display()
        ))
    }));
    let path = phone.store().join("p").join("one.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    std::fs::write(&path, line("hola")).expect("file");
    phone.listed(vec![phone.session(&path, "Una", "/home/me/gentle-desk")]);

    let (status, list_body) = phone.get("/api/saved");
    assert_eq!(status, 200);
    let store = phone.store().to_string_lossy().into_owned();
    let store_name = phone
        .store()
        .file_name()
        .expect("name")
        .to_string_lossy()
        .into_owned();
    assert!(!list_body.contains(&store), "the store path never travels");
    assert!(
        !list_body.contains(".jsonl"),
        "no file name travels: {list_body}"
    );

    let id = serde_json::from_str::<PhoneSavedView>(&list_body)
        .expect("shape")
        .rows[0]
        .id
        .clone();
    let (status, thread_body) = phone.get(&format!("/api/session?id={id}"));
    assert_eq!(status, 200);
    let view: PhoneSavedThreadView = serde_json::from_str(&thread_body).expect("shape");
    assert_eq!(view.state, PhoneTranscriptStateView::Unreadable);
    assert!(
        !thread_body.contains(&store),
        "no store path: {thread_body}"
    );
    assert!(
        !thread_body.contains(&store_name),
        "no path fragment: {thread_body}"
    );
    assert!(
        !thread_body.contains("ocupado"),
        "no opener error text: {thread_body}"
    );

    let (status, refusal_body) = phone
        .get("/api/session?id=ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
    assert_eq!((status, refusal_body.as_str()), (404, "not found"));
}

/// PROBE: a client that loops GETs cannot pin the workers or leak slots: every
/// request answers, every request opens its file ONCE (the one handle that is
/// measured and then read - never a stat plus a second resolution), and no slot
/// stays held.
#[test]
fn looping_requests_never_leak_a_slot_or_a_read() {
    let opens = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&opens);
    let opener: Opener = Arc::new(move |path: &Path| {
        counter.fetch_add(1, Ordering::SeqCst);
        real_open(path)
    });
    let phone = Phone::start(opener);
    let path = phone.store().join("p").join("loop.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    std::fs::write(&path, line("hola")).expect("file");
    phone.listed(vec![phone.session(&path, "Bucle", "/home/me/gentle-desk")]);
    let (status, body) = phone.get("/api/saved");
    assert_eq!(status, 200, "{body}");
    let id = serde_json::from_str::<PhoneSavedView>(&body)
        .expect("shape")
        .rows[0]
        .id
        .clone();

    let mut answers: Vec<(PhoneTranscriptStateView, usize)> = Vec::new();
    for round in 0..12 {
        let (status, body) = phone.get(&format!("/api/session?id={id}"));
        assert_eq!(status, 200, "round {round}");
        assert_eq!(
            phone.service.saved().in_flight(),
            0,
            "round {round} leaked a slot"
        );
        let view: PhoneSavedThreadView = serde_json::from_str(&body).expect("shape");
        answers.push((view.state, view.items.len()));
    }
    assert_eq!(
        opens.load(Ordering::SeqCst),
        12,
        "one open per request, and never a second resolution of the same path"
    );
    assert!(
        answers.windows(2).all(|pair| pair[0] == pair[1]),
        "the same id draws the same screen on every round"
    );
}

/// PROBE: the two new routes sit behind EVERY admission layer, the owner check and
/// the secret prefix included.
#[test]
fn the_new_routes_are_behind_the_owner_and_the_prefix() {
    let phone = Phone::start(plain_opener());
    let path = phone.store().join("p").join("one.jsonl");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    std::fs::write(&path, line("hola")).expect("file");
    phone.listed(vec![phone.session(&path, "Una", "/home/me/gentle-desk")]);

    let shaped = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let cases: Vec<(Vec<(&str, &str)>, &str)> = vec![
        (vec![("Host", DNS)], "no login at all"),
        (
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", "someone@else.example"),
            ],
            "another tailnet user",
        ),
    ];
    for (headers, name) in cases {
        for tail in ["/api/saved", &format!("/api/session?id={shaped}")] {
            let target = phone.path(tail);
            let headers: Vec<(&str, &str)> = headers.clone();
            let (status, _) = phone.ask(&target, &headers);
            assert_eq!(status, 403, "{name} on {tail}");
        }
    }

    let (status, body) = phone.ask("/api/saved", &HEADERS);
    assert_eq!(
        (status, body.as_str()),
        (404, "not found"),
        "no secret prefix"
    );
    let (status, body) = phone.ask(&format!("/api/session?id={shaped}"), &HEADERS);
    assert_eq!(
        (status, body.as_str()),
        (404, "not found"),
        "no secret prefix"
    );
}
