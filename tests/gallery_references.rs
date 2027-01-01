//! The page `references` of the gallery without a window. It writes pictures to
//! `target/gallery/references-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "math",
    feature = "document-view",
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
    rt.state.set_page(Page::from_id("references").unwrap());
    for _ in 0..3 {
        settle(&mut rt);
    }
    rt
}

#[test]
fn pictures() {
    let looks = [
        ("light", false, Theme::Neutral, (1200.0, 2400.0)),
        ("dark", true, Theme::Neutral, (1200.0, 2400.0)),
        ("projectious", false, Theme::Projectious, (1200.0, 2400.0)),
        (
            "projectious-dark",
            true,
            Theme::Projectious,
            (1200.0, 2400.0),
        ),
        ("phone", false, Theme::Neutral, (360.0, 4000.0)),
    ];
    for (name, dark, theme, size) in looks {
        save(&mut open(dark, theme, size), size, "references-page", name);
    }
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap().text.clone().unwrap_or_default()
}

/// Writes over what the field holds.
fn write(rt: &mut Runtime<Gallery>, text: &str) {
    rt.click("own-references/source/text");
    let mut all = KeyEvent::from(Key::Command('a'));
    all.mods.ctrl = true;
    rt.key(all);
    rt.paste(text);
    settle(rt);
}

/// A switch changes the numbers, and with them every reference.
#[test]
fn the_rules_of_the_paper_change_its_numbers() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 2400.0));
    let links = |rt: &Runtime<Gallery>| phone::names(rt, "link");
    assert!(links(&rt).contains(&"Figure\u{a0}1".to_owned()));
    for key in ["headings", "by-section", "together"] {
        rt.click(&format!("cited-paper/{key}"));
        settle(&mut rt);
    }
    let links = links(&rt);
    assert!(links.contains(&"Figure\u{a0}1.1".to_owned()), "{links:?}");
    assert!(links.contains(&"Theorem\u{a0}1.2".to_owned()), "{links:?}");
}

/// What the user writes is numbered, and a label without a target is named.
#[test]
fn a_document_of_the_user() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 2400.0));
    let said = "own-references/source/status";
    assert!(shown(&rt, said).ends_with("Nothing has this label."));
    write(&mut rt, "> [!lemma] {#lem:a}\n> So it is.\n\nBy @lem:a.");
    assert_eq!(shown(&rt, said), "Drawn as written");
    assert_eq!(shown(&rt, "own-references/said"), "Parts with a label: 1");
    write(&mut rt, "## A {#sec:a}\n\n## B {#sec:a}");
    assert!(shown(&rt, said).contains("twice"), "{}", shown(&rt, said));
}
