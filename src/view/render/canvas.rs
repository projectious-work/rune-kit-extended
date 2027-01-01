//! What a canvas needs of Rune's drawing, text measurement and input interfaces.

use rune::{
    Color, El, GesturePhase, LineCap, MagnifyEvent, PointerEvent, Shape, TextStyle, Tx, WheelEvent,
    canvas, canvas_with,
};
use rune_kit::zoom_pan::{magnify_zoom_factor, wheel_zoom_factor};

use crate::model::base::effort::Room;
use crate::model::canvas::{Dashes, Paint, Stroke, turned};

/// The most dashes of one line; a line with more is drawn without them.
const DASHES: f32 = 4_000.0;
/// The most points of a grid.
const POINTS: f32 = 12_000.0;

/// The text to write: one that alone is too much work ends early.
pub(crate) fn writable(text: &str) -> String {
    Room::new().text(text.to_owned())
}

/// The size of a text, as [`writable`] gives it, wrapped at `width` where there is one.
pub(crate) fn written_size(text: &str, style: TextStyle, width: Option<f32>) -> [f32; 2] {
    let (w, h) = rune::text::measure(&writable(text), &[], style, width);
    [w.ceil(), h]
}

/// The colors of the strokes of an element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Inks {
    pub(crate) line: Color,
    pub(crate) area: Color,
    pub(crate) hatch: Color,
}

/// How strokes come from the drawing to the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placing {
    pub(crate) scale: f32,
    pub(crate) angle: f32,
    /// The middle of the box of the element, from its left top corner, in points of the drawing.
    pub(crate) middle: [f32; 2],
}

/// The parts of a line between the gaps, for a length of the dashes and of the gaps.
fn dashed(points: &[[f32; 2]], dash: f32, gap: f32) -> Vec<Vec<[f32; 2]>> {
    let mut out = Vec::new();
    let mut now: Vec<[f32; 2]> = points.first().copied().into_iter().collect();
    let (mut on, mut rest) = (true, dash);
    for part in points.windows(2) {
        let (a, b) = (part[0], part[1]);
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut done = 0.0;
        while long - done > rest {
            done += rest;
            let t = done / long;
            let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            if on {
                now.push(at);
                out.push(std::mem::take(&mut now));
            } else {
                now = vec![at];
            }
            on = !on;
            rest = if on { dash } else { gap };
        }
        rest -= long - done;
        if on {
            now.push(b);
        }
    }
    if on && now.len() > 1 {
        out.push(now);
    }
    out
}

/// The drawing of strokes, and where it stands in the view, from the left top corner of the box of
/// the element.
pub(crate) fn stroked(strokes: &[Stroke], placing: Placing, inks: Inks) -> (El, [f32; 4]) {
    let Placing {
        scale,
        angle,
        middle,
    } = placing;
    let place = |p: &[f32; 2]| turned(*p, middle, angle).map(|v| v * scale);
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    let mut placed = Vec::with_capacity(strokes.len());
    for stroke in strokes {
        let (points, width) = match stroke {
            Stroke::Line { points, width, .. } => (points, *width * scale),
            Stroke::Area { points, .. } => (points, 0.0),
        };
        let points: Vec<[f32; 2]> = points.iter().map(place).collect();
        for p in &points {
            for i in 0..2 {
                low[i] = low[i].min(p[i] - width);
                high[i] = high[i].max(p[i] + width);
            }
        }
        placed.push((points, width));
    }
    if low[0] > high[0] {
        return (canvas(Shape::new()), [0.0; 4]);
    }
    let mut shape = Shape::with_capacity(strokes.len());
    for (stroke, (mut points, width)) in strokes.iter().zip(placed) {
        for p in &mut points {
            *p = [p[0] - low[0], p[1] - low[1]];
        }
        match stroke {
            Stroke::Area { paint, .. } => {
                let color = match paint {
                    Paint::Ink => inks.line,
                    Paint::Fill => inks.area,
                };
                shape = shape.fill(points, color);
            }
            Stroke::Line { dashes, paint, .. } => {
                let color = match paint {
                    Paint::Ink => inks.line,
                    Paint::Fill => inks.hatch,
                };
                // Thinner lines than a pixel would flicker.
                let width = width.max(0.5);
                shape = lined(shape, points, width, *dashes, scale, color);
            }
        }
    }
    let size = [high[0] - low[0], high[1] - low[1]];
    (
        canvas(shape).size(size[0], size[1]).a11y_hidden(),
        [low[0], low[1], size[0], size[1]],
    )
}

