//! Turning, sorting and finding in the view, links and drawings that need much work (`CNV-064` to
//! `CNV-068`, `CNV-071`, `CNV-118`).

use rune_kit_extended::model::canvas::{
    Arrangement, Canvas, CanvasColor, ClusterBy, Course, Element, FieldKind, Form, Hand, Hue, Kind,
    Mind, Note, Object, Paper, PenLine, RecordField, Records, Table, Tag, Topic, read_excalidraw,
};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasEvent, CanvasPanel};
use rune_kit_extended::view::messages::{CanvasLibraryMessages, CanvasMessages};
use serde_json::json;

use crate::board::{
    Desk, card, connector, drawing, fits, full, id, ids, is_control, labelled, line, near, note,
    note_of, object, text, words,
};
use crate::support::{settle, type_text};

/// `CNV-064`
#[test]
fn cnv064_what_is_chosen_becomes_another_kind_in_one_step() {
    let start = drawing([
        note("a", [0.0, 0.0, 200.0, 200.0], "Milk"),
        labelled("b", [300.0, 0.0, 200.0, 100.0], "Bread"),
    ]);
    let mut desk = Desk::open(&start);
    desk.focus();
    desk.choose(&["a", "b"]);
    assert!(desk.board().run(CanvasCommand::Turn(Kind::Card)));
    for (name, said) in [("a", "Milk"), ("b", "Bread")] {
        assert_eq!(Kind::of(&desk.get(name)), Some(Kind::Card));
        assert_eq!(words(&desk.get(name)).trim(), said);
    }
    assert!(desk.board().undo() && desk.canvas() == start && !desk.board().can_undo());
}

