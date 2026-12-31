//! The story: two shapes with an arrow, one of them chosen.

use rune::{El, el};
use rune_kit::Kit;

use super::frame::frame;
use super::paint::Colors;
use super::state::CanvasState;
use super::view::{Link, drawn, painter};
use crate::model::base::Id;
use crate::model::canvas::{Attachment, Canvas, CanvasColor, Element, Form, Head, Hue, Words};
use crate::view::tokens::measures;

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
    let colors = Colors::new(kit, None);
    let link = Link::new(
        "story-canvas".into(),
        |s: &CanvasState| s,
        |s: &mut CanvasState| s,
        &colors,
        kit,
    );
    state.view.set(SIZE);
    let camera = state.look_at();
    // Only what is drawn: a story has no state that the tools could change.
    let painter = painter(&link, &state, kit, colors, camera, None);
    let mut parts = drawn(&painter, SIZE);
    let chosen = frame(&state, &camera, &painter.colors, kit, &link.key);
    parts.push(chosen);
    let shape = measures(kit).shape;
    el().role("application")
        .label("Two steps")
        .size(SIZE[0], SIZE[1])
        .radius(shape.panel)
        .border(shape.line, kit.c.border_base)
        .fill(painter.colors.ground)
        .clip_soft(0.0)
        .children(parts)
        .inert()
}
