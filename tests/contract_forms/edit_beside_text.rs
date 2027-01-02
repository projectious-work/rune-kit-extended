//! `edit-beside@v2`, a text beside what it draws (`EDB-001` to `EDB-004`, `EDB-010` to `EDB-017`,
//! `EDB-050` to `EDB-053`, `EDB-060`), journeys EJ1 and EJ2.

use rune_kit_extended::model::base::{
    MOST_AIDED, SourceHint, SourceMistake, SourceOption, fitting,
};
use rune_kit_extended::rune::clipboard;
use rune_kit_extended::rune::{Cx, El, Key, KeyEvent, Runtime, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::SourceMessages;
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use crate::common::{
    Picture, announced, bounds, click_at, command, focus_in, focus_node, has_state, is_there,
    light, like, middle, mods, only_replaced, outside, page, paste, replaced, said, says, tab_into,
    told, window, words,
};
use crate::support::{nodes, press, press_with, rect, settle, type_text};

pub const SIZE: (f32, f32) = (900.0, 1000.0);

pub struct App {
    pub draft: SourceDraft,
    pub kit: Kit,
    /// Whether the application takes changes.
    pub takes: bool,
    /// The sign that the application reports as a mistake.
    pub wrong: Option<char>,
    /// The text at each change.
    pub seen: Vec<String>,
    pub options: Vec<&'static str>,
    pub hints: Vec<SourceHint>,
    pub rows: (usize, usize),
    pub most: Option<usize>,
    pub width: f32,
}

impl App {
    pub fn new(text: &str) -> Self {
        Self {
            draft: SourceDraft::new(text),
            kit: light(),
            takes: true,
            wrong: Some('#'),
            seen: Vec::new(),
            options: Vec::new(),
            hints: Vec::new(),
            rows: (4, 12),
            most: None,
            width: 600.0,
        }
    }

    fn with_options(text: &str) -> Self {
        Self {
            options: vec!["zalpha", "alpha", "alpine", "beta"],
            ..Self::new(text)
        }
    }
}

/// Every option for the word before the caret, also those that do not fit: the editor chooses.
fn options(names: &[&'static str], text: &str, caret: usize) -> Vec<SourceOption> {
    let before = &text[..caret];
    let start = before
        .rfind(|sign: char| !sign.is_alphabetic())
        .map_or(0, |at| {
            at + before[at..].chars().next().map_or(1, char::len_utf8)
        });
    let all = names.iter().filter(|name| **name != "()");
    let mut all: Vec<_> = all
        .map(|name| SourceOption::new(*name, "a name", start..caret, *name))
        .collect();
    if names.contains(&"()") {
        all.push(SourceOption::new("brackets", "a pair", start..caret, "()").back(1));
    }
    all
}

fn changed(app: &mut App) {
    app.seen.push(app.draft.text().to_owned());
    let at = app.wrong.and_then(|sign| app.draft.text().find(sign));
    let mistake = at.map(|at| SourceMistake::new(at..at + 1, "A sign that nobody knows."));
    app.draft.set_mistake(mistake);
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut editor = SourceEditor::new("e", "Rules", &app.draft).rows(app.rows.0, app.rows.1);
    if let Some(most) = app.most {
        editor = editor.max_len(most);
    }
    if !app.options.is_empty() {
        let names = app.options.clone();
        editor = editor.suggest(move |text, caret| options(&names, text, caret));
    }
    if !app.hints.is_empty() {
        editor = editor.guide(app.hints.clone());
    }
    if app.takes {
        editor = editor.on_change(|app: &mut App| Some(&mut app.draft), |app, _| changed(app));
    }
    let body = editor.build_in(&app.kit, &mut layer);
    let drawing = text(format!("drawn:{}", app.draft.text()));
    page(col().w(app.width).child(body).child(drawing), layer)
}

pub fn show(app: App) -> Runtime<App> {
    let size = (app.width.min(SIZE.0), SIZE.1);
    window(app, view, size)
}

/// Goes into the field and to the end of its text.
pub fn enter(rt: &mut Runtime<App>) {
    tab_into(rt, "e/text");
    to_end(rt);
}

pub fn to_end(rt: &mut Runtime<App>) {
    press_with(rt, Key::End, mods(|m| (m.cmd, m.ctrl) = (true, true)));
}

fn back(rt: &mut Runtime<App>, button: &str) {
    let place = middle(rect(rt, button));
    click_at(rt, place);
}

/// The names in the list at the caret that hold one of the options, from above, with their places.
fn offered(rt: &mut Runtime<App>) -> Vec<(&'static str, [f32; 4], bool)> {
    let names = rt.state.options.clone();
    let mut all = Vec::new();
    for node in nodes(rt) {
        let role = node["role"].as_str().unwrap_or("");
        if !["list-box-option", "option", "menu-item"].contains(&role) {
            continue;
        }
        let name = words(&node["name"]);
        let first = name.split_whitespace().next().unwrap_or("").to_owned();
        let found = names.iter().find(|n| first.trim_matches(',') == **n);
        if let Some(found) = found {
            all.push((*found, bounds(&node), has_state(&node, "selected")));
        }
    }
    all.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    all
}

fn offers(rt: &mut Runtime<App>) -> Vec<&'static str> {
    offered(rt).into_iter().map(|(name, ..)| name).collect()
}

fn choice(rt: &mut Runtime<App>) -> Option<&'static str> {
    let mut all = offered(rt).into_iter().filter(|(.., chosen)| *chosen);
    all.next().map(|(name, ..)| name)
}

