//! Creating ONE profile from the Profile tab, over the chat's own child
//! (profile-management T1, S1, S4).
//!
//! The write is a `set_config` of the WHOLE `profiles` document, so what these
//! tests pin is the document that travels: the store's `value` as the child sent
//! it - an unknown document member and every other profile included - with only
//! `profiles.<name>` added, as an EMPTY routing object, and the precondition taken
//! from THAT store's `writeTargets[global].writeRevision`. Then the same three
//! reads a plain read makes, so the tab draws the truth the store now holds.
//!
//! Two things these tests are the authority on: a name the owner would refuse is
//! refused BEFORE a request exists (S4), and a create STORES the definition
//! without applying it (S1, S8): no `apply_profile` is ever asked.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the
//! wire itself - ids, order and bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::config_store::{NewProfileInvalid, SetConfigOutcome};
use gentle_core::rpc::SCHEMA;
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{ChatNewProfileWrite, ChatRuntime, NewProfileWriteResult, StoreRead};

/// The profiles document the scripted child stores: an unknown member of the
/// document's own, `workflow`, `active`, and two profiles this create never
/// touches.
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
            "busy": {
                "orchestrator": {"model": "p/busy", "futureRow": {"weight": 2}}
            }
        },
        "workflow": {"team": {"orchestratorMode": "full-delegation"}}
    })
}

/// The fallbacks and pins stores, only ever re-read here: they must be documents
/// the reader accepts, and this create never writes them.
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
        other => panic!("the create never asks {other:?}"),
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

/// The child a create talks to: the script it answers with, the profiles document
/// it stores, and every `set_config` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>);

/// A child whose profiles store IS `stored`: `get_config` answers it as it stands,
/// `set_config` records the params and stores `data` (or refuses with `refusal`).
/// The other two stores answer their documented shape, and any other method -
/// `apply_profile` included - is a test failure: a create STORES and never applies
/// (S1, S8).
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
            other => panic!("the create never asks {other:?}"),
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
        other => panic!("a profile create stores and never applies: it never asks {other}"),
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

/// The stores one create asked, in order, as `method:store` pairs.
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
fn the_new_profile_is_born_with_the_agent_keys_of_the_profile_in_use() {
    let (script, stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", Some("team"));

    assert_eq!(write.result, NewProfileWriteResult::Saved, "{write:?}");
    let sent = writes(&writes_seen);
    assert_eq!(
        sent[0]["data"]["profiles"]["fresh"],
        json!({"orchestrator": {}, "worker": {}}),
        "L5(a): the new profile carries the source profile's agent keys, each row the empty \
         object the owner keeps verbatim (L6)"
    );
    assert_eq!(
        sent[0]["data"]["profiles"]["team"],
        document()["profiles"]["team"],
        "and nothing of the profile it copies those keys from changes"
    );
    assert_eq!(
        stored.lock().unwrap()["profiles"]["team"],
        document()["profiles"]["team"],
        "the store keeps the source profile exactly as it was"
    );
}

#[test]
fn no_model_no_thinking_and_no_tier_travels_from_the_source() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_new(&chat, "fresh", Some("team"));

    let fresh = writes(&writes_seen)[0]["data"]["profiles"]["fresh"].clone();
    let rows = fresh.as_object().expect("an object of rows");
    assert_eq!(
        rows.len(),
        2,
        "one row per agent key of the source: {fresh}"
    );
    for (agent, row) in rows {
        assert_eq!(
            row,
            &json!({}),
            "{agent}: the row is empty, so the tab's own editor sets its model and thinking (T4)"
        );
    }
}

#[test]
fn the_agent_keys_come_from_the_store_and_never_from_a_page() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    // `busy` records ONE agent key, so the keys are the source profile's own and
    // not a fixed set. A name the document does not record yields the empty
    // profile the create wrote before: nothing is invented and nothing is refused.
    runtime.save_chat_profile_new(&chat, "from-busy", Some("busy"));
    runtime.save_chat_profile_new(&chat, "from-gone", Some("gone"));

    let sent = writes(&writes_seen);
    assert_eq!(
        sent[0]["data"]["profiles"]["from-busy"],
        json!({"orchestrator": {}}),
        "the keys are read from the document's own entry for the profile the intent names"
    );
    assert_eq!(
        sent[1]["data"]["profiles"]["from-gone"],
        json!({}),
        "a source the store does not define gives an empty profile, as before"
    );
}

#[test]
fn a_chat_that_uses_no_profile_creates_an_empty_profile() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", None);

    assert_eq!(write.result, NewProfileWriteResult::Saved, "{write:?}");
    assert_eq!(
        writes(&writes_seen)[0]["data"]["profiles"]["fresh"],
        json!({}),
        "no profile in use means no agent key to copy"
    );
}

