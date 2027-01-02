//! Which texts of the gallery the user can select and copy (`text-copying@v3`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(all(feature = "charts-core", feature = "math", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Gallery, PAGES, Page, loading};
use rune::{Cursor, ElementInfo, Env, Key, KeyEvent, Runtime};
use window::settle;

/// Opens a page with its own part only, high enough for most examples.
fn open(page: Page) -> Runtime<Gallery> {
    let mut gallery = Gallery::bare();
    gallery.set_page(page);
    loading::only_open_page(&mut gallery);
    let size = (1200.0, if page.fills() { 900.0 } else { 3600.0 });
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(false, 1.0));
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

/// Presses three times at this place and copies.
fn copied(rt: &mut Runtime<Gallery>, [x, y]: [f32; 2]) -> String {
    for _ in 0..3 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    copy(rt)
}

/// What the keys for a copy put on the clipboard.
fn copy(rt: &mut Runtime<Gallery>) -> String {
    settle(rt);
    let mut keys = KeyEvent::from(Key::Command('c'));
    keys.mods.cmd = true;
    rt.key(keys);
    rt.frame(1.0 / 60.0);
    let copy = rt.take_copy_request();
    copy.map_or_else(String::new, |copy| copy.content().text().to_owned())
}

/// Names on controls, and what stands on a drawing that a drag changes (`not_selected`).
const CONTROLS: [&str; 15] = [
    "button",
    "tab",
    "radio",
    "menuitem",
    "switch",
    "checkbox",
    "link",
    "combobox",
    "option",
    "treeitem",
    "slider",
    "spinbutton",
    "columnheader",
    "navigation",
    "banner",
];

/// Whether this text may stay as it is: a control, a sign, or something that Rune's own components draw
/// (`not_selected`).
fn is_left_out(page: &str, path: &[&ElementInfo], words: &str) -> bool {
    let key = |at: usize| {
        let keys = path.iter().filter_map(|e| e.key.as_deref());
        keys.clone().nth(at).unwrap_or_default()
    };
    path.iter().any(|e| CONTROLS.contains(&e.role))
        // Bullets, numbers of lines in a comparison or an editor, and the count on a bell.
        || words.chars().all(|sign| !sign.is_alphanumeric())
        || matches!(key(0), "no" | "nn" | "gutter-numbers" | "notices-bell/count")
        // The mark of this library is a badge of Rune; so are the names and hints of fields.
        || matches!((words, key(0)), ("Extended", _) | (_, "text" | "prefix" | "segments"))
        // Objects on the free canvas and the whiteboard.
        || (matches!(page, "canvas" | "whiteboard")
            && path.iter().any(|e| {
                let key = e.key.as_deref().unwrap_or_default();
                key.contains("/drawn/") || key.contains("/object/") || key.starts_with("canvas-chart")
            }))
        // Diagrams in Mermaid, links in documents, and the note of a page that is not built yet.
        || matches!(page, "diagrams") && path.iter().any(|e| e.role == "figure")
        || matches!(page, "documents" | "bibliography" | "references") && key(0).starts_with('b')
        || page == "scenes"
        // The numbers of the lines of an algorithm are not part of it (`TXC-003`).
        || (page == "algorithms" && words.chars().all(|sign| sign.is_ascii_digit()))
}

/// Every text on a quarter of the pages that the user sees can be selected, but for `not_selected`.
fn texts(share: usize) {
    let mut left = Vec::new();
    for page in PAGES.into_iter().skip(share).step_by(4) {
        let id = page.id();
        // The pages with Rune's own components show what those do.
        if id.starts_with("rune-") {
            continue;
        }
        let mut rt = open(page);
        let all = rt.elements();
        let mut seen = 0;
        for element in &all {
            let words = element.text.as_deref().unwrap_or_default();
            let [x, y, w, h] = element.visible;
            if words.trim().is_empty() || w < 2.0 || h < 2.0 || element.opacity < 0.05 {
                continue;
            }
            // An element may be wider than its words.
            let wide = element.text_size.map_or(w, |[words, _]| words.min(w));
            // Parts of a text can be pressed, such as a link or a move, and have a pointer of their own.
            let places =
                (0..30).map(|n| [(n * 7 % 10) as f32 / 10.0 + 0.05, (n % 3 + 1) as f32 / 4.0]);
            let can = std::iter::once([0.5, 0.5])
                .chain(places)
                .any(|[along, down]| {
                    rt.pointer_move(x + wide * along, y + h * down);
                    rt.cursor() == Cursor::Text
                });
            if can {
                seen += 1;
                continue;
            }
            let path: Vec<&ElementInfo> =
                std::iter::successors(Some(element), |e| e.parent.map(|at| &all[at])).collect();
            if !is_left_out(id, &path, words) {
                left.push(format!("{id}: {words:?} in {}", element.path));
            }
        }
        assert!(seen > 0, "{id}");
    }
    assert!(
        left.is_empty(),
        "{} texts:\n{}",
        left.len(),
        left.join("\n")
    );
}

