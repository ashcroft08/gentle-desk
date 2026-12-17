//! Saving ONE profile's controlled-engineering switch over the chat's own child
//! (profile-controlled T1, S1): the sibling `workflow.<profile>.controlledEngineering`
//! of `profiles.json`. The write is the WHOLE profiles document as the child sent
//! it, preserving the sibling `orchestratorMode`, preconditioned on the read's
//! `writeTargets[global].writeRevision`, and followed by the same three reads a
//! plain read makes.
//!
//! Nothing here starts a child: the scripted fake answers the channel, so the
//! wire itself - ids, order and bodies - is what is asserted.

use std::sync::{Arc, Mutex};

use gentle_app::ChatCommand;
use gentle_core::rpc::config_store::{OrchestratorMode, SetConfigOutcome};
use gentle_core::rpc::{NoAnswer, SCHEMA};
use serde_json::{json, Value};

use super::fake::{FakeSpawner, Reply, Script};
use super::profile::{answering, stored_chat, wire, Asked};
use crate::chat_runtime::{ChatRuntime, ModeWriteResult, Outcome};

/// The profile document the scripted child stores: one unknown member of its
/// own, an unknown member of a routing row, two profiles, and a `workflow` entry
/// for the one that is not being switched.
fn document() -> Value {
    json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "team",
        "future": {"seed": true},
        "profiles": {
            "team": {
                "orchestrator": {"model": "p/m", "future": "kept"},
                "worker": {"model": "p/w", "tier": "cheap"}
            },
            "busy": {"orchestrator": {"model": "p/b"}}
        },
        "workflow": {"busy": {"orchestratorMode": "full-delegation"}}
    })
}

/// The `get_config` answer of the profiles store, as the child holds it.
fn profiles_answer(document: &Value) -> Value {
    json!({
        "store": "profiles",
        "scope": "global",
        "readOnly": false,
        "status": "ok",
        "revision": "sha256:read",
        "value": document,
        "layers": [{ "source": "global", "status": "ok" }],
        "writeTargets": [{
            "target": "global",
            "status": "ok",
            "writeRevision": "sha256:write",
        }],
    })
}

/// The `set_config` answer: the store after the write, the target and the token
/// the next write needs.
fn written_answer(document: &Value) -> Value {
    let mut answer = profiles_answer(document);
    answer["revision"] = json!("sha256:after");
    answer["writeTargets"][0]["writeRevision"] = json!("sha256:next");
    answer["writeTarget"] = json!("global");
    answer["writeRevision"] = json!("sha256:next");
    answer["changed"] = json!(true);
    answer
}

/// The child a controlled-engineering save talks to: the script it answers with,
/// the document it stores, and every `set_config` params it was given.
type ScriptedChild = (Script, Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>);

/// A child whose profiles store IS `stored`: `get_config` answers it as it
/// stands, `set_config` records the params and stores `data` (or refuses with
/// `refusal`). The other two stores answer their documented shape.
fn scripted(stored: Value, refusal: Option<&'static str>) -> ScriptedChild {
    let document = Arc::new(Mutex::new(stored));
    let writes: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::clone(&document);
    let seen = Arc::clone(&writes);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "command": "gentle:desktop",
            "widget": "gentle-desktop-rpc",
            "methods": ["capabilities", "get_config", "set_config"],
            "events": ["config_changed"],
        })),
        "get_config" => match params["store"].as_str() {
            Some("profiles") => Reply::Data(profiles_answer(&held.lock().unwrap())),
            Some("profile_fallbacks") => Reply::Data(json!({
                "store": "profile_fallbacks",
                "scope": "global",
                "readOnly": false,
                "status": "ok",
                "revision": "sha256:fallbacks",
                "value": {"kind": "gentle-pi.profile_model_fallbacks", "version": 1, "profiles": {}},
                "layers": [{ "source": "global", "status": "ok" }],
                "writeTargets": [{
                    "target": "global",
                    "status": "ok",
                    "writeRevision": "sha256:fallbacks-write",
                }],
            })),
            Some("pins") => Reply::Data(json!({
                "store": "pins",
                "scope": "local+repo",
                "readOnly": false,
                "status": "ok",
                "revision": "sha256:pins",
                "value": {"resolved": false, "invalid": [], "stale": []},
                "layers": [],
                "writeTargets": [],
            })),
            other => panic!("the save never asks {other:?}"),
        },
        "set_config" => {
            seen.lock().unwrap().push(params.clone());
            if let Some(code) = refusal {
                return Reply::Refused { code };
            }
            let data = params["data"].clone();
            *held.lock().unwrap() = data.clone();
            Reply::Data(written_answer(&data))
        }
        other => panic!("the save never asks {other}"),
    });
    (script, document, writes)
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

