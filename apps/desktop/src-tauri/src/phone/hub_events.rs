//! The agent-to-hub moment endpoint (ADR 0006, T4): `POST /hub-events/v1/moment`.
//!
//! A paired agent reports its finished reply here, outside the phone's secret
//! prefix and outside the agent surface `/hub/v1`. The request is authenticated
//! with `Authorization: Bearer <pairing token>`: the token must equal one of the
//! paired machines in the hub's `hub-machines.json` (compared in constant time
//! against each stored token) and the machine name comes from the registry,
//! never from the request. A missing, malformed or unknown token answers the
//! phone's bare `404 not found` and touches nothing.
//!
//! The body is strict JSON and bounded by [`HUB_MOMENT_MAX_BODY_BYTES`]:
//! `{"kind":"done","chat_title":"…"}`. Unknown, missing or wrongly typed fields,
//! a kind other than `done`, a blank or overlong title and a body past the bound
//! answer fixed typed 4xx refusals. No token, path or base URL ever leaves in an
//! answer.

use serde::Deserialize;

use super::access::Route;
use super::admission;
use super::head::Head;
use super::refusal::Refusal;

/// The path prefix of the agent-to-hub events surface. It never overlaps the
/// phone's secret prefix or the agent's [`HUB_PATH_PREFIX`](super::HUB_PATH_PREFIX).
pub const HUB_EVENTS_PATH_PREFIX: &str = "/hub-events/v1";

/// The one moment route an agent reports to.
pub const HUB_EVENTS_MOMENT_PATH: &str = "/hub-events/v1/moment";

/// How large one moment request body may be.
pub const HUB_MOMENT_MAX_BODY_BYTES: usize = 4 * 1024;

/// The most characters of a chat title a moment body accepts.
pub const MAX_HUB_MOMENT_CHAT_TITLE_CHARS: usize = 200;

/// Whether `path` belongs to the agent-to-hub events entry point.
pub fn is_hub_events_path(path: &str) -> bool {
    path == HUB_EVENTS_PATH_PREFIX
        || path
            .strip_prefix(HUB_EVENTS_PATH_PREFIX)
            .is_some_and(|rest| rest.starts_with('/'))
        || path == "/hub-events"
        || path.starts_with("/hub-events/")
}

/// The bearer token of `head`, or `None` when the header is absent, repeated,
/// not a Bearer scheme or carries control bytes. The token itself is compared
/// against the hub's paired machines by the caller.
pub fn bearer_token(head: &Head) -> Option<&str> {
    let value = admission::unique(head, "authorization").ok().flatten()?;
    let (scheme, given) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    if given.is_empty() || given.chars().any(char::is_control) {
        return None;
    }
    Some(given)
}

/// The closed route of the agent-to-hub events entry point: one method, one
/// path and no query. Unknown paths are the phone's bare 404; a wrong method on
/// the one path is the same 405 every route answers.
pub fn route(method: &str, path: &str, query: &str, machine: String) -> Result<Route, Refusal> {
    if path != HUB_EVENTS_MOMENT_PATH || !query.is_empty() {
        return Err(Refusal::Prefix);
    }
    if method != "POST" {
        return Err(Refusal::Method);
    }
    Ok(Route::HubMoment { machine })
}

/// Parse one strict moment body and return its bounded chat title. Unknown,
/// missing or wrongly typed fields, a kind other than `done` and a blank,
/// control-carrying or overlong title are the same typed 400.
pub fn parse_moment(body: &str) -> Result<String, Refusal> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Body {
        kind: String,
        chat_title: String,
    }

    let parsed: Body = serde_json::from_str(body).map_err(|_error| Refusal::Body)?;
    if parsed.kind != "done" {
        return Err(Refusal::Body);
    }
    let title = parsed.chat_title.trim();
    if title.is_empty()
        || title.chars().any(char::is_control)
        || title.chars().count() > MAX_HUB_MOMENT_CHAT_TITLE_CHARS
    {
        return Err(Refusal::Body);
    }
    Ok(title.to_owned())
}
