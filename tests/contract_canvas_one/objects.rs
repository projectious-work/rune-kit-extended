//! Objects with an inside of their own, and the panels beside the drawing (`CNV-051`, `CNV-054` to
//! `CNV-059`), journeys CJ4 and CJ5.

use rune_kit_extended::model::canvas::{CanvasColor, Form, Hue, LookChange, Object, Slot, restyle};
use rune_kit_extended::rune::{ElementInfo, Key, Mods};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasPanel};
use rune_kit_extended::view::messages::{
    CanvasCreateMessages, CanvasLibraryMessages, CanvasLookMessages, CanvasSlidesMessages,
};

use crate::board::{
    Desk, arrow, assert_near, card, drawing, frame, full, host_slot, id, ids, is_control, labelled,
    note, note_of,
};
use crate::gestures::paint;
use crate::support::{nodes, settle, type_text};

const AREA: [f32; 4] = [100.0, 100.0, 300.0, 200.0];
const INSIDE: [f32; 2] = [250.0, 200.0];

/// `CNV-051`
#[test]
fn cnv051_an_object_takes_input_only_while_the_user_is_in_it() {
    for by_key in [false, true] {
        for leave_by_key in [false, true] {
            let mut desk = Desk::open(&drawing([host_slot("s", AREA, "press")]));
            desk.focus();
            desk.press(INSIDE);
            assert_eq!(desk.rt.state.pressed, 0, "one press chooses the element");
            assert_eq!(desk.chosen(), ids(&["s"]));
            if by_key {
                desk.key(Key::Enter);
            } else {
                desk.double(INSIDE);
            }
            let before = desk.rt.state.pressed;
            desk.press(INSIDE);
            assert_eq!(desk.rt.state.pressed, before + 1, "now the view gets it");
            if leave_by_key {
                desk.key(Key::Escape);
            } else {
                desk.press_ground();
            }
            desk.press(INSIDE);
            assert_eq!(desk.rt.state.pressed, before + 1, "and now no more");
        }
    }
}

/// `CNV-051`
#[test]
fn cnv051_a_text_that_is_being_written_is_kept() {
    for leave_by_key in [false, true] {
        let mut desk = Desk::open(&drawing([note("n", AREA, "")]));
        desk.focus();
        desk.double(INSIDE);
        type_text(&mut desk.rt, "Half a sen");
        if leave_by_key {
            desk.key(Key::Escape);
        } else {
            desk.press_ground();
        }
        assert_eq!(note_of(&desk.get("n")).text, "Half a sen");
    }
}

/// `CNV-051`, `CNV-054`, CJ4
#[test]
fn cnv054_cj4_a_drag_is_for_the_view_of_the_host_while_the_user_is_in_it() {
    let mut desk = Desk::open(&drawing([host_slot("s", AREA, "drag")]));
    desk.focus();
    desk.drag(INSIDE, [INSIDE[0] + 80.0, INSIDE[1] + 40.0]);
    assert_eq!(desk.rt.state.dragged, 0);
    let moved = desk.get("s").area;
    assert_near(&moved, &[180.0, 140.0, 300.0, 200.0], 1.0);
    let inside = [moved[0] + 150.0, moved[1] + 100.0];
    desk.double(inside);
    desk.drag(inside, [inside[0] + 60.0, inside[1] + 30.0]);
    assert!(desk.rt.state.dragged > 0, "the view gets the drag");
    assert_near(&desk.get("s").area, &moved, 0.01);
    desk.key(Key::Escape);
    let before = desk.rt.state.dragged;
    desk.drag(inside, [inside[0] + 60.0, inside[1] + 30.0]);
    assert_eq!(desk.rt.state.dragged, before);
    assert_near(
        &desk.get("s").area[..2],
        &[moved[0] + 60.0, moved[1] + 30.0],
        1.0,
    );
}

