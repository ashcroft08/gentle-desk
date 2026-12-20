//! Folding the desk's status panel out of the `gentle-desktop-rpc` widget.
//!
//! The panel's data reaches a chat the same way the helpers' does: as `setWidget`
//! frames of one extension's own key, on the chat's event stream. Two shapes
//! arrive under it, and this module is the one place that reads both:
//!
//! - the ANSWER to a read the desk itself asked for. A response envelope carries
//!   no method, only the request id the client chose, so the desk names its own
//!   ids ([`PanelMethod::request_id`]) and this fold is what reads the method
//!   back out of one;
//! - the child's own EVENTS (`session_snapshot` carrying only the sections that
//!   changed, `jobs_update`, `review_mode_changed`), which the desk folds as they
//!   arrive.
//!
//! Everything here is pure and total: a frame this contract does not model, an
//! answer to somebody else's request, or a malformed payload leaves the panel
//! exactly as it was.

use serde_json::Value;

use crate::rpc::panel::{is_job_output_request_id, JobOutputPanel, PanelSnapshot};
use crate::rpc::{parse_widget_payload, widget_payload, PanelMethod, WidgetPayload};

/// Folds one raw `extension_ui_request` (method `setWidget`) into `current`.
///
/// Other widget keys are other extensions' business and change nothing: the
/// agents widget and the desk's channel share one key space, so the key is
/// checked before the payload is even read.
pub fn fold_panel(current: PanelSnapshot, raw: &Value) -> PanelSnapshot {
    let Some(payload) = widget_payload(raw) else {
        return current; // another widget key, a clearing frame, or no line
    };
    let Some(parsed) = parse_widget_payload(payload) else {
        return current; // a payload this contract does not model
    };
    match parsed {
        WidgetPayload::Response(response) => {
            // Only the desk's own reads answer a section: this same widget also
            // carries the answers of every other slice of the channel
            // (`get_config`, `list_subagents`, ...), correlated with ids this
            // panel did not write.
            let Some(request_id) = response.request_id.as_deref() else {
                return current;
            };
            let Ok(data) = response.outcome else {
                return current; // the child refused: the panel keeps what it drew
            };
            if is_job_output_request_id(request_id) {
                let Ok(output) = JobOutputPanel::of(&data) else {
                    return current;
                };
                let mut folded = current.clone();
                folded.job_output = Some(output);
                return folded;
            }
            let Some(method) = PanelMethod::of_request_id(request_id) else {
                return current;
            };
            let mut folded = current.clone();
            // A section that does not parse (or a broken member of one) is no
            // read at all: the fold is all-or-nothing per answer.
            match folded.answer(method, &data) {
                Ok(()) => folded,
                Err(_) => current,
            }
        }
        WidgetPayload::Event(event) => {
            let mut folded = current.clone();
            if folded.apply_event(&event.event, &event.data) {
                folded
            } else {
                current
            }
        }
    }
}
