//! The page `algorithms` of the gallery without a window. It writes pictures to
//! `target/gallery/algorithms-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "algorithms",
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
    rt.state.set_page(Page::from_id("algorithms").unwrap());
    for _ in 0..3 {
        settle(&mut rt);
    }
    rt
}

#[test]
fn pictures() {
    let looks = [
        ("light", false, Theme::Neutral, (1200.0, 3200.0)),
        ("dark", true, Theme::Neutral, (1200.0, 3200.0)),
        ("projectious", false, Theme::Projectious, (1200.0, 3200.0)),
        (
            "projectious-dark",
            true,
            Theme::Projectious,
            (1200.0, 3200.0),
        ),
        ("phone", false, Theme::Neutral, (360.0, 5200.0)),
    ];
    for (name, dark, theme, size) in looks {
        save(&mut open(dark, theme, size), size, "algorithms-page", name);
    }
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap().text.clone().unwrap_or_default()
}

/// Every step of the walk marks another line and says what happens; the last one gives the result.
#[test]
fn a_visitor_walks_through_the_algorithm() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 3200.0));
    let steps = |rt: &mut Runtime<Gallery>, count: usize| {
        for _ in 0..count {
            rt.click("algorithm-walk/on");
            settle(rt);
        }
    };
    assert_eq!(
        shown(&rt, "algorithm-walk/said"),
        "a = 48, b = 18: b is not 0, so the block runs."
    );
    steps(&mut rt, 1);
    assert!(marked(&rt)[0].starts_with("Line 2, level 1, current line"));
    steps(&mut rt, 20);
    assert_eq!(
        shown(&rt, "algorithm-walk/said"),
        "The greatest common divisor of 48 and 18 is 6."
    );
    assert_eq!(marked(&rt), ["Line 6, current line, return a"]);
    rt.click("algorithm-walk/again");
    settle(&mut rt);
    assert!(marked(&rt)[0].starts_with("Line 1, current line, while b"));
}

/// The lines that are marked.
fn marked(rt: &Runtime<Gallery>) -> Vec<String> {
    let mut names = phone::names(rt, "listitem");
    names.extend(phone::names(rt, "list-item"));
    names.retain(|name| name.contains("current line"));
    names
}

/// What the user writes is shown; a mistake is named with its line, and the last algorithm stays.
#[test]
fn an_algorithm_of_the_user() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 3200.0));
    assert_eq!(
        shown(&rt, "own-algorithm/source/status"),
        "Drawn as written"
    );
    write(&mut rt, "\\Loop\n\\State wait\n\\EndLoop");
    assert_eq!(
        shown(&rt, "own-algorithm/source/status"),
        "Drawn as written"
    );
    let lines = |rt: &Runtime<Gallery>| {
        let mut names = phone::names(rt, "listitem");
        names.extend(phone::names(rt, "list-item"));
        names
    };
    assert!(lines(&rt).contains(&"Line 2, level 1, wait".to_owned()));
    write(&mut rt, "\\State a\n\\EndLoop");
    assert!(shown(&rt, "own-algorithm/source/status").starts_with("Line 2, "));
    assert!(lines(&rt).contains(&"Line 2, level 1, wait".to_owned()));
}

/// Writes over what the field holds.
fn write(rt: &mut Runtime<Gallery>, text: &str) {
    rt.click("own-algorithm/source/text");
    let mut all = KeyEvent::from(Key::Command('a'));
    all.mods.ctrl = true;
    rt.key(all);
    rt.paste(text);
    settle(rt);
}
