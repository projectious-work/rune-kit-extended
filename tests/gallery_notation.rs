//! Headless tests of the texts beside the notations of the gallery (`notation-source@v1`): each example
//! is drawn from its text, says what is wrong in it and goes back to its first text. They write their
//! pictures to `target/gallery/editing/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "drawings",
    feature = "biology",
    feature = "assistant"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use window::{click, has, press, press_with, save, settle};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);
const FINE: &str = "Drawn as written";

/// A text that can be drawn and one that cannot, for the editor with this key.
type Case = (&'static str, &'static str, &'static str);

/// The pages that fill the window.
const FILLING: [(&str, &[Case]); 8] = [
    (
        "timing",
        &[(
            "timing/text",
            "{ signal: [{ name: 'a', wave: '01.0' }] }",
            "{ signal: [",
        )],
    ),
    (
        "alignment",
        &[(
            "globins/source",
            ">a\nVHLTPE\n>b\nVQL-PE\n",
            ">a\nVHLTPE\n>b\nVQ\n",
        )],
    ),
    (
        "membrane",
        &[(
            "pump/source",
            "MKTLLLVVAAGGFFLLMKTL\ntopology: o4-10i12-18o\n",
            "MKTLLLVVAAGG\ntopology: o4-90i\n",
        )],
    ),
    (
        "phylogeny",
        &[("descent/source", "((a:1,b:2)c:1,d:3)e;", "((a:1,b:2")],
    ),
    (
        "pedigree",
        &[(
            "family/source",
            "Ada female\nBen male\nCleo\nAda + Ben: Cleo\n",
            "Ada female\nAda + Ada\n",
        )],
    ),
    (
        "json-tree",
        &[("json-order", "{\"a\": [1, 2]}", "{\"a\": [1, 2}")],
    ),
    (
        "bibliography",
        &[(
            "works-bibtex",
            "@book{knuth84tex,\n  title = {TeX},\n  year = 1984\n}",
            "@book{,\n  title = {TeX}\n}",
        )],
    ),
    (
        "documents",
        &[(
            "document/source",
            "# A {#sec:a}\n\nSee @sec:a.",
            "See @sec:b.",
        )],
    ),
];

/// The pages that are lists of examples, with a height that shows all of each page.
const LISTS: [(&str, f32, &[Case]); 7] = [
    (
        "chess",
        3_000.0,
        &[
            ("chess-game/pgn", "1. d4 d5 2. c4 *", "1. d4 d5 2. Ke4"),
            ("chess-board/pgn", "1. e4 e5 *", "1. e9"),
        ],
    ),
    (
        "chemistry",
        4_600.0,
        &[
            ("chemistry-formula-0/source", "2 H2 + O2 -> 2 H2O", " "),
            ("chemistry/balance-source", "H2O", " "),
            (
                "chemistry/scheme-source",
                "CCO \"Ethanol\"\n->\nCC=O",
                "CCO\n->\nC(C",
            ),
            ("chemistry/angles-source", "H-O-H", "H-O-(H"),
            ("chemistry/source", "c1ccccc1", "c1cccc"),
        ],
    ),
    (
        "chords",
        4_400.0,
        &[
            ("chord-song/source", "La [Em]la", "  "),
            (
                "riff/source",
                "e|--0--3--|\nB|--1--0--|",
                "e|--0--$--|\nB|--1--0--|",
            ),
            ("own-song/source", "La [Em]la", "  "),
        ],
    ),
    (
        "formulas",
        3_600.0,
        &[
            ("formula-0/source", r"x^2", r"\sqrt{2"),
            ("formulas/source", r"\frac{1}{2}", r"\nothing"),
        ],
    ),
    (
        "algorithms",
        3_200.0,
        &[
            (
                "algorithm-walk/source",
                "\\State a\n\\State b",
                "\\State a\n\\EndIf",
            ),
            ("algorithm-search/source", "\\State a", "\\If{a}"),
            (
                "own-algorithm/source",
                "\\Loop\n\\State a\n\\EndLoop",
                "\\Stat a",
            ),
        ],
    ),
    (
        "references",
        2_400.0,
        &[(
            "cited-paper/source",
            "# A {#sec:a}\n\nSee @sec:a.",
            "See @sec:b.",
        )],
    ),
    (
        "diagrams",
        3_600.0,
        &[
            (
                "diagrams/flow-text",
                "flowchart TD\n  a --> b",
                "flowchat TD",
            ),
            (
                "diagrams/sequence-text",
                "sequenceDiagram\n  A->>B: Hi",
                "sequence",
            ),
            ("diagrams/source-text", "pie\n  \"a\" : 1", "kanban\n  a"),
            (
                "diagrams/graph-text",
                "a \"A\" x at 0, 0\nb \"B\" x at 1, 0\na -> b",
                "a -> c",
            ),
        ],
    ),
];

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
    let details = rt.element_details(key);
    let details = details.unwrap_or_else(|| panic!("{key} is not there"));
    details.displayed_text().unwrap_or_default().to_owned()
}

