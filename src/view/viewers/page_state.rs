//! The state of a page view: which pages show, how large, and what the host was asked for.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::rc::Rc;

use rune::{Pixels, TextEdit};

use crate::model::base::{Applied, Loadable, ModelError, RequestId};
use crate::model::viewers::{PageDocument, PageMatch, PageZoom, SHARES};
use crate::view::patterns::Fold;

/// The pages before and after those in view that are asked for with them.
const AHEAD: usize = 1;
/// The pages around those in view that are kept.
const KEPT: usize = 6;
/// The most pixels of the picture of one page.
const PIXELS: u64 = 40_000_000;
/// The most pixels of all pictures together. The pages in view stay in any case.
const ALL_PIXELS: u64 = 160_000_000;
/// The longest text of one page, in bytes.
const TEXT: usize = 200_000;
/// The most words of one page that have a place.
const WORDS: usize = 20_000;
/// How much sharper a page must have to become before it is asked for again.
const SHARPER: f32 = 1.2;
/// The longest search text that goes to the host, in letters.
const QUERY: usize = 1_000;

/// A page as the host drew it.
#[derive(Clone)]
#[non_exhaustive]
pub struct PageContent {
    /// The picture of the whole page.
    pub picture: Pixels,
    /// Its text in reading order, for those who do not see the picture. Empty if it has none.
    pub text: String,
    /// The text with the places of its words.
    words: PageWords,
}

/// A text, its words in bytes, and where they are on the page.
type PageWords = (Rc<str>, Rc<[(Range<usize>, [f32; 4])]>);

impl PageContent {
    /// A page with its picture and its text.
    pub fn new(picture: Pixels, text: impl Into<String>) -> PageContent {
        PageContent {
            picture,
            text: text.into(),
            words: ("".into(), Rc::default()),
        }
    }

    /// Says where the words of the text are on the page: the bytes of each word, and its left, top,
    /// width and height in shares of the page. So a user can choose them with a `MarkLayer`. The
    /// words come in the order of the text.
    #[must_use]
    pub fn with_words(mut self, words: Vec<(Range<usize>, [f32; 4])>) -> PageContent {
        self.words = (self.text.as_str().into(), words.into());
        self
    }

    /// The text and the places of its words.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn worded(&self) -> PageWords {
        self.words.clone()
    }

    fn check_words(&self) -> Result<(), ModelError> {
        let (text, words) = &self.words;
        if words.len() > WORDS {
            return Err(ModelError::LimitExceeded {
                limit: "page_words",
            });
        }
        let mut from = 0;
        for (index, (range, area)) in words.iter().enumerate() {
            if range.start < from || range.is_empty() || text.get(range.clone()).is_none() {
                return Err(ModelError::OutOfOrder { index });
            }
            if area.iter().any(|side| !side.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
            from = range.end;
        }
        Ok(())
    }
}

/// The debug output holds nothing of the page.
impl fmt::Debug for PageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageContent").finish_non_exhaustive()
    }
}

/// What the page view needs from the host.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum PageViewEvent {
    /// Draw these pages. Answer for each with [`PageViewState::set_page`]. A page that is asked
    /// for again under a later request need not be drawn for the earlier one.
    PagesNeeded {
        /// The request to answer.
        request: RequestId,
        /// The places of the pages, from 0.
        pages: Vec<usize>,
        /// Pixels for each point of the size of a page.
        scale: f32,
    },
    /// Search the document. Answer with [`PageViewState::set_matches`].
    Search {
        /// The request to answer.
        request: RequestId,
        /// What the user typed.
        text: String,
    },
}

/// The debug output does not hold what the user searches.
impl fmt::Debug for PageViewEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageViewEvent::PagesNeeded {
                request,
                pages,
                scale,
            } => f
                .debug_struct("PagesNeeded")
                .field("request", request)
                .field("pages", pages)
                .field("scale", scale)
                .finish(),
            PageViewEvent::Search { request, .. } => f
                .debug_struct("Search")
                .field("request", request)
                .finish_non_exhaustive(),
        }
    }
}

/// The most areas of a place.
const PLACES: usize = 200;

/// One page that was asked for.
#[derive(Clone)]
struct Slot {
    asked: RequestId,
    scale: f32,
    content: Loadable<PageContent>,
}

/// The matches of a search.
#[derive(Clone, Default)]
pub(super) enum Found {
    /// Nothing was searched.
    #[default]
    Nothing,
    Searching(RequestId),
    Matches {
        all: Vec<PageMatch>,
        at: usize,
    },
}