fn ctrl_space(rt: &mut Runtime<App>) {
    let key = Key::Text(" ".to_owned());
    press_with(rt, key, mods(|m| (m.cmd, m.ctrl) = (true, true)));
}

fn alt_down(rt: &mut Runtime<App>) {
    press_with(rt, Key::Down, mods(|m| m.alt = true));
}

fn text_of(rt: &Runtime<App>) -> &str {
    rt.state.draft.text()
}

/// `EDB-001`, EJ1: the application hears of each change with the key, and the next frame draws it.
#[test]
fn edb001_a_change_is_told_in_the_same_step() {
    let mut rt = show(App::new("a"));
    enter(&mut rt);
    for (sign, now) in [("b", "ab"), ("c", "abc")] {
        rt.key(KeyEvent {
            key: Key::Text(sign.to_owned()),
            mods: mods(|_| ()),
        });
        assert_eq!(rt.state.seen.last().map(String::as_str), Some(now));
        rt.frame(1.0 / 60.0);
        assert!(says(&mut rt, &format!("drawn:{now}")));
    }
    assert_eq!(rt.state.seen, ["ab", "abc"]);
}

/// `EDB-002`, `EDB-052`, EJ1: the message has line, column and cause, and a screen reader gets it.
#[test]
fn edb002_a_mistake_is_said_with_line_and_column() {
    // The wrong sign is the third one of the second line; the first line has other numbers.
    let mut rt = show(App::new("first\nab"));
    enter(&mut rt);
    let _ = told(&mut rt);
    type_text(&mut rt, "#");
    let now = told(&mut rt);
    let cause = "A sign that nobody knows.";
    assert!(now.iter().any(|t| t.contains(cause)), "{now:?}");
    let all = said(&mut rt);
    let message = all.iter().find(|t| t.contains(cause)).unwrap();
    let place = message.replace(cause, "");
    assert!(place.contains('2') && place.contains('3'), "{message}");
    assert!(!place.contains('1'), "{message}");
    assert!(like(&SourceMessages::default().mistake, message));
    // Without the mistake the message goes.
    press(&mut rt, Key::Backspace);
    assert!(!says(&mut rt, cause));
    assert!(says(&mut rt, &SourceMessages::default().fine));
}

/// Whether the color is the one of a mistake, a red.
pub fn is_red([red, green, blue]: [u8; 3]) -> bool {
    let red = i16::from(red);
    red > i16::from(green) + 60 && red > i16::from(blue) + 60
}

