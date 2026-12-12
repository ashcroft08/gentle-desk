//! Clearing this chat's SESSION profile binding over `/gentle:desktop`'s
//! `clear_profile_binding` (profile-management T5, S7).
//!
//! The binding is the profile one Pi session routes its subagents with, and it is
//! not a store: it lives in the session's own record, which is why nothing of it
//! is written with `set_config` and why the app has no other way to reach it. The
//! owner's own module (`lib/desktop-rpc-profile-binding.ts`, read 2026-12) is the
//! ground this contract stands on:
//!
//! - `params` must be an EMPTY object: any key is `invalid_request`, so
//!   [`clear_profile_binding_params`] has nothing to say and says nothing;
//! - the answer is `{ status, changed, binding }`, where `status` is `cleared`,
//!   `unchanged` or `not_cleared` (the owner's own warning case, which may still
//!   have moved the store), `changed` says whether the binding differs from what
//!   it was, and `binding` is the state AFTER the call;
//! - a refusal is `invalid_request`, `profile_apply_busy` while an apply runs, or
//!   `profiles_unavailable` when no owner answers (or the owner predates the
//!   method).
//!
//! What a clear does NOT do is re-route the live chat: the owner's own copy of
//! `/gentle:profiles clear` says "New launches go back to ... The live orchestrator
//! is unchanged", so this contract carries no claim about a running turn and the
//! page's one line says exactly that.
//!
//! As in [`super::profile_apply`], every failure is a typed outcome: the method is
//! only written when the child's `capabilities` advertised it, and an inactive
//! host, a timeout, a closed child, an unparsable payload or a refusal is
//! reported, never raised.

use std::fmt;

use serde_json::{json, Value};

use super::answer::{
    as_object, optional_object, optional_str, required_bool, required_str, AnswerError,
};
use super::desktop::{
    DesktopChannel, DesktopClient, DesktopError, DesktopOutcome, NoAnswer, RequestError,
};

/// The method that clears this session's profile binding.
pub const CLEAR_PROFILE_BINDING: &str = "clear_profile_binding";

/// Which profile a session routes with, as the owner's own `kind` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileBindingKind {
    /// Chosen for this session: the only kind a clear takes away.
    Explicit,
    /// The profile the session started with (frozen at its start).
    Inherited,
    /// Follows the shared layers live (`GENTLE_PI_PROFILE_FOLLOW`).
    Follow,
    /// A child session reading the layers.
    Live,
}

impl ProfileBindingKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "explicit" => Some(Self::Explicit),
            "inherited" => Some(Self::Inherited),
            "follow" => Some(Self::Follow),
            "live" => Some(Self::Live),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Explicit => "explicit",
            Self::Inherited => "inherited",
            Self::Follow => "follow",
            Self::Live => "live",
        }
    }
}

/// Where the profile a session routes with came from, as the owner names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileBindingOrigin {
    /// Chosen for this session.
    Session,
    /// The clone-wide pin.
    Local,
    /// The repository declaration.
    Repo,
    /// The global layer's `active`.
    Global,
}

impl ProfileBindingOrigin {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "session" => Some(Self::Session),
            "local" => Some(Self::Local),
            "repo" => Some(Self::Repo),
            "global" => Some(Self::Global),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Local => "local",
            Self::Repo => "repo",
            Self::Global => "global",
        }
    }
}

/// The profile a session routes its subagents with: the owner's own answer.
///
/// `profile` is `None` for the routing WITHOUT a profile, which is one of the two
/// states a clear goes back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileBinding {
    pub kind: ProfileBindingKind,
    pub profile: Option<String>,
    pub origin: Option<ProfileBindingOrigin>,
}

/// What one clear came to, as the owner's own `status` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileClearStatus {
    /// The binding store changed.
    Cleared,
    /// There was nothing to clear.
    Unchanged,
    /// The owner warned (an unreadable session record, unavailable authority): the
    /// binding may or may not have moved, and `changed` says which.
    NotCleared,
}

