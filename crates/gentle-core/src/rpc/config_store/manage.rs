//! RENAMING, DUPLICATING and DELETING ONE profile (profile-management T3, S5), and
//! choosing which one the global layer uses (profile-management T4, S6).
//!
//! This is the pure half of the three writes the Profile tab makes, layer by
//! layer the same shape as the create ([`super::profile`]): every builder takes
//! the store's own `verbatim` - the document exactly as the owner sent it - and
//! answers the COMPLETE new content of that store, so every member this action
//! does not name survives byte for byte (`desktop-rpc.md:275-302`).
//!
//! What `set_config` does NOT do is the ground the whole module stands on
//! (profile-management L2): it validates and replaces a document and maintains
//! none of its neighbours. So a rename has to move `workflow.<old>` and an
//! `active` that named the old profile ITSELF, in the same `profiles` write, and
//! a delete has to leave `active` naming a profile that EXISTS - an `active` left
//! naming a removed profile is `invalid_data` for the whole write. The chains and
//! the pin live in OTHER stores and are their own writes, which is why these
//! builders are one document each.
//!
//! The name rules are the store's own and come from the create's module: a profile
//! name matches `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$` and is never one of the three
//! names every record already has. A duplicate is a CREATE of a name that holds no
//! profile yet; a rename is a create of the new name plus a removal of the old
//! one, so the old name is not "taken" by itself. Nothing here applies anything
//! (S5, S8): a profile write STORES the definition.
//!
//! Choosing the DEFAULT profile (`active`) is here too (T4, S6): the same kind of
//! write - the whole `profiles` document with one member changed - and still a
//! definition write, never the channel's `apply_profile`.

use serde_json::{Map, Value};

use super::profile::{validate_new_profile, NewProfileInvalid};

/// Why one RENAME is not one this app may write.
///
/// Each case is one thing the user can fix, and each refusal happens BEFORE a
/// request exists (S4): the store's own `invalid_data` is never this app's fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameProfileInvalid {
    /// The document records no profile by the name the tab asked to rename.
    UnknownProfile { name: String },
    /// The NEW name, by the store's own rule: the pattern, a reserved name, or a
    /// name another profile already records.
    NewName(NewProfileInvalid),
}

impl std::fmt::Display for RenameProfileInvalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownProfile { name } => {
                write!(f, "the store records no profile called {name}")
            }
            Self::NewName(refused) => refused.fmt(f),
        }
    }
}

impl std::error::Error for RenameProfileInvalid {}

/// Why one DELETE is not one this app may write.
///
/// The default is the rule with teeth (L11 b): a document whose `active` names a
/// profile that does not exist is `invalid_data` at the owner, so deleting the
/// DEFAULT profile requires saying which remaining profile becomes the default,
/// and that name travels in the same `profiles` write that removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveProfileInvalid {
    /// The document records no profile by that name.
    UnknownProfile { name: String },
    /// It is the ONLY profile: deleting it would leave an `active` naming
    /// nothing, and there is no remaining profile to name instead.
    OnlyProfile { name: String },
    /// It is the default and the dialog chose no replacement.
    NoDefaultChosen,
    /// The chosen replacement is the removed profile itself, or one the document
    /// does not record - so it would be a name that does not exist either.
    DefaultNotRemaining { name: String },
}

impl std::fmt::Display for RemoveProfileInvalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownProfile { name } => {
                write!(f, "the store records no profile called {name}")
            }
            Self::OnlyProfile { name } => write!(
                f,
                "{name} is the only profile, and a delete never leaves the default naming none"
            ),
            Self::NoDefaultChosen => {
                write!(
                    f,
                    "the profile is the default, and no replacement was chosen"
                )
            }
            Self::DefaultNotRemaining { name } => {
                write!(
                    f,
                    "the chosen default {name} is not a profile the delete keeps"
                )
            }
        }
    }
}

impl std::error::Error for RemoveProfileInvalid {}

