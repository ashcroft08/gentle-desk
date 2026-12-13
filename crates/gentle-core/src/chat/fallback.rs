//! The model fallback policy of a chat (model-fallback T1, S1-S3).
//!
//! gentle-pi's own policy is the rule this mirrors
//! (`lib/model-fallback-policy.ts` and `lib/agents-protocol.ts` of the shipped
//! package): a failed turn is classified into a CLOSED vocabulary, only the
//! causes a different model could survive move the chat on, and the chain that
//! moves it is the one `profile-fallbacks.json` holds for the profile in force
//! under the `orchestrator` key - or under the profile-wide `*` one.
//!
//! Everything here is pure: the classification reads one assistant message as pi
//! sent it, the walk reads the store's own document and the set of models this
//! episode already tried, and the two sentences are the app's own words from the
//! catalog. Nothing here reads a file, spawns anything or words an error the
//! provider said - that text stays the provider's, as it always was.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::i18n::{messages, Language};
use crate::rpc::config_store::{FallbackStep, FallbacksDocument, PinsValue, ProfilesDocument};

/// The agent key a chat's own session falls back under: gentle-pi's
/// `orchestrator`, which is the session the user is talking to.
pub const CHAT_AGENT: &str = "orchestrator";

/// The `from` a failed turn carries when the provider named no model.
const DEFAULT_FROM: &str = "default";

/// How much of one provider text is scanned, in characters. The text itself is
/// never kept here: the classification reads it and answers a category.
const ERROR_SCAN_MAX: usize = 4096;

/// How many diagnostics one message contributes to the scan.
const DIAGNOSTICS_SCAN_MAX: usize = 8;

/// The longest `rawStopReason` / diagnostic code read as a signal.
const IDENTIFIER_MAX: usize = 128;

/// The closed vocabulary of a terminal error (`lib/agents-protocol.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    Auth,
    RateLimit,
    Quota,
    ContextLength,
    Timeout,
    Network,
    ProviderUnavailable,
    InvalidRequest,
    Unavailable,
}

impl ErrorCategory {
    /// The category's own name, as gentle-pi spells it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auth => "auth",
            Self::RateLimit => "rate_limit",
            Self::Quota => "quota",
            Self::ContextLength => "context_length",
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::ProviderUnavailable => "provider_unavailable",
            Self::InvalidRequest => "invalid_request",
            Self::Unavailable => "unavailable",
        }
    }
}

/// One turn that failed at the provider, with the model it came from.
///
/// `from` is `provider/model`, the shape a chain step holds, so a notice can say
/// from -> to without translating either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub from: String,
    pub category: ErrorCategory,
}

/// The cause of a turn that ended with `stopReason: "error"`, or `None` when the
/// message is not a failed assistant turn at all.
///
/// The signals are the ones the owner reads: the provider's own text (bounded),
/// a structured `rawStopReason` and the diagnostics' error codes. The first
/// keyword match wins, in the owner's order, and only a status in a status
/// position names a category when no keyword does.
pub fn category_of(raw: &Value) -> Option<ErrorCategory> {
    if raw.get("stopReason").and_then(Value::as_str) != Some("error") {
        return None;
    }
    let signals = signals(raw);
    Some(classify(&signals))
}

/// [`category_of`] with the model the turn came from.
pub fn failure_of(raw: &Value) -> Option<Failure> {
    let category = category_of(raw)?;
    let model = |field: &str| {
        raw.get(field)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let from = match (model("provider"), model("model")) {
        (Some(provider), Some(model)) => format!("{provider}/{model}"),
        _ => DEFAULT_FROM.to_owned(),
    };
    Some(Failure { from, category })
}

/// The owner's rule, category for category: limits, unusable credentials and
/// provider trouble move the chat on, and a request problem never does, because
/// another model would fail it the same way.
pub fn falls_back(category: ErrorCategory) -> bool {
    matches!(
        category,
        ErrorCategory::Quota
            | ErrorCategory::Auth
            | ErrorCategory::RateLimit
            | ErrorCategory::ProviderUnavailable
            | ErrorCategory::Timeout
            | ErrorCategory::Network
    )
}

/// The chain `agent` falls back on under `profile`: its own, else the profile's
/// `*` chain, else none (`chainFor` of `lib/model-fallback-store.ts`).
pub fn chain_for<'a>(
    fallbacks: &'a FallbacksDocument,
    profile: Option<&str>,
    agent: &str,
) -> &'a [FallbackStep] {
    let Some(profile) = profile else {
        return &[];
    };
    let Some(chains) = fallbacks.profiles.get(profile) else {
        return &[];
    };
    chains
        .get(agent)
        .or_else(|| chains.get(crate::rpc::config_store::DEFAULT_CHAIN_KEY))
        .map_or(&[], Vec::as_slice)
}

