//! The phone's own shell, served by the same server (phone-access S5): the PWA's
//! built files under the secret prefix, their media types, their `Cache-Control`,
//! and the placeholder a build without a bundle answers.
//!
//! Nothing here depends on whether THIS machine ran `npm run build`: the rules
//! are pinned against a table a test writes (`page_of`), and the bundle the binary
//! really carries is checked for its own invariants - so a CI checkout with no
//! built bundle passes the same suite a full build does.
//!
//! `mod phone_seam` is the fixture the phone tests share: a fake tailnet behind
//! the trait, so no test starts a real `tailscale` and no test opens a port.

mod phone_seam;

use std::path::Path;
use std::sync::Arc;

use gentle_desk_lib::phone::{
    all, cache_of, get, is_hashed, mime_of, page_of, Access, Embedded, Limits, Refusal, Route,
    Tailnet, INDEX, PLACEHOLDER, SERVICE_WORKER,
};
use phone_seam::{head_of, request, store, FakeTailnet, DNS, OWNER};

/// A built bundle as a test writes it: one of each kind of file the real one has.
const TABLE: &[Embedded] = &[
    (
        "index.html",
        br#"<!doctype html><link rel="manifest" href="./manifest.webmanifest"><div id="app"></div>"#,
    ),
    (SERVICE_WORKER, b"self.addEventListener('install', () => {})"),
    ("manifest.webmanifest", b"{\"display\":\"standalone\"}"),
    ("assets/index-a1b2c3d4.js", b"console.log('shell')"),
    ("assets/index-a1b2c3d4.css", b"body{margin:0}"),
    ("icons/icon-192.png", b"\x89PNG\r\n\x1a\n"),
];

/// The one answer for `path` out of [`TABLE`].
fn answer(path: &str) -> gentle_desk_lib::phone::Response {
    page_of(TABLE, path)
}

#[test]
fn every_kind_of_shell_file_states_its_own_type_and_its_own_cache_rule() {
    // The entry point: HTML, and never cached - a stale one would pin a stale app.
    let index = answer("");
    assert_eq!(index.status(), 200);
    assert_eq!(index.content_type(), "text/html; charset=utf-8");
    assert_eq!(index.cache(), "no-store");
    assert_eq!(index.body(), TABLE[0].1, "the prefix itself is index.html");
    assert_eq!(
        answer("index.html").body(),
        index.body(),
        "the same file, named or not"
    );

    // The service worker: JavaScript and never cached, for the same reason.
    let worker = answer(SERVICE_WORKER);
    assert_eq!(worker.status(), 200);
    assert_eq!(worker.content_type(), "text/javascript; charset=utf-8");
    assert_eq!(worker.cache(), "no-store");

    // The manifest: its own media type (a PWA's manifest is not `application/json`).
    let manifest = answer("manifest.webmanifest");
    assert_eq!(manifest.content_type(), "application/manifest+json");
    assert_eq!(manifest.cache(), "public, max-age=3600");

    // A hashed chunk: its name IS its content, so it is immutable for ever.
    let chunk = answer("assets/index-a1b2c3d4.js");
    assert_eq!(chunk.content_type(), "text/javascript; charset=utf-8");
    assert_eq!(chunk.cache(), "public, max-age=31536000, immutable");
    assert_eq!(
        answer("assets/index-a1b2c3d4.css").cache(),
        "public, max-age=31536000, immutable"
    );

    // An icon: an image, and the plain hour.
    let icon = answer("icons/icon-192.png");
    assert_eq!(icon.content_type(), "image/png");
    assert_eq!(icon.cache(), "public, max-age=3600");

    // A file the build does not carry is honestly absent.
    assert_eq!(answer("assets/index-deadbeef.js").status(), 404);
    assert_eq!(answer("nope.txt").status(), 404);
}

#[test]
fn a_build_without_the_bundle_answers_a_placeholder_instead_of_failing() {
    // CI, `cargo test` and a fresh checkout compile before anything ran
    // `npm run build`: the shell says so, in one page, and nothing else pretends
    // to be there.
    for path in ["", "index.html"] {
        let shell = page_of(&[], path);
        assert_eq!(shell.status(), 200, "the shell still answers at `{path}`");
        assert_eq!(shell.content_type(), "text/html; charset=utf-8");
        assert_eq!(shell.cache(), "no-store");
        let text = String::from_utf8(shell.body().to_vec()).expect("the placeholder is UTF-8");
        assert!(
            text.contains("npm run build"),
            "the placeholder says how the bundle is built: {text}"
        );
        assert_eq!(text, PLACEHOLDER, "the one page this build carries");
        assert!(
            !text.contains("/api/"),
            "and it never hints at an API route the phone cannot use yet"
        );
    }

    for path in [
        SERVICE_WORKER,
        "manifest.webmanifest",
        "assets/x-abcdef12.js",
    ] {
        assert_eq!(
            page_of(&[], path).status(),
            404,
            "`{path}` is not invented when the bundle is missing"
        );
    }
}

#[test]
fn a_path_that_climbs_out_of_the_bundle_finds_nothing_to_read() {
    // There is no filesystem behind this module: a traversal is a name no entry
    // has. The router hands it over as one path (it strips the prefix and
    // nothing else) and the lookup answers a 404 - never a file outside.
    for path in [
        "../tauri.conf.json",
        "../../src-tauri/tauri.conf.json",
        "assets/../../tauri.conf.json",
        "/etc/passwd",
        "%2e%2e/tauri.conf.json",
        "assets",
    ] {
        assert_eq!(page_of(TABLE, path).status(), 404, "`{path}` names nothing");
    }
}

