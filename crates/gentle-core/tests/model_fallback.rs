//! The model fallback policy (model-fallback T1, S1-S3).
//!
//! Two halves are pinned here: the CLOSED classification of a failed turn -
//! which causes move a chat to its next model and which never do - and the walk
//! of the chain the fallbacks store holds. The wording of the notice the user
//! reads is pinned in both languages, because it is the app's own sentence.
//!
//! Nothing here reads a file: the chain is built as the store's own document, so
//! the walk is exercised exactly as gentle-pi's `chainFor` / `pickModel` read it.

use std::collections::BTreeSet;

use gentle_core::chat::{
    category_of, chain_for, effective_profile, failure_of, falls_back, next_step, notice,
    reduce_chat_at, ChatItem, ChatRole, ChatState, ErrorCategory, Failure, CHAT_AGENT,
};
use gentle_core::i18n::Language;
use gentle_core::rpc::config_store::{
    FallbackStep, FallbacksDocument, PinsValue, ProfilesDocument,
};
use gentle_core::rpc::{RpcEvent, RpcMessage};
use serde_json::{json, Value};

/// One assistant message that ended with the provider's error, shaped as pi
/// sends it: the closed `stopReason: "error"` plus the provider's own text.
fn failed_turn(from_provider: &str, from_model: &str, message: &str) -> Value {
    json!({
        "role": "assistant",
        "content": [],
        "provider": from_provider,
        "model": from_model,
        "stopReason": "error",
        "errorMessage": message,
    })
}

/// The RPC event of that message's end.
fn ended(raw: Value) -> RpcEvent {
    RpcEvent::MessageEnd(RpcMessage {
        role: "assistant".to_owned(),
        raw,
    })
}

fn steps(models: &[(&str, Option<&str>)]) -> Vec<FallbackStep> {
    models
        .iter()
        .map(|(model, thinking)| FallbackStep {
            model: (*model).to_owned(),
            thinking: thinking.map(str::to_owned),
        })
        .collect()
}

fn document(profile: &str, agent: &str, chain: Vec<FallbackStep>) -> FallbacksDocument {
    let mut document = FallbacksDocument::default();
    document
        .profiles
        .entry(profile.to_owned())
        .or_default()
        .insert(agent.to_owned(), chain);
    document
}

// --- The classification of a failed turn (S1, S3) ---------------------------

/// The closed vocabulary of gentle-pi (lib/agents-protocol.ts), not a second
/// one: the causes that move a chat on, in the order the owner matches them.
#[test]
fn the_provider_error_of_a_turn_is_classified_as_the_owner_classifies_it() {
    let cases = [
        (
            "context length exceeded: maximum context is 200000 tokens",
            ErrorCategory::ContextLength,
        ),
        (
            "Claude quota exceeded - rate limit (five_hour)",
            ErrorCategory::Quota,
        ),
        ("Invalid API key provided", ErrorCategory::Auth),
        ("429 too many requests", ErrorCategory::RateLimit),
        ("socket hang up", ErrorCategory::Network),
        (
            "the server is overloaded",
            ErrorCategory::ProviderUnavailable,
        ),
        (
            "invalid_request_error: bad request",
            ErrorCategory::InvalidRequest,
        ),
    ];
    for (message, expected) in cases {
        let raw = failed_turn("anthropic", "claude-sonnet-4-5", message);
        assert_eq!(
            category_of(&raw),
            Some(expected),
            "{message}: the closed category of the failing turn"
        );
    }
}

/// A cause no keyword names still has a category: the HTTP status, read only in
/// a status position, exactly as the owner reads it.
#[test]
fn a_status_without_a_keyword_names_the_category_of_the_failure() {
    let cases = [
        ("Provider (403): no access", ErrorCategory::Auth),
        ("status 503", ErrorCategory::ProviderUnavailable),
        ("HTTP 401", ErrorCategory::Auth),
        ("408: request timed out", ErrorCategory::Timeout),
        ("400 bad payload", ErrorCategory::InvalidRequest),
    ];
    for (message, expected) in cases {
        let raw = failed_turn("openai", "gpt-5", message);
        assert_eq!(
            category_of(&raw),
            Some(expected),
            "{message}: the status names the category"
        );
    }
}

/// A turn that did not fail has no cause at all: the classifier never invents
/// one for a message the provider answered.
#[test]
fn a_turn_that_did_not_fail_has_no_cause() {
    let ok = json!({
        "role": "assistant",
        "content": [{"type": "text", "text": "done"}],
        "provider": "openai",
        "model": "gpt-5",
        "stopReason": "stop",
    });
    assert_eq!(category_of(&ok), None, "a finished turn has no cause");
    assert_eq!(failure_of(&ok), None, "and no failed turn to remember");
}

