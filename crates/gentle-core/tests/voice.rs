//! The `voice` domain over the `/gentle:desktop` channel (voice-dictation T1,
//! S2): five typed reads and one event, as the child really writes them.
//!
//! Every frame below comes from the installed gentle-pi's own voice slice
//! (`lib/desktop-rpc-voice.ts`, and the shapes its `tests/desktop-rpc-voice.test.ts`
//! asserts), quoted in `fixtures/desktop-rpc-voice.json`. Two facts of that slice
//! shape this module and the tests say so out loud:
//!
//! - the transcript does NOT cross in the `voice_stop` answer - it answers
//!   `{ok: true}` and the text arrives once in a `voice_update` event;
//! - every read takes exactly `{}`, and an error on the wire is always a fixed
//!   code, never the path- and device-bearing message a raw failure carries.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use gentle_core::rpc::voice::{
    cancel_voice, install_voice, read_status, start_voice, stop_voice, VoiceDownload,
    VoiceErrorCode, VoiceMethod, VoiceOutcome, VoiceStatus, VOICE_CANCEL, VOICE_INSTALL,
    VOICE_START, VOICE_STATUS, VOICE_STOP,
};
use gentle_core::rpc::{
    AnswerError, ChannelReply, DesktopChannel, DesktopClient, DesktopError, DesktopRequest,
    NoAnswer, SCHEMA,
};
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("fixtures/desktop-rpc-voice.json");

/// One frame of the fixture, as the child wrote it.
fn frame(name: &str) -> Value {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    fixture
        .get(name)
        .unwrap_or_else(|| panic!("the fixture has no {name}"))
        .clone()
}

fn response(name: &str) -> ChannelReply {
    ChannelReply::Widget(frame(name).to_string())
}

/// A child that answers `replies` in order and remembers every request written.
struct FakeChannel {
    replies: Mutex<VecDeque<ChannelReply>>,
    written: Mutex<Vec<Value>>,
}

impl FakeChannel {
    fn answering(replies: Vec<ChannelReply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into()),
            written: Mutex::new(Vec::new()),
        })
    }

    fn written(&self) -> Vec<Value> {
        self.written.lock().unwrap().clone()
    }
}

impl DesktopChannel for FakeChannel {
    fn exchange(&self, request: &DesktopRequest) -> ChannelReply {
        let envelope: Value =
            serde_json::from_str(&request.json()).expect("the envelope is JSON");
        self.written.lock().unwrap().push(envelope);
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(ChannelReply::Timeout)
    }
}

/// A client over a fake child that advertised the voice domain, plus the channel
/// it writes through.
fn connected(replies: Vec<ChannelReply>) -> (DesktopClient<Arc<FakeChannel>>, Arc<FakeChannel>) {
    let channel = FakeChannel::answering(replies);
    let client = DesktopClient::new(Arc::clone(&channel));
    (client, channel)
}

#[test]
fn each_voice_read_names_its_own_request_id_and_takes_no_params() {
    let methods = [
        (VoiceMethod::Status, VOICE_STATUS, "status"),
        (VoiceMethod::Install, VOICE_INSTALL, "install"),
        (VoiceMethod::Start, VOICE_START, "start"),
        (VoiceMethod::Stop, VOICE_STOP, "stop"),
        (VoiceMethod::Cancel, VOICE_CANCEL, "cancel"),
    ];
    for (method, wire, _) in methods {
        assert_eq!(method.as_str(), wire);
        // Every one of the five takes an EMPTY object; the child answers
        // `invalid_request` for any other key.
        assert_eq!(method.params(), json!({}));
        let id = method.request_id(1);
        assert_eq!(id, format!("desk-voice-{wire}-1"));
        // The fold reads the method back out of the id, because an answer
        // envelope carries no method.
        assert_eq!(VoiceMethod::of_request_id(&id), Some(method));
    }

    // Ids this build did not write are nobody's voice read.
    for foreign in [
        "desktop-1",
        "desk-panel-get_snapshot-1",
        "desk-voice-voice_status",
        "desk-voice-voice_status-x",
        "desk-voice-voice_listen-1",
        "voice-1",
        "",
    ] {
        assert_eq!(
            VoiceMethod::of_request_id(foreign),
            None,
            "{foreign:?} is not a desk voice request id"
        );
    }
}

#[test]
fn the_desks_status_read_is_one_typed_round_trip() {
    let (mut client, channel) = connected(vec![
        response("capabilities"),
        response("voice_status_answer"),
    ]);

    let VoiceOutcome::Answered(status) = read_status(&mut client) else {
        panic!("a status answer is the read");
    };
    assert_eq!(
        status,
        VoiceStatus {
            installed: true,
            installing: false,
            download: None,
            recording: false,
            transcribing: false,
            error: None,
        }
    );

    // What it wrote: `capabilities`, then the desk's OWN id, method and params -
    // the frame that tells this answer apart in the chat's fold.
    let written = channel.written();
    assert_eq!(written.len(), 2);
    assert_eq!(written[1]["schema"], SCHEMA);
    assert_eq!(written[1]["requestId"], "desk-voice-voice_status-1");
    assert_eq!(written[1]["method"], VOICE_STATUS);
    assert_eq!(written[1]["params"], json!({}));
}