#[test]
fn txc012_every_text_of_the_gallery_can_be_selected_1() {
    texts(0);
}

#[test]
fn txc012_every_text_of_the_gallery_can_be_selected_2() {
    texts(1);
}

#[test]
fn txc012_every_text_of_the_gallery_can_be_selected_3() {
    texts(2);
}

#[test]
fn txc012_every_text_of_the_gallery_can_be_selected_4() {
    texts(3);
}

/// Copies what a drag from one place to another selects.
fn dragged(rt: &mut Runtime<Gallery>, from: [f32; 2], to: [f32; 2]) -> String {
    rt.pointer_down(from[0], from[1]);
    for step in 1..=8 {
        let share = step as f32 / 8.0;
        rt.pointer_move(
            from[0] + (to[0] - from[0]) * share,
            from[1] + (to[1] - from[1]) * share,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to[0], to[1]);
    copy(rt)
}

#[test]
fn txc014_cells_of_a_table_are_copied_together() {
    let mut rt = open(Page::from_id("spreadsheet").unwrap());
    let all = rt.elements();
    let cells: Vec<&ElementInfo> = all
        .iter()
        .filter(|e| e.text.is_some() && e.visible[3] > 2.0)
        .filter(|e| {
            let mut above = std::iter::successors(Some(*e), |e| e.parent.map(|at| &all[at]));
            above.any(|e| e.role == "gridcell")
        })
        .collect();
    let first = cells[0];
    let row = |e: &&&ElementInfo| (e.rect[1] - first.rect[1]).abs() < 2.0;
    let last = cells.iter().filter(row).nth(1).unwrap();
    let [x, y, _, h] = first.rect;
    let [to, _, _, _] = last.rect;
    let wide = last.text_size.unwrap()[0].min(last.rect[2]);
    let got = dragged(
        &mut rt,
        [x + 0.5, y + h / 2.0],
        [to + wide.max(last.rect[2]) + 1.0, y + h / 2.0],
    );
    let both = [first, last].map(|e| e.text.clone().unwrap());
    // The end of a line goes with it, as a spreadsheet expects.
    assert_eq!(got.trim_end(), both.join("\t"));
}

/// The place of a text that reads so.
fn middle_of(rt: &Runtime<Gallery>, words: &str) -> [f32; 2] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.text.as_deref() == Some(words));
    let [x, y, w, h] = found.unwrap().visible;
    [x + w / 2.0, y + h / 2.0]
}

