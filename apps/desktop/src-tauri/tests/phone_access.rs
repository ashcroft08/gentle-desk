//! Windowless tests of the phone section's intents (phone-access S2, S3, S7,
//! T1b): the switch that is a config field AND a running server, the launch that
//! reads the saved switch, the rotation that sends the steps back, and the
//! re-read that is the section's "Volver a comprobar".
//!
//! A temp directory holds the config file, so the user's own config is never
//! read, and the machine's two `tailscale` reads are fakes behind their traits
//! (`phone_seam`): no test starts a real CLI and no test opens the shipped port.

mod phone_seam;

use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::{ConfigSnapshot, ConfigWriter};
use gentle_desk_lib::contract::{PhoneTailnetView, UiIntent, ViewState};
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, TailnetFacts,
};
use gentle_runtime::app_config;
use phone_seam::{candidate_ports, port_taken, FakeServe, FakeTailnet, DNS, OWNER};

/// Every wait of these tests: a save of one small file or one read of the fakes,
/// never a hang.
const WAIT: Duration = Duration::from_secs(10);

/// One holder over the config file at `path`, with the one writer armed and the
/// phone service a test drives: a scratch folder for the secret, the two fake
/// reads, and a port nobody else holds.
fn holder_at(path: &Path) -> (AppStateHolder, u16, Arc<FakeTailnet>, Arc<FakeServe>) {
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(path)));
    holder.arm_config_saves(ConfigWriter::spawn(Some(path.to_path_buf())));
    let (service, port, tailnet, serve) = service(path.parent().unwrap_or_else(|| Path::new(".")));
    holder.set_phone_service(Arc::new(service));
    (holder, port, tailnet, serve)
}

/// The service of one test, over the folder `base` and `port`.
fn service_at(
    base: &Path,
    port: u16,
    tailnet: &Arc<FakeTailnet>,
    serve: &Arc<FakeServe>,
) -> Service {
    let dir: PathBuf = base.join("phone");
    Service::new(
        Some(dir),
        Arc::clone(tailnet) as Arc<dyn Tailnet>,
        Arc::clone(serve) as Arc<dyn ServeRead>,
        Config {
            port,
            limits: Limits::default(),
        },
    )
}

/// The service of one test, over the folder `base` and a free port.
fn service(base: &Path) -> (Service, u16, Arc<FakeTailnet>, Arc<FakeServe>) {
    let port = candidate_ports().next().expect("a free port");
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let service = service_at(base, port, &tailnet, &serve);
    (service, port, tailnet, serve)
}

/// Turn the phone access switch on, replacing the service with one on the next
/// free port when a sibling test took the probed port before the bind.
fn turn_on(
    holder: &AppStateHolder,
    path: &Path,
    tailnet: &Arc<FakeTailnet>,
    serve: &Arc<FakeServe>,
) -> (ViewState, u16) {
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    for port in candidate_ports() {
        holder.set_phone_service(Arc::new(service_at(base, port, tailnet, serve)));
        let after = holder.dispatch(UiIntent::SetPhoneAccess { on: true });
        let taken = after.phone.notice.as_deref().is_some_and(port_taken);
        if !taken {
            return (after, port);
        }
    }
    panic!("every candidate port was taken before the phone bridge could bind");
}

/// Whether `port` is free right now: bound, then released.
fn free_now(port: u16) -> bool {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
}

/// Waits for what a bounded wait is about, failing the test instead of hanging.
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
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Counts the pushes the switch's own read thread raises when it lands.
///
/// The switch starts the machine's read OFF its answer and pushes what it found
/// when it arrives (`AppStateHolder::start_phone_read`); the push is therefore the
/// one observable that says a read is no longer on its way, and a test that compares
/// two slices of the section needs it. Before it is armed nothing is pushed, and the
/// read still lands in the service's view - which is exactly what made comparing two
/// slices a race.
fn reads_landed(holder: &AppStateHolder) -> Arc<AtomicUsize> {
    let landed = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&landed);
    holder.arm_phone_push(Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    landed
}

