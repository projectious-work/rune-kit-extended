//! Draws a [`Card`] of a canvas.

use rune::{El, el};

use super::{ObjectLink, Setting};
use crate::model::canvas::Card;

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct CardState {}

impl CardState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, _: &Card) -> Option<(Card, Option<[f32; 2]>)> {
        None
    }
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Card,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let _ = (object, link);
    let [wide, high] = setting.size;
    el().size(wide, high)
}
