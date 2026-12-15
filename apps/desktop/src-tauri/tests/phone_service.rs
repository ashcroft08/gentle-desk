//! Windowless tests of the phone access service (phone-access S2, S3, T1b): the
//! loopback server that exists only while the switch is on, the secret prefix it
//! keeps, what the section is told about Tailscale, and the one question the
//! approved artboard's third state asks - is the access already published?
//!
//! No real `tailscale` run and no shipped port: the two reads are fakes behind
//! their traits (`phone_seam`), and the server binds a port the operating system
//! just said was free.

mod phone_seam;

use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;

use gentle_desk_lib::contract::PhoneTailnetView;
use gentle_desk_lib::phone::{
    Config, Limits, ServeRead, ServeStatus, Service, Tailnet, TailnetFacts,
};
use phone_seam::{candidate_ports, start_on_free_port, FakeServe, FakeTailnet, DNS, OWNER};

fn service_at(
    dir: &std::path::Path,
    port: u16,
    tailnet: &Arc<FakeTailnet>,
    serve: &Arc<FakeServe>,
) -> Service {
    Service::new(
        Some(PathBuf::from(dir)),
        Arc::clone(tailnet) as Arc<dyn Tailnet>,
        Arc::clone(serve) as Arc<dyn ServeRead>,
        Config {
            port,
            limits: Limits::default(),
        },
    )
}

/// The service of one test: a scratch folder for the secret, a named pair of
/// reads, and a port nobody else holds.
fn service(dir: &std::path::Path) -> (Service, u16, Arc<FakeTailnet>, Arc<FakeServe>) {
    let port = candidate_ports().next().expect("a free port");
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let service = service_at(dir, port, &tailnet, &serve);
    (service, port, tailnet, serve)
}

/// The service of one test, already started on a free port (retrying a port
/// taken between the probe and the bind).
fn started_service(dir: &std::path::Path) -> (Service, u16, Arc<FakeTailnet>, Arc<FakeServe>) {
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let (service, port) = start_on_free_port(|port| {
        let service = service_at(dir, port, &tailnet, &serve);
        service.start()?;
        Ok(service)
    });
    (service, port, tailnet, serve)
}

/// Whether `port` is free right now: bound, then released.
fn free_now(port: u16) -> bool {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
}

/// The harness retries the bind when a sibling test takes the port between the
/// probe and the bind: a held port is skipped and the next candidate binds.
#[test]
fn a_port_taken_before_bind_makes_the_service_start_on_the_next_port() {
    let dir = tempfile::tempdir().unwrap();
    let (taken, held) = phone_seam::held_port();
    let next = phone_seam::candidate_ports()
        .find(|candidate| *candidate != taken)
        .expect("a distinct free port");
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let (service, port) = phone_seam::start_on_ports([taken, next], |port| {
        let service = Service::new(
            Some(dir.path().join(format!("phone-{port}"))),
            Arc::clone(&tailnet) as Arc<dyn Tailnet>,
            Arc::clone(&serve) as Arc<dyn ServeRead>,
            Config {
                port,
                limits: Limits::default(),
            },
        );
        service.start()?;
        Ok(service)
    })
    .expect("the harness binds the next free port");

    assert_eq!(port, next, "the held port was skipped");
    assert!(service.running());
    assert!(!free_now(port), "the service holds the port it bound");
    assert!(!free_now(taken), "the held port is still held");
    service.stop();
    assert!(free_now(next), "stop releases the bound port");
    drop(held);
    assert!(free_now(taken), "the held port is free once released");
}

#[test]
fn a_service_that_never_started_opens_no_port_at_all() {
    // S2's OFF is the absence of a server: nothing listens, and the section is
    // told that plainly.
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, _serve) = service(dir.path());

    let view = service.view(false);

    assert!(!view.running, "OFF opens nothing");
    assert!(!view.on, "and the slice says so");
    assert!(free_now(port), "the port the bridge would use is free");
    assert_eq!(view.listening, Vec::<String>::new());
    assert_eq!(
        view.prefix, None,
        "no address is shown for a stopped server"
    );
    assert_eq!(view.command, None);
    assert_eq!(view.address, None);
    assert_eq!(view.tailnet, PhoneTailnetView::Unread, "nothing was read");
}

