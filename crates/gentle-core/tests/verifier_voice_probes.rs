//! Independent verifier probes for voice-dictation T1 (S2) - scratch-only.

use gentle_core::chat::{reduce_chat, ChatState};
use gentle_core::i18n::Language;
use gentle_core::rpc::voice::{VoiceErrorCode, VoiceMethod, VoiceState, VoiceStatus, VOICE_STATUS};
use gentle_core::rpc::{decode_line, Decoded, PanelMethod, RpcEvent};
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/desktop-rpc-voice.json");

fn frame(name: &str) -> Value {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    fixture.get(name).unwrap().clone()
}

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

// P1: all-or-nothing - a valid status with a MALFORMED transcript or partial changes nothing.
#[test]
fn p1_fold_is_all_or_nothing_on_a_malformed_transcript() {
    let started = fold(ChatState::default(), &frame("voice_update_recording"));
    let mut malformed = frame("voice_update_transcript");
    malformed["data"]["transcript"] = json!({ "text": "dictado largo" }); // no truncated
    assert_eq!(
        fold(started.clone(), &malformed),
        started,
        "missing truncated"
    );

    let mut not_object = frame("voice_update_transcript");
    not_object["data"]["transcript"] = json!("dictado largo");
    assert_eq!(
        fold(started.clone(), &not_object),
        started,
        "transcript is a string"
    );

    let mut bad_partial = frame("voice_update_recording");
    bad_partial["data"]["partial"] = json!(5);
    assert_eq!(
        fold(started.clone(), &bad_partial),
        started,
        "partial is a number"
    );
}

// P2: all-or-nothing - an update whose status misses a field changes nothing.
#[test]
fn p2_fold_is_all_or_nothing_on_a_status_missing_a_field() {
    let started = fold(ChatState::default(), &frame("voice_update_recording"));
    let mut missing = frame("voice_update_recording");
    missing["data"].as_object_mut().unwrap().remove("download");
    assert_eq!(
        fold(started.clone(), &missing),
        started,
        "no download member"
    );

    let mut bad_bytes = frame("voice_update_recording");
    bad_bytes["data"]["download"] = json!({ "done_bytes": "5", "total_bytes": 20 });
    assert_eq!(
        fold(started.clone(), &bad_bytes),
        started,
        "done_bytes is a string"
    );
}

// P3: the read does not clobber partial/seq either (the transcript's twin case).
#[test]
fn p3_a_read_keeps_the_partial_and_the_seq() {
    let state = fold(ChatState::default(), &frame("voice_update_recording"));
    let state = fold(state, &frame("voice_status_answer"));
    let voice = state.voice.expect("the read's state");
    assert_eq!(
        voice.partial.as_deref(),
        Some("hola"),
        "the live text survives a read"
    );
    assert_eq!(voice.seq, Some(41), "the event's sequence survives a read");
    assert!(
        voice.status.installed,
        "the status fields come from the read"
    );
}

// P4: a LATER valid event replaces the one-shot transcript.
#[test]
fn p4_a_later_event_without_a_transcript_revokes_it() {
    let state = fold(ChatState::default(), &frame("voice_update_transcript"));
    let state = fold(state, &frame("voice_update_error"));
    let voice = state.voice.expect("the later event's state");
    assert_eq!(
        voice.transcript, None,
        "an event without a transcript revokes it"
    );
    assert_eq!(voice.status.error, Some(VoiceErrorCode::NoSpeech));
    assert_eq!(voice.seq, Some(43));
}

// P5: id parsing - prefixes cannot collide with desktop-/panel- ids, in either direction.
#[test]
fn p5_request_id_parsing_edges_and_cross_prefix() {
    for foreign in [
        "desk-voicex-voice_status-1",
        "desk-voice--1",
        "DESK-VOICE-VOICE_STATUS-1",
        "xdesk-voice-voice_status-1",
        "desk-voice-voice_status-1-2",
        "desk-voice-",
        "desktop-voice-1",
    ] {
        assert_eq!(VoiceMethod::of_request_id(foreign), None, "{foreign:?}");
    }
    assert_eq!(
        PanelMethod::of_request_id("desk-voice-voice_status-1"),
        None,
        "a voice id is never a panel read"
    );
    for method in [
        VoiceMethod::Status,
        VoiceMethod::Install,
        VoiceMethod::Start,
        VoiceMethod::Stop,
        VoiceMethod::Cancel,
    ] {
        let id = method.request_id(42);
        assert_eq!(VoiceMethod::of_request_id(&id), Some(method));
    }
    assert_eq!(
        VoiceMethod::Status.request_id(1),
        "desk-voice-voice_status-1"
    );
    assert_eq!(VOICE_STATUS, "voice_status");
}

// P6: the code vocabulary round-trips; unknown stays unknown.
#[test]
fn p6_error_code_vocabulary_round_trips() {
    let codes = [
        "install_failed",
        "voice_unavailable",
        "not_installed",
        "already_installed",
        "already_installing",
        "already_recording",
        "not_recording",
        "capture_failed",
        "no_speech",
        "decode_failed",
    ];
    for code in codes {
        assert_eq!(
            VoiceErrorCode::parse(code).as_str(),
            code,
            "{code} round trips"
        );
    }
    assert_eq!(
        VoiceErrorCode::parse("brand_new_code"),
        VoiceErrorCode::Unknown
    );
    assert_eq!(VoiceErrorCode::Unknown.as_str(), "unknown");
}

// P7: the child's real model size parses as u64 and projects as an exact f64.
#[test]
fn p7_model_bytes_parse_and_project_exactly() {
    let mut data = frame("voice_status_installing")["data"].clone();
    data["download"] = json!({ "done_bytes": 670478772u64, "total_bytes": 701000000u64 });
    let status = VoiceStatus::of(&data).expect("the child's real size");
    assert_eq!(status.download.map(|d| d.done_bytes), Some(670_478_772));
    let as_f64 = status.download.map(|d| d.done_bytes as f64);
    assert_eq!(as_f64, Some(670_478_772.0));
}

// P8: a status READ alone never fabricates a one-shot or a sequence.
#[test]
fn p8_a_read_on_an_untouched_chat_has_no_seq_and_no_one_shot() {
    let state = fold(ChatState::default(), &frame("voice_status_answer"));
    let voice = state.voice.expect("the read's state");
    assert_eq!(
        voice,
        VoiceState::of_status(VoiceStatus {
            installed: true,
            installing: false,
            download: None,
            recording: false,
            transcribing: false,
            error: None,
        })
    );
}
