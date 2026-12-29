//! Tests of the image editor (`docs/specs/image-editing`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::viewers::{ImageEdits, ImageMark, MarkForm, RasterImage};
use rune_kit_extended::rune::{Cx, El, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::viewers::{
    ImageEditor, ImageEditorEvent, ImageEditorState, ImageTool,
};
use viewer::{
    Host, click, focused, has, no_control_is_too_close, page, pictures, press, press_with,
    quarters, rect, run, settle, tab_to,
};

struct App {
    kit: Kit,
    size: (f32, f32),
    photo: RasterImage,
    editor: ImageEditorState,
    events: Vec<ImageEditorEvent>,
}

impl Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }

    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

fn app() -> App {
    let photo = RasterImage::new(300, 200, quarters(300, 200).rgba()).unwrap();
    App {
        kit: Kit::neutral(false),
        size: (900.0, 640.0),
        editor: ImageEditorState::new(&photo),
        photo,
        events: vec![],
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let editor = ImageEditor::new(
        "i",
        "Four colors",
        |a: &App| &a.editor,
        |a: &mut App| &mut a.editor,
    )
    .on_event(|a, event, _| a.events.push(event))
    .build(app, &app.kit);
    page(&app.kit, app.size, editor, vec![])
}

/// Drags on the picture between two places in shares of it.
fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    start(rt, from, to);
    let [x, y, w, h] = rect(rt, "i/picture");
    rt.pointer_up(x + to[0] * w, y + to[1] * h);
    settle(rt);
}

fn start(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2]) {
    let [x, y, w, h] = rect(rt, "i/picture");
    let at = |part: f32| {
        let share = |axis: usize| from[axis] + (to[axis] - from[axis]) * part;
        (x + share(0) * w, y + share(1) * h)
    };
    rt.pointer_move(at(0.0).0, at(0.0).1);
    rt.pointer_down(at(0.0).0, at(0.0).1);
    for step in 1..=8 {
        let (px, py) = at(step as f32 / 8.0);
        rt.pointer_move(px, py);
        rt.frame(1.0 / 60.0);
    }
}

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02)
}

fn forms(edits: &ImageEdits) -> Vec<MarkForm> {
    edits.marks().map(|m| m.form.clone()).collect()
}

#[test]
fn ij1_a_person_cuts_an_image() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/1");
    assert_eq!(rt.state.editor.tool(), ImageTool::Crop);
    drag(&mut rt, [0.0, 0.0], [0.25, 0.2]);
    let crop = rt.state.editor.edits().crop();
    assert!(near(crop, [0.25, 0.2, 0.75, 0.8]), "{crop:?}");
    drag(&mut rt, [0.6, 0.6], [0.5, 0.5]);
    let crop = rt.state.editor.edits().crop();
    assert!(near(crop, [0.15, 0.1, 0.75, 0.8]), "{crop:?}");
    click(&mut rt, "i/shape/1");
    let out = rt.state.editor.edits().apply(&rt.state.photo);
    assert!(out.size().0.abs_diff(out.size().1) <= 1, "{:?}", out.size());
    drag(&mut rt, [0.9, 0.5], [0.6, 0.5]);
    let out = rt.state.editor.edits().apply(&rt.state.photo);
    assert!(out.size().0.abs_diff(out.size().1) <= 1, "the shape stays");
    click(&mut rt, "i/undo");
    click(&mut rt, "i/undo");
    let crop = rt.state.editor.edits().crop();
    assert!(near(crop, [0.15, 0.1, 0.75, 0.8]), "{crop:?}");
}

#[test]
fn ij2_a_person_marks_an_image_and_saves_it() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/3");
    click(&mut rt, "i/color/3");
    drag(&mut rt, [0.1, 0.1], [0.4, 0.4]);
    click(&mut rt, "i/tool/6");
    drag(&mut rt, [0.5, 0.5], [0.9, 0.9]);
    click(&mut rt, "i/tool/2");
    drag(&mut rt, [0.1, 0.9], [0.4, 0.6]);
    assert!(has(&mut rt, "Arrow 1") && has(&mut rt, "Cover 2") && has(&mut rt, "Pen 3"));
    click(&mut rt, "i/save");
    let ImageEditorEvent::Saved(edits) = rt.state.events[0].clone() else {
        panic!("the editor saves");
    };
    let out = edits.apply(&rt.state.photo);
    assert_eq!(out.size(), (300, 200));
    let at = |x: usize, y: usize| &out.rgba()[(y * 300 + x) * 4..][..3];
    assert_eq!(at(75, 50), [0, 0, 0], "the arrow is black");
    assert_eq!(
        at(210, 140),
        at(260, 175),
        "nothing of the image under the cover"
    );
}

