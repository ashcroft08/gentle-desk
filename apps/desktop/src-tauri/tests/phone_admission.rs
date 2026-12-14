//! Windowless tests of phone access's admission layers (phone-access S2, S3):
//! every rule of S3 answers without a socket, a tailnet CLI or a window, so each
//! refusal is pinned to its own layer and its own status code.
//!
//! L6 is what makes the same-site rule the shape it is: the maintainer's phone
//! opened the MagicDNS address as a top-level navigation and Chrome sent
//! `sec-fetch-site: cross-site` with it, so a page load is NEVER gated on that
//! header while a request that can change something still is.

mod phone_seam;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gentle_desk_lib::phone::{
    body_length, content_type, host, login, parse_head, peer, prefix_allows, samesite, unique,
    Access, CliTailnet, Head, Hosts, Limits, Refusal, Response, Route, Tailnet, TailnetFacts,
    API_POLICY,
};
use phone_seam::{head_of, request, slow_program, FakeTailnet, DNS, OWNER, PREFIX};

/// A loopback peer, which is the only kind this server can ever see.
fn loopback() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

/// One whole URL under the secret prefix.
fn ping_path() -> String {
    format!("/{PREFIX}/api/ping")
}

// ---------------------------------------------------------------- the request

#[test]
fn a_whole_head_carries_its_method_target_and_headers() {
    let written = request(
        "GET",
        &format!("/{PREFIX}/api/ping?page=2"),
        &[
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("X-Anything", "one"),
        ],
    );

    let bytes = written.as_bytes();
    let (head, used) = parse_head(bytes, &Limits::default())
        .expect("a whole head parses")
        .expect("the whole head is complete, not partial");

    assert_eq!(used, bytes.len(), "the head ends where the client ended it");
    assert_eq!(head.method(), "GET");
    assert_eq!(head.target(), format!("/{PREFIX}/api/ping?page=2"));
    assert_eq!(
        head.path(),
        format!("/{PREFIX}/api/ping"),
        "the query is not part of the path the router sees"
    );
    assert_eq!(head.version(), 1);
    assert_eq!(
        head.header("host"),
        Some(DNS),
        "a header is looked up by a name the client may case any way"
    );
    assert_eq!(head.header("TAILSCALE-USER-LOGIN"), Some(OWNER));
    assert_eq!(head.header("x-anything"), Some("one"));
    assert_eq!(head.header("absent"), None);
    assert_eq!(head.header_count("host"), 1);
    assert_eq!(head.header_count("absent"), 0);
}

#[test]
fn a_head_that_is_not_complete_yet_is_not_an_error() {
    // Half a head is what a slow client sends first: the reader asks for more
    // bytes instead of refusing the request.
    for partial in [
        "",
        "GET",
        "GET /x HTTP/1.1",
        "GET /x HTTP/1.1\r\nHost: 127.0.0.1\r\n",
    ] {
        assert_eq!(
            parse_head(partial.as_bytes(), &Limits::default()),
            Ok(None),
            "`{partial}` is a head still arriving"
        );
    }
}

#[test]
fn a_head_that_does_not_fit_the_bound_is_refused_as_431() {
    let limits = Limits {
        max_head_bytes: 64,
        ..Limits::default()
    };
    let written = request(
        "GET",
        "/x",
        &[("Host", DNS), ("X-Padding", &"a".repeat(64))],
    );
    assert!(written.len() > limits.max_head_bytes);

    let refusal = parse_head(written.as_bytes(), &limits).expect_err("too big a head");

    assert_eq!(refusal, Refusal::HeadTooLarge);
    assert_eq!(refusal.status(), 431);
}

#[test]
fn a_head_with_more_headers_than_the_bound_allows_is_refused_as_431() {
    let limits = Limits {
        max_headers: 3,
        ..Limits::default()
    };
    let mut written = String::from("GET /x HTTP/1.1\r\n");
    for n in 0..4 {
        written.push_str(&format!("X-{n}: one\r\n"));
    }
    written.push_str("\r\n");

    let refusal = parse_head(written.as_bytes(), &limits).expect_err("too many headers");

    assert_eq!(refusal, Refusal::HeadTooLarge);
    assert_eq!(refusal.status(), 431);
}

