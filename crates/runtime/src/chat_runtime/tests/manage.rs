//! Renaming, duplicating and deleting ONE profile from the Profile tab, over the
//! chat's own child (profile-management T3, S5, S8, S9).
//!
//! What these tests are the authority on:
//!
//! - the ORDER of the writes: the `profiles` document goes FIRST in every action,
//!   then the chains in `profile_fallbacks`, then the pin layer (S5);
//! - each store's OWN `writeRevision` travels with its own write, and never
//!   another store's;
//! - a write that fails stops the action there, writes nothing more, and still
//!   re-reads the three stores so the page can say what was done and what was not
//!   (S9);
//! - nothing is ever applied: the scripted child panics on `apply_profile`, so a
//!   single stray request would fail every test here (S8).
//!
//! Nothing starts a child: the scripted fake answers the channel, so the wire
//! itself - ids, order and bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::config_store::{RemoveProfileInvalid, SetConfigOutcome};
use gentle_core::rpc::SCHEMA;
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{
    ChatManageWrite, ChatRuntime, ManageInvalid, ManageStep, ManageWriteResult, StoreRead,
};

/// The profiles document the scripted child stores: two profiles, a `workflow`
/// entry for each, the default on `team`, and a member this contract does not
/// model - so a write that reshapes more than it names is visible.
fn document() -> Value {
    json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "team",
        "future": {"seed": true},
        "profiles": {
            "team": {
                "orchestrator": {"model": "openai/gpt-big", "thinking": "high"},
                "worker": {"model": "openai/gpt-small"}
            },
            "solo": {"orchestrator": {"model": "p/solo"}}
        },
        "workflow": {"team": {"orchestratorMode": "full-delegation"}}
    })
}

/// The fallbacks document: chains for `team` and nothing for `solo`.
fn fallbacks() -> Value {
    json!({
        "kind": "gentle-pi.profile_model_fallbacks",
        "version": 1,
        "profiles": {
            "team": {"*": [{"model": "openai/gpt-fallback"}]},
            "solo": {"*": [{"model": "p/other"}]}
        }
    })
}

/// The `get_config` answer of one store, as the child holds it.
///
/// `pins` is derived from the profiles document the child currently stores: a
/// layer naming a profile that no longer exists reads as a STALE pin, which is
/// what the owner reports after a rename or a delete has landed.
fn store_answer(store: &str, profiles: &Value, fallbacks: &Value) -> Value {
    match store {
        "profiles" => json!({
            "store": "profiles",
            "scope": "global",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:profiles-read",
            "value": profiles,
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": "sha256:profiles-write",
            }],
        }),
        "profile_fallbacks" => json!({
            "store": "profile_fallbacks",
            "scope": "global",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:fallbacks-read",
            "value": fallbacks,
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": "sha256:fallbacks-write",
            }],
        }),
        "pins" => {
            let value = match profiles["profiles"].get("team") {
                Some(_) => json!({
                    "resolved": true,
                    "winner": {"source": "repo", "profile": "team"},
                    "stale": [],
                    "invalid": []
                }),
                None => json!({
                    "resolved": false,
                    "stale": [{"source": "repo", "profile": "team"}],
                    "invalid": []
                }),
            };
            json!({
                "store": "pins",
                "scope": "local+repo",
                "readOnly": false,
                "status": "ok",
                "revision": "sha256:pins",
                "value": value,
                "layers": [
                    { "source": "local", "status": "missing" },
                    { "source": "repo", "status": "ok" }
                ],
                "writeTargets": [
                    { "target": "local", "status": "ok", "writeRevision": "sha256:pins-local" },
                    { "target": "repo", "status": "ok", "writeRevision": "sha256:pins-repo" }
                ],
            })
        }
        other => panic!("a manage action never asks {other:?}"),
    }
}

/// The `set_config` answer for one store: the store after the write, the target
/// and the token the next write needs, as the channel documents it.
fn written_answer(store: &str, value: &Value) -> Value {
    let mut answer = store_answer(
        store,
        &json!({ "profiles": {} }),
        &json!({ "profiles": {} }),
    );
    answer["value"] = value.clone();
    answer["writeTarget"] = json!(match store {
        "pins" => "repo",
        _ => "global",
    });
    answer["writeRevision"] = json!("sha256:next");
    answer["changed"] = json!(true);
    answer
}

/// The child these tests talk to: the script, the stores it holds and every
/// `set_config` params it was given.
type ScriptedChild = (
    Script,
    Arc<Mutex<Value>>,
    Arc<Mutex<Value>>,
    Arc<Mutex<Vec<Value>>>,
);

