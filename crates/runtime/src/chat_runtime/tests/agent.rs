//! Editing ONE agent row of ONE profile over the chat's own child
//! (profiles-editor T4, S2, S3, S4).
//!
//! The write is a `set_config` of the WHOLE `profiles` document, so what these
//! tests pin is the document that travels: the store's `value` as the child sent
//! it - an unknown document member, another profile's rows and the row's own
//! `tier` included - with only `profiles.<profile>.<agent>`'s `model` and
//! `thinking` set, and the precondition taken from THAT store's
//! `writeTargets[global].writeRevision`. Then the same three reads a plain read
//! makes, so the tab draws the truth the store now holds.
//!
//! Two things these tests are the authority on: a row is only ever EDITED (an
//! unknown profile or agent writes nothing at all), and a save STORES the
//! definition without applying it (S4): no `apply_profile` is ever asked.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the
//! wire itself - ids, order and bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::config_store::{AgentRouteInvalid, SetConfigOutcome};
use gentle_core::rpc::SCHEMA;
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{AgentWriteResult, ChatAgentWrite, ChatRuntime};

/// The profiles document the scripted child stores: an unknown member of the
/// document's own, `workflow`, `active`, two profiles, a row with every member,
/// a row with no `tier`, and another profile that is never this edit's.
fn document() -> Value {
    json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "team",
        "future": {"seed": true},
        "profiles": {
            "team": {
                "orchestrator": {
                    "model": "openai/gpt-big",
                    "thinking": "high",
                    "tier": "frontier"
                },
                "worker": {"model": "openai/gpt-small"},
                "reviewer": {"tier": "cheap"}
            },
            "busy": {
                "orchestrator": {"model": "p/busy", "futureRow": {"weight": 2}}
            }
        },
        "workflow": {"team": {"orchestratorMode": "full-delegation"}}
    })
}

/// The fallbacks and pins stores, only ever re-read here: they must be documents
/// the reader accepts, and this save never writes them.
fn fallbacks_document() -> Value {
    json!({
        "kind": "gentle-pi.profile_model_fallbacks",
        "version": 1,
        "profiles": {"team": {"*": [{"model": "openai/gpt-fallback"}]}}
    })
}

/// The `get_config` answer of one store, as the child holds it.
fn store_answer(store: &str, value: &Value) -> Value {
    match store {
        "profiles" => json!({
            "store": "profiles",
            "scope": "global",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:profiles-read",
            "value": value,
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
            "value": value,
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": "sha256:fallbacks-write",
            }],
        }),
        "pins" => json!({
            "store": "pins",
            "scope": "local+repo",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:pins",
            "value": {"resolved": false, "invalid": [], "stale": []},
            "layers": [],
            "writeTargets": [],
        }),
        other => panic!("the save never asks {other:?}"),
    }
}

/// The `set_config` answer: the store after the write, the target and the token
/// the next write needs, as the channel documents it.
fn written_answer(value: &Value) -> Value {
    let mut answer = store_answer("profiles", value);
    answer["writeTarget"] = json!("global");
    answer["writeRevision"] = json!("sha256:profiles-next");
    answer["changed"] = json!(true);
    answer
}

/// The child an agent save talks to: the script it answers with, the profiles
/// document it stores, and every `set_config` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>);

/// A child whose profiles store IS `stored`: `get_config` answers it as it
/// stands, `set_config` records the params and stores `data` (or refuses with
/// `refusal`). The other two stores answer their documented shape, and any other
/// method - `apply_profile` included - is a test failure: a save STORES and never
/// applies (S4).
fn scripted(stored: Value, refusal: Option<&'static str>) -> ScriptedChild {
    let profiles = Arc::new(Mutex::new(stored));
    let fallbacks = Arc::new(Mutex::new(fallbacks_document()));
    let writes: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::clone(&profiles);
    let chains = Arc::clone(&fallbacks);
    let seen = Arc::clone(&writes);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "command": "gentle:desktop",
            "widget": "gentle-desktop-rpc",
            "methods": ["capabilities", "get_config", "set_config"],
            "events": ["config_changed"],
        })),
        "get_config" => Reply::Data(match params["store"].as_str() {
            Some("profiles") => store_answer("profiles", &held.lock().unwrap()),
            Some("profile_fallbacks") => store_answer("profile_fallbacks", &chains.lock().unwrap()),
            Some("pins") => store_answer("pins", &Value::Null),
            other => panic!("the save never asks {other:?}"),
        }),
        "set_config" => {
            seen.lock().unwrap().push(params.clone());
            if let Some(code) = refusal {
                return Reply::Refused { code };
            }
            let data = params["data"].clone();
            *held.lock().unwrap() = data.clone();
            Reply::Data(written_answer(&data))
        }
        other => panic!("a profile save stores and never applies: it never asks {other}"),
    });
    (script, profiles, writes)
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

/// The stores one save asked, in order, as `method:store` pairs.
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

