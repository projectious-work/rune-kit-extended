//! What the tools do with the drawing, without a window.

#![allow(clippy::unwrap_used)]

use rune::Family;

use super::command::CanvasCommand;
use super::gesture::Pointer;
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::writing::Fonts;
use crate::model::base::Id;
use crate::model::canvas::{Canvas, Course, Element, Form, Note, Object, Side};

mod together;

const FONTS: Fonts = Fonts {
    hand: Family::Sans,
    plain: Family::Sans,
    code: Family::Mono,
};

fn state() -> CanvasState {
    let state = CanvasState::new(Canvas::new());
    state.view.set([800.0, 600.0]);
    state
}

fn at(x: f32, y: f32) -> Pointer {
    Pointer {
        at: [x, y],
        reach: 8.0,
        clicks: 1,
        ..Pointer::default()
    }
}

fn drag(state: &mut CanvasState, from: Pointer, to: Pointer) {
    let there = |state: &CanvasState, p: &Pointer| state.look_at().place(p.at);
    let place = there(state, &from);
    state.press(from, place);
    let place = there(state, &to);
    state.drag(to, place, &FONTS);
    state.release(to);
}

fn draw(state: &mut CanvasState, tool: CanvasTool, from: [f32; 2], to: [f32; 2]) -> Id {
    state.set_tool(tool);
    drag(state, at(from[0], from[1]), at(to[0], to[1]));
    state.canvas().elements().last().unwrap().id.clone()
}

fn click(state: &mut CanvasState, pointer: Pointer) {
    state.press(pointer, [0.0; 2]);
    state.release(pointer);
}

#[test]
fn cnv040_a_shape_is_drawn_from_corner_to_corner_and_then_chosen() {
    let mut state = state();
    let id = draw(
        &mut state,
        CanvasTool::Rectangle,
        [100.0, 80.0],
        [20.0, 10.0],
    );
    let shape = state.canvas().get(&id).unwrap();
    assert_eq!(shape.area, [20.0, 10.0, 80.0, 70.0]);
    assert_eq!(state.chosen(), [id]);
    assert_eq!(state.tool(), CanvasTool::Select);
    state.set_keeps_tool(true);
    draw(&mut state, CanvasTool::Ellipse, [0.0, 0.0], [50.0, 50.0]);
    assert_eq!(state.tool(), CanvasTool::Ellipse);
}

#[test]
fn cnv041_a_press_without_a_drag_sets_down_a_shape_of_the_usual_size() {
    let mut state = state();
    state.set_tool(CanvasTool::Diamond);
    click(&mut state, at(50.0, 50.0));
    let shape = state.canvas().elements().next().unwrap();
    assert_eq!(shape.area, [-30.0, 0.0, 160.0, 100.0]);
}

#[test]
fn cnv042_each_gesture_is_one_step_and_a_cancelled_one_is_none() {
    let mut state = state();
    let id = draw(
        &mut state,
        CanvasTool::Rectangle,
        [0.0, 0.0],
        [100.0, 100.0],
    );
    drag(&mut state, at(0.0, 50.0), at(30.0, 50.0));
    assert_eq!(
        state.canvas().get(&id).unwrap().area,
        [30.0, 0.0, 100.0, 100.0]
    );
    assert_eq!(state.revision(), 2);
    state.press(at(30.0, 50.0), [0.0; 2]);
    state.drag(at(90.0, 90.0), [0.0; 2], &FONTS);
    state.cancel();
    assert_eq!(state.canvas().get(&id).unwrap().area[0], 30.0);
    assert_eq!(state.revision(), 2);
    assert!(state.undo() && state.undo() && !state.undo());
    assert!(state.canvas().is_empty() && state.chosen().is_empty());
    assert!(state.redo());
    assert_eq!(state.canvas().get(&id).unwrap().area[0], 0.0);
}

#[test]
fn cnv043_a_line_goes_on_from_press_to_press() {
    let mut state = state();
    state.set_tool(CanvasTool::Line);
    for (x, y) in [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0)] {
        state.hover(at(x, y));
        click(&mut state, at(x, y));
    }
    state.hover(at(300.0, 300.0));
    state.run(CanvasCommand::Stop);
    let line = state.canvas().elements().next().unwrap();
    assert_eq!(line.points(), [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]]);
    assert_eq!(state.revision(), 1);
    // A press alone leaves nothing behind.
    state.set_tool(CanvasTool::Arrow);
    click(&mut state, at(0.0, 0.0));
    state.run(CanvasCommand::Stop);
    assert_eq!(state.canvas().elements().len(), 1);
}

