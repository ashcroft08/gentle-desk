//! The resizable panel widths as the holder keeps them.
//!
//! The theme's rule (`bridge::theme`): the widths are a field of the app config,
//! so they are edited through the same ONE step every config change takes
//! ([`AppStateHolder::update_config`]: read, edit and install under the config
//! lock) and saved by the same writer. The config clamps every member into its
//! panel's range; the same clamped widths again change nothing, move no revision
//! and ask for no save.
//!
//! The window is asked for nothing: the widths reach the page on the re-emitted
//! slice, and `layout/widths.svelte.ts` paints them as CSS custom properties.

use gentle_runtime::app_config::PanelWidths;

use super::AppStateHolder;
use crate::contract::{PanelWidthsView, ViewState};

impl AppStateHolder {
    /// Resizes the resizable panels: one atomic config edit, clamped by the
    /// config, saved by the one writer. Answers the slice to push.
    pub fn set_panel_widths(
        &self,
        sidebar: u32,
        status: u32,
        thread: u32,
        terminal: u32,
    ) -> ViewState {
        self.update_config(|config| {
            config.set_panel_widths(PanelWidths {
                sidebar,
                status,
                thread,
                terminal,
            })
        });
        self.push_view()
    }
}

/// The widths the config holds, as the contract names them.
pub(super) fn view_panel_widths(widths: PanelWidths) -> PanelWidthsView {
    PanelWidthsView {
        sidebar: widths.sidebar,
        status: widths.status,
        thread: widths.thread,
        terminal: widths.terminal,
    }
}
