//! The editor of a source text and the table of values beside a drawing (`edit-beside@v2`), without a
//! window: what the keys and the buttons do.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "patterns", feature = "data-grid"))]

use rune_kit_extended::model::base::{Id, MOST_AIDED, SourceHint, SourceMistake, SourceOption};
use rune_kit_extended::model::grid::{ColumnSpec, Editor, EntryTable};
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Ime, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{EntryEditor, EntryState};
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

#[path = "support/window.rs"]
mod window;

use window::{click, focused, has, node, press, press_with, rect, save, settle, tab_to, type_text};

const SIZE: (f32, f32) = (700.0, 700.0);
const NAMES: [&str; 3] = ["red", "green", "greenish blue"];
const CTRL: Mods = Mods {
    shift: false,
    cmd: false,
    alt: false,
    ctrl: true,
    logo: false,
};

struct App {
    kit: Kit,
    draft: SourceDraft,
    listens: bool,
    changes: usize,
    table: EntryState,
    sums: Vec<f64>,
}

fn sum(table: &EntryTable) -> f64 {
    let values = table.numbers(&Id::new("n")).unwrap();
    values.into_iter().flatten().sum()
}

fn run(text: &str, listens: bool) -> Runtime<App> {
    let column = |id: &str, title: &str, editor| ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width: 120.0,
        editor: Some(editor),
        aggregate: None,
    };
    let columns = vec![
        column("name", "Name", Editor::Text),
        column("n", "Number", Editor::Decimal),
    ];
    let table = EntryTable::read(columns, &[&["a", "1"], &["b", "2"]]).unwrap();
    let app = App {
        kit: Kit::neutral(false),
        draft: SourceDraft::new(text),
        listens,
        changes: 0,
        table: EntryState::new("t", table),
        sums: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, SIZE, Env::new(false, 1.0));
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut editor = SourceEditor::new("s", "Color", &app.draft)
        .suggest(|text, caret| {
            let from = text[..caret]
                .rfind(['\n', '\t', ' '])
                .map_or(0, |at| at + 1);
            NAMES
                .map(|name| SourceOption::new(name, "a color", from..caret, name))
                .into()
        })
        .guide(vec![SourceHint::new("red", "a color by its name")]);
    if app.listens {
        editor = editor.on_change(
            |app: &mut App| Some(&mut app.draft),
            |app, _| {
                app.changes += 1;
                let known = app.draft.text().lines().all(|line| NAMES.contains(&line));
                let mistake = || SourceMistake::new(0..1, "Not a color.");
                app.draft.set_mistake((!known).then(mistake));
            },
        );
    }
    let editor = editor.build_in(&app.kit, &mut layer);
    let table = EntryEditor::new(
        "Values",
        |app: &App| &app.table,
        |app: &mut App| &mut app.table,
        |app: &mut App, _| {
            let sum = sum(app.table.table());
            app.sums.push(sum);
        },
    )
    .build(app, &app.kit);
    let page = col().w_full().h_full().padding(16.0).gap(16.0);
    page.child(editor).child(table).children(layer)
}

fn text(rt: &Runtime<App>) -> String {
    rt.state.draft.text().to_owned()
}