/// The names `document.profiles` records, or `None` when that member is not an
/// object: the shape every builder here refuses to guess at.
fn names_of(document: &Map<String, Value>) -> Option<Vec<String>> {
    Some(
        document
            .get("profiles")?
            .as_object()?
            .keys()
            .cloned()
            .collect(),
    )
}

/// The profile the document records as the global default, if any.
fn active_of(document: &Map<String, Value>) -> Option<String> {
    document.get("active")?.as_str().map(str::to_owned)
}

/// Whether `name` is a name a RENAME may take, over the names the document
/// records minus the old one - which this rename frees.
///
/// `Ok(())` also for the old name itself: a rename to the same name has nothing to
/// write, which is the caller's own "unchanged" case and never a refusal.
pub fn validate_rename_name(
    existing_names: &[&str],
    from: &str,
    to: &str,
) -> Result<(), RenameProfileInvalid> {
    if !existing_names.contains(&from) {
        return Err(RenameProfileInvalid::UnknownProfile {
            name: from.to_owned(),
        });
    }
    let remaining: Vec<&str> = existing_names
        .iter()
        .copied()
        .filter(|name| *name != from)
        .collect();
    validate_new_profile(to, &remaining).map_err(RenameProfileInvalid::NewName)
}

/// Whether `name` may be removed from a document recording `existing_names`,
/// whose default is `active`, when `chosen` is the profile the dialog named as
/// the new default.
pub fn validate_removal(
    existing_names: &[&str],
    name: &str,
    active: Option<&str>,
    chosen: Option<&str>,
) -> Result<(), RemoveProfileInvalid> {
    if !existing_names.contains(&name) {
        return Err(RemoveProfileInvalid::UnknownProfile {
            name: name.to_owned(),
        });
    }
    if existing_names.len() <= 1 {
        return Err(RemoveProfileInvalid::OnlyProfile {
            name: name.to_owned(),
        });
    }
    if active != Some(name) {
        return Ok(());
    }
    let Some(chosen) = chosen else {
        return Err(RemoveProfileInvalid::NoDefaultChosen);
    };
    let remaining: Vec<&str> = existing_names
        .iter()
        .copied()
        .filter(|existing| *existing != name)
        .collect();
    if !remaining.contains(&chosen) {
        return Err(RemoveProfileInvalid::DefaultNotRemaining {
            name: chosen.to_owned(),
        });
    }
    Ok(())
}

/// The `profiles` document `verbatim` with ONLY `active` changed to `name` - the
/// profile the GLOBAL layer uses for new chats - or `None` when the document
/// defines no profile by that name.
///
/// This is the plain choice of a default (profile-management T4, S6), and it is a
/// DEFINITION write, not an apply: `active` is a member of the `profiles`
/// document, so it is written by `set_config` with the rest of the document byte
/// for byte, and nothing is bound to a running chat. Making a profile the default
/// the way the terminal does it - `apply_profile` in `default` mode, with the
/// screen's own confirmation - stays [`super::super::profile_apply`].
///
/// The name must be one the document already records: the owner refuses a document
/// whose `active` names a profile it does not have (`invalid_data` for the WHOLE
/// write), and this app never invents a profile by pointing the default at it.
///
/// `None` - nothing is written - for a name `profiles` does not hold, a `value`
/// that is not an object, and a `profiles` that is not one.
pub fn with_active_profile(verbatim: &Value, name: &str) -> Option<Value> {
    let mut document = verbatim.as_object()?.clone();
    if !document.get("profiles")?.as_object()?.contains_key(name) {
        return None;
    }
    document.insert("active".to_owned(), Value::String(name.to_owned()));
    Some(Value::Object(document))
}

