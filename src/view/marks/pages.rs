//! What a `PageView` knows about its pages.

use rune::Tx;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::viewers::{PageContent, PageLink, PageView};

/// The pages of a `PageView` for a `MarkLayer`: a mark remembers its page, and its words or its place
/// on it. The words need `PageContent::with_words`. On a page without them, such as a scan, a mark is
/// on the place that the user draws around.
#[must_use = "MarkLayer::map takes it"]
pub struct PageMarks<S> {
    link: PageLink<S>,
}

impl<S: 'static> PageMarks<S> {
    /// For this view, which already has its `on_event`.
    pub fn new(view: &PageView<S>) -> PageMarks<S> {
        PageMarks { link: view.link() }
    }
}

impl<S: 'static> MarkMap<S> for PageMarks<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let state = (self.link.get)(s);
        if state.text_only() {
            let page = state.page();
            let part = MarkPart::new(MarkAnchor::Page(page), self.link.article(page));
            return vec![part.flowing()];
        }
        let part = |(page, content): (usize, Option<&PageContent>)| {
            let part = MarkPart::new(MarkAnchor::Page(page), self.link.paper(page));
            let worded = content.map(|content| content.worded());
            match worded.filter(|(_, words)| !words.is_empty()) {
                Some((text, words)) => part.words(text, words),
                None => part,
            }
        };
        state.near().map(part).collect()
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Page(page) => Some(*page < (self.link.get)(s).document().pages().len()),
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        let MarkAnchor::Page(page) = spot.anchor else {
            return false;
        };
        let top = spot.areas.first().map_or(0.0, |area| area[1]);
        self.link.show(s, page, top, tx);
        true
    }
}
