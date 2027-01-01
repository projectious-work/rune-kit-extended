//! What a view tells about its parts.

use std::ops::Range;
use std::rc::Rc;

use rune::Tx;

use crate::model::marks::{MarkAnchor, MarkSpot, MarkWords};

use super::scene::Scene;

/// Words of a text: their bytes, and their places in shares of a part.
pub type MarkWordPlaces = Rc<[(Range<usize>, [f32; 4])]>;

/// A part of a view that has an identity of its own, where it is now.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct MarkPart {
    /// What a mark on it remembers.
    pub anchor: MarkAnchor,
    /// The key of the element that shows it, or in which it is drawn. More than one are keys of
    /// elements inside each other, such as those of a table, a row and a cell.
    pub keys: Vec<String>,
    /// Where it is in that element: left, top, width and height in shares of its box. `None` for the
    /// whole element.
    pub area: Option<[f32; 4]>,
    /// The box that counts as the whole for places in it or near it: left, top, width and height in
    /// shares of the element. `None` for the part itself. It is as large as a unit of the data where
    /// those can be scaled, such as in a chart, so that a place stays at its data.
    pub unit: Option<[f32; 4]>,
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
            keys: vec![key.into()],
            area: None,
            unit: None,
            text: "".into(),
            words: Rc::default(),
            flowing: false,
        }
    }

    /// The element with this key inside the one from before, where a key stands in several of them.
    #[must_use]
    pub fn inside(mut self, key: impl Into<String>) -> MarkPart {
        self.keys.push(key.into());
        self
    }

    /// Only this part of the element, in shares of its box.
    #[must_use]
    pub fn area(mut self, area: [f32; 4]) -> MarkPart {
        self.area = Some(area);
        self
    }

    /// Measures places in it or near it in this box, in shares of the element. A width or height may
    /// be negative, where the data grow the other way.
    #[must_use]
    pub fn unit(mut self, unit: [f32; 4]) -> MarkPart {
        self.unit = Some(unit);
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

/// What shows of a view now.
#[derive(Debug)]
pub struct MarkShown<'a> {
    pub(super) scene: &'a Scene,
}

impl MarkShown<'_> {
    /// The keys of the elements in the one with this key, in the order in which they stand, such as
    /// those of the rows that a list shows now.
    pub fn keys_in(&self, key: &str) -> impl Iterator<Item = &str> {
        self.scene.keys_in(key)
    }
}

/// What a view knows about its parts. Without it a mark remembers the keys of elements, which is
/// enough where every part has a key of its own.
pub trait MarkMap<S> {
    /// The parts that show now or are near.
    fn parts(&self, s: &S, shown: &MarkShown<'_>) -> Vec<MarkPart>;

    /// A part that [`Self::parts`] left out, such as a row further down, with the keys and the place
    /// that it has or will have. The marks on it appear when it comes into view.
    fn part(&self, _s: &S, _anchor: &MarkAnchor) -> Option<MarkPart> {
        None
    }

    /// Whether there is such a part, also where it does not show now. `None` if the view cannot say.
    fn has(&self, _s: &S, _anchor: &MarkAnchor) -> Option<bool> {
        None
    }

    /// Whether words stand in a part that lays out its text anew, also where they do not show now.
    /// `None` if the view cannot say.
    fn has_words(&self, _s: &S, _anchor: &MarkAnchor, _words: &MarkWords) -> Option<bool> {
        None
    }

    /// The part to which a point of an element belongs, where that is not the smallest one around it,
    /// such as the country at a point of a map. The point is in shares of the element with the key.
    fn owner(&self, _s: &S, _key: &str, _at: [f32; 2]) -> Option<MarkPart> {
        None
    }

    /// Brings what a mark is on into view, such as another page. `false` if the view cannot.
    fn reveal(&self, _s: &mut S, _spot: &MarkSpot, _tx: &mut Tx) -> bool {
        false
    }
}
