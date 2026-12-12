//! ONE new profile in the `profiles` store (profile-management T1, S1, S4).
//!
//! The `profiles` document is `profiles.<profile>` -> that profile's routing
//! object, and this module CREATES one under a name the store would keep. It is
//! the pure half of the write: the runtime sends the result as the `data` of one
//! `set_config`, whose `data` is the COMPLETE new content of the store
//! (`desktop-rpc.md:275-302`), so the new key must be the only thing that
//! changes.
//!
//! The rule is the owner's own (`lib/agent-profiles.ts:77-80`, `:116`), taken
//! from gentle-desk's reader ([`crates/runtime/src/profiles.rs`](../../../../runtime/src/profiles.rs)):
//! `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, and never one of the three names every
//! record already has (`__proto__`, `constructor`, `prototype`). A name the
//! document ALREADY records is the app's refusal, not the store's
//! ([`NewProfileInvalid::Taken`]): writing it would replace a definition nobody
//! asked to replace.
//!
//! The store accepts a new profile name because `set_config` has no existence
//! precondition for it (`planProfilesWrite`), and it refuses the whole document
//! unless it is already canonical. The value this module receives is the child's
//! own `verbatim` from `get_config`, which IS canonical, so the create only ADDS
//! a key: no member is dropped, normalised or invented, and the new profile is
//! an EMPTY routing object - exactly what the owner's own `createProfile(file,
//! name, {})` writes.
//!
//! Nothing here applies anything (S1): a profile write STORES the definition.

/// The longest profile name the owner's pattern accepts, in bytes: the pattern's
/// leading character plus at most 63 more.
pub const PROFILE_NAME_MAX: usize = 64;

/// The three names every JavaScript record already has, which a profile may
/// never be called (`lib/agent-profiles.ts:77-80`).
pub const RESERVED_PROFILE_NAMES: [&str; 3] = ["__proto__", "constructor", "prototype"];

/// Why one name is not a profile name the owner would keep.
///
/// Each case is one thing the user can fix, so the page can say it in its own
/// words beside the field (S4) instead of repeating the store's `invalid_data`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewProfileInvalid {
    /// No name at all.
    Blank,
    /// Longer than [`PROFILE_NAME_MAX`].
    TooLong { length: usize },
    /// A first character that is neither a letter nor a digit.
    FirstChar { first: char },
    /// A character the pattern does not carry: anything but a letter, a digit,
    /// `.`, `-` and `_`.
    UnsafeChar { character: char },
    /// One of the three names every record already has.
    Reserved { name: String },
    /// The document already records this name: a create may never replace a
    /// profile that exists.
    Taken { name: String },
}

impl std::fmt::Display for NewProfileInvalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blank => write!(f, "a profile name cannot be empty"),
            Self::TooLong { length } => write!(
                f,
                "the name is {length} characters long and a profile name has at most {PROFILE_NAME_MAX}"
            ),
            Self::FirstChar { first } => write!(
                f,
                "the name starts with {first:?}, and a profile name starts with a letter or a digit"
            ),
            Self::UnsafeChar { character } => write!(
                f,
                "the name carries {character:?}, and a profile name holds only letters, digits, `.`, `-` and `_`"
            ),
            Self::Reserved { name } => write!(f, "{name} is a name every record already has"),
            Self::Taken { name } => write!(f, "the store already records the profile {name}"),
        }
    }
}

impl std::error::Error for NewProfileInvalid {}

/// Whether `name` is a profile name the owner would keep that none of
/// `existing_names` already records.
///
/// The pattern is the owner's own: a letter or a digit to start, then letters,
/// digits, `.`, `-` and `_`, at most [`PROFILE_NAME_MAX`]. `existing_names` is
/// what the document records under `profiles`, so a create never replaces a
/// definition that exists ([`NewProfileInvalid::Taken`]).
pub fn validate_new_profile(name: &str, existing_names: &[&str]) -> Result<(), NewProfileInvalid> {
    if name.is_empty() {
        return Err(NewProfileInvalid::Blank);
    }
    // The reserved names come BEFORE the pattern: `__proto__` starts with an `_`,
    // which the pattern already refuses, and `Reserved` is the true reason.
    if RESERVED_PROFILE_NAMES.contains(&name) {
        return Err(NewProfileInvalid::Reserved {
            name: name.to_owned(),
        });
    }
    if name.len() > PROFILE_NAME_MAX {
        return Err(NewProfileInvalid::TooLong { length: name.len() });
    }
    let mut characters = name.chars();
    if let Some(first) = characters.next() {
        if !first.is_ascii_alphanumeric() {
            return Err(NewProfileInvalid::FirstChar { first });
        }
    }
    for character in characters {
        let kept = character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_');
        if !kept {
            return Err(NewProfileInvalid::UnsafeChar { character });
        }
    }
    if existing_names.contains(&name) {
        return Err(NewProfileInvalid::Taken {
            name: name.to_owned(),
        });
    }
    Ok(())
}

