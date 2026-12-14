//! The child's `voice` state folded into a chat (voice-dictation T1, S2).
//!
//! Two shapes reach one chat over the same `gentle-desktop-rpc` widget the
//! status panel uses: the answer to the desk's own `voice_status` read, and the
//! child's `voice_update` events. The event carries the one-shot transcript and
//! the live partial, and both cross exactly once, in the event that carries them
//! - so the state replaces them from each event instead of accumulating, and the
//! event's own `seq` travels beside them so a page can tell two updates apart.

use gentle_core::chat::{reduce_chat, ChatState};
use gentle_core::i18n::Language;
use gentle_core::rpc::voice::{VoiceDownload, VoiceErrorCode, VoiceTranscript, VoiceUpdate};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent};
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/desktop-rpc-voice.json");

fn frame(name: &str) -> Value {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    fixture
        .get(name)
        .unwrap_or_else(|| panic!("the fixture has no {name}"))
        .clone()
}

/// The `extension_ui_request` pi pushes for one desktop widget payload.
fn widget(payload: &Value) -> RpcEvent {
    let request = json!({
        "type": "extension_ui_request",
        "id": "ui-1",
        "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()],
    });
    match decode_line(&request.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    }
}

fn fold(state: ChatState, payload: &Value) -> ChatState {
    reduce_chat(Language::En, state, &widget(payload))
}

#[test]
fn the_answer_to_the_desks_own_status_read_lands_in_the_voice_state() {
    let state = fold(ChatState::default(), &frame("voice_status_installing"));

    let voice = state
        .voice
        .clone()
        .expect("the status the answer carried");
    assert!(!voice.status.installed);
    assert!(voice.status.installing);
    assert_eq!(
        voice.status.download,
        Some(VoiceDownload {
            done_bytes: 402_653_184,
            total_bytes: 689_800_000,
        })
    );
    assert!(!voice.status.recording);
    assert!(!voice.status.transcribing);
    assert_eq!(voice.status.error, None);
    // A read carries no transcript and no partial, and it is not an event: there
    // is no sequence to speak of.
    assert_eq!(voice.transcript, None);
    assert_eq!(voice.partial, None);
    assert_eq!(voice.seq, None);
    // The frame is still control traffic: the conversation keeps nothing.
    assert!(state.items.is_empty());
    assert!(state.messages().is_empty());
}

#[test]
fn the_childrens_update_carries_the_state_the_partial_and_the_transcript_once() {
    let state = fold(ChatState::default(), &frame("voice_update_recording"));

    let recording = state.voice.clone().expect("the update's state");
    assert!(recording.status.recording);
    assert!(!recording.status.transcribing);
    assert_eq!(
        recording.partial.as_deref(),
        Some("hola"),
        "live text travels one-shot in the very event that carried it"
    );
    assert_eq!(recording.transcript, None);
    assert_eq!(
        recording.seq,
        Some(41),
        "the child's own sequence travels beside the state"
    );

    let state = fold(state, &frame("voice_update_transcript"));
    let finished = state.voice.clone().expect("the state after the stop");
    assert!(!finished.status.recording);
    assert_eq!(
        finished.transcript,
        Some(VoiceTranscript {
            text: "dictado largo".to_owned(),
            truncated: true,
        }),
        "the transcript arrives in an event, never in the voice_stop answer"
    );
    assert_eq!(
        finished.partial, None,
        "an event that carried no partial revokes the one already drawn"
    );
    assert_eq!(finished.seq, Some(42));
}

#[test]
fn the_childrens_error_is_a_fixed_code_not_a_message() {
    let state = fold(ChatState::default(), &frame("voice_update_error"));

    let voice = state.voice.expect("the update's state");
    assert_eq!(voice.status.error, Some(VoiceErrorCode::NoSpeech));
}

#[test]
fn a_read_does_not_revoke_the_transcript_the_child_already_delivered() {
    let state = fold(ChatState::default(), &frame("voice_update_transcript"));
    let after_event = state.voice.clone().expect("the event's state");

    let state = fold(state, &frame("voice_status_answer"));
    let after_read = state.voice.expect("the read's state");

    // The status read answers the status fields (S2) and carries neither the
    // transcript nor the partial, so the one-shot the child already delivered is
    // not revoked by a later read - only a later event replaces it.
    assert!(after_read.status.installed);
    assert_eq!(after_read.transcript, after_event.transcript);
    assert_eq!(after_read.seq, after_event.seq);
}

#[test]
fn an_answer_to_a_request_the_desk_did_not_make_is_no_voice_read() {
    // The channel's own client numbers its requests `desktop-<n>`; one of those
    // answering is another caller's business.
    let answer = json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
        "requestId": "desktop-7", "ok": true,
        "data": {
            "installed": true, "installing": false, "download": null,
            "recording": false, "transcribing": false, "error": null
        }
    });

    assert_eq!(
        fold(ChatState::default(), &answer),
        ChatState::default(),
        "the voice state is unchanged"
    );
}

#[test]
fn an_event_or_a_payload_this_contract_does_not_read_changes_nothing() {
    for name in ["an_event_this_build_does_not_know", "voice_update_foreign_shape"] {
        let started = fold(ChatState::default(), &frame("voice_update_recording"));

        assert_eq!(
            fold(started.clone(), &frame(name)),
            started,
            "{name} leaves the voice state exactly as it was"
        );
    }
}

/// The `voice_update` payload the desk reads is exactly the child's own
/// [`VoiceUpdate`], status fields included: this is the shape the fold's parser
/// answers, quoted from the fixture so the two can never drift.
#[test]
fn the_update_payload_is_the_childrens_whole_update() {
    let data = frame("voice_update_transcript")["data"].clone();
    let update = VoiceUpdate::of(&data).expect("the child's own update");

    assert!(update.status.installed);
    assert_eq!(
        update.transcript,
        Some(VoiceTranscript {
            text: "dictado largo".to_owned(),
            truncated: true,
        })
    );
    assert_eq!(update.partial, None);
}
