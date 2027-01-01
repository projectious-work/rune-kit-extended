//! The page `chords` of the gallery without a window. It writes pictures to
//! `target/gallery/chords-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "chords",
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
    rt.state.set_page(Page::from_id("chords").unwrap());
    for _ in 0..3 {
        settle(&mut rt);
    }
    rt
}

#[test]
fn pictures() {
    let looks = [
        ("light", false, Theme::Neutral, (1200.0, 4400.0)),
        ("dark", true, Theme::Neutral, (1200.0, 4400.0)),
        ("projectious", false, Theme::Projectious, (1200.0, 4400.0)),
        (
            "projectious-dark",
            true,
            Theme::Projectious,
            (1200.0, 4400.0),
        ),
        ("phone", false, Theme::Neutral, (360.0, 8400.0)),
    ];
    for (name, dark, theme, size) in looks {
        save(&mut open(dark, theme, size), size, "chords-page", name);
    }
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap().text.clone().unwrap_or_default()
}

fn items(rt: &Runtime<Gallery>) -> Vec<String> {
    let mut names = phone::names(rt, "listitem");
    names.extend(phone::names(rt, "list-item"));
    names
}

/// The song moves to another key, and other names and strings can be chosen.
#[test]
fn a_song_moves_to_another_key() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 4400.0));
    rt.click("chord-song/higher");
    rt.click("chord-song/higher");
    settle(&mut rt);
    let said = "The chords are moved by 2 half steps.";
    assert_eq!(shown(&rt, "chord-song/said"), said);
    let line = "Oh, Shenan, D major: doah, I, G major: long to, D major: hear you";
    assert!(items(&rt).contains(&line.to_owned()), "{:#?}", items(&rt));
    rt.click("chord-song/ukulele");
    rt.click("chord-song/german");
    settle(&mut rt);
    rt.click("chord-song/lower");
    settle(&mut rt);
    let line = "Oh, Shenan, D flat major: doah, I, G flat major: long to, D flat major: hear you";
    assert!(items(&rt).contains(&line.to_owned()), "{:#?}", items(&rt));
}

/// The marked beat goes on and back.
#[test]
fn a_visitor_steps_through_the_beats() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 4400.0));
    assert_eq!(shown(&rt, "riff/said"), "No beat is marked.");
    for _ in 0..3 {
        rt.click("riff/on");
        settle(&mut rt);
    }
    rt.click("riff/back");
    settle(&mut rt);
    assert!(shown(&rt, "riff/said").starts_with("Beat 2 of "));
    assert!(items(&rt).iter().any(|l| l.contains("now")));
}

/// What the user writes is shown; what was not read is named, and a text without words leaves the last
/// song.
#[test]
fn a_song_of_the_user() {
    let mut rt = open(false, Theme::Neutral, (1200.0, 4400.0));
    assert_eq!(shown(&rt, "own-song/said"), "Everything was read.");
    write(&mut rt, "La [Em]la");
    assert_eq!(shown(&rt, "own-song/said"), "Everything was read.");
    assert!(items(&rt).contains(&"La, E minor: la".to_owned()));
    write(&mut rt, "La [Em]la\n{shine: on}");
    assert!(shown(&rt, "own-song/said").contains("shine"));
    write(&mut rt, "  ");
    assert_ne!(shown(&rt, "own-song/said"), "Everything was read.");
    assert!(items(&rt).contains(&"La, E minor: la".to_owned()));
}

/// Writes over what the field holds.
fn write(rt: &mut Runtime<Gallery>, text: &str) {
    rt.click("own-song/source/text");
    let mut all = KeyEvent::from(Key::Command('a'));
    all.mods.ctrl = true;
    rt.key(all);
    rt.paste(text);
    settle(rt);
}