fn shown(rt: &Runtime<App>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

#[test]
fn a_word_is_completed_with_the_keys() {
    let mut rt = run("", true);
    click(&mut rt, "s/text");
    assert!(!has(&mut rt, "Suggestions"));
    type_text(&mut rt, "gr");
    assert!(has(&mut rt, "Suggestions"));
    let [_, y, _, h] = rect(&rt, "s/text");
    let list = node(&mut rt, "list-box", "Suggestions");
    let top = list["bounds"][1].as_f64().unwrap() as f32;
    assert!(y < top && top < y + h, "It stands at the caret: {list}");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(text(&rt), "greenish blue");
    assert!(!has(&mut rt, "Suggestions"));
    // One step back is what was typed.
    press_with(&mut rt, Key::Text("z".into()), CTRL);
    assert_eq!(text(&rt), "gr");
}

/// `EDB-013`: a browser, a phone and an input method give letters without a key.
#[test]
fn the_list_stands_at_a_word_typed_without_keys() {
    let list = |rt: &mut Runtime<App>| {
        let list = node(rt, "list-box", "Suggestions");
        [0, 1].map(|i| list["bounds"][i].as_f64().unwrap() as f32)
    };
    let mut rt = run("red", true);
    click(&mut rt, "s/text");
    press_with(&mut rt, Key::End, CTRL);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "gr");
    let by_keys = list(&mut rt);
    // Below the second of two lines, and not at the edge of the field.
    let [_, y, _, h] = rect(&rt, "input");
    assert!(
        by_keys[1] > y + h && by_keys[1] < y + h + 16.0,
        "{by_keys:?}"
    );
    let other = [("red", true), ("red\n", false)];
    for (text, enter) in other {
        for settled in [true, false] {
            let mut rt = run(text, true);
            click(&mut rt, "s/text");
            press_with(&mut rt, Key::End, CTRL);
            if enter && settled {
                press(&mut rt, Key::Enter);
            } else if enter {
                rt.ime(Ime::Commit("\n".into()));
            }
            for sign in ["g", "r"] {
                rt.ime(Ime::Commit(sign.into()));
                if settled {
                    settle(&mut rt);
                }
            }
            settle(&mut rt);
            let found = list(&mut rt);
            let near = (0..2).all(|i| (found[i] - by_keys[i]).abs() < 2.0);
            assert!(near, "{text:?} {settled}: {found:?}, not {by_keys:?}");
        }
    }
}

#[test]
fn the_list_stands_at_a_word_after_tabs_and_wide_signs() {
    for before in ["\t\t", "red\t", "漢字漢字 "] {
        let mut rt = run(before, true);
        click(&mut rt, "s/text");
        press_with(&mut rt, Key::End, CTRL);
        let left = |rt: &mut Runtime<App>| {
            let list = node(rt, "list-box", "Suggestions");
            list["bounds"][0].as_f64().unwrap() as f32
        };
        for sign in ["g", "r"] {
            rt.ime(Ime::Commit(sign.into()));
        }
        settle(&mut rt);
        let typed = left(&mut rt);
        press(&mut rt, Key::Escape);
        press_with(&mut rt, Key::Text(" ".into()), CTRL);
        settle(&mut rt);
        // The list that is asked for stands at the caret, two letters after the word.
        let asked = left(&mut rt);
        let apart = asked - typed;
        assert!((-2.0..=20.0).contains(&apart), "{before:?}: {apart}");
    }
}

/// `EDB-017`
#[test]
fn a_new_name_is_not_replaced() {
    let mut rt = run("", true);
    click(&mut rt, "s/text");
    // Nothing is chosen in the list yet.
    type_text(&mut rt, "gree");
    press(&mut rt, Key::Enter);
    assert_eq!(text(&rt), "gree\n");
    // "green" is a color, and the start of another one.
    type_text(&mut rt, "green");
    assert!(!has(&mut rt, "Suggestions"));
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "re");
    press(&mut rt, Key::Tab);
    assert_eq!(text(&rt), "gree\ngreen\nred");
}

#[test]
fn the_list_opens_on_request_and_closes_with_escape() {
    let mut rt = run("", true);
    click(&mut rt, "s/text");
    press_with(&mut rt, Key::Text(" ".into()), CTRL);
    assert!(has(&mut rt, "Suggestions"));
    press(&mut rt, Key::Escape);
    assert!(!has(&mut rt, "Suggestions"));
    assert_eq!(text(&rt), "");
    // Without a list the keys write as ever.
    press(&mut rt, Key::Enter);
    assert_eq!(text(&rt), "\n");
}

