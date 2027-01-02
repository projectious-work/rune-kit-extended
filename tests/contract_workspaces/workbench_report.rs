//! `workbench-examples@v2`, the page `report`: a document that follows two assumptions.

use rune_kit_extended::rune::{Key, Runtime};

use crate::app::{Gallery, Page};
use crate::helpers::{self, press_at};
use crate::pages::{Rect, go_to, named, open, press_button, texts_in};
use crate::support;

/// High enough for the whole document.
const SIZE: (f32, f32) = (1_400.0, 3_600.0);

fn page() -> Runtime<Gallery> {
    open(
        Page::from_id("report").expect("the page of the contract"),
        SIZE,
    )
}

/// What the action gives to the clipboard.
fn source(rt: &mut Runtime<Gallery>) -> String {
    press_button(rt, &["copy"]);
    let write = rt.take_copy_request().expect("the source is copied");
    write.content().text().to_owned()
}

/// Makes the growth or the delay larger: with the control of this name, by keyboard, or with the
/// button that says so. The contract names the two values but not their controls.
#[track_caller]
fn raise(rt: &mut Runtime<Gallery>, word: &str) {
    let before = source(rt);
    let fields = named(
        rt,
        &["slider", "spinbutton", "textbox", "combobox"],
        &[word],
    );
    for (_, place) in fields {
        press_at(rt, place);
        for key in [Key::Up, Key::Right] {
            support::press(rt, key);
            support::press(rt, Key::Enter);
            if source(rt) != before {
                return;
            }
            press_at(rt, place);
        }
    }
    for (_, place) in named(rt, &["button", "radio", "option", "segment"], &[word]) {
        press_at(rt, place);
        if source(rt) != before {
            return;
        }
    }
    panic!(
        "no control changes the {word}: {:?}",
        support::names(rt, "button")
    );
}

/// The place of the chart or of the plan in the document: the smallest shown element whose key ends
/// like this or goes on like this.
fn part(rt: &Runtime<Gallery>, ends: &[&str]) -> Rect {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| e.rect[2] > 100.0 && e.rect[3] > 60.0);
    let mut found: Vec<Rect> = all
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|key| ends.iter().any(|end| key.ends_with(end)))
        })
        .map(|e| e.rect)
        .collect();
    found.sort_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])));
    *found
        .first()
        .unwrap_or_else(|| panic!("nothing with {ends:?}"))
}

fn drawn(rt: &mut Runtime<Gallery>, place: Rect) -> Vec<[u8; 4]> {
    rt.pointer_move(1.0, 1.0);
    support::settle(rt);
    helpers::crop(&helpers::picture(rt, SIZE), 1_400, place)
}

/// The cells of the tables of the document.
fn cells(rt: &mut Runtime<Gallery>) -> Vec<String> {
    let all = support::nodes(rt).into_iter();
    let cells = all.filter(|n| n["role"] == "cell" || n["role"] == "grid-cell");
    let places: Vec<_> = cells.filter_map(|n| crate::pages::bounds(&n)).collect();
    places
        .into_iter()
        .map(|place| texts_in(rt, place).concat())
        .collect()
}

/// `WBX-030`: the page shows a document with an outline, a chart and a plan, and beside it the
/// controls of growth and delay.
#[test]
fn wbx030_a_document_with_chart_plan_and_side_panel() {
    let mut rt = page();
    let headings: Vec<_> = source(&mut rt)
        .lines()
        .filter_map(|line| {
            line.strip_prefix("## ")
                .map(|title| title.trim().to_owned())
        })
        .collect();
    assert!(!headings.is_empty(), "the document has no sections");
    for title in headings {
        // Once in the document and once in its outline.
        let drawn = helpers::texts(&rt)
            .into_iter()
            .filter(|text| text.contains(&title));
        assert!(drawn.count() >= 2, "{title:?} is not in the outline");
    }
    part(&rt, &["/plot"]);
    part(&rt, &["/grid"]);
    for word in ["growth", "delay"] {
        assert!(
            helpers::texts(&rt)
                .iter()
                .any(|text| text.to_lowercase().contains(word)),
            "{word}"
        );
    }
}