#[test]
fn cnv044_the_middle_of_a_line_becomes_a_point_and_goes_away_again() {
    let mut state = state();
    draw(&mut state, CanvasTool::Line, [0.0, 0.0], [200.0, 0.0]);
    drag(&mut state, at(100.0, 0.0), at(100.0, 80.0));
    let points = |state: &CanvasState| state.canvas().elements().next().unwrap().points();
    assert_eq!(points(&state), [[0.0, 0.0], [100.0, 80.0], [200.0, 0.0]]);
    drag(&mut state, at(100.0, 80.0), at(199.0, 1.0));
    assert_eq!(points(&state).len(), 2);
}

#[test]
fn cnv045_the_eraser_takes_whole_groups_and_jumps_over_nothing() {
    let mut state = state();
    draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [40.0, 40.0]);
    draw(
        &mut state,
        CanvasTool::Rectangle,
        [100.0, 0.0],
        [140.0, 40.0],
    );
    draw(
        &mut state,
        CanvasTool::Rectangle,
        [400.0, 0.0],
        [440.0, 40.0],
    );
    let two: Vec<Id> = state
        .canvas()
        .elements()
        .take(2)
        .map(|e| e.id.clone())
        .collect();
    state.choose(two);
    assert!(state.run(CanvasCommand::Group));
    state.set_tool(CanvasTool::Eraser);
    drag(&mut state, at(-50.0, 20.0), at(70.0, 20.0));
    assert_eq!(state.canvas().elements().len(), 1);
    assert_eq!(state.tool(), CanvasTool::Eraser);
}

#[test]
fn cnv046_a_group_is_chosen_as_a_whole_until_the_user_goes_into_it() {
    let mut state = state();
    let a = draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [40.0, 40.0]);
    let b = draw(
        &mut state,
        CanvasTool::Rectangle,
        [100.0, 0.0],
        [140.0, 40.0],
    );
    state.run(CanvasCommand::ChooseAll);
    state.run(CanvasCommand::Group);
    state.run(CanvasCommand::Stop);
    click(&mut state, at(0.0, 20.0));
    assert_eq!(state.chosen(), [a.clone(), b.clone()]);
    click(
        &mut state,
        Pointer {
            clicks: 2,
            ..at(0.0, 20.0)
        },
    );
    assert_eq!(state.chosen(), std::slice::from_ref(&a));
    click(&mut state, at(100.0, 20.0));
    assert_eq!(state.chosen(), [b]);
    state.run(CanvasCommand::Stop);
    state.run(CanvasCommand::Stop);
    assert!(state.chosen().is_empty());
}

#[test]
fn cnv047_a_text_without_letters_leaves_nothing_and_a_label_grows_its_shape() {
    let mut state = state();
    state.set_tool(CanvasTool::Text);
    click(&mut state, at(0.0, 0.0));
    assert!(state.writing.is_some());
    state.run(CanvasCommand::Stop);
    assert!(state.canvas().is_empty() && state.revision() == 0);
    let id = draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [120.0, 40.0]);
    assert!(state.run(CanvasCommand::Write));
    let words = "one two three four five six seven eight nine ten";
    state.writing.as_mut().unwrap().edit.replace_text(words);
    state.typed(&FONTS);
    state.run(CanvasCommand::Stop);
    let shape = state.canvas().get(&id).unwrap();
    assert_eq!(shape.label.as_ref().unwrap().text, words);
    assert!(shape.area[3] > 60.0, "{:?}", shape.area);
    assert_eq!(state.revision(), 2);
}

#[test]
fn cnv048_alt_drags_a_copy_and_the_band_takes_what_it_holds() {
    let mut state = state();
    let a = draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [40.0, 40.0]);
    let from = Pointer {
        alt: true,
        ..at(0.0, 20.0)
    };
    drag(
        &mut state,
        from,
        Pointer {
            alt: true,
            ..at(100.0, 20.0)
        },
    );
    assert_eq!(state.canvas().elements().len(), 2);
    assert_eq!(state.canvas().get(&a).unwrap().area[0], 0.0);
    assert_ne!(state.chosen(), std::slice::from_ref(&a));
    state.run(CanvasCommand::Stop);
    drag(&mut state, at(-20.0, -20.0), at(60.0, 60.0));
    assert_eq!(state.chosen(), [a]);
}

