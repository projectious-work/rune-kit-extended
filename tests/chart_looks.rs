//! Pictures of every chart page of the gallery, on a desk and on a phone, light and dark, in
//! `target/gallery/chart-looks/`: what the design rules are checked on.

// Helpers of a test are test code too; this file uses only some of those for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(all(
    feature = "mobile",
    feature = "charts-special",
    feature = "charts-network",
    feature = "maps",
    feature = "planning",
    feature = "theme-projectious"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/phone.rs"]
mod phone;

use app::{Appearance, Gallery, Page, Theme};
use phone::{save, settle, with_text};
use rune::{Env, Runtime};
use rune_kit_extended::view::theme_projectious::FONTS;

/// The chart pages with the height that shows all of each.
const PAGES: [(&str, f32); 17] = [
    ("sparklines", 700.0),
    ("charts", 2400.0),
    ("live", 900.0),
    ("price", 1000.0),
    ("statistical", 2900.0),
    ("delivery", 3000.0),
    ("shares", 2700.0),
    ("compare", 3800.0),
    ("trends", 4200.0),
    ("goals-and-stages", 2400.0),
    ("distributions", 2900.0),
    ("scientific", 3000.0),
    ("ranges", 1900.0),
    ("functions", 6700.0),
    ("directions", 2200.0),
    ("chart-builder", 900.0),
    ("maps", 2600.0),
];

fn pictures(part: usize) {
    for (name, high) in PAGES.into_iter().skip(part).step_by(3) {
        for (look, dark, wide) in [
            ("desk-light", false, 1200.0),
            ("desk-dark", true, 1200.0),
            ("phone-light", false, 360.0),
            ("phone-dark", true, 360.0),
        ] {
            let mut gallery = Gallery::new();
            if dark {
                gallery.set_appearance(Appearance::Dark);
            }
            let touch = wide < 600.0;
            let size = (wide, if touch { high + 600.0 } else { high });
            let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
            with_text(&mut rt);
            rt.set_touch_controls(touch);
            settle(&mut rt);
            rt.state.set_page(Page::from_id(name).unwrap());
            for _ in 0..3 {
                settle(&mut rt);
            }
            save(&mut rt, size, "chart-looks", &format!("{name}-{look}"));
        }
    }
}

#[test]
fn pictures_1() {
    pictures(0);
}

#[test]
fn pictures_2() {
    pictures(1);
}

#[test]
fn pictures_3() {
    pictures(2);
}

/// The same with the theme of projectious.work, for the pages that show most kinds of plots.
#[test]
fn pictures_in_the_projectious_theme() {
    for (name, high) in PAGES {
        if !["charts", "compare", "statistical", "scientific"].contains(&name) {
            continue;
        }
        let mut gallery = Gallery::new();
        gallery.set_theme(Theme::Projectious);
        let mut rt = Runtime::new(gallery, app::view, (1200.0, high), Env::new(false, 2.0));
        with_text(&mut rt);
        rt.update(|_, tx| {
            for font in FONTS {
                assert!(!tx.add_static_font(font).is_empty(), "a font loads");
            }
            let (text, code) = Theme::Projectious.families();
            tx.set_font_families(text, code);
        });
        settle(&mut rt);
        rt.state.set_page(Page::from_id(name).unwrap());
        for _ in 0..3 {
            settle(&mut rt);
        }
        save(
            &mut rt,
            (1200.0, high),
            "chart-looks",
            &format!("{name}-desk-projectious"),
        );
    }
}