/// The `profiles` document `verbatim` with `profiles.<name>` added as a COPY of
/// `profiles.<source>` - the whole routing object, verbatim - or `None` when
/// there is nothing this rule may write.
///
/// The copy carries the source's agents, models, thinking and every member this
/// contract does not model, because `data` is the COMPLETE content of the store:
/// a duplicate is the fastest way to a second profile with the same routing and a
/// name of its own. Chains and `workflow` are NOT copied: they live in other
/// members (and, for chains, in another store), and the dialog says so.
///
/// `None` - nothing is written - for a source the document does not record, a
/// name [`validate_new_profile`] refuses, a `value` that is not an object, and a
/// `profiles` that is not one.
pub fn with_duplicated_profile(verbatim: &Value, source: &str, name: &str) -> Option<Value> {
    let mut document = verbatim.as_object()?.clone();
    let profiles = document.get_mut("profiles")?.as_object_mut()?;
    let routing = profiles.get(source)?.clone();
    let existing: Vec<&str> = profiles.keys().map(String::as_str).collect();
    validate_new_profile(name, &existing).ok()?;
    profiles.insert(name.to_owned(), routing);
    Some(Value::Object(document))
}

/// The `profiles` document `verbatim` with `profiles.<from>` moved to
/// `profiles.<to>` - the routing object verbatim - its `workflow.<from>` entry
/// moved with it, and `active` rewritten when it named the old profile, or `None`
/// when there is nothing this rule may write.
///
/// All three members travel in ONE write because `set_config` maintains none of
/// them (L2): an `active` left naming a profile the document no longer has is
/// `invalid_data` for the whole document, and the `workflow` entry is the profile's
/// orchestration mode, which belongs to that profile and not to its name.
///
/// `None` - nothing is written - for a rename to the name it already has, a
/// `from` the document does not record, a `to` [`validate_rename_name`] refuses, a
/// `value` that is not an object, a `profiles` that is not one, a `workflow` that
/// is not one, and an `active` that is neither a string nor absent.
pub fn with_renamed_profile(verbatim: &Value, from: &str, to: &str) -> Option<Value> {
    if from == to {
        return None;
    }
    let mut document = verbatim.as_object()?.clone();
    let existing = names_of(&document)?;
    let names: Vec<&str> = existing.iter().map(String::as_str).collect();
    validate_rename_name(&names, from, to).ok()?;
    match document.get("active") {
        // Absent and `null` both mean the store names no default.
        None | Some(Value::Null) => {}
        Some(Value::String(_)) => {}
        Some(_) => return None,
    }
    {
        let profiles = document.get_mut("profiles")?.as_object_mut()?;
        let routing = profiles.get(from)?.clone();
        profiles.insert(to.to_owned(), routing);
        profiles.remove(from)?;
    }
    let emptied = match document.get_mut("workflow") {
        Some(Value::Object(workflow)) => {
            // Only a profile that HAS an entry moves one: absence is the owner's
            // own default mode, and it stays absent.
            if let Some(entry) = workflow.remove(from) {
                workflow.insert(to.to_owned(), entry);
            }
            workflow.is_empty()
        }
        None => false,
        // A `workflow` this rule cannot read is not a document to write.
        Some(_) => return None,
    };
    if emptied {
        document.remove("workflow");
    }
    if active_of(&document).as_deref() == Some(from) {
        document.insert("active".to_owned(), Value::String(to.to_owned()));
    }
    Some(Value::Object(document))
}

/// The `profile_fallbacks` document `verbatim` with `profiles.<from>` moved to
/// `profiles.<to>`, chains verbatim, or `None` when there is nothing this rule
/// may write.
///
/// This is the rename's SECOND write: the chains live in their own store, and
/// `set_config` does not follow a rename there either (L2). A profile the store
/// records no chains for has nothing to move, which is `None` - the caller does
/// not write, and says so honestly.
///
/// `None` too for a `to` the document already records (never merged with one that
/// exists), a `value` that is not an object, and a `profiles` that is not one.
pub fn with_renamed_fallbacks(verbatim: &Value, from: &str, to: &str) -> Option<Value> {
    if from == to {
        return None;
    }
    let mut document = verbatim.as_object()?.clone();
    let profiles = document.get_mut("profiles")?.as_object_mut()?;
    if profiles.contains_key(to) {
        return None;
    }
    let chains = profiles.remove(from)?;
    profiles.insert(to.to_owned(), chains);
    Some(Value::Object(document))
}

