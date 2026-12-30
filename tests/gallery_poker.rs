//! Planning poker on the page `canvas` of the gallery, where three colleagues play with the user. It
//! writes pictures in the theme of projectious to `target/gallery/poker-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "canvas",
    feature = "charts-core",
    feature = "planning",
    feature = "theme-projectious"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[allow(dead_code)] // Each test uses its own part.
#[path = "support/phone.rs"]
mod phone;

use app::{Appearance, Gallery, Page, Theme};
use phone::{save, settle, with_text};
use rune::{Env, Runtime};
use rune_kit_extended::view::canvas::CanvasPanel;
use rune_kit_extended::view::theme_projectious::FONTS;

fn open(dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_theme(Theme::Projectious);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    with_text(&mut rt);
    rt.update(|_, tx| {
        for font in FONTS {
            assert!(!tx.add_static_font(font).is_empty(), "a font loads");
        }
        let (text, code) = Theme::Projectious.families();
        tx.set_font_families(text, code);
    });
    rt.set_touch_controls(size.0 < 600.0);
    settle(&mut rt);
    rt.state.set_page(Page::from_id("canvas").unwrap());
    for _ in 0..3 {
        settle(&mut rt);
    }
    rt.update(|g, _| g.canvas_mut().set_panel(CanvasPanel::Poker, true));
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<Gallery>, part: &str) {
    let key = format!("canvas/poker/{part}");
    let to = key.clone();
    rt.update(move |_, tx| {
        for part in ["begin", "choose", "shown"] {
            tx.scroll_into_view_in(format!("canvas/poker/scroll/{part}"), to.clone());
        }
    });
    settle(rt);
    rt.click(&key);
    settle(rt);
}

#[test]
fn cnv369_the_colleagues_on_the_page_play_a_round() {
    for (name, dark, size) in [
        ("light", false, (1200.0, 900.0)),
        ("dark", true, (1200.0, 900.0)),
        ("phone", false, (360.0, 900.0)),
    ] {
        let mut rt = open(dark, size);
        click(&mut rt, "start");
        let round = rt.state.canvas_mut().poker().round().unwrap().clone();
        assert_eq!(round.chosen().count(), 2);
        click(&mut rt, "hand/5");
        save(&mut rt, size, "poker-page", &format!("{name}-choose"));
        click(&mut rt, "reveal");
        let round = rt.state.canvas_mut().poker().round().unwrap().clone();
        assert_eq!(round.cards().count(), 4);
        save(&mut rt, size, "poker-page", &format!("{name}-shown"));
    }
}
