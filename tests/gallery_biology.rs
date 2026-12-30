//! The gallery pages `alignment`, `membrane`, `phylogeny` and `pedigree`: a visitor uses them as in the
//! window, and their pictures go to `target/gallery/biology/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "biology", feature = "assistant", feature = "charts-core"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page, Theme};
use rune::{Env, Runtime};
use rune_kit_extended::view::theme_projectious::FONTS;
use window::{rect, save, settle};

const WIDE: (f32, f32) = (1200.0, 800.0);
const PHONE: (f32, f32) = (360.0, 780.0);
const PAGES: [(&str, &str); 4] = [
    ("alignment", "globins"),
    ("membrane", "pump"),
    ("phylogeny", "descent"),
    ("pedigree", "family"),
];

fn open(page: &str, dark: bool, size: (f32, f32), theme: Theme) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_theme(theme);
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.poll = Some(app::poll);
    rt.update(move |_, tx| {
        for font in FONTS {
            assert!(!tx.add_static_font(font).is_empty(), "a font loads");
        }
        let (text, code) = theme.families();
        tx.set_font_families(text, code);
    });
    for _ in 0..2 {
        settle(&mut rt);
    }
    rt
}

#[test]
fn the_pages_have_pictures_light_dark_and_on_a_phone() {
    for (page, view) in PAGES {
        for (name, dark, size, theme) in [
            ("light", false, WIDE, Theme::Neutral),
            ("dark", true, WIDE, Theme::Neutral),
            ("phone", false, PHONE, Theme::Neutral),
            ("projectious", false, WIDE, Theme::Projectious),
            ("projectious-dark", true, WIDE, Theme::Projectious),
        ] {
            let mut rt = open(page, dark, size, theme);
            let [x, _, width, height] = rect(&rt, &format!("{view}/pane"));
            assert!(x >= 0.0 && x + width <= size.0, "{page} {name}");
            assert!(height > 200.0, "{page} {name} {height}");
            save(&mut rt, size, "biology", &format!("{page}-{name}"));
        }
    }
}