#[test]
fn cnv049_what_is_locked_or_only_read_does_not_change() {
    let mut state = state();
    draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [40.0, 40.0]);
    assert!(state.run(CanvasCommand::Lock));
    let before = state.canvas().clone();
    drag(&mut state, at(0.0, 20.0), at(50.0, 20.0));
    state.run(CanvasCommand::ChooseAll);
    assert!(!state.run(CanvasCommand::Remove));
    assert_eq!(*state.canvas(), before);
    assert!(state.run(CanvasCommand::UnlockAll));
    state.set_read_only(true);
    assert!(!state.run(CanvasCommand::Undo) && !state.run(CanvasCommand::ChooseAll));
    assert!(state.run(CanvasCommand::ZoomIn));
}

#[test]
fn cnv050_a_copy_brings_its_groups_and_not_its_names() {
    let mut state = state();
    draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [40.0, 40.0]);
    draw(&mut state, CanvasTool::Ellipse, [100.0, 0.0], [140.0, 40.0]);
    state.run(CanvasCommand::ChooseAll);
    state.run(CanvasCommand::Group);
    let copy = state.copied().unwrap();
    assert!(state.put(&copy, Some([0.0, 0.0])));
    let elements: Vec<&Element> = state.canvas().elements().collect();
    assert_eq!(elements.len(), 4);
    assert_eq!(elements[2].groups, elements[3].groups);
    assert_ne!(elements[0].groups, elements[2].groups);
}

#[test]
fn cnv051_an_object_takes_input_only_while_the_user_is_in_it() {
    let mut state = state();
    let note = Object::Note(Note::default());
    let id = state.put_object(note, Some([0.0, 0.0])).unwrap();
    assert_eq!(state.live, Some(id.clone()));
    state.run(CanvasCommand::Stop);
    assert_eq!(state.live, None);
    assert!(state.run(CanvasCommand::Write));
    assert_eq!(state.live, Some(id.clone()));
    click(&mut state, at(400.0, 400.0));
    assert_eq!(state.live, None);
    let element = state.canvas().get(&id).unwrap();
    assert!(matches!(element.form, Form::Object(_)));
}

#[test]
fn cnv053_the_space_bar_and_the_middle_button_move_the_drawing() {
    let mut state = CanvasState::new(Canvas::new());
    state.set_tool(CanvasTool::Rectangle);
    for (holds, pans) in [(true, false), (false, true)] {
        let before = state.look_at().place([0.0, 0.0]);
        state.holds = holds;
        let from = Pointer {
            pans,
            ..at(0.0, 0.0)
        };
        state.press(from, [10.0, 10.0]);
        state.drag(from, [40.0, 30.0], &FONTS);
        state.release(from);
        let after = state.look_at().place([0.0, 0.0]);
        assert_eq!([after[0] - before[0], after[1] - before[1]], [30.0, 20.0]);
    }
    assert_eq!(state.canvas().elements().len(), 0);
    assert_eq!(state.revision(), 0);
    assert_eq!(state.tool(), CanvasTool::Rectangle);
}

#[test]
fn cnv134_an_elbow_arrow_is_drawn_and_its_parts_move() {
    let mut state = state();
    let a = draw(&mut state, CanvasTool::Rectangle, [0.0, 0.0], [100.0, 60.0]);
    let b = draw(
        &mut state,
        CanvasTool::Rectangle,
        [300.0, 200.0],
        [400.0, 260.0],
    );
    state.course = Course::Elbow;
    let arrow = draw(&mut state, CanvasTool::Arrow, [98.0, 30.0], [302.0, 230.0]);
    assert_eq!(state.chosen(), std::slice::from_ref(&arrow));
    let line = |state: &CanvasState| {
        let element = state.canvas().get(&arrow).unwrap();
        let Form::Line(line) = &element.form else {
            panic!("an arrow is a line");
        };
        let ends = line.ends.clone().map(|end| end.map(|end| end.to));
        (element.points(), ends, line.pinned.clone())
    };
    let (way, ends, _) = line(&state);
    assert_eq!(way.len(), 4, "{way:?}");
    assert_eq!(ends, [Some(a), Some(b.clone())]);
    // The middle of the upright part goes to the right, and stays when an element moves.
    let steps = state.revision();
    drag(&mut state, at(200.0, 130.0), at(240.0, 90.0));
    let (way, _, pinned) = line(&state);
    assert!((way[1][0] - 240.0).abs() < 0.1 && way.len() == 4, "{way:?}");
    assert_eq!((pinned, state.revision()), (vec![1], steps + 1));
    state.choose(vec![b]);
    state.run(CanvasCommand::Nudge(Side::Bottom, true));
    assert!((line(&state).0[1][0] - 240.0).abs() < 0.1);
    // Its end can be dragged away.
    state.choose(vec![arrow.clone()]);
    let end = line(&state).0[3];
    drag(&mut state, at(end[0], end[1]), at(500.0, 500.0));
    let (way, ends, _) = line(&state);
    assert_eq!(way.last(), Some(&[500.0, 500.0]));
    assert!(ends[0].is_some() && ends[1].is_none());
}

