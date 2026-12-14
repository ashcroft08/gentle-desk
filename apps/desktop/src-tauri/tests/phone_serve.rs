//! Windowless tests of the published-access read (phone-access S2, S3, T1b): what
//! `tailscale serve status --json` answers, read from the document alone, and the
//! two refusals the CLI itself can give - it is not there, or it does not answer
//! inside its deadline.
//!
//! The document shapes below are the ones the installed Tailscale writes: `Web`
//! keyed by `<machine>:<port>`, each section's `Handlers` keyed by the request
//! path, each handler either a `Proxy` to a loopback URL or something that serves
//! no proxy at all. None of these tests runs `tailscale serve`: the app only ever
//! READS this document (L7).

mod phone_seam;

use std::time::{Duration, Instant};

use gentle_desk_lib::phone::{parse_serve_status, CliServe, ServeRead, ServeStatus, TIMEOUT};

/// The port the shipped bridge listens on, as the tests of this module name it.
const PORT: u16 = 47480;

/// One 64-hex secret prefix, for the rules that are about the prefix's shape.
const PREFIX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A whole `tailscale serve status --json` document, as the CLI writes one: the
/// shape the maintainer's own machine answered while writing this task.
fn serve(host: &str, handlers: &str) -> String {
    let mut document = String::from("{\"TCP\":{\"443\":{\"HTTPS\":true}},\"Web\":{");
    document.push('"');
    document.push_str(host);
    document.push_str("\":{\"Handlers\":{");
    document.push_str(handlers);
    document.push_str("}}},\"AllowFunnel\":{}}");
    document
}