/// `WBX-031`, J3.1: another growth shows in the text, the table and the chart; another delay shows
/// in the text and the plan.
#[test]
fn wbx031_the_report_follows_growth_and_delay() {
    let mut rt = page();
    let chart = part(&rt, &["/plot"]);
    let start = (source(&mut rt), cells(&mut rt), drawn(&mut rt, chart));
    assert!(!start.1.is_empty(), "the document has no table");
    let prose = |source: &str| -> Vec<String> {
        // The text without blocks, tables and headings.
        let parts = source.split("```").step_by(2);
        let lines = parts
            .flat_map(str::lines)
            .filter(|line| !line.starts_with(['|', '#']));
        lines
            .map(str::to_owned)
            .filter(|line| !line.trim().is_empty())
            .collect()
    };
    raise(&mut rt, "growth");
    let grown = source(&mut rt);
    assert_ne!(
        prose(&grown),
        prose(&start.0),
        "the text keeps the old growth"
    );
    assert_ne!(cells(&mut rt), start.1, "the table keeps the old values");
    let chart = part(&rt, &["/plot"]);
    assert!(
        drawn(&mut rt, chart) != start.2,
        "the chart keeps the old values"
    );
    // The growth may already have moved the plan to another place.
    let plan = part(&rt, &["/grid"]);
    let plan_before = drawn(&mut rt, plan);
    raise(&mut rt, "delay");
    let late = source(&mut rt);
    assert_ne!(prose(&late), prose(&grown), "the text keeps the old delay");
    let plan = part(&rt, &["/grid"]);
    assert!(
        drawn(&mut rt, plan) != plan_before,
        "the plan keeps the old delay"
    );
}

/// `WBX-003`, `WBX-031`, `WBX-032`: growth, delay and copying work by keyboard alone.
#[test]
fn wbx003_the_report_works_by_keyboard() {
    let mut rt = page();
    let before = source(&mut rt);
    let roles = [
        "slider",
        "spinbutton",
        "textbox",
        "combobox",
        "radio",
        "segment",
        "option",
        "button",
    ];
    for word in ["growth", "delay"] {
        let changed = [Key::Up, Key::Right, Key::Enter, Key::Text(" ".to_owned())]
            .into_iter()
            .any(|key| {
                let mut rt = page();
                go_to(&mut rt, &roles, &[word]);
                support::press(&mut rt, key);
                support::press(&mut rt, Key::Enter);
                // Only reading the source uses the pointer here.
                source(&mut rt) != before
            });
        assert!(changed, "no key changes the {word}");
    }
    let mut rt = page();
    go_to(&mut rt, &["button"], &["copy"]);
    support::press(&mut rt, Key::Enter);
    let write = rt.take_copy_request().expect("the source is copied");
    assert_eq!(write.content().text(), before);
}

/// `WBX-032`, J3.2: one action puts the source of the document, as it is now, on the clipboard.
#[test]
fn wbx032_the_source_goes_to_the_clipboard() {
    let mut rt = page();
    assert!(rt.take_copy_request().is_none());
    let before = source(&mut rt);
    assert!(
        before.contains("```"),
        "the blocks are in the source: {before}"
    );
    raise(&mut rt, "growth");
    let after = source(&mut rt);
    assert_ne!(after, before);
    let prose = after.lines().find(|line| {
        line.len() > 20
            && line.chars().all(|sign| !"*_`[]|#<>".contains(sign))
            && line.contains(' ')
    });
    let words: String = prose
        .expect("a line of plain text")
        .chars()
        .take(20)
        .collect();
    assert!(
        helpers::says(&rt, &words),
        "the source is not that of the shown document"
    );
}
