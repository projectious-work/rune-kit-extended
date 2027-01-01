//! What a document view knows about its text.

use rune::Tx;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::marks::{MarkAnchor, MarkSpot, MarkWords};
use crate::view::document::DocumentState;

/// The text of a `DocumentView` for a `MarkLayer`. A mark remembers its words and not the number of a
/// paragraph, so it stays on them while the document changes around them.
#[must_use = "MarkLayer::map takes it"]
pub struct DocumentMarks<S> {
    get: fn(&S) -> &DocumentState,
}

impl<S: 'static> DocumentMarks<S> {
    /// For the document with this state.
    pub fn new(state: fn(&S) -> &DocumentState) -> DocumentMarks<S> {
        DocumentMarks { get: state }
    }

    fn block(&self, s: &S, words: &MarkWords) -> Option<usize> {
        let around = [&*words.before, &*words.quote, &*words.after];
        (self.get)(s).block_with(around, &|text| words.find(text).is_some())
    }

    fn anchor(&self, s: &S) -> MarkAnchor {
        MarkAnchor::Element((self.get)(s).text_key())
    }
}

impl<S: 'static> MarkMap<S> for DocumentMarks<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let key = (self.get)(s).text_key();
        vec![MarkPart::new(self.anchor(s), key).flowing()]
    }

    fn has_words(&self, s: &S, anchor: &MarkAnchor, words: &MarkWords) -> Option<bool> {
        (*anchor == self.anchor(s)).then(|| self.block(s, words).is_some())
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        let words = spot
            .words
            .as_ref()
            .filter(|_| spot.anchor == self.anchor(s));
        let block = words.and_then(|words| self.block(s, words));
        if let Some(block) = block {
            (self.get)(s).show_block(block, tx);
        }
        block.is_some()
    }
}