/// The longest run of red in each row of pixels within this rectangle of points, in points.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn red_runs(picture: &Picture, [left, top, width, height]: [f32; 4]) -> Vec<f32> {
    let place = |points: f32| (points * 2.0).max(0.0) as usize;
    let (right, end) = (place(left + width), place(top + height));
    (place(top)..end.min(picture.height))
        .map(|y| {
            let (mut best, mut run) = (0_usize, 0_usize);
            for x in place(left)..right.min(picture.width) {
                run = if is_red(picture.at(x, y)) { run + 1 } else { 0 };
                best = best.max(run);
            }
            best as f32 / 2.0
        })
        .collect()
}

/// The width of the columns within this rectangle that have red in them, in points.
fn red_columns(picture: &Picture, [left, top, width, height]: [f32; 4]) -> f32 {
    let mut all = 0.0;
    let mut x = left;
    while x < left + width {
        let column = red_runs(picture, [x, top, 0.5, height]);
        all += if column.iter().any(|run| *run > 0.0) {
            0.5
        } else {
            0.0
        };
        x += 0.5;
    }
    all
}

/// The path of the text field within the element `key`.
pub fn input<A: 'static>(rt: &Runtime<A>, key: &str) -> String {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let mut inside = all.filter(|e| format!("/{}/", e.path).contains(&format!("/{key}/")));
    let found = inside.find(|e| rt.text_line(&e.path, 0).is_some());
    found
        .unwrap_or_else(|| panic!("no text field in {key}"))
        .path
}

/// `EDB-002`: the place is marked by color and by a line under it, in its own line only. At the
/// end, where nothing stands, the last character before it is marked.
#[test]
fn edb002_the_place_is_marked_by_color_and_underline() {
    let words = "aaaa\naaaaaaaa\naaaa";
    let size = (600.0, SIZE.1);
    let plain = Picture::of(&mut show(App::new(words)), size);
    // The eight letters of the second line, then what is missing after the last one.
    for (at, marked) in [(5..13, 1), (18..18, 2)] {
        let mut app = App::new(words);
        let mistake = SourceMistake::new(at.clone(), "Wrong.");
        app.draft.set_mistake(Some(mistake));
        let mut rt = show(app);
        let picture = Picture::of(&mut rt, size);
        let field = input(&rt, "e/text");
        for (line, first) in [0, 5, 14].into_iter().enumerate() {
            let [left, top, width, height] = rt.text_line(&field, first).unwrap().rect;
            let part =
                |from: f32, share: f32| [left, top + height * from, width - 2.0, height * share];
            if line != marked {
                let red = red_runs(&picture, part(0.0, 1.0));
                assert!(red.iter().all(|run| *run < 0.1), "line {line} of {at:?}");
                continue;
            }
            // At the height of the letters the color is another one than without the mistake.
            assert!(picture.differs(&plain, part(0.3, 0.4)) > 4, "{at:?}");
            // Below the letters the line, which may also be a wavy or a dotted one: it takes at
            // least 40 percent of the columns of eight letters of at least 5 points each.
            let under = red_columns(&picture, part(0.78, 0.22));
            let wanted = if line == 1 { 16.0 } else { 1.5 };
            assert!(under >= wanted, "{at:?}: {under}");
        }
    }
}

/// `EDB-003`, EJ1: undo and redo step by step, and reset as one step.
#[test]
fn edb003_undo_redo_and_reset() {
    let mut rt = show(App::new("one"));
    let text_top = rect(&rt, "e/text")[1];
    for button in ["e/undo", "e/redo", "e/reset"] {
        let [_, top, _, height] = rect(&rt, button);
        assert!(top + height <= text_top + 0.5, "{button} is not above");
    }
    enter(&mut rt);
    type_text(&mut rt, "x");
    paste(&mut rt, "yz");
    assert_eq!(text_of(&rt), "onexyz");
    back(&mut rt, "e/reset");
    assert_eq!(text_of(&rt), "one");
    back(&mut rt, "e/undo");
    assert_eq!(text_of(&rt), "onexyz", "the reset is one step");
    back(&mut rt, "e/redo");
    assert_eq!(text_of(&rt), "one");
    back(&mut rt, "e/undo");
    for _ in 0..5 {
        if text_of(&rt) != "one" {
            back(&mut rt, "e/undo");
        }
    }
    assert_eq!(text_of(&rt), "one");
    assert!(!rt.state.draft.is_changed());
    assert_eq!(rt.state.seen.last().map(String::as_str), Some("one"));
}