impl ProfileClearStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "cleared" => Some(Self::Cleared),
            "unchanged" => Some(Self::Unchanged),
            "not_cleared" => Some(Self::NotCleared),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cleared => "cleared",
            Self::Unchanged => "unchanged",
            Self::NotCleared => "not_cleared",
        }
    }
}

/// The `ok` answer of one clear, as this contract models it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileClearAnswer {
    pub status: ProfileClearStatus,
    /// Whether the binding differs from what it was before the call.
    pub changed: bool,
    /// The binding AFTER the call.
    pub binding: ProfileBinding,
}

/// Why an `ok` answer is not one this module acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileBindingAnswerError {
    /// A member of the answer is not this contract's.
    Field(AnswerError),
}

impl From<AnswerError> for ProfileBindingAnswerError {
    fn from(error: AnswerError) -> Self {
        Self::Field(error)
    }
}

impl fmt::Display for ProfileBindingAnswerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Field(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ProfileBindingAnswerError {}

/// One `clear_profile_binding` attempt: the answer, or the typed reason there is
/// none.
#[derive(Debug, Clone, PartialEq)]
pub enum ClearBindingOutcome {
    /// The binding store changed: the session goes back to the profile it started
    /// with, or to the routing without a session profile.
    Cleared(ProfileClearAnswer),
    /// There was nothing to clear.
    Unchanged(ProfileClearAnswer),
    /// The owner warned. Its notices are not forwarded, so `changed` is the only
    /// thing that says whether the binding moved.
    NotCleared(ProfileClearAnswer),
    /// Another apply is running; this clear changed nothing.
    Busy(DesktopError),
    /// The profiles owner did not answer for this session (or predates the
    /// method).
    Unavailable(DesktopError),
    /// Any other refusal (`invalid_request`).
    Rejected(DesktopError),
    /// The child's `capabilities` does not list `clear_profile_binding`.
    Unsupported,
    /// No usable answer: an inactive host, a timeout, a closed child, an
    /// unparsable payload, or a client that never resolved its contract.
    NoAnswer(NoAnswer),
    /// The request broke a contract limit and never left.
    InvalidRequest(RequestError),
    /// The child answered `ok`, but not this contract's answer.
    UnexpectedAnswer(ProfileBindingAnswerError),
}

impl ClearBindingOutcome {
    /// Whether the owner was REACHED and answered: the binding store may have
    /// moved, so the tab re-reads. A method the child does not advertise and a
    /// request that never left are not answers.
    pub fn answered(&self) -> bool {
        matches!(
            self,
            Self::Cleared(_) | Self::Unchanged(_) | Self::NotCleared(_)
        )
    }
}

/// The `clear_profile_binding` params: an EMPTY object, and nothing else.
///
/// The owner refuses any member with `invalid_request` (it takes no input at all:
/// the session is the request), so this builder exists to be pinned rather than
/// to build anything.
pub fn clear_profile_binding_params() -> Value {
    json!({})
}

/// Asks one chat's child to clear this session's binding, through a client that
/// keeps that chat's own request ids and cached capabilities.
///
/// One round trip, exactly as `apply_profile` makes it: the contract first when it
/// is not cached, then the method the child advertised.
pub fn clear_profile_binding<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
) -> ClearBindingOutcome {
    if client.capabilities().is_none() {
        client.connect();
    }
    match client.ask(CLEAR_PROFILE_BINDING, clear_profile_binding_params()) {
        DesktopOutcome::Data { data, .. } => match parse_clear_profile_binding_answer(&data) {
            Ok(answer) => match answer.status {
                ProfileClearStatus::Cleared => ClearBindingOutcome::Cleared(answer),
                ProfileClearStatus::Unchanged => ClearBindingOutcome::Unchanged(answer),
                ProfileClearStatus::NotCleared => ClearBindingOutcome::NotCleared(answer),
            },
            Err(error) => ClearBindingOutcome::UnexpectedAnswer(error),
        },
        DesktopOutcome::Rejected { error, .. } => match error.code.as_str() {
            "profile_apply_busy" => ClearBindingOutcome::Busy(error),
            "profiles_unavailable" => ClearBindingOutcome::Unavailable(error),
            _ => ClearBindingOutcome::Rejected(error),
        },
        DesktopOutcome::Unsupported { .. } => ClearBindingOutcome::Unsupported,
        DesktopOutcome::NoAnswer(reason) => ClearBindingOutcome::NoAnswer(reason),
        DesktopOutcome::Invalid(error) => ClearBindingOutcome::InvalidRequest(error),
    }
}

