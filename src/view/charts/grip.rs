//! What a value that the user can move looks like, and the handle that a finger pulls
//! (`value-dragging`).

use rune::{El, Tx, el};
use rune_kit::Kit;

use crate::model::plot::{PaintRole, Primitive};
use crate::view::render::{Pull, gripped};
use crate::view::tokens::measures;

/// From the edge of a value to the tip of an arrow beside it, and how long and wide an arrow is.
const AWAY: f32 = 9.0;
const ARROW: f32 = 4.0;
const LINE: f32 = 2.0;

/// The radius of the ring around the current value of a chart.
pub(in crate::view) const RING: f32 = 6.0;

/// An arrow beside the value at `at`, which is drawn with this radius, for each direction in which it
/// goes, given as unit steps.
pub(in crate::view) fn arrows(
    at: [f32; 2],
    radius: f32,
    directions: &[[f32; 2]],
) -> Vec<Primitive> {
    let away = radius + AWAY;
    let sides = |&[x, y]: &[f32; 2]| {
        let tip = [at[0] + x * away, at[1] + y * away];
        [1.0, -1.0].map(|side| Primitive::Segment {
            from: [
                tip[0] - (x - side * y) * ARROW,
                tip[1] - (y + side * x) * ARROW,
            ],
            to: tip,
            width: LINE,
            role: PaintRole::Hover,
        })
    };
    directions.iter().flat_map(sides).collect()
}

/// The handle of the value at `at` in a plot that begins at `start`, for the chart under `key`. It
/// draws nothing itself. A tap on it goes to `tapped` as a place of the plot.
pub(in crate::view) fn grip<S: 'static>(
    kit: &Kit,
    key: &str,
    (start, at): ([f32; 2], [f32; 2]),
    pulled: impl Fn(&mut S, Pull, &mut Tx) + 'static,
    tapped: impl Fn(&mut S, [f32; 2], &mut Tx) + 'static,
) -> El {
    let size = measures(kit).target;
    let corner = [at[0] - size / 2.0, at[1] - size / 2.0];
    let handle = el()
        .key(format!("{key}/grip"))
        .absolute(start[0] + corner[0], start[1] + corner[1])
        .size(size, size)
        // The keys do the same, and the table says the value.
        .a11y_hidden();
    gripped(handle, pulled, move |s: &mut S, [x, y], tx| {
        tapped(s, [corner[0] + x, corner[1] + y], tx);
    })
}