/// `EDB-003`: the draft itself. A place that is none in the text changes nothing.
#[test]
fn edb003_a_draft_goes_back_and_forward() {
    let mut draft = SourceDraft::new("aä");
    assert!(!draft.is_changed() && !draft.undo() && !draft.redo());
    assert!(draft.replace(0..1, "xyz"));
    assert_eq!((draft.text(), draft.is_changed()), ("xyzä", true));
    for wrong in [0..99, 4..4, 99..99] {
        // The byte 4 lies within the two bytes of "ä".
        let _ = draft.replace(wrong, "!");
        assert_eq!(draft.text(), "xyzä");
    }
    assert!(draft.undo());
    assert_eq!((draft.text(), draft.is_changed()), ("aä", false));
    assert!(draft.redo());
    draft.reset();
    assert_eq!((draft.text(), draft.is_changed()), ("aä", false));
    assert!(draft.undo());
    assert_eq!(draft.text(), "xyzä");
    draft.open("new");
    assert_eq!((draft.text(), draft.is_changed()), ("new", false));
}

/// `EDB-003`, EJ2: a text from an option, from a button below and from the help is one step each.
#[test]
fn edb003_what_is_put_in_is_one_step() {
    let mut app = App::with_options("");
    app.hints = vec![SourceHint::new("q0 start", "a run begins here").insert("q0 start")];
    let mut rt = show(app);
    enter(&mut rt);
    type_text(&mut rt, "al");
    press(&mut rt, Key::Tab);
    let taken = text_of(&rt).to_owned();
    assert!(["alpha", "alpine"].contains(&taken.as_str()), "{taken}");
    back(&mut rt, "e/undo");
    assert_eq!(text_of(&rt), "al");
    back(&mut rt, "e/next/0");
    assert_ne!(text_of(&rt), "al");
    back(&mut rt, "e/undo");
    assert_eq!(text_of(&rt), "al");
    back(&mut rt, "e/help");
    back(&mut rt, "e/help/0");
    assert!(text_of(&rt).contains("q0 start"));
    back(&mut rt, "e/undo");
    assert_eq!(text_of(&rt), "al");
}

/// `EDB-004`: an editor without a handler shows its text and copies it, and keeps it as it is.
#[test]
fn edb004_a_text_to_read_only_can_be_copied() {
    let mut app = App::with_options("one\ntwo");
    app.takes = false;
    let mut rt = show(app);
    let board = clipboard::memory();
    rt.use_clipboard(&board);
    assert!(said(&mut rt).iter().any(|t| t.starts_with("one\ntwo")));
    back(&mut rt, "e/copy");
    let copied = board.content().map(|c| c.text().to_owned());
    assert_eq!(copied.as_deref(), Some("one\ntwo"));
    let place = middle(rect(&rt, "e/text"));
    click_at(&mut rt, place);
    type_text(&mut rt, "al");
    paste(&mut rt, "new");
    presses_that_change(&mut rt);
    assert_eq!(text_of(&rt), "one\ntwo");
    assert!(rt.state.seen.is_empty());
}

fn presses_that_change(rt: &mut Runtime<App>) {
    for key in [Key::Backspace, Key::Delete, Key::Enter] {
        press(rt, key);
    }
    command(rt, 'x');
}

/// `EDB-010`, EJ1: the list has the options that hold the word, first those that start with it.
#[test]
fn edb010_the_list_has_what_fits() {
    let mut rt = show(App::with_options(""));
    enter(&mut rt);
    assert!(offers(&mut rt).is_empty());
    type_text(&mut rt, "alp");
    let mut all = offers(&mut rt);
    assert_eq!(all.last(), Some(&"zalpha"), "{all:?}");
    all.sort_unstable();
    assert_eq!(all, ["alpha", "alpine", "zalpha"]);
    type_text(&mut rt, "i");
    assert_eq!(offers(&mut rt), ["alpine"]);
    type_text(&mut rt, "x");
    assert!(offers(&mut rt).is_empty());
}

