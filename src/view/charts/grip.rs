//! What a value that the user can move looks like, and the handle that a finger pulls
//! (`value-dragging`).

use rune::{El, Tx, el};
use rune_kit::Kit;

use crate::model::plot::{PaintRole, PlotInput, Primitive};
use crate::view::render::{Pull, gripped};
use crate::view::tokens::measures;

/// From the edge of a value to the tip of an arrow beside it, and how long and wide an arrow is.
const AWAY: f32 = 9.0;
const ARROW: f32 = 4.0;
const LINE: f32 = 2.0;

/// The shortest side of the handle for a finger, also on a screen that has shown no touch before.
const HANDLE: f32 = 44.0;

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
    // A wide line of the ground below keeps an arrow apart from a bar that has its color.
    let lines = [
        (3.0 * LINE, PaintRole::Background),
        (LINE, PaintRole::Hover),
    ];
    let sides = |(width, role): (f32, PaintRole)| {
        directions.iter().flat_map(move |&[x, y]| {
            let tip = [at[0] + x * away, at[1] + y * away];
            [1.0, -1.0].map(|side| Primitive::Segment {
                from: [
                    tip[0] - (x - side * y) * ARROW,
                    tip[1] - (y + side * x) * ARROW,
                ],
                to: tip,
                width,
                role,
            })
        })
    };
    lines.into_iter().flat_map(sides).collect()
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
    let size = measures(kit).target.max(HANDLE);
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

/// Whether a finger at this place is on the handle of the value at `value`. The plot below hears of
/// that finger too and leaves it alone.
pub(in crate::view) fn on_handle(value: Option<[f32; 2]>, input: PlotInput) -> bool {
    const HALF: f32 = HANDLE / 2.0;
    let PlotInput::Press { at } = input else {
        return false;
    };
    value.is_some_and(|[x, y]| (x - at[0]).abs() <= HALF && (y - at[1]).abs() <= HALF)
}

/// Whether the input is part of a press.
pub(in crate::view) fn is_press(input: PlotInput) -> bool {
    matches!(
        input,
        PlotInput::Press { .. }
            | PlotInput::Drag { .. }
            | PlotInput::Release { .. }
            | PlotInput::Cancel
    )
}