#[test]
fn the_download_progress_travels_as_the_childrens_own_bytes() {
    let (mut client, _) = connected(vec![
        response("capabilities"),
        response("voice_status_installing"),
    ]);

    let VoiceOutcome::Answered(status) = read_status(&mut client) else {
        panic!("an installing status is the read");
    };
    assert!(status.installing);
    assert!(!status.installed);
    assert_eq!(
        status.download,
        Some(VoiceDownload {
            done_bytes: 402_653_184,
            total_bytes: 689_800_000,
        })
    );
}

#[test]
fn an_error_code_this_build_does_not_know_is_still_a_code() {
    let (mut client, _) = connected(vec![
        response("capabilities"),
        response("voice_status_unknown_error"),
    ]);

    let VoiceOutcome::Answered(status) = read_status(&mut client) else {
        panic!("a status naming a future code is still the read");
    };
    assert_eq!(
        status.error,
        Some(VoiceErrorCode::Unknown),
        "a code from a newer child never drops the status or the code's presence"
    );
}

#[test]
fn each_command_is_one_typed_round_trip_the_child_accepts() {
    type Call = fn(&mut DesktopClient<Arc<FakeChannel>>) -> VoiceOutcome<()>;
    let commands: [(fn(&mut DesktopClient<Arc<FakeChannel>>) -> VoiceOutcome<()>, &str, &str); 4] = [
        (install_voice as Call, "voice_install_accepted", VOICE_INSTALL),
        (start_voice as Call, "voice_start_accepted", VOICE_START),
        (stop_voice as Call, "voice_stop_accepted", VOICE_STOP),
        (cancel_voice as Call, "voice_cancel_accepted", VOICE_CANCEL),
    ];
    for (call, accepted, wire) in commands {
        let (mut client, channel) = connected(vec![response("capabilities"), response(accepted)]);

        assert_eq!(
            call(&mut client),
            VoiceOutcome::Answered(()),
            "{wire} is accepted"
        );
        let written = channel.written();
        assert_eq!(written.len(), 2, "{wire}: capabilities, then the command");
        assert_eq!(written[1]["method"], wire);
        assert_eq!(written[1]["requestId"], format!("desk-voice-{wire}-1"));
        assert_eq!(written[1]["params"], json!({}));
    }
}

#[test]
fn a_refusal_is_the_childrens_own_code_and_message() {
    let (mut client, _) = connected(vec![
        response("capabilities"),
        response("voice_rejected_not_installed"),
    ]);

    match start_voice(&mut client) {
        VoiceOutcome::Rejected(error) => assert_eq!(
            error,
            DesktopError {
                code: "not_installed".to_owned(),
                message: "The voice runtime and model are not installed".to_owned(),
            }
        ),
        other => panic!("a refusal is a typed rejection, not {other:?}"),
    }
}

#[test]
fn a_child_that_does_not_advertise_voice_asks_nothing() {
    let (mut client, channel) = connected(vec![response("capabilities_without_voice")]);

    assert_eq!(read_status(&mut client), VoiceOutcome::Unsupported);
    assert_eq!(
        channel.written().len(),
        1,
        "only `capabilities` was written: support is never inferred"
    );
}

#[test]
fn a_status_answer_that_is_not_this_contracts_is_no_status() {
    let (mut client, _) = connected(vec![
        response("capabilities"),
        response("voice_status_malformed"),
    ]);

    assert_eq!(
        read_status(&mut client),
        VoiceOutcome::UnexpectedAnswer(AnswerError::MissingField { field: "installed" })
    );
}

#[test]
fn a_child_that_never_answers_costs_a_typed_no_answer() {
    let (mut client, _) = connected(vec![response("capabilities")]);

    assert_eq!(
        read_status(&mut client),
        VoiceOutcome::NoAnswer(NoAnswer::TimedOut)
    );
}

#[test]
fn the_voice_request_is_the_channels_own_prompt() {
    let request = VoiceMethod::Start
        .voice_request()
        .expect("the desk's own request breaks no contract limit");
    assert_eq!(request.request_id(), "desk-voice-voice_start-1");
    assert_eq!(request.method(), VOICE_START);
    assert_eq!(
        request.prompt(),
        format!("/gentle:desktop {}", request.json()),
        "the channel carries one JSON envelope after its own command"
    );
}