#[test]
fn a_mistake_is_said_and_the_buttons_lead_back() {
    let mut rt = run("red", true);
    assert_eq!(shown(&rt, "s/status"), "Drawn as written");
    click(&mut rt, "s/text");
    press(&mut rt, Key::End);
    type_text(&mut rt, "x");
    let said = shown(&rt, "s/status");
    assert!(said.starts_with("Line 1, column 1: Not a color."), "{said}");
    click(&mut rt, "s/undo");
    assert_eq!(text(&rt), "red");
    click(&mut rt, "s/redo");
    assert_eq!(text(&rt), "redx");
    click(&mut rt, "s/reset");
    assert_eq!(text(&rt), "red");
    assert_eq!(shown(&rt, "s/status"), "Drawn as written");
    assert!(rt.state.changes >= 4);
}

/// `NTS-005`: a mistake that does not keep the text from being drawn is said without more.
#[test]
fn a_mistake_in_a_drawn_text_does_not_speak_of_the_last_one() {
    let mut rt = run("red", true);
    let mistake = SourceMistake::new(0..3, "Nothing has this name.");
    rt.state.draft.set_mistake(Some(mistake.clone()));
    settle(&mut rt);
    let older = "The drawing shows the last state without a mistake.";
    assert!(shown(&rt, "s/status").ends_with(older));
    rt.state.draft.set_mistake(Some(mistake.still_drawn()));
    settle(&mut rt);
    assert_eq!(
        shown(&rt, "s/status"),
        "Line 1, column 1: Nothing has this name."
    );
}

#[test]
fn the_help_opens_and_puts_a_line_into_the_text() {
    let mut rt = run("", true);
    // The buttons are one stop, with the arrow keys between them.
    tab_to(&mut rt, "s/copy");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(rt.find("s/help/0").is_some());
    click(&mut rt, "s/help/0");
    assert_eq!(text(&rt), "red");
}

#[test]
fn without_a_handler_the_text_can_only_be_read() {
    let mut rt = run("red", false);
    click(&mut rt, "s/text");
    type_text(&mut rt, "x");
    assert_eq!(text(&rt), "red");
    assert!(rt.find("s/next").is_none());
}

/// `EDB-060`
#[test]
fn debug_output_holds_no_content() {
    let rt = run("secret", true);
    let told = format!("{:?} {:?}", rt.state.draft, rt.state.table);
    let table = format!("{:?}", rt.state.table.table());
    assert!(!told.contains("secret") && !table.contains("Text(") && !table.contains("Number"));
}

/// `EDB-016`
#[test]
fn a_long_text_gets_no_options() {
    let mut rt = run(&"\n".repeat(MOST_AIDED + 1), true);
    click(&mut rt, "s/text");
    press_with(&mut rt, Key::Text(" ".into()), CTRL);
    assert!(!has(&mut rt, "Suggestions"));
}

/// A line of signs that are joined of many parts, which take seconds to draw.
fn dense() -> String {
    "క్ష్మీ".repeat(2_000)
}

#[test]
fn a_text_that_is_slow_to_draw_is_taken_back() {
    let mut rt = run("red", true);
    click(&mut rt, "s/text");
    press(&mut rt, Key::End);
    rt.paste(dense());
    settle(&mut rt);
    assert_eq!((text(&rt).as_str(), rt.state.changes), ("red", 0));
    let refused = "This was not taken: a line has too many signs that cannot be drawn quickly.";
    assert_eq!(shown(&rt, "s/status"), refused);
    // Redo does not bring it either, and neither does the host.
    press_with(&mut rt, Key::Text("y".into()), CTRL);
    assert!(!rt.state.draft.redo());
    assert!(!rt.state.draft.replace(0..0, &dense()));
    assert_eq!(text(&rt), "red");
    type_text(&mut rt, "x");
    assert_eq!((text(&rt).as_str(), rt.state.changes), ("redx", 1));
    assert!(!shown(&rt, "s/status").contains("not taken"));
}

