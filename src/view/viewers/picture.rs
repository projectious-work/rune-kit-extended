//! What the views of images share.

use std::fmt;

use rune::{El, Pixels, SurfaceFit, col, el};
use rune_kit::Kit;

use crate::model::base::{Id, Loadable};
use crate::view::patterns::StatePanel;

/// An image of the host with its words.
#[derive(Clone)]
#[non_exhaustive]
pub struct MediaItem {
    /// Unique among the images shown together.
    pub id: Id,
    /// What the image shows, for those who do not see it.
    pub alt: String,
    /// A sentence below the image.
    pub caption: Option<String>,
    /// The image, as soon as the host has it.
    pub image: Loadable<Pixels>,
}

/// Rune's `Pixels` have no debug output, and none of the content belongs there.
impl fmt::Debug for MediaItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MediaItem")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl MediaItem {
    /// An image that the host is still getting.
    pub fn new(id: impl Into<String>, alt: impl Into<String>) -> MediaItem {
        MediaItem {
            id: Id::new(id),
            alt: alt.into(),
            caption: None,
            image: Loadable::Loading,
        }
    }

    /// The image itself.
    #[must_use]
    pub fn image(mut self, image: Pixels) -> MediaItem {
        self.image = Loadable::Ready(image);
        self
    }

    /// Why the image cannot be shown.
    #[must_use]
    pub fn failed(mut self, reason: impl Into<String>) -> MediaItem {
        self.image = Loadable::Failed(reason.into());
        self
    }

    /// A sentence below the image.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> MediaItem {
        self.caption = Some(caption.into());
        self
    }
}

/// The whole image in the middle of a place, or how it stands with it.
pub(super) fn whole(key: &str, item: &MediaItem, kit: &Kit) -> El {
    let place = match &item.image {
        Loadable::Ready(pixels) => el()
            .role("image")
            .label(item.alt.clone())
            .pixels_fit(pixels, SurfaceFit::Fit),
        Loadable::Loading => centered(StatePanel::loading(format!("{key}/state")), kit),
        Loadable::Empty => centered(StatePanel::empty(format!("{key}/state")), kit),
        Loadable::Failed(reason) => centered(
            StatePanel::failed(format!("{key}/state"))
                .title(item.alt.clone())
                .detail(reason),
            kit,
        ),
    };
    place.w_full().h_full()
}

fn centered(panel: StatePanel, kit: &Kit) -> El {
    col()
        .items_center()
        .justify_center()
        .child(panel.build(kit))
}

/// Pixels in stripes of two colors, for the stories.
#[cfg(feature = "stories")]
pub(super) fn striped(size: [u32; 2], colors: [rune::Color; 2]) -> Pixels {
    let bytes = |c: rune::Color| {
        let [r, g, b] = [c.r, c.g, c.b].map(|v| (v.clamp(0.0, 1.0).sqrt() * 255.0) as u8);
        [r, g, b, 255]
    };
    let [a, b] = colors.map(bytes);
    let mut rgba = Vec::with_capacity((size[0] * size[1] * 4) as usize);
    for y in 0..size[1] {
        for x in 0..size[0] {
            rgba.extend(if ((x + y) / 24).is_multiple_of(2) {
                a
            } else {
                b
            });
        }
    }
    Pixels::from_rgba(size[0], size[1], rgba)
}