/// The profile whose chains this chat's session walks: a pin that still names a
/// profile the store defines outranks the global `active` marker, exactly as
/// every other reader of the two stores resolves it.
pub fn effective_profile<'a>(
    profiles: &'a ProfilesDocument,
    pins: &'a PinsValue,
) -> Option<&'a str> {
    if pins.resolved {
        if let Some(profile) = pins.winner.as_ref().and_then(|pin| pin.profile.as_deref()) {
            return Some(profile);
        }
    }
    profiles.active.as_deref()
}

/// The step the chat moves to: the first one of the chain that is neither the
/// model that just failed nor one this episode already tried.
///
/// `None` is the answer that keeps today's behaviour: no chain, a chain that
/// only names the model that failed, and an exhausted chain all move nowhere.
pub fn next_step<'a>(
    chain: &'a [FallbackStep],
    current: Option<&str>,
    tried: &BTreeSet<String>,
) -> Option<&'a FallbackStep> {
    chain
        .iter()
        .find(|step| Some(step.model.as_str()) != current && !tried.contains(step.model.as_str()))
}

/// `provider/model` split where the provider ends: the first `/`, as the owner's
/// `parseModelRef` reads it.
pub fn split_model(model: &str) -> Option<(&str, &str)> {
    let (provider, id) = model.split_once('/')?;
    if provider.is_empty() || id.is_empty() {
        return None;
    }
    Some((provider, id))
}

/// The one line the user reads after a switch: from -> to and the cause, in the
/// language the app speaks.
pub fn notice(language: Language, failure: &Failure, to: &str) -> String {
    messages::model_fallback_notice(
        language,
        &failure.from,
        to,
        messages::model_failure_reason(language, failure.category),
    )
}

/// The prompt that resumes the work on the new model: what stopped, where the
/// run continues, and what not to repeat.
///
/// English on purpose and never translated: it is the model's instruction, not a
/// message to the user.
pub fn continue_prompt(failure: &Failure, to: &str) -> String {
    format!(
        "The previous model ({}) stopped with a provider error ({}). You are now running on {to}. \
         Continue the task from where it stopped; do not repeat steps that already completed.",
        failure.from,
        failure.category.as_str()
    )
}

/// The bounded, structured signals one failed message offers for the scan.
fn signals(raw: &Value) -> Vec<String> {
    let mut signals = Vec::new();
    if let Some(text) = raw.get("errorMessage").and_then(Value::as_str) {
        signals.push(text.chars().take(ERROR_SCAN_MAX).collect());
    }
    if let Some(reason) = raw.get("rawStopReason").and_then(Value::as_str) {
        if is_identifier(reason) {
            signals.push(reason.to_owned());
        }
    }
    if let Some(diagnostics) = raw.get("diagnostics").and_then(Value::as_array) {
        for diagnostic in diagnostics.iter().take(DIAGNOSTICS_SCAN_MAX) {
            let code = diagnostic.get("error").and_then(|error| error.get("code"));
            match code {
                Some(Value::Number(number)) => signals.push(number.to_string()),
                Some(Value::String(text)) if is_identifier(text) => signals.push(text.clone()),
                _ => {}
            }
        }
    }
    signals.retain(|signal| !signal.is_empty());
    signals
}

/// A short structured identifier: the shapes the owner reads as a signal.
fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    let rest = &text[first.len_utf8()..];
    rest.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-'))
        && text.chars().count() <= IDENTIFIER_MAX
}

