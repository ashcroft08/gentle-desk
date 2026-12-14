//! Windowless tests of the tailnet facts (phone-access S3): what
//! `tailscale status --json` answers, read from the document alone, and what the
//! server refuses when the machine has no owner to compare against.
//!
//! The document shapes below are the ones the CLI writes: `Self.DNSName` (with
//! the trailing dot a DNS name carries) and `Self.UserID` pointing into `User`.
//! None of these tests runs `tailscale`.

mod phone_seam;

use std::time::{Duration, Instant};

use gentle_desk_lib::phone::{parse_status, CliTailnet, Tailnet, TailnetFacts, TIMEOUT};
use phone_seam::{document_program, pipe_holding_program, slow_program, status_document};

/// A whole `tailscale status --json` document, as the CLI writes one.
fn status(user_id: &str, dns_name: &str, login: Option<&str>) -> String {
    let user = match login {
        Some(login) => format!(
            r#""{user_id}": {{"ID": {user_id}, "LoginName": "{login}", "DisplayName": "Owner"}}"#
        ),
        None => String::new(),
    };
    format!(
        r#"{{
            "Version": "1.80.0",
            "Self": {{
                "ID": "n123",
                "HostName": "desk",
                "DNSName": "{dns_name}",
                "UserID": {user_id}
            }},
            "User": {{ {user} }},
            "Peer": {{}}
        }}"#
    )
}

#[test]
fn the_facts_are_this_machines_magicdns_name_and_the_owners_login() {
    let facts = parse_status(&status(
        "1234567890",
        "desk.tail1234.ts.net.",
        Some("owner@example.com"),
    ))
    .expect("a whole document");

    assert_eq!(
        facts,
        TailnetFacts {
            dns_name: "desk.tail1234.ts.net".to_owned(),
            login: "owner@example.com".to_owned(),
        },
        "the trailing dot a DNS name carries is not part of the name the Host header sends"
    );
}

#[test]
fn the_magicdns_name_is_compared_in_one_case_only() {
    let facts = parse_status(&status(
        "7",
        "DESK.Tail1234.TS.NET.",
        Some("owner@example.com"),
    ))
    .expect("a whole document");

    assert_eq!(
        facts.dns_name, "desk.tail1234.ts.net",
        "a host name is case-insensitive, so it is kept in one case"
    );
}

#[test]
fn a_tagged_machine_has_no_owner_and_is_refused() {
    for document in [
        status("0", "desk.tail1234.ts.net.", None),
        // The CLI omits the key entirely on some builds of a tagged node.
        r#"{"Self": {"DNSName": "desk.tail1234.ts.net."}, "User": {}}"#.to_owned(),
        // A node whose user is not in the map the CLI sent.
        status("7", "desk.tail1234.ts.net.", None),
    ] {
        let error = parse_status(&document).expect_err("a machine with no owner");

        assert!(
            error.contains("owner") || error.contains("Tailscale"),
            "the reason must say why nothing is served, not just fail: {error}"
        );
        assert!(!error.contains('\n'), "the reason is one line: {error}");
    }
}

#[test]
fn a_document_without_a_magicdns_name_is_refused() {
    for document in [
        r#"{"Self": {"UserID": 7}, "User": {"7": {"LoginName": "owner@example.com"}}}"#.to_owned(),
        r#"{"Self": {"DNSName": "", "UserID": 7}, "User": {"7": {"LoginName": "owner@example.com"}}}"#
            .to_owned(),
        r#"{"User": {"7": {"LoginName": "owner@example.com"}}}"#.to_owned(),
    ] {
        let error = parse_status(&document).expect_err("no MagicDNS name");

        assert!(!error.is_empty());
        assert!(!error.contains('\n'));
    }
}

#[test]
fn a_reading_that_is_not_this_document_is_refused() {
    for document in [
        "",
        "not json at all",
        "[]",
        r#"{"Self": null, "User": null}"#,
        r#"{"Self": {"DNSName": 7, "UserID": 7}, "User": {"7": {"LoginName": 9}}}"#,
    ] {
        assert!(
            parse_status(document).is_err(),
            "`{document}` is not a status document"
        );
    }
}