/// Writes over what the field of an editor holds.
fn write(rt: &mut Runtime<Gallery>, key: &str, text: &str) {
    click(rt, &format!("{key}/text"));
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::Command('a'), ctrl);
    rt.paste(text);
    settle(rt);
    press(rt, Key::Escape);
}

/// `NTS-010` and `NTS-011`: a text is drawn, a mistake is said, and the first text comes back.
fn examples(rt: &mut Runtime<Gallery>, page: &str, cases: &[Case]) {
    for (key, good, bad) in cases {
        let status = |rt: &Runtime<Gallery>| shown(rt, &format!("{key}/status"));
        assert!(rt.find(&format!("{key}/text")).is_some(), "{page} {key}");
        let first = status(rt);
        write(rt, key, bad);
        assert_ne!(status(rt), FINE, "{page} {key}: {bad}");
        write(rt, key, good);
        assert_eq!(status(rt), FINE, "{page} {key}: {good}");
        let reset = format!("{key}/reset");
        click(rt, &reset);
        // A kind that was never drawn shows its text at first, and the last drawing after that.
        assert!(status(rt).starts_with(&first), "{page} {key}: back");
    }
}

/// `NTS-013`: one example of each page begins with its help open.
fn help(rt: &mut Runtime<Gallery>, page: &str) {
    assert!(has(rt, "How to write it"), "{page}");
}

/// Every second page that fills the window, from `part` on.
fn filling(part: usize) {
    for (page, cases) in FILLING.into_iter().skip(part).step_by(2) {
        // So high that every field is in the window.
        let mut rt = open(page, false, (WIDE.0, 2_000.0));
        help(&mut rt, page);
        examples(&mut rt, page, cases);
    }
}

#[test]
fn nts010_pages_that_fill_the_window_follow_their_text_1() {
    filling(0);
}

#[test]
fn nts010_pages_that_fill_the_window_follow_their_text_2() {
    filling(1);
}

/// Every third list of examples, from `part` on.
fn lists(part: usize) {
    for (page, high, cases) in LISTS.into_iter().skip(part).step_by(3) {
        let mut rt = open(page, false, (WIDE.0, high));
        help(&mut rt, page);
        examples(&mut rt, page, cases);
    }
}

#[test]
fn nts010_lists_of_examples_follow_their_texts_1() {
    lists(0);
}

#[test]
fn nts010_lists_of_examples_follow_their_texts_2() {
    lists(1);
}

#[test]
fn nts010_lists_of_examples_follow_their_texts_3() {
    lists(2);
}

#[test]
fn pictures_of_the_pages_that_fill_the_window() {
    for (page, _) in FILLING {
        for dark in [false, true] {
            let mut rt = open(page, dark, WIDE);
            let shade = if dark { "-dark" } else { "" };
            save(&mut rt, WIDE, "editing", &format!("{page}{shade}"));
        }
        let mut rt = open(page, false, PHONE);
        save(&mut rt, PHONE, "editing", &format!("{page}-phone"));
        click(&mut rt, "phone/aside");
        save(&mut rt, PHONE, "editing", &format!("{page}-phone-text"));
    }
}

#[test]
fn pictures_of_the_lists() {
    for (page, high, _) in LISTS {
        for dark in [false, true] {
            let size = (WIDE.0, high);
            let mut rt = open(page, dark, size);
            let shade = if dark { "-dark" } else { "" };
            save(&mut rt, size, "editing", &format!("{page}{shade}"));
        }
        let size = (PHONE.0, high * 1.9);
        let mut rt = open(page, false, size);
        save(&mut rt, size, "editing", &format!("{page}-phone"));
    }
}
