//! Colors, touch, keys, assistive technology and export (`CNV-052`, `CNV-060` to `CNV-063`), journey CJ2.

use rune_kit_extended::model::canvas::{Canvas, CanvasColor, Element, Form, Hatch, Hue, Side};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasState, CanvasTool, CanvasView};
use rune_kit_extended::view::export::{
    ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter,
};
use rune_kit_extended::view::messages::CanvasMessages;
use rune_kit_extended::view::tokens::CanvasTokens;

use crate::board::{
    CTRL, Desk, arrow, assert_near, card, drawing, fits, full, ids, is_control, labelled, line_of,
    middle, note, plain_look, shape, text, words,
};
use crate::support::{settle, type_text};

/// The contrast of WCAG: (lighter + 0.05) / (darker + 0.05).
fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// What shows of a color that lets the ground through.
fn on(top: Color, ground: Color) -> Color {
    let mix = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
    Color {
        r: mix(top.r, ground.r),
        g: mix(top.g, ground.g),
        b: mix(top.b, ground.b),
        a: 1.0,
    }
}

/// `CNV-052`
#[test]
fn cnv052_letters_in_each_color_are_readable() {
    for dark in [false, true] {
        let tokens = Kit::neutral(dark).ext::<CanvasTokens>().into_owned();
        for (at, hue) in Hue::ALL.into_iter().enumerate() {
            let ink = on(tokens.ink[at], tokens.ground);
            let area = on(tokens.area[at], tokens.ground);
            assert!(
                contrast(ink, tokens.ground) >= 4.5,
                "{hue:?} on the ground, dark: {dark}"
            );
            assert!(
                contrast(ink, area) >= 4.5,
                "{hue:?} on its area, dark: {dark}"
            );
        }
    }
}

/// `CNV-060`
#[test]
fn cnv060_controls_are_large_enough_for_touch_and_fit_into_360_points() {
    for dark in [false, true] {
        let desk = Desk::open_with(&drawing([full("a", [0.0, 0.0, 200.0, 100.0])]), |app| {
            (app.toolbar, app.touch, app.german, app.dark, app.size) =
                (true, true, true, dark, (360.0, 740.0));
        });
        let german = CanvasMessages::german();
        for name in [&german.rectangle, &german.tool_select, &german.undo] {
            assert!(
                !desk.with_words(name).is_empty(),
                "{name} is in the toolbar"
            );
        }
        let controls: Vec<_> = desk.rt.elements().into_iter().filter(is_control).collect();
        assert!(controls.len() > 5);
        for e in controls {
            assert!(
                e.target[2] >= 43.99 && e.target[3] >= 43.99,
                "{:?} has {:?}",
                e.accessible_name,
                e.target
            );
            assert!(
                e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= 360.5,
                "{:?} at {:?}",
                e.accessible_name,
                e.rect
            );
        }
    }
}

/// The letter that takes a tool; which one it is is not said.
fn letter_of(tool: CanvasTool) -> Option<String> {
    let mut desk = Desk::open(&drawing([shape("a", [0.0, 0.0, 200.0, 100.0])]));
    desk.focus();
    let other = if tool == CanvasTool::Select {
        CanvasTool::Hand
    } else {
        CanvasTool::Select
    };
    ('a'..='z').map(String::from).find(|letter| {
        desk.board().set_tool(other);
        settle(&mut desk.rt);
        desk.letter(letter);
        desk.board().tool() == tool
    })
}

/// `CNV-061`
#[test]
fn cnv061_a_letter_takes_each_tool() {
    let mut taken = Vec::new();
    for tool in CanvasTool::ALL {
        // Conversations and the laser pointer belong to other requirements, but they are tools as well.
        let letter = letter_of(tool).unwrap_or_else(|| panic!("no letter takes {tool:?}"));
        assert!(!taken.contains(&letter), "{letter} takes one tool");
        taken.push(letter);
    }
}