/// The document that shows and how. The host keeps it.
#[derive(Clone)]
pub struct PageViewState {
    document: PageDocument,
    slots: BTreeMap<usize, Slot>,
    last: u64,
    zoom: PageZoom,
    page: usize,
    pub(super) shown: Range<usize>,
    /// The size of the window on the pages, and how far it is scrolled down.
    pub(super) window: [f32; 2],
    pub(super) offset: f64,
    /// The pixels for each point of the screen.
    pub(super) density: f32,
    /// The room around and between pages, as the design has it.
    pub(super) gap: f32,
    pub(super) text_only: bool,
    pub(super) go_to: TextEdit,
    pub(super) wrong_page: bool,
    pub(super) search: TextEdit,
    pub(super) found: Found,
    /// The search whose first match is to come into view.
    pub(super) arrived: Option<RequestId>,
    /// A place that the host shows, and whether it is still to come into view.
    pub(super) place: Option<(usize, Vec<[f32; 4]>)>,
    pub(super) places: u64,
    pub(super) goes: bool,
    /// Whether the search shows in a narrow view.
    pub(super) finding: bool,
    /// The buttons of a narrow view.
    pub(super) tools: Fold,
}

impl fmt::Debug for PageViewState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageViewState")
            .field("pages", &self.document.pages().len())
            .field("page", &self.page)
            .field("zoom", &self.zoom)
            .finish_non_exhaustive()
    }
}

impl PageViewState {
    /// The state for a document, at its first page.
    pub fn new(document: PageDocument) -> PageViewState {
        PageViewState {
            document,
            slots: BTreeMap::new(),
            last: 0,
            zoom: PageZoom::default(),
            page: 0,
            shown: 0..1,
            window: [0.0; 2],
            offset: 0.0,
            density: 1.0,
            gap: 0.0,
            text_only: false,
            go_to: TextEdit::default(),
            wrong_page: false,
            search: TextEdit::default(),
            found: Found::Nothing,
            arrived: None,
            place: None,
            places: 0,
            goes: false,
            finding: false,
            tools: Fold::default(),
        }
    }

    /// Brings a place into view and shows it, such as what a line of the source made: areas of a page,
    /// each with its left and top edge, its width and its height in shares of the page. It stays until
    /// [`Self::hide_place`]. Pages that are not there and areas that are no numbers show nothing.
    pub fn show_place(&mut self, page: usize, mut areas: Vec<[f32; 4]>) {
        areas.retain(|area| area.iter().all(|v| v.is_finite()));
        areas.truncate(PLACES);
        if page < self.document.pages().len() {
            self.place = Some((page, areas));
            self.places += 1;
            self.goes = true;
        }
    }

    /// Takes the place away that [`Self::show_place`] shows.
    pub fn hide_place(&mut self) {
        self.place = None;
        self.goes = false;
    }

    /// The document.
    pub fn document(&self) -> &PageDocument {
        &self.document
    }

    /// The place of the current page, from 0.
    pub fn page(&self) -> usize {
        self.page
    }

    /// How large the pages show.
    pub fn zoom(&self) -> PageZoom {
        self.zoom
    }

    /// Whether the text of the current page shows instead of the pages.
    pub fn text_only(&self) -> bool {
        self.text_only
    }

    /// Shows the text of the current page instead of the pages, or the pages again.
    pub fn set_text_only(&mut self, on: bool) {
        self.text_only = on;
    }