/// The `profiles` document `verbatim` with an EMPTY routing object under
/// `profiles.<name>`, or `None` when there is nothing this rule may write.
///
/// The document is the store's own `value`, taken exactly as the owner sent it
/// ([`VerbatimAnswer::verbatim`](super::VerbatimAnswer)), and the new key is ADDED
/// to it, so every member of the document - the envelope's unknown ones, every
/// other profile, and any member this contract does not model - survives byte for
/// byte: `data` is the COMPLETE content of the store.
///
/// The new profile is `{}`: an empty routing object is what the owner's own
/// create writes (`createProfile(file, name, {})`), and it is the only shape this
/// builder may produce - a profile's agents are its own business (S2).
///
/// `None` - nothing is written - for a name [`validate_new_profile`] refuses, a
/// name the document already records, a `value` that is not an object, and a
/// `profiles` that is not an object: a create never invents the envelope.
pub fn with_new_profile(verbatim: &serde_json::Value, name: &str) -> Option<serde_json::Value> {
    let mut document = verbatim.as_object()?.clone();
    let profiles = document.get_mut("profiles")?.as_object_mut()?;
    let existing: Vec<&str> = profiles.keys().map(String::as_str).collect();
    validate_new_profile(name, &existing).ok()?;
    profiles.insert(
        name.to_owned(),
        serde_json::Value::Object(serde_json::Map::new()),
    );
    Some(serde_json::Value::Object(document))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::{
        validate_new_profile, with_new_profile, NewProfileInvalid, PROFILE_NAME_MAX,
        RESERVED_PROFILE_NAMES,
    };

    /// A document holding two profiles, a `workflow` entry, the `active` marker
    /// and a member of the envelope's own this contract does not model - so a
    /// create that reshapes more than the key it adds is visible.
    fn document() -> Value {
        json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "active": "team",
            "future": {"seed": true},
            "profiles": {
                "team": {
                    "orchestrator": {"model": "anthropic/claude-opus-4", "thinking": "high"}
                },
                "other": {"worker": {"model": "openai/gpt-5"}}
            },
            "workflow": {"team": {"orchestratorMode": "full-delegation"}}
        })
    }

    /// The names `document` records, as the runtime reads them.
    fn names(document: &Value) -> Vec<&str> {
        document["profiles"]
            .as_object()
            .expect("profiles")
            .keys()
            .map(String::as_str)
            .collect()
    }

    /// A name of exactly `length` characters: letters only, so nothing else of
    /// the pattern can be the reason a case is refused.
    fn name_of(length: usize) -> String {
        "p".repeat(length)
    }

    #[test]
    fn accepts_a_name_the_owner_would_keep() {
        let empty: [&str; 0] = [];
        for name in ["a", "A9", "team", "team.v2", "team-2_x", "9lives"] {
            assert_eq!(
                validate_new_profile(name, &empty),
                Ok(()),
                "{name} is a name the store's own pattern accepts"
            );
        }
    }

    #[test]
    fn a_name_of_sixty_four_characters_is_kept_and_one_more_is_not() {
        let empty: [&str; 0] = [];
        let longest = name_of(PROFILE_NAME_MAX);
        assert_eq!(
            validate_new_profile(&longest, &empty),
            Ok(()),
            "64 characters is the pattern's own limit"
        );
        assert_eq!(
            validate_new_profile(&name_of(63), &empty),
            Ok(()),
            "63 characters is under the limit"
        );
        assert_eq!(
            validate_new_profile(&name_of(PROFILE_NAME_MAX + 1), &empty),
            Err(NewProfileInvalid::TooLong { length: 65 })
        );
    }

    #[test]
    fn refuses_an_empty_name() {
        assert_eq!(validate_new_profile("", &[]), Err(NewProfileInvalid::Blank));
    }

    #[test]
    fn refuses_a_name_that_does_not_start_with_a_letter_or_a_digit() {
        assert_eq!(
            validate_new_profile(".hidden", &[]),
            Err(NewProfileInvalid::FirstChar { first: '.' })
        );
        assert_eq!(
            validate_new_profile("-team", &[]),
            Err(NewProfileInvalid::FirstChar { first: '-' })
        );
        assert_eq!(
            validate_new_profile("_team", &[]),
            Err(NewProfileInvalid::FirstChar { first: '_' })
        );
    }

    #[test]
    fn refuses_a_character_the_pattern_does_not_carry() {
        assert_eq!(
            validate_new_profile("team two", &[]),
            Err(NewProfileInvalid::UnsafeChar { character: ' ' })
        );
        assert_eq!(
            validate_new_profile("equipo-ñ", &[]),
            Err(NewProfileInvalid::UnsafeChar { character: 'ñ' }),
            "an accented letter is not one of the pattern's characters"
        );
        assert_eq!(
            validate_new_profile("team/2", &[]),
            Err(NewProfileInvalid::UnsafeChar { character: '/' })
        );
    }

    #[test]
    fn refuses_the_three_names_every_record_already_has() {
        assert_eq!(
            RESERVED_PROFILE_NAMES,
            ["__proto__", "constructor", "prototype"]
        );
        for name in RESERVED_PROFILE_NAMES {
            assert_eq!(
                validate_new_profile(name, &[]),
                Err(NewProfileInvalid::Reserved {
                    name: name.to_owned()
                }),
                "{name} is refused whatever the document records"
            );
        }
    }

    #[test]
    fn refuses_a_name_the_document_already_records() {
        let document = document();
        assert_eq!(
            validate_new_profile("team", &names(&document)),
            Err(NewProfileInvalid::Taken {
                name: "team".to_owned()
            }),
            "a create never replaces a profile that exists"
        );
        assert_eq!(
            validate_new_profile("fresh", &names(&document)),
            Ok(()),
            "a name the document does not record is the one a create writes"
        );
    }

    #[test]
    fn adds_an_empty_routing_object_under_the_new_name() {
        let built = with_new_profile(&document(), "fresh").expect("a name the rule keeps");
        assert_eq!(
            built["profiles"]["fresh"],
            json!({}),
            "a new profile starts empty: its agents are its own business (S2)"
        );
    }

    #[test]
    fn leaves_every_other_member_of_the_document_byte_identical() {
        let original = document();
        let mut built = with_new_profile(&original, "fresh").expect("a name the rule keeps");
        built["profiles"]
            .as_object_mut()
            .expect("profiles")
            .remove("fresh");
        assert_eq!(
            built, original,
            "removing the key the create added gives back the document it was given"
        );
    }

    #[test]
    fn the_create_adds_one_key_and_keeps_the_profiles_that_were_there() {
        let original = document();
        let built = with_new_profile(&original, "fresh").expect("a name the rule keeps");
        let before = original["profiles"].as_object().expect("profiles");
        let after = built["profiles"].as_object().expect("profiles");
        assert_eq!(after.len(), before.len() + 1, "one key was added");
        for (name, routing) in before {
            assert_eq!(&after[name], routing, "{name} is not this create's");
        }
        assert_eq!(
            built["active"], original["active"],
            "no profile is made active"
        );
        assert_eq!(built["workflow"], original["workflow"]);
        assert_eq!(built["future"], original["future"]);
        assert_eq!(built["kind"], original["kind"]);
        assert_eq!(built["version"], original["version"]);
    }

    #[test]
    fn writes_nothing_for_a_name_the_owner_would_refuse() {
        for name in ["", ".hidden", "team two", "equipo-ñ", "__proto__"] {
            assert_eq!(
                with_new_profile(&document(), name),
                None,
                "{name:?} is never written"
            );
        }
        assert_eq!(
            with_new_profile(&document(), &name_of(PROFILE_NAME_MAX + 1)),
            None
        );
    }

    #[test]
    fn writes_nothing_for_a_name_the_document_already_records() {
        assert_eq!(
            with_new_profile(&document(), "team"),
            None,
            "an existing profile is never replaced by a create"
        );
    }

    #[test]
    fn writes_nothing_for_a_document_this_rule_cannot_extend() {
        assert_eq!(with_new_profile(&json!("nope"), "fresh"), None);
        assert_eq!(
            with_new_profile(&json!({"active": "team"}), "fresh"),
            None,
            "a document with no `profiles` is not one to invent a profile in"
        );
        assert_eq!(
            with_new_profile(&json!({"profiles": []}), "fresh"),
            None,
            "a `profiles` that is not an object has no key to add"
        );
    }
}