/// `CNV-054`: the view of the host stands where the element is.
#[test]
fn cnv054_the_view_of_the_host_stands_in_its_element() {
    let desk = Desk::open(&drawing([host_slot("s", AREA, "press")]));
    let [x, y, w, h] = crate::support::rect(&desk.rt, "host-view");
    let ((left, top), (right, bottom)) = (
        desk.to_window([100.0, 100.0]),
        desk.to_window([400.0, 300.0]),
    );
    assert!(x >= left - 1.0 && y >= top - 1.0 && x + w <= right + 1.0 && y + h <= bottom + 1.0);
    assert!(
        w > (right - left) * 0.5 && h > (bottom - top) * 0.5,
        "{w} by {h}"
    );
}

/// `CNV-055`
#[test]
fn cnv055_undo_leaves_the_user_in_the_object_while_it_is_there() {
    let mut desk = Desk::open(&drawing([full("a", [600.0, 100.0, 50.0, 50.0])]));
    let slot = Object::Slot(Slot {
        kind: "press".to_owned(),
        name: "Sales".to_owned(),
        data: String::new(),
    });
    let new = desk.board().put_object(slot, Some(INSIDE)).unwrap();
    settle(&mut desk.rt);
    desk.board()
        .edit(|canvas| canvas.change(&ids(&["a"]), |e| e.area[1] = 300.0));
    settle(&mut desk.rt);
    desk.press_ground();
    let [x, y, w, h] = desk.get(new.as_str()).area;
    let inside = [x + w / 2.0, y + h / 2.0];
    desk.double(inside);
    let before = desk.rt.state.pressed;
    assert!(desk.board().undo());
    settle(&mut desk.rt);
    assert_near(&desk.get("a").area[1..2], &[100.0], 0.01);
    desk.press(inside);
    assert_eq!(desk.rt.state.pressed, before + 1, "still in it");
    assert!(desk.board().undo());
    settle(&mut desk.rt);
    assert!(desk.canvas().get(&new).is_none());
    desk.key(Key::Right);
    assert_eq!(desk.canvas().elements().len(), 1, "and goes on without it");
}

fn with_toolbar(size: (f32, f32)) -> Desk {
    Desk::open_with(&two_slides(), |app| {
        app.toolbar = true;
        app.size = size;
    })
}

/// Two frames with a shape in each.
fn two_slides() -> rune_kit_extended::model::canvas::Canvas {
    let mut one = labelled("a", [50.0, 50.0, 150.0, 80.0], "Hello");
    one.frame = Some(id("first"));
    let mut two = labelled("b", [550.0, 50.0, 150.0, 80.0], "Goodbye");
    two.frame = Some(id("second"));
    drawing([
        one,
        two,
        frame("first", [0.0, 0.0, 400.0, 250.0]),
        frame("second", [500.0, 0.0, 400.0, 250.0]),
    ])
}

const PANELS: [CanvasPanel; 4] = [
    CanvasPanel::Create,
    CanvasPanel::Look,
    CanvasPanel::Contents,
    CanvasPanel::Slides,
];

fn panel_names() -> [String; 4] {
    let slides = CanvasSlidesMessages::default();
    [
        CanvasCreateMessages::default().title,
        CanvasLookMessages::default().look,
        slides.contents,
        slides.slides,
    ]
}

/// `CNV-056`
#[test]
fn cnv056_the_toolbar_opens_the_panels() {
    for (panel, name) in PANELS.into_iter().zip(panel_names()) {
        let mut desk = with_toolbar((1_400.0, 900.0));
        desk.choose(&["a"]);
        desk.board().set_panel(panel, false);
        settle(&mut desk.rt);
        desk.press_control(&name);
        assert!(desk.board().panel_is_open(panel), "{name}");
    }
}