/// `EDB-010`: the same as plain data. What is written in full is left out.
#[test]
fn edb010_fitting_options() {
    let names = ["zalpha", "alpha", "alpine", "beta", "alp"];
    let fit = |text: &str| -> Vec<String> {
        let all = fitting(text, options(&names, text, text.len()));
        all.into_iter().map(|o| o.label).collect()
    };
    let mut all = fit("x = alp");
    assert_eq!(all.pop().as_deref(), Some("zalpha"));
    all.sort_unstable();
    assert_eq!(all, ["alpha", "alpine"]);
    assert!(fit("x = gamma").is_empty());
    let option = SourceOption::new("alpha", "a name", 4..6, "alpha");
    assert_eq!(option.typed("x = al"), Some("al"));
    // A place that the text does not have stops nothing.
    let _ = (option.typed("x"), option.typed("xxxää"));
    let _ = fitting("ä", vec![SourceOption::new("a", "", 1..1, "a")]);
}

/// `EDB-011`, `EDB-012`, EJ2: both keys open the list without a letter, and Escape closes it.
#[test]
fn edb011_the_list_opens_by_key() {
    for open in [ctrl_space, alt_down] {
        let mut rt = show(App::with_options(""));
        enter(&mut rt);
        open(&mut rt);
        let mut all = offers(&mut rt);
        all.sort_unstable();
        assert_eq!(all, ["alpha", "alpine", "beta", "zalpha"]);
        assert_eq!(text_of(&rt), "", "the key writes nothing");
        press(&mut rt, Key::Escape);
        assert!(offers(&mut rt).is_empty());
        assert!(focus_in(&rt, "e/text"));
    }
}

/// `EDB-012`, `EDB-052`, EJ1: Up and Down choose, Enter and Tab take what is chosen, and the choice
/// is told.
#[test]
fn edb012_the_keys_of_the_list() {
    for take in [Key::Enter, Key::Tab] {
        let mut rt = show(App::with_options("one "));
        enter(&mut rt);
        ctrl_space(&mut rt);
        let _ = announced(&mut rt);
        press(&mut rt, Key::Down);
        let first = choice(&mut rt).expect("a choice after Down");
        press(&mut rt, Key::Down);
        let second = choice(&mut rt).expect("a choice after Down");
        assert_ne!(first, second);
        // The focus stays in the field, so the field points at the choice, or it is said.
        let points = !focus_node(&mut rt)["activeDescendant"].is_null();
        let now = announced(&mut rt);
        assert!(points || now.iter().any(|t| t.contains(second)), "{now:?}");
        press(&mut rt, Key::Up);
        assert_eq!(choice(&mut rt), Some(first));
        press(&mut rt, Key::Down);
        press(&mut rt, take);
        assert_eq!(text_of(&rt), format!("one {second}"));
        assert!(offers(&mut rt).is_empty());
        assert_eq!(rt.state.seen, [format!("one {second}")]);
        assert!(focus_in(&rt, "e/text"));
    }
}

/// `EDB-012`: after an option the caret stands where the option says, here from the button below.
#[test]
fn edb012_the_caret_stands_where_the_option_says() {
    let mut app = App::new("f");
    app.options = vec!["()"];
    let mut rt = show(app);
    enter(&mut rt);
    type_text(&mut rt, " ");
    back(&mut rt, "e/next/0");
    assert_eq!(text_of(&rt), "f ()");
    type_text(&mut rt, "x");
    assert_eq!(text_of(&rt), "f (x)");
}

