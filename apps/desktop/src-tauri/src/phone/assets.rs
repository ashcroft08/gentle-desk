//! The phone's shell, served from inside the binary (phone-access S5).
//!
//! The PWA is a BUILD OF ITS OWN (`apps/desktop/phone`): its own Vite entry, so
//! the window's page and the phone's page never share a bundle. This module is
//! how its output reaches the phone without a second process, a static file
//! folder or an asset protocol: `build.rs` reads the built folder once per build
//! and writes a table of `include_bytes!` entries, which is what [`EMBEDDED`]
//! is - no crate, no runtime read, and a binary that carries its own UI.
//!
//! Three rules, and they are all here because they are all about a path a client
//! chose:
//!
//! 1. **A path is looked up, never resolved.** There is no filesystem and no
//!    joining of segments: a request names an entry of the table or it names
//!    nothing. `..`, an absolute path and a percent-encoded trick therefore
//!    cannot leave anything, because there is nothing to leave.
//! 2. **A missing entry is a 404, and the shell is the one placeholder.** A
//!    build with no phone bundle in it (CI, a plain `cargo test`) answers the ONE
//!    page of [`PLACEHOLDER`] at the shell's own paths and a 404 everywhere else,
//!    so it never fails to compile and never pretends to be a working app.
//! 3. **The cache policy belongs to the file, not to the route.** The shell's
//!    entry point and its service worker are `no-store` (a stale one would pin a
//!    stale app), a hashed chunk is immutable forever (its name is its content),
//!    and everything else - the manifest, the icons - is cacheable for an hour.
//!    Nothing of the API is ever touched by this module.

use super::response::{Response, PLACEHOLDER_POLICY, SHELL_POLICY};

/// One file of the built shell: the path it is served at, relative to the
/// prefix, and its bytes.
pub type Embedded = (&'static str, &'static [u8]);

/// The table `build.rs` writes: every file of the built folder, sorted by path,
/// or an empty table when the folder was not built.
pub static EMBEDDED: &[Embedded] = include!(concat!(env!("OUT_DIR"), "/phone_assets.rs"));

/// The page a build without a phone bundle answers with, instead of a compile
/// error: it says what is missing and how the bundle is built.
pub const PLACEHOLDER: &str = include_str!("placeholder.html");

/// The shell entry point: what `/<prefix>/` names.
pub const INDEX: &str = "index.html";

/// The service worker's file name, the one static file that must never be
/// cached by the browser (a stale one would keep serving a stale shell).
pub const SERVICE_WORKER: &str = "sw.js";

/// Whether this build carries a built phone bundle at all.
pub fn built() -> bool {
    !EMBEDDED.is_empty()
}

/// Every embedded file, in path order.
pub fn all() -> &'static [Embedded] {
    EMBEDDED
}

/// The one file `path` names, if this build carries it.
pub fn get(path: &str) -> Option<Embedded> {
    lookup(EMBEDDED, path)
}

/// The answer for one path under the prefix, out of the built shell.
pub fn page(path: &str) -> Response {
    page_of(EMBEDDED, path)
}

/// The same answer out of any table, which is how the rules below are tested
/// without depending on whether this machine built the bundle.
pub fn page_of(table: &[Embedded], path: &str) -> Response {
    let wanted = if path.is_empty() { INDEX } else { path };
    match lookup(table, wanted) {
        Some((_path, body)) => Response::new(200, mime_of(wanted), body.to_vec())
            .cache_control(cache_of(wanted))
            // The shell's own policy: the one its build satisfies (S3).
            .content_policy(SHELL_POLICY),
        // The shell itself is what a build without a bundle still answers, so a
        // phone that opens the address reads WHY it is empty. Anything deeper
        // (a chunk, the manifest, the worker) is honestly absent.
        None if wanted == INDEX => {
            Response::new(
                200,
                "text/html; charset=utf-8",
                PLACEHOLDER.as_bytes().to_vec(),
            )
            // Its one inline `<style>` block is the only inline style of this
            // server, so it is the only policy that allows one.
            .content_policy(PLACEHOLDER_POLICY)
        }
        None => Response::not_found(),
    }
}

/// One entry of `table`, by its exact path.
fn lookup(table: &[Embedded], path: &str) -> Option<Embedded> {
    table.iter().copied().find(|(name, _body)| *name == path)
}

/// The media type of `path`, from its extension. Every type here is stated
/// exactly and paired with `X-Content-Type-Options: nosniff` (`response.rs`), so
/// a browser never guesses what a byte is.
pub fn mime_of(path: &str) -> &'static str {
    match extension(path).as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The `Cache-Control` of `path` (see the module's rule 3).
pub fn cache_of(path: &str) -> &'static str {
    if path == INDEX || path == SERVICE_WORKER {
        // The entry point and the worker are the two files whose staleness pins
        // a whole stale app: the worker's own update check reads them, so a
        // cache in front of them would keep an old version alive for ever.
        return "no-store";
    }
    if is_hashed(path) {
        // A hashed chunk's name IS its content, so it can never be wrong.
        return "public, max-age=31536000, immutable";
    }
    "public, max-age=3600"
}

/// Whether `path` is a content-hashed build chunk: under `assets/`, with a
/// `-<hash>` segment in its stem (`assets/index-a1b2c3d4.js`). A file whose name
/// is not its content must not be cached forever.
pub fn is_hashed(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("assets/") else {
        return false;
    };
    let stem = rest.rsplit_once('.').map_or(rest, |(stem, _ext)| stem);
    match stem.rsplit_once('-') {
        Some((_base, hash)) => {
            hash.len() >= 8 && hash.chars().all(|glyph| glyph.is_ascii_alphanumeric())
        }
        None => false,
    }
}

/// The extension of a path, lowercased, without its dot.
fn extension(path: &str) -> String {
    match path.rsplit_once('.') {
        Some((_stem, ext)) => ext.to_ascii_lowercase(),
        None => String::new(),
    }
}
