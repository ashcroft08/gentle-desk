//! The Updates pane's in-app run slice (gentle-shell-only T3, S3): one run at a
//! time, its streamed lines and its final status, pushed through the same
//! `state-changed` gate as every other shell-owned slice (`check_packages`).

use std::sync::Arc;

use super::{lock, AppStateHolder};
use crate::contract::{UpdateRunActionView, UpdateRunView, ViewState};
use crate::update_run::{append_line, RunResult, UpdateRunControl};

/// The run currently held or the last finished one, plus the control a Stop
/// request signals while it is active.
#[derive(Default)]
pub(super) struct UpdateRunState {
    view: Option<UpdateRunView>,
    control: Option<Arc<UpdateRunControl>>,
}

impl AppStateHolder {
    /// Starts a run if none is active, answering the running slice and the
    /// control its thread carries. `None` is the honest refusal of a second start.
    pub fn begin_update_run(
        &self,
        action: UpdateRunActionView,
        command: String,
    ) -> Option<(ViewState, Arc<UpdateRunControl>)> {
        let mut state = lock(&self.update_run);
        if state.view.as_ref().is_some_and(|view| view.running) {
            return None;
        }
        let control = Arc::new(UpdateRunControl::default());
        state.control = Some(Arc::clone(&control));
        state.view = Some(UpdateRunView {
            action,
            command,
            lines: Vec::new(),
            running: true,
            exit_code: None,
            error: None,
            truncated: false,
        });
        drop(state);
        Some((self.push_view(), control))
    }

    /// Appends one streamed line to the active run and answers the slice to push.
    pub fn update_run_line(&self, line: String) -> ViewState {
        {
            let mut state = lock(&self.update_run);
            if let Some(view) = state.view.as_mut() {
                let mut truncated = view.truncated;
                append_line(&mut view.lines, &mut truncated, &line);
                view.truncated = truncated;
            }
        }
        self.push_view()
    }

    /// Records how the active run ended and answers the slice to push.
    pub fn finish_update_run(&self, result: RunResult) -> ViewState {
        {
            let mut state = lock(&self.update_run);
            if let Some(view) = state.view.as_mut() {
                view.lines = result.lines;
                view.truncated = result.truncated;
                view.exit_code = result.exit_code;
                view.error = result.error;
                view.running = false;
            }
            state.control = None;
        }
        self.push_view()
    }

    /// Signals the active run's thread to stop; answered with the slice as it
    /// stands. A stop with nothing running changes nothing.
    pub fn stop_update_run(&self) -> ViewState {
        let control = {
            let state = lock(&self.update_run);
            state.control.clone()
        };
        if let Some(control) = control {
            control.request_stop();
        }
        self.push_view()
    }

    /// Clears the finished run's block; a running run is left alone.
    pub fn clear_update_run(&self) -> ViewState {
        {
            let mut state = lock(&self.update_run);
            if !state.view.as_ref().is_some_and(|view| view.running) {
                state.view = None;
                state.control = None;
            }
        }
        self.push_view()
    }

    /// The slice as it stands.
    pub(super) fn update_run_view(&self) -> Option<UpdateRunView> {
        lock(&self.update_run).view.clone()
    }
}