/// `CNV-061`: the window is 1,000 by 700 points large, so its middle is at (500, 350).
#[test]
fn cnv061_enter_sets_down_a_shape_in_the_middle_and_the_arrows_move_it() {
    let mut desk = Desk::open(&drawing([shape("far", [0.0, 0.0, 30.0, 30.0])]));
    desk.focus();
    desk.take(CanvasTool::Ellipse);
    desk.key(Key::Enter);
    let new = desk.last();
    assert_eq!(new.form, Form::Ellipse);
    let [x, y, w, h] = new.area;
    let (left, top) = desk.to_window([x + w / 2.0, y + h / 2.0]);
    assert_near(&[left, top], &[500.0, 350.0], 2.0);
    for (key, axis, forward) in [
        (Key::Right, 0, true),
        (Key::Left, 0, false),
        (Key::Down, 1, true),
        (Key::Up, 1, false),
    ] {
        let before = desk.last().area;
        desk.key(key.clone());
        let after = desk.last().area;
        assert!(
            if forward {
                after[axis] > before[axis]
            } else {
                after[axis] < before[axis]
            },
            "{key:?}"
        );
        assert_near(
            &[after[1 - axis], after[2], after[3]],
            &[before[1 - axis], before[2], before[3]],
            0.01,
        );
    }
}

/// `CNV-061`
#[test]
fn cnv061_keys_go_through_the_elements_and_ctrl_adds_a_connected_one() {
    let mut desk = Desk::open(&drawing([
        full("a", [0.0, 0.0, 100.0, 60.0]),
        full("b", [300.0, 0.0, 100.0, 60.0]),
    ]));
    desk.focus();
    desk.key(Key::PageDown);
    assert_eq!(desk.chosen(), ids(&["a"]));
    desk.key(Key::PageDown);
    assert_eq!(desk.chosen(), ids(&["b"]));
    desk.key(Key::PageUp);
    assert_eq!(desk.chosen(), ids(&["a"]));
    desk.key_with(Key::Down, CTRL);
    let canvas = desk.canvas();
    assert_eq!(canvas.elements().len(), 4, "a shape and an arrow");
    let new = canvas
        .elements()
        .find(|e| e.form == Form::Rectangle && !["a", "b"].contains(&e.id.as_str()))
        .unwrap();
    assert!(new.area[1] >= 60.0, "below it: {:?}", new.area);
    let arrow = canvas
        .elements()
        .find(|e| matches!(e.form, Form::Line(_)))
        .unwrap();
    assert_eq!(
        line_of(arrow).ends.map(|e| e.unwrap().to),
        [ids(&["a"])[0].clone(), new.id.clone()]
    );
    assert_eq!(desk.chosen(), std::slice::from_ref(&new.id));
}

/// `CNV-061`: the list names what the keys of the tools do.
#[test]
fn cnv061_a_list_shows_the_keys() {
    let mut desk = Desk::open(&drawing([shape("a", [0.0, 0.0, 200.0, 100.0])]));
    desk.focus();
    let m = CanvasMessages::default();
    assert!(
        desk.with_words(&m.tool_eraser).is_empty(),
        "without a toolbar nothing names it before"
    );
    assert!(desk.board().run(CanvasCommand::Help));
    settle(&mut desk.rt);
    for name in [&m.keys, &m.rectangle, &m.tool_eraser, &m.undo] {
        assert!(!desk.with_words(name).is_empty(), "{name}");
    }
    desk.key(Key::Escape);
    assert!(
        desk.with_words(&m.tool_eraser).is_empty(),
        "Escape closes it"
    );
}

/// `CNV-061`, `CNV-062`, CJ2
#[test]
fn cnv061_cj2_keyboard_only() {
    let letter = letter_of(CanvasTool::Rectangle).expect("a letter for rectangles");
    let mut desk = Desk::open(&Canvas::new());
    // Tab brings the keys to the drawing.
    for _ in 0..10 {
        desk.key(Key::Tab);
        desk.letter(&letter);
        if desk.board().tool() == CanvasTool::Rectangle {
            break;
        }
    }
    assert_eq!(desk.board().tool(), CanvasTool::Rectangle);
    desk.key(Key::Enter);
    let first = desk.last();
    assert_eq!(
        (first.form.clone(), desk.chosen()),
        (Form::Rectangle, vec![first.id.clone()])
    );
    desk.key(Key::Enter);
    type_text(&mut desk.rt, "Start");
    desk.key(Key::Escape);
    assert_eq!(
        words(&desk.get(first.id.as_str())),
        "",
        "a rectangle itself has no text"
    );
    assert_eq!(desk.get(first.id.as_str()).label.unwrap().text, "Start");
    desk.key_with(Key::Right, CTRL);
    assert_eq!(desk.canvas().elements().len(), 3);
    desk.key(Key::Delete);
    let canvas = desk.canvas();
    assert!(
        canvas
            .elements()
            .all(|e| e.form != Form::Rectangle || e.id == first.id)
    );
    assert!(canvas.get(&first.id).is_some());
}

