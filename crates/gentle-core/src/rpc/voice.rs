//! The `voice` domain over the `/gentle:desktop` channel (voice-dictation T1,
//! S2).
//!
//! gentle-pi's own slice (`lib/desktop-rpc-voice.ts`) publishes five methods and
//! one event, and this module is their wire contract: the request the desk
//! writes ([`VoiceMethod`]), the typed status an answer or an event carries
//! ([`VoiceStatus`]), the one-shot transcript and live partial
//! ([`VoiceUpdate`]), and the fixed error codes ([`VoiceErrorCode`]).
//!
//! Two identities matter and neither is the client's usual one:
//!
//! - every voice method takes an EMPTY params object, and any other key is the
//!   child's `invalid_request`;
//! - the desk names its OWN requests ([`VoiceMethod::request_id`]), so the frame
//!   that answers one is recognisable when it comes back through the chat's
//!   event fold - a `kind: "response"` envelope carries no method, only the
//!   request id the client chose.
//!
//! Three facts of the child's slice are contract here, not commentary:
//!
//! - the transcript does NOT arrive in the `voice_stop` answer, which is
//!   `{ok: true}`; it crosses exactly once in a `voice_update` event, beside the
//!   live `partial` (the module's own header comment in `desktop-rpc-voice.ts`
//!   still says "the transcript crosses only as the `voice_stop` answer" - the
//!   code and that file's own tests both say otherwise);
//! - `voice_status` is the only answer carrying state, so the four commands are
//!   "accepted" and nothing else here;
//! - an error on the wire is always a fixed code: the child keeps raw install
//!   and worker failures (paths, device names) to itself.
//!
//! Nothing here runs a child, keeps a cache or reads a clock: [`read_status`] and
//! its four siblings are one round trip each over the existing
//! [`DesktopClient`], and every failure is a typed [`VoiceOutcome`].

use serde_json::{json, Map, Value};

use super::answer::{
    as_object, optional_str, required_bool, required_member, AnswerError,
};
use super::desktop::{
    DesktopChannel, DesktopClient, DesktopError, DesktopOutcome, NoAnswer, RequestError,
};

/// The method that answers the installed/installing/recording status.
pub const VOICE_STATUS: &str = "voice_status";
/// The method that starts the opt-in model install.
pub const VOICE_INSTALL: &str = "voice_install";
/// The method that starts recording.
pub const VOICE_START: &str = "voice_start";
/// The method that ends recording; the transcript follows in `voice_update`.
pub const VOICE_STOP: &str = "voice_stop";
/// The method that discards a recording.
pub const VOICE_CANCEL: &str = "voice_cancel";
/// The event that carries the status, the progress, the transcript and the
/// live partial.
pub const VOICE_UPDATE_EVENT: &str = "voice_update";

/// The prefix of every request id the desk writes for a voice read.
const REQUEST_PREFIX: &str = "desk-voice";

/// The sequence number a desk read uses: one chat has one serialized client, so
/// two reads of the same method never overlap, and the fold reads the METHOD out
/// of the id rather than a counter it cannot see.
const REQUEST_SEQ: u64 = 1;

/// Which voice read a request id names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceMethod {
    /// `voice_status {}`.
    Status,
    /// `voice_install {}`.
    Install,
    /// `voice_start {}`.
    Start,
    /// `voice_stop {}`.
    Stop,
    /// `voice_cancel {}`.
    Cancel,
}

