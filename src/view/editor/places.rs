//! The places of a document that comments refer to, as an editor keeps and shows them.

use std::ops::Range;

use rune::TextHighlight;
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::editor::{BlockId, TextPlaces};
use crate::view::tokens::{EditorTokens, measures};

/// What an editor remembers of its places. `T` is the document at the last change.
#[derive(Default)]
pub(super) struct Marks<T> {
    pub(super) places: TextPlaces,
    /// The place with the caret.
    pub(super) active: Option<Id>,
    /// The document that the places fit.
    pub(super) known: Option<T>,
}

impl<T> Marks<T> {
    /// The caret came to a place, or left all of them; gives the place if it is another one.
    pub(super) fn reach(&mut self, place: Option<Id>) -> Option<Id> {
        if self.active == place {
            return None;
        }
        self.active = place;
        self.active.clone()
    }
}

/// The key of the words of a place on the screen.
pub(super) fn key(editor: &str, id: &Id) -> String {
    format!("{editor}/place/{}", id.key_part())
}

/// The places in one text, drawn behind its words. `moved` gives the bytes on the screen for those
/// of the text.
pub(super) fn highlights<T>(
    marks: &Marks<T>,
    block: Option<(BlockId, Option<(usize, usize)>)>,
    editor: &str,
    kit: &Kit,
    moved: impl Fn(&Range<usize>) -> Range<usize>,
) -> Vec<TextHighlight> {
    let tokens = kit.ext::<EditorTokens>();
    let here = marks
        .places
        .iter()
        .filter(|(_, place)| !place.is_lost() && place.block.map(|id| (id, place.cell)) == block);
    let drawn = here.map(|(id, place)| {
        let on = marks.active.as_ref() == Some(id);
        let color = if on {
            tokens.place_active
        } else {
            tokens.place
        };
        TextHighlight::new(moved(&place.range), color)
            .radius(measures(kit).shape.small)
            .key(key(editor, id))
    });
    drawn.collect()
}
