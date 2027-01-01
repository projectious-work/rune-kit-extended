//! The pages `marks` and `latex`, by pointer and keyboard, and their pictures in light, dark and at
//! the width of a phone in `target/gallery/marks-pages/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "marks",
    feature = "latex"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery};
use rune::{Env, Key, Runtime};
use window::{click, press, save, settle};

const WIDE: (f32, f32) = (1280.0, 820.0);
const PHONE: (f32, f32) = (390.0, 844.0);

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.poll = Some(app::poll);
    rt.state.open_address(page);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn said(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn pictures() {
    for (name, dark, size) in [
        ("light", false, WIDE),
        ("dark", true, WIDE),
        ("phone", false, PHONE),
    ] {
        let mut rt = open("latex", dark, size);
        save(&mut rt, size, "marks-pages", &format!("latex-{name}"));
        let mut rt = open("marks", dark, size);
        for thing in ["page", "chart", "note"] {
            click(&mut rt, &format!("marks/choice/{thing}"));
            settle(&mut rt);
            save(
                &mut rt,
                size,
                "marks-pages",
                &format!("marks-{thing}-{name}"),
            );
        }
    }
}

/// `LTX`: the mistake shows at its line, and without it LaTeX has nothing to say.
#[test]
fn the_mistake_is_mended_and_built_again() {
    let mut rt = open("latex", false, WIDE);
    assert!(said(&rt).contains("Undefined control sequence"));
    click(&mut rt, "latex/editor/problem/0");
    save(&mut rt, WIDE, "marks-pages", "latex-line");
    // `seconds}.` and the letters before it stay; the last letter of the command goes.
    let back = "{20.1 seconds}.".len();
    // The line takes two rows.
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    for _ in 0..back {
        press(&mut rt, Key::Left);
    }
    press(&mut rt, Key::Backspace);
    click(&mut rt, "latex/editor/build");
    settle(&mut rt);
    save(&mut rt, WIDE, "marks-pages", "latex-mended");
    let words = said(&rt);
    assert!(!words.contains("Undefined control sequence"));
    assert!(!words.contains("never given to LaTeX"));
}

/// `MRK`: a mark follows its words, and one whose words are gone says so.
#[test]
fn a_changed_text_keeps_one_mark_and_loses_the_other() {
    let mut rt = open("marks", false, WIDE);
    click(&mut rt, "marks/choice/note");
    click(&mut rt, "marks/note/tools/list");
    save(&mut rt, WIDE, "marks-pages", "marks-note-list");
    assert!(!said(&rt).contains("no longer there"));
    click(&mut rt, "marks/change");
    settle(&mut rt);
    let words = said(&rt);
    assert!(words.contains("no longer there"), "{words}");
    save(&mut rt, WIDE, "marks-pages", "marks-note-changed");
}
