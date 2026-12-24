//! `DocumentTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `document-view`.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentTokens {
    /// Entries of the outline.
    pub outline_text: Color,
    /// Entry of the section being read.
    pub outline_current: Color,
    /// Sign beside that entry.
    pub outline_marker: Color,
    /// Background of a search match.
    pub search_match: Color,
    /// Outline of the current match.
    pub search_current: Color,
    /// Frame around an embedded chart or plan.
    pub embed_frame: Color,
    /// Message in place of an embed that was refused.
    pub embed_error: Color,
    /// Height of a drawn chart or plan, in points.
    pub embed_height: f32,
    /// Largest width of the text, in points.
    pub content_width: f32,
}

impl KitExt for DocumentTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        DocumentTokens {
            outline_text: c.text_muted,
            outline_current: c.text_base,
            outline_marker: c.icon_accent,
            search_match: c.warning.bg,
            search_current: c.warning.icon,
            embed_frame: c.border_base,
            embed_error: c.danger.fg,
            embed_height: 360.0,
            content_width: 720.0,
        }
    }
}
