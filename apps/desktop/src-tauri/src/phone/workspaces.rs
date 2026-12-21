//! The phone's read of EVERY workspace the app knows (phone-new-chat S2, T2).
//!
//! The list is the sidebar's own workspace list ([`gentle_runtime::workspaces::build`]):
//! the folders the config holds plus the ones the session headers report, in the
//! sidebar's order. Each row carries the same opaque SHA-256 id the saved chips
//! and the live chat cards use ([`super::workspace::id_of`]) and the label the
//! sidebar draws ([`super::workspace::label`]); the filesystem PATH stays here
//! and never reaches the answer.
//!
//! The list is bounded by [`MAX_PHONE_WORKSPACES`], the same cap the saved list's
//! chips use, with `total` carrying the real count so a phone shown fewer rows can
//! say so. Resolution for a new chat uses the same app source, not this capped
//! list: a known workspace past the cap is still a workspace the app knows.
//!
//! Like the saved-session cell, this is one cell per run armed by the bridge with
//! the app's own snapshot; a run with nothing armed answers
//! [`Refusal::WorkspacesUnavailable`] instead of an empty list that would read as
//! "you have no workspaces".

use std::sync::{Arc, Mutex, MutexGuard};

use super::projection::narrow;
use super::refusal::Refusal;
use crate::contract::{PhoneKnownWorkspaceView, PhoneWorkspacesView, MAX_PHONE_WORKSPACES};

/// One workspace the app knows, as the bridge hands it over: the opaque id and
/// label the phone sees, beside the PATH only the server keeps to open its new
/// chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownWorkspace {
    /// The opaque id: what `POST api/new` takes back.
    pub id: String,
    /// The label the phone draws, never a path and never carrying a separator.
    pub label: String,
    /// The canonical folder path the app grouped the workspace by. NEVER
    /// serialized and never sent to the phone.
    pub path: String,
}

/// What lists the workspaces: the bridge's own snapshot of the config plus the
/// session list, through the runtime's sidebar grouping.
pub type WorkspaceIndex = Arc<dyn Fn() -> Vec<KnownWorkspace> + Send + Sync>;

/// The workspaces cell of one run: the app's own source behind one closure,
/// armed once by the bridge and shared by every server this service starts.
#[derive(Default)]
pub struct Workspaces {
    index: Mutex<Option<WorkspaceIndex>>,
}

impl Workspaces {
    /// A cell with nothing armed: the read answers
    /// [`Refusal::WorkspacesUnavailable`] until the bridge installs its source.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs the app's workspace source.
    pub fn arm(&self, index: WorkspaceIndex) {
        *lock(&self.index) = Some(index);
    }

    /// The canonical folder path behind one opaque workspace id, or `None` when
    /// the id is malformed, names no workspace, or nothing is armed. Used by the
    /// file/folder routes and never serialized.
    pub fn path(&self, id: &str) -> Option<String> {
        if !super::workspace::id_shaped(id) {
            return None;
        }
        let index = lock(&self.index).clone()?;
        index()
            .into_iter()
            .find(|workspace| workspace.id == id)
            .map(|workspace| workspace.path)
    }

    /// The JSON body of `GET api/workspaces`: bounded, most recent first in the
    /// sidebar's own order, each row carrying only its opaque id and label.
    pub fn list(&self) -> Result<String, Refusal> {
        let index = lock(&self.index)
            .clone()
            .ok_or(Refusal::WorkspacesUnavailable)?;
        let all = index();
        let total = narrow(all.len());
        let workspaces: Vec<PhoneKnownWorkspaceView> = all
            .into_iter()
            .take(MAX_PHONE_WORKSPACES)
            .map(|workspace| PhoneKnownWorkspaceView {
                id: workspace.id,
                label: workspace.label,
            })
            .collect();
        serde_json::to_string(&PhoneWorkspacesView { total, workspaces })
            .map_err(|_| Refusal::WorkspacesUnavailable)
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from listing the app's workspaces.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