/// A child holding `stored`, whose `get_config` answers the stores as they stand
/// and whose `set_config` records the params and stores `data` - or refuses the
/// store named by `refusal` with that code. Any other method, `apply_profile`
/// included, is a test failure: a manage action STORES and never applies (S8).
fn scripted(stored: Value, refusal: Option<(&'static str, &'static str)>) -> ScriptedChild {
    let profiles = Arc::new(Mutex::new(stored));
    let chains = Arc::new(Mutex::new(fallbacks()));
    let writes: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::clone(&profiles);
    let kept = Arc::clone(&chains);
    let seen = Arc::clone(&writes);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "command": "gentle:desktop",
            "widget": "gentle-desktop-rpc",
            "methods": ["capabilities", "get_config", "set_config"],
            "events": ["config_changed"],
        })),
        "get_config" => {
            let profiles = held.lock().unwrap().clone();
            let fallbacks = kept.lock().unwrap().clone();
            Reply::Data(match params["store"].as_str() {
                Some(store) => store_answer(store, &profiles, &fallbacks),
                None => panic!("a store is always named"),
            })
        }
        "set_config" => {
            seen.lock().unwrap().push(params.clone());
            let store = params["store"].as_str().unwrap_or_default();
            if let Some((refused, code)) = refusal {
                if refused == store {
                    return Reply::Refused { code };
                }
            }
            let data = params["data"].clone();
            match store {
                "profiles" => *held.lock().unwrap() = data.clone(),
                "profile_fallbacks" => *kept.lock().unwrap() = data.clone(),
                // A pins payload is ONE layer, not a document: the value the
                // child reports moves with it.
                "pins" => {
                    let mut profile = data["profile"].as_str().map(str::to_owned);
                    if data["profile"].is_null() {
                        profile = None;
                    }
                    *held.lock().unwrap() = match profile {
                        Some(name) => json!({
                            "kind": "gentle-pi.agent_model_profiles",
                            "version": 1,
                            "active": "team",
                            "profiles": { "team": {}, name: {} }
                        }),
                        None => json!({
                            "kind": "gentle-pi.agent_model_profiles",
                            "version": 1,
                            "active": "team",
                            "profiles": { "team": {} }
                        }),
                    };
                }
                other => panic!("a manage action never writes {other}"),
            }
            Reply::Data(written_answer(store, &data))
        }
        other => panic!("a manage action stores and never applies: it never asks {other}"),
    });
    (script, profiles, chains, writes)
}

/// The chat these tests write for, already open on the scripted child.
fn opened(
    script: Script,
) -> (
    ChatRuntime,
    Arc<FakeSpawner>,
    gentle_app::ChatId,
    std::sync::mpsc::Receiver<gentle_backend::chat_host::TaggedEvent>,
) {
    let (runtime, spawner, events) = answering(script);
    let (chat, _key) = stored_chat();
    runtime.execute(super::open(&chat));
    (runtime, spawner, chat, events)
}

/// Every `set_config` params the child was given.
fn writes(writes: &Arc<Mutex<Vec<Value>>>) -> Vec<Value> {
    writes.lock().unwrap().clone()
}

/// The stores the child was asked, in order, as `method:store` pairs.
fn asked_stores(spawner: &FakeSpawner) -> Vec<String> {
    let (_chat, key) = stored_chat();
    wire(spawner, &key)
        .iter()
        .map(|asked| match asked.method.as_str() {
            "get_config" => format!(
                "get_config:{}",
                asked.params["store"].as_str().unwrap_or_default()
            ),
            other => other.to_owned(),
        })
        .collect()
}

/// The typed reason nothing was written.
fn failed(result: &ManageWriteResult) -> &SetConfigOutcome {
    match result {
        ManageWriteResult::Stopped(_, failure) => failure,
        other => panic!("expected a typed failure, got {other:?}"),
    }
}

#[test]
fn a_rename_writes_the_profiles_document_first_with_its_mode_and_its_default() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "team", "renamed");

    assert_eq!(write.result, ManageWriteResult::Saved, "{write:?}");
    let sent = writes(&seen);
    assert_eq!(
        sent[0]["store"],
        json!("profiles"),
        "S5: the profiles write goes FIRST in every action"
    );
    let data = &sent[0]["data"];
    assert_eq!(
        data["profiles"]["renamed"],
        document()["profiles"]["team"],
        "the routing object travels verbatim under the new name"
    );
    assert!(data["profiles"].get("team").is_none(), "{data}");
    assert_eq!(
        data["workflow"]["renamed"],
        json!({"orchestratorMode": "full-delegation"}),
        "L2: `set_config` does not move a `workflow` entry, so this write does"
    );
    assert!(data["workflow"].get("team").is_none(), "{data}");
    assert_eq!(
        data["active"],
        json!("renamed"),
        "L2: nor does it follow the default, and an `active` naming a removed profile is `invalid_data`"
    );
    assert_eq!(data["future"], document()["future"]);
}

