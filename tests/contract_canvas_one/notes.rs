//! Sticky notes and cards, and how they are sorted and turned into others (`CNV-200` to `CNV-219`).

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Arrangement, Canvas, CanvasColor, Card, CardTask, ClusterBy, Element, Form, Hue, Kind, Note,
    NoteReaction, Object, Outline, Paper, Progress, ReactionSign, Tag, add_notes, bounds, cluster,
    cluster_out, convert, converted, lay_out, note_texts,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::{DateOrder, ElementInfo, Key, Mods};
use rune_kit_extended::view::messages::{CanvasNoteMessages, DateStyle};

use crate::board::{
    Desk, arrow, assert_near, card, card_of, drawing, frame, full, id, ids, is_control, line, near,
    note, note_of, object, shape, text, words,
};
use crate::support::{settle, type_text};

const RED: CanvasColor = CanvasColor::Named(Hue::Red);
const BLUE: CanvasColor = CanvasColor::Named(Hue::Blue);

/// `CNV-200`
#[test]
fn cnv200_each_line_and_each_cell_becomes_a_note() {
    assert_eq!(
        note_texts("one\ntwo\n\n  \nthree\r\nfour\n"),
        ["one", "two", "three", "four"]
    );
    let cells = "one\ttwo\n\"three\nlines\"\t\n\tfour\n";
    assert_eq!(note_texts(cells), ["one", "two", "three\nlines", "four"]);
    assert!(
        note_texts("").is_empty()
            && note_texts("\n\n").is_empty()
            && note_texts("\t\t\n").is_empty()
    );
}

