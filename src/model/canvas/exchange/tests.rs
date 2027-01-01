//! Both ways, what others write, and texts that mean harm.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};

use super::*;
use crate::model::base::Id;
use crate::model::canvas::element::*;
use crate::model::canvas::{
    CanvasImage, Card, CardTask, CellRange, FieldKind, FilterTest, Layout, Mind, MindFlow, Note,
    NoteReaction, Object, Outline, Paper, Progress, ReactionSign, RecordChoice, RecordField,
    RecordFilter, RecordSort, RecordValue, Records, Slot, Table, TableAxis, Tag, TimeScale, Topic,
};
use crate::model::time::Date;

/// A drawing made by Excalidraw 0.18.1 itself.
const FOREIGN: &str = include_str!("tests/foreign.excalidraw");

fn id(text: &str) -> Id {
    Id::new(text)
}

fn boxed(name: &str, form: Form) -> Element {
    Element::new(id(name), form, [10.25, -20.1, 160.3, 80.7])
}

/// A drawing with each form, and values that no file format has by itself.
fn all() -> Canvas {
    let mut canvas = Canvas::new();
    let mut frame = boxed("frame", Form::Frame("Plan".into()));
    frame.look.round = false;
    let mut shape = boxed("shape", Form::Shape(Outline::Hexagon));
    shape.label = Some(Words::new("Prepare\nit"));
    shape.angle = 0.3;
    shape.groups = vec![id("in"), id("out")];
    shape.look.fill = Some(CanvasColor::Named(Hue::Teal));
    let mut rectangle = boxed("a", Form::Rectangle);
    rectangle.label = Some(Words {
        size: 13.3,
        font: CanvasFont::Code,
        align: TextAlign::Right,
        wraps: true,
        ..Words::new("a \"label\" \\ with words that go on and on")
    });
    rectangle.frame = Some(id("frame"));
    rectangle.link = Some("https://example.org/?a=b&c".into());
    rectangle.locked = true;
    rectangle.look = Look {
        // By chance the red and the black of the palette.
        ink: CanvasColor::Rgb([0xe0, 0x31, 0x31]),
        fill: Some(CanvasColor::Rgb([0xff, 0xc9, 0xc9])),
        hatch: Hatch::Zigzag,
        width: 1.7,
        dashes: Dashes::Dotted,
        hand: Hand::Quick,
        round: false,
        opacity: 0.37,
    };
    let mut ellipse = boxed("b", Form::Ellipse);
    ellipse.seed = u32::MAX;
    ellipse.angle = -1.234_567;
    let points = [[3.3, 4.7], [-50.9, 12.1], [80.123, -9.9]];
    let mut arrow = Element::line(id("arrow"), &points, [Head::OneOrMany, Head::DiamondEdge]);
    arrow.label = Some(Words::new("then"));
    arrow.look.round = false;
    let Form::Line(line) = &mut arrow.form else {
        unreachable!()
    };
    line.course = Course::Curved;
    line.ends = [("a", [0.5, 0.5]), ("shape", [0.1, 0.93])].map(|(to, at)| {
        Some(Attachment {
            to: id(to),
            at,
            gap: 5.5,
        })
    });
    canvas
        .add_all([frame, shape, rectangle, ellipse, arrow])
        .unwrap();
    canvas.add(boxed("rhomb", Form::Diamond)).unwrap();
    for (at, course) in [Course::Sharp, Course::Curved, Course::Elbow]
        .into_iter()
        .enumerate()
    {
        let name = format!("line-{at}");
        let points = [[7.7, 1.1], [90.3, 1.1], [90.3, 44.4], [7.7, 1.1]];
        let mut line = Element::line(id(&name), &points, [Head::None; 2]);
        let Form::Line(own) = &mut line.form else {
            unreachable!()
        };
        own.course = course;
        canvas.add(line).unwrap();
    }
    let corners = [[0.1, 0.2], [30.0, 0.2], [30.0, 44.4], [90.7, 44.4]];
    let mut elbow = Element::line(id("elbow"), &corners, [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut elbow.form {
        line.course = Course::Elbow;
        line.pinned = vec![0, 1];
    }
    canvas.add(elbow).unwrap();
    let pen = |pressures| {
        Form::Pen(PenLine {
            points: Vec::new(),
            pressures,
        })
    };
    for (name, pressures) in [("pen", vec![0.1, 0.55, 1.0]), ("quick", Vec::new())] {
        let mut pen = Element::new(id(name), pen(pressures), [0.0; 4]);
        pen.set_points(&points);
        canvas.add(pen).unwrap();
    }
    let words = Words {
        font: CanvasFont::Plain,
        align: TextAlign::Left,
        ..Words::new("Zeile 1\n\n  Zeile 3 – ä")
    };
    canvas.add(boxed("text", Form::Text(words))).unwrap();
    canvas.add(boxed("image", Form::Image(id("cat")))).unwrap();
    let image = |bytes: &[u8]| CanvasImage {
        mime: "image/png".into(),
        bytes: bytes.into(),
    };
    canvas.add_image(id("cat"), image(&[1, 2, 3, 255])).unwrap();
    canvas.add_image(id("unused"), image(&[0])).unwrap();
    canvas.ground = Some(CanvasColor::Named(Hue::Yellow));
    canvas
}

/// A list in which each kind of field, value and test stands.
fn records() -> Records {
    let field = |name: &str, kind| RecordField::new(name, name.to_uppercase(), kind);
    let mut states = ["open", "done"].map(|name| RecordChoice::new(name, name, Hue::Teal));
    states[0] = states[0].clone().limited(3).ruled("Clear \"and\" small");
    let fields = vec![
        field("name", FieldKind::Text),
        field("cost", FieldKind::Number),
        field("from", FieldKind::Date),
        field("state", FieldKind::Choice(states.to_vec())),
        field("who", FieldKind::Person),
        field("paid", FieldKind::Check),
        field("steps", FieldKind::Tasks),
    ];
    let mut list = Records::new("Work", fields).unwrap();
    let first = list.add("Pack \"all\"", None).unwrap();
    list.add("Move", None).unwrap();
    let open = Some(RecordValue::Choice(id("open")));
    let step = CardTask {
        text: "Ask [x]".into(),
        done: true,
    };
    for (field, value) in [
        // The shortest decimal and one that needs all its places.
        ("cost", RecordValue::Number(0.1 + 0.2)),
        ("from", RecordValue::Date(-3)),
        ("state", open.clone().unwrap()),
        ("who", RecordValue::Person("Mia".into())),
        ("paid", RecordValue::Check(true)),
        ("steps", RecordValue::Tasks(vec![step])),
    ] {
        list.set(&first, &id(field), Some(value)).unwrap();
    }
    assert!(list.set_width(&id("cost"), 99.5));
    list.layout = Layout::Timeline;
    list.scale = TimeScale::Months;
    list.columns = Some(id("who"));
    list.sections = Some(id("state"));
    list.span = [None, Some(id("from"))];
    list.estimate = Some(id("cost"));
    list.sorts = vec![RecordSort {
        field: id("cost"),
        falling: true,
    }];
    let filter = |field: &str, test| RecordFilter {
        field: id(field),
        test,
    };
    list.filters = vec![
        filter("name", FilterTest::Contains("a".into())),
        filter("state", FilterTest::OneOf(vec![open, None])),
        filter(
            "cost",
            FilterTest::Between([Some(RecordValue::Number(1e300)), None]),
        ),
    ];
    list
}

#[test]
fn cnv140_a_list_of_records_comes_back_or_is_refused() {
    let whole = records::write(&records());
    let read = |value: &Value| records::read(value.as_object().unwrap());
    assert_eq!(read(&whole), Some(records()));
    assert!(
        records::summary(&records()).contains("Pack \"all\" | 0.30000000000000004 | 1969-12-29")
    );
    for (place, broken) in [
        ("/fields/0/kind", json!("number")),
        ("/fields/1/id", json!("name")),
        ("/fields/1/width", json!(1e9)),
        ("/fields/3/choices/0/color", json!("#010203")),
        ("/records/0/values/cost", json!({ "number": "inf" })),
        ("/records/0/values/state", json!({ "choice": "gone" })),
        ("/records/0/values/who", json!(3)),
        ("/records/1/id", whole["records"][0]["id"].clone()),
        ("/sorts/0", json!(null)),
        ("/filters/2/between", json!([null])),
        ("/filters/1/one", json!(vec![Value::Null; 5_002])),
        ("/scale", json!("years")),
        ("/fields/3/choices/0/limit", json!(0)),
        ("/fields/3/choices/0/limit", json!(-1)),
        ("/fields/3/choices/0/limit", json!(2.5)),
        ("/fields/3/choices/0/rule", json!("x".repeat(2_001))),
        ("/records/0/values/steps/tasks", json!([{ "text": 3 }])),
    ] {
        let mut value = whole.clone();
        *value.pointer_mut(place).unwrap() = broken;
        assert_eq!(read(&value), None, "{place}");
    }
    // A file from before columns had limits and rules is a list too.
    let mut older = whole.clone();
    older.as_object_mut().unwrap().remove("estimate");
    let first = older.pointer_mut("/fields/3/choices/0").unwrap();
    first
        .as_object_mut()
        .unwrap()
        .retain(|key, _| key != "limit" && key != "rule");
    let older = read(&older).unwrap();
    assert_eq!(
        (older.estimate.clone(), older.fields()[3].choices()[0].limit),
        (None, None)
    );
    let mut many = whole.clone();
    let one = json!({ "id": "x", "values": {} });
    many["records"] = json!(vec![one; 5_001]);
    assert_eq!(read(&many), None);
}

fn objects() -> Vec<Object> {
    let tags = vec![
        Tag {
            name: "new".into(),
            color: CanvasColor::Named(Hue::Violet),
        },
        Tag {
            name: String::new(),
            color: CanvasColor::Rgb([1, 2, 3]),
        },
    ];
    let topic = |text: &str, topics| Topic {
        text: text.into(),
        topics,
        folded: text == "b",
        color: (text == "a").then_some(CanvasColor::Named(Hue::Teal)),
        left: (text == "c").then_some(true),
    };
    vec![
        Object::Note(Note {
            text: "Ask\nthem".into(),
            tags: tags.clone(),
            author: Some("Mia".into()),
            paper: Paper::Wide,
            reactions: ReactionSign::ALL
                .map(|sign| NoteReaction {
                    sign,
                    count: 3,
                    mine: sign == ReactionSign::Idea,
                })
                .into(),
        }),
        Object::Note(Note::default()),
        Object::Card(Card {
            title: "Call".into(),
            text: "before noon".into(),
            tags,
            person: None,
            due: Date::new(2027, 1, 15),
            progress: Some(Progress::Blocked),
            tasks: vec![
                CardTask {
                    text: "find the number".into(),
                    done: true,
                },
                CardTask::default(),
            ],
        }),
        Object::Card(Card::default()),
        Object::Note(Note {
            paper: Paper::Round,
            ..Note::default()
        }),
        Object::Table(table()),
        Object::Records(records()),
        Object::Records(Records::default()),
        Object::Mind(Mind {
            root: topic(
                "root",
                vec![
                    topic("a", vec![topic("a1", vec![topic("a11", vec![])])]),
                    topic("b", vec![topic("b1", vec![]), topic("b2", vec![])]),
                    topic("c", vec![]),
                ],
            ),
            flow: MindFlow::Down,
        }),
        Object::Mind(Mind::default()),
        Object::Slot(Slot {
            kind: "chart".into(),
            data: r#"{"a":[1]}"#.into(),
            name: "Orders".into(),
        }),
    ]
}

fn table() -> Table {
    let mut table = Table::of_texts([["a", "b\nc", ""], ["", "d", "e"], ["f", "", "g"]]).unwrap();
    table.set_size(TableAxis::Rows, 1, 60.0);
    table.set_size(TableAxis::Columns, 2, 99.5);
    table.set_head(TableAxis::Columns, true);
    table.merge(CellRange::new([1, 0], [2, 1]));
    table.change(CellRange::one([0, 1]), |cell| {
        cell.fill = Some(CanvasColor::Named(Hue::Teal));
        cell.align = TextAlign::Right;
        cell.bold = true;
    });
    table.font = CanvasFont::Code;
    table.letters = 12.0;
    table
}

fn same(canvas: &Canvas) {
    let opened = read_excalidraw(&write_excalidraw(canvas)).unwrap();
    for (new, old) in opened.canvas.elements().zip(canvas.elements()) {
        assert_eq!(new, old);
    }
    assert_eq!(&opened.canvas, canvas);
    assert_eq!(opened.losses, []);
}

#[test]
fn cnv140_notes_and_cards_may_lack_a_value_but_not_have_a_broken_one() {
    let note = json!({ "kind": "note", "tags": [] });
    let card = json!({ "kind": "card", "title": "", "text": "", "tags": [] });
    let read = |value: &Value| objects::read(value);
    assert_eq!(read(&note), Some(Object::Note(Note::default())));
    assert_eq!(read(&card), Some(Object::Card(Card::default())));
    let reaction = |count: i64| json!([{ "sign": "love", "count": count, "mine": false }]);
    for (object, name, broken) in [
        (&note, "paper", json!("star")),
        (&note, "paper", json!(1)),
        (&note, "reactions", reaction(-1)),
        (&note, "reactions", reaction(1 << 40)),
        (&note, "reactions", json!("love")),
        (&card, "due", json!("2027-02-30")),
        (&card, "progress", json!("nearly")),
        (&card, "tasks", json!([{ "text": "a" }])),
    ] {
        let mut object = object.clone();
        object[name] = broken;
        assert_eq!(read(&object), None, "{name}");
    }
}

#[test]
fn cnv140_a_drawing_comes_back_as_it_was() {
    same(&Canvas::new());
    same(&all());
    let mut canvas = Canvas::new();
    for (at, object) in objects().into_iter().enumerate() {
        let mut element = boxed(&format!("object-{at}"), Form::Object(Box::new(object)));
        element.look.fill = Some(CanvasColor::Named(Hue::Yellow));
        canvas.add(element).unwrap();
    }
    same(&canvas);
    let mut canvas = Canvas::new();
    for shape in Outline::ALL {
        let mut element = boxed(shape.name(), Form::Shape(*shape));
        element.label = Some(Words::new("in it"));
        canvas.add(element).unwrap();
    }
    same(&canvas);
    for color in Hue::ALL
        .map(CanvasColor::Named)
        .into_iter()
        .chain([[255; 3], [0; 3], [0xff, 0xec, 0x99]].map(CanvasColor::Rgb))
    {
        canvas.ground = Some(color);
        let mut element = boxed("color", Form::Rectangle);
        element.look.ink = color;
        element.look.fill = Some(color);
        canvas.remove(&[id("color")]);
        canvas.add(element).unwrap();
        same(&canvas);
    }
}

#[test]
fn cnv140_places_and_points_come_back_exactly() {
    let mut dice = Dice(7);
    let mut canvas = Canvas::new();
    for at in 0..500 {
        let mut number = || (dice.below(2_000_000) as f32 / 7.0 - 100_000.0) / 13.0;
        let points: Vec<[f32; 2]> = (0..5).map(|_| [number(), number()]).collect();
        let mut line = Element::line(id(&at.to_string()), &points, [Head::None, Head::Arrow]);
        line.look.opacity = (at % 101) as f32 / 101.0;
        line.angle = number();
        canvas.add(line).unwrap();
    }
    same(&canvas);
}

#[test]
fn cnv152_the_slides_keep_their_order_and_their_notes() {
    let frames = ["one", "two", "three"].map(|name| boxed(name, Form::Frame(name.into())));
    let mut canvas = Canvas::new();
    canvas.add_all(frames).unwrap();
    canvas.add_all([boxed("shape", Form::Rectangle)]).unwrap();
    let order = ["three", "one", "two"].map(id).to_vec();
    canvas.deck.set_order(order).unwrap();
    canvas
        .deck
        .set_notes(id("two"), "Say \"hello\"\nand wait")
        .unwrap();
    canvas.deck.leave_out(id("three"), true);
    same(&canvas);

    let mut file: Value = serde_json::from_str(&write_excalidraw(&canvas)).unwrap();
    let long = "x".repeat(20_001);
    for value in file["elements"].as_array_mut().unwrap() {
        let slide = json!({ "place": 1, "notes": long, "leftOut": "yes" });
        value["customData"][OWN]["slide"] = slide;
    }
    let read = read_excalidraw(&file.to_string()).unwrap();
    assert_eq!(read.canvas.deck.order().len(), 3, "a shape is no slide");
    assert_eq!(read.canvas.deck.all_notes().count(), 0);
    assert_eq!(read.canvas.deck.left_out().count(), 0);
    let notes = read.losses.iter().find(|loss| loss.what == "notes");
    assert_eq!(notes.unwrap().count, 3);
}

#[test]
fn cnv141_the_clipboard_holds_the_same_without_a_ground() {
    let mut canvas = all();
    let text = write_clipboard(&canvas);
    let root: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(root["type"], "excalidraw/clipboard");
    canvas.ground = None;
    assert_eq!(read_excalidraw(&text).unwrap().canvas, canvas);
}

#[test]
fn cnv142_a_label_is_a_text_in_its_container() {
    let text = write_excalidraw(&all());
    let root: Value = serde_json::from_str(&text).unwrap();
    let elements = root["elements"].as_array().unwrap();
    let of = |id: &str| elements.iter().find(|e| e["id"] == id).unwrap();
    let label = of("a-text");
    assert_eq!(label["containerId"], "a");
    assert!(label["text"].as_str().unwrap().contains('\n'));
    let bound = of("a")["boundElements"].as_array().unwrap();
    assert!(bound.contains(&json!({ "id": "a-text", "type": "text" })));
    assert!(bound.contains(&json!({ "id": "arrow", "type": "arrow" })));
    // A shape that Excalidraw does not know is a closed line, in a group with its text.
    assert_eq!(of("shape")["type"], "line");
    // The part of an elbow arrow between two others that stays, as Excalidraw counts.
    let fixed = of("elbow")["fixedSegments"].as_array().unwrap();
    assert_eq!(fixed.len(), 1);
    assert_eq!(fixed[0]["index"], 2);
    let groups = |id: &str| of(id)["groupIds"][0].clone();
    assert_eq!(groups("shape"), groups("shape-text"));
}

#[test]
fn cnv143_a_drawing_of_excalidraw_is_read() {
    let opened = read_excalidraw(FOREIGN).unwrap();
    let canvas = &opened.canvas;
    let of = |name: &str| canvas.get(&id(name)).unwrap();
    let words = |name: &str| of(name).words().unwrap().text.clone();
    assert_eq!(words("start"), "Start here");
    assert_eq!(of("start").look.ink, CanvasColor::Named(Hue::Ink));
    assert_eq!(of("start").look.fill, Some(CanvasColor::Named(Hue::Blue)));
    assert_eq!(words("way"), "goes to");
    let Form::Line(line) = &of("way").form else {
        panic!("no line")
    };
    assert_eq!(line.heads, [Head::None, Head::Arrow]);
    let ends = line
        .ends
        .each_ref()
        .map(|e| e.as_ref().unwrap().to.as_str());
    assert_eq!(ends, ["start", "end"]);
    assert_eq!(of("end").form, Form::Ellipse);
    assert_eq!(of("note").words().unwrap().font, CanvasFont::Hand);
    assert_eq!(of("end").frame.as_ref().unwrap().as_str(), "frame");
    // And once more through our own file.
    same(canvas);
}

#[test]
fn cnv144_what_is_unknown_is_named_and_the_rest_stays() {
    let file = json!({ "type": "excalidraw", "elements": [
        { "type": "rectangle", "id": "a", "x": 5, "width": 10, "height": 10,
          "customData": { "other": 1 } },
        { "type": "embeddable", "id": "video", "link": "https://example.org", "width": 9 },
        { "type": "ellipse", "id": "opens", "link": "file:///etc/passwd", "width": 9, "height": 9 },
        { "type": "hologram", "id": "h" },
        { "type": "hunter2 is a secret", "id": "s" },
        { "type": "ellipse", "id": "gone", "isDeleted": true },
        { "type": "arrow", "id": "x", "points": [[0, 0], [9, 0]], "endArrowhead": "cardinality_zero_or_many",
          "startBinding": { "elementId": "gone", "focus": 0, "gap": 1 } },
        { "type": "image", "id": "i", "fileId": "f", "crop": { "x": 0 }, "scale": [-1, 1] },
        { "type": "text", "id": "t", "text": "alone", "containerId": "nobody" },
        { "type": "rectangle", "id": "a" },
        7,
    ]});
    let opened = read_excalidraw(&file.to_string()).unwrap();
    let losses: Vec<(&str, usize)> = opened
        .losses
        .iter()
        .map(|l| (l.what.as_str(), l.count))
        .collect();
    assert_eq!(
        losses,
        [
            ("?", 1),
            ("cardinality_zero_or_many", 1),
            ("crop", 1),
            ("customData", 1),
            ("embeddable", 1),
            ("files", 1),
            ("hologram", 1),
            ("link", 1),
            ("scale", 1),
        ]
    );
    let canvas = opened.canvas;
    assert_eq!(canvas.elements().len(), 7);
    assert_eq!(canvas.get(&id("opens")).unwrap().link, None);
    let video = canvas.get(&id("video")).unwrap();
    assert_eq!(video.link.as_deref(), Some("https://example.org"));
    assert!(matches!(&canvas.get(&id("t")).unwrap().form, Form::Text(w) if w.text == "alone"));
    let Form::Line(line) = &canvas.get(&id("x")).unwrap().form else {
        panic!("no line")
    };
    assert_eq!(line.ends, [None, None]);
}

#[test]
fn cnv145_a_shape_that_was_moved_and_resized_elsewhere_stays_a_shape() {
    let mut canvas = Canvas::new();
    let mut shape = Element::new(
        id("s"),
        Form::Shape(Outline::Triangle),
        [0.0, 0.0, 100.0, 50.0],
    );
    shape.label = Some(Words::new("old"));
    canvas.add(shape).unwrap();
    canvas
        .add(boxed("n", Form::Object(Box::new(objects().remove(0)))))
        .unwrap();
    let mut root: Value = serde_json::from_str(&write_excalidraw(&canvas)).unwrap();
    for element in root["elements"].as_array_mut().unwrap() {
        if element["id"] == "s" {
            element["x"] = json!(element["x"].as_f64().unwrap() + 30.0);
            for point in element["points"].as_array_mut().unwrap() {
                point[0] = json!(point[0].as_f64().unwrap() * 2.0);
            }
        }
        if element["type"] == "text" {
            element["originalText"] = json!("new");
        }
    }
    let opened = read_excalidraw(&root.to_string()).unwrap().canvas;
    let shape = opened.get(&id("s")).unwrap();
    assert_eq!(shape.form, Form::Shape(Outline::Triangle));
    let wanted = [-20.0, 0.0, 200.0, 50.0];
    for (is, wanted) in shape.area.into_iter().zip(wanted) {
        assert!((is - wanted).abs() < 0.01, "{:?}", shape.area);
    }
    assert_eq!(shape.words().unwrap().text, "new");
    let note = &opened.get(&id("n")).unwrap().form;
    assert!(
        matches!(note, Form::Object(o) if matches!(&**o, Object::Note(n) if n.text == "new" && n.tags.len() == 2))
    );
}

#[test]
fn cnv146_an_older_arrow_aims_at_the_middle_or_beside_it() {
    let file = |y: f64| {
        json!({ "type": "excalidraw", "elements": [
            { "type": "rectangle", "id": "a", "x": 100, "y": 0, "width": 100, "height": 100 },
            { "type": "arrow", "id": "w", "x": 0, "y": y, "points": [[0, 0], [95, 0]],
              "endBinding": { "elementId": "a", "focus": 0.2, "gap": 5 } },
        ]})
        .to_string()
    };
    let aim = |y: f64| {
        let canvas = read_excalidraw(&file(y)).unwrap().canvas;
        let Form::Line(line) = &canvas.get(&id("w")).unwrap().form else {
            panic!("no line")
        };
        line.ends[1].clone().unwrap()
    };
    assert_eq!(aim(50.0).at, [0.5, 0.5]);
    assert_eq!(aim(20.0).at, [0.5, 0.2]);
    assert_eq!(aim(20.0).gap, 5.0);
}

#[test]
fn cnv147_limits_hold_and_errors_repeat_nothing() {
    let bad = [
        "",
        "hello",
        "{",
        "[]",
        r#"{"type":"excalidraw","elements":7}"#,
        r#"{"type":"hunter2","elements":[]}"#,
        r#"{"type":"excalidraw","elements":[{"type":"rectangle","id":"hunter2","x":1e300}]}"#,
        r#"{"type":"excalidraw","elements":[{"type":"text","id":"a","text":"x","x":1e7}]}"#,
    ];
    for text in bad {
        let error = read_excalidraw(text).unwrap_err();
        assert!(!format!("{error} {error:?}").contains("hunter2"));
    }
    let deep = format!(
        r#"{{"type":"excalidraw","elements":{}"#,
        "[".repeat(1_000_000)
    );
    assert!(read_excalidraw(&deep).is_err());
    let wide = format!(
        r#"{{"type":"excalidraw","elements":[{}1]}}"#,
        "1,".repeat(VALUES)
    );
    let limit = |limit| Err(ModelError::LimitExceeded { limit });
    assert_eq!(read_excalidraw(&wide), limit("canvas_file"));
    let many = format!(
        r#"{{"type":"excalidraw","elements":[{}{{}}]}}"#,
        "{},".repeat(100_000)
    );
    assert_eq!(read_excalidraw(&many), limit("canvas_elements"));
}

#[test]
fn cnv147_pictures_are_bytes_of_pictures_only() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (b"fo", "Zm8="),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg=="),
    ] {
        assert_eq!(base64::encode(bytes), text);
        assert_eq!(base64::decode(text).unwrap(), bytes);
    }
    assert_eq!(base64::decode("Zm9vYg").unwrap(), b"foob");
    for bad in ["Z", "Zg!=", "Zm 9"] {
        assert_eq!(base64::decode(bad), None);
    }
    for url in [
        "data:text/html;base64,Zg==",
        "data:image/png,Zg==",
        "https://example.org/a.png",
        "data:image/<b>;base64,Zg==",
    ] {
        let file = json!({ "type": "excalidraw", "files": { "a": { "dataURL": url } } });
        let opened = read_excalidraw(&file.to_string()).unwrap();
        assert_eq!(opened.canvas.images().count(), 0, "{url}");
        assert_eq!(opened.losses.len(), 1);
    }
}