/// `EDB-012`: without a list the keys do what they do in every text field.
#[test]
fn edb012_without_a_list_the_keys_are_those_of_a_field() {
    let mut rt = show(App::with_options("1\n2"));
    enter(&mut rt);
    press(&mut rt, Key::Up);
    type_text(&mut rt, "7");
    assert_eq!(text_of(&rt), "17\n2");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(text_of(&rt), "17\n2\n");
    press(&mut rt, Key::Tab);
    assert_eq!(text_of(&rt), "17\n2\n");
    assert!(!focus_in(&rt, "e/text"), "Tab leads on");
}

/// `EDB-017`, EJ2: a new name that is the start of a known one stays as it was written.
#[test]
fn edb017_a_list_by_itself_has_no_choice() {
    let mut rt = show(App::with_options(""));
    enter(&mut rt);
    type_text(&mut rt, "alp");
    assert!(!offers(&mut rt).is_empty());
    assert_eq!(choice(&mut rt), None);
    press(&mut rt, Key::Enter);
    assert_eq!(text_of(&rt), "alp\n");
    // Tab takes the first one.
    type_text(&mut rt, "alp");
    let first = offers(&mut rt)[0];
    press(&mut rt, Key::Tab);
    assert_eq!(text_of(&rt), format!("alp\n{first}"));
    // Once the user is in the list, Enter takes the choice.
    type_text(&mut rt, " alp");
    press(&mut rt, Key::Down);
    let chosen = choice(&mut rt).expect("a choice after Down");
    press(&mut rt, Key::Enter);
    assert_eq!(text_of(&rt), format!("alp\n{first} {chosen}"));
}

/// `EDB-017`: no list for a word that is an option in full, even if it is part of another one.
#[test]
fn edb017_no_list_for_a_full_word() {
    let mut rt = show(App::with_options(""));
    enter(&mut rt);
    type_text(&mut rt, "alph");
    assert!(!offers(&mut rt).is_empty());
    type_text(&mut rt, "a");
    assert!(offers(&mut rt).is_empty());
}

/// `EDB-013`, EJ1: the list stands at the caret and stays while the word goes on.
#[test]
fn edb013_the_list_stands_at_the_caret() {
    let mut places = Vec::new();
    for before in ["", "1\n1\n1 1 1 1 1 1 1 "] {
        let mut rt = show(App::with_options(before));
        enter(&mut rt);
        type_text(&mut rt, "a");
        let caret = rt.elements().into_iter().find_map(|e| e.caret).unwrap();
        let (_, [left, top, width, height], _) = offered(&mut rt)[0];
        // The word is one letter long, so that its start and the caret are close together.
        assert!(left - 40.0 <= caret[0] && caret[0] <= left + width + 40.0);
        let (above, below) = (caret[1] - (top + height), top - (caret[1] + caret[3]));
        assert!(above.max(below) < 40.0, "{caret:?} {top} {height}");
        places.push([left - caret[0], top - caret[1]]);
        let before: Vec<_> = offered(&mut rt);
        type_text(&mut rt, "lp");
        let after = offered(&mut rt);
        assert!((before[0].1[0] - after[0].1[0]).abs() < 0.5);
        assert!((before[0].1[1] - after[0].1[1]).abs() < 0.5);
    }
    // Two lines lower and further to the right the list goes with the caret.
    assert!((places[0][0] - places[1][0]).abs() < 1.0, "{places:?}");
    assert!((places[0][1] - places[1][1]).abs() < 1.0, "{places:?}");
}

/// `EDB-014`: what can stand at the caret is there as buttons below the text.
#[test]
fn edb014_buttons_for_what_can_follow() {
    let mut rt = show(App::with_options(""));
    enter(&mut rt);
    let [_, top, _, height] = rect(&rt, "e/text");
    let next = rect(&rt, "e/next/0");
    assert!(next[1] >= top + height - 0.5);
    let names: Vec<_> = crate::support::names(&mut rt, "button");
    for option in ["alpha", "alpine", "beta", "zalpha"] {
        assert!(names.iter().any(|n| n.contains(option)), "{names:?}");
    }
    back(&mut rt, "e/next/0");
    assert!(rt.state.options.contains(&text_of(&rt)));
}

