//! `linked-workbench@v1`: one page of the gallery, used as a user does.
//!
//! The contract does not say how a held request is named. The tests take it that the line of a
//! request, or the name of its buttons, holds the name of its record and the word *note* for the
//! note, as the user has to tell the requests apart to deliver them "in any order". It does not name
//! the loading state either: the tests take it that its text holds the word *load*.

use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::messages::Messages;

use crate::app::{Gallery, Page};
use crate::helpers::{self, CMD, SHIFT, drag, middle, press_at, texts};
use crate::pages::{
    Rect, SIZE, beside, buttons, cell, choose_row, head, named, new_texts, open, panel,
    press_button, reach, rows, search, texts_in, write_cell,
};
use crate::support;

const BOARD: &str = "workbench-board";

/// The page with the identity `workbench` (`page.id`).
fn customers() -> Page {
    Page::from_id("workbench").expect("the page of the contract")
}

fn page() -> Runtime<Gallery> {
    open(customers(), SIZE)
}

fn linked(rt: &Runtime<Gallery>) -> Option<String> {
    let bench = rt.state.workbench().unwrap();
    bench.linked().map(|id| id.as_str().to_owned())
}

/// What the chart is made of.
fn chart(rt: &Runtime<Gallery>) -> String {
    format!("{:?}", rt.state.workbench().unwrap().chart().spec())
}

fn note(rt: &mut Runtime<Gallery>) -> Vec<String> {
    let place = panel(rt, BOARD, "note");
    texts_in(rt, place)
}

fn history(rt: &mut Runtime<Gallery>) -> Vec<String> {
    let place = panel(rt, BOARD, "history");
    texts_in(rt, place)
}

fn hold(rt: &mut Runtime<Gallery>) {
    support::click(rt, "workbench/hold");
}

fn loads(words: &[String]) -> bool {
    words
        .iter()
        .any(|text| text.to_lowercase().contains("load"))
}

/// A record as the grid shows it, with what its answers say when nothing holds them back.
struct Record {
    row: usize,
    id: String,
    name: String,
    chart: String,
    note: Vec<String>,
}

/// The records of these rows, read from a page that answers at once.
fn records(numbers: &[usize]) -> Vec<Record> {
    let mut rt = page();
    let read = |row: &usize| {
        let id = choose_row(&mut rt, *row, "number");
        let place = rows(&rt)[*row].1;
        let place = cell(&mut rt, place, "name");
        Record {
            row: *row,
            id,
            name: texts_in(&rt, place).concat(),
            chart: chart(&rt),
            note: note(&mut rt),
        }
    };
    let all: Vec<_> = numbers.iter().map(read).collect();
    assert!(all.iter().all(|one| one.name.len() > 2));
    all
}

fn choose(rt: &mut Runtime<Gallery>, record: &Record) {
    assert_eq!(choose_row(rt, record.row, "number"), record.id);
}

/// A held request: the words of its line, and its two buttons.
#[derive(Clone)]
struct Held {
    words: String,
    deliver: Rect,
    fail: Rect,
}

fn held(rt: &Runtime<Gallery>) -> Vec<Held> {
    let all = rt.elements();
    let fails = named(rt, &["button"], &["fail"]);
    let line = |(name, deliver): (String, Rect)| {
        let fail = fails.iter().find(|(_, rect)| beside(deliver, *rect));
        let (_, fail) = fail.expect("each held request can fail");
        let near = all.iter().filter(|e| {
            let left = e.rect[0] > deliver[0] - 500.0 && e.rect[0] < deliver[0] + 300.0;
            left && e.rect[2] > 0.0 && !e.exiting && beside(deliver, e.rect)
        });
        let words: Vec<_> = near.filter_map(|e| e.text.clone()).collect();
        Held {
            words: format!("{name} {}", words.join(" ")),
            deliver,
            fail: *fail,
        }
    };
    named(rt, &["button"], &["deliver"])
        .into_iter()
        .map(line)
        .collect()
}