/// `CNV-056`: which keys they are is not said, so every letter is tried, alone and with the modifiers.
#[test]
fn cnv056_keys_open_the_panels() {
    let mut desk = with_toolbar((1_400.0, 900.0));
    let mut left = PANELS.to_vec();
    let ctrl = crate::board::CTRL;
    let all = [
        Mods::NONE,
        Mods {
            shift: true,
            ..Mods::NONE
        },
        ctrl,
        Mods {
            shift: true,
            ..ctrl
        },
        Mods {
            alt: true,
            ..Mods::NONE
        },
        Mods { alt: true, ..ctrl },
    ];
    for mods in all {
        for letter in ('a'..='z').chain('0'..='9') {
            if left.is_empty() {
                return;
            }
            desk.board().open(two_slides());
            PANELS
                .iter()
                .for_each(|p| desk.board().set_panel(*p, false));
            settle(&mut desk.rt);
            desk.take(rune_kit_extended::view::canvas::CanvasTool::Select);
            desk.press([450.0, 125.0]);
            desk.choose(&["a"]);
            let key = match (mods.ctrl, mods.shift) {
                (true, _) => Key::Command(letter),
                (false, true) => Key::Text(letter.to_ascii_uppercase().to_string()),
                (false, false) => Key::Text(letter.to_string()),
            };
            desk.key_with(key, mods);
            left.retain(|p| !desk.rt.state.board.panel_is_open(*p));
        }
    }
    assert!(left.is_empty(), "no key opens {left:?}");
}

/// `CNV-056`
#[test]
fn cnv056_what_is_taken_from_the_panel_is_chosen_and_the_keys_go_to_the_drawing() {
    let mut desk = with_toolbar((1_400.0, 900.0));
    let before = desk.canvas();
    desk.board().set_panel(CanvasPanel::Create, true);
    settle(&mut desk.rt);
    desk.press_control(&CanvasCreateMessages::default().hexagon);
    assert_eq!(desk.canvas().elements().len(), 5);
    let new = desk.chosen();
    assert!(new.len() == 1 && before.get(&new[0]).is_none());
    let [x, y, ..] = desk.get(new[0].as_str()).area;
    desk.key(Key::Right);
    let [right, same, ..] = desk.get(new[0].as_str()).area;
    assert!(
        right > x && (same - y).abs() < 0.01,
        "the arrow key moves it"
    );
    desk.key(Key::Delete);
    assert_eq!(desk.canvas().elements().len(), 4);
}

/// `CNV-057`: in reading order from the top, whatever the order of drawing is.
#[test]
fn cnv057_page_down_goes_in_reading_order_and_alt_along_an_arrow() {
    let mut desk = Desk::open(&drawing([
        full("d", [300.0, 300.0, 80.0, 50.0]),
        full("b", [300.0, 100.0, 80.0, 50.0]),
        full("c", [100.0, 300.0, 80.0, 50.0]),
        full("a", [100.0, 100.0, 80.0, 50.0]),
    ]));
    desk.focus();
    let mut seen = Vec::new();
    for _ in 0..4 {
        desk.key(Key::PageDown);
        seen.extend(desk.chosen());
    }
    assert_eq!(seen, ids(&["a", "b", "c", "d"]));
    desk.key(Key::PageUp);
    assert_eq!(desk.chosen(), ids(&["c"]));
    let mut desk = Desk::open(&drawing([
        full("a", [100.0, 100.0, 80.0, 50.0]),
        full("b", [500.0, 100.0, 80.0, 50.0]),
        full("near", [200.0, 200.0, 80.0, 50.0]),
        arrow("x", &[[184.0, 125.0], [496.0, 125.0]], Some("a"), Some("b")),
    ]));
    desk.focus();
    desk.choose(&["a"]);
    desk.key_with(
        Key::Right,
        Mods {
            alt: true,
            ..Mods::NONE
        },
    );
    assert_eq!(desk.chosen(), ids(&["b"]));
    desk.key_with(
        Key::Left,
        Mods {
            alt: true,
            ..Mods::NONE
        },
    );
    assert_eq!(desk.chosen(), ids(&["a"]));
}