/// `CNV-201`: `ä` has two bytes, so 9,999 of them fit beside one letter, and the next would be cut in two.
#[test]
fn cnv201_notes_and_their_texts_have_limits() {
    assert_eq!(note_texts(&"line\n".repeat(1_000)).len(), 1_000);
    assert_eq!(note_texts(&"line\n".repeat(1_001)).len(), 1_000);
    assert_eq!(note_texts(&"a".repeat(20_000))[0].len(), 20_000);
    assert_eq!(note_texts(&"a".repeat(20_001))[0].len(), 20_000);
    assert_eq!(
        note_texts(&format!("a{}", "ä".repeat(10_000)))[0].len(),
        19_999
    );
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// `CNV-202`
#[test]
fn cnv202_many_notes_stand_in_rows_around_a_point() {
    let mut canvas = drawing([note("note", [0.0, 0.0, 10.0, 10.0], "There before")]);
    let texts: Vec<_> = (0..9).map(|i| format!("Note {i}")).collect();
    let mut like = Note::new("");
    like.author = Some("Mara".to_owned());
    let new = add_notes(&mut canvas, &texts, &like, Some(RED), [5_000.0, 6_000.0]).unwrap();
    let mut names: Vec<_> = canvas
        .elements()
        .map(|e| e.id.as_str().to_owned())
        .collect();
    names.sort();
    names.dedup();
    assert_eq!((new.len(), names.len()), (9, 10));
    let notes: Vec<_> = new.iter().map(|n| canvas.get(n).unwrap().clone()).collect();
    for (at, e) in notes.iter().enumerate() {
        assert_eq!(
            (note_of(e).text, note_of(e).author),
            (texts[at].clone(), Some("Mara".to_owned()))
        );
        assert_eq!(e.look.fill, Some(RED));
        assert!(
            notes[at + 1..]
                .iter()
                .all(|other| !overlap(e.area, other.area)),
            "apart from each other"
        );
    }
    let edge = |f: fn(&[f32; 4]) -> f32, pick: fn(f32, f32) -> f32| {
        notes.iter().map(|e| f(&e.area)).reduce(pick).unwrap()
    };
    assert!(edge(|a| a[0], f32::min) < 5_000.0 && edge(|a| a[0] + a[2], f32::max) > 5_000.0);
    assert!(edge(|a| a[1], f32::min) < 6_000.0 && edge(|a| a[1] + a[3], f32::max) > 6_000.0);
    let mut rows: Vec<_> = notes.iter().map(|e| e.area[1].round() as i32).collect();
    rows.dedup();
    assert!(rows.len() > 1 && rows.len() < 9, "rows: {rows:?}");
}

/// `CNV-202`
#[test]
fn cnv202_if_one_note_is_refused_none_is_added() {
    let mut canvas = drawing((0..19_999).map(|i| shape(&format!("e{i}"), [0.0, 0.0, 1.0, 1.0])));
    let before = canvas.clone();
    let two = ["one".to_owned(), "two".to_owned()];
    assert!(
        add_notes(&mut canvas, &two, &Note::new(""), None, [0.0, 0.0]).is_err(),
        "20,001 elements"
    );
    assert!(canvas == before);
    let mut canvas = Canvas::new();
    let long = ["one".to_owned(), "x".repeat(20_001)];
    assert!(add_notes(&mut canvas, &long, &Note::new(""), None, [0.0, 0.0]).is_err());
    assert!(canvas.is_empty());
}

fn takes(object: Object) -> bool {
    Canvas::new()
        .add(crate::board::object("e", [0.0, 0.0, 200.0, 200.0], object))
        .is_ok()
}

/// `CNV-203`
#[test]
fn cnv203_notes_have_limits() {
    let with = |change: &dyn Fn(&mut Note)| {
        let mut note = Note::new("Words");
        change(&mut note);
        takes(Object::Note(note))
    };
    let tags = |count: usize| {
        (0..count)
            .map(|i| Tag::named(format!("tag {i}")))
            .collect::<Vec<_>>()
    };
    assert!(with(&|n| n.tags = tags(20)) && !with(&|n| n.tags = tags(21)));
    let kinds = |count: usize| {
        let all = ReactionSign::ALL.into_iter().chain(ReactionSign::ALL);
        all.take(count)
            .map(|sign| NoteReaction {
                sign,
                count: 1,
                mine: false,
            })
            .collect::<Vec<_>>()
    };
    assert!(with(&|n| n.reactions = kinds(4)) && !with(&|n| n.reactions = kinds(5)));
    assert!(
        with(&|n| n.author = Some("x".repeat(500))) && !with(&|n| n.author = Some("x".repeat(501)))
    );
    assert!(with(&|n| n.tags = vec![Tag::named("x".repeat(500))]));
    assert!(!with(&|n| n.tags = vec![Tag::named("x".repeat(501))]));
    assert!(with(&|n| n.text = "x".repeat(20_000)) && !with(&|n| n.text = "x".repeat(20_001)));
}

/// `CNV-203`: 200 steps of 100 bytes are 20,000 bytes together.
#[test]
fn cnv203_cards_have_limits() {
    let with = |change: &dyn Fn(&mut Card)| {
        let mut card = Card {
            title: "Title".to_owned(),
            ..Card::default()
        };
        change(&mut card);
        takes(Object::Card(card))
    };
    let steps = |count: usize, bytes: usize| {
        vec![
            CardTask {
                text: "x".repeat(bytes),
                done: false
            };
            count
        ]
    };
    assert!(with(&|c| c.tasks = steps(200, 1)) && !with(&|c| c.tasks = steps(201, 1)));
    assert!(with(&|c| c.tasks = steps(200, 100)));
    assert!(!with(&|c| {
        c.tasks = steps(200, 100);
        c.tasks[7].text.push('x');
    }));
    assert!(with(&|c| c.title = "x".repeat(20_000)) && !with(&|c| c.title = "x".repeat(20_001)));
    assert!(with(&|c| c.text = "x".repeat(20_000)) && !with(&|c| c.text = "x".repeat(20_001)));
    assert!(
        with(&|c| c.person = Some("x".repeat(500))) && !with(&|c| c.person = Some("x".repeat(501)))
    );
    let tags = |count: usize| {
        (0..count)
            .map(|i| Tag::named(format!("tag {i}")))
            .collect::<Vec<_>>()
    };
    assert!(with(&|c| c.tags = tags(20)) && !with(&|c| c.tags = tags(21)));
}

/// `CNV-204`
#[test]
fn cnv204_a_reaction_counts_up_and_down_and_goes_away() {
    let of = |note: &Note| {
        note.reactions
            .iter()
            .map(|r| (r.sign, r.count, r.mine))
            .collect::<Vec<_>>()
    };
    let mut note = Note::new("");
    note.reactions = vec![NoteReaction {
        sign: ReactionSign::Love,
        count: 2,
        mine: false,
    }];
    note.react(ReactionSign::Love);
    assert_eq!(of(&note), [(ReactionSign::Love, 3, true)]);
    note.react(ReactionSign::Love);
    assert_eq!(of(&note), [(ReactionSign::Love, 2, false)]);
    note.react(ReactionSign::Idea);
    assert!(of(&note).contains(&(ReactionSign::Idea, 1, true)));
    note.react(ReactionSign::Idea);
    assert_eq!(of(&note), [(ReactionSign::Love, 2, false)]);
}

fn told() -> CanvasNoteMessages {
    CanvasNoteMessages::default()
}

fn holds(e: &ElementInfo, words: &str) -> bool {
    let any = [&e.accessible_name, &e.label, &e.text];
    any.into_iter()
        .any(|t| t.as_deref().is_some_and(|t| t.contains(words)))
}

fn is_field(e: &ElementInfo) -> bool {
    [
        "textbox",
        "textarea",
        "textfield",
        "input",
        "searchbox",
        "combobox",
    ]
    .contains(&e.role)
}

/// Presses what has this name, until a field to write in has the keys.
fn into_field(desk: &mut Desk, words: &str) {
    for _ in 0..2 {
        let all = desk.rt.elements();
        let found = all.iter().find(|e| is_field(e) && holds(e, words));
        let found = found.or_else(|| all.iter().find(|e| is_control(e) && holds(e, words)));
        let (x, y) = crate::board::middle(found.unwrap_or_else(|| panic!("no {words:?}")).rect);
        desk.rt.pointer_move(x, y);
        desk.rt.pointer_down(x, y);
        desk.rt.pointer_up(x, y);
        settle(&mut desk.rt);
        if desk.rt.elements().iter().any(|e| e.focused && is_field(e)) {
            return;
        }
    }
    panic!("{words:?} leads to no field");
}

/// `CNV-205`
#[test]
fn cnv205_a_tag_has_one_color_and_is_added_once_and_taken_away() {
    assert!(Tag::named("urgent") == Tag::named("urgent"));
    let mut desk = Desk::open(&drawing([
        note("n", [0.0, 0.0, 300.0, 300.0], "Words"),
        card("c", [500.0, 0.0, 300.0, 300.0], "Title"),
    ]));
    desk.focus();
    for (name, at) in [("n", [150.0, 150.0]), ("c", [650.0, 150.0])] {
        desk.double(at);
        for _ in 0..2 {
            into_field(&mut desk, &told().tag_add);
            type_text(&mut desk.rt, "urgent");
            desk.key(Key::Enter);
        }
        desk.press_ground();
        let tags = |desk: &Desk| match name {
            "n" => note_of(&desk.get("n")).tags,
            _ => card_of(&desk.get("c")).tags,
        };
        assert!(
            tags(&desk) == [Tag::named("urgent")],
            "once in {name}: {:?}",
            tags(&desk)
        );
        desk.double(at);
        let message = told().tag_remove;
        let all = desk.rt.elements();
        let found = all.iter().find(|e| {
            is_control(e)
                && e.accessible_name
                    .as_deref()
                    .is_some_and(|n| crate::board::fits(&message, n))
        });
        let (x, y) = crate::board::middle(found.expect("a button to take the tag away").rect);
        desk.rt.pointer_move(x, y);
        desk.rt.pointer_down(x, y);
        desk.rt.pointer_up(x, y);
        settle(&mut desk.rt);
        desk.press_ground();
        assert!(tags(&desk).is_empty(), "taken away from {name}");
    }
}

/// Goes on with Tab until something with one of these names has the keys.
fn tab_until(desk: &mut Desk, names: &[&str]) {
    let mut seen = Vec::new();
    for _ in 0..60 {
        let now = desk.rt.elements().into_iter().find(|e| e.focused);
        if now
            .as_ref()
            .is_some_and(|e| names.iter().any(|n| holds(e, n)))
        {
            return;
        }
        seen.push(now.and_then(|e| e.accessible_name.or(e.label)));
        desk.key(Key::Tab);
    }
    panic!("Tab does not reach {names:?}, only {seen:?}");
}

/// `CNV-206`, `CNV-209`: Enter begins a step, Backspace takes the empty one away.
#[test]
fn cnv206_a_card_is_filled_in_by_keyboard_alone() {
    let m = told();
    let mut desk = Desk::open(&drawing([card("c", [0.0, 0.0, 400.0, 600.0], "")]));
    desk.focus();
    desk.choose(&["c"]);
    desk.key(Key::Enter);
    tab_until(&mut desk, &[&m.title]);
    type_text(&mut desk.rt, "Paint");
    tab_until(&mut desk, &[&m.text]);
    type_text(&mut desk.rt, "the fence");
    tab_until(&mut desk, &[&m.task_add]);
    if !desk.rt.elements().iter().any(|e| e.focused && is_field(e)) {
        desk.key(Key::Enter);
    }
    type_text(&mut desk.rt, "first");
    desk.key(Key::Enter);
    type_text(&mut desk.rt, "second");
    desk.key(Key::Enter);
    desk.key(Key::Backspace);
    for (names, typed) in [
        (&m.tag_add, "urgent"),
        (&m.person, "Ben"),
        (&m.due, "2027-03-05"),
    ] {
        tab_until(&mut desk, &[names]);
        if !desk.rt.elements().iter().any(|e| e.focused && is_field(e)) {
            desk.key(Key::Enter);
        }
        type_text(&mut desk.rt, typed);
        desk.key(Key::Enter);
    }
    tab_until(
        &mut desk,
        &[&m.progress, &m.open, &m.doing, &m.blocked, &m.done],
    );
    // A list opens with Enter or Down; a row of choices or a folded list chooses with the arrows.
    desk.key(Key::Right);
    for key in [Key::Down, Key::Enter] {
        desk.key(key);
    }
    for _ in 0..3 {
        desk.key(Key::Escape);
    }
    desk.press_ground();
    let filled = card_of(&desk.get("c"));
    assert_eq!(
        (filled.title.as_str(), filled.text.as_str()),
        ("Paint", "the fence")
    );
    assert_eq!(
        filled
            .tasks
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert!(filled.tags == [Tag::named("urgent")]);
    assert_eq!(filled.person.as_deref(), Some("Ben"));
    assert_eq!(filled.due, Date::new(2027, 3, 5));
    assert!(filled.progress.is_some(), "a state was chosen");
}

/// `CNV-207`
#[test]
fn cnv207_what_was_typed_is_one_step() {
    let start = drawing([note("n", [0.0, 0.0, 300.0, 300.0], "")]);
    for leave_by_key in [true, false] {
        let mut desk = Desk::open(&start);
        desk.focus();
        desk.double([150.0, 150.0]);
        type_text(&mut desk.rt, "Three words here");
        if leave_by_key {
            desk.key(Key::Escape);
        } else {
            desk.press_ground();
        }
        assert_eq!(note_of(&desk.get("n")).text, "Three words here");
        assert!(desk.board().undo());
        assert_eq!(note_of(&desk.get("n")).text, "");
        assert!(!desk.board().can_undo());
    }
}

/// The size of the letters of this text, in points of the drawing.
fn letters(desk: &Desk, words: &str) -> f32 {
    let all = desk.rt.elements();
    let shown = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains(words)) && e.text_style.is_some());
    let shown = shown.unwrap_or_else(|| panic!("{words:?} does not show"));
    shown.text_style.as_ref().unwrap().size * shown.scale / desk.view_scale()
}

