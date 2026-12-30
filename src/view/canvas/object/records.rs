//! Draws a [`Records`] of a canvas.

use rune::{El, el};

use super::{ObjectLink, Setting};
use crate::model::canvas::Records;

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct RecordsState {}

impl RecordsState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, _: &Records) -> Option<(Records, Option<[f32; 2]>)> {
        None
    }
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Records,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let _ = (object, link);
    let [wide, high] = setting.size;
    el().size(wide, high)
}
