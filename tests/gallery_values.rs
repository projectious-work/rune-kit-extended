//! Headless tests of the tables beside the charts of the gallery (`edit-beside@v1`): core, statistical,
//! price and delivery charts and sparklines. They write their pictures to `target/gallery/values/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Runtime};
use window::{click, press, rect, save, settle, type_text};

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

/// The pages and how high they are.
const PAGES: [(&str, f32, f32); 5] = [
    ("sparklines", 800.0, 1_100.0),
    ("charts", 2_700.0, 4_400.0),
    ("price", 900.0, 1_500.0),
    ("statistical", 3_300.0, 5_400.0),
    ("delivery", 3_500.0, 6_000.0),
];

fn pictures(at: usize) {
    let (page, wide, narrow) = PAGES[at];
    for (dark, size, name) in [
        (false, (1_300.0, wide), "light"),
        (true, (1_300.0, wide), "dark"),
        (false, (360.0, narrow), "phone"),
    ] {
        let mut rt = open(page, dark, size);
        save(&mut rt, size, "values", &format!("{page}-{name}"));
    }
}

#[test]
fn pictures_of_the_sparklines_and_the_prices() {
    pictures(0);
    pictures(2);
}

#[test]
fn pictures_of_the_core_charts() {
    pictures(1);
}

#[test]
fn pictures_of_the_statistical_charts() {
    pictures(3);
}

#[test]
fn pictures_of_the_delivery_charts() {
    pictures(4);
}
