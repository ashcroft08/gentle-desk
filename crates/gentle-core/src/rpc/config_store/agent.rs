//! ONE agent row of ONE profile in the `profiles` store (profiles-editor T4,
//! S2, S4).
//!
//! The `profiles` document is `profiles.<profile>.<agent>` -> a row of
//! `{model?, thinking?, tier?}`, and this module edits ONE row's model and its
//! effort. It is the pure half of the write: the runtime sends the result as the
//! `data` of one `set_config`, so the row itself must be the only thing that
//! changes (S2: `data` is the COMPLETE new content, not a patch).
//!
//! Two rules are the ones the owner's own normalizer applies, taken from
//! gentle-desk's reader ([`crates/runtime/src/profiles.rs`](../../../../runtime/src/profiles.rs)):
//! a model is a non-empty `provider/id` over the characters a model reference may
//! carry, and an effort is one of the seven levels gentle-pi writes. A value the
//! owner would refuse is refused HERE, so an `invalid_data` is never this app's
//! fault.
//!
//! `tier` is NOT editable in this slice: it is neither read nor defaulted nor
//! dropped, so the row keeps it exactly as the store sent it.
//!
//! Nothing here applies anything (S4): a profile write STORES the definition.

/// The effort levels gentle-pi writes (lib/model-routing-authority.ts:4-14), in
/// its own order. The same seven the reader knows
/// ([`THINKING_LEVELS`](../../../../runtime/src/profiles.rs)).
///
/// The model catalog cannot answer which of them a model takes, and the owner
/// documents no per-model rule, so the seven are offered as they are.
pub const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// Why one agent route is not a route the owner would keep.
///
/// A route is `{model?, thinking?}`, and an absent member means the row says
/// nothing about it: [`Self::BlankModel`] and [`Self::UnknownThinking`] are about
/// a value that IS there and is not one the owner writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentRouteInvalid {
    /// A model that is set and empty: the store's row would name no model at
    /// all, which is what clearing the value means - not an empty string.
    BlankModel,
    /// A model carrying a character a model reference may not carry.
    UnsafeModel { model: String },
    /// An effort outside [`THINKING_LEVELS`].
    UnknownThinking { thinking: String },
}

impl std::fmt::Display for AgentRouteInvalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BlankModel => write!(f, "a model that is set cannot be empty"),
            Self::UnsafeModel { model } => {
                write!(
                    f,
                    "the model {model} carries a character a model id cannot carry"
                )
            }
            Self::UnknownThinking { thinking } => {
                write!(f, "the effort {thinking} is not one gentle-pi knows")
            }
        }
    }
}

impl std::error::Error for AgentRouteInvalid {}

/// Whether `model` and `thinking` are a route the owner would keep: a model of
/// the characters a `provider/model` reference may carry, and one of the seven
/// efforts. An absent member is no value at all and is always accepted.
///
/// The character set is the reader's own (lib/model-routing-authority.ts:35):
/// alphanumeric plus `._~:@/+%-`, so a provider may hold a `/` of its own and a
/// model id may hold `:` and `/`.
pub fn validate_agent_route(
    model: Option<&str>,
    thinking: Option<&str>,
) -> Result<(), AgentRouteInvalid> {
    if let Some(model) = model {
        if model.is_empty() {
            return Err(AgentRouteInvalid::BlankModel);
        }
        if !is_safe_model_id(model) {
            return Err(AgentRouteInvalid::UnsafeModel {
                model: model.to_owned(),
            });
        }
    }
    if let Some(thinking) = thinking {
        if !THINKING_LEVELS.contains(&thinking) {
            return Err(AgentRouteInvalid::UnknownThinking {
                thinking: thinking.to_owned(),
            });
        }
    }
    Ok(())
}