/// The label of a reference line stands on the chart: a mouse over it and a finger held on it do
/// what they do beside it.
#[test]
fn txc013_a_label_on_a_chart_keeps_the_readout() {
    let told = |rt: &Runtime<Gallery>| rt.elements().iter().any(|e| e.role == "tooltip");
    let mut rt = open(Page::from_id("charts").unwrap());
    let all = rt.elements();
    let label = all.iter().find(|e| {
        (e.path.contains("/note/") || e.path.contains("%2Fnote%2F"))
            && e.text.is_some()
            && e.visible[3] > 2.0
    });
    let words = label.unwrap().text.clone().unwrap();
    let [x, y] = middle_of(&rt, &words);
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert!(told(&rt), "a mouse over {words}");
    // The first press chooses the value under it, which draws the chart anew before the second.
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(copy(&mut rt), words);

    let mut rt = open(Page::from_id("charts").unwrap());
    rt.set_touch_controls(true);
    settle(&mut rt);
    let [x, y] = middle_of(&rt, &words);
    rt.touch(1, rune::TouchPhase::Started, x, y, 0.0);
    for _ in 0..45 {
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(told(&rt), "a finger held on {words}");
    rt.touch(1, rune::TouchPhase::Ended, x, y, 1.0);
}

#[test]
fn txc013_a_node_moves_by_its_name_and_the_name_can_be_copied() {
    let mut rt = open(Page::from_id("node-editor").unwrap());
    let words = "Orders by city";
    let at = middle_of(&rt, words);
    assert_eq!(copied(&mut rt, at), words);
    dragged(&mut rt, at, [at[0] + 40.0, at[1] + 24.0]);
    assert_ne!(middle_of(&rt, words), at, "{words} moves");
}

#[test]
fn txc015_letters_of_a_sequence_are_copied_without_gaps() {
    let mut rt = open(Page::from_id("alignment").unwrap());
    let all = rt.elements();
    let letters: Vec<&ElementInfo> = all
        .iter()
        .filter(|e| {
            let mut above = std::iter::successors(Some(*e), |e| e.parent.map(|at| &all[at]));
            e.text.as_ref().is_some_and(|t| t.chars().count() == 1)
                && above.any(|e| e.role == "option")
        })
        .collect();
    let top = letters[0].rect[1];
    let row: Vec<_> = letters
        .iter()
        .filter(|e| (e.rect[1] - top).abs() < 2.0)
        .take(5)
        .collect();
    let middle =
        |e: &ElementInfo, share: f32| [e.rect[0] + e.rect[2] * share, e.rect[1] + e.rect[3] / 2.0];
    let got = dragged(&mut rt, middle(row[0], 0.05), middle(row[4], 0.95));
    let said: String = row.iter().filter_map(|e| e.text.as_deref()).collect();
    assert_eq!(got, said);
}

/// The first text that reads so below the head of the page, and the next one that reads as `last`.
fn between(rt: &Runtime<Gallery>, first: &str, last: &str) -> [[f32; 2]; 2] {
    let all = rt.elements();
    let from = all.iter().position(|e| e.text.as_deref() == Some(first));
    let from = from.expect("the first text");
    let to = all[from..].iter().find(|e| e.text.as_deref() == Some(last));
    let [x, y, _, h] = all[from].rect;
    let [right, below, w, high] = to.expect("the last text").rect;
    [
        [x + 0.5, y + h / 2.0],
        [right + w - 0.5, below + high / 2.0],
    ]
}

#[test]
fn txc018_a_song_is_copied_with_its_chords_and_a_formula_as_text() {
    let mut rt = open(Page::from_id("chords").unwrap());
    let [from, to] = between(&rt, "Oh,", "river");
    assert_eq!(
        dragged(&mut rt, from, to),
        "Oh, Shenan[C]doah, I [F]long to [C]hear you\nA[Am]way, you [F]rolling [C]river"
    );
    let mut rt = open(Page::from_id("chemistry").unwrap());
    let all = rt.elements();
    let from = all.iter().find(|e| e.text.as_deref() == Some("CH"));
    let from = from.unwrap();
    let to = all
        .iter()
        .rfind(|e| e.text.is_some() && e.parent == from.parent);
    let [right, below, w, high] = to.unwrap().rect;
    let to = [right + w - 0.5, below + high / 2.0];
    let from = [from.rect[0] + 0.5, from.rect[1] + from.rect[3] / 2.0];
    assert_eq!(dragged(&mut rt, from, to), "CH₄ + 2 O₂ → CO₂ + 2 H₂O");
}

#[test]
fn txc016_moves_are_copied_with_letters_for_the_figures() {
    let mut rt = open(Page::from_id("chess").unwrap());
    let all = rt.elements();
    let moves = all.iter().find(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.starts_with("1.\u{a0}e4 e5")
    });
    let [x, y, _, _] = moves.unwrap().rect;
    let got = copied(&mut rt, [x + 4.0, y + 8.0]);
    assert!(got.starts_with("1. e4 e5 2. Nf3 d6 3. d4 Bg4"), "{got}");
}

#[test]
fn txc010_the_formulas_of_the_gallery_can_be_copied() {
    let mut rt = open(Page::from_id("formulas").unwrap());
    let all = rt.elements();
    let place = |key: &str| {
        let found = all.iter().find(|e| e.key.as_deref() == Some(key));
        let [x, y, w, h] = found.unwrap().rect;
        [x + w / 2.0, y + h / 2.0]
    };
    let tex = r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}";
    assert_eq!(copied(&mut rt, place("formulas/3")), tex);
    // The source below it is a text of its own.
    let source = all.iter().rfind(|e| e.text.as_deref() == Some(tex));
    let [x, y, _, h] = source.unwrap().rect;
    assert_eq!(copied(&mut rt, [x + 20.0, y + h / 2.0]), tex);
    let sentence = all.iter().find(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.starts_with("The area of a circle")
    });
    let [x, y, _, _] = sentence.unwrap().rect;
    let words = copied(&mut rt, [x + 20.0, y + 10.0]);
    assert!(
        words.starts_with(r"The area of a circle with the radius $r$ is $A = \pi r^2$, its"),
        "{words}"
    );
}

/// What the application and other people say, in views that hold buttons too.
#[test]
fn txc008_what_views_say_can_be_copied() {
    let pages: [(&str, &[&str]); 6] = [
        (
            "approvals",
            &[
                "Actions to approve: 3",
                "ada.park@example.org",
                "The file cannot be brought back.",
            ],
        ),
        (
            "states",
            &[
                "28 December",
                "Only owners may delete orders.",
                "Read and change all files in it",
                "All changes saved",
            ],
        ),
        (
            "versions",
            &["Dora · Customer called", "Amount", "1,240.00"],
        ),
        (
            "activity",
            &["From 3.90 to 4.20", "Theo Brandt added a recipe"],
        ),
        (
            "notifications",
            &["The mail server does not answer.", "Mail · 13:30"],
        ),
        ("delivery", &["Records counted: 22."]),
    ];
    for (id, all) in pages {
        let mut rt = open(Page::from_id(id).unwrap());
        for words in all {
            let all = rt.elements();
            let found = all.iter().rfind(|e| e.text.as_deref() == Some(words));
            let [x, y, _, h] = found.expect(words).rect;
            assert_eq!(copied(&mut rt, [x + 5.0, y + h / 2.0]), **words, "{id}");
        }
    }
}