/// Waits until `landed` reads of the machine have landed: every read the switch
/// started has pushed its answer, so the slice read afterwards is one no pending
/// read can still change.
fn settled(landed: &AtomicUsize, count: usize) {
    wait_for("the switch's read of the machine to land", || {
        (landed.load(Ordering::SeqCst) >= count).then_some(())
    });
}

#[test]
fn a_run_with_no_stored_switch_opens_no_port_and_saves_nothing() {
    // S2's default, and the one state a user who never touched the section is
    // in: nothing listens, and the config file holds no key for it.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, port, _tailnet, _serve) = holder_at(&path);

    let view = holder.view();

    assert!(
        !view.phone.on,
        "the switch is off until the user turns it on"
    );
    assert!(!view.phone.running, "and nothing is listening");
    assert!(free_now(port), "the port the section names is free");
    assert_eq!(view.phone.tailnet, PhoneTailnetView::Unread);
    let document = std::fs::read(&path).unwrap_or_default();
    assert!(
        !String::from_utf8_lossy(&document).contains("phone_access"),
        "off is the default and is never written"
    );
}

#[test]
fn turning_the_switch_on_starts_the_server_and_saves_the_switch() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);
    let before = holder.view();

    let (after, port) = turn_on(&holder, &path, &tailnet, &serve);

    assert!(after.phone.on, "the push carries the choice");
    assert!(
        after.phone.running,
        "S2: the server starts the moment the switch moves, with no restart"
    );
    assert!(!free_now(port), "and the port is really open");
    assert_ne!(
        after.sessions_revision, before.sessions_revision,
        "the config moved, so the revision says so"
    );
    let loaded = wait_for("the switch to reach the config file", || {
        let loaded = app_config::load(&path);
        loaded.config.phone_access.then_some(loaded)
    });
    assert_eq!(loaded.notice, None, "the file was written, not damaged");
}

#[test]
fn the_switch_reads_the_machine_and_words_the_section_with_it() {
    // Artboard B: the status line is the machine's own facts, read off the
    // intent's thread and pushed when they land.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);

    let (_after, port) = turn_on(&holder, &path, &tailnet, &serve);

    let view = wait_for("the facts to answer", || {
        let view = holder.view();
        (!matches!(view.phone.tailnet, PhoneTailnetView::Unread)).then_some(view)
    });
    assert_eq!(
        view.phone.tailnet,
        PhoneTailnetView::Ready {
            machine: DNS.to_owned(),
            owner_verified: true,
        }
    );
    assert!(tailnet.asked() >= 1, "the facts were read once");
    assert!(serve.asked() >= 1, "the serve status was read once");
    let prefix = view.phone.prefix.clone().expect("a running server has one");
    assert_eq!(
        view.phone.command.as_deref(),
        Some(format!("tailscale serve --bg http://127.0.0.1:{port}/{prefix}").as_str())
    );
    assert_eq!(
        view.phone.address.as_deref(),
        Some(format!("https://{DNS}/").as_str()),
        "the phone opens the tailnet's root: the serve entry adds the prefix"
    );
}

#[test]
fn turning_the_switch_off_stops_the_server_and_takes_the_key_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);
    let (_, port) = turn_on(&holder, &path, &tailnet, &serve);
    wait_for("the switch to reach the file", || {
        app_config::load(&path).config.phone_access.then_some(())
    });

    let after = holder.dispatch(UiIntent::SetPhoneAccess { on: false });

    assert!(!after.phone.on);
    assert!(!after.phone.running, "the port closes with the switch");
    assert!(free_now(port), "and it is free at once");
    let loaded = wait_for("the key to leave the file", || {
        let loaded = app_config::load(&path);
        (!loaded.config.phone_access).then_some(loaded)
    });
    assert_eq!(loaded.notice, None);
    let document = std::fs::read(&path).unwrap();
    assert!(
        !String::from_utf8_lossy(&document).contains("phone_access"),
        "off is not written: {}",
        String::from_utf8_lossy(&document)
    );
}

