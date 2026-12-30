//! Module `view.canvas`: draw freely on a ground without edges (`canvas`).

mod look_panel;
// The canvas view, which is being built, draws them.
#[allow(dead_code)]
mod object;

pub use look_panel::{LOOK_PANEL_WIDTH, LookPanel, LookPanelState};