/// `CNV-208`: two letters of 64 points fit into 400 by 400 points, whatever the font is.
#[test]
fn cnv208_the_letters_of_a_note_are_as_large_as_fits() {
    let of = |words: &str| {
        let desk = Desk::open(&drawing([note("n", [0.0, 0.0, 400.0, 400.0], words)]));
        // The view may make the drawing smaller, never larger (`CNV-021`).
        letters(&desk, words.split(' ').next().unwrap())
    };
    assert!(near(of("Hi"), 64.0, 0.6), "{}", of("Hi"));
    let some = of(&"many words ".repeat(20));
    let more = of(&"many words ".repeat(60));
    assert!(
        some < 64.0 && more < some && more >= 9.9,
        "{some}, then {more}"
    );
    // A word of 40 letters must fit across, so its letters are at most 400 / 40 / 0.3 points, if one is 0.3 wide.
    let word = of(&"m".repeat(40));
    assert!((9.9..34.0).contains(&word), "{word}");
}

/// `CNV-208`: letters of 10 points do not hold 600 words in 150 by 150 points.
#[test]
fn cnv208_a_note_grows_downwards_when_its_text_does_not_fit() {
    let area = [0.0, 0.0, 150.0, 150.0];
    let long = "many words ".repeat(300);
    let mut desk = Desk::open(&drawing([note("n", area, &long)]));
    desk.focus();
    desk.double([75.0, 75.0]);
    type_text(&mut desk.rt, "x");
    desk.press_ground();
    let [x, y, w, h] = desk.get("n").area;
    assert_near(&[x, y, w], &area[..3], 0.01);
    assert!(
        h > 300.0,
        "600 words of 5 letters of 10 points need more than {h}"
    );
    assert!(near(letters(&desk, "many"), 10.0, 0.2));
}

