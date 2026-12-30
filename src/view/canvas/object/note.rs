//! Draws a [`Note`] of a canvas.

use rune::{El, el};

use super::{ObjectLink, Setting};
use crate::model::canvas::Note;

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct NoteState {}

impl NoteState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, _: &Note) -> Option<(Note, Option<[f32; 2]>)> {
        None
    }
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Note,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let _ = (object, link);
    let [wide, high] = setting.size;
    el().size(wide, high)
}
