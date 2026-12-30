//! The gallery page of the bibliography, without a window. The pictures go to
//! `target/gallery/bibliography/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![allow(dead_code, reason = "the gallery has more than this test uses")]
#![cfg(feature = "bibliography")]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/editor_window.rs"]
mod window;

use app::{Appearance, Gallery, Theme};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Runtime};
use window::{click, has, save, says, settle};

const DESK: (f32, f32) = (1200.0, 800.0);
const PHONE: (f32, f32) = (360.0, 780.0);

fn open(theme: Option<Theme>, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if let Some(theme) = theme {
        gallery.set_theme(theme);
    }
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    rt.state.open_address("bibliography");
    settle(&mut rt);
    rt
}

fn picture(rt: &mut Runtime<Gallery>, name: &str, size: (f32, f32)) {
    save(rt, "bibliography", &format!("{name}.png"), size);
}

/// Each look at the start, and after a press on a citation.
#[test]
fn the_page_in_all_looks() {
    for (theme, look) in [(None, ""), (Some(Theme::Projectious), "projectious-")] {
        for (dark, shade) in [(false, "light"), (true, "dark")] {
            for (size, place) in [(DESK, ""), (PHONE, "-phone")] {
                let mut rt = open(theme, dark, size);
                picture(&mut rt, &format!("{look}{shade}{place}"), size);
                click(&mut rt, "#cite-0-0");
                assert!(says(&mut rt, "Back to the text"));
                picture(&mut rt, &format!("{look}{shade}{place}-work"), size);
            }
        }
    }
}

/// A citation leads to its work, the style changes, and a file with mistakes says where they are.
#[test]
fn the_page_follows_citations_and_names_mistakes() {
    let mut rt = open(None, false, DESK);
    click(&mut rt, "#cite-0-0");
    assert!(says(&mut rt, "Back to the text"));
    click(&mut rt, "works/work/0/back/0");
    assert!(rt.find("works/place/0").is_some());
    picture(&mut rt, "light-back", DESK);
    assert!(has(&mut rt, "button", "Read a file with mistakes"));
    click(&mut rt, "works-file");
    assert!(rt.find("works-faults").is_some());
    picture(&mut rt, "light-mistakes", DESK);
    let mut rt = open(None, false, PHONE);
    click(&mut rt, "works-file");
    picture(&mut rt, "light-mistakes-phone", PHONE);
}