/// The model-id policy of the owner's own routing authority, as gentle-desk's
/// reader spells it (lib/model-routing-authority.ts:35,
/// `crates/runtime/src/profiles.rs`): the characters a `provider/model`
/// reference may carry.
fn is_safe_model_id(model: &str) -> bool {
    model
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"._~:@/+%-".contains(&byte))
}

/// The `profiles` document `verbatim` with ONLY `profiles.<profile>.<agent>`'s
/// `model` and `thinking` set to `model` and `thinking`, or `None` when there is
/// nothing this rule may write.
///
/// The document is the store's own `value`, taken exactly as the owner sent it
/// ([`VerbatimAnswer::verbatim`](super::VerbatimAnswer)), and the row is edited
/// IN PLACE, so every member of the document - the envelope's unknown ones, the
/// other profiles, the other agents of this profile, the row's own `tier`, and
/// any member this contract does not model - survives byte for byte: `data` is
/// the COMPLETE content of the store (`desktop-rpc.md:275-302`).
///
/// `None` in `model` or `thinking` CLEARS that member: the key becomes absent,
/// which is how the owner spells `no value`, rather than an empty string. The
/// pair is the row's WHOLE route and not a patch - the page's draft carries both
/// cells, so an edit of one still sends the other - and a route the owner would
/// refuse ([`validate_agent_route`]) is never written either, so this builder can
/// produce no document the owner answers `invalid_data` for.
///
/// `None` - nothing is written - for a `value` that is not an object, a
/// `profiles` that is not one, a profile the document does not define, an agent
/// key the profile does not hold, and a row that is not an object: a row is
/// EDITED under a profile and an agent that EXIST, never invented with one.
pub fn with_profile_agent(
    verbatim: &serde_json::Value,
    profile: &str,
    agent: &str,
    model: Option<&str>,
    thinking: Option<&str>,
) -> Option<serde_json::Value> {
    if validate_agent_route(model, thinking).is_err() {
        return None;
    }
    let mut document = verbatim.as_object()?.clone();
    let rows = document.get_mut("profiles")?.as_object_mut()?;
    let rows = rows.get_mut(profile)?.as_object_mut()?;
    let row = rows.get_mut(agent)?.as_object_mut()?;
    set_or_clear(row, "model", model);
    set_or_clear(row, "thinking", thinking);
    Some(serde_json::Value::Object(document))
}

