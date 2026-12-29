//! `ViewerTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt, SegmentedMetrics};

use super::measures;

/// Tokens of the feature `viewers`.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerTokens {
    /// Names in structured data.
    pub data_name: Color,
    /// Texts in structured data.
    pub data_text: Color,
    /// Numbers in structured data.
    pub data_number: Color,
    /// `true`, `false` and `null`.
    pub data_word: Color,
    /// Background of a search match.
    pub search_match: Color,
    /// Edge of the current match.
    pub search_current: Color,
    /// Ground around pages and images.
    pub stage: Color,
    /// The paper of a page that has no picture yet.
    pub paper: Color,
    /// Text on that paper.
    pub paper_text: Color,
    /// Sign of a folder.
    pub folder: Color,
    /// The colors to mark an image with, in the order in which they are offered.
    pub marks: [Color; 5],
}

impl KitExt for ViewerTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        ViewerTokens {
            data_name: c.text_base,
            data_text: c.success.fg,
            data_number: c.info.fg,
            data_word: c.warning.fg,
            search_match: c.warning.bg,
            search_current: c.warning.icon,
            stage: c.page,
            paper: c.white,
            paper_text: c.black,
            folder: c.icon_accent,
            marks: [c.danger.icon, c.warning.icon, c.info.icon, c.black, c.white],
        }
    }
}

/// The kit for a `SegmentedControl`, whose segments are as high as a finger needs on touch. Rune
/// keeps their height there.
pub(in crate::view) fn segments(kit: &Kit) -> Kit {
    let mut kit = kit.clone();
    let own = kit
        .metrics
        .segmented
        .unwrap_or_else(|| SegmentedMetrics::kit(&kit));
    let height = own.height.max(measures(&kit).target);
    kit.metrics.segmented = Some(SegmentedMetrics { height, ..own });
    kit
}
