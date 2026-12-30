//! What chess boards need of Rune's drawing and input interfaces: flat areas and lines in colors of the
//! tokens, and a piece that is taken by the pointer.

use rune::{Area, Color, Drag, El, FillRule, LineCap, LineJoin, Path, Phase, Shape, StrokeStyle};
use rune::{Tx, canvas_with};

/// One thing to draw, in points of the drawing.
pub(crate) enum ChessInk {
    /// A rectangle: left, top, width and height.
    Box([f32; 4], Color),
    /// The area inside a line.
    Fill(Vec<[f32; 2]>, Color),
    /// A line with round ends, closed or not, and its width.
    Line(Vec<[f32; 2]>, bool, f32, Color),
}

fn shape(drawn: Vec<ChessInk>) -> Shape {
    let shape = Shape::with_capacity(drawn.len());
    drawn.into_iter().fold(shape, |shape, ink| match ink {
        ChessInk::Box(at, color) => shape.rect(at, color),
        ChessInk::Fill(points, color) => {
            let area = Area::new(&Path::new().polygon(points), FillRule::NonZero);
            shape.fill_area(&area, color)
        }
        ChessInk::Line(points, closed, width, color) => {
            let style = StrokeStyle::new()
                .with_cap(LineCap::Round)
                .with_join(LineJoin::Round);
            shape.stroke_styled(points, closed, width, style, color)
        }
    })
}

/// A drawing that fills its parent. `draw` gets its size and how many pixels a point has.
pub(crate) fn chess_drawing(draw: impl Fn([f32; 2], f32) -> Vec<ChessInk> + 'static) -> El {
    canvas_with(move |size, scale| shape(draw(size, if scale > 0.0 { scale } else { 1.0 })))
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// What the pointer does on a board, in points from its corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ChessTouch {
    /// It presses.
    Down([f32; 2]),
    /// It moves while it presses.
    Move([f32; 2]),
    /// It lets go.
    Up([f32; 2]),
    /// The system took the press away.
    Gone,
}

/// Makes `board` pass the pointer and its size to the handlers.
pub(crate) fn chess_input<S: 'static>(
    board: El,
    touched: impl Fn(&mut S, ChessTouch, &mut Tx) + 'static,
    sized: impl Fn(&mut S, [f32; 2]) + 'static,
) -> El {
    board
        .on_layout_tx(move |s: &mut S, [_, _, width, height], _| sized(s, [width, height]))
        .on_drag(move |s: &mut S, d: &mut Drag, tx| {
            let at = [d.x, d.y];
            let touch = match d.phase {
                Phase::Down => ChessTouch::Down(at),
                Phase::Move => ChessTouch::Move(at),
                Phase::Up if d.cancelled() => ChessTouch::Gone,
                Phase::Up => ChessTouch::Up(at),
            };
            touched(s, touch, tx);
        })
}
