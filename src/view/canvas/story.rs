//! The story: two shapes with an arrow, one of them chosen.

use rune::{El, col};
use rune_kit::Kit;

use super::state::CanvasState;
use super::view::CanvasView;
use crate::model::base::Id;
use crate::model::canvas::{Attachment, Canvas, CanvasColor, Element, Form, Head, Hue, Words};

const SIZE: [f32; 2] = [640.0, 360.0];

pub(in crate::view) fn story_canvas(kit: &Kit) -> El {
    let shape = |id: &str, form: Form, x: f32, words: &str, hue: Hue| {
        let mut element = Element::new(Id::new(id), form, [x, 0.0, 180.0, 100.0]);
        element.look.ink = CanvasColor::Named(hue);
        element.look.fill = Some(CanvasColor::Named(hue));
        element.label = Some(Words::new(words));
        element
    };
    let ends = [[186.0, 50.0], [334.0, 50.0]];
    let mut arrow = Element::line(Id::new("way"), &ends, [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut arrow.form {
        line.ends = ["first", "second"].map(|to| {
            Some(Attachment {
                to: Id::new(to),
                at: [0.5, 0.5],
                gap: 6.0,
            })
        });
    }
    arrow.label = Some(Words::new("then"));
    let mut canvas = Canvas::new();
    // A canvas has room for three elements.
    let _ = canvas.add_all([
        shape("first", Form::Ellipse, 0.0, "Draw", Hue::Green),
        shape("second", Form::Rectangle, 340.0, "Arrange", Hue::Blue),
        arrow,
    ]);
    let mut state = CanvasState::new(canvas);
    state.set_grid(true);
    state.choose([Id::new("second")]);
    let view = CanvasView::new(
        "story-canvas",
        "Two steps",
        |s: &CanvasState| s,
        |s: &mut CanvasState| s,
    );
    let view = view.build(&state, kit);
    col().size(SIZE[0], SIZE[1]).child(view)
}
