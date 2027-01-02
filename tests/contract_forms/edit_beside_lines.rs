//! `edit-beside@v2`, the numbers of the lines (`EDB-070` to `EDB-073`), journey EJ5.

use rune_kit_extended::model::base::SourceMistake;
use rune_kit_extended::rune::{Key, Runtime, clipboard};

use crate::common::{Picture, command, hold, said};
use crate::edit_beside_text::{App, SIZE, enter, input, red_runs, show, to_end};
use crate::support::{nodes, press, settle, type_text};

const NUMBERS: &str = "gutter-numbers";

/// The numbers beside the text, one piece for each row, and the rectangle that they fill.
fn gutter<A: 'static>(rt: &Runtime<A>) -> (Vec<String>, [f32; 4]) {
    let details = rt.element_details(NUMBERS).expect("the numbers");
    let text = details.displayed_text().unwrap_or("").to_owned();
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let mut all = all.filter(|e| e.path.ends_with(NUMBERS) || e.key.as_deref() == Some(NUMBERS));
    let place = all.next().expect("the numbers").rect;
    (text.split('\n').map(str::to_owned).collect(), place)
}

/// The middle of each row of the field, with the number of its line if the line begins there.
fn rows<A: 'static>(rt: &Runtime<A>, field: &str, text: &str) -> Vec<(f32, Option<usize>)> {
    let mut all = Vec::new();
    let mut next = Some(0);
    while let Some(at) = next {
        let row = rt.text_line(field, at).expect("a row of the text");
        let begins = at == 0 || text.as_bytes()[at - 1] == b'\n';
        let number = text[..at].matches('\n').count() + 1;
        let middle = row.rect[1] + row.rect[3] / 2.0;
        all.push((middle, begins.then_some(number)));
        next = row.next;
    }
    all
}

/// Compares the numbers with the rows of the text that are in sight, and gives the numbers that
/// are seen with their heights.
pub fn aligned<A: 'static>(rt: &Runtime<A>, key: &str, text: &str) -> Vec<(usize, f32)> {
    let field = input(rt, key);
    let wanted = rows(rt, &field, text);
    let (shown, [_, top, _, height]) = gutter(rt);
    let all = rt.elements();
    let window = all.iter().find(|e| e.path == field).unwrap().visible;
    #[allow(clippy::cast_precision_loss)]
    let step = height / shown.len() as f32;
    let mut seen = Vec::new();
    let inside = |y: f32| y > window[1] && y < window[1] + window[3];
    for (at, (middle, number)) in wanted.iter().enumerate() {
        if !inside(*middle) {
            continue;
        }
        #[allow(clippy::cast_precision_loss)]
        let beside: Vec<_> = (0..shown.len())
            .filter(|row| (top + step * (*row as f32 + 0.5) - middle).abs() < step / 2.0)
            .map(|row| shown[row].trim())
            .filter(|number| !number.is_empty())
            .collect();
        let wanted: Vec<_> = number.iter().map(usize::to_string).collect();
        assert_eq!(beside, wanted, "row {at} of {shown:?}");
        seen.extend(number.map(|number| (number, *middle)));
    }
    assert!(!seen.is_empty(), "no line in sight");
    seen
}

fn numbers(rt: &Runtime<App>) -> Vec<usize> {
    let all = aligned(rt, "e/text", rt.state.draft.text());
    all.into_iter().map(|(number, _)| number).collect()
}

/// A line that is longer than a field of 300 points is wide.
fn long() -> String {
    "several words ".repeat(12)
}

fn narrow(text: &str) -> App {
    let mut app = App::new(text);
    app.width = 300.0;
    app
}

/// `EDB-070`: numbers from one, none where a line goes on, one for an empty line and for the one
/// after the last line break.
#[test]
fn edb070_each_line_has_its_number() {
    let long = long();
    let unbroken = "x".repeat(200);
    let cases = [
        (String::new(), 1),
        ("one".to_owned(), 1),
        ("one\n".to_owned(), 2),
        ("\n\n".to_owned(), 3),
        (format!("one\n\n{long}\nlast\n"), 5),
        (format!("{unbroken}\nlast"), 2),
    ];
    for takes in [true, false] {
        for (text, lines) in &cases {
            let mut app = narrow(text);
            app.rows = (4, 40);
            app.takes = takes;
            let rt = show(app);
            let wanted: Vec<_> = (1..=*lines).collect();
            assert_eq!(numbers(&rt), wanted, "{text:?}, takes changes: {takes}");
        }
    }
}