/// The `profiles` document `verbatim` with `profiles.<name>` removed, its
/// `workflow.<name>` entry removed, and `active` set to `chosen` when it named the
/// removed profile - or `None` when there is nothing this rule may write.
///
/// The reason the replacement travels HERE (L11 b): the store refuses a document
/// whose `active` names a profile it does not have, so the removal and the new
/// default are one write or they are nothing.
///
/// `None` - nothing is written - for a name the document does not record, the
/// only profile ([`RemoveProfileInvalid::OnlyProfile`]), the default without a
/// chosen replacement, a chosen name that is not a remaining profile, a `value`
/// that is not an object, and a `profiles` that is not one.
pub fn with_removed_profile(verbatim: &Value, name: &str, chosen: Option<&str>) -> Option<Value> {
    let mut document = verbatim.as_object()?.clone();
    let existing = names_of(&document)?;
    let names: Vec<&str> = existing.iter().map(String::as_str).collect();
    let active = active_of(&document);
    validate_removal(&names, name, active.as_deref(), chosen).ok()?;
    document
        .get_mut("profiles")?
        .as_object_mut()?
        .remove(name)?;
    let emptied = match document.get_mut("workflow") {
        Some(Value::Object(workflow)) => {
            workflow.remove(name);
            workflow.is_empty()
        }
        None => false,
        // A `workflow` this rule cannot read is not a document to write.
        Some(_) => return None,
    };
    if emptied {
        document.remove("workflow");
    }
    if active.as_deref() == Some(name) {
        let chosen = chosen?;
        document.insert("active".to_owned(), Value::String(chosen.to_owned()));
    }
    Some(Value::Object(document))
}