#[test]
fn cnv134_an_elbow_arrow_also_goes_from_press_to_press() {
    let mut state = state();
    state.course = Course::Elbow;
    state.set_tool(CanvasTool::Arrow);
    click(&mut state, at(0.0, 0.0));
    state.hover(at(120.0, 90.0));
    state.hover(at(200.0, 100.0));
    click(&mut state, at(200.0, 100.0));
    let line = state.canvas().elements().next().unwrap().points();
    assert_eq!((line[0], line.len()), ([0.0, 0.0], 3));
    assert_eq!(line[2], [200.0, 100.0]);
    assert_eq!((state.tool(), state.revision()), (CanvasTool::Select, 1));
}

#[test]
fn cnv022_only_what_shows_is_built() {
    let mut canvas = Canvas::new();
    let all = (0..2_000).map(|i| {
        let area = [(i % 50) as f32 * 100.0, (i / 50) as f32 * 100.0, 40.0, 40.0];
        Element::new(Id::new(format!("box-{i}")), Form::Rectangle, area)
    });
    canvas.add_all(all).unwrap();
    let state = CanvasState::new(canvas);
    assert_eq!(state.seen([0.0, 0.0, 240.0, 140.0]).count(), 6);
}

#[test]
fn cnv055_a_step_is_undone_without_leaving_the_object() {
    let mut state = CanvasState::new(Canvas::new());
    let id = state
        .put_object(Object::Note(Note::default()), None)
        .unwrap();
    let written = Note {
        text: "Milk".into(),
        ..Note::default()
    };
    state.change_live(Object::Note(written), None);
    assert!(state.step_inside(CanvasCommand::Undo));
    assert_eq!(state.live.as_ref(), Some(&id));
    assert_eq!(named_text(&state, &id), "");
    assert!(state.step_inside(CanvasCommand::Undo));
    assert_eq!(state.live, None, "the note is gone");
}