#[test]
fn the_agent_cell_is_the_only_member_that_changes_and_the_token_is_the_write_one() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(
        &chat,
        "team",
        "orchestrator",
        Some("openai/gpt-next"),
        Some("max"),
    );

    assert_eq!(
        write.result,
        AgentWriteResult::Saved,
        "the documented ok answer is a save: {write:?}"
    );
    let sent = writes(&writes_seen);
    assert_eq!(sent.len(), 1, "one write, and only one");
    assert_eq!(
        sent[0]["store"],
        json!("profiles"),
        "the rows live in the profiles store"
    );
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-write"),
        "S3: the precondition is this store's writeTargets[global].writeRevision"
    );
    assert_ne!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-read"),
        "the store's own revision is never the token"
    );
    assert_ne!(
        sent[0]["expectedRevision"],
        json!("sha256:fallbacks-write"),
        "and another store's token is not this store's"
    );
    let mut expected = document();
    expected["profiles"]["team"]["orchestrator"] =
        json!({"model": "openai/gpt-next", "thinking": "max", "tier": "frontier"});
    assert_eq!(
        sent[0]["data"], expected,
        "every other member is the child's own and only that row changed (S2)"
    );
    assert_eq!(
        sent[0]
            .as_object()
            .expect("an object")
            .keys()
            .collect::<Vec<_>>(),
        ["data", "expectedRevision", "store"],
        "the params are exactly the contract's three"
    );
}

#[test]
fn the_write_is_followed_by_the_same_three_reads_a_plain_read_makes() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_agent(&chat, "team", "worker", Some("openai/gpt-next"), None);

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
        "one read to build the write, the write, then the read of all three stores"
    );
    let (_chat, key) = stored_chat();
    let ids: Vec<String> = wire(&spawner, &key)
        .iter()
        .map(|asked| asked.id.clone())
        .collect();
    assert_eq!(
        ids,
        [
            "desktop-1",
            "desktop-2",
            "desktop-3",
            "desktop-4",
            "desktop-5",
            "desktop-6"
        ],
        "S8: the chat's ONE client numbers the read, the write and the re-read"
    );
}

#[test]
fn the_reread_shows_the_row_the_store_now_holds() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(
        &chat,
        "team",
        "worker",
        Some("openai/gpt-next"),
        Some("low"),
    );

    let agent = &write.read.profiles;
    let crate::chat_runtime::StoreRead::Read(profiles) = agent else {
        panic!("the re-read answers the profiles store: {write:?}");
    };
    let row = &profiles.profiles["team"]["worker"];
    assert_eq!(row.model.as_deref(), Some("openai/gpt-next"));
    assert_eq!(row.thinking.as_deref(), Some("low"));
    assert_eq!(
        profiles.profiles["team"]["orchestrator"].model.as_deref(),
        Some("openai/gpt-big"),
        "the profile's other rows came back with the document"
    );
    assert_eq!(
        profiles.profiles["team"]["orchestrator"].tier.as_deref(),
        Some("frontier"),
        "`tier` survives the round trip"
    );
    assert_eq!(
        profiles.active.as_deref(),
        Some("team"),
        "a save never moves the active profile"
    );
}

#[test]
fn clearing_a_cell_removes_that_member_and_nothing_else() {
    let (script, stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(&chat, "team", "orchestrator", None, Some("low"));

    assert_eq!(write.result, AgentWriteResult::Saved, "{write:?}");
    let row = &writes(&writes_seen)[0]["data"]["profiles"]["team"]["orchestrator"];
    assert_eq!(
        *row,
        json!({"thinking": "low", "tier": "frontier"}),
        "the cleared model is absent, and `tier` is not this editor's"
    );
    assert_eq!(
        stored.lock().unwrap()["profiles"]["busy"]["orchestrator"]["futureRow"],
        json!({"weight": 2}),
        "the row of another profile kept the member this app does not model"
    );
}

#[test]
fn a_profile_the_store_does_not_hold_writes_nothing_at_all() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(&chat, "gone", "worker", Some("p/m"), None);

    assert_eq!(write.result, AgentWriteResult::UnknownProfile);
    assert!(
        writes(&writes_seen).is_empty(),
        "a profile the store does not define is never written"
    );
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no set_config leaves for a profile that does not exist"
    );
    assert!(
        matches!(write.read.profiles, crate::chat_runtime::StoreRead::Read(_)),
        "the tab still re-reads the truth it draws: {write:?}"
    );
}

#[test]
fn an_agent_the_profile_has_no_row_for_writes_nothing_at_all() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(&chat, "team", "helper", Some("p/m"), None);

    assert_eq!(
        write.result,
        AgentWriteResult::UnknownAgent,
        "the view only offers rows the store records; no row is invented here"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
}

