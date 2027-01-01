//! What a view tells about its parts.

use std::ops::Range;

use rune::Tx;

use crate::model::marks::MarkAnchor;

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
    pub text: String,
    /// The words of `text`: their bytes, and their places in shares of the part.
    pub words: Vec<(Range<usize>, [f32; 4])>,
}

impl MarkPart {
    /// A part that the element with this key shows.
    pub fn new(anchor: MarkAnchor, key: impl Into<String>) -> MarkPart {
        MarkPart {
            anchor,
            key: key.into(),
            area: None,
            text: String::new(),
            words: Vec::new(),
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
    pub fn text(mut self, text: impl Into<String>) -> MarkPart {
        self.text = text.into();
        self
    }

    /// With a text whose words have these places, in shares of the part.
    #[must_use]
    pub fn words(
        mut self,
        text: impl Into<String>,
        words: Vec<(Range<usize>, [f32; 4])>,
    ) -> MarkPart {
        self.text = text.into();
        self.words = words;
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

    /// Brings a part into view, such as another page. `false` if the view cannot.
    fn reveal(&self, _s: &mut S, _anchor: &MarkAnchor, _tx: &mut Tx) -> bool {
        false
    }
}