    /// The pages that were asked for, with their content if it is there.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn near(&self) -> impl Iterator<Item = (usize, Option<&PageContent>)> {
        self.slots.iter().map(|(page, slot)| match &slot.content {
            Loadable::Ready(content) => (*page, Some(content)),
            _ => (*page, None),
        })
    }

    /// The content of a page as far as it is there.
    pub(super) fn content(&self, page: usize) -> Option<&Loadable<PageContent>> {
        self.slots.get(&page).map(|slot| &slot.content)
    }

    fn request(&mut self) -> RequestId {
        self.last += 1;
        RequestId(self.last)
    }

    /// The answer to [`PageViewEvent::PagesNeeded`] for one of its pages.
    ///
    /// # Errors
    ///
    /// A picture of more than 40 million pixels, a text of more than 200,000 bytes, more than 20,000
    /// words with a place, or words that are not in the text in their order. The page shows as if it
    /// were still on its way.
    pub fn set_page(
        &mut self,
        request: RequestId,
        page: usize,
        content: Loadable<PageContent>,
    ) -> Result<Applied, ModelError> {
        let Some(slot) = self.slots.get_mut(&page).filter(|s| s.asked == request) else {
            return Ok(Applied::Stale);
        };
        if let Loadable::Ready(content) = &content {
            let (w, h) = content.picture.size();
            if u64::from(w) * u64::from(h) > PIXELS {
                return Err(ModelError::LimitExceeded {
                    limit: "page_pixels",
                });
            }
            if content.text.len() > TEXT {
                return Err(ModelError::LimitExceeded { limit: "page_text" });
            }
            content.check_words()?;
        }
        slot.content = content;
        self.make_room(ALL_PIXELS);
        Ok(Applied::Accepted)
    }

    /// Forgets the pages farthest from those in view until all pictures together have at most
    /// `most` pixels.
    fn make_room(&mut self, most: u64) {
        let pixels = |slot: &Slot| match &slot.content {
            Loadable::Ready(content) => {
                let (w, h) = content.picture.size();
                u64::from(w) * u64::from(h)
            }
            _ => 0,
        };
        let shown = self.shown.clone();
        let away = |page: usize| {
            let before = shown.start.saturating_sub(page);
            before.max((page + 1).saturating_sub(shown.end))
        };
        let mut all: u64 = self.slots.values().map(pixels).sum();
        while all > most {
            let far = self.slots.iter().filter(|(page, slot)| {
                // Loading pages hold nothing yet.
                away(**page) > 0 && pixels(slot) > 0
            });
            let Some((page, slot)) = far.max_by_key(|(page, _)| away(**page)) else {
                return;
            };
            let page = *page;
            all -= pixels(slot);
            self.slots.remove(&page);
        }
    }

    /// The answer to [`PageViewEvent::Search`].
    ///
    /// # Errors
    ///
    /// More than 10,000 matches, or a place that is not finite.
    pub fn set_matches(
        &mut self,
        request: RequestId,
        matches: Vec<PageMatch>,
    ) -> Result<Applied, ModelError> {
        if !matches!(self.found, Found::Searching(open) if open == request) {
            return Ok(Applied::Stale);
        }
        let all = self.document.matches(matches)?;
        // The search goes on from where the user reads.
        let at = all.partition_point(|m| m.page < self.page);
        let at = if at == all.len() { 0 } else { at };
        self.arrived = (!all.is_empty()).then_some(request);
        self.found = Found::Matches { all, at };
        Ok(Applied::Accepted)
    }

    /// The share at which the pages show now.
    pub fn share(&self) -> f32 {
        let [w, h] = self.window;
        let room = [w - 2.0 * self.gap, h - 2.0 * self.gap];
        self.document.share(self.zoom, self.page, room)
    }

    /// Where the window has to scroll to for a page.
    pub(super) fn place(&self, page: usize) -> f64 {
        self.document.top(page, self.share(), self.gap)
    }

    /// Changes the size, and gives the new scroll offset that keeps the same line at the top.
    pub(super) fn zoom_to(&mut self, zoom: PageZoom) -> f64 {
        let (before, page) = (self.share(), self.page);
        let into = (self.offset - self.document.top(page, before, self.gap)) / f64::from(before);
        self.zoom = zoom;
        let after = self.share();
        self.document.top(page, after, self.gap) + into.max(0.0) * f64::from(after)
    }

    /// The next smaller or larger size.
    pub(super) fn step_zoom(&self, larger: bool) -> PageZoom {
        // Steps that double after four of them, so that each looks alike.
        let step = 2.0_f32.powf(0.25);
        let at = (self.share().log2() * 4.0).round() / 4.0;
        let base = 2.0_f32.powf(at);
        let next = if larger { base * step } else { base / step };
        PageZoom::Share(next.clamp(SHARES[0], SHARES[1]))
    }

    /// Takes over what the window shows. `true` if the view must run again.
    pub(super) fn scrolled(&mut self, offset: f64, window: [f32; 2], density: f32) -> bool {
        let resized = self.window != window || self.density != density;
        self.window = window;
        self.density = density;
        self.offset = offset;
        let share = self.share();
        let shown = self.document.visible(offset, window[1], share, self.gap);
        // The page that has the line at a third of the height is the one that is read.
        let page = self
            .document
            .at(offset + f64::from(window[1]) / 3.0, share, self.gap);
        // At either end the first and the last page count, even if they are short.
        let page = if offset <= 0.5 { 0 } else { page };
        let changed = resized || shown != self.shown || page != self.page;
        self.shown = shown;
        self.page = page;
        changed
    }

    /// Goes to a page without scrolling, for the text.
    pub(super) fn turn_to(&mut self, page: usize) {
        self.page = page.min(self.document.pages().len() - 1);
        if self.text_only {
            self.shown = self.page..self.page + 1;
        }
    }

    /// Asks for the pages in view that are not there or not sharp enough, and forgets those far
    /// away.
    pub(super) fn need(&mut self) -> Option<PageViewEvent> {
        let count = self.document.pages().len();
        let kept = self.shown.start.saturating_sub(KEPT)..(self.shown.end + KEPT).min(count);
        self.slots.retain(|page, _| kept.contains(page));
        if self.window[0] <= 0.0 {
            return None;
        }
        let scale = self.share() * self.density;
        let near = self.shown.start.saturating_sub(AHEAD)..(self.shown.end + AHEAD).min(count);
        let sharp = |slot: &Slot| scale <= slot.scale * SHARPER;
        let missing = |page: &usize| !self.slots.get(page).is_some_and(sharp);
        let pages: Vec<usize> = near.filter(missing).collect();
        self.ask(pages, scale)
    }

    /// Whether pages in view have to be asked for.
    pub(super) fn is_needy(&self) -> bool {
        let scale = self.share() * self.density;
        let sharp = |slot: &Slot| scale <= slot.scale * SHARPER;
        self.window[0] > 0.0
            && self
                .shown
                .clone()
                .any(|page| !self.slots.get(&page).is_some_and(sharp))
    }

    /// Asks for one page again.
    pub(super) fn again(&mut self, page: usize) -> Option<PageViewEvent> {
        self.slots.remove(&page);
        self.ask(vec![page], self.share() * self.density)
    }

    fn ask(&mut self, pages: Vec<usize>, scale: f32) -> Option<PageViewEvent> {
        if pages.is_empty() {
            return None;
        }
        let request = self.request();
        // One page of the largest allowed size must stay below the limit of pixels.
        let area = |page: &usize| {
            let size = self.document.pages().get(*page);
            size.map_or(1.0, |size| size.width * size.height)
        };
        let largest = pages.iter().map(area).fold(1.0, f32::max);
        let allowed = (PIXELS as f32 * 0.9 / largest).sqrt();
        let drawn = scale.min(allowed);
        for page in &pages {
            let old = self.slots.remove(page).map(|slot| slot.content);
            // A page that is there keeps showing until the sharper one comes.
            let content = match old {
                Some(Loadable::Ready(content)) => Loadable::Ready(content),
                _ => Loadable::Loading,
            };
            let slot = Slot {
                asked: request,
                scale,
                content,
            };
            self.slots.insert(*page, slot);
        }
        Some(PageViewEvent::PagesNeeded {
            request,
            pages,
            scale: drawn,
        })
    }

    /// Searches what the user typed, or goes on to the next match of the same text.
    pub(super) fn start_search(&mut self) -> Option<PageViewEvent> {
        let text: String = self.search.text.trim().chars().take(QUERY).collect();
        if text.is_empty() {
            self.found = Found::Nothing;
            return None;
        }
        let request = self.request();
        self.found = Found::Searching(request);
        Some(PageViewEvent::Search { request, text })
    }

    /// Goes to the next match or the one before.
    pub(super) fn step_match(&mut self, back: bool) {
        if let Found::Matches { all, at } = &mut self.found
            && !all.is_empty()
        {
            let by = if back { all.len() - 1 } else { 1 };
            *at = (*at + by) % all.len();
        }
    }

    /// The match where the search stands.
    pub(super) fn current_match(&self) -> Option<PageMatch> {
        match &self.found {
            Found::Matches { all, at } => all.get(*at).copied(),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::viewers::PageSize;

    #[test]
    fn pgv030_all_pictures_together_have_a_limit() {
        let document = PageDocument::new(vec![PageSize::new(10.0, 10.0); 9]).unwrap();
        let mut state = PageViewState::new(document);
        state.shown = 3..5;
        let request = state.request();
        for page in 0..9 {
            let picture = Pixels::from_rgba(10, 10, vec![255; 400]);
            let content = Loadable::Ready(PageContent::new(picture, ""));
            let slot = Slot {
                asked: request,
                scale: 1.0,
                content,
            };
            state.slots.insert(page, slot);
        }
        state.make_room(400);
        assert_eq!(
            state.slots.keys().copied().collect::<Vec<_>>(),
            [2, 3, 4, 5]
        );
        state.make_room(1);
        let left: Vec<usize> = state.slots.keys().copied().collect();
        assert_eq!(left, [3, 4], "the pages in view stay");
    }

    #[test]
    fn words_have_to_be_in_the_text_in_their_order() {
        let check = |words: Vec<(Range<usize>, [f32; 4])>| {
            let picture = Pixels::from_rgba(1, 1, vec![255; 4]);
            PageContent::new(picture, "äb cd")
                .with_words(words)
                .check_words()
        };
        let area = [0.1; 4];
        assert!(check(vec![(0..3, area), (4..6, area)]).is_ok());
        // Within a letter, backwards, empty, and behind the end.
        let wrong: [&[[usize; 2]]; 4] = [&[[1, 3]], &[[4, 6], [0, 3]], &[[3, 3]], &[[4, 7]]];
        for words in wrong {
            let words = words.iter().map(|[a, b]| (*a..*b, area)).collect();
            assert!(matches!(check(words), Err(ModelError::OutOfOrder { .. })));
        }
        let endless = check(vec![(0..3, [f32::NAN; 4])]);
        assert!(matches!(endless, Err(ModelError::NonFinite { index: 0 })));
        let many = check(vec![(0..3, area); WORDS + 1]);
        assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
    }
}