#[test]
fn a_route_the_owners_rules_refuse_is_never_sent() {
    let cases: Vec<(Option<&str>, Option<&str>, AgentRouteInvalid)> = vec![
        (Some(""), None, AgentRouteInvalid::BlankModel),
        (
            Some("openai/gpt big"),
            None,
            AgentRouteInvalid::UnsafeModel {
                model: "openai/gpt big".to_owned(),
            },
        ),
        (
            None,
            Some("ultra"),
            AgentRouteInvalid::UnknownThinking {
                thinking: "ultra".to_owned(),
            },
        ),
    ];

    for (model, thinking, expected) in cases {
        let (script, stored, writes_seen) = scripted(document(), None);
        let (runtime, spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_agent(&chat, "team", "worker", model, thinking);

        assert_eq!(
            write.result,
            AgentWriteResult::Invalid(expected.clone()),
            "{expected}"
        );
        assert!(
            writes(&writes_seen).is_empty(),
            "{expected}: a route the owner would refuse is never sent, so an `invalid_data` is never our fault"
        );
        assert!(
            !asked_stores(&spawner)
                .iter()
                .any(|asked| asked == "set_config"),
            "{expected}: no write left the app"
        );
        assert_eq!(
            *stored.lock().unwrap(),
            document(),
            "{expected}: the store is untouched"
        );
    }
}

#[test]
fn a_row_that_already_holds_the_values_is_not_written_again() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(
        &chat,
        "team",
        "orchestrator",
        Some("openai/gpt-big"),
        Some("high"),
    );

    assert_eq!(
        write.result,
        AgentWriteResult::Unchanged,
        "the row already holds it: nothing to save, and no notice"
    );
    assert!(
        writes(&writes_seen).is_empty(),
        "an equal row is never written (no double write, no pointless one)"
    );
}

#[test]
fn a_row_that_stores_no_tier_and_is_cleared_of_both_cells_is_still_a_row() {
    let mut stored = document();
    stored["profiles"]["team"]["reviewer"] = json!({"model": "openai/gpt-cheap"});
    let (script, _stored, writes_seen) = scripted(stored, None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(&chat, "team", "reviewer", None, None);

    assert_eq!(write.result, AgentWriteResult::Saved, "{write:?}");
    assert_eq!(
        writes(&writes_seen)[0]["data"]["profiles"]["team"]["reviewer"],
        json!({}),
        "clearing both cells leaves the row empty, and no tier is invented"
    );
}

#[test]
fn every_refusal_writes_nothing_more_and_re_reads() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, stored, writes_seen) = scripted(document(), Some(code));
        let (runtime, spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_agent(&chat, "team", "worker", Some("p/new"), None);

        let AgentWriteResult::Failed(failure) = &write.result else {
            panic!("{code}: expected a typed failure, got {write:?}");
        };
        match (code, failure.as_ref()) {
            ("revision_conflict", SetConfigOutcome::RevisionConflict(_))
            | ("invalid_data", SetConfigOutcome::InvalidData(_))
            | ("profile_apply_busy", SetConfigOutcome::ApplyBusy(_)) => {}
            (_, other) => panic!("{code} is not {other:?}"),
        }
        assert_eq!(
            writes(&writes_seen).len(),
            1,
            "{code}: the refusal is an answer, so it is not retried"
        );
        assert_eq!(
            *stored.lock().unwrap(),
            document(),
            "{code}: nothing was written"
        );
        assert_eq!(
            asked_stores(&spawner)
                .iter()
                .filter(|asked| asked.starts_with("get_config:"))
                .count(),
            4,
            "{code}: the chat is re-read after the attempt"
        );
        assert!(
            matches!(write.read.profiles, crate::chat_runtime::StoreRead::Read(_)),
            "{code}: the failure still re-reads the truth the tab shows"
        );
    }
}

#[test]
fn a_child_that_does_not_advertise_set_config_is_never_written() {
    let writes_seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let _seen = Arc::clone(&writes_seen);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "methods": ["capabilities", "get_config"],
        })),
        "get_config" => Reply::Data(match params["store"].as_str() {
            Some("profiles") => store_answer("profiles", &document()),
            Some("profile_fallbacks") => store_answer("profile_fallbacks", &fallbacks_document()),
            Some("pins") => store_answer("pins", &Value::Null),
            other => panic!("a store is always named: {other:?}"),
        }),
        other => panic!("the save never asks {other}"),
    });
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_agent(&chat, "team", "worker", Some("p/new"), None);

    assert_eq!(
        write.result,
        AgentWriteResult::failed(SetConfigOutcome::Unsupported),
        "an older child is not guessed at (support is never inferred)"
    );
    assert!(
        writes_seen.lock().unwrap().is_empty(),
        "nothing was written to a child that never advertised the method"
    );
}

#[test]
fn a_chat_with_no_child_writes_nothing_and_answers_the_not_connected_reason() {
    let (runtime, spawner, _events) = answering(Arc::new(|method: &str, _params: &Value| {
        panic!("a chat with no child is never asked {method}")
    }));
    let chat = gentle_app::ChatId::fresh();

    let write: ChatAgentWrite =
        runtime.save_chat_profile_agent(&chat, "team", "worker", Some("p/new"), None);

    assert_eq!(
        write.result,
        AgentWriteResult::failed(SetConfigOutcome::NoAnswer(
            gentle_core::rpc::NoAnswer::NotConnected
        ))
    );
    assert!(spawner.started().is_empty(), "no child was started for it");
    assert_eq!(
        write.read,
        crate::chat_runtime::ChatConfigRead::unasked(),
        "the re-read of a chat with no child is nothing read, not an error"
    );
}