/// `CNV-208`
#[test]
fn cnv208_a_card_grows_until_all_of_it_shows() {
    let steps = (0..30)
        .map(|i| CardTask {
            text: format!("step {i}"),
            done: false,
        })
        .collect();
    let full = Card {
        title: "Title".to_owned(),
        tasks: steps,
        ..Card::default()
    };
    let mut desk = Desk::open(&drawing([object(
        "c",
        [0.0, 0.0, 300.0, 120.0],
        Object::Card(full),
    )]));
    desk.focus();
    desk.double([150.0, 20.0]);
    into_field(&mut desk, &told().title);
    type_text(&mut desk.rt, "x");
    desk.press_ground();
    let [x, y, w, h] = desk.get("c").area;
    assert_near(&[x, y, w], &[0.0, 0.0, 300.0], 0.01);
    // 30 steps of at least 10 points each.
    assert!(h > 300.0, "{h}");
    desk.board().show_all();
    settle(&mut desk.rt);
    desk.measure_again();
    let (_, bottom) = desk.to_window([0.0, h]);
    let all = desk.rt.elements();
    let last = all
        .iter()
        .find(|e| holds(e, "step 29"))
        .expect("the last step shows");
    assert!(
        last.rect[1] + last.rect[3] <= bottom + 1.0,
        "{:?} above {bottom}",
        last.rect
    );
}

