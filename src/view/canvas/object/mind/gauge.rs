//! How large the topics of a mind map are.

use rune::TextStyle;
use rune_kit::Kit;

use crate::model::canvas::{Mind, MindPlaces, Topic};
use crate::view::render::written_size;
use crate::view::tokens::text_roles;

/// The widest text of a topic before it wraps, in points of the map.
const WIDEST: f32 = 220.0;
/// The least width of a topic, so that an empty one can be seen and pressed.
const LEAST: f32 = 44.0;
/// The room between two levels, and between two neighbors.
const GAP: [f32; 2] = [36.0, 10.0];
/// The room that the number of hidden topics takes.
pub(super) const CHIP: f32 = 30.0;

/// The text styles and the room around the text, for the middle, those around it, and all others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Gauge {
    styles: [TextStyle; 3],
    pads: [[f32; 2]; 3],
}

impl Gauge {
    pub(super) fn new(kit: &Kit) -> Gauge {
        let roles = text_roles(kit);
        Gauge {
            styles: [roles.h4, roles.body_large, roles.body].map(|style| roles.style(style)),
            pads: [[20.0, 14.0], [14.0, 8.0], [8.0, 5.0]],
        }
    }

    pub(super) fn style(&self, level: usize) -> TextStyle {
        self.styles[level.min(2)]
    }

    pub(super) fn pad(&self, level: usize) -> [f32; 2] {
        self.pads[level.min(2)]
    }

    /// The size of a topic with the room around its text.
    fn size(&self, topic: &Topic, level: usize) -> [f32; 2] {
        // An empty line has the height of a line.
        let text = match topic.text.as_str() {
            text if text.is_empty() || text.ends_with('\n') => format!("{text} "),
            text => text.to_owned(),
        };
        let style = self.style(level);
        let whole = written_size(&text, style, None);
        let [wide, high] = if whole[0] > WIDEST {
            let [_, high] = written_size(&text, style, Some(WIDEST));
            [WIDEST, high]
        } else {
            whole
        };
        let [across, down] = self.pad(level);
        let folded = topic.folded && !topic.topics.is_empty();
        let chip = if folded { CHIP } else { 0.0 };
        [
            // The letters of a text that is written need a little more.
            (wide + 2.0 + 2.0 * across).max(LEAST) + chip,
            high.ceil() + 2.0 * down,
        ]
    }

    pub(super) fn places(&self, mind: &Mind) -> MindPlaces {
        mind.places(&mut |topic, level| self.size(topic, level), GAP)
    }
}
