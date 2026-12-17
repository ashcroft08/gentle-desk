//! The shell view as the holder keeps it (shell-choice S1, S4): whether the
//! `gentle-shell` launcher resolves and where installing it stands.
//!
//! The desk runs `gentle-shell` on its own isolated home, so there is no home
//! choice here and no question for the web side to ask.

use std::sync::atomic::Ordering;

use super::{lock, AppStateHolder};
use crate::contract::{InstallView, ShellView, ViewState};

impl AppStateHolder {
    /// Records whether the `gentle-shell` launcher resolves on this machine.
    pub fn set_launcher_found(&self, found: bool) {
        self.launcher_missing.store(!found, Ordering::SeqCst);
    }

    /// "Check again": looks for the launcher once more through `probe` and
    /// answers the slice to push. The install outcome is left as it is, so the
    /// screen still says how the install went.
    pub fn recheck_launcher(&self, probe: &dyn Fn() -> bool) -> ViewState {
        self.set_launcher_found(probe());
        self.push_view()
    }

    /// Marks an install as started. `true` when the caller must run it: the
    /// first request, or one after a failure. While it runs, and once it is
    /// done, nothing starts a second one.
    pub fn begin_install(&self) -> bool {
        let mut install = lock(&self.install);
        match *install {
            InstallView::Idle | InstallView::Failed { .. } => {
                *install = InstallView::Running;
                true
            }
            InstallView::Running | InstallView::Done => false,
        }
    }

    /// Records how the install ended.
    pub fn finish_install(&self, outcome: Result<(), String>) {
        *lock(&self.install) = match outcome {
            Ok(()) => InstallView::Done,
            Err(message) => InstallView::Failed { message },
        };
    }

    /// What this run knows about the shell.
    pub(super) fn shell_view(&self) -> ShellView {
        ShellView {
            launcher_found: !self.launcher_missing.load(Ordering::SeqCst),
            install: lock(&self.install).clone(),
        }
    }
}