/// The `profile_fallbacks` document `verbatim` with the whole entry of `name`
/// removed, or `None` when there is nothing this rule may write.
///
/// This is the delete's SECOND write, and it removes the profile's chains, never
/// another profile's: a store that records none for it has nothing to remove,
/// which is `None` and not an empty document.
pub fn with_removed_fallbacks(verbatim: &Value, name: &str) -> Option<Value> {
    let mut document = verbatim.as_object()?.clone();
    let profiles = document.get_mut("profiles")?.as_object_mut()?;
    profiles.remove(name)?;
    Some(Value::Object(document))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::{
        validate_removal, validate_rename_name, with_active_profile, with_duplicated_profile,
        with_removed_fallbacks, with_removed_profile, with_renamed_fallbacks, with_renamed_profile,
        RemoveProfileInvalid, RenameProfileInvalid,
    };
    use crate::rpc::config_store::profile::NewProfileInvalid;

    /// A profiles document with two profiles, a `workflow` entry for each, the
    /// `active` marker on `team`, and a member of the envelope this contract does
    /// not model - so a write that reshapes more than it names is visible.
    fn document() -> Value {
        json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "active": "team",
            "future": {"seed": true},
            "profiles": {
                "team": {
                    "orchestrator": {"model": "anthropic/claude-opus-4", "thinking": "high"},
                    "worker": {"model": "openai/gpt-5"}
                },
                "other": {"worker": {"model": "openai/gpt-5-mini", "futureRow": {"weight": 2}}}
            },
            "workflow": {
                "team": {"orchestratorMode": "full-delegation"},
                "other": {"orchestratorMode": "organic"}
            }
        })
    }

    /// The `profile_fallbacks` document: a chain for each profile, and an unknown
    /// member of one step this contract does not model.
    fn fallbacks() -> Value {
        json!({
            "kind": "gentle-pi.profile_model_fallbacks",
            "version": 1,
            "future": {"seed": true},
            "profiles": {
                "team": {
                    "*": [{"model": "anthropic/claude-haiku-4-5", "futureStep": {"rank": 1}}],
                    "worker": [{"model": "openai/gpt-5-mini"}]
                },
                "other": {"*": [{"model": "openai/gpt-5"}]}
            }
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

    #[test]
    fn choosing_the_default_changes_only_the_active_member() {
        let original = document();
        let built =
            with_active_profile(&original, "other").expect("a profile the document defines");

        assert_eq!(
            built["active"],
            json!("other"),
            "S6: the write is the profiles document with ONLY `active` changed"
        );
        let mut reverted = built.clone();
        reverted["active"] = original["active"].clone();
        assert_eq!(
            reverted, original,
            "every other member of the document - the profiles, their workflow entries, the \
             envelope's own unknown member - is the one it was given"
        );
    }

    #[test]
    fn choosing_the_default_writes_nothing_for_a_name_the_document_does_not_define() {
        for name in ["ghost", "Team", ""] {
            assert_eq!(
                with_active_profile(&document(), name),
                None,
                "{name:?} is not a profile the document defines, so nothing is written"
            );
        }
    }

    #[test]
    fn choosing_the_default_writes_nothing_for_a_document_this_rule_cannot_read() {
        assert_eq!(with_active_profile(&json!("nope"), "team"), None);
        assert_eq!(
            with_active_profile(&json!({ "active": "team" }), "team"),
            None,
            "a document with no `profiles` defines no profile to choose"
        );
        assert_eq!(
            with_active_profile(&json!({ "profiles": [] }), "team"),
            None,
            "and neither does one whose `profiles` is not an object"
        );
    }

    #[test]
    fn choosing_the_profile_that_already_is_the_default_changes_nothing() {
        let original = document();
        assert_eq!(
            with_active_profile(&original, "team"),
            Some(original.clone()),
            "the builder still answers the document: whether that is worth a write is the \
             caller's Unchanged, never a different document"
        );
    }

    #[test]
    fn a_duplicate_adds_a_copy_of_the_routing_and_nothing_else() {
        let original = document();
        let built = with_duplicated_profile(&original, "team", "copy").expect("a name to write");

        assert_eq!(
            built["profiles"]["copy"], original["profiles"]["team"],
            "the copy is the source profile's whole routing object, verbatim"
        );
        assert_eq!(
            built["profiles"]["team"], original["profiles"]["team"],
            "and the source profile is untouched"
        );
        assert_eq!(
            built["active"], original["active"],
            "a duplicate never moves the default"
        );
        assert_eq!(
            built["workflow"], original["workflow"],
            "nor copies or moves an orchestration mode"
        );
        assert_eq!(built["future"], original["future"]);
        assert_eq!(built["kind"], original["kind"]);
        assert_eq!(built["version"], original["version"]);
    }

    #[test]
    fn a_duplicate_copies_the_agent_rows_this_contract_does_not_model() {
        let built = with_duplicated_profile(&document(), "other", "copy").expect("a name to write");
        assert_eq!(
            built["profiles"]["copy"]["worker"]["futureRow"],
            json!({"weight": 2}),
            "the row's unknown member travels with the copy: `data` is the whole store"
        );
    }

    #[test]
    fn a_duplicate_writes_one_key_and_leaves_the_rest_of_the_document_byte_identical() {
        let original = document();
        let mut built =
            with_duplicated_profile(&original, "team", "copy").expect("a name to write");
        built["profiles"]
            .as_object_mut()
            .expect("profiles")
            .remove("copy");
        assert_eq!(
            built, original,
            "removing the key the duplicate added gives back the document it was given"
        );
    }

    #[test]
    fn a_duplicate_refuses_a_name_the_store_already_records() {
        assert_eq!(
            with_duplicated_profile(&document(), "team", "other"),
            None,
            "a duplicate never replaces a profile that exists"
        );
    }

    #[test]
    fn a_duplicate_refuses_a_name_the_store_would_not_keep() {
        for name in [
            "",
            ".hidden",
            "team two",
            "equipo-ñ",
            "__proto__",
            "constructor",
        ] {
            assert_eq!(
                with_duplicated_profile(&document(), "team", name),
                None,
                "{name:?} is never written"
            );
        }
        assert_eq!(
            with_duplicated_profile(&document(), "team", &"p".repeat(65)),
            None,
            "a name past the pattern's own limit is never written"
        );
    }

    #[test]
    fn a_duplicate_writes_nothing_for_a_source_the_document_does_not_define() {
        assert_eq!(
            with_duplicated_profile(&document(), "gone", "copy"),
            None,
            "a duplicate copies a profile that exists, and invents none"
        );
    }

    #[test]
    fn a_duplicate_writes_nothing_for_a_document_this_rule_cannot_extend() {
        assert_eq!(
            with_duplicated_profile(&json!("nope"), "team", "copy"),
            None
        );
        assert_eq!(with_duplicated_profile(&json!({}), "team", "copy"), None);
        assert_eq!(
            with_duplicated_profile(&json!({"profiles": []}), "team", "copy"),
            None
        );
    }

    #[test]
    fn a_rename_moves_the_routing_under_the_new_name() {
        let original = document();
        let built = with_renamed_profile(&original, "team", "renamed").expect("a name to write");

        assert_eq!(
            built["profiles"]["renamed"], original["profiles"]["team"],
            "the routing object travels verbatim"
        );
        assert!(
            built["profiles"].get("team").is_none(),
            "and the old key is gone: {}",
            built["profiles"]
        );
        assert_eq!(
            built["profiles"]["other"], original["profiles"]["other"],
            "another profile is not this rename's"
        );
    }

    #[test]
    fn a_rename_moves_the_workflow_entry_and_follows_the_default() {
        let built = with_renamed_profile(&document(), "team", "renamed").expect("a name to write");

        assert_eq!(
            built["workflow"]["renamed"],
            json!({"orchestratorMode": "full-delegation"}),
            "the profile's orchestration mode is its own, and travels with it"
        );
        assert!(
            built["workflow"].get("team").is_none(),
            "the old name keeps no entry: {}",
            built["workflow"]
        );
        assert_eq!(
            built["workflow"]["other"],
            json!({"orchestratorMode": "organic"}),
            "another profile's mode is not this rename's"
        );
        assert_eq!(
            built["active"],
            json!("renamed"),
            "L2: `set_config` does not follow a rename, so the default is rewritten here"
        );
    }

    #[test]
    fn a_rename_of_a_profile_that_is_not_the_default_leaves_the_default_alone() {
        let built = with_renamed_profile(&document(), "other", "renamed").expect("a name to write");
        assert_eq!(
            built["active"],
            json!("team"),
            "only an `active` that named the old profile follows it"
        );
    }

    #[test]
    fn a_rename_leaves_the_rest_of_the_document_byte_identical() {
        let original = document();
        let renamed = with_renamed_profile(&original, "team", "renamed").expect("a name to write");
        let back = with_renamed_profile(&renamed, "renamed", "team").expect("a name to write");
        assert_eq!(
            back, original,
            "renaming it back gives back the document it was given: no member was reshaped"
        );
    }

    #[test]
    fn a_rename_keeps_an_absent_workflow_absent() {
        let without = json!({"active": "team", "profiles": {"team": {}, "other": {}}});
        let built = with_renamed_profile(&without, "team", "renamed").expect("a name to write");
        assert!(
            built.get("workflow").is_none(),
            "absence is the owner's own default mode, and it is never invented: {built}"
        );
    }

    #[test]
    fn a_rename_takes_the_old_name_out_of_the_name_rule() {
        assert_eq!(
            validate_rename_name(&["team", "other"], "team", "team"),
            Ok(()),
            "the old name is freed by the rename itself, so it is not `Taken`"
        );
        assert_eq!(
            validate_rename_name(&["team", "other"], "team", "team.v2"),
            Ok(())
        );
    }

    #[test]
    fn a_rename_refuses_a_name_another_profile_already_records() {
        assert_eq!(
            validate_rename_name(&["team", "other"], "team", "other"),
            Err(RenameProfileInvalid::NewName(NewProfileInvalid::Taken {
                name: "other".to_owned()
            })),
            "a rename never merges into a profile that exists"
        );
        assert_eq!(with_renamed_profile(&document(), "team", "other"), None);
    }

    #[test]
    fn a_rename_refuses_a_name_the_store_would_not_keep() {
        for name in ["", ".hidden", "team two", "__proto__"] {
            assert_eq!(
                with_renamed_profile(&document(), "team", name),
                None,
                "{name:?} is never written"
            );
        }
    }

    #[test]
    fn a_rename_writes_nothing_for_a_profile_the_document_does_not_define() {
        assert_eq!(
            validate_rename_name(&["team"], "gone", "fresh"),
            Err(RenameProfileInvalid::UnknownProfile {
                name: "gone".to_owned()
            })
        );
        assert_eq!(with_renamed_profile(&document(), "gone", "fresh"), None);
    }

    #[test]
    fn a_rename_to_the_same_name_writes_nothing() {
        assert_eq!(
            with_renamed_profile(&document(), "team", "team"),
            None,
            "there is nothing to write, and the runtime says so"
        );
    }

    #[test]
    fn a_rename_writes_nothing_for_a_document_this_rule_cannot_reshape() {
        assert_eq!(with_renamed_profile(&json!("nope"), "team", "fresh"), None);
        assert_eq!(
            with_renamed_profile(
                &json!({"profiles": {"team": {}}, "workflow": []}),
                "team",
                "fresh"
            ),
            None,
            "a `workflow` that is not an object is not a document to write"
        );
        assert_eq!(
            with_renamed_profile(
                &json!({"profiles": {"team": {}}, "active": 7}),
                "team",
                "fresh"
            ),
            None,
            "nor is an `active` that is not a string"
        );
    }

    #[test]
    fn the_chains_of_a_renamed_profile_move_in_their_own_write() {
        let original = fallbacks();
        let built = with_renamed_fallbacks(&original, "team", "renamed").expect("chains to move");

        assert_eq!(
            built["profiles"]["renamed"], original["profiles"]["team"],
            "every chain of the profile travels verbatim, unknown step members included"
        );
        assert!(
            built["profiles"].get("team").is_none(),
            "and the old key is gone: {}",
            built["profiles"]
        );
        assert_eq!(
            built["profiles"]["other"], original["profiles"]["other"],
            "another profile's chains are not this rename's"
        );
        assert_eq!(built["future"], original["future"]);
    }

    #[test]
    fn the_chains_write_nothing_for_a_profile_that_has_none() {
        assert_eq!(
            with_renamed_fallbacks(&fallbacks(), "gone", "renamed"),
            None,
            "a profile the store records no chains for has nothing to move"
        );
    }

    #[test]
    fn the_chains_never_merge_into_a_profile_that_has_them() {
        assert_eq!(
            with_renamed_fallbacks(&fallbacks(), "team", "other"),
            None,
            "two profiles' chains are never merged into one entry"
        );
    }

    #[test]
    fn a_delete_removes_the_profile_its_mode_and_its_default() {
        let original = document();
        let built =
            with_removed_profile(&original, "team", Some("other")).expect("a removal to write");

        assert!(
            built["profiles"].get("team").is_none(),
            "the profile is gone: {}",
            built["profiles"]
        );
        assert!(
            built["workflow"].get("team").is_none(),
            "and its orchestration mode with it: {}",
            built["workflow"]
        );
        assert_eq!(
            built["active"],
            json!("other"),
            "L11(b): the same write points the default at a profile that exists"
        );
        assert_eq!(
            built["profiles"]["other"], original["profiles"]["other"],
            "the profile that stays is untouched"
        );
        assert_eq!(built["future"], original["future"]);
    }

    #[test]
    fn a_delete_drops_a_workflow_it_empties() {
        let only_entry = json!({
            "active": "team",
            "profiles": {"team": {}, "other": {}},
            "workflow": {"team": {"orchestratorMode": "full-delegation"}}
        });
        let built = with_removed_profile(&only_entry, "team", Some("other")).expect("a removal");
        assert!(
            built.get("workflow").is_none(),
            "an emptied `workflow` is removed entirely, as a mode save already removes it: {built}"
        );
    }

    #[test]
    fn a_delete_of_a_profile_that_is_not_the_default_keeps_the_default() {
        let built = with_removed_profile(&document(), "other", None).expect("a removal to write");
        assert_eq!(
            built["active"],
            json!("team"),
            "only a default that named the removed profile is rewritten"
        );
        assert_eq!(
            built["workflow"]["team"],
            json!({"orchestratorMode": "full-delegation"}),
            "and the other profile's mode stays"
        );
    }

    #[test]
    fn a_delete_keeps_every_other_member_byte_identical() {
        let original = document();
        let built = with_removed_profile(&original, "other", None).expect("a removal to write");
        let mut rebuilt = built.clone();
        rebuilt["profiles"]["other"] = original["profiles"]["other"].clone();
        rebuilt["workflow"]["other"] = original["workflow"]["other"].clone();
        assert_eq!(
            rebuilt, original,
            "putting back what the delete removed gives back the document it was given"
        );
    }

    #[test]
    fn a_delete_refuses_the_only_profile() {
        let one = json!({"active": "team", "profiles": {"team": {}}});
        assert_eq!(
            with_removed_profile(&one, "team", None),
            None,
            "the only profile is never removed: there is no name left for the default"
        );
        assert_eq!(
            validate_removal(&["team"], "team", Some("team"), Some("team")),
            Err(RemoveProfileInvalid::OnlyProfile {
                name: "team".to_owned()
            }),
            "and no chosen replacement makes it removable"
        );
    }

    #[test]
    fn a_delete_refuses_the_default_without_a_chosen_replacement() {
        assert_eq!(
            validate_removal(&["team", "other"], "team", Some("team"), None),
            Err(RemoveProfileInvalid::NoDefaultChosen)
        );
        assert_eq!(with_removed_profile(&document(), "team", None), None);
    }

    #[test]
    fn a_delete_refuses_a_chosen_default_the_document_does_not_keep() {
        for chosen in ["team", "gone"] {
            assert_eq!(
                validate_removal(&["team", "other"], "team", Some("team"), Some(chosen)),
                Err(RemoveProfileInvalid::DefaultNotRemaining {
                    name: chosen.to_owned()
                }),
                "{chosen} is not a profile this delete keeps"
            );
            assert_eq!(
                with_removed_profile(&document(), "team", Some(chosen)),
                None
            );
        }
    }

    #[test]
    fn a_delete_accepts_a_document_with_no_default_at_all() {
        let none = json!({"profiles": {"team": {}, "other": {}}});
        let built = with_removed_profile(&none, "team", None).expect("a removal to write");
        assert!(
            built.get("active").is_none(),
            "a document that named no default keeps naming none: no key is invented"
        );
    }

    #[test]
    fn a_delete_writes_nothing_for_a_profile_the_document_does_not_define() {
        assert_eq!(
            validate_removal(&names(&document()), "gone", Some("team"), None),
            Err(RemoveProfileInvalid::UnknownProfile {
                name: "gone".to_owned()
            })
        );
        assert_eq!(with_removed_profile(&document(), "gone", None), None);
    }

    #[test]
    fn a_delete_writes_nothing_for_a_document_this_rule_cannot_reshape() {
        assert_eq!(
            with_removed_profile(&json!("nope"), "team", Some("other")),
            None
        );
        assert_eq!(
            with_removed_profile(
                &json!({"profiles": {"team": {}, "other": {}}, "workflow": 3}),
                "team",
                Some("other")
            ),
            None
        );
    }

    #[test]
    fn the_chains_of_a_deleted_profile_are_removed_in_their_own_write() {
        let original = fallbacks();
        let built = with_removed_fallbacks(&original, "team").expect("chains to remove");

        assert!(
            built["profiles"].get("team").is_none(),
            "every chain of the profile goes: {}",
            built["profiles"]
        );
        assert_eq!(
            built["profiles"]["other"], original["profiles"]["other"],
            "another profile's chains stay byte-identical"
        );
        assert_eq!(built["future"], original["future"]);
    }

    #[test]
    fn the_chains_of_a_deleted_profile_write_nothing_when_it_has_none() {
        assert_eq!(
            with_removed_fallbacks(&fallbacks(), "gone"),
            None,
            "a store that records no chains for it has nothing to remove"
        );
    }
}