/// Sets `key` in `row`, or removes it when there is no value: a cleared member is
/// ABSENT, never an empty string (the owner refuses both).
fn set_or_clear(
    row: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
    value: Option<&str>,
) {
    match value {
        Some(value) => {
            row.insert(key.to_owned(), serde_json::Value::String(value.to_owned()));
        }
        None => {
            row.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::{validate_agent_route, with_profile_agent, AgentRouteInvalid, THINKING_LEVELS};

    /// A document holding two profiles, a row with every member, a row with no
    /// model at all, and a `workflow` entry - so an edit that reshapes more than
    /// the row it names is visible.
    fn document() -> Value {
        json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "active": "main",
            "profiles": {
                "main": {
                    "orchestrator": {
                        "model": "anthropic/claude-opus-4",
                        "thinking": "high",
                        "tier": "frontier"
                    },
                    "worker": {
                        "model": "anthropic/claude-sonnet-4",
                        "thinking": "medium"
                    },
                    "reviewer": { "tier": "cheap" }
                },
                "other": {
                    "orchestrator": {
                        "model": "openai/gpt-5",
                        "thinking": "low",
                        "tier": "frontier"
                    }
                }
            },
            "workflow": { "main": { "orchestratorMode": "full-delegation" } }
        })
    }

    fn row(document: &Value, profile: &str, agent: &str) -> Value {
        document["profiles"][profile][agent].clone()
    }

    #[test]
    fn replaces_only_that_rows_model_and_thinking() {
        let edited = with_profile_agent(
            &document(),
            "main",
            "orchestrator",
            Some("openai/gpt-5.1"),
            Some("low"),
        )
        .expect("a row the document holds is edited");
        assert_eq!(
            row(&edited, "main", "orchestrator"),
            json!({ "model": "openai/gpt-5.1", "thinking": "low", "tier": "frontier" }),
            "`tier` and every member this rule does not name survive the edit"
        );
    }

    #[test]
    fn leaves_every_other_row_and_profile_byte_identical() {
        let original = document();
        let edited = with_profile_agent(
            &original,
            "main",
            "orchestrator",
            Some("openai/gpt-5.1"),
            None,
        )
        .expect("the row exists");
        for (profile, agents) in original["profiles"].as_object().expect("profiles") {
            for (agent, stored) in agents.as_object().expect("agents") {
                if profile == "main" && agent == "orchestrator" {
                    continue;
                }
                assert_eq!(
                    &row(&edited, profile, agent),
                    stored,
                    "{profile}.{agent} is not this edit's"
                );
            }
        }
        assert_eq!(edited["active"], original["active"]);
        assert_eq!(edited["workflow"], original["workflow"]);
        assert_eq!(edited["kind"], original["kind"]);
        assert_eq!(edited["version"], original["version"]);
    }

    #[test]
    fn the_route_is_the_rows_whole_route_and_not_a_patch() {
        // The pair names what the row IS, so a member sent as none is cleared
        // even when the row held one: the page's draft carries both cells, so a
        // model change still sends the thinking it drew.
        let cleared = with_profile_agent(
            &document(),
            "main",
            "orchestrator",
            Some("openai/gpt-5"),
            None,
        )
        .expect("the row exists");
        assert_eq!(
            row(&cleared, "main", "orchestrator"),
            json!({ "model": "openai/gpt-5", "tier": "frontier" }),
            "no effort is no effort, not the effort the row held before"
        );
        let both = with_profile_agent(
            &document(),
            "main",
            "orchestrator",
            Some("openai/gpt-5"),
            Some("max"),
        )
        .expect("the row exists");
        assert_eq!(
            row(&both, "main", "orchestrator"),
            json!({ "model": "openai/gpt-5", "thinking": "max", "tier": "frontier" })
        );
    }

    #[test]
    fn clearing_a_value_removes_that_key_and_nothing_else() {
        let edited = with_profile_agent(&document(), "main", "orchestrator", None, Some("high"))
            .expect("the row exists");
        let stored = row(&edited, "main", "orchestrator");
        assert!(
            !stored.as_object().expect("object").contains_key("model"),
            "a cleared model is absent, never an empty string: {stored}"
        );
        assert_eq!(stored, json!({ "thinking": "high", "tier": "frontier" }));

        let cleared =
            with_profile_agent(&document(), "main", "orchestrator", None, None).expect("row");
        assert_eq!(
            row(&cleared, "main", "orchestrator"),
            json!({ "tier": "frontier" }),
            "clearing both leaves the row with its `tier` and nothing else"
        );
    }

    #[test]
    fn adding_a_value_a_row_did_not_have_sets_it() {
        let edited =
            with_profile_agent(&document(), "main", "reviewer", Some("openai/gpt-5"), None)
                .expect("the row exists");
        assert_eq!(
            row(&edited, "main", "reviewer"),
            json!({ "tier": "cheap", "model": "openai/gpt-5" })
        );
        let untouched = with_profile_agent(&document(), "main", "reviewer", None, None)
            .expect("the row exists");
        assert_eq!(
            row(&untouched, "main", "reviewer"),
            json!({ "tier": "cheap" }),
            "nothing to set is not a reason to reshape the row"
        );
    }

    #[test]
    fn never_defaults_a_tier_a_row_does_not_record() {
        let edited = with_profile_agent(
            &document(),
            "main",
            "worker",
            Some("openai/gpt-5"),
            Some("low"),
        )
        .expect("the row exists");
        let stored = row(&edited, "main", "worker");
        assert!(
            !stored.as_object().expect("object").contains_key("tier"),
            "a row without a tier keeps having none: {stored}"
        );
        assert_eq!(
            stored,
            json!({ "model": "openai/gpt-5", "thinking": "low" })
        );
    }

    #[test]
    fn an_unknown_profile_writes_nothing() {
        assert_eq!(
            with_profile_agent(
                &document(),
                "ghost",
                "orchestrator",
                Some("openai/gpt-5"),
                None
            ),
            None
        );
    }

    #[test]
    fn an_unknown_agent_writes_nothing() {
        assert_eq!(
            with_profile_agent(&document(), "main", "ghost", Some("openai/gpt-5"), None),
            None,
            "no row is ever created here: the row must already exist"
        );
    }

    #[test]
    fn a_document_this_rule_cannot_read_writes_nothing() {
        assert_eq!(
            with_profile_agent(&json!("nope"), "main", "orchestrator", None, None),
            None
        );
        assert_eq!(
            with_profile_agent(
                &json!({ "profiles": [] }),
                "main",
                "orchestrator",
                None,
                None
            ),
            None
        );
        assert_eq!(
            with_profile_agent(
                &json!({ "profiles": { "main": { "orchestrator": "nope" } } }),
                "main",
                "orchestrator",
                None,
                None
            ),
            None,
            "a row that is not an object is not a row to edit"
        );
    }

    #[test]
    fn a_model_the_owner_would_refuse_is_never_written() {
        assert_eq!(
            with_profile_agent(&document(), "main", "orchestrator", Some("bad model"), None),
            None
        );
        assert_eq!(
            with_profile_agent(&document(), "main", "orchestrator", None, Some("ultra")),
            None
        );
    }

    #[test]
    fn accepts_a_route_the_owner_would_keep() {
        assert_eq!(
            validate_agent_route(
                Some("openrouter/anthropic/claude-3.5-sonnet:v1"),
                Some("xhigh")
            ),
            Ok(()),
            "a model id may carry `/` and `:` of its own"
        );
        assert_eq!(validate_agent_route(None, None), Ok(()));
        assert_eq!(validate_agent_route(Some("openai/gpt-5.1"), None), Ok(()));
    }

    #[test]
    fn refuses_an_empty_model() {
        assert_eq!(
            validate_agent_route(Some(""), None),
            Err(AgentRouteInvalid::BlankModel)
        );
    }

    #[test]
    fn refuses_a_model_with_a_character_the_owner_refuses() {
        assert_eq!(
            validate_agent_route(Some("anthropic/claude opus"), None),
            Err(AgentRouteInvalid::UnsafeModel {
                model: "anthropic/claude opus".to_owned()
            })
        );
        assert_eq!(
            validate_agent_route(Some("openai/gpt-5#1"), None),
            Err(AgentRouteInvalid::UnsafeModel {
                model: "openai/gpt-5#1".to_owned()
            })
        );
    }

    #[test]
    fn refuses_a_level_the_reader_does_not_know() {
        assert_eq!(
            validate_agent_route(None, Some("ultra")),
            Err(AgentRouteInvalid::UnknownThinking {
                thinking: "ultra".to_owned()
            })
        );
        assert_eq!(
            validate_agent_route(None, Some("")),
            Err(AgentRouteInvalid::UnknownThinking {
                thinking: String::new()
            }),
            "an empty level is not absence: a cleared value is `None`"
        );
    }

    #[test]
    fn accepts_every_level_the_reader_knows() {
        assert_eq!(
            THINKING_LEVELS,
            ["off", "minimal", "low", "medium", "high", "xhigh", "max"],
            "the seven levels of crates/runtime/src/profiles.rs:40, in its order"
        );
        for level in THINKING_LEVELS {
            assert_eq!(
                validate_agent_route(None, Some(level)),
                Ok(()),
                "{level} is a level the owner writes"
            );
        }
    }
}