/// `CNV-057`
#[test]
fn cnv057_a_small_map_shows_the_drawing_and_the_view() {
    let mut desk = with_toolbar((1_400.0, 900.0));
    let name = CanvasSlidesMessages::default().overview;
    let there = |desk: &mut Desk| {
        let node = nodes(&mut desk.rt)
            .iter()
            .any(|n| n["name"].as_str().is_some_and(|n| n.contains(&name)));
        // The button that shows the map may have the same name, so the map itself must be larger.
        node && desk.rt.elements().iter().any(|e| {
            e.accessible_name
                .as_deref()
                .is_some_and(|n| n.contains(&name))
                && e.rect[2] > 60.0
                && e.rect[3] > 40.0
        })
    };
    if there(&mut desk) {
        assert!(desk.board().run(CanvasCommand::Map));
        settle(&mut desk.rt);
        assert!(!there(&mut desk), "it can be put away");
    }
    assert!(desk.board().run(CanvasCommand::Map));
    settle(&mut desk.rt);
    assert!(there(&mut desk));
}

/// `CNV-057`: the drawing stays the same, so only the sign for the part that shows can change on the map.
#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cnv057_the_map_tells_which_part_shows() {
    let canvas = drawing([
        full("a", [0.0, 0.0, 800.0, 600.0]),
        full("b", [8_000.0, 6_000.0, 800.0, 600.0]),
    ]);
    let mut desk = Desk::open_with(&canvas, |app| {
        (app.toolbar, app.size) = (true, (1_400.0, 900.0))
    });
    let name = CanvasSlidesMessages::default().overview;
    let map = |desk: &Desk| {
        let all = desk.with_words(&name);
        all.into_iter()
            .map(|e| e.rect)
            .find(|r| r[2] > 60.0 && r[3] > 40.0)
    };
    if map(&desk).is_none() {
        desk.board().run(CanvasCommand::Map);
        settle(&mut desk.rt);
    }
    let mut seen = |area: [f32; 4]| {
        desk.board().show(area);
        settle(&mut desk.rt);
        let [x, y, w, h] = map(&desk).expect("the map").map(|v| (v * 2.0) as usize);
        let (bytes, width) = paint(&mut desk);
        let row = |line: usize| bytes[(line * width + x) * 4..(line * width + x + w) * 4].to_vec();
        (y..y + h).map(row).collect::<Vec<_>>()
    };
    let first = seen([0.0, 0.0, 800.0, 600.0]);
    let last = seen([8_000.0, 6_000.0, 800.0, 600.0]);
    assert!(first != last, "another part shows");
    assert!(first == seen([0.0, 0.0, 800.0, 600.0]), "the first again");
}

fn count(desk: &Desk, words: &str) -> usize {
    desk.rt
        .elements()
        .iter()
        .filter(|e| e.text.as_deref() == Some(words) && e.rect[2] > 0.0)
        .count()
}

/// `CNV-058`: Enter goes on, Escape ends.
#[test]
fn cnv058_a_presentation_shows_its_slide_and_leaves_the_drawing_there() {
    let mut desk = with_toolbar((1_400.0, 900.0));
    desk.choose(&["a"]);
    desk.board().set_panel(CanvasPanel::Slides, true);
    settle(&mut desk.rt);
    desk.press_control(&CanvasSlidesMessages::default().present);
    assert_eq!(
        (count(&desk, "Hello"), count(&desk, "Goodbye")),
        (1, 0),
        "only the first slide shows"
    );
    desk.key(Key::PageDown);
    assert_eq!(
        (count(&desk, "Hello"), count(&desk, "Goodbye")),
        (0, 1),
        "and now the second"
    );
    desk.key(Key::Escape);
    assert_eq!(count(&desk, "Goodbye"), 1, "the drawing again");
    desk.measure_again();
    assert!(
        desk.shows([500.0, 0.0, 400.0, 250.0]),
        "at the frame where it ended"
    );
}