impl VoiceMethod {
    /// The channel's own method name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Status => VOICE_STATUS,
            Self::Install => VOICE_INSTALL,
            Self::Start => VOICE_START,
            Self::Stop => VOICE_STOP,
            Self::Cancel => VOICE_CANCEL,
        }
    }

    /// The params the channel accepts: an empty object, for all five.
    pub fn params(self) -> Value {
        json!({})
    }

    /// The request id the desk writes for its `seq`-th read of this method.
    ///
    /// It names the method, because a response envelope carries no method.
    pub fn request_id(self, seq: u64) -> String {
        format!("{REQUEST_PREFIX}-{}-{seq}", self.as_str())
    }

    /// The method a desk request id names, or `None` for an id the desk did not
    /// write (the channel's own `desktop-<n>`, a panel read, or a malformed one).
    pub fn of_request_id(id: &str) -> Option<Self> {
        let rest = id.strip_prefix(REQUEST_PREFIX)?.strip_prefix('-')?;
        let (method, seq) = rest.rsplit_once('-')?;
        if seq.is_empty() || !seq.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        match method {
            VOICE_STATUS => Some(Self::Status),
            VOICE_INSTALL => Some(Self::Install),
            VOICE_START => Some(Self::Start),
            VOICE_STOP => Some(Self::Stop),
            VOICE_CANCEL => Some(Self::Cancel),
            _ => None,
        }
    }

    /// The request the desk writes for this read.
    pub fn request(self, seq: u64) -> Result<super::desktop::DesktopRequest, RequestError> {
        super::desktop::DesktopRequest::new(self.request_id(seq), self.as_str(), self.params())
    }

    /// The request the desk writes for its one voice read of this method.
    pub fn voice_request(self) -> Result<super::desktop::DesktopRequest, RequestError> {
        self.request(REQUEST_SEQ)
    }
}

/// The failure code the child publishes, as its own fixed vocabulary.
///
/// The event's `error` is a CODE and never a message: a raw install failure
/// carries URLs and paths, and a raw worker failure a device name, so neither
/// crosses. A code this build does not know reads as [`Self::Unknown`] instead
/// of dropping the status that carried it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceErrorCode {
    /// The install failed; the child keeps the raw reason.
    InstallFailed,
    /// This system cannot run dictation (no target, or a Node too old).
    Unavailable,
    NotInstalled,
    AlreadyInstalled,
    AlreadyInstalling,
    AlreadyRecording,
    NotRecording,
    /// The microphone could not be opened.
    CaptureFailed,
    /// Nothing was recognized in the recording.
    NoSpeech,
    /// Transcription itself failed.
    DecodeFailed,
    /// A code from a newer child: still a code, never a raw message.
    Unknown,
}

impl VoiceErrorCode {
    /// The code named by the child's wire string.
    pub fn parse(value: &str) -> Self {
        match value {
            "install_failed" => Self::InstallFailed,
            "voice_unavailable" => Self::Unavailable,
            "not_installed" => Self::NotInstalled,
            "already_installed" => Self::AlreadyInstalled,
            "already_installing" => Self::AlreadyInstalling,
            "already_recording" => Self::AlreadyRecording,
            "not_recording" => Self::NotRecording,
            "capture_failed" => Self::CaptureFailed,
            "no_speech" => Self::NoSpeech,
            "decode_failed" => Self::DecodeFailed,
            _ => Self::Unknown,
        }
    }

    /// The wire string this code has.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InstallFailed => "install_failed",
            Self::Unavailable => "voice_unavailable",
            Self::NotInstalled => "not_installed",
            Self::AlreadyInstalled => "already_installed",
            Self::AlreadyInstalling => "already_installing",
            Self::AlreadyRecording => "already_recording",
            Self::NotRecording => "not_recording",
            Self::CaptureFailed => "capture_failed",
            Self::NoSpeech => "no_speech",
            Self::DecodeFailed => "decode_failed",
            Self::Unknown => "unknown",
        }
    }
}

/// Install progress as the app reads it: overall bytes across runtime + model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceDownload {
    pub done_bytes: u64,
    pub total_bytes: u64,
}

/// The `voice_status` answer's fields, which are also a `voice_update`'s state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceStatus {
    pub installed: bool,
    pub installing: bool,
    /// The bytes of an install in flight; `None` when none is running.
    pub download: Option<VoiceDownload>,
    pub recording: bool,
    pub transcribing: bool,
    /// The last failure's CODE, cleared by the next successful start/install/
    /// cancel - never the child's raw message.
    pub error: Option<VoiceErrorCode>,
}