/// The held requests of a record.
fn of(rt: &Runtime<Gallery>, record: &Record) -> Vec<Held> {
    let all = held(rt).into_iter();
    all.filter(|one| one.words.contains(&record.name)).collect()
}

fn is_note(one: &Held) -> bool {
    one.words.to_lowercase().contains("note")
}

/// Delivers every request of a record, the last one of the list first if asked so.
fn deliver(rt: &mut Runtime<Gallery>, record: &Record, backwards: bool) {
    let count = of(rt, record).len();
    assert!(count > 0, "nothing is held for {}", record.name);
    for _ in 0..count {
        let all = of(rt, record);
        let one = if backwards { all.last() } else { all.first() };
        let place = one.expect("one is left").deliver;
        press_at(rt, place);
    }
    assert!(of(rt, record).is_empty());
}

fn both_load(rt: &mut Runtime<Gallery>) -> bool {
    loads(&history(rt)) && loads(&note(rt))
}

fn shows(rt: &mut Runtime<Gallery>, record: &Record) -> bool {
    chart(rt) == record.chart && note(rt) == record.note
}

/// `LWB-001`, J1.3: the panels of the dashboard can be moved and resized by pointer and keyboard.
#[test]
fn lwb001_panels_are_moved_and_resized() {
    let words = Messages::default();
    let mut rt = page();
    let places = |rt: &mut Runtime<Gallery>| {
        ["records", "history", "note"].map(|name| panel(rt, BOARD, name))
    };
    let start = places(&mut rt);
    let handle = handle_of(&mut rt, "note");
    let target = [start[1][0] + 30.0, middle(start[1]).1];
    drag(&mut rt, middle(handle), (target[0], target[1]));
    let moved = places(&mut rt);
    assert_ne!(
        moved, start,
        "{:?} moves nothing by pointer",
        words.dashboard_move
    );
    let handle = handle_of(&mut rt, "note");
    reach(&mut rt, handle);
    let arrows = [Key::Left, Key::Up, Key::Right, Key::Down];
    let mut by_key = false;
    for arrow in arrows {
        support::press(&mut rt, arrow);
        by_key |= places(&mut rt) != moved;
    }
    assert!(by_key, "no arrow moves the panel");

    let before = places(&mut rt);
    let board = start.iter().fold(f32::MAX, |left, rect| left.min(rect[0]));
    let dividers = rt
        .elements()
        .into_iter()
        .filter(|e| e.role == "separator" && e.focusable);
    let divider = dividers.map(|e| e.rect).find(|rect| rect[0] > board);
    let divider = divider.expect("there is a divider between two panels");
    let (x, y) = middle(divider);
    drag(&mut rt, (x, y), (x - 40.0, y - 40.0));
    let resized = places(&mut rt);
    assert_ne!(resized, before, "no size changes by pointer");
    let (x, y) = if divider[2] < divider[3] {
        (x - 40.0, y)
    } else {
        (x, y - 40.0)
    };
    let dividers = rt
        .elements()
        .into_iter()
        .filter(|e| e.role == "separator" && e.focusable);
    let near = dividers.map(|e| e.rect).min_by(|a, b| {
        let far = |r: &Rect| (middle(*r).0 - x).abs() + (middle(*r).1 - y).abs();
        far(a).total_cmp(&far(b))
    });
    reach(&mut rt, near.expect("the divider is there"));
    let mut by_key = false;
    for arrow in [Key::Left, Key::Up] {
        support::press(&mut rt, arrow);
        by_key |= places(&mut rt) != resized;
    }
    assert!(by_key, "no arrow resizes a panel");
}

/// The handle of a panel, which moves it.
fn handle_of(rt: &mut Runtime<Gallery>, name: &str) -> Rect {
    let place = panel(rt, BOARD, name);
    let all = helpers::like(rt, "button", &Messages::default().dashboard_move).into_iter();
    let mut inside = all.filter(|rect| helpers::contains(place, *rect));
    inside.next().expect("the panel has a handle")
}

