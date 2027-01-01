//! Headless tests of the texts beside circuits, logic, particles, quantum circuits, geometry and sets
//! in the gallery (`figure-texts@v1`). They write their pictures to `target/gallery/figure-texts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "drawings", feature = "planning", feature = "stories"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use window::{click, has, node, nodes, press, press_with, save, settle, type_text};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);
/// The pages with what the keys of their controls begin with.
const PAGES: [(&str, &str); 4] = [
    ("circuits", "circuits"),
    ("feynman", "feynman"),
    ("quantum-circuits", "quantum"),
    ("geometry", "geometry"),
];
const PICTURES: &str = "figure-texts";

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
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

/// What stands in the text field of the page. There is only one.
fn text(rt: &mut Runtime<Gallery>) -> String {
    let all = nodes(rt);
    let mut fields = all.iter().filter(|n| n["role"] == "multiline-text-input");
    let field = fields.next().unwrap();
    assert!(fields.next().is_none());
    field["value"].as_str().unwrap().to_owned()
}

fn ctrl() -> Mods {
    Mods {
        ctrl: true,
        ..Mods::default()
    }
}

/// Puts the caret behind the text and writes more. A space at the end keeps the list closed.
fn write_below(rt: &mut Runtime<Gallery>, key: &str, line: &str) {
    click(rt, &format!("{key}/text/text"));
    press_with(rt, Key::End, ctrl());
    type_text(rt, line);
}

/// `FTX-040`: every drawing of the four pages has its text, which can be changed and brought back.
fn every_sample_is_edited_and_reset(page: &str, key: &str, drawings: usize) {
    let mut rt = open(page, false, WIDE);
    for sample in 0..drawings {
        // The choice walks by arrow keys, because it rolls sideways if it is long.
        click(&mut rt, &format!("{key}/pick/0"));
        for _ in 0..sample {
            press(&mut rt, Key::Right);
        }
        let first = text(&mut rt);
        assert!(first.lines().count() > 2, "{first}");
        assert!(has(&mut rt, "How to write it"));
        let status = format!("{key}/text/status");
        write_below(&mut rt, key, "nonsense nonsense ");
        let told = shown(&rt, &status);
        assert!(told.starts_with("Line "), "{page} {sample}: {told}");
        click(&mut rt, &format!("{key}/text/reset"));
        assert_eq!(text(&mut rt), first);
        assert_eq!(shown(&rt, &status), "Drawn as written", "{page} {sample}");
        save(&mut rt, WIDE, PICTURES, &format!("{key}-{sample}"));
    }
    assert!(
        rt.element_details(&format!("{key}/pick/{drawings}"))
            .is_none()
    );
}

#[test]
fn every_circuit_is_edited_and_reset() {
    every_sample_is_edited_and_reset("circuits", "circuits", 5);
}

#[test]
fn every_diagram_of_particles_is_edited_and_reset() {
    every_sample_is_edited_and_reset("feynman", "feynman", 9);
}

#[test]
fn every_quantum_circuit_is_edited_and_reset() {
    every_sample_is_edited_and_reset("quantum-circuits", "quantum", 5);
}

#[test]
fn every_figure_is_edited_and_reset() {
    every_sample_is_edited_and_reset("geometry", "geometry", 11);
}

/// `FTX-020`: what is typed is drawn at once, and the list has the words that can follow.
#[test]
fn a_part_is_completed_and_drawn_while_it_is_typed() {
    let mut rt = open("circuits", false, WIDE);
    assert_eq!(shown(&rt, "circuit-lamp/summary"), "Parts: 8");
    write_below(&mut rt, "circuits", "L1 indu");
    assert!(has(&mut rt, "Suggestions"));
    save(&mut rt, WIDE, PICTURES, "circuits-list");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "0, 8 -> 9, 8 ");
    let now = text(&mut rt);
    assert!(now.ends_with("L1 inductor 0, 8 -> 9, 8 "), "{now}");
    assert_eq!(shown(&rt, "circuits/text/status"), "Drawn as written");
    assert_eq!(shown(&rt, "circuit-lamp/summary"), "Parts: 9");
    type_text(&mut rt, "\nL2 inductr");
    press(&mut rt, Key::Escape);
    assert!(shown(&rt, "circuits/text/status").starts_with("Line 13, column"));
    assert_eq!(shown(&rt, "circuit-lamp/summary"), "Parts: 9");
    save(&mut rt, WIDE, PICTURES, "circuits-mistake");
}

/// `FTX-041`: the buttons of a page change the text, as one step of undo.
#[test]
fn a_button_writes_into_the_text() {
    let mut rt = open("circuits", false, WIDE);
    click(&mut rt, "circuits/pick/2");
    let first = text(&mut rt);
    click(&mut rt, "circuits/do/set/C");
    assert!(text(&mut rt).contains("C input 1\n"));
    assert_eq!(shown(&rt, "circuits/said"), "Sum 1, Carry 1");
    click(&mut rt, "circuits/do/norm");
    assert!(text(&mut rt).contains("symbols us"));
    click(&mut rt, "circuits/text/undo");
    click(&mut rt, "circuits/text/undo");
    assert_eq!(text(&mut rt), first);
    // A drawing that shows an earlier text is not changed.
    write_below(&mut rt, "circuits", "x and ");
    let wrong = text(&mut rt);
    click(&mut rt, "circuits/do/set/C");
    click(&mut rt, "circuits/do/norm");
    assert_eq!(text(&mut rt), wrong);
    assert_eq!(shown(&rt, "circuits/said"), "Correct the text first");
}

/// `FTX-042`: a latch remembers its value while its text is changed.
#[test]
fn a_latch_remembers_while_its_text_changes() {
    let mut rt = open("circuits", false, WIDE);
    click(&mut rt, "circuits/pick/3");
    click(&mut rt, "circuits/do/set/S");
    assert_eq!(shown(&rt, "circuits/said"), "Q 1, not Q 0");
    write_below(&mut rt, "circuits", "# nothing new");
    click(&mut rt, "circuits/do/set/R");
    click(&mut rt, "circuits/do/set/R");
    assert_eq!(shown(&rt, "circuits/said"), "Q 0, not Q 1");
    click(&mut rt, "circuits/text/undo");
    click(&mut rt, "circuits/text/undo");
    click(&mut rt, "circuits/do/norm");
    let summary = node(&mut rt, "multiline-text-input", "Inputs, gates and outputs");
    assert!(summary["value"].as_str().unwrap().contains("symbols us"));
}

#[test]
fn the_texts_fit_a_dark_page_and_a_phone() {
    for (page, key) in PAGES {
        let mut rt = open(page, true, WIDE);
        save(&mut rt, WIDE, PICTURES, &format!("{key}-dark"));
        let mut rt = open(page, false, PHONE);
        save(&mut rt, PHONE, PICTURES, &format!("{key}-phone"));
        click(&mut rt, "phone/aside");
        save(&mut rt, PHONE, PICTURES, &format!("{key}-phone-text"));
        // Down to the end of the help.
        for _ in 0..8 {
            rt.wheel(180.0, 690.0, -3_000.0);
            settle(&mut rt);
        }
        let last = nodes(&mut rt).into_iter().rfind(|n| {
            let key = n["key"].as_str().unwrap_or_default();
            key.contains("/text/help/")
        });
        let last = last.unwrap();
        let end = last["bounds"][1].as_f64().unwrap() + last["bounds"][3].as_f64().unwrap();
        assert!(end < 715.0, "The help is cut off: {last}");
        save(&mut rt, PHONE, PICTURES, &format!("{key}-phone-end"));
    }
}