#[test]
fn ij3_the_keyboard_is_enough() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/4");
    tab_to(&mut rt, "Four colors");
    press(&mut rt, Key::Enter);
    let first = rt.state.editor.edits().marks().next().unwrap().bounds();
    for _ in 0..5 {
        press(&mut rt, Key::Right);
    }
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Down, shift);
    let now = rt.state.editor.edits().marks().next().unwrap().bounds();
    let want = [first[0] + 0.05, first[1], first[2], first[3] + 0.01];
    assert!(near(now, want), "{now:?}");
    press_with(&mut rt, Key::Command('z'), Mods::CMD);
    let now = rt.state.editor.edits().marks().next().unwrap().bounds();
    assert!((now[3] - first[3]).abs() < 1e-4);
    click(&mut rt, "i/mark/0");
    assert_eq!(focused(&mut rt), "Four colors");
    press(&mut rt, Key::Delete);
    assert!(forms(rt.state.editor.edits()).is_empty());
    press_with(&mut rt, Key::Command('z'), Mods::CMD);
    assert_eq!(forms(rt.state.editor.edits()).len(), 1);
}

#[test]
fn ij4_a_mark_moves_and_follows_the_turns() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/4");
    drag(&mut rt, [0.1, 0.1], [0.3, 0.3]);
    click(&mut rt, "i/tool/0");
    drag(&mut rt, [0.2, 0.2], [0.6, 0.2]);
    let bounds = rt.state.editor.edits().marks().next().unwrap().bounds();
    assert!(near(bounds, [0.5, 0.1, 0.2, 0.2]), "{bounds:?}");
    click(&mut rt, "i/right");
    let bounds = rt.state.editor.edits().marks().next().unwrap().bounds();
    assert!(near(bounds, [0.7, 0.5, 0.2, 0.2]), "{bounds:?}");
    let [_, _, w, h] = rect(&rt, "i/picture");
    assert!(h > w, "the picture stands now");
    click(&mut rt, "i/cancel");
    assert_eq!(rt.state.events, [ImageEditorEvent::Cancelled]);
}

#[test]
fn ime020_a_drag_that_is_called_off_changes_nothing() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/4");
    start(&mut rt, [0.1, 0.1], [0.5, 0.5]);
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(&mut rt);
    assert!(rt.state.editor.edits().is_empty());
    assert!(!rt.state.editor.can_undo());
    drag(&mut rt, [0.5, 0.5], [0.5, 0.5]);
    assert!(
        rt.state.editor.edits().is_empty(),
        "a press alone draws no box"
    );
}

#[test]
fn ime021_a_new_step_ends_the_way_forward() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/right");
    click(&mut rt, "i/undo");
    assert!(rt.state.editor.can_redo());
    click(&mut rt, "i/mirror");
    assert!(!rt.state.editor.can_redo());
    click(&mut rt, "i/undo");
    assert!(rt.state.editor.edits().is_empty());
}

#[test]
fn ime030_controls_stand_apart() {
    let mut rt = run(app(), view);
    click(&mut rt, "i/tool/3");
    drag(&mut rt, [0.1, 0.1], [0.4, 0.4]);
    no_control_is_too_close(&mut rt);
}

#[test]
fn ij5_pictures() {
    pictures("image-editing", "marks", app, view, |rt| {
        click(rt, "i/tool/3");
        drag(rt, [0.1, 0.8], [0.4, 0.5]);
        click(rt, "i/tool/5");
        click(rt, "i/color/4");
        drag(rt, [0.5, 0.2], [0.8, 0.5]);
        click(rt, "i/mark/1");
    });
    pictures("image-editing", "crop", app, view, |rt| {
        click(rt, "i/tool/1");
        drag(rt, [0.0, 0.0], [0.25, 0.2]);
    });
}

#[test]
fn ime030_a_finger_is_enough_on_a_phone() {
    viewer::a_finger_is_enough(app(), view);
}

#[test]
fn ime010_no_more_marks_fit_and_the_editor_says_so() {
    let mut app = app();
    let mut edits = ImageEdits::default();
    for _ in 0..500 {
        let form = MarkForm::Cover([0.0, 0.0, 0.1, 0.1]);
        let (color, width) = ([0; 3], 0.01);
        edits.add(ImageMark { form, color, width }).unwrap();
    }
    app.editor = ImageEditorState::with_edits(&app.photo, edits);
    app.editor.set_tool(ImageTool::Arrow);
    let mut rt = run(app, view);
    drag(&mut rt, [0.2, 0.2], [0.8, 0.8]);
    assert_eq!(rt.state.editor.edits().marks().len(), 500);
    let full = "The image has 500 marks, and no more fit. Remove one to add another.";
    assert!(has(&mut rt, full));
    rt.update(|a, _| a.editor.set_tool(ImageTool::Select));
    settle(&mut rt);
    assert!(!has(&mut rt, full));
}