/// `LWB-001`, J1.3: a closed panel comes back and is still about the linked record.
#[test]
fn lwb001_a_restored_panel_is_about_the_linked_record() {
    let words = Messages::default();
    let record = records(&[2]).remove(0);
    let mut rt = page();
    choose(&mut rt, &record);
    let place = panel(&mut rt, BOARD, "note");
    let all = helpers::like(&rt, "button", &words.dashboard_close).into_iter();
    let close: Vec<_> = all.filter(|rect| helpers::contains(place, *rect)).collect();
    press_at(&mut rt, close[0]);
    let key = format!("{BOARD}/panel/note/maximize");
    assert!(!helpers::there(&rt, &key));
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
    let back = helpers::like(&rt, "button", &words.dashboard_restore);
    assert_eq!(back.len(), 1, "{:?}", buttons(&mut rt));
    reach(&mut rt, back[0]);
    support::press(&mut rt, Key::Enter);
    assert!(helpers::there(&rt, &key));
    assert!(shows(&mut rt, &record));
}

/// `LWB-002`: there are 200 records, the same on every run.
#[test]
fn lwb002_the_records_are_made_up_and_always_the_same() {
    let read = || {
        let mut rt = page();
        let first: Vec<_> = rows(&rt).into_iter().map(|(id, _)| id).collect();
        let place = panel(&mut rt, BOARD, "records");
        let shown = texts_in(&rt, place);
        choose_row(&mut rt, 0, "number");
        support::press_with(&mut rt, Key::End, CMD);
        let keys: Vec<_> = rt.elements().into_iter().filter_map(|e| e.key).collect();
        // Rows count from 0: the last of 200 is 199.
        assert!(keys.iter().any(|key| key.starts_with("r/199/")));
        assert!(!keys.iter().any(|key| key.starts_with("r/200/")));
        (first, shown, chart(&rt), note(&mut rt))
    };
    assert!(read() == read(), "two runs differ");
}

/// `LWB-010`, J1.1: the linked record is the row of the cursor if it is selected, otherwise the
/// first selected row, and none when the selection is empty.
#[test]
fn lwb010_the_linked_record_follows_cursor_and_selection() {
    let mut rt = page();
    let ids: Vec<_> = rows(&rt).into_iter().map(|(id, _)| id).collect();
    let space = || Key::Text(" ".to_owned());
    choose_row(&mut rt, 1, "number");
    assert_eq!(linked(&rt).as_ref(), Some(&ids[1]));
    // The cursor alone moves to row 2, which is not selected: the first selected row stays linked.
    support::press(&mut rt, Key::Down);
    assert_eq!(linked(&rt).as_ref(), Some(&ids[1]));
    support::press(&mut rt, space());
    assert_eq!(linked(&rt).as_ref(), Some(&ids[2]));
    // Both row 2 and row 3 are selected now, and the cursor is on row 3.
    support::press_with(&mut rt, Key::Down, SHIFT);
    assert_eq!(linked(&rt).as_ref(), Some(&ids[3]));
    support::press(&mut rt, Key::Escape);
    support::press(&mut rt, Key::Escape);
    assert_eq!(linked(&rt), None);
}

/// `LWB-010`, `LWB-020`, J1.1: chart and note show the record that is selected by pointer, then the
/// one that is selected by keyboard.
#[test]
fn lwb020_chart_and_note_follow_the_linked_record() {
    let all = records(&[0, 1]);
    assert_ne!(all[0].chart, all[1].chart);
    assert_ne!(all[0].note, all[1].note);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    assert!(shows(&mut rt, &all[0]));
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert!(shows(&mut rt, &all[1]));
}