/// The one handler that publishes this server: the secret path proxied to the
/// loopback port.
fn publishing(prefix: &str, port: u16) -> String {
    format!(r#""/{prefix}/": {{"Proxy": "http://127.0.0.1:{port}"}}"#)
}

#[test]
fn the_published_access_is_the_entry_that_proxies_this_port_at_this_prefix() {
    let document = serve("desk.tail1234.ts.net:443", &publishing(PREFIX, PORT));

    let status = parse_serve_status(&document).expect("a whole serve status");

    assert!(
        status.publishes(PORT, PREFIX),
        "the entry proxies this server's port at this prefix"
    );
    assert_eq!(
        status.entries().len(),
        1,
        "one handler was served, so the read reports one"
    );
    assert_eq!(status.entries()[0].path, format!("/{PREFIX}/"));
    assert_eq!(
        status.entries()[0].proxy,
        format!("http://127.0.0.1:{PORT}")
    );
}

#[test]
fn the_prefix_is_published_with_or_without_its_trailing_slash() {
    // The CLI stores the path as the user typed it in the serve command, and the
    // serve line the pane prints ends with the prefix, not with a slash.
    for handler in [
        format!(r#""/{PREFIX}": {{"Proxy": "http://127.0.0.1:{PORT}"}}"#),
        format!(r#""/{PREFIX}/": {{"Proxy": "http://127.0.0.1:{PORT}"}}"#),
    ] {
        let status = parse_serve_status(&serve("desk.tail1234.ts.net:443", &handler))
            .expect("a whole serve status");
        assert!(
            status.publishes(PORT, PREFIX),
            "`{handler}` publishes this prefix"
        );
    }
}

#[test]
fn the_loopback_spellings_of_this_port_all_publish_it() {
    for proxy in [
        format!("http://127.0.0.1:{PORT}"),
        format!("http+insecure://127.0.0.1:{PORT}"),
        format!("http://localhost:{PORT}"),
        format!("http://[::1]:{PORT}"),
    ] {
        let handler = format!(r#""/{PREFIX}/": {{"Proxy": "{proxy}"}}"#);
        let status = parse_serve_status(&serve("desk.tail1234.ts.net:443", &handler))
            .expect("a whole serve status");
        assert!(
            status.publishes(PORT, PREFIX),
            "`{proxy}` is this server on a loopback name"
        );
    }
}

#[test]
fn an_entry_for_another_port_is_not_this_servers_access() {
    let document = serve("desk.tail1234.ts.net:443", &publishing(PREFIX, PORT + 1));

    let status = parse_serve_status(&document).expect("a whole serve status");

    assert_eq!(status.entries().len(), 1, "the entry was read");
    assert!(
        !status.publishes(PORT, PREFIX),
        "a proxy to another port publishes another server"
    );
}

#[test]
fn an_entry_for_another_prefix_is_not_this_servers_access() {
    // The maintainer's T0 probe is still on their machine: `8080` served at `/`.
    // It is read, and it publishes nothing of THIS server.
    let document = serve(
        "desk.tail1234.ts.net:443",
        r#""/": {"Proxy": "http://127.0.0.1:8080"}"#,
    );

    let status = parse_serve_status(&document).expect("a whole serve status");

    assert_eq!(status.entries().len(), 1);
    assert!(
        !status.publishes(PORT, PREFIX),
        "the old probe's entry publishes neither this port nor this prefix"
    );
}

#[test]
fn a_proxy_that_is_not_loopback_publishes_nothing() {
    // S2's rule stated by the reader: the phone's access is the loopback server,
    // so a serve entry that proxies a wildcard or another machine is not it.
    for proxy in [
        format!("http://0.0.0.0:{PORT}"),
        format!("http://192.168.1.10:{PORT}"),
        "http://127.0.0.1".to_owned(),
    ] {
        let handler = format!(r#""/{PREFIX}/": {{"Proxy": "{proxy}"}}"#);
        let status = parse_serve_status(&serve("desk.tail1234.ts.net:443", &handler))
            .expect("a whole serve status");
        assert_eq!(status.entries().len(), 1, "the entry is read");
        assert!(
            !status.publishes(PORT, PREFIX),
            "`{proxy}` is not this loopback server"
        );
    }
}

#[test]
fn a_proxy_with_a_base_path_still_names_this_loopback_server() {
    let handler = format!(r#""/{PREFIX}/": {{"Proxy": "http://127.0.0.1:{PORT}/base"}}"#);

    let status = parse_serve_status(&serve("desk.tail1234.ts.net:443", &handler))
        .expect("a whole serve status");

    assert!(status.publishes(PORT, PREFIX), "the port is this server's");
}

#[test]
fn a_machine_that_serves_nothing_publishes_nothing() {
    for document in [
        "{}",
        r#"{"TCP":{},"Web":{},"AllowFunnel":{}}"#,
        r#"{"TCP":{"443":{"HTTPS":true}}}"#,
        "null",
    ] {
        let status = parse_serve_status(document)
            .unwrap_or_else(|error| panic!("`{document}` is a machine serving nothing: {error}"));
        assert_eq!(status, ServeStatus::default(), "nothing was served");
        assert!(!status.publishes(PORT, PREFIX), "so nothing is published");
    }
}

#[test]
fn a_handler_that_serves_something_else_publishes_no_proxy() {
    // A `Text` or a `Path` handler answers the request itself: it proxies
    // nothing, so it publishes no loopback server.
    let document = serve(
        "desk.tail1234.ts.net:443",
        &format!(r#""/{PREFIX}/": {{"Text": "hello"}}, "/other/": {{"Path": "C:/files"}}"#),
    );

    let status = parse_serve_status(&document).expect("a whole serve status");

    assert_eq!(status.entries().len(), 0, "no handler proxies anything");
    assert!(!status.publishes(PORT, PREFIX));
}

#[test]
fn a_document_that_is_not_a_serve_status_is_refused() {
    for document in [
        "",
        "not json at all",
        "{ not json",
        "[]",
        "\"a string\"",
        "42",
    ] {
        assert!(
            parse_serve_status(document).is_err(),
            "`{document}` is no serve status and must not read as one"
        );
    }
}

#[test]
fn a_web_section_that_is_not_a_map_is_refused() {
    assert!(parse_serve_status(r#"{"Web": []}"#).is_err());
    assert!(parse_serve_status(r#"{"Web": "x"}"#).is_err());
}

#[test]
fn a_missing_cli_is_a_refusal_that_names_tailscale() {
    let serve = CliServe::with_program("gentle-desk-no-such-tailscale-command");

    let error = serve.read().expect_err("a missing CLI answers nothing");

    assert!(
        error.contains("Tailscale"),
        "the reason names what the user has to install, got {error:?}"
    );
}

#[test]
fn a_cli_that_answers_names_the_served_prefix() {
    // The other half of the read: a pipe that closes with the answer is read
    // inside the budget, and the document reaches the parser.
    let dir = tempfile::tempdir().unwrap();
    let document = serve("desk.tail1234.ts.net:443", &publishing(PREFIX, PORT));
    let program = phone_seam::document_program(dir.path(), &document);
    let serve = CliServe::with_program(&program.to_string_lossy());

    let status = serve.read().expect("a CLI that answers is a read");

    assert!(
        status.publishes(PORT, PREFIX),
        "the prefix the CLI published is the one that was read: {:?}",
        status.entries()
    );
}

#[test]
fn the_serve_answer_is_bounded_even_when_a_descendant_holds_the_pipe() {
    // L9's F2, the same rule for this read: a descendant that keeps the stdout
    // pipe open is not an answer the section waits for.
    let dir = tempfile::tempdir().unwrap();
    let program = phone_seam::pipe_holding_program(dir.path());
    let deadline = Duration::from_millis(800);
    let serve = CliServe::with_program(&program.to_string_lossy()).with_deadline(deadline);

    let started = Instant::now();
    let error = serve
        .read()
        .expect_err("a pipe that is still open is not an answer");

    assert!(
        error.contains("tailscale did not answer"),
        "the read says what happened: {error:?}"
    );
    assert!(
        started.elapsed() < deadline + Duration::from_secs(1),
        "the process AND its answer are one budget: it took {:?}",
        started.elapsed()
    );
}

#[test]
fn a_hung_cli_is_killed_and_refused_within_its_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let slow = phone_seam::slow_program(dir.path());
    let serve =
        CliServe::with_program(&slow.to_string_lossy()).with_deadline(Duration::from_millis(200));

    let started = Instant::now();
    let error = serve.read().expect_err("a hung CLI answers nothing");

    assert!(
        started.elapsed() < TIMEOUT,
        "the read gives up on its own deadline, not on the shipped one"
    );
    assert!(
        error.contains("Tailscale"),
        "the reason names Tailscale, got {error:?}"
    );
}