/// Xorshift: the same numbers in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 16).unwrap() % end
    }
}

/// Another value somewhere in a file.
fn spoil(value: &mut Value, dice: &mut Dice) {
    let odd = [
        Value::Null,
        json!(-1),
        json!(1e308),
        json!(0.0),
        json!(""),
        json!("a"),
        json!("frame"),
        json!("line"),
        json!([[1, 2], [3]]),
        json!({ "elementId": "arrow" }),
        json!(true),
        json!("é".repeat(300)),
    ];
    let inner = match value {
        Value::Array(all) if !all.is_empty() => {
            let at = dice.below(all.len());
            all.get_mut(at)
        }
        Value::Object(all) if !all.is_empty() => {
            let at = dice.below(all.len());
            all.values_mut().nth(at)
        }
        _ => None,
    };
    match inner {
        Some(inner) if dice.below(6) > 0 => spoil(inner, dice),
        _ => *value = odd[dice.below(odd.len())].clone(),
    }
}

#[test]
fn cnv147_spoiled_files_give_a_drawing_or_an_error_and_never_a_panic() {
    let mut canvas = all();
    for (at, object) in objects().into_iter().enumerate() {
        let element = boxed(&format!("object-{at}"), Form::Object(Box::new(object)));
        canvas.add(element).unwrap();
    }
    let whole: Value = serde_json::from_str(&write_excalidraw(&canvas)).unwrap();
    let mut dice = Dice(42);
    let mut good = 0;
    for _ in 0..1_000 {
        let mut file = whole.clone();
        for _ in 0..=dice.below(4) {
            spoil(&mut file, &mut dice);
        }
        if let Ok(opened) = read_excalidraw(&file.to_string()) {
            good += 1;
            let again = read_excalidraw(&write_excalidraw(&opened.canvas)).unwrap();
            assert_eq!(again.canvas, opened.canvas);
        }
    }
    assert!(good > 300, "{good}");
    // Cut at any place.
    let text = whole.to_string();
    for _ in 0..500 {
        let mut end = dice.below(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        assert!(read_excalidraw(&text[..end]).is_err());
    }
}

#[test]
fn cnv147_a_flood_of_empty_pictures_is_refused_at_once() {
    let files: Vec<String> = (0..2_001)
        .map(|at| format!("\"{at}\":{{\"dataURL\":\"data:image/png;base64,\"}}"))
        .collect();
    let files = files.join(",");
    let text = format!("{{\"type\":\"excalidraw\",\"elements\":[],\"files\":{{{files}}}}}");
    let refused = crate::model::base::ModelError::LimitExceeded {
        limit: "canvas_images",
    };
    assert_eq!(read_excalidraw(&text).unwrap_err(), refused);
}
