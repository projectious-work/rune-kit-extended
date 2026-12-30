//! Draws a [`Table`] of a canvas.

use rune::{El, el};

use super::{ObjectLink, Setting};
use crate::model::canvas::Table;

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct TableState {}

impl TableState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, _: &Table) -> Option<(Table, Option<[f32; 2]>)> {
        None
    }
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Table,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let _ = (object, link);
    let [wide, high] = setting.size;
    el().size(wide, high)
}
