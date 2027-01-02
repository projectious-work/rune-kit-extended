//! What a `Carousel` knows about its images.

use rune::Tx;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::viewers::{Carousel, CarouselLink};

/// What an image is among the things with an identity.
const KIND: &str = "image";

/// The images of a `Carousel` for a `MarkLayer`: a mark remembers the image and the place on it, which
/// it keeps at every size.
#[must_use = "MarkLayer::map takes it"]
pub struct ImageMarks<S> {
    link: CarouselLink<S>,
}

impl<S: 'static> ImageMarks<S> {
    /// For this carousel, which already has its `on_shown`.
    pub fn new(carousel: &Carousel<S>) -> ImageMarks<S> {
        ImageMarks {
            link: carousel.link(),
        }
    }
}

impl<S: 'static> MarkMap<S> for ImageMarks<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let shown = self.link.image(s).map(|(item, area)| {
            MarkPart::new(MarkAnchor::item(KIND, item.id.clone()), self.link.stage())
                .area(area)
                .text(item.alt.as_str())
        });
        shown.into_iter().collect()
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Item { kind, id } if kind == KIND => Some(self.link.find(s, id).is_some()),
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        let at = match &spot.anchor {
            MarkAnchor::Item { kind, id } if kind == KIND => self.link.find(s, id),
            _ => None,
        };
        if let Some(at) = at {
            self.link.go(s, at, tx);
        }
        at.is_some()
    }
}