#[test]
fn the_rename_then_moves_the_chains_in_their_own_write() {
    let (script, _profiles, chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_rename(&chat, "team", "renamed");

    let sent = writes(&seen);
    assert_eq!(sent[1]["store"], json!("profile_fallbacks"), "{sent:?}");
    assert_eq!(
        sent[1]["data"]["profiles"]["renamed"],
        fallbacks()["profiles"]["team"],
        "the chains of the old profile move verbatim"
    );
    assert!(sent[1]["data"]["profiles"].get("team").is_none());
    assert_eq!(
        sent[1]["data"]["profiles"]["solo"],
        fallbacks()["profiles"]["solo"],
        "another profile's chains are not this rename's"
    );
    assert_eq!(
        chains.lock().unwrap()["profiles"]["renamed"],
        fallbacks()["profiles"]["team"],
        "the store now holds them under the new name"
    );
}

#[test]
fn the_rename_then_points_the_pin_at_the_new_name() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_rename(&chat, "team", "renamed");

    let sent = writes(&seen);
    assert_eq!(sent[2]["store"], json!("pins"), "{sent:?}");
    assert_eq!(
        sent[2]["data"],
        json!({"source": "repo", "profile": "renamed"}),
        "the layer that named the old profile is pointed at the new one, and the other layer is untouched"
    );
}

#[test]
fn each_store_carries_its_own_write_revision() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_rename(&chat, "team", "renamed");

    let sent = writes(&seen);
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-write"),
        "the profiles document's own writeTargets[global] token"
    );
    assert_eq!(
        sent[1]["expectedRevision"],
        json!("sha256:fallbacks-write"),
        "the fallbacks document's own token, never the profiles one"
    );
    assert_eq!(
        sent[2]["expectedRevision"],
        json!("sha256:pins-repo"),
        "and the pin layer's own token, never the store's `revision`"
    );
    for sent in &sent {
        assert_ne!(sent["expectedRevision"], json!("sha256:pins"), "{sent}");
    }
}

#[test]
fn a_rename_that_needs_no_neighbour_writes_the_profiles_document_alone() {
    let (script, _profiles, _chains, seen) = scripted(
        json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "active": "solo",
            "profiles": {"solo": {"orchestrator": {}}, "other": {}}
        }),
        None,
    );
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "other", "renamed");

    assert_eq!(write.result, ManageWriteResult::Saved, "{write:?}");
    assert_eq!(
        writes(&seen).len(),
        1,
        "no chains of its own, and no pin naming it: one write, and only one"
    );
}

#[test]
fn a_failing_second_write_stops_the_action_and_re_reads_the_three_stores() {
    let (script, _profiles, _chains, seen) =
        scripted(document(), Some(("profile_fallbacks", "invalid_data")));
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "team", "renamed");

    assert_eq!(
        write.result.step(),
        Some(ManageStep::Chains),
        "the action stopped at the chains, after the profiles write landed: {write:?}"
    );
    assert!(matches!(
        failed(&write.result),
        SetConfigOutcome::InvalidData(_)
    ));
    let sent = writes(&seen);
    assert_eq!(
        sent.len(),
        2,
        "nothing after the failing write was attempted"
    );
    assert_eq!(sent[0]["store"], json!("profiles"));
    assert_eq!(
        sent[1]["store"],
        json!("profile_fallbacks"),
        "the chains were the write that did not happen"
    );
    assert!(
        asked_stores(&spawner)
            .iter()
            .filter(|asked| asked.starts_with("get_config:"))
            .count()
            >= 3,
        "the three stores are re-read so the tab draws what is: {:?}",
        asked_stores(&spawner)
    );
    assert!(
        matches!(write.read.profiles, StoreRead::Read(_)),
        "the re-read answers the profiles store: {write:?}"
    );
    let StoreRead::Read(profiles) = &write.read.profiles else {
        panic!("the profiles store answered")
    };
    assert_eq!(
        profiles.active.as_deref(),
        Some("renamed"),
        "the tab draws the truth the store now holds, half-done and all (S9)"
    );
}