/// `EDB-070`: the long line of the cases above really goes on in further rows.
#[test]
fn edb070_a_long_line_has_one_number() {
    let text = format!("{}\nlast", long());
    let mut app = narrow(&text);
    app.rows = (4, 40);
    let rt = show(app);
    let field = input(&rt, "e/text");
    let rows = rows(&rt, &field, &text);
    assert!(rows.len() > 3, "{rows:?}");
    assert_eq!(numbers(&rt), [1, 2]);
}

/// `EDB-071`, EJ5.2: after each change of the text and of the width.
#[test]
fn edb071_numbers_follow_the_text_and_the_width() {
    let mut app = narrow(&format!("one\n{}\nlast", long()));
    app.rows = (4, 60);
    app.width = 600.0;
    let mut rt = show(app);
    let wide = aligned(&rt, "e/text", rt.state.draft.text());
    rt.state.width = 240.0;
    settle(&mut rt);
    let slim = aligned(&rt, "e/text", rt.state.draft.text());
    assert_eq!(numbers(&rt), [1, 2, 3]);
    assert!(
        slim[2].1 - slim[0].1 > wide[2].1 - wide[0].1 + 10.0,
        "the long line takes more rows: {wide:?} {slim:?}"
    );
    enter(&mut rt);
    for (key, lines) in [(Key::Enter, 4), (Key::Enter, 5), (Key::Backspace, 4)] {
        press(&mut rt, key);
        assert_eq!(numbers(&rt), (1..=lines).collect::<Vec<_>>());
    }
    // A line that begins to go on while it is written.
    for _ in 0..8 {
        type_text(&mut rt, "words ");
        assert_eq!(numbers(&rt), [1, 2, 3, 4]);
    }
    rt.state.width = 500.0;
    settle(&mut rt);
    assert_eq!(numbers(&rt), [1, 2, 3, 4]);
}

/// `EDB-071`: the window itself gets narrower.
#[test]
fn edb071_a_narrower_window() {
    let mut app = App::new(&format!("one\n{}\nlast", long()));
    app.rows = (4, 60);
    app.width = 900.0;
    let mut rt = show(app);
    rt.state.width = 320.0;
    rt.set_viewport((320.0, SIZE.1), 1.0);
    settle(&mut rt);
    assert_eq!(numbers(&rt), [1, 2, 3]);
}

/// `EDB-071`, EJ5.2: numbers and text scroll together, and the line of the caret stays in sight.
#[test]
fn edb071_numbers_scroll_with_the_text() {
    for takes in [true, false] {
        let lines: Vec<_> = (0..60).map(|_| "line".to_owned()).collect();
        let mut app = App::new(&lines.join("\n"));
        app.rows = (4, 8);
        app.takes = takes;
        let mut rt = show(app);
        assert_eq!(numbers(&rt).first(), Some(&1));
        let field = input(&rt, "e/text");
        let all = rt.elements();
        let [left, top, width, height] = all.iter().find(|e| e.path == field).unwrap().visible;
        let (x, y) = (left + width / 2.0, top + height / 2.0);
        // Some of these ways end between two lines.
        for way in [50.0, 133.0, 77.0] {
            rt.wheel(x, y, way);
            settle(&mut rt);
            let _ = numbers(&rt);
        }
        let moved = numbers(&rt)[0];
        let back = if moved == 1 { -1.0 } else { 1.0 };
        rt.wheel(x, y, 260.0 * back);
        settle(&mut rt);
        assert!(moved > 1 || numbers(&rt)[0] > 1, "the field scrolls");
    }
}

/// `EDB-071`, EJ5.2: lines that are added at the end.
#[test]
fn edb071_the_line_of_the_caret_stays_in_sight() {
    let mut app = App::new("line");
    app.rows = (3, 6);
    let mut rt = show(app);
    enter(&mut rt);
    for line in 2..=20 {
        press(&mut rt, Key::Enter);
        type_text(&mut rt, "x");
        assert_eq!(numbers(&rt).last(), Some(&line));
    }
    for _ in 0..19 {
        press(&mut rt, Key::Up);
    }
    assert_eq!(numbers(&rt).first(), Some(&1));
    to_end(&mut rt);
    assert_eq!(numbers(&rt).last(), Some(&20));
}