fn date_of_card(dates: Option<DateOrder>, typed: &str) -> (Option<Date>, bool) {
    let old = Card {
        title: "Title".to_owned(),
        due: Date::new(2026, 12, 24),
        ..Card::default()
    };
    let mut desk = Desk::open_with(
        &drawing([object("c", [0.0, 0.0, 400.0, 500.0], Object::Card(old))]),
        |app| match dates {
            Some(order) => app.dates = Some(DateStyle::new(order, '/')),
            None => app.german = true,
        },
    );
    let m = desk.rt.state.kit().ext::<CanvasNoteMessages>().into_owned();
    desk.focus();
    desk.double([200.0, 250.0]);
    into_field(&mut desk, &m.due);
    desk.key_with(Key::Command('a'), crate::board::CTRL);
    type_text(&mut desk.rt, typed);
    desk.key(Key::Enter);
    let start = m.due_wrong.split('{').next().unwrap().to_owned();
    let wrong = desk.rt.elements().iter().any(|e| holds(e, &start));
    desk.press_ground();
    (card_of(&desk.get("c")).due, wrong)
}

/// `CNV-209`: March 5th in the order of two locales, and as year-month-day in both. `None` is German.
#[test]
fn cnv209_a_day_is_read_in_the_order_of_the_locale() {
    let day = Date::new(2027, 3, 5);
    for (dates, typed) in [
        (None, "05.03.2027"),
        (None, "5.3.2027"),
        (None, "2027-03-05"),
        (Some(DateOrder::Mdy), "03/05/2027"),
        (Some(DateOrder::Mdy), "2027-03-05"),
        (Some(DateOrder::Dmy), "05/03/2027"),
    ] {
        assert_eq!(date_of_card(dates, typed), (day, false), "{typed}");
    }
    for typed in ["soon", "2027-02-30", "32.13.2027"] {
        assert_eq!(
            date_of_card(None, typed),
            (Date::new(2026, 12, 24), true),
            "{typed}"
        );
    }
}

fn colored(
    name: &str,
    area: [f32; 4],
    fill: Option<CanvasColor>,
    tag: Option<&str>,
    author: Option<&str>,
) -> Element {
    let mut note = Note::new(name);
    note.tags = tag.into_iter().map(Tag::named).collect();
    note.author = author.map(str::to_owned);
    let mut e = object(name, area, Object::Note(note));
    e.look.fill = fill;
    e
}

fn wall() -> Canvas {
    let at = |column: u8, row: u8| {
        [
            f32::from(column) * 200.0,
            f32::from(row) * 200.0,
            100.0,
            100.0,
        ]
    };
    drawing([
        colored("d", at(1, 1), Some(BLUE), None, Some("Ben")),
        colored("c", at(0, 1), Some(RED), Some("late"), None),
        colored("b", at(1, 0), Some(BLUE), Some("late"), Some("Ben")),
        colored("a", at(0, 0), Some(RED), Some("new"), Some("Mara")),
        line("e", &[[0.0, 500.0], [100.0, 600.0]]),
    ])
}

fn sorted(mut ids: Vec<Id>) -> Vec<String> {
    ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    ids.iter().map(|i| i.as_str().to_owned()).collect()
}

/// `CNV-210`: `a` and `b` are read before `c` and `d`.
#[test]
fn cnv210_a_pile_for_each_value_in_reading_order() {
    let canvas = wall();
    let of = |by| cluster(&canvas, &ids(&["d", "c", "b", "a"]), by);
    let members = |by| {
        of(by)
            .into_iter()
            .map(|p| sorted(p.members))
            .collect::<Vec<_>>()
    };
    assert_eq!(members(ClusterBy::Color), [["a", "c"], ["b", "d"]]);
    assert_eq!(
        of(ClusterBy::Color)
            .iter()
            .map(|p| p.color)
            .collect::<Vec<_>>(),
        [Some(RED), Some(BLUE)]
    );
    assert_eq!(
        members(ClusterBy::Tag),
        [vec!["a"], vec!["b", "c"], vec!["d"]]
    );
    assert_eq!(
        of(ClusterBy::Tag)
            .iter()
            .map(|p| p.name.as_deref())
            .collect::<Vec<_>>(),
        [Some("new"), Some("late"), None]
    );
    assert_eq!(
        members(ClusterBy::Author),
        [vec!["a"], vec!["b", "d"], vec!["c"]]
    );
}

