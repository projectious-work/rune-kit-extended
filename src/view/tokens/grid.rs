//! `GridTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `data-grid`.
#[derive(Clone, Debug, PartialEq)]
pub struct GridTokens {
    /// Header row.
    pub header_bg: Color,
    /// Column titles.
    pub header_text: Color,
    /// Lines between rows and columns.
    pub line: Color,
    /// Every second row, where stripes are on.
    pub stripe: Color,
    /// Row under the pointer.
    pub row_hover: Color,
    /// Selected rows and cells.
    pub selection: Color,
    /// Ring of the focused cell and of the cell being edited.
    pub focus: Color,
    /// Sign of a change the host has not decided yet.
    pub pending: Color,
    /// Sign of a value that was refused.
    pub error: Color,
    /// Edge between pinned and scrolling columns.
    pub pinned_edge: Color,
    /// Total rows.
    pub total_bg: Color,
    /// Values of total rows.
    pub total_text: Color,
    /// Height of a row, in points; at least this on touch.
    pub row_height: f32,
}

impl KitExt for GridTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        GridTokens {
            header_bg: c.layer_01,
            header_text: c.text_muted,
            line: c.border_muted,
            stripe: c.layer_01,
            row_hover: c.hover,
            selection: c.bg_accent.alpha(0.16),
            focus: c.border_focus,
            pending: c.warning.icon,
            error: c.danger.icon,
            pinned_edge: c.icon_faint,
            total_bg: c.layer_02,
            total_text: c.text_base,
            // Of the design layer, so that the density and touch decide it.
            row_height: super::measures(kit).size.row,
        }
    }
}