/// `EDB-072`, EJ5.1: the message, the number and the mark mean the same line, and only this number
/// has the color of a mistake.
#[test]
fn edb072_the_number_of_the_mistake() {
    let text = format!("one\n{}\n\nsome w#rd\nlast", long());
    let at = text.find('#').unwrap();
    let cause = "No such sign.";
    let mut app = narrow(&text);
    app.rows = (4, 40);
    let mistake = SourceMistake::new(at..at + 1, cause);
    app.draft.set_mistake(Some(mistake));
    let mut rt = show(app);
    let all = said(&mut rt);
    let message = all.iter().find(|t| t.contains(cause)).unwrap();
    // The fourth line, and its seventh letter.
    let (line, column) = (message.find('4').unwrap(), message.find('7').unwrap());
    assert!(line < column, "{message}");
    let picture = Picture::of(&mut rt, (300.0, SIZE.1));
    let seen = aligned(&rt, "e/text", &text);
    assert_eq!(seen.len(), 5);
    let (_, [left, _, width, _]) = gutter(&rt);
    let field = input(&rt, "e/text");
    let height = rt.text_line(&field, at).unwrap().rect[3];
    for (number, middle) in seen {
        let row = [left, middle - height / 2.0, width, height];
        let red = red_runs(&picture, row).iter().any(|run| *run > 0.0);
        assert_eq!(red, number == 4, "number {number}");
    }
}

/// `EDB-072`: a mistake without a place colors no number.
#[test]
fn edb072_a_mistake_without_a_place() {
    let mut app = narrow("one\ntwo");
    let mistake = SourceMistake::anywhere("Something is wrong.");
    app.draft.set_mistake(Some(mistake));
    let mut rt = show(app);
    assert!(
        said(&mut rt)
            .iter()
            .any(|t| t.contains("Something is wrong."))
    );
    let picture = Picture::of(&mut rt, (300.0, SIZE.1));
    let (_, place) = gutter(&rt);
    assert!(red_runs(&picture, place).iter().all(|run| *run < 0.1));
}

/// `EDB-073`: a column counts the letters from the start of the line, not the bytes.
#[test]
fn edb073_a_column_counts_letters() {
    let text = "äöü\näö#";
    let at = text.find('#').unwrap();
    let mut app = App::new(text);
    app.draft
        .set_mistake(Some(SourceMistake::new(at..at + 1, "No.")));
    let mut rt = show(app);
    let all = said(&mut rt);
    let message = all.iter().find(|t| t.contains("No.")).unwrap();
    let digits: Vec<_> = message
        .split(|sign: char| !sign.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .collect();
    assert_eq!(digits, ["2", "3"], "{message}");
}

/// `EDB-073`, EJ5.3: all that is copied is the text, also after a drag from the numbers on.
#[test]
fn edb073_numbers_are_not_copied() {
    let text = "one\n\ntwo\nthree";
    let mut rt = show(App::new(text));
    let board = clipboard::memory();
    rt.use_clipboard(&board);
    enter(&mut rt);
    command(&mut rt, 'a');
    command(&mut rt, 'c');
    let copied = board.content().map(|c| c.text().to_owned());
    assert_eq!(copied.as_deref(), Some(text));
    let (_, [left, top, width, height]) = gutter(&rt);
    let x = left + width / 2.0;
    hold(&mut rt, (x, top + 2.0), (x, top + height - 2.0));
    rt.pointer_up(x, top + height - 2.0);
    settle(&mut rt);
    command(&mut rt, 'c');
    let copied = board
        .content()
        .map_or_else(String::new, |c| c.text().to_owned());
    assert!(
        !copied.contains(|sign: char| sign.is_ascii_digit()),
        "{copied}"
    );
}

/// `EDB-073`: a screen reader gets the text, not the numbers.
#[test]
fn edb073_numbers_are_not_told() {
    let mut rt = show(App::new("one\ntwo\nthree"));
    let (shown, _) = gutter(&rt);
    assert_eq!(shown.iter().filter(|n| !n.trim().is_empty()).count(), 3);
    for node in nodes(&mut rt) {
        for field in ["name", "value", "description"] {
            let told = node[field].as_str().unwrap_or("").trim();
            assert!(
                told.is_empty() || told.contains(|sign: char| !"123\n ".contains(sign)),
                "{node:#?}"
            );
        }
    }
}