/// `CNV-211`
#[test]
fn cnv211_piles_stand_side_by_side_from_the_first_element() {
    let mut canvas = wall();
    canvas.change(&ids(&["a", "b", "c", "d"]), |e| {
        e.area[0] += 70.0;
        e.area[1] += 30.0;
    });
    let piles = cluster_out(
        &mut canvas,
        &ids(&["a", "b", "c", "d"]),
        ClusterBy::Tag,
        Arrangement::Column,
        10.0,
    );
    assert_eq!(piles.len(), 3);
    assert_near(
        &canvas.get(&id("a")).unwrap().area,
        &[70.0, 30.0, 100.0, 100.0],
        0.01,
    );
    for pair in piles.windows(2) {
        assert!(
            pair[1].area[0] >= pair[0].area[0] + pair[0].area[2],
            "side by side: {piles:?}"
        );
        assert!(
            near(pair[1].area[1], pair[0].area[1], 0.01),
            "on one line: {piles:?}"
        );
    }
    for pile in &piles {
        let [x, y, w, h] = pile.area;
        for member in &pile.members {
            let [left, top, width, height] = canvas.get(member).unwrap().area;
            assert!(
                left >= x - 0.01
                    && top >= y - 0.01
                    && left + width <= x + w + 0.01
                    && top + height <= y + h + 0.01
            );
        }
    }
}

/// `CNV-212`: boxes of 100 by 60, 50 by 50 and 80 by 20 with 15 points between them.
#[test]
fn cnv212_elements_are_arranged_with_even_distances() {
    let start = || {
        drawing([
            shape("a", [0.0, 0.0, 100.0, 60.0]),
            shape("b", [300.0, 5.0, 50.0, 50.0]),
            shape("c", [500.0, 9.0, 80.0, 20.0]),
        ])
    };
    let all = ids(&["a", "b", "c"]);
    for (arrangement, axis) in [(Arrangement::Row, 0), (Arrangement::Column, 1)] {
        for (gap, real) in [
            (15.0, 15.0),
            (1_000.0, 1_000.0),
            (1_001.0, 1_000.0),
            (1e9, 1_000.0),
        ] {
            let mut canvas = start();
            lay_out(&mut canvas, &all, arrangement, gap);
            let areas = all
                .iter()
                .map(|i| canvas.get(i).unwrap().area)
                .collect::<Vec<_>>();
            for pair in areas.windows(2) {
                let between = pair[1][axis] - pair[0][axis] - pair[0][axis + 2];
                assert!(
                    near(between, real, 0.1),
                    "{arrangement:?} with {gap}: {areas:?}"
                );
            }
        }
    }
}

/// `CNV-212`: four equal boxes of 100 points, 10 apart, so that places differ by 110.
#[test]
fn cnv212_a_grid_and_a_pile_are_even_too() {
    let start = || {
        drawing(
            (0_u8..9).map(|i| shape(&format!("e{i}"), [f32::from(i) * 300.0, 0.0, 100.0, 100.0])),
        )
    };
    let all: Vec<_> = (0..9).map(|i| id(&format!("e{i}"))).collect();
    let mut canvas = start();
    lay_out(&mut canvas, &all, Arrangement::Grid, 10.0);
    for axis in [0, 1] {
        let mut places: Vec<_> = canvas.elements().map(|e| e.area[axis]).collect();
        places.sort_by(f32::total_cmp);
        places.dedup_by(|a, b| near(*a, *b, 0.01));
        assert!(
            places.len() > 1 && places.len() < 9,
            "rows and columns: {places:?}"
        );
        assert!(
            places.windows(2).all(|p| near(p[1] - p[0], 110.0, 0.01)),
            "{places:?}"
        );
    }
    let mut canvas = start();
    lay_out(&mut canvas, &all, Arrangement::Pile, 10.0);
    let areas: Vec<_> = all.iter().map(|i| canvas.get(i).unwrap().area).collect();
    let step = [areas[1][0] - areas[0][0], areas[1][1] - areas[0][1]];
    for pair in areas.windows(2) {
        assert!(overlap(pair[0], pair[1]), "on each other: {areas:?}");
        assert_near(
            &[pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]],
            &step,
            0.01,
        );
    }
}