/// `CNV-062`
#[test]
fn cnv062_each_element_has_its_kind_text_and_place() {
    let desk = Desk::open(&drawing([
        labelled("a", [0.0, 0.0, 150.0, 80.0], "Start"),
        text("t", [300.0, 0.0, 150.0, 40.0], "Remark"),
        note("n", [0.0, 300.0, 150.0, 150.0], "Milk"),
        card("c", [300.0, 300.0, 200.0, 150.0], "Paint"),
    ]));
    let m = CanvasMessages::default();
    let all = desk.rt.elements();
    for (kind, said, area) in [
        (&m.rectangle, "Start", [0.0, 0.0, 150.0, 80.0]),
        (&m.text, "Remark", [300.0, 0.0, 150.0, 40.0]),
        (&m.note, "Milk", [0.0, 300.0, 150.0, 150.0]),
        (&m.card, "Paint", [300.0, 300.0, 200.0, 150.0]),
    ] {
        let named: Vec<_> = all
            .iter()
            .filter(|e| {
                e.accessible_name
                    .as_deref()
                    .is_some_and(|n| n.contains(kind.as_str()) && n.contains(said))
            })
            .collect();
        assert!(!named.is_empty(), "{kind} {said}");
        let (left, top) = desk.to_window([area[0], area[1]]);
        let (right, bottom) = desk.to_window([area[0] + area[2], area[1] + area[3]]);
        let there = named.iter().any(|e| {
            let (x, y) = middle(e.rect);
            x > left && x < right && y > top && y < bottom && e.rect[2] > 1.0 && e.rect[3] > 1.0
        });
        assert!(there, "{kind} {said} stands where it shows");
    }
}

/// `CNV-062`
#[test]
fn cnv062_what_was_chosen_and_removed_is_told() {
    let mut desk = Desk::open(&drawing([
        labelled("a", [0.0, 0.0, 150.0, 80.0], "Start"),
        labelled("b", [300.0, 0.0, 150.0, 80.0], "End"),
    ]));
    desk.focus();
    desk.rt.take_announcements();
    let m = CanvasMessages::default();
    desk.key(Key::PageDown);
    let told: Vec<_> = desk
        .rt
        .take_announcements()
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    assert!(
        told.iter()
            .any(|t| fits(&m.chosen, t) || t.contains("Start")),
        "{told:?}"
    );
    desk.key(Key::Delete);
    let told: Vec<_> = desk
        .rt
        .take_announcements()
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    assert!(told.iter().any(|t| fits(&m.removed, t)), "{told:?}");
}

/// `CNV-063`: two elements with a text and an arrow are three rows.
#[test]
fn cnv063_the_rows_of_the_export_are_the_elements() {
    let canvas = drawing([
        labelled("a", [0.0, 0.0, 150.0, 80.0], "Start"),
        note("n", [9_000.0, 9_000.0, 150.0, 150.0], "Milk"),
        arrow(
            "x",
            &[[154.0, 40.0], [8_996.0, 9_070.0]],
            Some("a"),
            Some("n"),
        ),
    ]);
    let sheet = CanvasState::new(canvas)
        .export_sheet(&Zone::utc(), &Kit::neutral(false))
        .expect("a sheet");
    assert_eq!(sheet.rows.len(), 3);
    assert!(
        sheet
            .rows
            .iter()
            .all(|row| row.len() == sheet.columns.len())
    );
    for said in ["Start", "Milk"] {
        let named = sheet
            .rows
            .iter()
            .any(|row| row.iter().any(|cell| cell.words().contains(said)));
        assert!(named, "{said}");
    }
    let empty = CanvasState::new(Canvas::new()).export_sheet(&Zone::utc(), &Kit::neutral(false));
    assert!(empty.is_none_or(|sheet| sheet.rows.is_empty()));
}