/// Which causes move the chat on: limits, unusable credentials and provider
/// trouble do, and a request problem never does, because another model would
/// fail it the same way.
#[test]
fn only_the_causes_the_owner_falls_back_on_move_the_chat_on() {
    for category in [
        ErrorCategory::Quota,
        ErrorCategory::Auth,
        ErrorCategory::RateLimit,
        ErrorCategory::ProviderUnavailable,
        ErrorCategory::Timeout,
        ErrorCategory::Network,
    ] {
        assert!(falls_back(category), "{category:?} falls back");
    }
    for category in [
        ErrorCategory::ContextLength,
        ErrorCategory::InvalidRequest,
        ErrorCategory::Unavailable,
    ] {
        assert!(!falls_back(category), "{category:?} never falls back");
    }
}

/// The failed turn names the model it came from, so the notice can say from ->
/// to: `provider/model`, the shape a chain step holds.
#[test]
fn the_failed_turn_names_the_model_it_came_from() {
    let raw = failed_turn("anthropic", "claude-sonnet-4-5", "429 too many requests");
    assert_eq!(
        failure_of(&raw),
        Some(Failure {
            from: "anthropic/claude-sonnet-4-5".to_owned(),
            category: ErrorCategory::RateLimit,
        })
    );
    // A provider that did not say which model it was is named `default`, the
    // word gentle-pi's own notice uses.
    let anonymous =
        json!({"role": "assistant", "content": [], "stopReason": "error", "errorMessage": "boom"});
    assert_eq!(
        failure_of(&anonymous).map(|failure| failure.from),
        Some("default".to_owned())
    );
}

// --- The walk of the chain (S1, S3) -----------------------------------------

/// The chat's own session walks the `orchestrator` chain, and a profile-wide
/// `*` chain is what an agent without one of its own takes.
#[test]
fn the_orchestrator_chain_wins_over_the_profile_wide_one() {
    let mut document = document("home", CHAT_AGENT, steps(&[("orx/backup", None)]));
    document
        .profiles
        .get_mut("home")
        .expect("the profile is there")
        .insert("*".to_owned(), steps(&[("orx/wide", None)]));

    assert_eq!(
        chain_for(&document, Some("home"), CHAT_AGENT)
            .iter()
            .map(|step| step.model.as_str())
            .collect::<Vec<_>>(),
        vec!["orx/backup"]
    );
    // An agent the profile does not name takes the profile-wide chain.
    assert_eq!(
        chain_for(&document, Some("home"), "worker")
            .iter()
            .map(|step| step.model.as_str())
            .collect::<Vec<_>>(),
        vec!["orx/wide"]
    );
    // A profile the store does not hold, and no profile at all, have no chain.
    assert!(chain_for(&document, Some("gone"), CHAT_AGENT).is_empty());
    assert!(chain_for(&document, None, CHAT_AGENT).is_empty());
}

/// Which profile the chat's chain belongs to: a valid pin outranks the global
/// `active` marker, exactly as every other reader of the two stores resolves it.
#[test]
fn a_valid_pin_outranks_the_global_active_marker() {
    let mut profiles = ProfilesDocument {
        active: Some("default".to_owned()),
        ..ProfilesDocument::default()
    };
    profiles
        .profiles
        .insert("team".to_owned(), Default::default());
    let pins = PinsValue {
        resolved: true,
        winner: Some(gentle_core::rpc::config_store::PinLayer {
            source: gentle_core::rpc::config_store::PinSource::Local,
            profile: Some("team".to_owned()),
        }),
        ..PinsValue::default()
    };
    assert_eq!(effective_profile(&profiles, &pins), Some("team"));

    // A pin that outranks nothing leaves the global marker in charge, and a
    // store with no marker names no profile at all.
    let unpinned = PinsValue::default();
    assert_eq!(effective_profile(&profiles, &unpinned), Some("default"));
    assert_eq!(
        effective_profile(&ProfilesDocument::default(), &unpinned),
        None
    );
}

/// The step the chat moves to is the first one of the chain that is not the
/// model that failed and that this episode has not tried, and the walk ends
/// where the chain does.
#[test]
fn the_next_step_skips_the_failed_model_and_the_ones_already_tried() {
    let chain = steps(&[
        ("orx/main", None),
        ("orx/backup", Some("high")),
        ("orx/last", None),
    ]);
    let mut tried = BTreeSet::new();
    // The walk starts with the model that just failed marked as tried, which is
    // what makes an episode walk its chain once.
    tried.insert("orx/main".to_owned());

    let first = next_step(&chain, Some("orx/main"), &tried).expect("a step is left");
    assert_eq!(first.model, "orx/backup", "the failed model is skipped");
    assert_eq!(
        first.thinking.as_deref(),
        Some("high"),
        "and its effort travels"
    );

    tried.insert("orx/backup".to_owned());
    let second = next_step(&chain, Some("orx/backup"), &tried).expect("a step is left");
    assert_eq!(second.model, "orx/last", "a tried step is skipped");

    tried.insert("orx/last".to_owned());
    assert_eq!(
        next_step(&chain, Some("orx/last"), &tried),
        None,
        "an exhausted chain moves nowhere"
    );
}