#[test]
fn a_failing_third_write_stops_after_the_chains() {
    let (script, _profiles, chains, seen) =
        scripted(document(), Some(("pins", "revision_conflict")));
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_delete(&chat, "team", Some("solo"));

    assert_eq!(write.result.step(), Some(ManageStep::Pin), "{write:?}");
    let sent = writes(&seen);
    assert_eq!(sent.len(), 3, "the pin was the last write attempted");
    assert!(
        chains.lock().unwrap()["profiles"].get("team").is_none(),
        "the chains write before it did land"
    );
}

#[test]
fn a_rename_to_a_name_the_store_records_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "team", "solo");

    assert!(
        matches!(write.result, ManageWriteResult::Invalid(_)),
        "a rename never merges into a profile that exists: {write:?}"
    );
    assert!(writes(&seen).is_empty(), "nothing was written");
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no set_config leaves for a name the document already records"
    );
}

#[test]
fn a_rename_of_a_profile_the_store_does_not_define_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "gone", "fresh");

    assert_eq!(write.result, ManageWriteResult::UnknownProfile, "{write:?}");
    assert!(writes(&seen).is_empty());
}

#[test]
fn a_rename_to_the_name_it_already_has_is_unchanged_and_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_rename(&chat, "team", "team");

    assert_eq!(write.result, ManageWriteResult::Unchanged, "{write:?}");
    assert!(writes(&seen).is_empty(), "there was nothing to write");
}

#[test]
fn a_duplicate_writes_one_profiles_document_that_copies_the_routing() {
    let (script, stored, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_duplicate(&chat, "team", "copy");

    assert_eq!(write.result, ManageWriteResult::Saved, "{write:?}");
    let sent = writes(&seen);
    assert_eq!(sent.len(), 1, "a duplicate is ONE write: {sent:?}");
    assert_eq!(sent[0]["store"], json!("profiles"));
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-write"),
        "the profiles store's own token"
    );
    let data = &sent[0]["data"];
    assert_eq!(
        data["profiles"]["copy"],
        document()["profiles"]["team"],
        "the whole routing object is copied verbatim - agents, models and every unknown member"
    );
    assert_eq!(
        data["active"],
        document()["active"],
        "a duplicate never moves the default"
    );
    assert_eq!(
        data["workflow"],
        document()["workflow"],
        "nor copies an orchestration mode: it is the profile's own"
    );
    assert_eq!(
        stored.lock().unwrap()["profiles"]["copy"],
        document()["profiles"]["team"],
        "and the store holds it"
    );
}

#[test]
fn a_duplicate_of_a_name_the_store_records_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_duplicate(&chat, "team", "solo");

    assert!(
        matches!(write.result, ManageWriteResult::Invalid(_)),
        "a duplicate never replaces a profile that exists: {write:?}"
    );
    assert!(writes(&seen).is_empty());
}

#[test]
fn a_duplicate_of_a_profile_the_store_does_not_define_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_duplicate(&chat, "gone", "copy");

    assert_eq!(write.result, ManageWriteResult::UnknownProfile, "{write:?}");
    assert!(writes(&seen).is_empty());
}

#[test]
fn a_delete_sets_the_chosen_default_in_the_profiles_write_that_removes_it() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_delete(&chat, "team", Some("solo"));

    assert_eq!(write.result, ManageWriteResult::Saved, "{write:?}");
    let data = &writes(&seen)[0]["data"];
    assert_eq!(writes(&seen)[0]["store"], json!("profiles"));
    assert!(data["profiles"].get("team").is_none(), "{data}");
    assert!(data["workflow"].get("team").is_none(), "{data}");
    assert_eq!(
        data["active"],
        json!("solo"),
        "L11(b): the same write points the default at a profile that exists"
    );
    assert_eq!(data["profiles"]["solo"], document()["profiles"]["solo"]);
}

#[test]
fn a_delete_removes_the_chains_in_its_second_write() {
    let (script, _profiles, chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_delete(&chat, "team", Some("solo"));

    let sent = writes(&seen);
    assert_eq!(sent[1]["store"], json!("profile_fallbacks"), "{sent:?}");
    assert_eq!(sent[1]["expectedRevision"], json!("sha256:fallbacks-write"));
    assert!(sent[1]["data"]["profiles"].get("team").is_none());
    assert!(
        chains.lock().unwrap()["profiles"].get("team").is_none(),
        "the store no longer records chains for the removed profile"
    );
}

#[test]
fn a_delete_clears_the_pin_that_named_it_in_its_third_write() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_delete(&chat, "team", Some("solo"));

    let sent = writes(&seen);
    assert_eq!(sent[2]["store"], json!("pins"), "{sent:?}");
    assert_eq!(
        sent[2]["data"],
        json!({"source": "repo", "profile": null}),
        "the layer that named it is cleared, and the other layer is untouched"
    );
    assert_eq!(sent[2]["expectedRevision"], json!("sha256:pins-repo"));
}