/// `CNV-213`
#[test]
fn cnv213_groups_and_frames_move_as_one_and_locked_elements_stay() {
    let mut inside = shape("in", [620.0, 30.0, 40.0, 40.0]);
    inside.frame = Some(id("f"));
    let mut locked = shape("locked", [2_000.0, 0.0, 50.0, 50.0]);
    locked.locked = true;
    let mut pair = [
        shape("g1", [200.0, 0.0, 50.0, 50.0]),
        shape("g2", [270.0, 20.0, 50.0, 50.0]),
    ];
    pair.iter_mut().for_each(|e| e.groups = ids(&["g"]));
    let [g1, g2] = pair;
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 50.0]),
        g1,
        g2,
        inside,
        frame("f", [600.0, 0.0, 200.0, 200.0]),
        locked,
    ]);
    lay_out(
        &mut canvas,
        &ids(&["a", "g1", "g2", "f", "locked"]),
        Arrangement::Row,
        10.0,
    );
    let at = |name: &str| canvas.get(&id(name)).unwrap().area;
    assert_near(
        &[at("g2")[0] - at("g1")[0], at("g2")[1] - at("g1")[1]],
        &[70.0, 20.0],
        0.01,
    );
    assert_near(
        &[at("in")[0] - at("f")[0], at("in")[1] - at("f")[1]],
        &[20.0, 30.0],
        0.01,
    );
    assert_near(&at("locked"), &[2_000.0, 0.0, 50.0, 50.0], 0.0);
    assert!(
        near(at("g1")[0] - at("a")[0] - 100.0, 10.0, 0.1)
            && near(at("f")[0] - at("g2")[0] - 50.0, 10.0, 0.1)
    );
}

/// `CNV-214`: the arrow would be 400 points long if it took a place.
#[test]
fn cnv214_arrows_take_no_place_and_follow() {
    let mut canvas = drawing([
        shape("a", [0.0, 0.0, 100.0, 50.0]),
        shape("b", [500.0, 300.0, 100.0, 50.0]),
        arrow("x", &[[104.0, 25.0], [496.0, 325.0]], Some("a"), Some("b")),
    ]);
    lay_out(&mut canvas, &ids(&["a", "b", "x"]), Arrangement::Row, 50.0);
    let [a, b] = ["a", "b"].map(|n| canvas.get(&id(n)).unwrap().area);
    assert!(near(b[0] - a[0] - 100.0, 50.0, 0.1), "{a:?} {b:?}");
    let ends = canvas.get(&id("x")).unwrap().points();
    let (from, to) = (ends[0], ends[ends.len() - 1]);
    // The ends stand at most 4 points and the width of a line beside the edges that face each other.
    assert!(
        near(from[0], a[0] + 100.0, 8.0) && near(to[0], b[0], 8.0),
        "{from:?} to {to:?}"
    );
}

/// `CNV-215`: every pair would be 200 million comparisons.
#[test]
fn cnv215_a_canvas_of_20_000_elements_is_sorted() {
    let hues = [RED, BLUE, CanvasColor::Named(Hue::Green)];
    let mut canvas = drawing((0_u16..20_000).map(|i| {
        let mut e = full(
            &format!("e{i}"),
            [
                f32::from(i % 200) * 20.0,
                f32::from(i / 200) * 20.0,
                10.0,
                10.0,
            ],
        );
        e.look.fill = Some(hues[usize::from(i) % 3]);
        e
    }));
    let all: Vec<_> = canvas.elements().map(|e| e.id.clone()).collect();
    let piles = cluster_out(&mut canvas, &all, ClusterBy::Color, Arrangement::Grid, 5.0);
    // 20,000 = 3 · 6,666 + 2, and the first two colors get the rest.
    assert_eq!(
        piles.iter().map(|p| p.members.len()).collect::<Vec<_>>(),
        [6_667, 6_667, 6_666]
    );
}

/// The middle of an element.
fn center(e: &Element) -> [f32; 2] {
    let [x, y, w, h] = e.area;
    [x + w / 2.0, y + h / 2.0]
}

/// `CNV-216`
#[test]
fn cnv216_what_an_element_says_and_where_it_is_stays() {
    let mut start = colored(
        "n",
        [100.0, 100.0, 200.0, 150.0],
        Some(RED),
        Some("late"),
        Some("Ben"),
    );
    start.groups = ids(&["g", "h"]);
    start.angle = 0.25;
    let kinds = [
        Kind::Card,
        Kind::Rectangle,
        Kind::Ellipse,
        Kind::Diamond,
        Kind::Shape(Outline::Cloud),
        Kind::Text,
    ];
    for kind in kinds {
        let mut canvas = drawing([start.clone(), shape("g2", [0.0, 0.0, 9.0, 9.0])]);
        assert_eq!(
            convert(&mut canvas, &ids(&["n"]), kind),
            ids(&["n"]),
            "{kind:?}"
        );
        let e = canvas.get(&id("n")).unwrap();
        assert_eq!(Kind::of(e), Some(kind));
        assert!(
            words(e).contains('n') && words(e).trim() == "n",
            "{kind:?} says {:?}",
            words(e)
        );
        assert_near(&center(e), &center(&start), 0.01);
        assert!(near(e.angle, 0.25, 0.0) && e.groups == start.groups);
        let color = if kind == Kind::Text {
            Some(e.look.ink)
        } else {
            e.look.fill
        };
        assert_eq!(color, Some(RED), "{kind:?}");
    }
    let card = converted(&start, Kind::Card).unwrap();
    assert!(
        card_of(&card).tags == [Tag::named("late")]
            && card_of(&card).person.as_deref() == Some("Ben")
    );
    let back = note_of(&converted(&card, Kind::Note(Paper::Square)).unwrap());
    assert!(
        back.tags == [Tag::named("late")]
            && back.author.as_deref() == Some("Ben")
            && back.text == "n"
    );
}