#[test]
fn a_line_that_is_not_http_is_a_refusal_and_not_a_panic() {
    for written in [
        "hello\r\n\r\n",
        "GET\r\n\r\n",
        "GET /x\r\n\r\n",
        "GET /x HTTP/1.1\r\nHost: 127.0.0.1\r\nbad header\r\n\r\n",
        "GET /x HTTP/1.1\r\nHost 127.0.0.1\r\n\r\n",
    ] {
        assert_eq!(
            parse_head(written.as_bytes(), &Limits::default()),
            Err(Refusal::Malformed),
            "`{written}` must be refused as malformed"
        );
    }
    assert_eq!(Refusal::Malformed.status(), 400);
}

// ------------------------------------------------------------------ the peer

#[test]
fn only_a_loopback_peer_is_admitted() {
    for address in [
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
    ] {
        assert_eq!(peer(address), Ok(()), "{address} is this computer");
    }

    for address in [
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10)),
        IpAddr::V4(Ipv4Addr::new(100, 101, 102, 103)),
        IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        IpAddr::V6(Ipv6Addr::new(0xfd7a, 0, 0, 0, 0, 0, 0, 1)),
        IpAddr::V6(Ipv6Addr::UNSPECIFIED),
    ] {
        assert_eq!(
            peer(address),
            Err(Refusal::Peer),
            "{address} is not this computer"
        );
    }
    assert_eq!(Refusal::Peer.status(), 403);
}

// ------------------------------------------------------------------ the host

#[test]
fn the_host_may_be_a_loopback_name_or_this_machines_magicdns_name() {
    let hosts = Hosts::new(DNS);

    for name in [
        "127.0.0.1",
        "127.0.0.1:47480",
        "localhost",
        "localhost:47480",
        "LOCALHOST",
        "[::1]",
        "[::1]:47480",
        DNS,
        "desk.tail1234.ts.net:443",
        "DESK.Tail1234.TS.NET",
        "desk.tail1234.ts.net.",
    ] {
        assert!(hosts.allows(name), "`{name}` names this computer");
        let head = head_of(&request("GET", &ping_path(), &[("Host", name)]));
        assert_eq!(host(&head, &hosts), Ok(()), "`{name}` is admitted");
    }
}

#[test]
fn any_other_host_is_refused_before_anything_else_is_read() {
    let hosts = Hosts::new(DNS);

    for name in [
        "",
        " ",
        "evil.example",
        "127.0.0.1.evil.example",
        "localhost.evil.example",
        "desk.tail1234.ts.net.evil.example",
        "desk.tail1234.ts.net@evil.example",
        "desk.tail1234.ts.nets",
        "192.168.1.10",
        "127.0.0.2",
        "[::2]",
    ] {
        assert!(!hosts.allows(name), "`{name}` must not name this computer");
        let head = head_of(&request("GET", &ping_path(), &[("Host", name)]));
        assert_eq!(host(&head, &hosts), Err(Refusal::Host), "`{name}`");
    }
    assert_eq!(Refusal::Host.status(), 403);
}

#[test]
fn a_request_with_no_host_or_two_hosts_is_not_admitted() {
    let hosts = Hosts::new(DNS);

    let missing = head_of(&request("GET", &ping_path(), &[]));
    assert_eq!(host(&missing, &hosts), Err(Refusal::Host));

    let twice = head_of(&request(
        "GET",
        &ping_path(),
        &[("Host", "127.0.0.1"), ("Host", DNS)],
    ));
    assert_eq!(
        host(&twice, &hosts),
        Err(Refusal::Malformed),
        "which of two hosts a request means is not a guess this server makes"
    );
    assert_eq!(unique(&twice, "host"), Err(Refusal::Malformed));
}

// ----------------------------------------------------------------- the login

