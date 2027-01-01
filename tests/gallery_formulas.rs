//! The page `formulas` of the gallery without a window. It writes pictures to
//! `target/gallery/formulas-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "math",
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
use rune::{Env, Key, KeyEvent, Runtime};
use rune_kit_extended::view::theme_projectious::FONTS;

fn open(dark: bool, theme: Theme, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_theme(theme);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    with_text(&mut rt);
    if theme == Theme::Projectious {
        rt.update(|_, tx| {
            for font in FONTS {
                assert!(!tx.add_static_font(font).is_empty(), "a font loads");
            }
            let (text, code) = theme.families();
            tx.set_font_families(text, code);
        });
    }
    rt.set_touch_controls(size.0 < 600.0);
    settle(&mut rt);
    rt.state.set_page(Page::from_id("formulas").unwrap());
    for _ in 0..3 {
        settle(&mut rt);
    }
    rt
}

#[test]
fn pictures() {
    let looks = [
        ("light", false, Theme::Neutral, (1200.0, 3600.0)),
        ("dark", true, Theme::Neutral, (1200.0, 3600.0)),
        ("projectious", false, Theme::Projectious, (1200.0, 3600.0)),
        (
            "projectious-dark",
            true,
            Theme::Projectious,
            (1200.0, 3600.0),
        ),
        ("phone", false, Theme::Neutral, (360.0, 6900.0)),
    ];
    for (name, dark, theme, size) in looks {
        save(&mut open(dark, theme, size), size, "formulas-page", name);
    }
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap().text.clone().unwrap_or_default()
}

/// Writes over what the field holds.
fn write(rt: &mut Runtime<Gallery>, text: &str) {
    rt.click("formulas/source/text");
    let mut all = KeyEvent::from(Key::Command('a'));
    all.mods.ctrl = true;
    rt.key(all);
    rt.paste(text);
    settle(rt);
}

/// What the user writes is shown and said; a mistake is named, and the last formula stays.
#[test]
fn a_formula_of_the_user() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 3600.0));
    assert!(shown(&rt, "formulas/said").ends_with("equals 0"));
    write(&mut rt, r"\sqrt{2}");
    assert_eq!(shown(&rt, "formulas/said"), "square root of 2");
    write(&mut rt, r"\sqrt{2");
    assert!(shown(&rt, "formulas/source/status").contains("A brace has no partner."));
    let all = rt.elements();
    let formula = all
        .iter()
        .find(|e| e.key.as_deref() == Some("formulas/own"));
    assert_eq!(formula.unwrap().label.as_deref(), Some("square root of 2"));
}