impl VoiceStatus {
    /// The status fields of one status answer or one update.
    pub fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "voice")?;
        Ok(Self {
            installed: required_bool(object, "installed")?,
            installing: required_bool(object, "installing")?,
            download: download(object)?,
            recording: required_bool(object, "recording")?,
            transcribing: required_bool(object, "transcribing")?,
            error: optional_str(object, "error")?.map(|code| VoiceErrorCode::parse(&code)),
        })
    }
}

/// The `download` member: an object of two counts, or `null` when none runs.
fn download(object: &Map<String, Value>) -> Result<Option<VoiceDownload>, AnswerError> {
    match required_member(object, "download")? {
        Value::Null => Ok(None),
        value => {
            let download = as_object(value, "download")?;
            Ok(Some(VoiceDownload {
                done_bytes: count(download, "done_bytes")?,
                total_bytes: count(download, "total_bytes")?,
            }))
        }
    }
}

/// The `field` member read as a non-negative byte count.
fn count(object: &Map<String, Value>, field: &'static str) -> Result<u64, AnswerError> {
    required_member(object, field)?
        .as_u64()
        .ok_or(AnswerError::WrongType { field })
}

/// A finished dictation's transcript, delivered exactly once in an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceTranscript {
    /// The text to put in the composer, never submitted by itself.
    pub text: String,
    /// The child cut the recording (its own length limit): the app says so
    /// quietly instead of pretending the text is all of it.
    pub truncated: bool,
}

/// Everything one `voice_update` event carries: the status fields plus the two
/// one-shot members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceUpdate {
    pub status: VoiceStatus,
    /// The transcript of the dictation that just ended, in the ONE event that
    /// delivers it.
    pub transcript: Option<VoiceTranscript>,
    /// The live text so far, in the one event that carried it.
    pub partial: Option<String>,
}

impl VoiceUpdate {
    /// The event's `data`, as the child wrote it.
    pub fn of(value: &Value) -> Result<Self, AnswerError> {
        let object = as_object(value, "voice")?;
        Ok(Self {
            status: VoiceStatus::of(value)?,
            transcript: transcript(object)?,
            partial: optional_str(object, "partial")?,
        })
    }
}

/// The `transcript` member: `{text, truncated}`, or nothing when this event did
/// not deliver one.
fn transcript(object: &Map<String, Value>) -> Result<Option<VoiceTranscript>, AnswerError> {
    let Some(value) = object.get("transcript") else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let transcript = as_object(value, "transcript")?;
    Ok(Some(VoiceTranscript {
        text: required_str(transcript, "text")?,
        truncated: required_bool(transcript, "truncated")?,
    }))
}

/// The `field` member of `object`, which must be a string.
fn required_str(object: &Map<String, Value>, field: &'static str) -> Result<String, AnswerError> {
    required_member(object, field)?
        .as_str()
        .map(str::to_owned)
        .ok_or(AnswerError::WrongType { field })
}

/// What a chat holds after the child answered: the child's own status, the two
/// one-shot members of the last update, and that update's own sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceState {
    pub status: VoiceStatus,
    /// The transcript the last update delivered, if it delivered one.
    pub transcript: Option<VoiceTranscript>,
    /// The live text the last update carried, if it carried one.
    pub partial: Option<String>,
    /// The child's own `seq` of the event this state came from; `None` for a
    /// state a status READ answered, which is no event at all. It is what lets a
    /// page deliver the one-shot transcript once per event instead of once per
    /// push.
    pub seq: Option<u64>,
}

impl VoiceState {
    /// The state a `voice_status` answer describes: no transcript, no partial and
    /// no sequence, because a read carries none of them.
    pub fn of_status(status: VoiceStatus) -> Self {
        Self {
            status,
            transcript: None,
            partial: None,
            seq: None,
        }
    }

    /// The state one `voice_update` event describes, exactly as it carried it.
    pub fn of_update(update: VoiceUpdate, seq: u64) -> Self {
        Self {
            status: update.status,
            transcript: update.transcript,
            partial: update.partial,
            seq: Some(seq),
        }
    }
}