/// `CNV-217`
#[test]
fn cnv217_a_color_that_is_not_that_of_the_area_becomes_it() {
    let plain = note("n", [0.0, 0.0, 200.0, 200.0], "Words");
    assert_eq!(plain.look.fill, None);
    let yellow = Some(CanvasColor::Named(Hue::Yellow));
    assert_eq!(
        converted(&plain, Kind::Rectangle).unwrap().look.fill,
        yellow
    );
    let mut red = text("t", [0.0, 0.0, 200.0, 40.0], "Words");
    red.look.ink = RED;
    assert_eq!(converted(&red, Kind::Ellipse).unwrap().look.fill, Some(RED));
    assert_eq!(
        converted(&red, Kind::Note(Paper::Square))
            .unwrap()
            .look
            .fill,
        Some(RED)
    );
}

/// `CNV-218`
#[test]
fn cnv218_steps_become_lines_and_paper_changes_nothing_else() {
    let steps = ["first", "second"]
        .map(|t| CardTask {
            text: t.to_owned(),
            done: false,
        })
        .into();
    let card = Card {
        title: "Title".to_owned(),
        text: "Body".to_owned(),
        tasks: steps,
        progress: Some(Progress::Open),
        ..Card::default()
    };
    let card = object("c", [0.0, 0.0, 200.0, 200.0], Object::Card(card));
    for kind in [Kind::Note(Paper::Square), Kind::Rectangle, Kind::Text] {
        let said = words(&converted(&card, kind).unwrap());
        let lines: Vec<_> = said.lines().map(str::trim).collect();
        let place = |word: &str| {
            lines
                .iter()
                .position(|l| l.contains(word))
                .unwrap_or_else(|| panic!("{word} in {said:?}"))
        };
        assert!(
            place("Title") <= place("Body")
                && place("Body") < place("first")
                && place("first") < place("second"),
            "{said:?}"
        );
    }
    let mut before = colored(
        "n",
        [0.0, 0.0, 200.0, 200.0],
        None,
        Some("late"),
        Some("Ben"),
    );
    before.angle = 0.5;
    let after = converted(&before, Kind::Note(Paper::Round)).unwrap();
    let mut expected = note_of(&before);
    expected.paper = Paper::Round;
    assert!(note_of(&after) == expected);
    assert!(
        after.look == before.look && near(after.angle, 0.5, 0.0),
        "a plain note stays plain"
    );
    assert_near(&center(&after), &center(&before), 0.01);
}

/// `CNV-219`
#[test]
fn cnv219_what_cannot_be_turned_stays() {
    let mut locked = full("locked", [0.0, 0.0, 50.0, 50.0]);
    locked.locked = true;
    let mut canvas = drawing([
        locked,
        line("x", &[[0.0, 0.0], [90.0, 9.0]]),
        frame("f", [500.0, 0.0, 90.0, 90.0]),
        full("a", [100.0, 0.0, 50.0, 50.0]),
    ]);
    let before = canvas.clone();
    assert_eq!(
        convert(
            &mut canvas,
            &ids(&["locked", "x", "f", "a", "unknown"]),
            Kind::Ellipse
        ),
        ids(&["a"])
    );
    for name in ["locked", "x", "f"] {
        assert!(canvas.get(&id(name)) == before.get(&id(name)), "{name}");
    }
    assert_eq!(canvas.get(&id("a")).unwrap().form, Form::Ellipse);
    assert!(converted(before.get(&id("x")).unwrap(), Kind::Card).is_none());
    assert_eq!(Kind::of(before.get(&id("x")).unwrap()), None);
    assert!(
        bounds(canvas.get(&id("a")).unwrap())
            .iter()
            .all(|v| v.is_finite())
    );
}

/// `CNV-204`: in the note itself, by its button.
#[test]
fn cnv204_a_reaction_is_given_by_its_button() {
    let mut desk = Desk::open(&drawing([note("n", [0.0, 0.0, 400.0, 400.0], "Words")]));
    desk.focus();
    desk.double([200.0, 200.0]);
    desk.press_control(&told().love);
    desk.hold(Mods::NONE);
    desk.press_ground();
    let given = note_of(&desk.get("n")).reactions;
    assert_eq!(
        given
            .iter()
            .map(|r| (r.sign, r.count, r.mine))
            .collect::<Vec<_>>(),
        [(ReactionSign::Love, 1, true)]
    );
}