#[test]
fn the_same_switch_again_changes_nothing_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);
    let landed = reads_landed(&holder);
    let _ = turn_on(&holder, &path, &tailnet, &serve);
    wait_for("the switch to reach the file", || {
        app_config::load(&path).config.phone_access.then_some(())
    });
    // The switch read the machine on a thread of its own. The slice it answers is
    // part of what the second switch must leave alone, so the "before" is taken
    // once that read has landed - never while it is still on its way.
    settled(&landed, 1);
    let before = holder.view();
    let written = std::fs::read(&path).unwrap();

    let answered = holder.dispatch(UiIntent::SetPhoneAccess { on: true });
    // The second switch starts a read of its own: waiting for it too is what makes
    // "nothing changed" a statement about the whole switch and not about the part
    // of it that had already finished.
    settled(&landed, 2);
    let after = holder.view();

    assert_eq!(
        answered, before,
        "the same switch changes no slice of the state"
    );
    assert_eq!(
        after, before,
        "and nothing the second switch started changes it either"
    );
    assert_eq!(
        after.phone.running, before.phone.running,
        "the running server is left exactly as it is"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        written,
        "and asks for no save at all"
    );
}

#[test]
fn a_saved_switch_starts_the_server_at_launch() {
    // S2 read back: the switch the last run saved is what this run opens.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        br#"{"version":1,"theme":"dark","phone_access":true,"workspaces":[]}"#,
    )
    .unwrap();
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(&path)));
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let mut launched = None;
    for candidate in candidate_ports() {
        holder.set_phone_service(Arc::new(service_at(
            dir.path(),
            candidate,
            &tailnet,
            &serve,
        )));
        holder.start_phone_at_launch();
        let view = holder.view();
        if view.phone.running {
            launched = Some(candidate);
            break;
        }
        assert!(
            view.phone.notice.as_deref().is_some_and(port_taken),
            "the launch failed for something other than a taken port: {:?}",
            view.phone.notice
        );
    }
    let port = launched.expect("the phone bridge binds a free port at launch");

    let view = holder.view();
    assert!(view.phone.on, "the saved switch is on");
    assert!(view.phone.running, "so the server is open from launch");
    assert!(!free_now(port));
}

#[test]
fn a_start_that_fails_is_the_sections_line_and_not_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(&path)));
    holder.arm_config_saves(ConfigWriter::spawn(Some(path.clone())));
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let (port, held) = phone_seam::held_port();
    holder.set_phone_service(Arc::new(service_at(dir.path(), port, &tailnet, &serve)));

    let after = holder.dispatch(UiIntent::SetPhoneAccess { on: true });

    assert!(after.phone.on, "the switch is still the user's");
    assert!(!after.phone.running, "nothing listens");
    let notice = after.phone.notice.clone().expect("the section is told why");
    assert!(
        notice.contains(&format!("127.0.0.1:{port}")),
        "the line names the port that is taken, got {notice:?}"
    );
    drop(held);

    // Closing whatever held it is what the section's "Volver a comprobar" is
    // for: the same ask starts the server now. If a sibling test takes the
    // probed port first, a fresh service on the next free port recovers.
    let again = wait_for("the retry to open the port", || {
        let view = holder.recheck_phone_access();
        if view.phone.running {
            return Some(view);
        }
        if view.phone.notice.as_deref().is_some_and(port_taken) {
            let fresh = candidate_ports().next().expect("a free port");
            holder.set_phone_service(Arc::new(service_at(dir.path(), fresh, &tailnet, &serve)));
        }
        None
    });
    assert_eq!(again.phone.notice, None, "the failure line is gone");
}