#[test]
fn the_switch_on_listens_on_the_loopback_only_and_off_frees_the_port() {
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, _serve) = started_service(dir.path());

    assert!(service.running());
    assert!(
        !free_now(port),
        "the server holds the port while the switch is on"
    );
    let view = service.view(true);
    assert!(view.running);
    assert!(
        view.listening
            .iter()
            .any(|address| address == &format!("127.0.0.1:{port}")),
        "the IPv4 loopback is always bound, got {:?}",
        view.listening
    );
    for address in &view.listening {
        assert!(
            address.starts_with("127.0.0.1:") || address.starts_with("[::1]:"),
            "only loopback is bound, got {address}"
        );
    }

    service.stop();

    assert!(!service.running());
    assert!(
        free_now(port),
        "the port is free again once the switch is off"
    );
    assert!(!service.view(false).running);
}

#[test]
fn starting_a_running_server_again_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, _serve) = started_service(dir.path());

    service
        .start()
        .expect("a second start is a no-op, not an error");

    assert!(service.running());
    assert!(!free_now(port), "one server, not two");
}

#[test]
fn a_port_another_process_holds_is_an_answer_and_not_a_panic() {
    let dir = tempfile::tempdir().unwrap();
    let (port, held) = phone_seam::held_port();
    let tailnet = FakeTailnet::answering();
    let serve = FakeServe::answering_with(Ok(ServeStatus::default()));
    let service = service_at(dir.path(), port, &tailnet, &serve);

    let error = service.start().expect_err("a taken port is a refusal");

    assert!(
        error.contains(&format!("127.0.0.1:{port}")),
        "the reason names the port, got {error:?}"
    );
    let view = service.view(true);
    assert!(!view.running, "the switch is on and nothing listens");
    let notice = view.notice.expect("the section is told why");
    assert_eq!(notice, error, "the line the section draws is that reason");
    drop(held);
    assert!(free_now(port), "a failed start left nothing behind");
}

#[test]
fn a_run_whose_settings_folder_was_not_found_says_so_instead_of_serving() {
    let port = candidate_ports().next().expect("a free port");
    let service = Service::new(
        None,
        FakeTailnet::answering() as Arc<dyn gentle_desk_lib::phone::Tailnet>,
        FakeServe::failing("no cli") as Arc<dyn gentle_desk_lib::phone::ServeRead>,
        Config {
            port,
            limits: Limits::default(),
        },
    );

    let error = service.start().expect_err("no folder is no secret");

    assert!(error.contains("folder"), "got {error:?}");
    assert!(!service.running());
    assert!(free_now(port));
}

#[test]
fn the_serve_line_and_the_address_are_the_servers_own_facts() {
    // S8: the exact line the user runs once, and the address the phone opens.
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, _serve) = started_service(dir.path());
    service.refresh();

    let view = service.view(true);

    let prefix = view.prefix.clone().expect("a running server has a secret");
    assert_eq!(
        prefix.len(),
        64,
        "the secret is the documented 64 hex characters"
    );
    assert!(prefix.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_eq!(
        view.command.as_deref(),
        Some(format!("tailscale serve --bg http://127.0.0.1:{port}/{prefix}").as_str()),
        "the one line the user runs, with the port the server really bound"
    );
    assert_eq!(
        view.address.as_deref(),
        Some(format!("https://{DNS}/").as_str()),
        "the address the phone opens is the ROOT of the MagicDNS name the CLI \
         reported: the serve entry mounts `/` and proxies to `/<prefix>`, so \
         Tailscale adds the secret itself and a `/<prefix>/` address would reach \
         `/<prefix>/<prefix>/` (the maintainer's 404 on the real phone)"
    );
}

