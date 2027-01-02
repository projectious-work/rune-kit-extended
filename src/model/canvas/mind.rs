//! Mind maps: topics around a topic, which find their places by themselves.
//!
//! A topic is reached by its way from the middle: the empty way is the one in the middle, and `[1, 0]`
//! is the first topic below its second one.

use super::{CanvasColor, Hue};
use crate::model::base::ModelError;

mod edit;
mod outline;
mod places;
#[cfg(test)]
mod tests;

pub(crate) use edit::without;
pub use places::{MindDrop, MindPlaces, MindSpot, MindStep, mind_link};

/// The most topics of a mind map.
pub const TOPICS: usize = 1_000;
/// The most levels of a mind map below the topic in its middle.
pub const LEVELS: usize = 40;
/// The most bytes in the text of a topic.
pub const TOPIC_TEXT: usize = 2_000;

/// The colors of the topics around the middle, in the order in which they are given.
const CYCLE: [Hue; 7] = [
    Hue::Blue,
    Hue::Green,
    Hue::Orange,
    Hue::Violet,
    Hue::Teal,
    Hue::Red,
    Hue::Yellow,
];

/// A topic with those that follow from it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Topic {
    /// Its text.
    pub text: String,
    /// What follows from it.
    pub topics: Vec<Topic>,
    /// Whether what follows is hidden.
    pub folded: bool,
    /// Its color and that of what follows from it. Without one it has that of the topic before it, and
    /// next to the middle one that is given in turn.
    pub color: Option<CanvasColor>,
    /// Whether it stands on the left, in a map with [`MindFlow::Both`]. This counts next to the middle
    /// only. Without a side the map keeps both sides about even.
    pub left: Option<bool>,
}

impl Topic {
    /// A topic with a text.
    pub fn new(text: impl Into<String>) -> Topic {
        Topic {
            text: text.into(),
            ..Topic::default()
        }
    }

    /// How many topics it is with all that follow from it.
    pub fn count(&self) -> usize {
        1 + self.topics.iter().map(Topic::count).sum::<usize>()
    }

    /// How many rows it takes with what shows of it.
    fn rows(&self) -> usize {
        if self.folded {
            return 1;
        }
        self.topics.iter().map(Topic::rows).sum::<usize>().max(1)
    }
}

/// Where the topics of a mind map stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MindFlow {
    /// Each topic on the right of the one before it.
    Right,
    /// On both sides of the middle.
    #[default]
    Both,
    /// Each topic below the one before it.
    Down,
}

impl MindFlow {
    /// All of them.
    pub const ALL: [MindFlow; 3] = [MindFlow::Right, MindFlow::Both, MindFlow::Down];
}

/// A mind map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    /// The topic in its middle.
    pub root: Topic,
    /// Where the others stand.
    pub flow: MindFlow,
}

impl Mind {
    /// The size that a new one has, in points of the drawing: that of one topic. A map fills the box of
    /// its element.
    pub const USUAL: [f32; 2] = [160.0, 56.0];

    /// A map with a topic in its middle.
    pub fn new(root: Topic) -> Mind {
        Mind {
            root,
            ..Mind::default()
        }
    }

    /// The topic at the end of a way.
    pub fn get(&self, way: &[usize]) -> Option<&Topic> {
        way.iter()
            .try_fold(&self.root, |topic, at| topic.topics.get(*at))
    }

    /// The color of a topic, which may come from one before it. That in the middle has none unless it
    /// was given one.
    pub fn color(&self, way: &[usize]) -> Option<CanvasColor> {
        let own = (1..=way.len())
            .rev()
            .find_map(|long| self.get(&way[..long])?.color);
        let turn = || CanvasColor::Named(CYCLE[way.first().map_or(0, |at| at % CYCLE.len())]);
        match way {
            [] => self.root.color,
            _ => own.or_else(|| Some(turn())),
        }
    }

    /// For each topic next to the middle, whether it stands on the left.
    pub fn sides(&self) -> Vec<bool> {
        if self.flow != MindFlow::Both {
            return vec![false; self.root.topics.len()];
        }
        let all: usize = self.root.topics.iter().map(Topic::rows).sum();
        let given = self.root.topics.iter().filter(|t| t.left == Some(false));
        let mut right: usize = given.map(Topic::rows).sum();
        let mut left = false;
        let each = self.root.topics.iter().map(|topic| {
            topic.left.unwrap_or_else(|| {
                // Those without a side go to the right until it has half of them.
                left |= 2 * right >= all;
                right += if left { 0 } else { topic.rows() };
                left
            })
        });
        each.collect()
    }

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let mut open = vec![(&self.root, 0)];
        let mut count = 0;
        while let Some((topic, level)) = open.pop() {
            count += 1;
            if count > TOPICS {
                return Err(limit("mind_topics"));
            }
            if level > LEVELS {
                return Err(limit("mind_levels"));
            }
            if topic.text.len() > TOPIC_TEXT {
                return Err(limit("mind_text"));
            }
            open.extend(topic.topics.iter().map(|t| (t, level + 1)));
        }
        Ok(())
    }
}

fn limit(limit: &'static str) -> ModelError {
    ModelError::LimitExceeded { limit }
}
