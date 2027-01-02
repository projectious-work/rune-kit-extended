//! Headless tests of the page of the gallery that draws code of TikZ (`tikz-reader@v1`). They write their
//! pictures to `target/gallery/tikz-reader/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use window::{click, press_with, save, settle, type_text};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);
const DIR: &str = "tikz-reader";

fn open(dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id("tikz").unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

/// Writes this in place of the code.
fn write(rt: &mut Runtime<Gallery>, words: &str) {
    click(rt, "tikz/text/text");
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::Text("a".into()), ctrl);
    type_text(rt, words);
}

#[test]
fn every_picture_is_drawn_from_its_code() {
    for dark in [false, true] {
        let mut rt = open(dark, WIDE);
        for sample in 0..5 {
            click(&mut rt, &format!("tikz/pick/{sample}"));
            assert_eq!(
                shown(&rt, "tikz/text/status"),
                "Drawn as written",
                "{sample}"
            );
            let look = if dark { "dark" } else { "light" };
            save(&mut rt, WIDE, DIR, &format!("{sample}-{look}"));
        }
    }
}

#[test]
fn what_is_left_out_is_told_and_the_rest_drawn() {
    let mut rt = open(false, WIDE);
    write(
        &mut rt,
        r"\draw[wobbly, ->] (0,0) -- (2,1); \draw (0,0) circle (1);",
    );
    let told = shown(&rt, "tikz/text/status");
    assert!(told.contains("This option is not known here"), "{told}");
    assert!(told.contains("1"), "{told}");
    save(&mut rt, WIDE, DIR, "left-out");
    // A bracket that nothing closes leaves the last drawing.
    write(&mut rt, r"\draw (0,0 -- (1,1);");
    let told = shown(&rt, "tikz/text/status");
    assert!(told.contains("Nothing closes this bracket"), "{told}");
    click(&mut rt, "tikz/text/reset");
    assert_eq!(shown(&rt, "tikz/text/status"), "Drawn as written");
}

#[test]
fn it_works_on_a_phone() {
    let mut rt = open(false, PHONE);
    save(&mut rt, PHONE, DIR, "phone-drawing");
    for sample in 1..5 {
        // The choice is wider than the phone.
        let key = format!("tikz/pick/{sample}");
        rt.update(|_, tx| tx.scroll_into_view(&key));
        settle(&mut rt);
        click(&mut rt, &key);
        save(&mut rt, PHONE, DIR, &format!("phone-{sample}"));
    }
    // The code has the window to itself, with what can be written below it.
    click(&mut rt, "phone/aside");
    assert_eq!(shown(&rt, "tikz/text/status"), "Drawn as written");
    save(&mut rt, PHONE, DIR, "phone-code");
}