/// `CNV-064`
#[test]
fn cnv064_notes_become_a_table_and_a_table_notes() {
    let at = |column: u8, row: u8| {
        [
            f32::from(column) * 250.0,
            f32::from(row) * 250.0,
            200.0,
            200.0,
        ]
    };
    let start = drawing([
        note("a", at(0, 0), "one"),
        note("b", at(1, 0), "two"),
        note("c", at(0, 1), "three"),
        note("d", at(1, 1), "four"),
    ]);
    let mut desk = Desk::open(&start);
    desk.focus();
    desk.choose(&["a", "b", "c", "d"]);
    assert!(desk.board().run(CanvasCommand::ToTable));
    let tables: Vec<_> = desk
        .canvas()
        .elements()
        .filter_map(|e| match &e.form {
            Form::Object(o) => match o.as_ref() {
                Object::Table(table) => Some((e.id.clone(), table.clone())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!((tables.len(), desk.canvas().elements().len()), (1, 1));
    let (name, table) = &tables[0];
    assert_eq!(
        table.texts(table.all()),
        [["one", "two"], ["three", "four"]]
    );
    desk.choose(&[name.as_str()]);
    assert!(desk.board().run(CanvasCommand::ToNotes));
    let mut said: Vec<_> = desk.canvas().elements().map(|e| note_of(e).text).collect();
    said.sort();
    assert_eq!(said, ["four", "one", "three", "two"]);
    assert!(
        desk.board().undo() && desk.board().undo() && desk.canvas() == start,
        "one step each"
    );
}

/// `CNV-065`
#[test]
fn cnv065_what_is_chosen_is_laid_out_and_sorted() {
    let fill = |name: &str, x: f32, hue| {
        let other = hue == Hue::Blue;
        let mut said = Note::new(name);
        said.author = Some(if other { "Ben" } else { "Mara" }.to_owned());
        said.tags = vec![Tag::named(if other { "late" } else { "new" })];
        let mut e = object(name, [x, x / 3.0, 100.0, 100.0], Object::Note(said));
        e.look.fill = Some(CanvasColor::Named(hue));
        e
    };
    let start = drawing([
        fill("a", 0.0, Hue::Red),
        fill("b", 300.0, Hue::Blue),
        fill("c", 600.0, Hue::Red),
    ]);
    let mut desk = Desk::open(&start);
    desk.focus();
    for (arrangement, axis) in [(Arrangement::Row, 0), (Arrangement::Column, 1)] {
        desk.choose(&["a", "b", "c"]);
        assert!(desk.board().run(CanvasCommand::Arrange(arrangement)));
        let [a, b, c] = ["a", "b", "c"].map(|n| desk.get(n).area);
        let gaps = [b[axis] - a[axis], c[axis] - b[axis]];
        assert!(
            gaps[0] >= 100.0 && near(gaps[0], gaps[1], 0.1),
            "{arrangement:?}: {a:?} {b:?} {c:?}"
        );
        assert!(desk.board().undo() && desk.canvas() == start);
    }
    // A grid of four has two rows and two columns.
    let four = drawing(["a", "b", "c", "d"].map(|n| fill(n, 0.0, Hue::Red)));
    let mut grid = Desk::open(&four);
    grid.focus();
    grid.choose(&["a", "b", "c", "d"]);
    assert!(grid.board().run(CanvasCommand::Arrange(Arrangement::Grid)));
    for axis in [0, 1] {
        let mut places = ["a", "b", "c", "d"].map(|n| grid.get(n).area[axis]);
        places.sort_by(f32::total_cmp);
        assert!(
            near(places[0], places[1], 0.1) && near(places[2], places[3], 0.1),
            "{places:?}"
        );
        assert!(places[2] >= places[1] + 100.0, "{places:?}");
    }
    assert!(grid.board().undo() && grid.canvas() == four);
    for by in [ClusterBy::Color, ClusterBy::Tag, ClusterBy::Author] {
        desk.choose(&["a", "b", "c"]);
        assert!(desk.board().run(CanvasCommand::Sort(by)), "{by:?}");
        let [a, b, c] = ["a", "b", "c"].map(|n| desk.get(n).area);
        let apart = b[0] >= a[0].max(c[0]) + 100.0 - 0.1 || b[0] + 100.0 <= a[0].min(c[0]) + 0.1;
        assert!(apart, "b stands beside the other two: {a:?} {b:?} {c:?}");
        assert!(desk.board().undo() && desk.canvas() == start);
    }
}

fn haystack() -> Canvas {
    let table = Table::of_texts([["one", "needle 1"]]).unwrap();
    let mut records = Records::new(
        "Tasks",
        vec![RecordField::new("name", "Name", FieldKind::Text)],
    )
    .unwrap();
    records.add("needle 2", None).unwrap();
    let mut root = Topic::new("Trip");
    root.topics.push(Topic::new("needle 3"));
    let at = |row: u8| [0.0, f32::from(row) * 400.0, 300.0, 250.0];
    drawing([
        object("table", at(0), Object::Table(table)),
        object("list", at(1), Object::Records(records)),
        object("mind", at(2), Object::Mind(Mind::new(root))),
        card("card", at(3), "needle 4"),
        text("none", at(4), "Nothing here"),
        text("last", [4_000.0, 3_000.0, 300.0, 40.0], "needle 5"),
    ])
}

/// `CNV-066`
#[test]
fn cnv066_the_search_lists_what_it_finds_and_shows_what_is_picked() {
    let mut desk = Desk::open(&haystack());
    desk.focus();
    assert!(desk.board().run(CanvasCommand::Find));
    settle(&mut desk.rt);
    let canvas = desk.canvas();
    let found = |desk: &Desk, number: u8| {
        let all = desk.with_words(&format!("needle {number}"));
        all.iter().filter(|e| is_control(e)).count()
    };
    let before = [1, 2, 3, 4, 5].map(|number| found(&desk, number));
    type_text(&mut desk.rt, "NEEDLE");
    let m = CanvasMessages::default();
    let counted = desk.rt.elements().iter().any(|e| {
        [&e.text, &e.accessible_name]
            .into_iter()
            .flatten()
            .any(|t| fits(&m.found, t) && t.contains('5'))
    });
    assert!(counted, "it says that there are five");
    for (number, before) in (1..).zip(before) {
        assert!(
            found(&desk, number) > before,
            "the element with needle {number} is listed"
        );
    }
    desk.press_control("needle 5");
    assert_eq!(desk.chosen(), ids(&["last"]));
    assert!(desk.canvas() == canvas, "searching changes nothing");
    desk.measure_again();
    assert!(desk.shows([4_000.0, 3_000.0, 300.0, 40.0]));
}

/// `CNV-067`, `CNV-156`
#[test]
fn cnv067_the_library_tells_when_it_has_changed() {
    let mut desk = Desk::open_with(&drawing([full("a", [0.0, 0.0, 200.0, 100.0])]), |app| {
        (app.toolbar, app.size) = (true, (1_400.0, 900.0));
    });
    desk.choose(&["a"]);
    let before = desk.board().library().library().items.len();
    desk.board().set_panel(CanvasPanel::Library, true);
    settle(&mut desk.rt);
    desk.rt.state.events.clear();
    desk.press_control(&CanvasLibraryMessages::default().add);
    assert_eq!(desk.board().library().library().items.len(), before + 1);
    assert!(
        desk.rt
            .state
            .events
            .iter()
            .any(|e| matches!(e, CanvasEvent::LibraryChanged)),
        "{:?}",
        desk.rt.state.events
    );
}

/// `CNV-068`
#[test]
fn cnv068_lines_become_notes_or_a_mind_map() {
    let mut desk = Desk::open(&Canvas::new());
    assert!(desk.board().put_lines("one\ntwo\n\nthree", false));
    let mut said: Vec<_> = desk.canvas().elements().map(|e| note_of(e).text).collect();
    said.sort();
    assert_eq!(said, ["one", "three", "two"]);
    assert!(desk.board().undo() && desk.canvas().is_empty(), "one step");
    assert!(
        desk.board()
            .put_lines("Trip\n\tTrain\n\t\tSeat\n\tHotel", true)
    );
    let canvas = desk.canvas();
    assert_eq!(canvas.elements().len(), 1);
    let Form::Object(made) = &canvas.elements().next().unwrap().form else {
        panic!("no object")
    };
    let Object::Mind(mind) = made.as_ref() else {
        panic!("no mind map")
    };
    assert_eq!(
        mind.root.outline().trim_end(),
        "Trip\n\tTrain\n\t\tSeat\n\tHotel"
    );
}

/// `CNV-071`: the third `https` address holds a zero width space.
#[test]
fn cnv071_only_usual_addresses_are_read_from_a_file() {
    let links = [
        ("good", "https://example.org/a"),
        ("plain", "http://example.org/"),
        ("mail", "mailto:a@example.org"),
        ("script", "javascript:alert(1)"),
        ("file", "file:///etc/passwd"),
        ("hidden", "https://exam\u{200B}ple.org/"),
        ("data", "data:text/html,x"),
    ];
    let elements: Vec<_> = links.iter().map(|(name, link)| json!({
        "id": name, "type": "rectangle", "x": 0, "y": 0, "width": 50, "height": 50, "angle": 0, "link": link,
        "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "fillStyle": "solid", "strokeWidth": 2,
        "strokeStyle": "solid", "roughness": 1, "opacity": 100, "groupIds": [], "frameId": null, "roundness": null,
        "seed": 1, "version": 1, "versionNonce": 1, "isDeleted": false, "boundElements": null, "updated": 1, "locked": false
    })).collect();
    let file = json!({ "type": "excalidraw", "version": 2, "elements": elements, "appState": {}, "files": {} });
    let opened = read_excalidraw(&file.to_string()).unwrap();
    for (at, (name, link)) in links.iter().enumerate() {
        let read = opened.canvas.get(&id(name)).unwrap().link.as_deref();
        assert_eq!(read, (at < 3).then_some(*link), "{name}");
    }
    assert_eq!(
        opened
            .losses
            .iter()
            .map(|l| (l.what.as_str(), l.count))
            .collect::<Vec<_>>(),
        [("link", 4)]
    );
}

/// `CNV-118`: 40 lines with 10,000 corners each, drawn with a quick hand.
#[test]
fn cnv118_lines_that_need_much_work_change_nothing_but_the_picture() {
    let mut elements: Vec<Element> = (0_u8..40)
        .map(|at| {
            let points: Vec<_> = (0_u16..10_000)
                .map(|i| [f32::from(i) * 0.08, if i % 2 == 0 { 0.0 } else { 15.0 }])
                .collect();
            let top = f32::from(at) * 16.0;
            if at % 2 == 0 {
                let mut e = line(
                    &format!("x{at}"),
                    &points
                        .iter()
                        .map(|p| [p[0], p[1] + top])
                        .collect::<Vec<_>>(),
                );
                (e.look.hand, connector(&mut e).course) = (Hand::Quick, Course::Sharp);
                return e;
            }
            Element::new(
                id(&format!("x{at}")),
                Form::Pen(PenLine {
                    points,
                    pressures: Vec::new(),
                }),
                [0.0, top, 799.92, 15.0],
            )
        })
        .collect();
    elements.push(full("a", [850.0, 0.0, 60.0, 60.0]));
    let start = drawing(elements);
    let mut desk = Desk::open(&start);
    assert!(desk.canvas() == start, "the drawing stays as it is");
    desk.focus();
    desk.press([400.0, 16.0 * 20.0 + 7.5]);
    assert_eq!(desk.chosen().len(), 1, "a line is still chosen by a press");
    let name = desk.chosen()[0].clone();
    let before = desk.get(name.as_str());
    desk.key(Key::Right);
    let after = desk.get(name.as_str());
    assert!(
        after.area[0] > before.area[0] && after.points().len() == 10_000,
        "and moved with all its points"
    );
    assert!(desk.board().undo() && desk.canvas() == start);
}

/// `CNV-064`, `CNV-218`: another paper is another kind as well.
#[test]
fn cnv064_the_paper_of_a_note_is_turned_too() {
    let mut desk = Desk::open(&drawing([note("a", [0.0, 0.0, 200.0, 200.0], "Milk")]));
    desk.focus();
    desk.choose(&["a"]);
    assert!(
        desk.board()
            .run(CanvasCommand::Turn(Kind::Note(Paper::Round)))
    );
    assert_eq!(
        (
            note_of(&desk.get("a")).paper,
            note_of(&desk.get("a")).text.as_str()
        ),
        (Paper::Round, "Milk")
    );
}