/// `CNV-056`, `CNV-058`, `CNV-285`, `CNV-293`, CJ5
#[test]
fn cnv058_cj5_from_a_template_to_a_presentation() {
    let mut desk = Desk::open_with(
        &drawing([card("old", [0.0, 0.0, 200.0, 100.0], "Before")]),
        |app| {
            app.toolbar = true;
            app.size = (1_400.0, 900.0);
        },
    );
    desk.board().set_panel(CanvasPanel::Create, true);
    settle(&mut desk.rt);
    let m = CanvasCreateMessages::default();
    if !desk.with_words(&m.flowchart).iter().any(is_control) {
        desk.press_control(&m.templates);
    }
    desk.press_control(&m.flowchart);
    let canvas = desk.canvas();
    let frame = canvas
        .elements()
        .find(|e| matches!(e.form, Form::Frame(_)))
        .expect("a frame")
        .clone();
    let held: Vec<_> = canvas
        .elements()
        .filter(|e| e.frame == Some(frame.id.clone()))
        .map(|e| e.id.clone())
        .collect();
    assert!(!held.is_empty());
    let red = LookChange::Fill(Some(CanvasColor::Named(Hue::Red)));
    let shape = canvas
        .elements()
        .find(|e| held.contains(&e.id) && e.takes_label())
        .expect("a shape")
        .id
        .clone();
    desk.board().edit(|canvas| {
        restyle(canvas, std::slice::from_ref(&shape), red);
    });
    assert_eq!(
        desk.get(shape.as_str()).look.fill,
        Some(CanvasColor::Named(Hue::Red))
    );
    desk.board().set_panel(CanvasPanel::Create, false);
    desk.board().set_panel(CanvasPanel::Slides, true);
    settle(&mut desk.rt);
    desk.press_control(&CanvasSlidesMessages::default().present);
    assert_eq!(count(&desk, "Before"), 0, "only the frame is presented");
    desk.key(Key::Escape);
    desk.measure_again();
    assert!(desk.shows(frame.area));
}

fn tiles(desk: &Desk) -> Vec<ElementInfo> {
    let m = CanvasCreateMessages::default();
    let names = [&m.hexagon, &m.cloud, &m.cylinder, &m.cube];
    desk.rt
        .elements()
        .into_iter()
        .filter(|e| is_control(e) && names.iter().any(|n| e.accessible_name.as_ref() == Some(n)))
        .collect()
}

/// `CNV-059`
#[test]
fn cnv059_in_a_narrow_view_a_panel_stands_below_the_drawing() {
    let top_of = |width: f32| {
        let mut desk = with_toolbar((width, 900.0));
        desk.board().set_panel(CanvasPanel::Create, true);
        settle(&mut desk.rt);
        let found = tiles(&desk);
        assert!(!found.is_empty(), "tiles at {width}");
        // A place at the upper edge of a panel: its title, its search or its first tile.
        let m = CanvasCreateMessages::default();
        let search = desk
            .with_words(&m.search)
            .iter()
            .map(|e| e.rect[1])
            .fold(f32::MAX, f32::min);
        found.iter().map(|e| e.rect[1]).fold(search, f32::min)
    };
    let (narrow, limit, wide) = (top_of(639.0), top_of(640.0), top_of(1_400.0));
    assert!(
        narrow > wide + 100.0,
        "below the drawing it begins lower: {narrow}, {wide}"
    );
    assert!(
        (limit - wide).abs() < narrow - limit,
        "at 640 points it still stands beside it: {limit}"
    );
}

/// `CNV-059`: how wide a panel is is not said; 600 points hold no two and a drawing, 1,600 do.
#[test]
fn cnv059_one_panel_closes_where_two_have_no_room() {
    for (width, both) in [(600.0, false), (1_600.0, true)] {
        let mut desk = with_toolbar((width, 900.0));
        desk.board().set_panel(CanvasPanel::Create, true);
        settle(&mut desk.rt);
        desk.board().set_panel(CanvasPanel::Library, true);
        settle(&mut desk.rt);
        let library = !desk
            .with_words(&CanvasLibraryMessages::default().search)
            .is_empty()
            || !desk
                .with_words(&CanvasLibraryMessages::default().title)
                .is_empty();
        assert!(library, "the later one shows at {width}");
        assert_eq!(!tiles(&desk).is_empty(), both, "the one before at {width}");
    }
}