/// Today's behaviour, verbatim: no chain, or one that only holds the model that
/// failed, moves nothing at all (S3).
#[test]
fn a_chain_without_another_model_moves_nowhere() {
    let tried = BTreeSet::new();
    assert_eq!(next_step(&[], Some("orx/main"), &tried), None, "no chain");
    assert_eq!(
        next_step(&steps(&[("orx/main", None)]), Some("orx/main"), &tried),
        None,
        "the chain only names the model that failed"
    );
    // And a chain is walked again once the episode ended: nothing tried.
    assert_eq!(
        next_step(
            &steps(&[("orx/main", None), ("orx/backup", None)]),
            Some("orx/main"),
            &tried
        )
        .map(|step| step.model.as_str()),
        Some("orx/backup")
    );
}

// --- What the chat remembers and what it says (S2, S3) ----------------------

/// The reducer remembers the failed turn, keeps the error row exactly as it drew
/// it before, and forgets the failure once a turn works.
#[test]
fn the_reducer_remembers_the_failed_turn_until_a_turn_works() {
    let mut state = ChatState::default();
    state.push_message(ChatRole::Assistant, String::new(), true);
    state = reduce_chat_at(
        Language::En,
        state,
        &ended(failed_turn(
            "anthropic",
            "claude-opus-4",
            "Claude quota exceeded - rate limit (five_hour)",
        )),
        None,
    );

    assert_eq!(
        state.provider_failure,
        Some(Failure {
            from: "anthropic/claude-opus-4".to_owned(),
            category: ErrorCategory::Quota,
        }),
        "the failed turn and its model are remembered"
    );
    // PRESERVE: the row is the provider's text, flagged as a failure, exactly as
    // it was before this feature existed.
    let row = match state.items.first() {
        Some(ChatItem::Text(message)) => message,
        other => panic!("the error row must stay a text row, got {other:?}"),
    };
    assert_eq!(
        row.error.as_deref(),
        Some("Claude quota exceeded - rate limit (five_hour)")
    );
    assert!(!row.streaming, "the message is closed");

    // The turn that works ends the episode.
    let worked = json!({
        "role": "assistant",
        "content": [{"type": "text", "text": "back to work"}],
        "provider": "openai",
        "model": "gpt-5",
        "stopReason": "stop",
    });
    let mut next = state.clone();
    next.push_message(ChatRole::Assistant, String::new(), true);
    let next = reduce_chat_at(Language::En, next, &ended(worked), None);
    assert_eq!(next.provider_failure, None, "a turn that works ends it");
}

/// The notice names the model that failed, the one that continues and the cause,
/// in the language the app speaks.
#[test]
fn the_notice_names_from_to_and_the_cause() {
    let failure = Failure {
        from: "anthropic/claude-opus-4".to_owned(),
        category: ErrorCategory::RateLimit,
    };
    assert_eq!(
        notice(Language::En, &failure, "openai/gpt-5"),
        "anthropic/claude-opus-4 hit a rate limit; continuing on openai/gpt-5."
    );
    assert_eq!(
        notice(Language::Es, &failure, "openai/gpt-5"),
        "anthropic/claude-opus-4 alcanzó un límite de peticiones; sigue en openai/gpt-5."
    );

    let quota = Failure {
        from: "anthropic/claude-opus-4".to_owned(),
        category: ErrorCategory::Quota,
    };
    assert_eq!(
        notice(Language::En, &quota, "openai/gpt-5"),
        "anthropic/claude-opus-4 hit its usage limit; continuing on openai/gpt-5."
    );
    assert_eq!(
        notice(Language::Es, &quota, "openai/gpt-5"),
        "anthropic/claude-opus-4 alcanzó su límite de uso; sigue en openai/gpt-5."
    );
}

/// The prompt that resumes the work after the switch: the model's own
/// instruction, in English, naming what stopped and where the run continues.
#[test]
fn the_continuation_prompt_tells_the_new_model_where_to_continue() {
    let failure = Failure {
        from: "anthropic/claude-opus-4".to_owned(),
        category: ErrorCategory::Quota,
    };
    let prompt = gentle_core::chat::continue_prompt(&failure, "openai/gpt-5");
    assert!(prompt.contains("anthropic/claude-opus-4"), "{prompt}");
    assert!(prompt.contains("openai/gpt-5"), "{prompt}");
    assert!(prompt.contains("quota"), "{prompt}");
    assert!(prompt.contains("Continue"), "{prompt}");
}
