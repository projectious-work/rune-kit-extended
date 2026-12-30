//! The gallery page `working-together`, without a window (`co-editing`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![allow(dead_code, reason = "the gallery has more than this test uses")]
#![cfg(feature = "editors")]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/editor_window.rs"]
mod window;

use app::{Appearance, Gallery};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Runtime};
use window::{click, press, save, says, settle, write};

const ADDRESS: &str = "working-together";
const WIDE: (f32, f32) = (1200.0, 800.0);

fn open(dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address(ADDRESS);
    settle(&mut rt);
    rt
}

/// How often an accessible text contains these words.
fn count(rt: &mut Runtime<Gallery>, words: &str) -> usize {
    let tree = rt.accessibility_json().to_string();
    tree.matches(words).count()
}

#[test]
fn gal180_and_gal181_two_windows_write_in_one_document() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "mira-notes/text/2");
    press(&mut rt, Key::End);
    write(&mut rt, " Lunch is at noon.");
    assert!(
        count(&mut rt, "Lunch is at noon.") >= 2,
        "both windows have it"
    );
    assert!(says(&mut rt, "Mira Vale is editing"));
    save(&mut rt, "editors", "working-together-document.png", WIDE);
}

#[test]
fn gal182_what_both_did_offline_comes_together() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "together/online");
    assert!(says(&mut rt, "Window of Blue Heron, offline"));
    click(&mut rt, "heron-notes/text/2");
    press(&mut rt, Key::End);
    write(&mut rt, " Bring gloves.");
    click(&mut rt, "mira-notes/text/2");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Home);
    write(&mut rt, "Attention: ");
    assert!(
        !says(&mut rt, "Mira Vale is editing"),
        "nobody is seen offline"
    );
    save(&mut rt, "editors", "working-together-offline.png", WIDE);
    click(&mut rt, "together/online");
    let both = "Attention: The movers come on Friday at eight. Everyone packs their own desk. Bring gloves.";
    assert!(count(&mut rt, both) >= 2, "both windows have both");
}

#[test]
fn gal183_two_windows_share_a_board() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "together/board");
    assert!(says(&mut rt, "Book the movers"));
    save(&mut rt, "editors", "working-together-board.png", WIDE);
    click(&mut rt, "mira-people");
    assert!(says(&mut rt, "Show where others are"));
    save(&mut rt, "editors", "working-together-people.png", WIDE);
}

#[test]
fn gal184_a_phone_shows_one_window_at_a_time() {
    for dark in [false, true] {
        for (name, size) in [("narrow", (800.0, 700.0)), ("phone", (360.0, 740.0))] {
            let mut rt = open(dark, size);
            let shade = if dark { "dark" } else { "light" };
            save(
                &mut rt,
                "editors",
                &format!("{ADDRESS}-{shade}-{name}.png"),
                size,
            );
            let both = says(&mut rt, "Window of Blue Heron");
            assert_eq!(both, name == "narrow");
        }
    }
    let mut rt = open(true, WIDE);
    save(&mut rt, "editors", "working-together-dark.png", WIDE);
}

#[cfg(feature = "theme-projectious")]
#[test]
fn the_page_in_the_projectious_theme() {
    use app::Theme;
    for (dark, name) in [
        (false, "working-together-projectious.png"),
        (true, "working-together-projectious-dark.png"),
    ] {
        let mut rt = open(dark, WIDE);
        rt.state.set_theme(Theme::Projectious);
        rt.update(|_, tx| {
            for font in rune_kit_extended::view::theme_projectious::FONTS {
                assert!(!tx.add_static_font(font).is_empty(), "a font loads");
            }
            let (text, code) = Theme::Projectious.families();
            tx.set_font_families(text, code);
        });
        settle(&mut rt);
        click(&mut rt, "mira-notes/text/2");
        press(&mut rt, Key::End);
        write(&mut rt, " Lunch is at noon.");
        assert!(says(&mut rt, "Mira Vale is editing"));
        save(&mut rt, "editors", name, WIDE);
    }
}
