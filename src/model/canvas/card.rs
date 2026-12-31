//! Cards: something to do with a person, a date, a state and steps.

use super::note::{NAME, Tag, check_tags};
use super::{Hue, TEXT};
use crate::model::base::ModelError;
use crate::model::time::Date;

/// The most steps of one card.
pub(super) const TASKS: usize = 200;

/// How far something is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Progress {
    /// Not begun.
    #[default]
    Open,
    /// Someone works on it.
    Doing,
    /// Something else must happen first.
    Blocked,
    /// Finished.
    Done,
}

impl Progress {
    /// All of them, in the order in which they are offered.
    pub const ALL: [Progress; 4] = [
        Progress::Open,
        Progress::Doing,
        Progress::Blocked,
        Progress::Done,
    ];

    /// The color that stands for it beside its sign and its word.
    pub fn hue(self) -> Hue {
        match self {
            Progress::Open => Hue::Gray,
            Progress::Doing => Hue::Blue,
            Progress::Blocked => Hue::Red,
            Progress::Done => Hue::Green,
        }
    }
}

/// One step of a card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardTask {
    /// What is to do.
    pub text: String,
    /// Whether it is done.
    pub done: bool,
}

/// A card for something to do. The color of its ground is the fill of its element; without one it is
/// that of the theme.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Its title.
    pub title: String,
    /// More about it.
    pub text: String,
    /// Its tags.
    pub tags: Vec<Tag>,
    /// Who does it.
    pub person: Option<String>,
    /// When it is due.
    pub due: Option<Date>,
    /// How far it is, where that is to be seen.
    pub progress: Option<Progress>,
    /// Its steps.
    pub tasks: Vec<CardTask>,
}

impl Card {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [280.0, 160.0];

    /// How many steps are done.
    pub fn done(&self) -> usize {
        self.tasks.iter().filter(|task| task.done).count()
    }

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let person = self.person.as_ref().map_or(0, String::len);
        let tasks: usize = self.tasks.iter().map(|task| task.text.len()).sum();
        let words = [self.title.len(), self.text.len(), tasks];
        if words.iter().any(|len| *len > TEXT) || person > NAME || self.tasks.len() > TASKS {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_card",
            });
        }
        check_tags(&self.tags)
    }
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