#[test]
fn a_slow_text_of_the_host_shows_its_beginning_to_read() {
    let mut rt = run(&dense(), true);
    assert!(shown(&rt, "s/status").starts_with("This text can only be read"));
    click(&mut rt, "s/text");
    type_text(&mut rt, "x");
    press_with(&mut rt, Key::Text(" ".into()), CTRL);
    assert!(text(&rt) == dense() && rt.state.changes == 0);
    assert!(!has(&mut rt, "Suggestions"));
    // The host can give another one, and a reset does not lead back to the slow one.
    assert!(rt.state.draft.replace(0..dense().len(), "red"));
    settle(&mut rt);
    click(&mut rt, "s/text");
    type_text(&mut rt, "x");
    assert_eq!(rt.state.changes, 1);
    rt.state.draft.reset();
    assert!(text(&rt).len() < 10);
}

#[test]
fn a_value_is_typed_and_taken_back() {
    let mut rt = run("", true);
    // Down from the title to the second row, and to the number.
    let cell = node(&mut rt, "grid-cell", "2");
    let at: Vec<f32> = serde_json::from_value(cell["bounds"].clone()).unwrap();
    let (x, y) = (at[0] + at[2] / 2.0, at[1] + at[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    type_text(&mut rt, "40");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.sums.last(), Some(&41.0), "{}", focused(&rt));
    click(&mut rt, "t/undo");
    assert_eq!(rt.state.sums.last(), Some(&3.0));
    click(&mut rt, "t/redo");
    click(&mut rt, "t/remove-row");
    assert_eq!(rt.state.sums.last(), Some(&1.0));
    click(&mut rt, "t/reset");
    assert_eq!(rt.state.sums.last(), Some(&3.0));
}

/// The top of the line in which the byte `at` of this text is drawn.
fn top(rt: &Runtime<App>, key: &str, at: usize) -> f32 {
    rt.text_line(key, at).unwrap().rect[1]
}

const FIELD: &str = "s/text/scroll-scroll-area/scroll/input";
const NUMBERS: &str = "s/text/scroll-scroll-area/scroll/gutter/gutter-numbers";

/// The numbers as they stand in the field, and what is drawn in the line at this height.
fn number_at(rt: &Runtime<App>, y: f32) -> String {
    let numbers = rt.element_details(NUMBERS).unwrap();
    let numbers = numbers.displayed_text().unwrap_or_default().to_owned();
    let [x, _, width, _] = rect(rt, "gutter-numbers");
    let at = rt.text_offset_at(NUMBERS, x + width - 1.0, y).unwrap();
    let line = numbers[..at].matches('\n').count();
    numbers.split('\n').nth(line).unwrap().trim().to_owned()
}

/// Each line has its number at its start, and no other where it goes on below.
fn numbered(rt: &Runtime<App>) {
    let mut at = 0;
    for (n, line) in rt.state.draft.text().split('\n').enumerate() {
        let first = top(rt, FIELD, at);
        assert_eq!(number_at(rt, first + 8.0), (n + 1).to_string());
        let last = top(rt, FIELD, at + line.len());
        if last > first {
            assert_eq!(number_at(rt, first + 28.0), "", "below line {}", n + 1);
            assert_eq!(number_at(rt, last + 8.0), "", "end of line {}", n + 1);
        }
        at += line.len() + 1;
    }
}

#[test]
fn each_line_has_its_number() {
    let long = "red ".repeat(80);
    let solid = "r".repeat(300);
    let text = format!("red\n{long}\n\n{solid}\ngreen\n");
    let mut rt = run(&text, true);
    save(&mut rt, SIZE, "editing", "numbers");
    numbered(&rt);
    let wrapped = top(&rt, FIELD, 4 + long.len()) - top(&rt, FIELD, 0);
    assert!(wrapped > 40.0, "{wrapped}");
    save(&mut rt, SIZE, "editing", "numbers");
    click(&mut rt, "s/text");
    press_with(&mut rt, Key::End, CTRL);
    save(&mut rt, SIZE, "editing", "numbers-focus");
    type_text(&mut rt, "blue");
    settle(&mut rt);
    assert_eq!(rt.state.changes, 4);
    numbered(&rt);
    save(&mut rt, SIZE, "editing", "numbers-wrong");
    let wide = top(&rt, FIELD, 4 + long.len());
    rt.set_viewport((360.0, SIZE.1), 2.0);
    settle(&mut rt);
    numbered(&rt);
    assert!(
        top(&rt, FIELD, 4 + long.len()) > wide,
        "the lines did not break anew"
    );
}

#[test]
fn the_numbers_are_no_part_of_the_text() {
    let mut rt = run("red\ngreen", true);
    click(&mut rt, "s/text");
    let cmd = Mods {
        cmd: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Command('a'), cmd);
    press_with(&mut rt, Key::Command('c'), cmd);
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(copied.content().text(), "red\ngreen");
    let all = window::nodes(&mut rt);
    assert!(!all.iter().any(|node| node["value"] == "1\n2"));
}

#[test]
fn a_long_text_scrolls_with_its_numbers_to_the_caret() {
    let text = vec!["red"; 300].join("\n");
    let mut rt = run(&text, true);
    click(&mut rt, "s/text");
    press_with(&mut rt, Key::End, CTRL);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "green");
    settle(&mut rt);
    numbered(&rt);
    let [_, y, _, height] = rect(&rt, "s/text");
    let last = top(&rt, FIELD, rt.state.draft.text().len());
    assert!(last > y && last < y + height, "{last} {y} {height}");
}