fn lined(
    shape: Shape,
    points: Vec<[f32; 2]>,
    width: f32,
    dashes: Dashes,
    scale: f32,
    color: Color,
) -> Shape {
    let (dash, gap) = match dashes {
        Dashes::Solid => return shape.stroke(points, width, color),
        Dashes::Dashed => (
            (8.0 * scale).max(3.0 * width),
            (6.0 * scale).max(3.0 * width),
        ),
        Dashes::Dotted => (0.1, (3.0 * scale).max(2.5 * width)),
    };
    let long: f32 = points
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum();
    if long / (dash + gap) > DASHES {
        return shape.stroke(points, width, color);
    }
    dashed(&points, dash, gap)
        .into_iter()
        .fold(shape, |shape, part| shape.stroke(part, width, color))
}

/// One thing over the drawing: the frame of what is chosen, its handles, and guides.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Over {
    /// A line through points, closed or not, of a width.
    Line(Vec<[f32; 2]>, bool, f32, Color),
    /// A filled area.
    Area(Vec<[f32; 2]>, Color),
    /// A round handle: its middle, its radius, its fill, and the width and the color of its edge.
    Round([f32; 2], f32, Color, f32, Color),
}

/// The drawing of `all` over the whole of its parent.
pub(crate) fn over(key: String, all: Vec<Over>) -> El {
    let round = |shape: Shape, [x, y]: [f32; 2], radius: f32, color| {
        shape.rounded_rect(
            [x - radius, y - radius, 2.0 * radius, 2.0 * radius],
            radius,
            color,
        )
    };
    let shape = all.into_iter().fold(Shape::new(), |shape, one| match one {
        Over::Line(points, closed, width, color) => {
            shape.stroke_with(points, closed, width, LineCap::Round, color)
        }
        Over::Area(points, color) => shape.fill(points, color),
        Over::Round(at, radius, fill, width, edge) => {
            let shape = round(shape, at, radius, edge);
            round(shape, at, radius - width, fill)
        }
    });
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// The points of a grid: `first` is one of them, `step` the way between two, in points of the view.
pub(crate) fn dotted(first: [f32; 2], step: f32, size: f32, color: Color) -> El {
    let draw = move |[wide, high]: [f32; 2], _: f32| {
        let mut shape = Shape::new();
        if step < 4.0 || (wide / step) * (high / step) > POINTS {
            return shape;
        }
        let start = first.map(|v| v.rem_euclid(step));
        let mut y = start[1];
        while y < high {
            let mut x = start[0];
            while x < wide {
                shape = shape.rect([x - size / 2.0, y - size / 2.0, size, size], color);
                x += step;
            }
            y += step;
        }
        shape
    };
    canvas_with(draw)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// What a wheel, fingers and a pointer without a button mean to a canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CanvasRoll {
    /// The drawing moves by this.
    Pan([f32; 2]),
    /// The scale grows by this factor about a point.
    Zoom(f32, [f32; 2]),
    /// Two fingers begin to move or to zoom.
    Fingers,
    /// The pointer is here.
    Over([f32; 2]),
}

/// Tells `handler` about the wheel, fingers and the pointer over `element`: the wheel moves the
/// drawing, and with Ctrl or Command it zooms, as in drawing programs.
pub(crate) fn canvas_rolled<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, CanvasRoll, &mut Tx) + Clone + 'static,
) -> El {
    let (pinch, over) = (handler.clone(), handler.clone());
    element
        .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
            let roll = if e.mods.ctrl || e.mods.cmd {
                CanvasRoll::Zoom(wheel_zoom_factor(-e.dy), [e.x, e.y])
            } else if e.mods.shift && e.dx == 0.0 {
                CanvasRoll::Pan([e.dy, 0.0])
            } else {
                CanvasRoll::Pan([e.dx, e.dy])
            };
            handler(s, roll, tx);
            // Nothing around the drawing scrolls with it.
            true
        })
        .on_magnify(move |s: &mut S, e: MagnifyEvent, tx| {
            if e.phase == GesturePhase::Began {
                pinch(s, CanvasRoll::Fingers, tx);
            }
            let factor = magnify_zoom_factor(e.delta);
            pinch(s, CanvasRoll::Zoom(factor, [e.x, e.y]), tx);
            true
        })
        .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
            if !p.pressing {
                over(s, CanvasRoll::Over([p.x, p.y]), tx);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::dashed;

    #[test]
    fn cnv012_dashes_go_around_corners() {
        let parts = dashed(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], 8.0, 4.0);
        assert_eq!(
            parts,
            [
                vec![[0.0, 0.0], [8.0, 0.0]],
                vec![[10.0, 2.0], [10.0, 10.0]],
            ]
        );
    }
}