/// Reads one `clear_profile_binding` answer (`data` of the response envelope).
///
/// Unknown extra members are ignored; the members this dialect needs - the echoed
/// `status`, `changed` and the `binding` after the call - are typed, and a
/// `binding` of a shape this contract does not know is a typed error rather than a
/// guess about which profile the chat now uses.
pub fn parse_clear_profile_binding_answer(
    data: &Value,
) -> Result<ProfileClearAnswer, ProfileBindingAnswerError> {
    let object = as_object(data, "data")?;
    let status = required_str(object, "status")?;
    let status = ProfileClearStatus::parse(&status).ok_or(AnswerError::UnknownValue {
        field: "status",
        value: status,
    })?;
    let changed = required_bool(object, "changed")?;
    let binding = parse_binding(object)?;
    Ok(ProfileClearAnswer {
        status,
        changed,
        binding,
    })
}

/// The `binding` member: which profile the session routes with after the call.
fn parse_binding(object: &serde_json::Map<String, Value>) -> Result<ProfileBinding, AnswerError> {
    let binding = optional_object(object, "binding")?
        .ok_or(AnswerError::MissingField { field: "binding" })?;
    let kind = required_str(binding, "kind")?;
    let kind = ProfileBindingKind::parse(&kind).ok_or(AnswerError::UnknownValue {
        field: "kind",
        value: kind,
    })?;
    let origin = optional_str(binding, "origin")?;
    let origin = match origin {
        None => None,
        Some(origin) => Some(ProfileBindingOrigin::parse(&origin).ok_or(
            AnswerError::UnknownValue {
                field: "origin",
                value: origin,
            },
        )?),
    };
    Ok(ProfileBinding {
        kind,
        profile: optional_str(binding, "profile")?,
        origin,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use serde_json::{json, Value};

    use super::{
        clear_profile_binding, clear_profile_binding_params, parse_clear_profile_binding_answer,
        ClearBindingOutcome, ProfileBinding, ProfileBindingAnswerError, ProfileBindingKind,
        ProfileBindingOrigin, ProfileClearAnswer, ProfileClearStatus, CLEAR_PROFILE_BINDING,
    };
    use crate::rpc::{
        AnswerError, ChannelReply, DesktopChannel, DesktopClient, DesktopRequest, NoAnswer, SCHEMA,
    };

    /// The documented answer of one clear (`desktop-rpc.md:1547-1570`), verbatim.
    fn documented() -> Value {
        json!({
            "status": "cleared",
            "changed": true,
            "binding": {"kind": "inherited", "profile": null, "origin": null}
        })
    }

    /// The documented answer, as this contract models it.
    fn documented_answer() -> ProfileClearAnswer {
        ProfileClearAnswer {
            status: ProfileClearStatus::Cleared,
            changed: true,
            binding: ProfileBinding {
                kind: ProfileBindingKind::Inherited,
                profile: None,
                origin: None,
            },
        }
    }

    /// One documented frame as a child answers OUR request: the correlation id is
    /// the request's own, everything else the document's.
    fn answered(data: Value, request_id: &str) -> ChannelReply {
        ChannelReply::Widget(envelope(request_id, data))
    }

    /// One `ok: true` answer envelope, as the channel frames it.
    fn envelope(request_id: &str, data: Value) -> String {
        json!({
            "schema": SCHEMA,
            "kind": "response",
            "requestId": request_id,
            "ok": true,
            "data": data,
        })
        .to_string()
    }

    /// The contract `capabilities` reports, with the binding slice advertised.
    fn capabilities() -> String {
        envelope(
            "desktop-1",
            json!({
                "schema": SCHEMA,
                "command": "gentle:desktop",
                "widget": "gentle-desktop-rpc",
                "methods": ["capabilities", "get_config", "set_config", CLEAR_PROFILE_BINDING],
                "events": ["config_changed", "profile_binding_changed"],
            }),
        )
    }

    /// A contract that does NOT advertise the clear (an older child).
    fn without_clear() -> String {
        envelope(
            "desktop-1",
            json!({"schema": SCHEMA, "methods": ["capabilities", "get_profile_binding"]}),
        )
    }

    fn response(request_id: &str, data: Value) -> ChannelReply {
        ChannelReply::Widget(envelope(request_id, data))
    }

    fn refusal(code: &str) -> ChannelReply {
        ChannelReply::Widget(
            json!({
                "schema": SCHEMA,
                "kind": "response",
                "requestId": "desktop-2",
                "ok": false,
                "error": {"code": code, "message": "fixed"},
            })
            .to_string(),
        )
    }

    struct FakeChannel {
        replies: Mutex<VecDeque<ChannelReply>>,
        sent: Mutex<Vec<DesktopRequest>>,
    }

    impl FakeChannel {
        fn answering(replies: Vec<ChannelReply>) -> Arc<Self> {
            Arc::new(Self {
                replies: Mutex::new(replies.into()),
                sent: Mutex::new(Vec::new()),
            })
        }

        fn connected(second: ChannelReply) -> Arc<Self> {
            Self::answering(vec![ChannelReply::Widget(capabilities()), second])
        }

        fn sent(&self) -> Vec<DesktopRequest> {
            self.sent.lock().unwrap().clone()
        }

        fn methods(&self) -> Vec<String> {
            self.sent()
                .iter()
                .map(|request| request.method().to_owned())
                .collect()
        }
    }

    impl DesktopChannel for FakeChannel {
        fn exchange(&self, request: &DesktopRequest) -> ChannelReply {
            self.sent.lock().unwrap().push(request.clone());
            self.replies
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(ChannelReply::Timeout)
        }
    }

    mod params {
        use super::*;

        #[test]
        fn the_request_carries_no_params_at_all() {
            assert_eq!(
                clear_profile_binding_params(),
                json!({}),
                "any key is invalid_request at the owner: the session IS the request"
            );
            assert_eq!(
                clear_profile_binding_params()
                    .as_object()
                    .expect("an object")
                    .len(),
                0
            );
        }

        #[test]
        fn the_method_is_the_owners_own() {
            assert_eq!(CLEAR_PROFILE_BINDING, "clear_profile_binding");
        }

        #[test]
        fn the_clear_asks_capabilities_first_and_then_the_empty_params() {
            let channel = FakeChannel::connected(answered(documented(), "desktop-2"));
            let mut client = DesktopClient::new(Arc::clone(&channel));

            let outcome = clear_profile_binding(&mut client);

            assert_eq!(outcome, ClearBindingOutcome::Cleared(documented_answer()));
            assert_eq!(
                channel.methods(),
                ["capabilities", CLEAR_PROFILE_BINDING],
                "one contract, then the method it advertised"
            );
            assert_eq!(
                channel.sent()[1].params(),
                &json!({}),
                "the documented request is an empty params object"
            );
        }
    }

    mod answer {
        use super::*;

        #[test]
        fn the_documented_answer_parses_the_state_after_the_clear() {
            assert_eq!(
                parse_clear_profile_binding_answer(&documented()).expect("the documented answer"),
                documented_answer()
            );
        }

        #[test]
        fn every_documented_status_is_its_own_value() {
            for (status, expected) in [
                ("cleared", ProfileClearStatus::Cleared),
                ("unchanged", ProfileClearStatus::Unchanged),
                ("not_cleared", ProfileClearStatus::NotCleared),
            ] {
                let mut answer = documented();
                answer["status"] = json!(status);
                let parsed =
                    parse_clear_profile_binding_answer(&answer).expect("a documented status");
                assert_eq!(parsed.status, expected, "{status}");
                assert_eq!(expected.as_str(), status);
                assert_eq!(ProfileClearStatus::parse(status), Some(expected));
            }
            assert_eq!(
                ProfileClearStatus::parse("busy"),
                None,
                "`busy` is the error answer, never a status"
            );
        }

        #[test]
        fn the_binding_after_the_call_names_its_kind_and_its_layer() {
            let answer = json!({
                "status": "cleared",
                "changed": true,
                "binding": {"kind": "explicit", "profile": "fast", "origin": "session"}
            });

            let parsed = parse_clear_profile_binding_answer(&answer).expect("a binding");

            assert_eq!(parsed.binding.kind, ProfileBindingKind::Explicit);
            assert_eq!(parsed.binding.profile.as_deref(), Some("fast"));
            assert_eq!(parsed.binding.origin, Some(ProfileBindingOrigin::Session));
        }

        #[test]
        fn every_documented_kind_and_origin_has_a_value() {
            for (kind, expected) in [
                ("explicit", ProfileBindingKind::Explicit),
                ("inherited", ProfileBindingKind::Inherited),
                ("follow", ProfileBindingKind::Follow),
                ("live", ProfileBindingKind::Live),
            ] {
                assert_eq!(ProfileBindingKind::parse(kind), Some(expected));
                assert_eq!(expected.as_str(), kind);
            }
            for (origin, expected) in [
                ("session", ProfileBindingOrigin::Session),
                ("local", ProfileBindingOrigin::Local),
                ("repo", ProfileBindingOrigin::Repo),
                ("global", ProfileBindingOrigin::Global),
            ] {
                assert_eq!(ProfileBindingOrigin::parse(origin), Some(expected));
                assert_eq!(expected.as_str(), origin);
            }
        }

        #[test]
        fn an_answer_of_another_shape_is_a_typed_error_never_a_panic() {
            let mut without_status = documented();
            without_status.as_object_mut().unwrap().remove("status");
            assert_eq!(
                parse_clear_profile_binding_answer(&without_status),
                Err(ProfileBindingAnswerError::Field(
                    AnswerError::MissingField { field: "status" }
                ))
            );

            let mut unknown_status = documented();
            unknown_status["status"] = json!("half-cleared");
            assert_eq!(
                parse_clear_profile_binding_answer(&unknown_status),
                Err(ProfileBindingAnswerError::Field(
                    AnswerError::UnknownValue {
                        field: "status",
                        value: "half-cleared".to_owned(),
                    }
                ))
            );

            let mut without_changed = documented();
            without_changed.as_object_mut().unwrap().remove("changed");
            assert_eq!(
                parse_clear_profile_binding_answer(&without_changed),
                Err(ProfileBindingAnswerError::Field(
                    AnswerError::MissingField { field: "changed" }
                ))
            );

            let mut without_binding = documented();
            without_binding.as_object_mut().unwrap().remove("binding");
            assert_eq!(
                parse_clear_profile_binding_answer(&without_binding),
                Err(ProfileBindingAnswerError::Field(
                    AnswerError::MissingField { field: "binding" }
                ))
            );

            let mut unknown_kind = documented();
            unknown_kind["binding"]["kind"] = json!("pinned");
            assert_eq!(
                parse_clear_profile_binding_answer(&unknown_kind),
                Err(ProfileBindingAnswerError::Field(
                    AnswerError::UnknownValue {
                        field: "kind",
                        value: "pinned".to_owned(),
                    }
                ))
            );

            assert_eq!(
                parse_clear_profile_binding_answer(&json!([])),
                Err(ProfileBindingAnswerError::Field(AnswerError::NotAnObject {
                    field: "data"
                }))
            );
        }

        #[test]
        fn unknown_extra_keys_are_ignored_on_read() {
            let mut grown = documented();
            grown["future"] = json!({"anything": true});
            grown["binding"]["detail"] = json!("kept out");

            assert_eq!(
                parse_clear_profile_binding_answer(&grown).expect("extra members are ignored"),
                documented_answer()
            );
        }
    }

    mod over_the_channel {
        use super::*;

        #[test]
        fn a_not_cleared_answer_is_its_own_outcome_and_still_answered() {
            let mut warned = documented();
            warned["status"] = json!("not_cleared");

            let channel = FakeChannel::connected(answered(warned, "desktop-2"));
            let mut client = DesktopClient::new(Arc::clone(&channel));

            let outcome = clear_profile_binding(&mut client);

            assert!(
                matches!(&outcome, ClearBindingOutcome::NotCleared(answer) if answer.status == ProfileClearStatus::NotCleared),
                "{outcome:?}"
            );
            assert!(
                outcome.answered(),
                "the owner answered: the binding may have moved, so the tab re-reads"
            );
        }

        #[test]
        fn an_unchanged_answer_is_its_own_outcome() {
            let mut same = documented();
            same["status"] = json!("unchanged");
            same["changed"] = json!(false);

            let channel = FakeChannel::connected(answered(same, "desktop-2"));
            let mut client = DesktopClient::new(Arc::clone(&channel));

            let outcome = clear_profile_binding(&mut client);

            assert!(
                matches!(&outcome, ClearBindingOutcome::Unchanged(answer) if !answer.changed),
                "{outcome:?}"
            );
            assert!(outcome.answered());
        }

        #[test]
        fn every_documented_refusal_is_its_own_outcome() {
            for (code, expected) in [
                ("profile_apply_busy", "Busy"),
                ("profiles_unavailable", "Unavailable"),
                ("invalid_request", "Rejected"),
                ("internal_error", "Rejected"),
            ] {
                let channel = FakeChannel::connected(refusal(code));
                let mut client = DesktopClient::new(Arc::clone(&channel));

                let outcome = clear_profile_binding(&mut client);
                let variant = match outcome {
                    ClearBindingOutcome::Busy(error)
                    | ClearBindingOutcome::Unavailable(error)
                    | ClearBindingOutcome::Rejected(error) => {
                        assert_eq!(error.code, code);
                        error.code
                    }
                    other => panic!("{code} answered {other:?}"),
                };
                assert_eq!(
                    match variant.as_str() {
                        "profile_apply_busy" => "Busy",
                        "profiles_unavailable" => "Unavailable",
                        _ => "Rejected",
                    },
                    expected,
                    "{code} is its own outcome"
                );
            }
        }

        #[test]
        fn a_child_whose_capabilities_lack_the_method_is_never_asked() {
            let channel = FakeChannel::answering(vec![ChannelReply::Widget(without_clear())]);
            let mut client = DesktopClient::new(Arc::clone(&channel));

            assert_eq!(
                clear_profile_binding(&mut client),
                ClearBindingOutcome::Unsupported
            );
            assert_eq!(
                channel.methods(),
                ["capabilities"],
                "the channel is never sent a method the child did not advertise"
            );
        }

        #[test]
        fn a_child_that_never_answers_degrades_to_a_timeout() {
            let channel = FakeChannel::answering(vec![
                ChannelReply::Widget(capabilities()),
                ChannelReply::Timeout,
            ]);
            let mut client = DesktopClient::new(Arc::clone(&channel));

            assert_eq!(
                clear_profile_binding(&mut client),
                ClearBindingOutcome::NoAnswer(NoAnswer::TimedOut),
                "a chat that does not answer cannot be reported as unbound"
            );
        }

        #[test]
        fn an_ok_answer_this_contract_does_not_model_is_a_typed_unexpected_answer() {
            let channel =
                FakeChannel::connected(response("desktop-2", json!({"status": "cleared"})));
            let mut client = DesktopClient::new(Arc::clone(&channel));

            assert_eq!(
                clear_profile_binding(&mut client),
                ClearBindingOutcome::UnexpectedAnswer(ProfileBindingAnswerError::Field(
                    AnswerError::MissingField { field: "changed" }
                ))
            );
        }

        #[test]
        fn a_client_with_no_contract_never_guesses_a_method() {
            let channel = FakeChannel::answering(Vec::new());
            let mut client = DesktopClient::new(Arc::clone(&channel));

            assert_eq!(
                clear_profile_binding(&mut client),
                ClearBindingOutcome::NoAnswer(NoAnswer::NotConnected)
            );
            assert_eq!(
                channel.methods(),
                ["capabilities"],
                "no contract, no method: support is never inferred"
            );
        }
    }
}