/// `LWB-020`: another record asks for its history and its note; the same one again asks for nothing.
/// That the request identity increases shows in J2.4: an older request for the same record is
/// outdated.
#[test]
fn lwb020_the_same_record_again_asks_for_nothing() {
    let all = records(&[0, 1]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    let asked = of(&rt, &all[1]);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked.iter().filter(|one| is_note(one)).count(), 1);
    choose(&mut rt, &all[1]);
    assert_eq!(held(&rt).len(), 2);
    deliver(&mut rt, &all[1], false);
    choose(&mut rt, &all[1]);
    assert!(held(&rt).is_empty() && shows(&mut rt, &all[1]));
}

/// `LWB-011`, J1.2: sorting, filtering and editing keep the linked record by its identity.
#[test]
fn lwb011_the_linked_record_is_kept_by_identity() {
    let record = records(&[3]).remove(0);
    let mut rt = page();
    choose(&mut rt, &record);
    let order = |rt: &Runtime<Gallery>| rows(rt).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
    let before = order(&rt);
    let column = head(&mut rt, "name");
    press_at(&mut rt, column);
    press_at(&mut rt, column);
    assert_ne!(order(&rt), before, "the rows are not sorted");
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
    assert!(shows(&mut rt, &record));
    search(&mut rt, &record.name);
    assert!(order(&rt).contains(&record.id));
    assert!(order(&rt).len() < before.len());
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
    let row = order(&rt).iter().position(|id| *id == record.id).unwrap();
    write_cell(&mut rt, row, "city", "Xyzzytown");
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
    assert!(shows(&mut rt, &record));
}

/// `LWB-012`, J1.2: while the search hides the linked record it stays linked, and the page says that
/// it is hidden. The contract gives no words; the test looks for the one that it uses itself.
#[test]
fn lwb012_the_page_says_that_the_linked_record_is_hidden() {
    let record = records(&[1]).remove(0);
    let mut rt = page();
    choose(&mut rt, &record);
    search(&mut rt, "");
    let before = texts(&rt);
    let hidden = |rt: &Runtime<Gallery>| {
        let all = new_texts(rt, &before).into_iter();
        all.filter(|text| text.to_lowercase().contains("hid"))
            .count()
    };
    assert_eq!(hidden(&rt), 0);
    search(&mut rt, "qqqzzz");
    assert!(rows(&rt).is_empty());
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
    assert!(shows(&mut rt, &record));
    assert!(hidden(&rt) > 0, "{:?}", new_texts(&rt, &before));
    search(&mut rt, "");
    assert_eq!(hidden(&rt), 0);
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
}

/// `LWB-021`, `LWB-022`, J2.1, J2.2, J2.3: answers of the record before are thrown away, in whatever
/// order they come, and the page says so; no panel shows them under the name of the other.
#[test]
fn lwb021_late_answers_are_discarded() {
    let all = records(&[0, 1, 2]);
    let [first, a, b] = all.as_slice() else {
        panic!("three records")
    };
    for backwards in [true, false] {
        let mut rt = page();
        choose(&mut rt, first);
        hold(&mut rt);
        choose(&mut rt, a);
        assert!(
            both_load(&mut rt),
            "{:?} {:?}",
            history(&mut rt),
            note(&mut rt)
        );
        choose(&mut rt, b);
        assert!(both_load(&mut rt));
        let before = texts(&rt);
        deliver(&mut rt, a, backwards);
        assert!(both_load(&mut rt));
        // A line that only counts on does not say that an answer was thrown away.
        let plain = |text: &String| text.replace(|sign: char| sign.is_ascii_digit(), "");
        let known: Vec<_> = before.iter().map(plain).collect();
        let new = new_texts(&rt, &before);
        let told = new
            .iter()
            .any(|text| !known.contains(&plain(text)) || text.to_lowercase().contains("discard"));
        assert!(told, "the page says nothing: {new:?}");
        let foreign = note(&mut rt)
            .into_iter()
            .filter(|text| !b.note.contains(text));
        let foreign: Vec<_> = foreign.filter(|text| a.note.contains(text)).collect();
        assert!(foreign.is_empty(), "{foreign:?}");
        assert_ne!(chart(&rt), a.chart);
        deliver(&mut rt, b, backwards);
        assert!(shows(&mut rt, b));
    }
    let mut rt = page();
    choose(&mut rt, first);
    hold(&mut rt);
    choose(&mut rt, a);
    choose(&mut rt, b);
    deliver(&mut rt, b, false);
    deliver(&mut rt, a, false);
    assert!(shows(&mut rt, b));
}

