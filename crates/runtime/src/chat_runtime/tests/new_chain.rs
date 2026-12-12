//! Adding ONE fallback chain to a profile from the Profile tab
//! (profile-management T2, S3, S4).
//!
//! The write is a `set_config` of the WHOLE `profile_fallbacks` document, so what
//! these tests pin is the document that travels: the store's `value` as the child
//! sent it - an unknown member of the document's own and every other chain
//! included - with only `profiles.<profile>.<key>` ADDED, and the precondition
//! taken from THAT store's `writeTargets[global].writeRevision`. Then the same
//! three reads a plain read makes, so the tab draws the truth the store now holds.
//!
//! Two things these tests are the authority on: a key or a set of steps the owner
//! would refuse is refused BEFORE a request exists (S4), and the chain is STORED
//! without applying anything (S8): no `apply_profile` is ever asked.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the wire
//! itself - ids, order and bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::config_store::{
    ChainInvalid, FallbackStep, NewChainInvalid, SetConfigOutcome,
};
use gentle_core::rpc::SCHEMA;
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{ChatNewChainWrite, ChatRuntime, NewChainWriteResult, StoreRead};

/// The fallbacks document the scripted child stores: an unknown member of the
/// document's own, two profiles with chains, and a profile (`fresh`) the
/// document does not hold at all.
fn document() -> Value {
    json!({
        "kind": "gentle-pi.profile_model_fallbacks",
        "version": 1,
        "future": {"seed": true},
        "profiles": {
            "team": {
                "*": [{"model": "openai/gpt-shared"}],
                "worker": [{"model": "openai/gpt-fallback", "thinking": "low"}]
            },
            "busy": {
                "*": [{"model": "openai/gpt-busy", "futureStep": {"weight": 2}}]
            }
        }
    })
}

/// The profiles store, which is what says which agents a profile RECORDS: a chain
/// follows an agent that exists (the terminal refuses a chain for a profile that
/// does not, `extensions/gentle-ai.ts:4521`).
fn profiles_document() -> Value {
    json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "team",
        "profiles": {
            "team": {
                "orchestrator": {"model": "p/o"},
                "worker": {"model": "p/w"},
                "review-refuter": {"model": "p/r"}
            },
            "fresh": {"orchestrator": {"model": "p/f"}},
            "busy": {"orchestrator": {"model": "p/b"}}
        }
    })
}

/// The `get_config` answer of one store, as the child holds it.
fn store_answer(store: &str, value: &Value, revision: &str, write: &str) -> Value {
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
            "revision": revision,
            "value": value,
            "layers": [{ "source": "global", "status": "ok" }],
            "writeTargets": [{
                "target": "global",
                "status": "ok",
                "writeRevision": write,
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
        other => panic!("the new chain never asks {other:?}"),
    }
}

/// The `set_config` answer: the store after the write, the target and the token
/// the next write needs, as the channel documents it.
fn written_answer(value: &Value) -> Value {
    let mut answer = store_answer(
        "profile_fallbacks",
        value,
        "sha256:fallbacks-after",
        "sha256:fallbacks-next",
    );
    answer["writeTarget"] = json!("global");
    answer["writeRevision"] = json!("sha256:fallbacks-next");
    answer["changed"] = json!(true);
    answer
}

/// The child a new chain talks to: the script it answers with, the fallbacks
/// document it stores, and every `set_config` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>);

/// A child whose fallbacks store IS `stored`: `get_config` answers it as it
/// stands, `set_config` records the params and stores `data` (or refuses with
/// `refusal`). The other two stores answer their documented shape, and any other
/// method - `apply_profile` included - is a test failure: this write STORES and
/// never applies (S8).
fn scripted(stored: Value, refusal: Option<&'static str>) -> ScriptedChild {
    let fallbacks = Arc::new(Mutex::new(stored));
    let profiles = Arc::new(Mutex::new(profiles_document()));
    let writes: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::clone(&fallbacks);
    let definitions = Arc::clone(&profiles);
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
            Some("profiles") => store_answer(
                "profiles",
                &definitions.lock().unwrap(),
                "sha256:profiles-read",
                "sha256:profiles-write",
            ),
            Some("profile_fallbacks") => store_answer(
                "profile_fallbacks",
                &held.lock().unwrap(),
                "sha256:fallbacks-read",
                "sha256:fallbacks-write",
            ),
            Some("pins") => store_answer("pins", &Value::Null, "sha256:pins", "sha256:none"),
            other => panic!("the new chain never asks {other:?}"),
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
        other => panic!("a new chain stores and never applies: it never asks {other}"),
    });
    (script, fallbacks, writes)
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