struct Saving {
    board: CanvasState,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
}

fn saving_view(s: &Saving, _: &mut Cx<Saving>) -> El {
    let kit = Kit::neutral(false);
    let exporter = Exporter::new(|s: &Saving| &s.export, |s: &mut Saving| &mut s.export)
        .formats(&[ExportFormat::Svg, ExportFormat::Csv])
        .on_file(|s, file, _| s.files.push(file));
    let view = CanvasView::new("board", "Drawing", |s: &Saving| &s.board, |s| &mut s.board)
        .without_toolbar();
    let view = exporter.attach(s, &kit, "board", |s: &Saving| &s.board, view.build(s, &kit));
    col()
        .size(900.0, 600.0)
        .child(view)
        .children(exporter.layer(s))
}

fn exported(canvas: Canvas, look_at: [f32; 4], format: &str) -> String {
    let app = Saving {
        board: CanvasState::new(canvas),
        export: ExportState::new("export"),
        files: Vec::new(),
    };
    let mut rt = Runtime::new(app, saving_view, (900.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt.state.board.show(look_at);
    settle(&mut rt);
    crate::support::click(&mut rt, "board/export-trigger");
    let all = rt.elements();
    let item = all.iter().find(|e| {
        is_control(e)
            && e.accessible_name
                .as_deref()
                .is_some_and(|n| n.to_lowercase().contains(format))
    });
    let (x, y) = middle(
        item.unwrap_or_else(|| panic!("no {format} in the menu"))
            .rect,
    );
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    match rt.state.files.pop() {
        Some(Ok(file)) => String::from_utf8(file.bytes).unwrap(),
        Some(Err(_)) => panic!("the export failed"),
        None => panic!("no file"),
    }
}

fn colored(name: &str, area: [f32; 4], rgb: [u8; 3]) -> Element {
    let mut e = shape(name, area);
    e.look = plain_look();
    (e.look.fill, e.look.hatch) = (Some(CanvasColor::Rgb(rgb)), Hatch::Solid);
    e
}

/// `CNV-063`: the second element stands where the window does not look. Both have a color that occurs
/// nowhere else, which a drawing as text names.
#[test]
fn cnv063_the_picture_holds_the_whole_drawing() {
    let canvas = drawing([
        colored("near", [0.0, 0.0, 200.0, 100.0], [0xC8, 0x6E, 0x1E]),
        colored("far", [4_000.0, 3_000.0, 200.0, 100.0], [0x1E, 0x8C, 0x78]),
    ]);
    let svg = exported(canvas.clone(), [0.0, 0.0, 200.0, 100.0], "svg").to_lowercase();
    assert!(svg.contains("<svg"));
    for (name, hex, rgb) in [
        ("near", "c86e1e", "200,110,30"),
        ("far", "1e8c78", "30,140,120"),
    ] {
        assert!(
            svg.contains(hex) || svg.replace(' ', "").contains(rgb),
            "{name} is in the picture"
        );
    }
    let csv = exported(canvas, [0.0, 0.0, 200.0, 100.0], "csv");
    assert_eq!(
        csv.trim_end().lines().count(),
        3,
        "a head and two rows: {csv}"
    );
}

/// `CNV-061`: every kind of act by a command that a key can be given, without a drag.
#[test]
fn cnv061_adding_works_to_every_side() {
    for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
        let mut desk = Desk::open(&drawing([full("a", [0.0, 0.0, 100.0, 60.0])]));
        desk.focus();
        desk.choose(&["a"]);
        let key = match side {
            Side::Left => Key::Left,
            Side::Right => Key::Right,
            Side::Top => Key::Up,
            Side::Bottom => Key::Down,
        };
        desk.key_with(key, CTRL);
        let canvas = desk.canvas();
        let [x, y, ..] = canvas
            .elements()
            .find(|e| e.form == Form::Rectangle && e.id.as_str() != "a")
            .unwrap()
            .area;
        let right = match side {
            Side::Left => x < 0.0,
            Side::Right => x > 100.0,
            Side::Top => y < 0.0,
            Side::Bottom => y > 60.0,
        };
        assert!(right, "{side:?}: {x}, {y}");
        desk.hold(Mods::NONE);
    }
}