#[test]
fn the_router_sees_the_shell_only_under_the_prefix_and_only_as_a_get() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path());

    let route = |method: &str, target: &str| {
        let head = head_of(&request(
            method,
            target,
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        access.check(loopback(), &head)
    };
    let asset = |path: &str| Ok(Route::Asset(path.to_owned()));

    assert_eq!(route("GET", &format!("/{prefix}/")), asset(""));
    assert_eq!(route("GET", &format!("/{prefix}")), asset(""));
    assert_eq!(
        route("GET", &format!("/{prefix}/index.html")),
        asset("index.html")
    );
    assert_eq!(
        route("GET", &format!("/{prefix}/assets/index-a1b2c3d4.js")),
        asset("assets/index-a1b2c3d4.js")
    );
    assert_eq!(
        route("HEAD", &format!("/{prefix}/sw.js")),
        asset("sw.js"),
        "a HEAD of the same file reaches the same route"
    );
    assert_eq!(
        route("GET", &format!("/{prefix}/assets/index-a1b2c3d4.js?v=2")),
        asset("assets/index-a1b2c3d4.js"),
        "a query names the same file"
    );

    // Nothing outside the secret is served: `prefix_allows` refuses the path
    // before any router sees it, so an answer outside the prefix is the same one
    // an unknown route inside it is (`Refusal::Prefix`, a bare 404).
    for target in ["/", "/index.html", "/assets/index-a1b2c3d4.js"] {
        assert_eq!(
            route("GET", target),
            Err(Refusal::Prefix),
            "`{target}` is outside this bundle's prefix"
        );
    }
    assert_eq!(
        route("GET", &format!("/{}/index.html", "0".repeat(64))),
        Err(Refusal::Prefix),
        "another prefix is not this bundle"
    );
    // No other method is a route at all: the same-site layer refuses one that
    // carries no evidence, and one that DOES carry it - the shape a page of this
    // app would send - reaches no route either. Phase 2's mutating routes are
    // their own task and their own verifier (S6).
    for method in ["POST", "PUT", "DELETE", "PATCH"] {
        let bare = head_of(&request(
            method,
            &format!("/{prefix}/index.html"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        assert_eq!(access.check(loopback(), &bare), Err(Refusal::SameSite));

        let same_origin = head_of(&request(
            method,
            &format!("/{prefix}/index.html"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", "2"),
            ],
        ));
        assert_eq!(
            access.check(loopback(), &same_origin),
            Ok(Route::NotFound),
            "{method} reaches no route, whatever it proves about itself"
        );
    }
}

#[test]
fn the_shell_answers_at_the_prefix_with_or_without_its_body() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (access, prefix) = admitted_access(dir.path());
    let answered = |method: &str| {
        let head = head_of(&request(
            method,
            &format!("/{prefix}/"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ));
        access.answer(loopback(), &head)
    };

    let whole = answered("GET");
    assert_eq!(whole.status(), 200);
    assert_eq!(whole.content_type(), "text/html; charset=utf-8");
    assert_eq!(whole.cache(), "no-store");
    assert!(!whole.body().is_empty(), "the shell or its placeholder");

    let head = answered("HEAD");
    assert_eq!(head.status(), 200);
    assert_eq!(head.cache(), whole.cache());
    assert!(!head.is_stream());
    assert!(
        head.bytes().ends_with(b"\r\n\r\n"),
        "a HEAD carries the head and no body"
    );
}

#[test]
fn the_bundle_this_binary_carries_only_names_paths_it_can_type() {
    let mut seen = Vec::new();
    for (path, body) in all() {
        assert!(!path.is_empty(), "an empty served path names nothing");
        assert!(
            !path.starts_with('/') && !path.split('/').any(|part| part == ".."),
            "`{path}` must be a path INSIDE the bundle"
        );
        assert!(
            !seen.contains(path),
            "`{path}` is carried twice, and a lookup would answer only one"
        );
        assert!(!body.is_empty(), "`{path}` is empty");
        assert_ne!(
            mime_of(path),
            "application/octet-stream",
            "`{path}` has no media type: add one to `assets::mime_of`"
        );
        if is_hashed(path) {
            assert!(
                cache_of(path).contains("immutable"),
                "a hashed chunk is cached for ever"
            );
        }
        seen.push(*path);
    }
    let mut sorted = seen.clone();
    sorted.sort();
    assert_eq!(seen, sorted, "the table is served in path order");
    assert_eq!(cache_of(INDEX), "no-store");
    assert_eq!(cache_of(SERVICE_WORKER), "no-store");

    // Either this build carries a shell, or it answers the placeholder: both are
    // a working build, and neither is a compile error.
    if let Some((_, body)) = get(INDEX) {
        assert!(!body.is_empty());
    } else {
        assert!(all().is_empty(), "no bundle means no table at all");
    }
}

// ------------------------------------------------------------------- helpers

/// A loopback peer, the only kind this server can ever see.
fn loopback() -> std::net::IpAddr {
    std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
}

/// An access state whose fake tailnet names [`DNS`] and [`OWNER`], plus the
/// secret prefix it generated.
fn admitted_access(dir: &Path) -> (Access, String) {
    let store = store(dir);
    let prefix = store.current();
    let tailnet = FakeTailnet::answering();
    let access = Access::new(
        Arc::clone(&tailnet) as Arc<dyn Tailnet>,
        store,
        Limits::default(),
    );
    (access, prefix)
}