/// `EDB-015`, EJ2: the help has each form with its meaning, and a press writes the example.
#[test]
fn edb015_the_help_writes_its_examples() {
    let mut app = App::new("");
    app.hints = vec![
        SourceHint::new("q0 start", "a run begins here").insert("q7 start"),
        SourceHint::new("q0 -> q1: a", "a way for this symbol").insert("q1 -> q2: b"),
    ];
    let mut rt = show(app);
    assert!(!is_there(&rt, "e/help/0"));
    back(&mut rt, "e/help");
    for word in [
        "q0 start",
        "a run begins here",
        "q0 -> q1: a",
        "a way for this symbol",
    ] {
        assert!(says(&mut rt, word), "{word}");
    }
    back(&mut rt, "e/help/1");
    assert_eq!(text_of(&rt).trim(), "q1 -> q2: b");
    assert!(focus_in(&rt, "e/text"));
    back(&mut rt, "e/help");
    assert!(!is_there(&rt, "e/help/0"));
}

/// `EDB-015`: a draft can open with its help.
#[test]
fn edb015_a_draft_with_help() {
    let mut app = App::new("");
    app.draft = SourceDraft::new("").with_help();
    app.hints = vec![SourceHint::new("q0", "a state")];
    let mut rt = show(app);
    assert!(is_there(&rt, "e/help/0") && says(&mut rt, "a state"));
}

/// `EDB-016`: options with 100,000 bytes, none with one more.
#[test]
fn edb016_no_options_for_a_long_text() {
    assert_eq!(MOST_AIDED, 100_000);
    // 999 lines of 100 bytes and one of 98; two letters make 100,000.
    let mut text = format!("{}\n", "1".repeat(99)).repeat(999);
    text.push_str(&"1".repeat(97));
    text.push(' ');
    assert_eq!(text.len(), 99_998);
    let mut rt = show(App::with_options(&text));
    enter(&mut rt);
    type_text(&mut rt, "al");
    assert_eq!(text_of(&rt).len(), 100_000);
    assert!(!offers(&mut rt).is_empty());
    type_text(&mut rt, "p");
    assert!(offers(&mut rt).is_empty());
    ctrl_space(&mut rt);
    assert!(offers(&mut rt).is_empty());
}

/// The limit `typed_text`: as many bytes as the application allows, and no more.
#[test]
fn edb001_a_text_has_a_limit() {
    let mut app = App::new("abc");
    app.most = Some(5);
    let mut rt = show(app);
    enter(&mut rt);
    paste(&mut rt, "de");
    assert_eq!(text_of(&rt), "abcde");
    type_text(&mut rt, "f");
    assert_eq!(text_of(&rt), "abcde");
}

const BUTTONS: [&str; 5] = ["e/undo", "e/redo", "e/reset", "e/copy", "e/help"];