#[test]
fn the_login_must_be_the_tailnet_owner_exactly() {
    let admitted = head_of(&request(
        "GET",
        &ping_path(),
        &[("Tailscale-User-Login", OWNER)],
    ));
    assert_eq!(login(&admitted, OWNER), Ok(()));

    // HTTP's own optional whitespace around a header value is dropped by the
    // parser; the value it leaves is still the owner's login.
    for padded in [format!("  {OWNER}"), format!("{OWNER} ")] {
        let head = head_of(&request(
            "GET",
            &ping_path(),
            &[("Tailscale-User-Login", &padded)],
        ));
        assert_eq!(login(&head, OWNER), Ok(()), "`{padded}`");
    }

    for value in [
        "someone-else@example.com",
        "OWNER@example.com",
        "owner@example.co",
        "owner",
        "",
    ] {
        let head = head_of(&request(
            "GET",
            &ping_path(),
            &[("Tailscale-User-Login", value)],
        ));
        assert_eq!(
            login(&head, OWNER),
            Err(Refusal::Login),
            "`{value}` is not the owner"
        );
    }

    let missing = head_of(&request("GET", &ping_path(), &[]));
    assert_eq!(
        login(&missing, OWNER),
        Err(Refusal::Login),
        "a request with no identity is not the owner"
    );

    let twice = head_of(&request(
        "GET",
        &ping_path(),
        &[
            ("Tailscale-User-Login", OWNER),
            ("Tailscale-User-Login", "someone-else@example.com"),
        ],
    ));
    assert_eq!(login(&twice, OWNER), Err(Refusal::Malformed));

    assert_eq!(Refusal::Login.status(), 403);
}

#[test]
fn an_owner_the_tailnet_does_not_name_admits_nobody() {
    let head = head_of(&request(
        "GET",
        &ping_path(),
        &[("Tailscale-User-Login", "")],
    ));

    assert_eq!(
        login(&head, ""),
        Err(Refusal::Login),
        "an unknown owner is not a wildcard"
    );
}

// ---------------------------------------------------------------- the prefix

#[test]
fn the_path_prefix_admits_only_the_exact_secret() {
    for path in [
        format!("/{PREFIX}/api/ping"),
        format!("/{PREFIX}"),
        format!("/{PREFIX}/"),
        format!("/{PREFIX}/api/anything/else"),
    ] {
        let head = head_of(&request("GET", &path, &[]));
        assert_eq!(prefix_allows(&head, PREFIX), Ok(()), "`{path}`");
    }
}

#[test]
fn a_path_that_is_not_under_the_secret_is_refused_as_a_bare_404() {
    let encoded = PREFIX.replace('0', "%30");
    for path in [
        "/".to_owned(),
        format!("/{PREFIX}X/api/ping"),
        format!("/{PREFIX}.html"),
        format!("/{}/api/ping", PREFIX.to_uppercase()),
        format!("/{encoded}/api/ping"),
        format!("//{PREFIX}/api/ping"),
        "/PREFIX/api/ping".to_owned(),
        "/api/ping".to_owned(),
    ] {
        let head = head_of(&request("GET", &path, &[]));
        assert_eq!(
            prefix_allows(&head, PREFIX),
            Err(Refusal::Prefix),
            "`{path}`"
        );
    }

    assert_eq!(Refusal::Prefix.status(), 404);
    assert_eq!(
        Refusal::Prefix.reason(),
        "not found",
        "a wrong prefix is told exactly what an unknown route is told"
    );
}

// -------------------------------------------------------------- the same site

#[test]
fn a_page_load_is_never_gated_on_sec_fetch_site() {
    // L6: the maintainer's phone loaded the PWA as a top-level navigation and
    // Chrome sent `sec-fetch-site: cross-site` with that GET.
    let hosts = Hosts::new(DNS);

    for method in ["GET", "HEAD"] {
        for site in ["cross-site", "same-site", "same-origin", "none"] {
            let head = head_of(&request(
                method,
                &ping_path(),
                &[("Host", DNS), ("Sec-Fetch-Site", site)],
            ));
            assert_eq!(
                samesite(&head, &hosts),
                Ok(()),
                "a {method} page load with `{site}` is served"
            );
        }
    }

    let foreign = head_of(&request(
        "GET",
        &ping_path(),
        &[("Host", DNS), ("Origin", "https://evil.example")],
    ));
    assert_eq!(
        samesite(&foreign, &hosts),
        Ok(()),
        "a page load from anywhere is still a page load"
    );
}

