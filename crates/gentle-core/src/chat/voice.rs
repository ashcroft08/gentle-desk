//! Folding the child's `voice` state out of the `gentle-desktop-rpc` widget
//! (voice-dictation T1, S2).
//!
//! The voice slice reaches a chat the same way the status panel's does: as
//! `setWidget` frames of the desk's own channel. Two shapes arrive under it, and
//! this module is the one place that reads both:
//!
//! - the ANSWER to the desk's own `voice_status` read. A response envelope
//!   carries no method, only the request id the client chose, so the desk names
//!   its own ids ([`VoiceMethod::request_id`]) and this fold is what reads the
//!   method back out of one;
//! - the child's own `voice_update` EVENTS, which carry the status, an install's
//!   progress, the one-shot transcript and the live partial.
//!
//! Everything here is pure and total: a frame this contract does not model, an
//! answer to somebody else's request, or a malformed payload leaves the chat's
//! voice state exactly as it was.

use serde_json::Value;

use crate::rpc::voice::{VoiceMethod, VoiceState, VoiceStatus, VoiceUpdate, VOICE_UPDATE_EVENT};
use crate::rpc::{parse_widget_payload, widget_payload, WidgetPayload};

/// Folds one raw `extension_ui_request` (method `setWidget`) into `current`.
///
/// Other widget keys are other extensions' business and change nothing: the
/// agents widget, the status panel and the voice slice share one key space, so
/// the key is checked before the payload is even read.
pub fn fold_voice(current: Option<VoiceState>, raw: &Value) -> Option<VoiceState> {
    let Some(payload) = widget_payload(raw) else {
        return current; // another widget key, a clearing frame, or no line
    };
    let Some(parsed) = parse_widget_payload(payload) else {
        return current; // a payload this contract does not model
    };
    match parsed {
        WidgetPayload::Response(response) => {
            // Only the desk's own reads carry voice state: this same widget also
            // carries every other slice's answers, correlated with ids this fold
            // did not write.
            let Some(method) = response
                .request_id
                .as_deref()
                .and_then(VoiceMethod::of_request_id)
            else {
                return current;
            };
            let Ok(data) = response.outcome else {
                return current; // the child refused: the composer keeps what it drew
            };
            match method {
                VoiceMethod::Status => match VoiceStatus::of(&data) {
                    // A read answers the status fields and carries neither the
                    // transcript nor the partial, so it replaces the status and
                    // nothing else: the one-shot the child already delivered is
                    // not revoked by a later read.
                    Ok(status) => Some(match current {
                        Some(state) => VoiceState { status, ..state },
                        None => VoiceState::of_status(status),
                    }),
                    Err(_) => current,
                },
                // The four commands answer their acceptance and nothing else;
                // the progress, the transcript and the live text arrive as
                // events.
                VoiceMethod::Install
                | VoiceMethod::Start
                | VoiceMethod::Stop
                | VoiceMethod::Cancel => current,
            }
        }
        WidgetPayload::Event(event) => {
            if event.event != VOICE_UPDATE_EVENT {
                return current; // an event this build does not read
            }
            match VoiceUpdate::of(&event.data) {
                Ok(update) => Some(VoiceState::of_update(update, event.seq)),
                Err(_) => current, // not this contract's update: nothing changed
            }
        }
    }
}
