//! Choosing the DEFAULT profile from the Profile tab, over the chat's own child
//! (profile-management T4, S6).
//!
//! The default is `active`, a member of the `profiles` document. So the write is a
//! `set_config` of the WHOLE document as the child sent it, with only that member
//! changed, preconditioned on THAT store's `writeTargets[global].writeRevision`,
//! followed by the same three reads a plain read makes. It APPLIES nothing: no
//! `apply_profile` is ever asked, and no running chat's routing moves.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the wire
//! itself - the ids, the order and the bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_core::rpc::config_store::{SetConfigOutcome, StoreId};
use gentle_core::rpc::SCHEMA;
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire};
use crate::chat_runtime::{ChatRuntime, ManageStep, ManageWriteResult, StoreRead};

/// The profiles document the scripted child stores: an unknown member of the
/// document's own, `workflow`, `active`, and two profiles the choice never edits.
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
            "other": {"orchestrator": {"model": "p/busy", "futureRow": {"weight": 2}}}
        },
        "workflow": {"team": {"orchestratorMode": "full-delegation"}}
    })
}

/// The fallbacks and pins stores, only ever re-read here.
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
        other => panic!("choosing the default never asks {other:?}"),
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

/// The child a choice talks to: the script it answers with, the profiles document
/// it stores, and every `set_config` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>);

/// A child whose profiles store IS `stored`: `get_config` answers it as it stands,
/// `set_config` records the params and stores `data` (or refuses with `refusal`).
/// Any other method - `apply_profile` included - is a test failure: choosing the
/// default STORES a definition and applies nothing (S6).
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
            other => panic!("choosing the default never asks {other:?}"),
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
        other => panic!("choosing the default stores and never applies: it never asks {other}"),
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

/// The stores one choice asked, in order, as `method:store` pairs.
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
fn the_choice_writes_the_profiles_document_with_only_active_changed() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_default(&chat, "other");

    assert_eq!(write.result, ManageWriteResult::Saved, "{write:?}");
    let sent = writes(&writes_seen);
    assert_eq!(sent.len(), 1, "one write, and only one");
    assert_eq!(sent[0]["store"], json!("profiles"));
    let mut expected = document();
    expected["active"] = json!("other");
    assert_eq!(
        sent[0]["data"], expected,
        "S6: the whole document with only `active` changed, every other member the child's own"
    );
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-write"),
        "the token is the profiles store's own writeTargets[global].writeRevision"
    );
    assert_ne!(
        sent[0]["expectedRevision"],
        json!("sha256:profiles-read"),
        "the store's own revision is never the token"
    );
}

#[test]
fn the_choice_never_applies_a_profile() {
    let (script, _stored, _writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_default(&chat, "other");

    // The scripted child panics on `apply_profile`, so reaching this line proves
    // the method was never asked; the wire says the same in the clear.
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "apply_profile"),
        "S6: choosing the default is a definition write, never an apply"
    );
}

#[test]
fn the_write_is_followed_by_the_same_three_reads_a_plain_read_makes() {
    let (script, _stored, _writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_default(&chat, "other");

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
        "the chat's ONE client numbers the read, the write and the re-read"
    );
}

#[test]
fn the_reread_shows_the_default_the_store_now_holds() {
    let (script, _stored, _writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_default(&chat, "other");

    let StoreRead::Read(profiles) = &write.read.profiles else {
        panic!("the re-read answers the profiles store: {write:?}");
    };
    assert_eq!(
        profiles.active.as_deref(),
        Some("other"),
        "the re-read is the truth the tab draws"
    );
    assert!(
        profiles.profiles.contains_key("team"),
        "and no profile was removed or renamed by choosing a default"
    );
}

#[test]
fn the_profile_that_already_is_the_default_writes_nothing_and_re_reads() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_default(&chat, "team");

    assert_eq!(
        write.result,
        ManageWriteResult::Unchanged,
        "the store already records this default: nothing to write"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no set_config leaves for a default the store already holds"
    );
    assert!(
        matches!(write.read.profiles, StoreRead::Read(_)),
        "the tab still draws the truth it re-read"
    );
}

#[test]
fn a_name_the_store_does_not_define_writes_nothing_at_all() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_default(&chat, "ghost");

    assert_eq!(
        write.result,
        ManageWriteResult::UnknownProfile,
        "a default never names a profile the document does not define"
    );
    assert!(writes(&writes_seen).is_empty(), "nothing was written");
    assert!(
        !asked_stores(&spawner)
            .iter()
            .any(|asked| asked == "set_config"),
        "no write leaves for a name the document does not record"
    );
}

#[test]
fn every_refusal_writes_nothing_more_and_re_reads() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, stored, writes_seen) = scripted(document(), Some(code));
        let (runtime, _spawner, chat, _events) = opened(script);

        let write = runtime.save_chat_profile_default(&chat, "other");

        let ManageWriteResult::Stopped(step, failure) = &write.result else {
            panic!("{code}: expected a stopped write, got {write:?}");
        };
        assert_eq!(*step, ManageStep::Profiles, "{code}: the profiles document");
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
        "get_config" => Reply::Data(store_answer(
            params["store"].as_str().unwrap_or_default(),
            &document(),
        )),
        other => panic!("choosing the default never asks {other}"),
    });
    let (runtime, _spawner, chat, _events) = opened(script);

    let write = runtime.save_chat_profile_default(&chat, "other");

    assert_eq!(
        write.result,
        ManageWriteResult::failed(SetConfigOutcome::Unsupported),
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

    let write = runtime.save_chat_profile_default(&chat, "other");

    assert_eq!(
        write.result,
        ManageWriteResult::failed(SetConfigOutcome::NoAnswer(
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

#[test]
fn the_store_is_asked_once_by_its_own_name() {
    let (script, _stored, writes_seen) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    runtime.save_chat_profile_default(&chat, "other");

    assert_eq!(
        writes(&writes_seen)[0]["store"],
        json!(StoreId::Profiles.as_str()),
        "the default lives in the profiles store and in no other"
    );
}