#[test]
fn a_request_that_can_change_something_must_be_same_origin() {
    let hosts = Hosts::new(DNS);

    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let cross = head_of(&request(
            method,
            &ping_path(),
            &[("Host", DNS), ("Sec-Fetch-Site", "cross-site")],
        ));
        assert_eq!(
            samesite(&cross, &hosts),
            Err(Refusal::SameSite),
            "a cross-site {method} is refused"
        );

        let sibling = head_of(&request(
            method,
            &ping_path(),
            &[("Host", DNS), ("Sec-Fetch-Site", "same-site")],
        ));
        assert_eq!(
            samesite(&sibling, &hosts),
            Err(Refusal::SameSite),
            "another tailnet's page is a sibling name, not this page"
        );

        let same = head_of(&request(
            method,
            &ping_path(),
            &[("Host", DNS), ("Sec-Fetch-Site", "same-origin")],
        ));
        assert_eq!(samesite(&same, &hosts), Ok(()), "a same-origin {method}");
    }

    assert_eq!(Refusal::SameSite.status(), 403);
}

#[test]
fn a_foreign_origin_is_refused_even_when_the_fetch_metadata_is_missing() {
    let hosts = Hosts::new(DNS);

    for origin in [
        "https://evil.example",
        "https://evil.example:8443",
        "http://127.0.0.1.evil.example",
        "null",
        "",
        "https://desk.tail1234.ts.net.evil.example",
    ] {
        let head = head_of(&request(
            "POST",
            &ping_path(),
            &[("Host", DNS), ("Origin", origin)],
        ));
        assert_eq!(
            samesite(&head, &hosts),
            Err(Refusal::Origin),
            "`{origin}` is not this page"
        );
    }

    for origin in [
        "https://desk.tail1234.ts.net",
        "https://desk.tail1234.ts.net:443",
        "http://127.0.0.1:47480",
        "http://localhost:47480",
    ] {
        let head = head_of(&request(
            "POST",
            &ping_path(),
            &[("Host", DNS), ("Origin", origin)],
        ));
        assert_eq!(samesite(&head, &hosts), Ok(()), "`{origin}` is this page");
    }

    let metadata_only = head_of(&request(
        "POST",
        &ping_path(),
        &[("Host", DNS), ("Sec-Fetch-Site", "same-origin")],
    ));
    assert_eq!(
        samesite(&metadata_only, &hosts),
        Ok(()),
        "a same-origin fetch states no Origin for a safe method, and it need not here"
    );
    assert_eq!(Refusal::Origin.status(), 403);
}

#[test]
fn a_change_with_no_same_origin_evidence_at_all_is_refused() {
    // F3 (L9): the layer used to pass a request that carried neither the fetch
    // metadata nor an `Origin`, which is no evidence that this page made it. Any
    // method that can change something must now state one of the two.
    let hosts = Hosts::new(DNS);

    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let bare = head_of(&request(method, &ping_path(), &[("Host", DNS)]));
        assert_eq!(
            samesite(&bare, &hosts),
            Err(Refusal::SameSite),
            "a {method} with neither `Sec-Fetch-Site` nor `Origin` is not this page's"
        );

        let metadata = head_of(&request(
            method,
            &ping_path(),
            &[("Host", DNS), ("Sec-Fetch-Site", "same-origin")],
        ));
        assert_eq!(
            samesite(&metadata, &hosts),
            Ok(()),
            "the fetch metadata alone is evidence enough for a {method}"
        );

        let origin = head_of(&request(
            method,
            &ping_path(),
            &[("Host", DNS), ("Origin", "https://desk.tail1234.ts.net")],
        ));
        assert_eq!(
            samesite(&origin, &hosts),
            Ok(()),
            "an `Origin` that names this machine is evidence enough for a {method}"
        );
    }

    // A page load is still never gated (L6), with or without the headers.
    for method in ["GET", "HEAD"] {
        let bare = head_of(&request(method, &ping_path(), &[("Host", DNS)]));
        assert_eq!(samesite(&bare, &hosts), Ok(()), "a {method} is a page load");
    }
}

// ------------------------------------------------------------- the body rules