#[test]
fn a_published_access_is_the_entry_that_proxies_this_port_at_this_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, serve) = started_service(dir.path());
    let prefix = service.view(true).prefix.expect("a secret");

    // What the machine publishes first: nothing of ours (the T0 probe's entry).
    serve.answer_now(Ok(phone_seam::serving(8080, "0")));
    service.refresh();
    assert!(
        !service.view(true).published,
        "a proxy to another port is not this access"
    );

    serve.answer_now(Ok(phone_seam::serving(port, &prefix)));
    service.refresh();
    assert!(
        service.view(true).published,
        "the entry that proxies this port at this prefix publishes this access"
    );
    assert_eq!(
        serve.asked(),
        2,
        "the published answer comes from a read, never from a guess"
    );
}

#[test]
fn rotating_the_secret_makes_the_published_access_stop_matching() {
    // L7: the serve entry still names the OLD prefix, so the steps come back.
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, serve) = started_service(dir.path());
    let before = service.view(true).prefix.expect("a secret");
    serve.answer_now(Ok(phone_seam::serving(port, &before)));
    service.refresh();
    assert!(
        service.view(true).published,
        "published before the rotation"
    );

    let fresh = service
        .rotate()
        .expect("a scratch folder takes a new secret");

    let after = service.view(true);
    assert_ne!(fresh, before, "the secret is new");
    assert_eq!(after.prefix.as_deref(), Some(fresh.as_str()));
    assert!(
        !after.published,
        "the old entry no longer matches, so the steps come back"
    );
    assert_eq!(
        after.command.as_deref(),
        Some(format!("tailscale serve --bg http://127.0.0.1:{port}/{fresh}").as_str()),
        "the line to run is the NEW one"
    );
    assert_eq!(
        after.address.as_deref(),
        Some(format!("https://{DNS}/").as_str()),
        "the address stays the tailnet's root: the secret is Tailscale's, not the \
         browser's, so a rotation never changes the address the phone opens"
    );
    assert!(service.running(), "rotating never stops the server");
}

#[test]
fn the_stored_secret_survives_a_stop_and_a_start() {
    // The address on the phone's home screen must keep working while the app
    // runs: a stop and a start re-open the same secret from the folder.
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, _serve) = started_service(dir.path());
    let first = service.view(true).prefix.expect("a secret");

    service.stop();
    service.start().expect("the port is free again");

    assert_eq!(
        service.view(true).prefix.as_deref(),
        Some(first.as_str()),
        "the same secret, from the same file"
    );
    assert_eq!(port, service.view(true).port);
}

#[test]
fn no_tailscale_is_the_sections_own_state_and_its_reason() {
    // Artboard C: the warning line and the reason the admission would give.
    let dir = tempfile::tempdir().unwrap();
    let (service, _port, tailnet, _serve) = started_service(dir.path());

    tailnet.answer_now(Err(
        "phone access needs Tailscale on this computer".to_owned()
    ));
    service.refresh();

    match service.view(true).tailnet {
        PhoneTailnetView::Unavailable { reason } => {
            assert!(
                reason.contains("Tailscale"),
                "the reason names what is missing, got {reason:?}"
            );
        }
        other => panic!("no Tailscale is Unavailable, got {other:?}"),
    }
    assert_eq!(
        service.view(true).address,
        None,
        "no machine name is ever guessed"
    );

    // The machine joins the tailnet: one re-read is all it takes.
    tailnet.answer_now(Ok(TailnetFacts {
        dns_name: DNS.to_owned(),
        login: OWNER.to_owned(),
    }));
    service.refresh();

    assert_eq!(
        service.view(true).tailnet,
        PhoneTailnetView::Ready {
            machine: DNS.to_owned(),
            owner_verified: true,
        },
        "the facts of the machine as the CLI reports them"
    );
}

#[test]
fn a_read_that_never_answers_publishes_nothing() {
    // A hung serve read is a refusal, not a pane that claims the steps are over.
    let dir = tempfile::tempdir().unwrap();
    let (service, port, _tailnet, serve) = started_service(dir.path());
    let prefix = service.view(true).prefix.expect("a secret");

    serve.answer_now(Ok(phone_seam::serving(port, &prefix)));
    service.refresh();
    assert!(service.view(true).published);

    serve.answer_now(Err("tailscale did not answer".to_owned()));
    service.refresh();

    assert!(
        !service.view(true).published,
        "a read that failed publishes nothing, even after one that did"
    );
}