#[test]
fn a_delete_of_the_only_profile_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(
        json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "active": "team",
            "profiles": {"team": {}}
        }),
        None,
    );
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_delete(&chat, "team", None);

    assert_eq!(
        write.result,
        ManageWriteResult::Invalid(ManageInvalid::Remove(RemoveProfileInvalid::OnlyProfile {
            name: "team".to_owned()
        })),
        "the only profile is refused BEFORE a request exists"
    );
    assert!(writes(&seen).is_empty(), "nothing was written");
    assert!(!asked_stores(&spawner)
        .iter()
        .any(|asked| asked == "set_config"));
}

#[test]
fn a_delete_of_the_default_without_a_chosen_replacement_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_delete(&chat, "team", None);

    assert_eq!(
        write.result,
        ManageWriteResult::Invalid(ManageInvalid::Remove(RemoveProfileInvalid::NoDefaultChosen)),
        "{write:?}"
    );
    assert!(writes(&seen).is_empty());
}

#[test]
fn a_delete_of_a_profile_the_store_does_not_define_writes_nothing() {
    let (script, _profiles, _chains, seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_delete(&chat, "gone", None);

    assert_eq!(write.result, ManageWriteResult::UnknownProfile, "{write:?}");
    assert!(writes(&seen).is_empty());
}

#[test]
fn a_failing_first_write_writes_nothing_more_in_any_action() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, _profiles, _chains, seen) = scripted(document(), Some(("profiles", code)));
        let (runtime, _spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_rename(&chat, "team", "renamed");

        assert_eq!(write.result.step(), Some(ManageStep::Profiles), "{write:?}");
        assert_eq!(
            writes(&seen).len(),
            1,
            "{code}: the refusal is an answer, so it is not retried, and nothing after it follows"
        );
        assert!(
            matches!(write.read.profiles, StoreRead::Read(_)),
            "{code}: the tab still re-reads the truth it draws"
        );
    }
}

#[test]
fn every_action_reads_the_three_stores_after_its_writes() {
    let (script, _profiles, _chains, _seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_duplicate(&chat, "team", "copy");

    assert_eq!(
        asked_stores(&spawner),
        [
            "capabilities",
            "get_config:profiles",
            "set_config",
            "get_config:profiles",
            "get_config:profile_fallbacks",
            "get_config:pins"
        ],
        "one read to build the write, the write, then the same three reads a plain read makes"
    );
}

#[test]
fn no_action_ever_applies_a_profile() {
    let (script, _profiles, _chains, _seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_duplicate(&chat, "team", "copy");
    runtime.save_chat_profile_rename(&chat, "team", "renamed");
    runtime.save_chat_profile_delete(&chat, "solo", None);

    let (_chat, key) = stored_chat();
    let methods: Vec<String> = wire(&spawner, &key)
        .iter()
        .map(|asked| asked.method.clone())
        .collect();
    assert!(
        !methods.iter().any(|method| method == "apply_profile"),
        "S8: a manage action stores the definition and applies nothing: {methods:?}"
    );
}

#[test]
fn a_chat_with_no_child_writes_nothing_and_answers_the_not_connected_reason() {
    let (runtime, spawner, _events) = answering(Arc::new(|method: &str, _params: &Value| {
        panic!("a chat with no child is never asked {method}")
    }));
    let chat = gentle_app::ChatId::fresh();

    for write in [
        runtime.save_chat_profile_rename(&chat, "team", "renamed"),
        runtime.save_chat_profile_duplicate(&chat, "team", "copy"),
        runtime.save_chat_profile_delete(&chat, "team", None),
    ] {
        let _: ChatManageWrite = write;
        assert_eq!(
            write.result,
            ManageWriteResult::failed(SetConfigOutcome::NoAnswer(
                gentle_core::rpc::NoAnswer::NotConnected
            ))
        );
        assert_eq!(
            write.read,
            crate::chat_runtime::ChatConfigRead::unasked(),
            "the re-read of a chat with no child is nothing read, not an error"
        );
    }
    assert!(spawner.started().is_empty(), "no child was started for it");
}