#[test]
fn a_body_must_be_json() {
    for value in [
        "application/json",
        "application/json; charset=utf-8",
        "Application/JSON",
        " application/json ",
    ] {
        let head = head_of(&request("POST", &ping_path(), &[("Content-Type", value)]));
        assert_eq!(content_type(&head), Ok(()), "`{value}` is a JSON body");
    }

    for value in [
        "text/plain",
        "application/x-www-form-urlencoded",
        "application/jsonp",
        "multipart/form-data; boundary=x",
        "application/xml",
        "",
    ] {
        let head = head_of(&request("POST", &ping_path(), &[("Content-Type", value)]));
        assert_eq!(
            content_type(&head),
            Err(Refusal::ContentType),
            "`{value}` is not a JSON body"
        );
    }

    let missing = head_of(&request("POST", &ping_path(), &[]));
    assert_eq!(content_type(&missing), Err(Refusal::ContentType));

    let get = head_of(&request("GET", &ping_path(), &[]));
    assert_eq!(
        content_type(&get),
        Ok(()),
        "a page load carries no body and needs no type"
    );
    assert_eq!(Refusal::ContentType.status(), 415);
}

#[test]
fn a_body_is_bounded_and_must_declare_its_length() {
    let limits = Limits {
        max_body_bytes: 1024,
        ..Limits::default()
    };

    for declared in ["0", "1", "1024"] {
        let head = head_of(&request(
            "POST",
            &ping_path(),
            &[("Content-Length", declared)],
        ));
        assert_eq!(
            body_length(&head, &limits),
            Ok(declared.parse().expect("a number")),
            "`{declared}` bytes are within the bound"
        );
    }

    let too_many = head_of(&request(
        "POST",
        &ping_path(),
        &[("Content-Length", "1025")],
    ));
    assert_eq!(body_length(&too_many, &limits), Err(Refusal::BodyTooLarge));
    assert_eq!(Refusal::BodyTooLarge.status(), 413);

    let no_length = head_of(&request("POST", &ping_path(), &[]));
    assert_eq!(
        body_length(&no_length, &limits),
        Err(Refusal::LengthRequired)
    );

    let not_a_number = head_of(&request(
        "POST",
        &ping_path(),
        &[("Content-Length", "twelve")],
    ));
    assert_eq!(
        body_length(&not_a_number, &limits),
        Err(Refusal::LengthRequired)
    );

    let chunked = head_of(&request(
        "POST",
        &ping_path(),
        &[("Transfer-Encoding", "chunked")],
    ));
    assert_eq!(
        body_length(&chunked, &limits),
        Err(Refusal::LengthRequired),
        "an undelimited body is refused rather than read until the client stops"
    );
    assert_eq!(Refusal::LengthRequired.status(), 411);

    let get = head_of(&request(
        "GET",
        &ping_path(),
        &[("Content-Length", "999999")],
    ));
    assert_eq!(
        body_length(&get, &limits),
        Ok(0),
        "a page load has no body whatever it declares"
    );
}

// ------------------------------------------------------------ the refusal map

#[test]
fn every_refusal_names_its_status_and_one_plain_line() {
    for (refusal, status) in [
        (Refusal::Peer, 403),
        (Refusal::Host, 403),
        (Refusal::Login, 403),
        (Refusal::Prefix, 404),
        (Refusal::SameSite, 403),
        (Refusal::Origin, 403),
        (Refusal::ContentType, 415),
        (Refusal::LengthRequired, 411),
        (Refusal::BodyTooLarge, 413),
        (Refusal::HeadTooLarge, 431),
        (Refusal::Timeout, 408),
        (Refusal::Malformed, 400),
        (Refusal::Busy, 503),
        (
            Refusal::Tailnet("the tailscale command is not installed".to_owned()),
            503,
        ),
    ] {
        assert_eq!(refusal.status(), status, "{refusal:?}");
        let reason = refusal.reason();
        assert!(!reason.is_empty(), "{refusal:?} says nothing");
        assert!(!reason.contains('\n'), "{refusal:?} says more than a line");
    }

    assert_eq!(
        Refusal::Tailnet("tailscale is not installed".to_owned()).reason(),
        "tailscale is not installed",
        "the read's own reason reaches the client"
    );
}