#[test]
fn rotating_the_secret_sends_the_setup_steps_back() {
    // L7: the published entry names the old prefix, so the access stops being
    // published and the steps return with the new line.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);
    let landed = reads_landed(&holder);
    let (_, port) = turn_on(&holder, &path, &tailnet, &serve);
    let view = wait_for("the serve line", || {
        holder.view().phone.prefix.map(|p| (p, holder.view()))
    });
    let prefix = view.0;
    // What Tailscale serves is changed below, and the read the switch started
    // must have landed BEFORE it: a read still on its way would answer the serve
    // config from before the change and store it over the re-read that follows.
    settled(&landed, 1);
    serve.answer_now(Ok(phone_seam::serving(port, &prefix)));
    holder.recheck_phone_access();
    let published = wait_for("the published answer", || {
        holder.view().phone.published.then_some(holder.view())
    });
    assert!(published.phone.published);

    let after = holder.dispatch(UiIntent::RotatePhonePrefix);

    let fresh = after
        .phone
        .prefix
        .clone()
        .expect("a running server has one");
    assert_ne!(fresh, prefix, "the secret is new");
    assert!(
        !after.phone.published,
        "the old entry no longer matches this server"
    );
    assert_eq!(
        after.phone.command.as_deref(),
        Some(format!("tailscale serve --bg http://127.0.0.1:{port}/{fresh}").as_str())
    );
    assert!(
        after.phone.running,
        "the server keeps running under the new secret"
    );
}

#[test]
fn rechecking_reads_the_machine_again_and_pushes_what_it_found() {
    // Artboard C's "Volver a comprobar": Tailscale was installed after the app
    // opened, and the section has to be able to see that without a restart.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let (holder, _port, tailnet, serve) = holder_at(&path);
    tailnet.answer_now(Err(
        "phone access needs Tailscale on this computer".to_owned()
    ));
    let _ = turn_on(&holder, &path, &tailnet, &serve);
    let unread = wait_for("the failing read", || {
        let view = holder.view();
        matches!(view.phone.tailnet, PhoneTailnetView::Unavailable { .. }).then_some(view)
    });
    assert!(unread.phone.address.is_none(), "no machine name is guessed");

    tailnet.answer_now(Ok(TailnetFacts {
        dns_name: DNS.to_owned(),
        login: OWNER.to_owned(),
    }));
    let asked = tailnet.asked();
    holder.recheck_phone_access();

    let view = wait_for("the facts to answer again", || {
        let view = holder.view();
        (!matches!(view.phone.tailnet, PhoneTailnetView::Unavailable { .. })).then_some(view)
    });
    assert_eq!(
        view.phone.tailnet,
        PhoneTailnetView::Ready {
            machine: DNS.to_owned(),
            owner_verified: true,
        }
    );
    assert!(
        tailnet.asked() > asked,
        "the machine was really asked again"
    );
    assert!(
        view.phone.address.is_some(),
        "the address appears once the name is known"
    );
}

#[test]
fn the_sections_words_are_the_ones_the_approved_artboard_draws() {
    // PRESERVE: the config file still holds the settings that shared this write
    // path before the switch existed, and the slice still carries them.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(
        &path,
        br#"{"version":1,"theme":"Gentle","language":"es","notifications":"off","font":"verdana","phone_access":true,"workspaces":[{"path":"C:/dev/p","collapsed":false}]}"#,
    )
    .unwrap();
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(&path)));
    let (service, _port, _tailnet, _serve) = service(dir.path());
    holder.set_phone_service(Arc::new(service));

    let view = holder.view();

    assert!(view.phone.on, "the new field is read");
    assert_eq!(
        view.notifications,
        gentle_desk_lib::contract::NotificationsMode::Off
    );
    assert_eq!(
        view.language,
        Some(gentle_desk_lib::contract::LanguageView::Es)
    );
    assert_eq!(view.config_notice, None, "not a damaged config");
}
