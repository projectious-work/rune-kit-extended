//! Files and the clipboard of Excalidraw, and library files (`CNV-140` to `CNV-152`), journey CJ6.

use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, CanvasFont, Card, CardTask, Course, Dashes, Element, FieldKind, Form,
    Hand, Hatch, Head, Hue, Library, LibraryItem, Mind, Note, Object, Opened, Outline, Paper,
    PenLine, Progress, ReactionSign, RecordField, Records, Starter, Table, Tag, TextAlign, Topic,
    move_part, read_excalidraw, read_library, way, write_clipboard, write_excalidraw,
    write_library,
};
use rune_kit_extended::view::canvas::CanvasEvent;
use serde_json::{Value, json};

use crate::board::{
    Desk, arrow, assert_near, assert_points, connector, drawing, frame, hold, host_slot, id, ids,
    labelled, line, line_of, near, note_of, object, outlined, shape, text, words,
};
use crate::drawing::picture;

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn elements(file: &Value) -> &Vec<Value> {
    file["elements"].as_array().unwrap()
}

fn open(file: &Value) -> Opened {
    read_excalidraw(&file.to_string()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// An element as Excalidraw writes it, with the fields that each kind has.
fn there(id: &str, kind: &str, area: [f32; 4], more: &Value) -> Value {
    let mut e = json!({
        "id": id, "type": kind, "x": area[0], "y": area[1], "width": area[2], "height": area[3], "angle": 0,
        "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "fillStyle": "solid", "strokeWidth": 2,
        "strokeStyle": "solid", "roughness": 1, "opacity": 100, "groupIds": [], "frameId": null,
        "roundness": null, "seed": 1, "version": 1, "versionNonce": 1, "isDeleted": false,
        "boundElements": null, "updated": 1, "link": null, "locked": false
    });
    for (key, value) in more.as_object().unwrap() {
        e[key] = value.clone();
    }
    e
}

fn file_of(elements: &[Value]) -> Value {
    json!({
        "type": "excalidraw", "version": 2, "source": "https://excalidraw.com", "elements": elements,
        "appState": { "viewBackgroundColor": "#ffffff" }, "files": {}
    })
}

fn dressed(mut e: Element, number: u8) -> Element {
    let hues = Hue::ALL;
    e.look.ink = CanvasColor::Named(hues[usize::from(number) % hues.len()]);
    e.look.fill = (!number.is_multiple_of(3)).then_some(CanvasColor::Rgb([number, 90, 200]));
    e.look.hatch =
        [Hatch::Solid, Hatch::Lines, Hatch::Crossed, Hatch::Zigzag][usize::from(number) % 4];
    e.look.dashes = [Dashes::Solid, Dashes::Dashed, Dashes::Dotted][usize::from(number) % 3];
    e.look.hand = [Hand::Ruler, Hand::Calm, Hand::Quick][usize::from(number) % 3];
    e.look.width = f32::from(number % 4) + 1.0;
    e.look.opacity = [1.0, 0.5, 0.25][usize::from(number) % 3];
    e.look.round = number.is_multiple_of(2);
    e.seed = u32::from(number) * 1000 + 7;
    if !matches!(e.form, Form::Line(_)) {
        e.angle = f32::from(number % 5) * 0.25;
    }
    e
}

fn objects() -> Vec<Element> {
    let mut note = Note::new("Remember\nthis");
    note.tags = vec![
        Tag::new("urgent", CanvasColor::Named(Hue::Red)),
        Tag::named("later"),
    ];
    note.author = Some("Mara".to_owned());
    note.paper = Paper::Wide;
    note.react(ReactionSign::Idea);
    let card = Card {
        title: "Write".to_owned(),
        text: "the report".to_owned(),
        tags: vec![Tag::named("text")],
        person: Some("Ben".to_owned()),
        progress: Some(Progress::Doing),
        tasks: vec![
            CardTask {
                text: "first".to_owned(),
                done: true,
            },
            CardTask {
                text: "second".to_owned(),
                done: false,
            },
        ],
        ..Card::default()
    };
    let mut table = Table::of_texts([["one", "two"], ["three", "four\nlines"]]).unwrap();
    table.letters = 18.0;
    let mut records = Records::new(
        "Tasks",
        vec![RecordField::new("name", "Name", FieldKind::Text)],
    )
    .unwrap();
    records.add("Paint", None).unwrap();
    let mut root = Topic::new("Trip");
    root.topics = vec![Topic::new("Train"), Topic::new("Hotel")];
    root.topics[0].folded = true;
    let all = [
        Object::Note(note),
        Object::Card(card),
        Object::Table(table),
        Object::Records(records),
        Object::Mind(Mind::new(root)),
    ];
    let mut out: Vec<_> = (0_u8..)
        .zip(all)
        .map(|(at, o)| {
            object(
                &format!("object{at}"),
                [f32::from(at) * 400.0, 2000.0, 300.0, 200.0],
                o,
            )
        })
        .collect();
    out.push(host_slot("slot", [2400.0, 2000.0, 300.0, 200.0], "chart"));
    out
}

/// A drawing with every kind of element, color, line, attachment, group, frame and picture.
fn everything() -> Canvas {
    let pen = |pressures: Vec<f32>| {
        Form::Pen(PenLine {
            points: vec![[0.0, 0.0], [20.0, 15.5], [40.0, 3.25]],
            pressures,
        })
    };
    let mut all = vec![
        Element::new(id("pen"), pen(vec![0.25, 0.5, 1.0]), [0.0, 0.0, 40.0, 15.5]),
        Element::new(id("even"), pen(Vec::new()), [100.0, 0.0, 40.0, 15.5]),
        labelled("a", [200.0, 0.0, 120.0, 60.0], "Start here"),
        Element::new(id("diamond"), Form::Diamond, [400.0, 0.0, 120.0, 60.0]),
        Element::new(id("ellipse"), Form::Ellipse, [600.0, 0.0, 120.0, 60.0]),
        text(
            "text",
            [800.0, 0.0, 120.0, 30.0],
            "Words \u{1F600} \"quoted\" \\ and\ttabs",
        ),
        Element::new(
            id("image"),
            Form::Image(id("picture")),
            [1000.0, 0.0, 120.0, 60.0],
        ),
    ];
    for (at, outline) in (0_u8..).zip(Outline::ALL) {
        let at = f32::from(at);
        all.push(outlined(
            outline.name(),
            *outline,
            [at * 150.0, 300.0, 120.0, 80.0],
        ));
    }
    let mut all: Vec<_> = (0_u8..).zip(all).map(|(at, e)| dressed(e, at)).collect();
    let heads = [
        Head::None,
        Head::Arrow,
        Head::Bar,
        Head::Circle,
        Head::Diamond,
        Head::DiamondEdge,
        Head::Dot,
        Head::Many,
        Head::One,
        Head::OneOrMany,
        Head::Triangle,
        Head::TriangleEdge,
    ];
    for (at, head) in (0_u8..).zip(heads) {
        let left = f32::from(at) * 150.0;
        let mut x = line(
            &format!("line{at}"),
            &[[left, 600.0], [left + 50.0, 640.0], [left + 100.0, 610.0]],
        );
        connector(&mut x).heads = [head, Head::None];
        connector(&mut x).course = [Course::Sharp, Course::Curved][usize::from(at) % 2];
        all.push(dressed(x, at));
    }
    let mut joined = arrow(
        "joined",
        &[[320.0, 30.0], [400.0, 30.0]],
        Some("a"),
        Some("diamond"),
    );
    connector(&mut joined).ends[0] = Some(hold("a", [0.25, 0.75], 6.0));
    all.push(joined);
    all.extend(objects());
    let mut inside = shape("inside", [3020.0, 20.0, 50.0, 50.0]);
    inside.frame = Some(id("frame"));
    inside.groups = ids(&["inner", "outer"]);
    inside.link = Some("https://example.org/a?b=c".to_owned());
    let mut other = inside.clone();
    other.id = id("locked");
    other.locked = true;
    other.link = None;
    other.groups = ids(&["inner", "outer"]);
    all.extend([inside, other, frame("frame", [3000.0, 0.0, 300.0, 200.0])]);
    let mut canvas = Canvas::new();
    canvas.ground = Some(CanvasColor::Rgb([250, 240, 230]));
    canvas.add_image(id("picture"), picture(7)).unwrap();
    canvas.add_all(all).unwrap();
    canvas.deck.set_notes(id("frame"), "Say hello").unwrap();
    canvas
}

/// `CNV-140`
#[test]
fn cnv140_a_drawing_is_the_same_after_its_way_through_a_file() {
    let canvas = everything();
    let opened = read_excalidraw(&write_excalidraw(&canvas)).unwrap();
    assert!(opened.losses.is_empty(), "{:?}", opened.losses);
    assert_eq!(opened.canvas.elements().len(), canvas.elements().len());
    for (read, written) in opened.canvas.elements().zip(canvas.elements()) {
        assert!(read == written, "{read:?}\nis not\n{written:?}");
    }
    assert_eq!(opened.canvas.ground, canvas.ground);
    assert!(opened.canvas.images().eq(canvas.images()));
    assert!(opened.canvas == canvas);
}

/// `CNV-141`
#[test]
fn cnv141_the_clipboard_text_has_no_ground_and_both_kinds_are_read() {
    let canvas = everything();
    let written = parsed(&write_clipboard(&canvas));
    assert_eq!(written["type"], "excalidraw/clipboard");
    assert!(!written.to_string().contains("viewBackgroundColor"));
    let opened = open(&written);
    assert_eq!(opened.canvas.ground, None);
    assert!(opened.canvas.elements().eq(canvas.elements()));
    for kind in ["excalidraw/clipboard", "excalidraw-api/clipboard"] {
        let file = json!({ "type": kind, "elements": [there("a", "ellipse", [5.0, 6.0, 70.0, 80.0], &json!({}))] });
        let opened = open(&file);
        assert_eq!(
            opened.canvas.get(&id("a")).unwrap().form,
            Form::Ellipse,
            "{kind}"
        );
    }
}

/// `CNV-142`
#[test]
fn cnv142_a_label_is_a_text_in_its_container() {
    let file = parsed(&write_excalidraw(&drawing([labelled(
        "a",
        [0.0, 0.0, 200.0, 90.0],
        "Start",
    )])));
    let text = elements(&file)
        .iter()
        .find(|e| e["type"] == "text")
        .expect("a text");
    assert_eq!(
        (&text["containerId"], &text["text"]),
        (&json!("a"), &json!("Start"))
    );
    let container = elements(&file).iter().find(|e| e["id"] == "a").unwrap();
    let bound = container["boundElements"].as_array().unwrap();
    assert!(
        bound
            .iter()
            .any(|b| b["type"] == "text" && b["id"] == text["id"]),
        "{bound:?}"
    );
}

/// `CNV-142`: the middle part of an elbow line is fixed by moving it.
#[test]
fn cnv142_fixed_parts_of_an_elbow_arrow_are_fixed_segments() {
    let mut x = arrow("x", &[[0.0, 0.0], [300.0, 200.0]], None, None);
    connector(&mut x).course = Course::Elbow;
    let mut canvas = drawing([x]);
    let before = way(&line_of(canvas.get(&id("x")).unwrap()));
    let part = before.len() / 2 - 1;
    let [a, b] = [before[part], before[part + 1]];
    let by = if near(a[0], b[0], 0.01) {
        [40.0, 0.0]
    } else {
        [0.0, 40.0]
    };
    let to = [
        f32::midpoint(a[0], b[0]) + by[0],
        f32::midpoint(a[1], b[1]) + by[1],
    ];
    assert!(move_part(&mut canvas, &id("x"), part, to).is_some());
    let held = line_of(canvas.get(&id("x")).unwrap());
    assert!(!held.pinned.is_empty());
    let file = parsed(&write_excalidraw(&canvas));
    let written = &elements(&file)[0];
    assert_eq!(written["elbowed"], true);
    assert_eq!(
        written["fixedSegments"].as_array().unwrap().len(),
        held.pinned.len()
    );
    let read = open(&file).canvas;
    assert_points(
        &way(&line_of(read.get(&id("x")).unwrap())),
        &way(&held),
        0.01,
    );
}

/// `CNV-143`
#[test]
fn cnv143_shapes_and_texts_of_excalidraw_are_read() {
    let file = file_of(&[
        there(
            "r",
            "rectangle",
            [10.0, 20.0, 200.0, 100.0],
            &json!({
                "strokeColor": "#123456", "backgroundColor": "#abcdef", "strokeStyle": "dashed", "opacity": 50,
                "strokeWidth": 4, "groupIds": ["g", "h"], "angle": 0.5, "locked": true, "link": "https://example.org/",
                "roughness": 0, "boundElements": [{ "type": "text", "id": "label" }, { "type": "arrow", "id": "x" }]
            }),
        ),
        there(
            "label",
            "text",
            [60.0, 58.0, 100.0, 25.0],
            &json!({
                "text": "Inside", "originalText": "Inside", "fontSize": 20, "fontFamily": 1, "textAlign": "center",
                "verticalAlign": "middle", "containerId": "r", "lineHeight": 1.25
            }),
        ),
        there(
            "d",
            "diamond",
            [300.0, 20.0, 80.0, 60.0],
            &json!({ "roundness": { "type": 2 }, "roughness": 2 }),
        ),
        there(
            "e",
            "ellipse",
            [500.0, 20.0, 80.0, 60.0],
            &json!({ "strokeStyle": "dotted", "frameId": "f" }),
        ),
        there(
            "t",
            "text",
            [300.0, 200.0, 90.0, 50.0],
            &json!({
                "text": "Two\nlines", "originalText": "Two\nlines", "fontSize": 20, "fontFamily": 3,
                "textAlign": "right", "verticalAlign": "top", "containerId": null, "lineHeight": 1.25
            }),
        ),
        there(
            "gone",
            "rectangle",
            [0.0, 0.0, 10.0, 10.0],
            &json!({ "isDeleted": true }),
        ),
        there(
            "f",
            "frame",
            [450.0, 0.0, 300.0, 200.0],
            &json!({ "name": "Plan" }),
        ),
    ]);
    let opened = open(&file);
    assert!(opened.losses.is_empty(), "{:?}", opened.losses);
    let canvas = opened.canvas;
    assert_eq!(
        canvas.elements().len(),
        5,
        "the label is part of its shape, and what was deleted is none"
    );
    let r = canvas.get(&id("r")).unwrap();
    assert_near(&r.area, &[10.0, 20.0, 200.0, 100.0], 0.001);
    assert_eq!(
        (&r.form, r.look.ink),
        (&Form::Rectangle, CanvasColor::Rgb([0x12, 0x34, 0x56]))
    );
    assert_eq!(r.look.fill, Some(CanvasColor::Rgb([0xAB, 0xCD, 0xEF])));
    assert_eq!(
        (r.look.dashes, r.look.hand, r.locked),
        (Dashes::Dashed, Hand::Ruler, true)
    );
    assert!(
        near(r.look.opacity, 0.5, 0.001)
            && near(r.look.width, 4.0, 0.001)
            && near(r.angle, 0.5, 0.001)
    );
    assert_eq!(r.groups, ids(&["g", "h"]));
    assert_eq!(r.link.as_deref(), Some("https://example.org/"));
    assert_eq!(r.label.as_ref().unwrap().text, "Inside");
    let d = canvas.get(&id("d")).unwrap();
    assert!(
        d.form == Form::Diamond
            && d.look.round
            && d.look.hand == Hand::Quick
            && d.look.fill.is_none()
    );
    let e = canvas.get(&id("e")).unwrap();
    assert!(e.form == Form::Ellipse && e.look.dashes == Dashes::Dotted && e.frame == Some(id("f")));
    assert_eq!(
        canvas.get(&id("f")).unwrap().form,
        Form::Frame("Plan".to_owned())
    );
    let t = canvas.get(&id("t")).unwrap().words().unwrap().clone();
    assert_eq!(
        (t.text.as_str(), t.font, t.align),
        ("Two\nlines", CanvasFont::Code, TextAlign::Right)
    );
    assert!(near(t.size, 20.0, 0.001));
}

/// `CNV-143`: places of a line count from its `x` and `y`.
#[test]
fn cnv143_lines_pens_bindings_and_pictures_of_excalidraw_are_read() {
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let bound = json!([{ "type": "arrow", "id": "x" }]);
    let mut file = file_of(&[
        there(
            "a",
            "rectangle",
            [0.0, 0.0, 100.0, 100.0],
            &json!({ "boundElements": bound }),
        ),
        there(
            "b",
            "rectangle",
            [300.0, 0.0, 100.0, 100.0],
            &json!({ "boundElements": bound }),
        ),
        there(
            "x",
            "arrow",
            [105.0, 50.0, 190.0, 0.0],
            &json!({
                "points": [[0, 0], [190, 0]], "startArrowhead": "dot", "endArrowhead": "arrow", "elbowed": false,
                "startBinding": { "elementId": "a", "focus": 0, "gap": 5, "fixedPoint": [1.0, 0.25] },
                "endBinding": { "elementId": "b", "focus": 0, "gap": 5, "fixedPoint": [0.0, 0.75] }
            }),
        ),
        there(
            "l",
            "line",
            [10.0, 200.0, 60.0, 40.0],
            &json!({
                "points": [[0, 0], [60, 10], [30, 40]], "roundness": { "type": 2 },
                "startBinding": null, "endBinding": null, "startArrowhead": null, "endArrowhead": null
            }),
        ),
        there(
            "p",
            "freedraw",
            [200.0, 200.0, 30.0, 20.0],
            &json!({
                "points": [[0, 0], [10, 20], [30, 5]], "pressures": [0.5, 0.75, 1], "simulatePressure": false
            }),
        ),
        there(
            "i",
            "image",
            [400.0, 200.0, 50.0, 40.0],
            &json!({ "fileId": "file", "status": "saved", "scale": [1, 1] }),
        ),
    ]);
    file["files"] = json!({ "file": {
        "mimeType": "image/png", "id": "file", "dataURL": format!("data:image/png;base64,{png}"), "created": 1
    } });
    let opened = open(&file);
    assert!(opened.losses.is_empty(), "{:?}", opened.losses);
    let canvas = opened.canvas;
    let x = line_of(canvas.get(&id("x")).unwrap());
    let ends = x.ends.map(Option::unwrap);
    assert_eq!((ends[0].to.clone(), ends[1].to.clone()), (id("a"), id("b")));
    assert_near(&ends[0].at, &[1.0, 0.25], 0.001);
    assert_near(&ends[1].at, &[0.0, 0.75], 0.001);
    assert_eq!(x.heads, [Head::Dot, Head::Arrow]);
    let l = canvas.get(&id("l")).unwrap();
    assert_points(
        &l.points(),
        &[[10.0, 200.0], [70.0, 210.0], [40.0, 240.0]],
        0.01,
    );
    assert_eq!(
        (line_of(l).course, line_of(l).heads),
        (Course::Curved, [Head::None, Head::None])
    );
    let p = canvas.get(&id("p")).unwrap();
    assert_points(
        &p.points(),
        &[[200.0, 200.0], [210.0, 220.0], [230.0, 205.0]],
        0.01,
    );
    assert!(
        matches!(&p.form, Form::Pen(pen) if pen.pressures == [0.5, 0.75, 1.0]),
        "{:?}",
        p.form
    );
    let Form::Image(name) = &canvas.get(&id("i")).unwrap().form else {
        panic!("no picture")
    };
    let image = canvas.image(name).expect("its bytes");
    assert_eq!(
        (image.mime.as_str(), &image.bytes[..4]),
        ("image/png", &[0x89, b'P', b'N', b'G'][..])
    );
}

/// `CNV-144`: two elements of an unknown kind, of which an arrow holds on to one.
#[test]
fn cnv144_what_a_canvas_does_not_know_is_left_out_and_counted() {
    let file = file_of(&[
        there("free", "hologram", [0.0, 300.0, 50.0, 50.0], &json!({})),
        there(
            "held",
            "hologram",
            [300.0, 0.0, 120.0, 80.0],
            &json!({ "boundElements": [{ "type": "arrow", "id": "x" }] }),
        ),
        there(
            "x",
            "arrow",
            [0.0, 0.0, 290.0, 40.0],
            &json!({
                "points": [[0, 0], [290, 40]], "startBinding": null, "startArrowhead": null, "endArrowhead": "arrow",
                "endBinding": { "elementId": "held", "focus": 0, "gap": 5, "fixedPoint": [0.25, 0.5] }
            }),
        ),
        there("rest", "ellipse", [0.0, 500.0, 50.0, 50.0], &json!({})),
    ]);
    let opened = open(&file);
    assert!(opened.canvas.get(&id("free")).is_none() && opened.canvas.get(&id("rest")).is_some());
    let held = opened.canvas.get(&id("held")).unwrap();
    assert_eq!(held.form, Form::Rectangle);
    assert_near(&held.area, &[300.0, 0.0, 120.0, 80.0], 0.01);
    assert_eq!(
        line_of(opened.canvas.get(&id("x")).unwrap()).ends[1]
            .as_ref()
            .unwrap()
            .to,
        id("held")
    );
    assert_eq!(
        opened.losses.len(),
        1,
        "one kind of loss: {:?}",
        opened.losses
    );
    assert_eq!(opened.losses[0].count, 2);
}

/// What somebody does to every element of a file in Excalidraw: a box goes to another, then turns.
fn treat(file: &mut Value, from: [f64; 4], to: [f64; 4], angle: f64) {
    let scale = [to[2] / from[2], to[3] / from[3]];
    let around = [to[0] + to[2] / 2.0, to[1] + to[3] / 2.0];
    for e in file["elements"].as_array_mut().unwrap() {
        let get = |e: &Value, key: &str| e[key].as_f64().unwrap();
        let (w, h) = (get(e, "width") * scale[0], get(e, "height") * scale[1]);
        let x = to[0] + (get(e, "x") - from[0]) * scale[0];
        let y = to[1] + (get(e, "y") - from[1]) * scale[1];
        let (dx, dy) = (x + w / 2.0 - around[0], y + h / 2.0 - around[1]);
        let (sin, cos) = angle.sin_cos();
        e["x"] = json!(around[0] + dx * cos - dy * sin - w / 2.0);
        e["y"] = json!(around[1] + dx * sin + dy * cos - h / 2.0);
        (e["width"], e["height"]) = (json!(w), json!(h));
        e["angle"] = json!(get(e, "angle") + angle);
        if let Some(points) = e["points"].as_array_mut() {
            for p in points {
                *p = json!([
                    p[0].as_f64().unwrap() * scale[0],
                    p[1].as_f64().unwrap() * scale[1]
                ]);
            }
        }
    }
}

/// `CNV-145`
#[test]
fn cnv145_what_excalidraw_moved_turned_or_resized_is_still_the_same_object() {
    let mut note = Note::new("Remember");
    note.tags = vec![Tag::named("later")];
    let table = Table::of_texts([["one", "two"]]).unwrap();
    for e in [
        outlined("cloud", Outline::Cloud, [0.0, 0.0, 200.0, 100.0]),
        object("note", [0.0, 0.0, 200.0, 100.0], Object::Note(note)),
        object("table", [0.0, 0.0, 200.0, 100.0], Object::Table(table)),
    ] {
        let written = parsed(&write_excalidraw(&drawing([e.clone()])));
        for (to, angle) in [
            ([330.0, 40.0, 200.0, 100.0], 0.0),
            ([0.0, 0.0, 200.0, 100.0], 0.5),
            ([10.0, 20.0, 400.0, 300.0], 0.0),
        ] {
            let mut file = written.clone();
            treat(&mut file, [0.0, 0.0, 200.0, 100.0], to, angle);
            let canvas = open(&file).canvas;
            assert_eq!(
                canvas.elements().len(),
                1,
                "{:?}",
                canvas.elements().collect::<Vec<_>>()
            );
            let read = canvas.get(&e.id).unwrap();
            assert_near(&read.area, &to.map(|v| v as f32), 0.5);
            assert!(near(read.angle, angle as f32, 0.001));
            assert_eq!(
                std::mem::discriminant(&read.form),
                std::mem::discriminant(&e.form)
            );
            assert_eq!(words(read), words(&e));
            match &e.form {
                Form::Shape(outline) => assert_eq!(read.form, Form::Shape(*outline)),
                Form::Object(object) if matches!(**object, Object::Note(_)) => {
                    assert_eq!(note_of(read), note_of(&e))
                }
                _ => {}
            }
        }
    }
}

/// `CNV-146`: a focus beside 0 aims beside the middle, and the opposite one as far on the other side.
#[test]
fn cnv146_another_focus_aims_beside_the_middle() {
    let aimed = |focus: f32| {
        let file = file_of(&[
            there("a", "rectangle", [0.0, 0.0, 100.0, 100.0], &json!({})),
            there("b", "rectangle", [300.0, 0.0, 100.0, 100.0], &json!({})),
            there(
                "x",
                "arrow",
                [105.0, 50.0, 190.0, 0.0],
                &json!({
                    "points": [[0, 0], [190, 0]], "startArrowhead": null, "endArrowhead": "arrow",
                    "startBinding": { "elementId": "a", "focus": 0, "gap": 5 },
                    "endBinding": { "elementId": "b", "focus": focus, "gap": 5 }
                }),
            ),
        ]);
        let [_, end] = line_of(open(&file).canvas.get(&id("x")).unwrap()).ends;
        end.unwrap().at
    };
    let (one, other) = (aimed(0.5), aimed(-0.5));
    assert!((one[1] - 0.5).abs() > 0.05, "{one:?}");
    assert!(near(one[1] + other[1], 1.0, 0.02), "{one:?} {other:?}");
}

/// `CNV-146`: a focus of 0 aimed at the middle of the element.
#[test]
fn cnv146_bindings_of_older_arrows_aim_at_the_same_point() {
    let file = file_of(&[
        there("a", "rectangle", [0.0, 0.0, 100.0, 100.0], &json!({})),
        there("b", "ellipse", [300.0, 200.0, 100.0, 100.0], &json!({})),
        there(
            "x",
            "arrow",
            [105.0, 80.0, 190.0, 140.0],
            &json!({
                "points": [[0, 0], [190, 140]], "startArrowhead": null, "endArrowhead": "arrow",
                "startBinding": { "elementId": "a", "focus": 0, "gap": 5 },
                "endBinding": { "elementId": "b", "focus": 0, "gap": 7 }
            }),
        ),
    ]);
    let ends = line_of(open(&file).canvas.get(&id("x")).unwrap())
        .ends
        .map(Option::unwrap);
    assert_eq!((&ends[0].to, &ends[1].to), (&id("a"), &id("b")));
    assert_near(&ends[0].at, &[0.5, 0.5], 0.01);
    assert_near(&ends[1].at, &[0.5, 0.5], 0.01);
    assert!(near(ends[0].gap, 5.0, 0.01) && near(ends[1].gap, 7.0, 0.01));
}

/// `CNV-147`
#[test]
fn cnv147_errors_repeat_nothing_of_the_file() {
    for text in [
        "TOPSECRET".to_owned(),
        "{\"type\":\"TOPSECRET\",\"elements\":[]}".to_owned(),
        "{\"type\":\"excalidraw\",\"elements\":\"TOPSECRET\"}".to_owned(),
        "[\"TOPSECRET\"]".to_owned(),
        "{\"type\":\"excalidraw\",\"elements\":[TOPSECRET".to_owned(),
        String::new(),
    ] {
        let error = read_excalidraw(&text).expect_err(&text);
        assert!(
            !format!("{error} {error:?}").contains("TOPSECRET"),
            "{error:?}"
        );
        let error = read_library(&text).expect_err(&text);
        assert!(
            !format!("{error} {error:?}").contains("TOPSECRET"),
            "{error:?}"
        );
    }
}

/// `CNV-147`: cut at many places, and with each value of it replaced by others.
#[test]
fn cnv147_no_text_makes_the_canvas_panic() {
    let canvas = drawing([
        labelled("a", [0.0, 0.0, 100.0, 50.0], "Words"),
        arrow("x", &[[0.0, 0.0], [200.0, 90.0]], Some("a"), None),
        outlined("o", Outline::Cube, [300.0, 0.0, 90.0, 90.0]),
    ]);
    let text = write_excalidraw(&canvas);
    for end in (0..text.len()).filter(|end| text.is_char_boundary(*end)) {
        let _ = read_excalidraw(&text[..end]);
    }
    let file = parsed(&text);
    let odd = [
        json!(null),
        json!(-1),
        json!(1e300),
        json!("odd"),
        json!([]),
        json!({}),
        json!([[]]),
        json!(true),
    ];
    for at in 0..elements(&file).len() {
        let keys: Vec<String> = elements(&file)[at]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for key in keys {
            for value in &odd {
                let mut file = file.clone();
                file["elements"][at][&key] = value.clone();
                if let Ok(opened) = read_excalidraw(&file.to_string()) {
                    assert!(
                        opened
                            .canvas
                            .elements()
                            .all(|e| e.area.iter().all(|v| v.is_finite()))
                    );
                }
            }
        }
    }
    let _ = read_excalidraw(&"[".repeat(200_000));
}

/// `CNV-147`, `CNV-004`
#[test]
fn cnv147_a_file_over_the_limits_is_refused() {
    let many = |count: u32| {
        let all: Vec<_> = (0..count)
            .map(|i| {
                there(
                    &format!("e{i}"),
                    "rectangle",
                    [0.0, 0.0, 9.0, 9.0],
                    &json!({}),
                )
            })
            .collect();
        file_of(&all).to_string()
    };
    assert_eq!(
        read_excalidraw(&many(20_000))
            .unwrap()
            .canvas
            .elements()
            .len(),
        20_000
    );
    assert!(read_excalidraw(&many(20_001)).is_err());
}

/// `CNV-147`: bytes that are no picture, whatever they are called, and kinds that are none.
#[test]
fn cnv147_only_bytes_of_known_pictures_are_taken() {
    // "<script>" and the sign of a PNG in base64.
    for (mime, data) in [
        ("image/png", "PHNjcmlwdD4="),
        ("text/html", "PHNjcmlwdD4="),
        ("image/png", "%%%"),
    ] {
        let mut file = file_of(&[there(
            "i",
            "image",
            [0.0, 0.0, 50.0, 40.0],
            &json!({ "fileId": "file", "scale": [1, 1] }),
        )]);
        file["files"] = json!({ "file": { "mimeType": mime, "id": "file", "dataURL": format!("data:{mime};base64,{data}") } });
        let opened = open(&file);
        assert_eq!(opened.canvas.images().count(), 0, "{mime} {data}");
        assert!(!opened.losses.is_empty());
    }
    let mut file = file_of(&[there(
        "i",
        "image",
        [0.0, 0.0, 50.0, 40.0],
        &json!({ "fileId": "file", "scale": [1, 1] }),
    )]);
    file["files"] = json!({ "file": { "mimeType": "image/png", "id": "file", "dataURL": "https://example.org/a.png" } });
    assert_eq!(
        open(&file).canvas.images().count(),
        0,
        "an address is no picture"
    );
}

fn piece(name: &str, count: usize) -> LibraryItem {
    let canvas = drawing((0..count).map(|i| {
        let mut e = shape(&format!("{name}{i}"), [0.0, 0.0, 10.0, 10.0]);
        e.seed = 5;
        e
    }));
    LibraryItem::new(name, &canvas).unwrap()
}

/// `CNV-148`
#[test]
fn cnv148_a_library_is_the_same_after_its_way_through_a_file() {
    let mut library = Library::default();
    for item in [
        piece("One \"quoted\"", 1),
        piece("", 2),
        piece("Drei äöü", 3),
    ] {
        library.add(item).unwrap();
    }
    let way = drawing([
        labelled("a", [0.0, 0.0, 120.0, 60.0], "From"),
        outlined("b", Outline::Cloud, [300.0, 0.0, 120.0, 60.0]),
        arrow("x", &[[130.0, 30.0], [290.0, 30.0]], Some("a"), Some("b")),
    ]);
    library.add(LibraryItem::new("Way", &way).unwrap()).unwrap();
    let text = write_library(&library);
    assert_eq!(parsed(&text)["type"], "excalidrawlib");
    assert!(read_library(&text).unwrap() == library);
}

/// `CNV-149`
#[test]
fn cnv149_library_files_of_both_versions_are_read() {
    let e = there("a", "ellipse", [5.0, 6.0, 70.0, 80.0], &json!({}));
    let first = json!({ "type": "excalidrawlib", "version": 1, "source": "x", "library": [[e], [e, there("b", "diamond", [0.0, 0.0, 9.0, 9.0], &json!({}))]] });
    let second = json!({ "type": "excalidrawlib", "version": 2, "source": "x", "libraryItems": [
        { "id": "i", "status": "published", "created": 1, "name": "Ball", "elements": [e] }
    ] });
    let first = read_library(&first.to_string()).unwrap();
    assert_eq!(
        first
            .items
            .iter()
            .map(|i| (i.name.as_str(), i.elements.len()))
            .collect::<Vec<_>>(),
        [("", 1), ("", 2)]
    );
    let second = read_library(&second.to_string()).unwrap();
    assert_eq!(
        (second.items.len(), second.items[0].name.as_str()),
        (1, "Ball")
    );
    assert_eq!(second.items[0].elements[0].form, Form::Ellipse);
}

/// `CNV-150`
#[test]
fn cnv150_a_library_holds_1_000_drawings() {
    let mut library = Library::default();
    for i in 0..1_000 {
        library.add(piece(&format!("p{i}-"), 1)).unwrap();
    }
    let before = library.clone();
    assert!(library.add(piece("more", 1)).is_err() && library == before);
    let mut two = Library::default();
    two.add(piece("p5-", 1)).unwrap();
    assert_eq!(library.merge(two.clone()).unwrap(), 0, "it is there");
    two.add(piece("new", 1)).unwrap();
    assert!(
        library.merge(two).is_err() && library == before,
        "none if they do not fit"
    );
}

/// `CNV-150`
#[test]
fn cnv150_a_library_holds_20_000_elements_and_takes_only_what_is_new() {
    let mut library = Library::default();
    library.add(piece("many", 19_999)).unwrap();
    assert!(library.add(piece("two", 2)).is_err());
    let mut other = Library::default();
    other.add(piece("many", 19_999)).unwrap();
    other
        .add(piece("one", 1))
        .unwrap_or_else(|e| panic!("20,000 fit: {e:?}"));
    assert_eq!(library.merge(other).unwrap(), 1);
    assert_eq!(
        library
            .items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        ["many", "one"]
    );
    let mut last = Library::default();
    last.add(piece("last", 1)).unwrap();
    assert!(library.merge(last).is_err());
    assert_eq!(library.items.len(), 2);
}

/// `CNV-151`
#[test]
fn cnv151_the_library_comes_with_18_drawings() {
    let library = Library::starter();
    assert_eq!(library.items.len(), 18);
    let mut names: Vec<_> = library.items.iter().map(|i| i.name.clone()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 18);
    assert!(
        library
            .items
            .iter()
            .all(|i| !i.elements.is_empty() && i.canvas().is_ok())
    );
    let named = Library::starter_named(|s| format!("My {}", s.name()));
    let mut expected: Vec<_> = Starter::ALL
        .iter()
        .map(|s| format!("My {}", s.name()))
        .collect();
    let mut names: Vec<_> = named.items.iter().map(|i| i.name.clone()).collect();
    expected.sort();
    names.sort();
    assert_eq!(names, expected);
}

/// `CNV-152`
#[test]
fn cnv152_a_file_holds_the_slides() {
    let mut canvas = drawing(["one", "two", "three"].map(|n| frame(n, [0.0, 0.0, 90.0, 90.0])));
    canvas
        .deck
        .set_order(ids(&["three", "one", "two"]))
        .unwrap();
    canvas.deck.set_notes(id("one"), "HELLO-NOTES").unwrap();
    canvas.deck.leave_out(id("two"), true);
    let text = write_excalidraw(&canvas);
    let opened = read_excalidraw(&text).unwrap();
    assert!(opened.canvas.deck == canvas.deck && opened.losses.is_empty());
    // 20,000 bytes are the most for the notes of one slide (`CNV-323`).
    let fitting = read_excalidraw(&text.replace("HELLO-NOTES", &"n".repeat(20_000))).unwrap();
    assert_eq!(fitting.canvas.deck.notes(&id("one")).len(), 20_000);
    let long = read_excalidraw(&text.replace("HELLO-NOTES", &"n".repeat(20_001))).unwrap();
    assert!(!long.losses.is_empty());
    assert_eq!(long.canvas.elements().len(), 3);
    assert_eq!(long.canvas.deck.order(), canvas.deck.order());
}

/// `CNV-140`, `CNV-141`, `CNV-144`, CJ6
#[test]
fn cnv141_cj6_a_part_goes_to_excalidraw_and_a_drawing_comes_from_there() {
    let mut desk = Desk::open(&drawing([
        labelled("a", [0.0, 0.0, 100.0, 60.0], "Mine"),
        shape("b", [200.0, 0.0, 100.0, 60.0]),
    ]));
    desk.focus();
    desk.choose(&["a"]);
    desk.command('c');
    let copied = desk
        .rt
        .take_copy_request()
        .expect("a text for the clipboard");
    let file = parsed(&copied);
    assert_eq!(file["type"], "excalidraw/clipboard");
    assert!(elements(&file).iter().any(|e| e["type"] == "rectangle"));
    assert!(
        elements(&file)
            .iter()
            .any(|e| e["type"] == "text" && e["text"] == "Mine")
    );
    assert_eq!(
        elements(&file)
            .iter()
            .filter(|e| e["type"] == "rectangle")
            .count(),
        1,
        "only what was chosen"
    );
    let from = json!({ "type": "excalidraw/clipboard", "elements": [
        there("theirs", "ellipse", [0.0, 0.0, 70.0, 80.0], &json!({})),
        there("odd", "hologram", [0.0, 0.0, 70.0, 80.0], &json!({})),
    ] });
    desk.rt.paste(from.to_string());
    crate::support::settle(&mut desk.rt);
    let canvas = desk.canvas();
    assert_eq!(canvas.elements().len(), 3);
    assert_eq!(
        canvas
            .elements()
            .filter(|e| e.form == Form::Ellipse)
            .count(),
        1
    );
    let named = desk
        .rt
        .state
        .events
        .iter()
        .any(|e| matches!(e, CanvasEvent::Simplified(l) if l.len() == 1 && l[0].count == 1));
    assert!(named, "the loss is named: {:?}", desk.rt.state.events);
    assert!(desk.board().undo());
    assert_eq!(desk.canvas().elements().len(), 2, "one step");
}