/// Presses Tab until the focus is on one of the buttons above the text.
fn to_buttons(rt: &mut Runtime<App>) {
    for _ in 0..20 {
        if BUTTONS.iter().any(|button| focus_in(rt, button)) {
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("Tab does not reach the buttons");
}

/// `EDB-050`: the buttons above the text are one stop, and the arrow keys go through them.
#[test]
fn edb050_the_buttons_are_one_stop() {
    let mut app = App::new("one");
    app.hints = vec![SourceHint::new("q0", "a state")];
    let mut rt = show(app);
    enter(&mut rt);
    type_text(&mut rt, "x");
    for button in BUTTONS {
        let all = nodes(&mut rt);
        let node = all.iter().find(|n| n["key"] == button);
        assert!(node.is_some_and(|n| !words(&n["name"]).is_empty()));
    }
    let here = |rt: &Runtime<App>| BUTTONS.iter().position(|b| focus_in(rt, b));
    let mut stops = 0;
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        stops += usize::from(here(&rt).is_some());
        if focus_in(&rt, "e/text") {
            break;
        }
    }
    assert_eq!(stops, 1);
    to_buttons(&mut rt);
    press(&mut rt, Key::Home);
    let mut reached = Vec::new();
    for _ in 0..6 {
        reached.extend(here(&rt));
        press(&mut rt, Key::Right);
    }
    for wanted in [0, 2, 3, 4] {
        assert!(reached.contains(&wanted), "{reached:?}");
    }
}

/// `EDB-051`, EJ2: after a pointer the focus is in the field, after a key on the button.
#[test]
fn edb051_where_the_focus_goes() {
    let mut rt = show(App::new("one"));
    enter(&mut rt);
    type_text(&mut rt, "xy");
    back(&mut rt, "e/reset");
    assert!(focus_in(&rt, "e/text"));
    to_buttons(&mut rt);
    for _ in 0..5 {
        if !focus_in(&rt, "e/undo") {
            press(&mut rt, Key::Left);
        }
    }
    assert!(focus_in(&rt, "e/undo"));
    press(&mut rt, Key::Enter);
    assert_eq!(text_of(&rt), "onexy");
    // The state is still changed, so that the button can be pressed again.
    assert!(focus_in(&rt, "e/undo"));
}

/// `EDB-050`: on touch each button is at least 44 points high.
#[test]
fn edb050_buttons_for_a_finger() {
    let mut app = App::with_options("one ");
    app.hints = vec![SourceHint::new("q0", "a state")];
    app.kit = light().with_touch_controls(true);
    let mut rt = show(app);
    enter(&mut rt);
    back(&mut rt, "e/help");
    let all = nodes(&mut rt);
    let buttons: Vec<_> = all.iter().filter(|n| n["role"] == "button").collect();
    assert!(buttons.len() >= 7, "{buttons:#?}");
    for button in buttons {
        assert!(bounds(button)[3] >= 43.5, "{button:#?}");
    }
}

/// `EDB-050`: at 360 points nothing is cut off.
#[test]
fn edb050_narrow_windows() {
    let mut app = App::with_options("a # b");
    app.width = 360.0;
    app.hints = vec![SourceHint::new(
        "q0 \"Ready\"",
        "a state that shows another text",
    )];
    changed(&mut app);
    let mut rt = show(app);
    back(&mut rt, "e/help");
    assert_eq!(outside(&rt, 360.0), Vec::<String>::new());
}

/// `EDB-052`: when the text can be drawn again, a screen reader hears that.
#[test]
fn edb052_the_state_of_the_drawing_is_told() {
    let mut rt = show(App::new("a#"));
    changed(&mut rt.state);
    settle(&mut rt);
    enter(&mut rt);
    let _ = told(&mut rt);
    press(&mut rt, Key::Backspace);
    let now = told(&mut rt);
    let fine = SourceMessages::default().fine;
    assert!(now.iter().any(|t| t.contains(&fine)), "{now:?}");
}

/// `EDB-053`: every text comes from `SourceMessages`.
#[test]
fn edb053_all_texts_can_be_replaced() {
    let mut texts = SourceMessages::default();
    let before = replaced!(
        texts, copy, fine, help, mistake, next, nothing, options, redo, reset, tools, undo, keys,
        kept, copied, shortened, refused,
    );
    for (text, takes) in [("a", true), ("a#", true), ("a", false)] {
        let mut app = App::with_options(text);
        app.hints = vec![SourceHint::new("q0", "Q")];
        app.kit = light().with_ext(texts.clone());
        app.takes = takes;
        changed(&mut app);
        let mut rt = show(app);
        only_replaced(&mut rt, &before);
        if takes {
            enter(&mut rt);
            ctrl_space(&mut rt);
            only_replaced(&mut rt, &before);
            press(&mut rt, Key::Escape);
        }
        back(&mut rt, "e/copy");
        only_replaced(&mut rt, &before);
    }
}

/// `EDB-060`: the debug output of a draft has nothing of its text.
#[test]
fn edb060_debug_hides_the_text() {
    let mut draft = SourceDraft::new("first-secret");
    assert!(draft.replace(0..5, "second"));
    draft.set_mistake(Some(SourceMistake::new(0..6, "second is wrong")));
    for shown in [format!("{draft:?}"), format!("{draft:#?}")] {
        for word in ["first", "second", "secret"] {
            assert!(!shown.contains(word), "{shown}");
        }
    }
}