/// Where one voice read came to. Every failure is typed, and none of them is an
/// error the user sees: the composer keeps the state it drew.
#[derive(Debug, Clone, PartialEq)]
pub enum VoiceOutcome<T> {
    /// A correlated `ok` answer.
    Answered(T),
    /// The child refused (`not_installed`, `already_installing`,
    /// `voice_unavailable`, `invalid_request`, ...).
    Rejected(DesktopError),
    /// The child's `capabilities` does not list the method: nothing was written.
    Unsupported,
    /// No usable answer: an inactive host, a timeout, a closed child.
    NoAnswer(NoAnswer),
    /// The request broke a contract limit and never left.
    InvalidRequest(RequestError),
    /// The child answered `ok`, but not this contract's answer.
    UnexpectedAnswer(AnswerError),
}

/// Reads the child's voice status (S2) through a client that keeps this chat's
/// own request ids.
///
/// Asks `capabilities` first when the client has none, so a failed connection is
/// retried on the next read instead of poisoning the chat; support is never
/// inferred.
pub fn read_status<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
) -> VoiceOutcome<VoiceStatus> {
    if client.capabilities().is_none() {
        client.connect();
    }
    let method = VoiceMethod::Status;
    match client.ask_as(
        &method.request_id(REQUEST_SEQ),
        method.as_str(),
        method.params(),
    ) {
        DesktopOutcome::Data { data, .. } => match VoiceStatus::of(&data) {
            Ok(status) => VoiceOutcome::Answered(status),
            Err(error) => VoiceOutcome::UnexpectedAnswer(error),
        },
        DesktopOutcome::Rejected { error, .. } => VoiceOutcome::Rejected(error),
        DesktopOutcome::Unsupported { .. } => VoiceOutcome::Unsupported,
        DesktopOutcome::NoAnswer(reason) => VoiceOutcome::NoAnswer(reason),
        DesktopOutcome::Invalid(error) => VoiceOutcome::InvalidRequest(error),
    }
}

/// Starts the opt-in model install (S3). Accepted is what this reports: the
/// progress arrives as `voice_update` events, never as this answer.
pub fn install_voice<C: DesktopChannel>(client: &mut DesktopClient<C>) -> VoiceOutcome<()> {
    accepted(client, VoiceMethod::Install)
}

/// Starts recording (S2).
pub fn start_voice<C: DesktopChannel>(client: &mut DesktopClient<C>) -> VoiceOutcome<()> {
    accepted(client, VoiceMethod::Start)
}

/// Ends recording (S2). The transcript follows in a `voice_update` event; this
/// answer says only that the stop was accepted.
pub fn stop_voice<C: DesktopChannel>(client: &mut DesktopClient<C>) -> VoiceOutcome<()> {
    accepted(client, VoiceMethod::Stop)
}

/// Discards a recording (S2).
pub fn cancel_voice<C: DesktopChannel>(client: &mut DesktopClient<C>) -> VoiceOutcome<()> {
    accepted(client, VoiceMethod::Cancel)
}

/// One command: the child's acceptance, and nothing the answer does not say.
fn accepted<C: DesktopChannel>(
    client: &mut DesktopClient<C>,
    method: VoiceMethod,
) -> VoiceOutcome<()> {
    if client.capabilities().is_none() {
        client.connect();
    }
    match client.ask_as(
        &method.request_id(REQUEST_SEQ),
        method.as_str(),
        method.params(),
    ) {
        DesktopOutcome::Data { .. } => VoiceOutcome::Answered(()),
        DesktopOutcome::Rejected { error, .. } => VoiceOutcome::Rejected(error),
        DesktopOutcome::Unsupported { .. } => VoiceOutcome::Unsupported,
        DesktopOutcome::NoAnswer(reason) => VoiceOutcome::NoAnswer(reason),
        DesktopOutcome::Invalid(error) => VoiceOutcome::InvalidRequest(error),
    }
}