#[test]
fn the_new_key_is_the_only_member_that_changes_and_the_token_is_the_write_one() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", None);

    assert_eq!(
        write.result,
        NewProfileWriteResult::Saved,
        "the documented ok answer is a save: {write:?}"
    );
    let sent = writes(&writes_seen);
    assert_eq!(sent.len(), 1, "one write, and only one");
    assert_eq!(
        sent[0]["store"],
        json!("profiles"),
        "the definitions live in the profiles store"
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
    expected["profiles"]["fresh"] = json!({});
    assert_eq!(
        sent[0]["data"], expected,
        "a chat that uses no profile creates an empty routing object, and every other member is \
         the child's own (S1)"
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

    runtime.save_chat_profile_new(&chat, "fresh", None);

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
fn the_reread_shows_the_profile_the_store_now_holds() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", None);

    let StoreRead::Read(profiles) = &write.read.profiles else {
        panic!("the re-read answers the profiles store: {write:?}");
    };
    assert!(
        profiles.profiles["fresh"].is_empty(),
        "with no profile in use there is no agent key to copy, so the create invents none (S2)"
    );
    let StoreRead::Read(fallbacks) = &write.read.fallbacks else {
        panic!("the re-read answers the fallbacks store: {write:?}");
    };
    assert!(
        !fallbacks.profiles.contains_key("fresh"),
        "and no chain: a create writes the profiles store alone"
    );
    assert_eq!(
        profiles.profiles["team"]["orchestrator"].model.as_deref(),
        Some("openai/gpt-big"),
        "the profile that was there came back with the document"
    );
    assert_eq!(
        profiles.active.as_deref(),
        Some("team"),
        "a create never moves the active profile (S1: it stores, and applies nothing)"
    );
}

#[test]
fn the_store_keeps_the_member_this_app_does_not_model() {
    let (script, stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", None);

    assert_eq!(write.result, NewProfileWriteResult::Saved, "{write:?}");
    assert_eq!(
        stored.lock().unwrap()["future"],
        json!({"seed": true}),
        "the document's own unknown member survives the write"
    );
    assert_eq!(
        stored.lock().unwrap()["profiles"]["busy"]["orchestrator"]["futureRow"],
        json!({"weight": 2}),
        "and so does a member of another profile's row"
    );
}

#[test]
fn a_name_the_store_already_holds_writes_nothing_at_all() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "team", None);

    assert_eq!(
        write.result,
        NewProfileWriteResult::Invalid(NewProfileInvalid::Taken {
            name: "team".to_owned()
        }),
        "a create never replaces a profile that exists"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no set_config leaves for a name the document already records"
    );
    assert!(
        matches!(write.read.profiles, StoreRead::Read(_)),
        "the tab still re-reads the truth it draws: {write:?}"
    );
}

#[test]
fn a_name_the_owners_rules_refuse_is_never_sent() {
    let cases: Vec<(&str, NewProfileInvalid)> = vec![
        ("", NewProfileInvalid::Blank),
        (".hidden", NewProfileInvalid::FirstChar { first: '.' }),
        ("team two", NewProfileInvalid::UnsafeChar { character: ' ' }),
        ("equipo-ñ", NewProfileInvalid::UnsafeChar { character: 'ñ' }),
        (
            "__proto__",
            NewProfileInvalid::Reserved {
                name: "__proto__".to_owned(),
            },
        ),
        (
            "constructor",
            NewProfileInvalid::Reserved {
                name: "constructor".to_owned(),
            },
        ),
    ];

    for (name, expected) in cases {
        let (script, stored, writes_seen) = scripted(document(), None);
        let (runtime, spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_new(&chat, name, None);

        assert_eq!(
            write.result,
            NewProfileWriteResult::Invalid(expected.clone()),
            "{name:?}: {expected}"
        );
        assert!(
            writes(&writes_seen).is_empty(),
            "{name:?}: a name the owner would refuse is never sent, so an `invalid_data` is never our fault"
        );
        assert!(
            !asked_stores(&spawner)
                .iter()
                .any(|asked| asked == "set_config"),
            "{name:?}: no write left the app"
        );
        assert_eq!(
            *stored.lock().unwrap(),
            document(),
            "{name:?}: the store is untouched"
        );
    }
}

#[test]
fn every_refusal_writes_nothing_more_and_re_reads() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, stored, writes_seen) = scripted(document(), Some(code));
        let (runtime, spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_new(&chat, "fresh", None);

        let NewProfileWriteResult::Failed(failure) = &write.result else {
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
            matches!(write.read.profiles, StoreRead::Read(_)),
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
        other => panic!("the create never asks {other}"),
    });
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new(&chat, "fresh", None);

    assert_eq!(
        write.result,
        NewProfileWriteResult::failed(SetConfigOutcome::Unsupported),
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

    let write: ChatNewProfileWrite = runtime.save_chat_profile_new(&chat, "fresh", None);

    assert_eq!(
        write.result,
        NewProfileWriteResult::failed(SetConfigOutcome::NoAnswer(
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