/// The owner's keyword table, in the owner's order: the specific causes before
/// the generic statuses they share.
///
/// Each pattern is matched against the signal with the separators the owner's
/// regexes allow removed (`time.?out` and `time out` are the same word here), so
/// one small matcher replaces nine regular expressions.
const KEYWORDS: &[(ErrorCategory, &[&str])] = &[
    (
        ErrorCategory::ContextLength,
        &[
            "contextlength",
            "contextwindow",
            "maximumcontext",
            "promptistoolong",
            "toomanytokens",
        ],
    ),
    (
        ErrorCategory::Quota,
        &[
            "quota",
            "billing",
            "outofbudget",
            "usagelimit",
            "creditbalance",
        ],
    ),
    (
        ErrorCategory::Auth,
        &[
            "unauthorized",
            "unauthorised",
            "forbidden",
            "authenticat",
            "apikey",
            "permissiondenied",
        ],
    ),
    (ErrorCategory::RateLimit, &["ratelimit", "toomanyrequests"]),
    (
        ErrorCategory::Timeout,
        &["timeout", "timedout", "deadlineexceeded"],
    ),
    (
        ErrorCategory::Network,
        &[
            "network",
            "connection",
            "websocket",
            "econnreset",
            "econnrefused",
            "econnaborted",
            "enotfound",
            "eaiagain",
            "fetchfailed",
            "sockethangup",
            "othersideclosed",
        ],
    ),
    (
        ErrorCategory::ProviderUnavailable,
        &[
            "overloaded",
            "unavailable",
            "servererror",
            "internalerror",
            "serverbusy",
            "capacity",
            "highdemand",
        ],
    ),
    (
        ErrorCategory::InvalidRequest,
        &["invalidrequest", "badrequest"],
    ),
];

fn classify(signals: &[String]) -> ErrorCategory {
    let folded: Vec<String> = signals.iter().map(|signal| fold(signal)).collect();
    for (category, needles) in KEYWORDS {
        if folded
            .iter()
            .any(|signal| needles.iter().any(|needle| signal.contains(needle)))
        {
            return *category;
        }
    }
    for signal in signals {
        if let Some(status) = status_in(signal) {
            return status_category(status);
        }
    }
    ErrorCategory::Unavailable
}

/// One signal with its separators dropped and its letters lowered, so the
/// owner's `.?` and `\s+` patterns are plain substrings.
fn fold(signal: &str) -> String {
    signal
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The status of a signal, read only in a status position: at the start, in
/// parentheses, or after `status` / `status code` / `HTTP`.
fn status_in(signal: &str) -> Option<u16> {
    let lowered = signal.to_ascii_lowercase();
    let digits_at = |start: usize| -> Option<u16> {
        let rest = lowered.get(start..)?;
        let mut chars = rest.chars();
        let first = chars.next()?;
        if first != '4' && first != '5' {
            return None;
        }
        let mut length = 1;
        for c in rest[1..].chars() {
            if !c.is_ascii_digit() || length == 3 {
                break;
            }
            length += 1;
        }
        if length != 3 {
            return None;
        }
        let after = rest[3..].chars().next();
        let closes = match after {
            None => true,
            Some(c) => c.is_whitespace() || matches!(c, ')' | ':' | ',' | '{' | ']'),
        };
        if !closes {
            return None;
        }
        rest[..3].parse().ok()
    };
    let trimmed = lowered.trim_start();
    let leading = lowered.len() - trimmed.len();
    if let Some(status) = digits_at(leading) {
        return Some(status);
    }
    if let Some(at) = lowered.find('(') {
        if let Some(status) = digits_at(at + 1) {
            return Some(status);
        }
    }
    for label in ["status code", "status", "http"] {
        let mut from = 0;
        while let Some(at) = lowered[from..].find(label) {
            let mut next = at + from + label.len();
            if let Some(rest) = lowered.get(next..) {
                let colon = rest.starts_with(':');
                next += usize::from(colon);
                while lowered[next..].starts_with(|c: char| c.is_whitespace()) {
                    next += 1;
                }
                if let Some(status) = digits_at(next) {
                    return Some(status);
                }
            }
            from = at + from + label.len();
        }
    }
    None
}

fn status_category(status: u16) -> ErrorCategory {
    match status {
        401 | 403 => ErrorCategory::Auth,
        429 => ErrorCategory::RateLimit,
        408 | 504 => ErrorCategory::Timeout,
        500..=599 => ErrorCategory::ProviderUnavailable,
        _ => ErrorCategory::InvalidRequest,
    }
}