// ------------------------------------------------------------ the whole answer

#[test]
fn one_whole_request_reaches_the_only_route_of_this_slice() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path(), FakeTailnet::answering());
    let head = head_of(&request(
        "GET",
        &format!("/{prefix}/api/ping"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    assert_eq!(access.check(loopback(), &head), Ok(Route::Ping));

    let response = access.answer(loopback(), &head);
    assert_eq!(response.status(), 200);
    assert_eq!(response.body(), br#"{"ok":true}"#);
    assert_eq!(response.content_type(), "application/json");
    assert_eq!(response.policy(), API_POLICY);
    assert_eq!(
        String::from_utf8(response.bytes()).expect("UTF-8"),
        format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: 11\r\n\
             Connection: close\r\n\
             Cache-Control: no-store\r\n\
             X-Content-Type-Options: nosniff\r\n\
             X-Frame-Options: DENY\r\n\
             Referrer-Policy: no-referrer\r\n\
             Content-Security-Policy: {API_POLICY}\r\n\
             \r\n\
             {{\"ok\":true}}"
        )
    );
}

#[test]
fn a_head_request_gets_the_same_answer_without_the_body() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path(), FakeTailnet::answering());
    let head = head_of(&request(
        "HEAD",
        &format!("/{prefix}/api/ping"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    let answer = String::from_utf8(access.answer(loopback(), &head).bytes()).expect("UTF-8");

    assert_eq!(status_of_answer(&answer), 200);
    assert_eq!(body_of_answer(&answer), "");
    assert!(
        answer.contains("Content-Length: 11\r\n"),
        "the length the GET would have is still stated"
    );
}

#[test]
fn anything_of_the_api_that_is_not_a_route_is_a_404() {
    // The prefix ITSELF is no longer a 404: since S5 it is the phone's own shell
    // (`phone_static.rs` pins what it answers, and that it is still the same
    // admission that admits it). What stays a bare 404 is every API path that
    // names no route.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path(), FakeTailnet::answering());

    for (method, path) in [
        ("GET", format!("/{prefix}/api/pings")),
        ("GET", format!("/{prefix}/api/ping/")),
        ("GET", format!("/{prefix}/api")),
    ] {
        let headers = vec![("Host", DNS), ("Tailscale-User-Login", OWNER)];
        let head = head_of(&request(method, &path, &headers));
        assert_eq!(
            access.check(loopback(), &head),
            Ok(Route::NotFound),
            "{method} `{path}`"
        );
        assert_eq!(access.answer(loopback(), &head).status(), 404);
    }

    // A path that names a READING route, asked with a method that changes
    // something, is not a 404 any more (phone-access T4): it is `405`, the same
    // answer an action path gives a `GET`, and the route it names is never reached.
    // The closed allowlist of S6 P2 is what made that distinction worth stating.
    let head = head_of(&request(
        "POST",
        &format!("/{prefix}/api/ping"),
        &[
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Content-Type", "application/json"),
            ("Content-Length", "2"),
            ("Sec-Fetch-Site", "same-origin"),
        ],
    ));
    assert_eq!(access.check(loopback(), &head), Ok(Route::Method));
    assert_eq!(access.answer(loopback(), &head).status(), 405);
}

#[test]
fn a_path_outside_the_secret_learns_nothing_a_path_inside_it_does_not() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path(), FakeTailnet::answering());
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

    let outside = head_of(&request("GET", "/api/ping", &headers));
    let inside = head_of(&request("GET", &format!("/{prefix}/api/pings"), &headers));

    assert_eq!(
        access.check(loopback(), &outside),
        Err(Refusal::Prefix),
        "the prefix layer is what refuses it"
    );
    assert_eq!(
        access.answer(loopback(), &outside).bytes(),
        access.answer(loopback(), &inside).bytes(),
        "a scanner outside the prefix is told exactly what a wrong route inside is"
    );
    assert_eq!(
        access.answer(loopback(), &outside).bytes(),
        Response::not_found().bytes()
    );
}

#[test]
fn a_tailnet_that_cannot_be_read_refuses_everything_with_its_reason() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let access = Access::new(
        FakeTailnet::failing(
            "phone access needs Tailscale on this computer: the tailscale command was not found",
        ),
        phone_seam::store(dir.path()),
        Limits::default(),
    );
    let path = format!("/{}/api/ping", access.prefix().current());
    let head = head_of(&request(
        "GET",
        &path,
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    let response = access.answer(loopback(), &head);

    assert_eq!(response.status(), 503);
    assert_eq!(
        String::from_utf8_lossy(response.body()),
        "phone access needs Tailscale on this computer: the tailscale command was not found",
        "the client is told why nothing is served"
    );
}

#[test]
fn rotating_the_secret_takes_effect_without_a_restart() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let store = phone_seam::store(dir.path());
    let before = store.current();
    let access = Access::new(
        FakeTailnet::answering() as Arc<dyn Tailnet>,
        Arc::clone(&store),
        Limits::default(),
    );
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
    let on_the_phone = head_of(&request("GET", &format!("/{before}/api/ping"), &headers));
    assert_eq!(access.check(loopback(), &on_the_phone), Ok(Route::Ping));

    let after = store.rotate().expect("the scratch folder is writable");

    assert_ne!(before, after);
    assert_eq!(
        access.check(loopback(), &on_the_phone),
        Err(Refusal::Prefix),
        "the address the phone still has stops working the moment Settings rotates"
    );
    let fresh = head_of(&request("GET", &format!("/{after}/api/ping"), &headers));
    assert_eq!(
        access.check(loopback(), &fresh),
        Ok(Route::Ping),
        "and the new address works at once, with no restart"
    );
}

#[test]
fn the_tailnet_is_read_again_only_after_the_re_read_interval() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let tailnet = FakeTailnet::answering();
    let store = phone_seam::store(dir.path());
    let prefix = store.current();
    let access = Access::new(
        Arc::clone(&tailnet) as Arc<dyn Tailnet>,
        store,
        Limits::default(),
    )
    .re_read_every(Duration::from_millis(50));
    let head = head_of(&request(
        "GET",
        &format!("/{prefix}/api/ping"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    assert_eq!(access.check(loopback(), &head), Ok(Route::Ping));
    assert_eq!(access.check(loopback(), &head), Ok(Route::Ping));
    assert_eq!(
        tailnet.asked(),
        1,
        "two requests inside the interval read the CLI once"
    );

    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(access.check(loopback(), &head), Ok(Route::Ping));
    assert_eq!(
        tailnet.asked(),
        2,
        "the first request after the interval reads the CLI again"
    );
}

#[test]
fn no_answer_of_this_server_carries_a_cors_header() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path(), FakeTailnet::answering());
    let path = format!("/{prefix}/api/ping");
    let headers: Vec<(&str, &str)> = vec![("Host", DNS), ("Tailscale-User-Login", OWNER)];

    let cases = [
        ("GET", path.clone(), headers.clone()),
        ("GET", format!("/{prefix}/nope"), headers.clone()),
        ("GET", "/nope".to_owned(), headers.clone()),
        (
            "GET",
            path.clone(),
            vec![("Host", "evil.example"), ("Tailscale-User-Login", OWNER)],
        ),
        (
            "GET",
            path.clone(),
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", "someone@example.com"),
            ],
        ),
        (
            "POST",
            path.clone(),
            vec![
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Content-Type", "text/plain"),
                ("Content-Length", "2"),
            ],
        ),
        ("POST", path, headers),
        ("GET", "/x".to_owned(), Vec::<(&str, &str)>::new()),
        ("BREW", "/x".to_owned(), Vec::<(&str, &str)>::new()),
    ];

    for (method, target, case_headers) in cases {
        let head = head_of(&request(method, &target, &case_headers));
        let answer = access.answer(loopback(), &head).bytes();
        let text = String::from_utf8_lossy(&answer).to_ascii_lowercase();
        assert!(
            !text.contains("access-control-"),
            "{method} `{target}` answered a CORS header: {text}"
        );
    }
}

// ------------------------------------------------------------------- helpers

/// An access state whose fake tailnet names [`DNS`]/[`OWNER`], plus the secret
/// prefix it generated, so a test can address the one route.
fn admitted_access(dir: &Path, tailnet: Arc<FakeTailnet>) -> (Access, String) {
    let store = phone_seam::store(dir);
    let current = store.current();
    let access = Access::new(tailnet as Arc<dyn Tailnet>, store, Limits::default());
    (access, current)
}

fn status_of_answer(answer: &str) -> u16 {
    answer
        .split("\r\n")
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse().ok())
        .expect("a status line")
}

fn body_of_answer(answer: &str) -> &str {
    answer
        .split_once("\r\n\r\n")
        .map(|(_head, body)| body)
        .expect("a body")
}

/// A tailnet whose read takes a moment and counts how many times it was asked.
struct SlowTailnet {
    asked: AtomicUsize,
    took: Duration,
}

impl Tailnet for SlowTailnet {
    fn facts(&self) -> Result<TailnetFacts, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.took);
        Ok(TailnetFacts {
            dns_name: DNS.to_owned(),
            login: OWNER.to_owned(),
        })
    }
}