#[test]
fn what_is_missing_after_empty_lines_is_named_where_it_is_marked() {
    let mut rt = run("red\ngreen\n\n", true);
    let mut look = |at: std::ops::Range<usize>| {
        let mistake = SourceMistake::new(at, "The end is missing.");
        rt.update(|app, _| app.draft.set_mistake(Some(mistake)));
        settle(&mut rt);
        let status = rt.element_details("s/status").unwrap();
        status.displayed_text().unwrap().to_owned()
    };
    assert!(look(11..11).starts_with("Line 2, column 6:"));
    // In the line itself the place is where it was.
    assert!(look(9..9).starts_with("Line 2, column 6:"));
    assert!(look(4..9).starts_with("Line 2, column 1:"));
}

#[test]
fn a_press_on_the_numbers_goes_into_the_field() {
    let mut rt = run("red\ngreen", true);
    let [x, y, ..] = rect(&rt, "gutter");
    for _ in 0..2 {
        rt.pointer_down(x + 8.0, y + 20.0);
        rt.pointer_up(x + 8.0, y + 20.0);
        settle(&mut rt);
        assert_eq!(focused(&rt), "input");
    }
}

#[test]
fn the_tab_key_and_a_screen_reader_pass_the_numbers() {
    for listens in [true, false] {
        let mut rt = run("red\ngreen", listens);
        let [x, y, width, _] = rect(&rt, "gutter");
        let within = window::nodes(&mut rt).into_iter().filter(|node| {
            let [left, top] = [0, 1].map(|at| node["bounds"][at].as_f64().unwrap() as f32);
            let wide = node["bounds"][2].as_f64().unwrap() as f32;
            (left - x).abs() < 2.0 && top >= y - 2.0 && wide <= width + 2.0 && top < y + 60.0
        });
        let within: Vec<_> = within.collect();
        assert!(within.is_empty(), "{within:?}");
        let mut stops = Vec::new();
        for _ in 0..12 {
            press(&mut rt, Key::Tab);
            stops.push(focused(&rt));
        }
        assert_eq!(stops.iter().any(|key| key == "input"), listens, "{stops:?}");
        assert!(!stops.iter().any(|key| key.contains("gutter")), "{stops:?}");
        if listens {
            tab_to(&mut rt, "input");
            save(&mut rt, SIZE, "editing", "numbers-tab");
        }
    }
}