fn named_text(state: &CanvasState, id: &Id) -> String {
    match &state.canvas().get(id).unwrap().form {
        Form::Object(object) => match &**object {
            Object::Note(note) => note.text.clone(),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

#[test]
fn cnv068_lines_become_notes_or_a_mind_map() {
    let mut state = state();
    assert!(state.put_lines("one\ntwo\n\nthree", false));
    assert_eq!(state.canvas().elements().len(), 3);
    assert_eq!(state.chosen().len(), 3);
    assert!(state.run(CanvasCommand::ToTable));
    assert_eq!(state.canvas().elements().len(), 1);
    assert!(state.run(CanvasCommand::ToNotes));
    assert_eq!(state.canvas().elements().len(), 3);
    assert!(state.put_lines("root\n  one\n  two", true));
    assert_eq!(state.canvas().elements().len(), 4);
    assert!(!state.put_lines(" \n ", false));
}

#[test]
fn cnv069_what_is_dragged_into_a_frame_belongs_to_it() {
    let mut state = state();
    let shape = draw(
        &mut state,
        CanvasTool::Rectangle,
        [500.0, 10.0],
        [560.0, 60.0],
    );
    let frame = draw(&mut state, CanvasTool::Frame, [0.0, 0.0], [300.0, 300.0]);
    let of = |state: &CanvasState| state.canvas().get(&shape).unwrap().frame.clone();
    assert_eq!(of(&state), None);
    // By its edge, because it has no fill.
    state.set_tool(CanvasTool::Select);
    drag(&mut state, at(500.0, 30.0), at(100.0, 100.0));
    assert_eq!(of(&state), Some(frame.clone()));
    // It goes with its frame, and out of it again.
    drag(&mut state, at(100.0, 100.0), at(600.0, 100.0));
    assert_eq!(of(&state), None);
    state.choose([shape.clone()]);
    assert!(state.run(CanvasCommand::FrameAround));
    assert!(of(&state).is_some_and(|id| id != frame));
}

#[test]
fn cnv073_two_presses_take_a_point_of_a_line_away() {
    let mut state = state();
    let id = draw(&mut state, CanvasTool::Line, [0.0, 0.0], [200.0, 0.0]);
    drag(&mut state, at(100.0, 0.0), at(100.0, 80.0));
    assert_eq!(state.canvas().get(&id).unwrap().points().len(), 3);
    click(&mut state, at(100.0, 80.0));
    click(
        &mut state,
        Pointer {
            clicks: 2,
            ..at(100.0, 80.0)
        },
    );
    assert_eq!(state.canvas().get(&id).unwrap().points().len(), 2);
    assert!(state.run(CanvasCommand::Undo));
    assert_eq!(state.canvas().get(&id).unwrap().points().len(), 3);
}

#[test]
fn cnv073_two_presses_let_a_part_of_an_elbow_arrow_find_its_place_again() {
    let mut state = state();
    state.course = Course::Elbow;
    let to = [[0.0, 0.0], [300.0, 200.0]];
    for [x, y] in to {
        draw(
            &mut state,
            CanvasTool::Rectangle,
            [x, y],
            [x + 100.0, y + 60.0],
        );
    }
    let id = draw(&mut state, CanvasTool::Arrow, [98.0, 30.0], [302.0, 230.0]);
    let points = |state: &CanvasState| state.canvas().get(&id).unwrap().points();
    let first = points(&state);
    drag(&mut state, at(200.0, 130.0), at(240.0, 130.0));
    assert_ne!(points(&state), first);
    let there = at(240.0, 130.0);
    click(&mut state, there);
    click(&mut state, Pointer { clicks: 2, ..there });
    assert_eq!(points(&state), first);
}

#[test]
fn cnv074_an_arrow_from_an_element_to_itself_goes_around_its_corner() {
    let mut state = state();
    draw(
        &mut state,
        CanvasTool::Rectangle,
        [100.0, 100.0],
        [300.0, 200.0],
    );
    let id = draw(
        &mut state,
        CanvasTool::Arrow,
        [200.0, 100.0],
        [300.0, 150.0],
    );
    let arrow = state.canvas().get(&id).unwrap();
    assert!(arrow.points().len() > 2, "{:?}", arrow.points());
}

#[test]
fn cnv075_a_shape_of_the_list_grows_with_its_label() {
    use crate::model::canvas::{Outline, Words};
    for outline in Outline::ALL.iter().copied() {
        let form = Form::Shape(outline);
        let mut element = Element::new(Id::new("a"), form, [0.0, 0.0, 120.0, 60.0]);
        element.label = Some(Words::new("many words ".repeat(20)));
        let grown = super::writing::roomy(&element, &FONTS);
        let Form::Shape(shape) = &grown.form else {
            panic!("it stays a shape");
        };
        let ([_, _, _, high], _) = super::writing::text_box(&grown, &FONTS).unwrap();
        let room = shape.room([grown.area[2], grown.area[3]])[3];
        assert!(high <= room + 1.0, "{outline:?}: {high} in {room}");
        assert_eq!(
            super::writing::roomy(&grown, &FONTS).area,
            grown.area,
            "{outline:?}"
        );
    }
}

#[test]
fn cnv355_a_hidden_note_tells_its_text_nowhere() {
    use crate::model::canvas::{Note, SessionChange};
    let ann = Id::new("ann");
    let mut state = CanvasState::new(Canvas::default());
    let mut session = crate::model::canvas::Session::default();
    let drawn = SessionChange::Veil(session.veil.draw(&ann, []).unwrap());
    assert!(session.apply(&drawn, &ann) && state.apply_session(&drawn, &ann));
    let wrote = SessionChange::Veil(session.veil.write([Id::new("n")]).unwrap());
    assert!(state.apply_session(&wrote, &ann));
    let form = Form::Object(Box::new(Object::Note(Note::new("Secret"))));
    let note = Element::new(Id::new("n"), form, [0.0, 0.0, 100.0, 100.0]);
    state.edit(|canvas| canvas.add(note).unwrap());
    state.choose([Id::new("n")]);
    for command in [
        CanvasCommand::Turn(crate::model::canvas::Kind::Text),
        CanvasCommand::ToTable,
        CanvasCommand::Write,
    ] {
        assert!(!state.can(command), "{command:?}");
    }
    assert!(state.copied().is_none());
    assert!(state.chosen_subject().is_none());
    let read = state.readable("Hidden");
    assert!(crate::model::canvas::find(&read, "secret").is_empty());
    assert!(state.hides(state.canvas().get(&Id::new("n")).unwrap()));
    // Who wrote it reads it, and everyone after it was shown.
    let lifted = SessionChange::Veil(session.veil.lift(&ann).unwrap());
    assert!(state.apply_session(&lifted, &ann));
    assert!(state.can(CanvasCommand::ToTable) && state.chosen_subject().is_some());
}

/// A list with two columns beside a note, in the look of a theme.
fn beside_a_list() -> CanvasState {
    use crate::model::canvas::{FieldKind, Hue, Layout, RecordChoice, RecordField, Records};
    let states = vec![
        RecordChoice::new("open", "To do", Hue::Gray),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let fields = vec![
        RecordField::new("task", "Task", FieldKind::Text),
        RecordField::new("state", "Status", FieldKind::Choice(states)),
    ];
    let mut list = Records::new("Work", fields).unwrap();
    list.layout = Layout::Columns;
    let list = Form::Object(Box::new(Object::Records(list)));
    let note = Form::Object(Box::new(Object::Note(Note::new("Idea"))));
    let mut canvas = Canvas::new();
    canvas
        .add(Element::new(
            Id::new("list"),
            list,
            [0.0, 0.0, 480.0, 300.0],
        ))
        .unwrap();
    canvas
        .add(Element::new(Id::new("n"), note, [600.0, 0.0, 100.0, 100.0]))
        .unwrap();
    let state = CanvasState::new(canvas);
    state.view.set([1_000.0, 600.0]);
    let kit = rune_kit::Kit::neutral(false);
    state
        .theme
        .set(Some((super::object::ListSizes::of(&kit), None)));
    state
}

fn count(state: &CanvasState) -> usize {
    let list = state.canvas().get(&Id::new("list")).unwrap();
    let Form::Object(object) = &list.form else {
        return 0;
    };
    match &**object {
        Object::Records(list) => list.records().len(),
        _ => 0,
    }
}

/// Holds the note over the list.
fn hold(state: &mut CanvasState) {
    state.press(at(650.0, 50.0), [0.0; 2]);
    state.drag(at(500.0, 100.0), [0.0; 2], &FONTS);
    state.drag(at(100.0, 150.0), [0.0; 2], &FONTS);
}

#[test]
fn cnv354_a_hidden_note_does_not_go_into_a_list() {
    use crate::model::canvas::{Session, SessionChange};
    let mut state = beside_a_list();
    let ann = Id::new("ann");
    let drawn = Session::default().veil.draw(&ann, []).unwrap();
    assert!(state.apply_session(&SessionChange::Veil(drawn), &ann));
    hold(&mut state);
    assert!(state.landing.is_none());
    state.release(at(100.0, 150.0));
    assert_eq!(count(&state), 0);
    assert!(state.canvas().get(&Id::new("n")).is_some());
}

#[test]
fn cnv304_a_note_over_a_list_stays_when_someone_else_changes_the_list() {
    let mut state = beside_a_list();
    state.share(Id::new("one"));
    let mut other = CanvasState::new(Canvas::new());
    other.join(Id::new("two"), state.snapshot().unwrap());
    hold(&mut state);
    assert_eq!(count(&state), 1);
    other.edit(|canvas| {
        canvas.change(&[Id::new("list")], |element| {
            if let Form::Object(object) = &mut element.form
                && let Object::Records(list) = &mut **object
            {
                list.add("Theirs", None).unwrap();
            }
        });
    });
    let message = other.outgoing().unwrap();
    state.receive(message.clone());
    other.receive(message);
    // The pointer lets go without another move.
    state.release(at(100.0, 150.0));
    let note = state.canvas().get(&Id::new("n")).is_some();
    assert_eq!(count(&state) + usize::from(note), 2, "nothing is lost");
    if note {
        hold(&mut state);
        state.release(at(100.0, 150.0));
    }
    assert_eq!(count(&state), 2);
    while let Some(message) = state.outgoing() {
        state.receive(message.clone());
        other.receive(message);
    }
    assert_eq!(count(&other), 2);
    assert!(other.canvas().get(&Id::new("n")).is_none());
}
