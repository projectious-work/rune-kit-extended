//! `DOC-023`: the limits for images that the host gives.

use std::sync::Arc;

use rune_kit_extended::rune::image::{Image, ImageCache};
use rune_kit_extended::rune::{Cx, El};
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};

use crate::common::{light, magenta, page, picture, rest, window_of};

const SIZE: (f32, f32) = (600.0, 400.0);

struct Gallery {
    doc: DocumentState,
    image: Option<Image>,
    limits: DocumentLimits,
}

fn view(s: &Gallery, _: &mut Cx<Gallery>) -> El {
    let image = s.image.clone();
    let view: DocumentView<Gallery> = DocumentView::new()
        .limits(s.limits)
        .images(move |address| image.clone().filter(|_| address == "barn.png"));
    page(vec![rest(view.build(&s.doc, &light()))])
}

/// A magenta picture of 40 times 30 points, decoded.
fn image() -> Image {
    let cache = ImageCache::new(Arc::new(|| ()));
    let bytes = [255_u8, 0, 255, 255].repeat(40 * 30);
    let image = cache.rgba(40, 30, bytes);
    for _ in 0..5_000 {
        if image.size().is_some() {
            return image;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("the picture was not decoded");
}

/// How many magenta pixels show, and how many images with the alternative text are named.
fn shown(image: Option<Image>, limits: DocumentLimits) -> (usize, usize) {
    let mut doc = DocumentState::new("doc");
    doc.set_source("![A barn](barn.png)", &DocumentLimits::default())
        .unwrap();
    let mut rt = window_of(Gallery { doc, image, limits }, view, SIZE);
    let named = rt.find_all_by_role("image", "A barn").len();
    (magenta(&picture(&mut rt, SIZE)), named)
}

/// `DOC-023`, J3.2: an image within both limits is drawn. 40 times 30 are 1,200 pixels; one pixel or one
/// byte less in a limit makes it a placeholder with its alternative text.
#[test]
fn doc023_an_image_above_a_limit_stays_a_placeholder() {
    let image = image();
    let bytes = image.decoded_bytes();
    assert!(bytes >= 1_200 * 4, "its pixels are in memory");
    let limits = |pixels: usize, bytes: usize| DocumentLimits {
        image_pixels: pixels,
        image_bytes: bytes,
        ..Default::default()
    };
    let (drawn, named) = shown(Some(image.clone()), limits(1_200, bytes));
    assert!(drawn > 500, "an image at both limits is drawn");
    assert_eq!(named, 1);
    for limits in [limits(1_199, bytes), limits(1_200, bytes - 1)] {
        assert_eq!(shown(Some(image.clone()), limits), (0, 1));
    }
}

/// `DOC-023`, `DOC-022`: what the resolver does not know is a placeholder.
#[test]
fn doc023_an_unknown_image_is_a_placeholder() {
    assert_eq!(shown(None, DocumentLimits::default()), (0, 1));
}