/// One chain as the owner writes it.
fn steps(pairs: &[(&str, Option<&str>)]) -> Vec<FallbackStep> {
    pairs
        .iter()
        .map(|(model, thinking)| FallbackStep {
            model: (*model).to_owned(),
            thinking: thinking.map(str::to_owned),
        })
        .collect()
}

#[test]
fn the_new_chain_is_the_only_member_that_changes_and_the_token_is_the_write_one() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new_chain(
        &chat,
        "team",
        "review-refuter",
        &steps(&[("openai/gpt-next", Some("high")), ("openai/gpt-last", None)]),
    );

    assert_eq!(
        write.result,
        NewChainWriteResult::Saved,
        "the documented ok answer is a save: {write:?}"
    );
    let sent = writes(&writes_seen);
    assert_eq!(sent.len(), 1, "one write, and only one");
    assert_eq!(
        sent[0]["store"],
        json!("profile_fallbacks"),
        "the chains live in the fallbacks store"
    );
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:fallbacks-write"),
        "S3: the precondition is this store's writeTargets[global].writeRevision"
    );
    assert_ne!(
        sent[0]["expectedRevision"],
        json!("sha256:fallbacks-read"),
        "the store's own revision is never the token"
    );
    assert_ne!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-write"),
        "and another store's token is not this store's"
    );
    let mut expected = document();
    expected["profiles"]["team"]["review-refuter"] = json!([
        {"model": "openai/gpt-next", "thinking": "high"},
        {"model": "openai/gpt-last"}
    ]);
    assert_eq!(
        sent[0]["data"], expected,
        "the new chain is the only member that changed (S3)"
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
fn a_profile_the_fallbacks_document_does_not_hold_gains_its_entry() {
    let (script, stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new_chain(&chat, "fresh", "*", &steps(&[("p/m", None)]));

    assert_eq!(write.result, NewChainWriteResult::Saved, "{write:?}");
    assert_eq!(
        stored.lock().unwrap()["profiles"]["fresh"],
        json!({"*": [{"model": "p/m"}]}),
        "the profile's own entry is created, holding this one chain"
    );
    assert_eq!(
        stored.lock().unwrap()["profiles"]["team"],
        document()["profiles"]["team"],
        "and no other profile moved"
    );
}

#[test]
fn the_write_is_followed_by_the_same_three_reads_a_plain_read_makes() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_new_chain(&chat, "team", "review-refuter", &steps(&[("p/m", None)]));

    assert_eq!(
        asked_stores(&spawner),
        [
            "capabilities",
            "get_config:profiles",
            "get_config:profile_fallbacks",
            "set_config",
            "get_config:profiles",
            "get_config:profile_fallbacks",
            "get_config:pins"
        ],
        "the definitions (for the agents), the chains (for the key and the token), the \
         write, then the read of all three stores"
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
            "desktop-6",
            "desktop-7"
        ],
        "S8: the chat's ONE client numbers every request of the write and its re-read"
    );
}

#[test]
fn the_reread_shows_the_chain_the_store_now_holds() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new_chain(
        &chat,
        "team",
        "review-refuter",
        &steps(&[("p/m", None)]),
    );

    let StoreRead::Read(fallbacks) = &write.read.fallbacks else {
        panic!("the re-read answers the fallbacks store: {write:?}");
    };
    assert_eq!(
        fallbacks.profiles["team"]["review-refuter"],
        steps(&[("p/m", None)]),
        "the chain the store now holds is what the tab draws"
    );
    assert_eq!(
        fallbacks.profiles["team"]["worker"],
        steps(&[("openai/gpt-fallback", Some("low"))]),
        "and the chains that were there came back with the document"
    );
    let StoreRead::Read(profiles) = &write.read.profiles else {
        panic!("the re-read answers the profiles store: {write:?}");
    };
    assert_eq!(
        profiles.active.as_deref(),
        Some("team"),
        "a chain write never moves the active profile (S8: it stores, and applies nothing)"
    );
}

