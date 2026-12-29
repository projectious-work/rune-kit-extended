//! `EditorTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `editors`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditorTokens {
    /// Headings in the source of a document.
    pub source_heading: Color,
    /// Signs of lists, tasks and quotes in the source.
    pub source_marker: Color,
    /// Code in the source.
    pub source_code: Color,
    /// Line between the source and its preview.
    pub divider: Color,
}

impl KitExt for EditorTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        EditorTokens {
            source_heading: c.text_accent,
            source_marker: c.text_accent,
            source_code: c.text_muted,
            divider: c.border_base,
        }
    }
}