#[test]
fn a_slow_tailnet_read_never_blocks_another_request() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let store = phone_seam::store(dir.path());
    let prefix = store.current();
    let slow = Arc::new(SlowTailnet {
        asked: AtomicUsize::new(0),
        took: Duration::from_millis(300),
    });
    let access = Arc::new(Access::new(
        Arc::clone(&slow) as Arc<dyn Tailnet>,
        store,
        Limits::default(),
    ));
    let head = head_of(&request(
        "GET",
        &format!("/{prefix}/api/ping"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    let first = ask_in_the_background(Arc::clone(&access), head.clone());
    // The first read is under way before the second request arrives: the fake
    // counts its own start, so the test waits on that observable instead of on a
    // sleep that a loaded machine is free to stretch.
    wait_until("the first read of the tailnet to start", || {
        slow.asked.load(Ordering::SeqCst) >= 1
    });
    let second = ask_in_the_background(Arc::clone(&access), head);

    assert_eq!(first.join().expect("the first request"), Ok(Route::Ping));
    assert_eq!(second.join().expect("the second request"), Ok(Route::Ping));
    assert_eq!(
        slow.asked.load(Ordering::SeqCst),
        2,
        "the second request read the CLI itself instead of waiting behind the first"
    );
}

fn ask_in_the_background(
    access: Arc<Access>,
    head: Head,
) -> std::thread::JoinHandle<Result<Route, Refusal>> {
    std::thread::spawn(move || access.check(loopback(), &head))
}

/// Waits for what a bounded wait is about, failing the test instead of hanging: a
/// thread that is already running is not this test's to poll deterministically,
/// and a bound is a bound.
fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("timed out waiting for {what}");
}

#[test]
fn a_hung_cli_answers_503_within_its_bound_and_never_holds_the_next_request() {
    // The real seam with a program that outlives its deadline: what a user with a
    // hung `tailscaled` sees, at the level a request reaches.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let program = slow_program(dir.path());
    let tailnet = Arc::new(
        CliTailnet::with_program(&program.to_string_lossy())
            .with_deadline(Duration::from_millis(300)),
    );
    let store = phone_seam::store(dir.path());
    let prefix = store.current();
    let access = Access::new(tailnet as Arc<dyn Tailnet>, store, Limits::default());
    let head = head_of(&request(
        "GET",
        &format!("/{prefix}/api/ping"),
        &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
    ));

    let started = Instant::now();
    let first = access.check(loopback(), &head);
    let waited = started.elapsed();
    let first_again = Instant::now();
    let second = access.check(loopback(), &head);
    let second_waited = first_again.elapsed();

    assert!(
        matches!(&first, Err(Refusal::Tailnet(reason)) if reason.contains("tailscale did not answer")),
        "the request is refused with the CLI's own reason: {first:?}"
    );
    assert!(
        waited < Duration::from_secs(2),
        "the request is answered inside the bound, not when the CLI finally exits: {waited:?}"
    );
    assert_eq!(second, first, "the next request is answered the same way");
    assert!(
        second_waited < Duration::from_millis(250),
        "and at once, from the cached answer: {second_waited:?}"
    );
}
