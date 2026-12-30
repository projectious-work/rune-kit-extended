//! The handles around what is chosen, and where a side goes that is dragged.

use super::camera::Camera;
use super::state::CanvasState;
use crate::model::canvas::{Form, turned};

/// The room between what is chosen and its frame, in points of the view.
pub(super) const ROOM: f32 = 6.0;
/// How far the handle to turn stands above the frame, in points of the view.
const ABOVE: f32 = 24.0;
/// The least side of a frame with a handle in the middle of it, in points of the view.
const LEAST: f32 = 48.0;
/// The least way between two points of a line with a handle in its middle, in points of the view.
const APART: f32 = 56.0;
/// The least side of an element that is resized, in points of the drawing.
const SMALL: f32 = 4.0;

/// A handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Grip {
    /// A side or a corner: -1 for left or top, 1 for right or bottom, 0 for the middle.
    Side([i8; 2]),
    /// The handle to turn.
    Turn,
    /// A point of a line.
    Point(usize),
    /// The middle between this point of a line and the next one, which becomes a point. In an elbow
    /// line, it moves the part between them.
    Between(usize),
}

/// The box around what is chosen, before it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Around {
    pub(super) area: [f32; 4],
    pub(super) angle: f32,
}

pub(super) fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

impl CanvasState {
    pub(super) fn around(&self) -> Option<Around> {
        match self.picked().as_slice() {
            [] => None,
            [only] => Some(Around {
                area: only.area,
                angle: only.angle,
            }),
            all => CanvasState::box_of(all.iter().copied()).map(|area| Around { area, angle: 0.0 }),
        }
    }

    /// The handles with their places in the view.
    pub(super) fn grips(&self, camera: &Camera) -> Vec<(Grip, [f32; 2])> {
        // Inside an object, its own parts take the pointer.
        if self.live.is_some() {
            return Vec::new();
        }
        let picked = self.picked();
        if self.writing.is_some() || picked.iter().any(|e| e.locked) {
            return Vec::new();
        }
        if let [only] = picked.as_slice()
            && let Form::Line(line) = &only.form
        {
            let around = middle(only.area);
            let points = only.points().into_iter();
            let points: Vec<[f32; 2]> = points
                .map(|p| camera.place(turned(p, around, only.angle)))
                .collect();
            // An elbow line finds the points between its ends itself, but its parts can be moved.
            let elbow = line.course == crate::model::canvas::Course::Elbow;
            let least = if elbow { APART / 2.0 } else { APART };
            let mut all: Vec<_> = (0..points.len())
                .filter(|i| !elbow || *i == 0 || i + 1 == points.len())
                .map(|i| (Grip::Point(i), points[i]))
                .collect();
            let long = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
            let gaps = points.windows(2).enumerate();
            all.extend(gaps.filter(|(_, p)| long(p) >= least).map(|(i, p)| {
                let half = [0, 1].map(|axis| (p[0][axis] + p[1][axis]) / 2.0);
                (Grip::Between(i), half)
            }));
            return all;
        }
        let Some(Around { area, angle }) = self.around() else {
            return Vec::new();
        };
        let [cx, cy] = camera.place(middle(area));
        let half = [2, 3].map(|i| area[i] * camera.scale / 2.0 + ROOM);
        let at = |x: f32, y: f32| turned([cx + x, cy + y], [cx, cy], angle);
        let text = matches!(picked.as_slice(), [only] if matches!(only.form, Form::Text(_)));
        let mut all = Vec::new();
        for y in [-1_i8, 0, 1] {
            for x in [-1_i8, 0, 1] {
                let wide = y != 0 || half[1] * 2.0 >= LEAST;
                let high = x != 0 || half[0] * 2.0 >= LEAST;
                // The height of a text follows from its words.
                if (x, y) == (0, 0) || !wide || !high || (text && x == 0) {
                    continue;
                }
                let place = at(f32::from(x) * half[0], f32::from(y) * half[1]);
                all.push((Grip::Side([x, y]), place));
            }
        }
        all.push((Grip::Turn, at(0.0, -half[1] - ABOVE)));
        all
    }
}

/// The box after its `side` was dragged to `to`. `even` keeps the shape, and `both` the middle.
pub(super) fn dragged(
    Around { area, angle }: Around,
    side: [i8; 2],
    to: [f32; 2],
    even: bool,
    both: bool,
) -> [f32; 4] {
    let center = middle(area);
    // As if nothing was turned.
    let to = turned(to, center, -angle);
    let old = [area[2], area[3]];
    let sign = side.map(f32::from);
    let mut size = [0, 1].map(|i| {
        if side[i] == 0 {
            return old[i];
        }
        let from = if both {
            center[i]
        } else {
            center[i] - sign[i] * old[i] / 2.0
        };
        let long = (to[i] - from) * sign[i];
        (if both { long * 2.0 } else { long }).max(SMALL)
    });
    if even && old[0] > 0.0 && old[1] > 0.0 {
        let share = match side {
            [0, _] => size[1] / old[1],
            [_, 0] => size[0] / old[0],
            _ => (size[0] / old[0]).max(size[1] / old[1]),
        };
        size = old.map(|v| v * share);
    }
    let shift = [0, 1].map(|i| {
        if both {
            0.0
        } else {
            sign[i] * (size[i] - old[i]) / 2.0
        }
    });
    let now = turned([center[0] + shift[0], center[1] + shift[1]], center, angle);
    [
        now[0] - size[0] / 2.0,
        now[1] - size[1] / 2.0,
        size[0],
        size[1],
    ]
}

#[cfg(test)]
mod tests {
    use super::{Around, dragged, middle};
    use crate::model::canvas::turned;

    #[test]
    fn cnv031_the_other_side_stays_where_it_is_also_of_a_turned_box() {
        let area = [10.0, 20.0, 100.0, 50.0];
        for angle in [0.0, 0.7, 2.0, 4.0] {
            let corner = |area: [f32; 4], sign: f32| {
                let p = [
                    area[0] + if sign < 0.0 { 0.0 } else { area[2] },
                    area[1] + if sign < 0.0 { 0.0 } else { area[3] },
                ];
                turned(p, middle(area), angle)
            };
            let target = turned([200.0, 160.0], middle(area), angle);
            let now = dragged(Around { area, angle }, [1, 1], target, false, false);
            let (a, b) = (corner(area, -1.0), corner(now, -1.0));
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.01, "{angle}");
            let c = corner(now, 1.0);
            assert!((c[0] - target[0]).hypot(c[1] - target[1]) < 0.01, "{angle}");
        }
    }

    #[test]
    fn cnv032_shift_keeps_the_shape_and_alt_the_middle() {
        let area = [0.0, 0.0, 100.0, 50.0];
        let around = Around { area, angle: 0.0 };
        assert_eq!(
            dragged(around, [1, 1], [200.0, 60.0], true, false),
            [0.0, 0.0, 200.0, 100.0]
        );
        assert_eq!(
            dragged(around, [1, 0], [120.0, 0.0], false, true),
            [-20.0, 0.0, 140.0, 50.0]
        );
        // A side never passes the other one.
        assert_eq!(
            dragged(around, [1, 0], [-50.0, 0.0], false, false),
            [0.0, 0.0, 4.0, 50.0]
        );
    }
}