#[test]
fn a_profile_the_store_does_not_define_writes_nothing() {
    let (script, stored, writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new_chain(&chat, "gone", "*", &steps(&[("p/m", None)]));

    assert_eq!(
        write.result,
        NewChainWriteResult::UnknownProfile,
        "the terminal refuses a chain for a profile that does not exist, and so does this"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no set_config leaves for a profile the store does not define"
    );
    assert_eq!(
        *stored.lock().unwrap(),
        document(),
        "the store is untouched"
    );
}

#[test]
fn a_key_that_already_has_a_chain_writes_nothing() {
    for key in ["*", "worker"] {
        let (script, stored, writes_seen) = scripted(document(), None);
        let (runtime, spawner, chat, _events) = opened(script);

        let write =
            runtime.save_chat_profile_new_chain(&chat, "team", key, &steps(&[("p/m", None)]));

        assert_eq!(
            write.result,
            NewChainWriteResult::Invalid(NewChainInvalid::Taken {
                key: key.to_owned()
            }),
            "{key} already has a chain: the editor edits it, a create never replaces it"
        );
        assert!(
            writes(&writes_seen).is_empty(),
            "{key}: nothing was written"
        );
        assert_eq!(*stored.lock().unwrap(), document(), "{key}: untouched");
        assert!(
            !asked_stores(&spawner)
                .iter()
                .any(|asked| asked == "set_config"),
            "{key}: no set_config leaves for a key that has a chain"
        );
    }
}

#[test]
fn an_agent_the_profile_does_not_record_is_never_sent() {
    let (script, stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write =
        runtime.save_chat_profile_new_chain(&chat, "team", "invented", &steps(&[("p/m", None)]));

    assert_eq!(
        write.result,
        NewChainWriteResult::Invalid(NewChainInvalid::UnknownAgent {
            agent: "invented".to_owned()
        }),
        "a chain follows an agent the profile defines"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
    assert_eq!(
        *stored.lock().unwrap(),
        document(),
        "the store is untouched"
    );
}

#[test]
fn steps_the_owners_rules_refuse_are_never_sent() {
    let cases: Vec<(Vec<FallbackStep>, ChainInvalid)> = vec![
        (Vec::new(), ChainInvalid::Empty),
        (
            steps(&[("p/a", None), ("p/a", Some("high"))]),
            ChainInvalid::RepeatedModel {
                model: "p/a".to_owned(),
            },
        ),
        (
            steps(&[("p/a", None), (" ", None)]),
            ChainInvalid::MissingModel { index: 1 },
        ),
    ];

    for (chain, expected) in cases {
        let (script, stored, writes_seen) = scripted(document(), None);
        let (runtime, _spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_new_chain(&chat, "team", "review-refuter", &chain);

        assert_eq!(
            write.result,
            NewChainWriteResult::Invalid(NewChainInvalid::Steps(expected.clone())),
            "{expected}: a chain the owner would refuse never leaves"
        );
        assert!(
            writes(&writes_seen).is_empty(),
            "{expected}: nothing was written"
        );
        assert_eq!(
            *stored.lock().unwrap(),
            document(),
            "{expected}: the store is untouched"
        );
    }
}

#[test]
fn every_refusal_writes_nothing_more_and_re_reads() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, stored, writes_seen) = scripted(document(), Some(code));
        let (runtime, spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_new_chain(
            &chat,
            "team",
            "review-refuter",
            &steps(&[("p/m", None)]),
        );

        let NewChainWriteResult::Failed(failure) = &write.result else {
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
            5,
            "{code}: the chat is re-read after the attempt"
        );
        assert!(
            matches!(write.read.fallbacks, StoreRead::Read(_)),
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
            Some("profiles") => store_answer(
                "profiles",
                &profiles_document(),
                "sha256:profiles-read",
                "sha256:profiles-write",
            ),
            Some("profile_fallbacks") => store_answer(
                "profile_fallbacks",
                &document(),
                "sha256:fallbacks-read",
                "sha256:fallbacks-write",
            ),
            Some("pins") => store_answer("pins", &Value::Null, "sha256:pins", "sha256:none"),
            other => panic!("a store is always named: {other:?}"),
        }),
        other => panic!("the new chain never asks {other}"),
    });
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_new_chain(
        &chat,
        "team",
        "review-refuter",
        &steps(&[("p/m", None)]),
    );

    assert_eq!(
        write.result,
        NewChainWriteResult::failed(SetConfigOutcome::Unsupported),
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

    let write: ChatNewChainWrite = runtime.save_chat_profile_new_chain(
        &chat,
        "team",
        "review-refuter",
        &steps(&[("p/m", None)]),
    );

    assert_eq!(
        write.result,
        NewChainWriteResult::failed(SetConfigOutcome::NoAnswer(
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