#[test]
fn a_user_id_the_cli_wrote_as_a_string_still_finds_its_owner() {
    let document = r#"{
        "Self": {"DNSName": "desk.tail1234.ts.net.", "UserID": "1234567890"},
        "User": {"1234567890": {"LoginName": "owner@example.com"}}
    }"#;

    let facts = parse_status(document).expect("a whole document");

    assert_eq!(facts.login, "owner@example.com");
}

#[test]
fn a_cli_that_cannot_be_run_says_so_in_one_clear_line() {
    let tailnet = CliTailnet::with_program("gentle-desk-no-such-tailscale-command");

    let error = tailnet.facts().expect_err("no such program");

    assert!(
        error.contains("Tailscale"),
        "the reason names what is missing: {error}"
    );
    assert!(!error.contains('\n'), "one line: {error}");
    assert!(
        !error.contains("gentle-desk-no-such-tailscale-command"),
        "the reason names Tailscale for the user, not a program name it made up: {error}"
    );
}

#[test]
fn a_cli_that_never_answers_is_killed_at_the_deadline() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let program = slow_program(dir.path());
    // The shipped deadline is three seconds and the program takes five; the test
    // shortens the deadline so the kill is watched without the wait, and pins the
    // shipped value on its own.
    let tailnet = CliTailnet::with_program(&program.to_string_lossy())
        .with_deadline(Duration::from_millis(300));

    let started = Instant::now();
    let error = tailnet
        .facts()
        .expect_err("a CLI that never answers is not a read");
    let waited = started.elapsed();

    assert!(
        waited < Duration::from_secs(2),
        "the read is time-boxed instead of patient: it took {waited:?}"
    );
    assert!(
        error.contains("tailscale did not answer"),
        "the bridge says what happened: {error}"
    );
    assert!(!error.contains('\n'), "in one line: {error}");
}

#[test]
fn a_cli_that_answers_is_read_before_its_deadline() {
    // The other half of the read: the pipe is closed when the answer ends, so the
    // budget is never spent and the document reaches [`parse_status`].
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let program = document_program(dir.path(), &status_document());
    let tailnet = CliTailnet::with_program(&program.to_string_lossy());

    let started = Instant::now();
    let facts = tailnet.facts().expect("a CLI that answers is a read");
    let waited = started.elapsed();

    assert_eq!(facts.dns_name, "desk.tail1234.ts.net");
    assert_eq!(facts.login, "owner@example.com");
    assert!(
        waited < TIMEOUT,
        "an answer that arrives is read at once: {waited:?}"
    );
}

#[test]
fn the_cli_answer_is_bounded_even_when_a_descendant_holds_the_pipe() {
    // L9's F2: the CLI prints a whole document and exits 0, and a descendant of it
    // keeps that pipe open. Waiting for the pipe to close is not a bound the
    // deadline keeps, so the read answers the same clear 503 reason a hung CLI
    // does instead of blocking a request.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let program = pipe_holding_program(dir.path());
    let deadline = Duration::from_millis(800);
    let tailnet = CliTailnet::with_program(&program.to_string_lossy()).with_deadline(deadline);

    let started = Instant::now();
    let answer = tailnet.facts();
    let waited = started.elapsed();

    let error = answer.expect_err("a pipe that is still open is not an answer");
    assert!(
        error.contains("tailscale did not answer"),
        "the bridge says what happened: {error}"
    );
    assert!(
        waited < deadline + Duration::from_secs(1),
        "the process AND its answer are one budget: it took {waited:?} with a {deadline:?} deadline"
    );
}

#[test]
fn the_shipped_deadline_is_three_seconds() {
    assert_eq!(
        TIMEOUT,
        Duration::from_secs(3),
        "the deadline the app really runs with"
    );
    assert_eq!(
        CliTailnet::with_program("tailscale").with_deadline(TIMEOUT),
        CliTailnet::default(),
        "the shipped read is the one the deadline is named for"
    );
}