/// `LWB-020`, `LWB-021`, J2.4: after A, B, A the answers of the first selection of A are outdated.
#[test]
fn lwb021_an_older_request_for_the_same_record_is_outdated() {
    let all = records(&[0, 1, 2]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    choose(&mut rt, &all[2]);
    // Which end of the list holds the newest requests shows in where those of B stand.
    let newest_last = held(&rt)[0].words.contains(&all[1].name);
    choose(&mut rt, &all[1]);
    assert_eq!(of(&rt, &all[1]).len(), 4);
    for _ in 0..2 {
        let own = of(&rt, &all[1]);
        let oldest = if newest_last { own.first() } else { own.last() };
        let place = oldest.expect("an old request").deliver;
        press_at(&mut rt, place);
        assert!(both_load(&mut rt));
    }
    deliver(&mut rt, &all[1], false);
    assert!(shows(&mut rt, &all[1]));
}

/// `LWB-022`: one part waits while the other one is there.
#[test]
fn lwb022_each_part_waits_for_itself() {
    let all = records(&[0, 1]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    let own = of(&rt, &all[1]);
    let one = own
        .iter()
        .find(|one| is_note(one))
        .expect("the note is asked for");
    press_at(&mut rt, one.deliver);
    assert_eq!(note(&mut rt), all[1].note);
    assert!(loads(&history(&mut rt)));
}

/// `LWB-023`, J3.1, J3.2: a failed history shows its reason and can be asked for again beside the
/// record's name, also in a low window; the note is not touched.
#[test]
fn lwb023_a_failed_part_can_be_asked_for_again() {
    let all = records(&[0, 1]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    let note_before = note(&mut rt);
    let before = history(&mut rt);
    let own = of(&rt, &all[1]);
    let one = own
        .iter()
        .find(|one| !is_note(one))
        .expect("the history is asked for");
    press_at(&mut rt, one.fail);
    let failed = history(&mut rt);
    assert!(!loads(&failed));
    // The button that asks again is no reason.
    let reason = failed
        .iter()
        .filter(|text| !before.contains(text) && !text.to_lowercase().contains("retry"));
    assert!(reason.count() > 0, "no reason in {failed:?}");
    assert_eq!(note(&mut rt), note_before);

    helpers::resize(&mut rt, (1_400.0, 560.0));
    let place = panel(&mut rt, BOARD, "history");
    let retry = named(&rt, &["button"], &["retry"]);
    let (_, retry) = retry
        .iter()
        .find(|(_, rect)| helpers::contains(place, *rect))
        .unwrap();
    assert!(
        retry[1] + retry[3] <= place[1] + place[3] + 1.0,
        "Retry is cut off"
    );
    let all_texts = rt.elements().into_iter();
    let name = all_texts
        .filter(|e| helpers::contains(place, e.rect))
        .find(|e| {
            let text = e.text.as_deref().unwrap_or_default();
            text.contains(&all[1].name) && beside(*retry, e.rect)
        });
    assert!(name.is_some(), "Retry does not stand beside the name");
    helpers::resize(&mut rt, SIZE);

    let count = held(&rt).len();
    press_button(&mut rt, &["retry"]);
    assert_eq!(held(&rt).len(), count + 1);
    assert!(loads(&history(&mut rt)));
    deliver(&mut rt, &all[1], false);
    assert!(shows(&mut rt, &all[1]));
}

/// `LWB-021`, `LWB-023`, J3.3: an outdated request that fails changes nothing.
#[test]
fn lwb023_an_outdated_failure_changes_nothing() {
    let all = records(&[0, 1, 2]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    choose(&mut rt, &all[2]);
    for _ in 0..2 {
        let place = of(&rt, &all[1])[0].fail;
        press_at(&mut rt, place);
        assert!(both_load(&mut rt));
    }
    deliver(&mut rt, &all[2], false);
    assert!(shows(&mut rt, &all[2]));
}

/// `LWB-024`, J2.5: turning the holding off delivers what is held; then each request is answered at
/// once. The order of the deliveries leaves no trace that the contract names, so it is not checked.
#[test]
fn lwb024_turning_it_off_delivers_what_is_held() {
    let all = records(&[0, 1, 2]);
    let mut rt = page();
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    choose(&mut rt, &all[1]);
    choose(&mut rt, &all[2]);
    hold(&mut rt);
    assert!(held(&rt).is_empty());
    assert!(shows(&mut rt, &all[2]));
    choose(&mut rt, &all[1]);
    assert!(held(&rt).is_empty() && shows(&mut rt, &all[1]));
}

/// `LWB-025`: twelve requests are held at most; then the oldest one that no part waits for goes.
#[test]
fn lwb025_at_most_twelve_requests_are_held() {
    let all = records(&[0, 1, 2, 3, 4, 5, 6, 7]);
    let mut rt = open(customers(), (1_400.0, 1_800.0));
    choose(&mut rt, &all[0]);
    hold(&mut rt);
    // Six records with two parts each are exactly twelve.
    for record in &all[1..7] {
        choose(&mut rt, record);
    }
    assert_eq!(held(&rt).len(), 12);
    assert_eq!(of(&rt, &all[1]).len(), 2);
    choose(&mut rt, &all[7]);
    assert_eq!(held(&rt).len(), 12);
    assert!(of(&rt, &all[1]).is_empty());
    for record in &all[2..] {
        assert_eq!(of(&rt, record).len(), 2, "{}", record.name);
    }
    deliver(&mut rt, &all[7], false);
    assert!(shows(&mut rt, &all[7]));
}

/// `LWB-030`, J4.1, J4.2: accepted edits show in the chart and the names at once and ask for
/// nothing; so do undo and redo.
#[test]
fn lwb030_an_edit_shows_at_once() {
    let record = records(&[1]).remove(0);
    let mut rt = page();
    choose(&mut rt, &record);
    hold(&mut rt);
    for value in ["7531", "8642"] {
        assert!(!record.chart.contains(value));
    }
    write_cell(&mut rt, 1, "orders", "7531");
    let with_orders = chart(&rt);
    assert!(with_orders.contains("7531"), "{with_orders}");
    write_cell(&mut rt, 1, "target", "8642");
    let with_target = chart(&rt);
    assert!(with_target.contains("7531") && with_target.contains("8642"));
    press_button(&mut rt, &["undo"]);
    assert_eq!(chart(&rt), with_orders);
    press_button(&mut rt, &["redo"]);
    assert_eq!(chart(&rt), with_target);
    press_button(&mut rt, &["undo"]);
    press_button(&mut rt, &["undo"]);
    assert_eq!(chart(&rt), record.chart);

    write_cell(&mut rt, 1, "name", "Xyzzy Ltd");
    for panel in [history(&mut rt), note(&mut rt)] {
        assert!(
            !panel.iter().any(|text| text.contains(&record.name)),
            "{panel:?}"
        );
    }
    assert!(
        history(&mut rt)
            .iter()
            .any(|text| text.contains("Xyzzy Ltd"))
    );
    assert!(held(&rt).is_empty(), "an edit asks for something");
    assert_eq!(linked(&rt).as_ref(), Some(&record.id));
}
