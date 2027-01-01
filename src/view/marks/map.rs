//! What a view tells about its parts.

use std::ops::Range;
use std::rc::Rc;

use rune::Tx;

use crate::model::marks::{MarkAnchor, MarkSpot};

/// Words of a text: their bytes, and their places in shares of a part.
pub type MarkWordPlaces = Rc<[(Range<usize>, [f32; 4])]>;

/// A part of a view that has an identity of its own, where it is now.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct MarkPart {
    /// What a mark on it remembers.
    pub anchor: MarkAnchor,
    /// The key of the element that shows it, or in which it is drawn.
    pub key: String,
    /// Where it is in that element: left, top, width and height in shares of its box. `None` for the
    /// whole element.
    pub area: Option<[f32; 4]>,
    /// Its text, where the element itself has none, such as that of a page that is a picture.
    pub text: Rc<str>,
    /// The words of `text`, where the element draws them as a picture.
    pub words: MarkWordPlaces,
    /// Whether it lays its text out anew at each width, so that only words have a place in it.
    pub flowing: bool,
}

impl MarkPart {
    /// A part that the element with this key shows.
    pub fn new(anchor: MarkAnchor, key: impl Into<String>) -> MarkPart {
        MarkPart {
            anchor,
            key: key.into(),
            area: None,
            text: "".into(),
            words: Rc::default(),
            flowing: false,
        }
    }

    /// Only this part of the element, in shares of its box.
    #[must_use]
    pub fn area(mut self, area: [f32; 4]) -> MarkPart {
        self.area = Some(area);
        self
    }

    /// With what stands there, as people read it.
    #[must_use]
    pub fn text(mut self, text: impl Into<Rc<str>>) -> MarkPart {
        self.text = text.into();
        self
    }

    /// With a text whose words have these places, in shares of the part.
    #[must_use]
    pub fn words(mut self, text: impl Into<Rc<str>>, words: impl Into<MarkWordPlaces>) -> MarkPart {
        self.text = text.into();
        self.words = words.into();
        self
    }

    /// Lays its text out anew at each width, such as the text of a page without the page. Then marks
    /// are on its words only, because the same place means something else at another width.
    #[must_use]
    pub fn flowing(mut self) -> MarkPart {
        self.flowing = true;
        self
    }
}

impl std::fmt::Debug for MarkPart {
    /// Without the key and the text, which may be confidential.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MarkPart")
            .field("anchor", &self.anchor)
            .field("words", &self.words.len())
            .finish_non_exhaustive()
    }
}

/// What a view knows about its parts. Without it a mark remembers the keys of elements, which is
/// enough where every part has a key of its own.
pub trait MarkMap<S> {
    /// The parts that show now or are near.
    fn parts(&self, s: &S) -> Vec<MarkPart>;

    /// Whether there is such a part, also where it does not show now. `None` if the view cannot say.
    fn has(&self, _s: &S, _anchor: &MarkAnchor) -> Option<bool> {
        None
    }

    /// Brings what a mark is on into view, such as another page. `false` if the view cannot.
    fn reveal(&self, _s: &mut S, _spot: &MarkSpot, _tx: &mut Tx) -> bool {
        false
    }
}