/// The result of one `exit` of the controlled command.
fn result(outcome: &Outcome) -> &ModeWriteResult {
    match outcome {
        Outcome::ChatControlled { result, .. } => result,
        other => panic!("expected a controlled-engineering write, got {other:?}"),
    }
}

#[test]
fn enabling_sends_only_that_flag_preserving_the_sibling_mode_and_write_revision() {
    let mut stored = document();
    stored["workflow"]["team"] = json!({"orchestratorMode": "full-delegation"});
    let (script, _stored, writes) = scripted(stored.clone(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::Saved, "{outcome:?}");
    let sent = writes.lock().unwrap().clone();
    assert_eq!(sent.len(), 1, "one write, and only one");
    assert_eq!(sent[0]["store"], json!("profiles"));
    assert_eq!(
        sent[0]["expectedRevision"],
        json!("sha256:write"),
        "S3: the precondition is writeTargets[global].writeRevision, never revision"
    );
    let mut expected = stored;
    expected["workflow"]["team"] =
        json!({"orchestratorMode": "full-delegation", "controlledEngineering": true});
    assert_eq!(
        sent[0]["data"], expected,
        "every other member is the child's own, the sibling mode is preserved (S2)"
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
fn enabling_on_organic_persists_orchestrator_mode_and_controlled_engineering() {
    let (script, _stored, writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::Saved, "{outcome:?}");
    assert_eq!(
        writes.lock().unwrap()[0]["data"]["workflow"]["team"],
        json!({"orchestratorMode": "organic", "controlledEngineering": true}),
        "gentle-pi's persistedWorkflow always includes orchestratorMode"
    );
}

#[test]
fn enabling_on_the_real_file_shape_keeps_the_existing_organic_mode() {
    let stored = json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "Claude-CommandCode",
        "profiles": {
            "Claude-CommandCode": {
                "orchestrator": {"model": "p/orchestrator", "thinking": "medium"},
                "gentle-ai-worker": {"model": "p/worker", "thinking": "high"}
            }
        },
        "workflow": {
            "Claude-CommandCode": {"orchestratorMode": "organic"}
        }
    });
    let (script, _stored, writes) = scripted(stored.clone(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "Claude-CommandCode".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::Saved, "{outcome:?}");
    let sent = writes.lock().unwrap().clone();
    let mut expected = stored;
    expected["workflow"]["Claude-CommandCode"] =
        json!({"orchestratorMode": "organic", "controlledEngineering": true});
    assert_eq!(
        sent[0]["data"], expected,
        "the whole document stays gentle-pi's own shape"
    );
}

#[test]
fn disabling_preserves_full_delegation_and_removes_an_all_default_entry() {
    let mut stored = document();
    stored["workflow"] = json!({
        "team": {"orchestratorMode": "full-delegation", "controlledEngineering": true},
        "busy": {"controlledEngineering": true}
    });
    let (script, document_after, writes) = scripted(stored.clone(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: false,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::Saved, "{outcome:?}");
    let sent = writes.lock().unwrap().clone();
    assert_eq!(
        sent[0]["data"]["workflow"]["team"],
        json!({"orchestratorMode": "full-delegation"}),
        "the sibling mode stays when controlled engineering is switched off"
    );
    assert_eq!(
        sent[0]["data"]["workflow"]["busy"],
        json!({"controlledEngineering": true}),
        "another profile's entry is untouched"
    );
    assert!(document_after.lock().unwrap()["workflow"]
        .get("busy")
        .is_some());
}

#[test]
fn disabling_an_all_default_entry_removes_it_and_an_emptied_workflow() {
    let mut stored = document();
    stored["workflow"] = json!({"team": {"controlledEngineering": true}});
    let (script, document_after, writes) = scripted(stored, None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: false,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::Saved, "{outcome:?}");
    let sent = writes.lock().unwrap().clone();
    assert_eq!(sent[0]["data"].get("workflow"), None);
    assert_eq!(document_after.lock().unwrap().get("workflow"), None);
}

#[test]
fn the_write_is_followed_by_the_same_three_reads_a_plain_read_makes() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    let (_chat, key) = stored_chat();
    let asked = wire(&spawner, &key);
    let methods: Vec<&str> = asked.iter().map(|asked| asked.method.as_str()).collect();
    assert_eq!(
        methods,
        [
            "capabilities",
            "get_config",
            "set_config",
            "get_config",
            "get_config",
            "get_config"
        ],
        "one read to build the write, the write, then the read of all three stores"
    );
    let stores: Vec<&str> = asked
        .iter()
        .filter(|asked| asked.method == "get_config")
        .map(|asked| asked.params["store"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        stores,
        ["profiles", "profiles", "profile_fallbacks", "pins"],
        "the re-read is ReadChatProfile's own, in its own order"
    );
    let ids: Vec<&str> = asked.iter().map(|asked| asked.id.as_str()).collect();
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
fn the_reread_shows_the_controlled_engineering_the_store_now_holds() {
    let (script, _stored, _writes) = scripted(document(), None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    let Outcome::ChatControlled { read, .. } = outcome else {
        panic!("expected the controlled write");
    };
    let crate::chat_runtime::StoreRead::Read(profiles) = read.profiles else {
        panic!("the re-read answers the profiles store: {read:?}");
    };
    assert_eq!(
        profiles
            .workflow
            .get("team")
            .map(|workflow| workflow.controlled_engineering),
        Some(true),
        "the switch the tab draws is the one the child stored"
    );
    assert_eq!(
        profiles.workflow.get("team").map(|workflow| workflow.mode),
        Some(OrchestratorMode::Organic)
    );
    assert_eq!(
        profiles.workflow.get("busy").map(|workflow| workflow.mode),
        Some(OrchestratorMode::FullDelegation),
        "the other profile's entry came back with the document"
    );
}

#[test]
fn a_profile_the_document_does_not_define_writes_nothing_at_all() {
    let (script, _stored, writes) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "gone".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(result(&outcome), &ModeWriteResult::UnknownProfile);
    assert!(writes.lock().unwrap().is_empty());
    let (_chat, key) = stored_chat();
    assert_eq!(
        wire(&spawner, &key)
            .iter()
            .filter(|asked| asked.method == "set_config")
            .count(),
        0
    );
    let Outcome::ChatControlled { read, .. } = outcome else {
        panic!("expected the controlled write");
    };
    assert!(matches!(
        read.profiles,
        crate::chat_runtime::StoreRead::Read(_)
    ));
}

#[test]
fn a_setting_the_document_already_records_is_not_written_again() {
    let mut stored = document();
    stored["workflow"]["team"] = json!({"controlledEngineering": true});
    let (script, _stored, writes) = scripted(stored, None);
    let (runtime, _spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(
        result(&outcome),
        &ModeWriteResult::Unchanged,
        "the chosen switch is already the stored one"
    );
    assert!(writes.lock().unwrap().is_empty());
}

#[test]
fn every_refusal_writes_nothing_more_and_re_reads() {
    for code in ["revision_conflict", "invalid_data", "profile_apply_busy"] {
        let (script, document_after, writes) = scripted(document(), Some(code));
        let (runtime, spawner, chat, _events) = opened(script);

        let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
            chat: chat.clone(),
            profile: "team".to_owned(),
            controlled_engineering: true,
        });

        let ModeWriteResult::Failed(failure) = result(&outcome) else {
            panic!("{code}: expected a typed failure, got {outcome:?}");
        };
        match (code, failure.as_ref()) {
            ("revision_conflict", SetConfigOutcome::RevisionConflict(_))
            | ("invalid_data", SetConfigOutcome::InvalidData(_))
            | ("profile_apply_busy", SetConfigOutcome::ApplyBusy(_)) => {}
            (_, other) => panic!("{code} is not {other:?}"),
        }
        assert_eq!(writes.lock().unwrap().len(), 1);
        assert_eq!(*document_after.lock().unwrap(), document());
        let (_chat, key) = stored_chat();
        assert_eq!(
            wire(&spawner, &key)
                .iter()
                .filter(|asked| asked.method == "get_config")
                .count(),
            4,
            "{code}: the chat is re-read after the attempt"
        );
        let Outcome::ChatControlled { read, .. } = outcome else {
            panic!("expected the controlled write");
        };
        assert!(matches!(
            read.profiles,
            crate::chat_runtime::StoreRead::Read(_)
        ));
    }
}

#[test]
fn a_child_that_does_not_advertise_set_config_is_never_written() {
    let document_state = Arc::new(Mutex::new(document()));
    let writes: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::clone(&document_state);
    let _seen = Arc::clone(&writes);
    let script: Script = Arc::new(move |method: &str, params: &Value| match method {
        "capabilities" => Reply::Data(json!({
            "schema": SCHEMA,
            "methods": ["capabilities", "get_config"],
        })),
        "get_config" => Reply::Data(match params["store"].as_str() {
            Some("profiles") => profiles_answer(&held.lock().unwrap()),
            Some(store) => json!({
                "store": store,
                "scope": "global",
                "readOnly": false,
                "status": "ok",
                "revision": "sha256:other",
                "layers": [],
            }),
            None => panic!("a store is always named"),
        }),
        other => panic!("the save never asks {other}"),
    });
    let (runtime, spawner, chat, _events) = opened(script);

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(
        result(&outcome),
        &ModeWriteResult::failed(SetConfigOutcome::Unsupported)
    );
    assert!(writes.lock().unwrap().is_empty());
    let (_chat, key) = stored_chat();
    assert!(wire(&spawner, &key)
        .iter()
        .all(|asked| asked.method != "set_config"));
}

#[test]
fn a_chat_with_no_child_writes_nothing_and_answers_the_not_connected_reason() {
    let (runtime, spawner, _events) = answering(Arc::new(|method: &str, _params: &Value| {
        panic!("a chat with no child is never asked {method}")
    }));
    let chat = gentle_app::ChatId::fresh();

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert_eq!(
        result(&outcome),
        &ModeWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected))
    );
    assert!(spawner.started().is_empty());
    let Outcome::ChatControlled { read, .. } = outcome else {
        panic!("expected the controlled write");
    };
    assert_eq!(
        *read,
        crate::chat_runtime::ChatConfigRead::unasked(),
        "the re-read of a chat with no child is nothing read, not an error"
    );
}

#[test]
fn a_child_that_goes_away_mid_exchange_stops_reading_and_writes_nothing_further() {
    let (script, _stored, writes) = scripted(document(), None);
    let (runtime, spawner, chat, _events) = opened(script);
    runtime.execute(super::closing(&chat));

    let outcome = runtime.execute(ChatCommand::SetChatProfileControlledEngineering {
        chat: chat.clone(),
        profile: "team".to_owned(),
        controlled_engineering: true,
    });

    assert!(matches!(result(&outcome), ModeWriteResult::Failed(_)));
    assert!(writes.lock().unwrap().is_empty());
    let (_chat, key) = stored_chat();
    assert!(wire(&spawner, &key)
        .iter()
        .all(|asked: &Asked| asked.method != "set_config"));
    let Outcome::ChatControlled { read, .. } = outcome else {
        panic!("expected the controlled write");
    };
    assert!(matches!(
        read.profiles,
        crate::chat_runtime::StoreRead::Skipped
    ));
}
