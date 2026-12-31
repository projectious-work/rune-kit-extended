//! Headless tests of the gallery's page `syntax-diagrams`; `drawing_pages.rs` draws its pictures.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use app::{Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, KeyEvent, Mods, Runtime};

const WIDE: [f32; 2] = [1_200.0, 800.0];
const NARROW: [f32; 2] = [360.0, 780.0];

fn open([width, height]: [f32; 2]) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    gallery.set_page(Page::from_id("syntax-diagrams").unwrap());
    let mut rt = Runtime::new(gallery, app::view, (width, height), Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn said(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn a_box_leads_to_its_rule() {
    let mut rt = open(WIDE);
    // The third box of the first rule is `digit`, the second one a point.
    click(&mut rt, "syntax-diagrams/part/0.2");
    assert!(said(&rt, "syntax-diagrams/summary").starts_with("digit: digit = "));
    press(&mut rt, Key::Enter);
    assert_eq!(said(&rt, "syntax/said"), "Went to: digit");
    click(&mut rt, "syntax-diagrams/part/0.1");
    assert_eq!(
        said(&rt, "syntax-diagrams/summary"),
        "\".\": exactly these letters"
    );
    assert!(tree(&rt).contains("unsigned integer: unsigned integer = digit, { digit }"));
}

#[test]
fn a_mistake_is_told_with_its_place_and_keeps_the_drawing() {
    let mut rt = open(WIDE);
    let field = "syntax/text/text";
    click(&mut rt, field);
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Home,
        mods: ctrl,
    });
    press(&mut rt, Key::Text("a = (b ;".into()));
    let told = tree(&rt);
    assert!(
        told.contains("Line 1, column 5: Nothing closes this."),
        "{told}"
    );
    assert_eq!(said(&rt, "syntax-diagrams/summary"), "Rules: 3");
}

/// `SYD-023`: on a phone each diagram fits into the width of its pane, at a size that can be read.
#[test]
fn syd_023_long_rules_fit_into_a_narrow_pane() {
    let mut rt = open(NARROW);
    for (at, key) in ["syntax-diagrams", "syntax-data", "syntax-search"]
        .iter()
        .enumerate()
    {
        if at > 0 {
            click(&mut rt, &format!("syntax/pick/{at}"));
            click(&mut rt, &format!("syntax/pick/{at}"));
        }
        let ([left, _, width, _], ..) = rt.presented(&format!("{key}/pane")).unwrap();
        let mut seen = 0;
        for rule in 0..7 {
            for item in 0..20 {
                let part = rt.presented(&format!("{key}/part/{rule}.{item}"));
                let Some(([x, _, w, h], ..)) = part else {
                    continue;
                };
                assert!(x >= left && x + w <= left + width, "{key} {rule}.{item}");
                assert!(h > 27.0, "{key}: a box is only {h} high");
                seen += 1;
            }
        }
        assert!(seen > 3, "{key}: {seen} boxes in view");
    }
}
