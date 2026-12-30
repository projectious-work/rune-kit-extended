//! Where a text has room: beside a point where no line leaves it, and inside an angle.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The direction in the middle of the widest gap between `taken` ones, in radians. Upwards if
/// nothing is taken; of gaps that are equally wide the one nearest to that. The y axis points down.
pub(crate) fn free_direction(taken: &[f32]) -> f32 {
    let mut taken: Vec<f32> = taken.iter().map(|a| a.rem_euclid(TAU)).collect();
    taken.sort_by(f32::total_cmp);
    let Some(&first) = taken.first() else {
        return -FRAC_PI_2;
    };
    let next = taken.iter().skip(1).copied().chain([first + TAU]);
    let gaps = taken.iter().zip(next).map(|(&a, b)| (b - a, (a + b) / 2.0));
    let from_up = |a: f32| ((a + FRAC_PI_2 + PI).rem_euclid(TAU) - PI).abs();
    let better = |best: (f32, f32), gap: (f32, f32)| {
        let same = (gap.0 - best.0).abs() < 0.02;
        let wins = if same {
            from_up(gap.1) < from_up(best.1) - 0.02
        } else {
            gap.0 > best.0
        };
        if wins { gap } else { best }
    };
    gaps.reduce(better).map_or(-FRAC_PI_2, |gap| gap.1)
}

/// How far from the corner of an angle the middle of a text stands so that it touches neither side.
/// `half` is half of the angle, `middle` its direction and `size` the size of the text; `None` if
/// that is farther than `most`.
pub(crate) fn wedge_distance(
    half: f32,
    middle: f32,
    [w, h]: [f32; 2],
    gap: f32,
    most: f32,
) -> Option<f32> {
    if half >= FRAC_PI_2 {
        return Some(0.0);
    }
    // Each side is a line through the corner. The text keeps clear of both if its extent towards the
    // side is less than the distance of its middle.
    let reach =
        [middle - half, middle + half].map(|a| (a.sin().abs() * w + a.cos().abs() * h) / 2.0 + gap);
    let far = reach[0].max(reach[1]) / half.sin();
    (far <= most).then_some(far)
}

/// A box as left, top, right and bottom.
type Rect = [f32; 4];

/// How much wider and higher than itself the place of a text is.
const CLEAR: f32 = 3.0;

/// The most lines that texts keep clear of. More of them leave no room anyway.
const MOST_LINES: usize = 1_000;

/// What is drawn already, so that a text finds a place that is free.
#[derive(Default)]
pub(crate) struct Room {
    lines: Vec<[[f32; 2]; 2]>,
    texts: Vec<Rect>,
}

fn around([x, y]: [f32; 2], [w, h]: [f32; 2]) -> Rect {
    [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
}

impl Room {
    /// Adds a line through points.
    pub(crate) fn line(&mut self, points: &[[f32; 2]]) {
        let left = MOST_LINES - self.lines.len();
        let sides = points.windows(2).take(left);
        self.lines.extend(sides.map(|side| [side[0], side[1]]));
    }

    /// Adds a text by its middle and its size.
    pub(crate) fn text(&mut self, middle: [f32; 2], size: [f32; 2]) {
        self.texts.push(around(middle, size));
    }

    /// The first of some middles where a text of this size covers nothing. If there is none, the
    /// one that covers the least: another text counts more than a line.
    pub(crate) fn find(&self, middles: &[[f32; 2]], size: [f32; 2]) -> [f32; 2] {
        let mut best = (usize::MAX, middles.first().copied().unwrap_or_default());
        for &middle in middles {
            let covered = self.covered(around(middle, size.map(|v| v + CLEAR)));
            if covered < best.0 {
                best = (covered, middle);
            }
            if covered == 0 {
                break;
            }
        }
        best.1
    }

    /// Whether a text of this size covers nothing there.
    pub(crate) fn is_free(&self, middle: [f32; 2], size: [f32; 2]) -> bool {
        self.covered(around(middle, size)) == 0
    }

    fn covered(&self, own: Rect) -> usize {
        let meets = |t: &&Rect| own[0] < t[2] && t[0] < own[2] && own[1] < t[3] && t[1] < own[3];
        let texts = self.texts.iter().filter(meets).count();
        let lines = self.lines.iter().filter(|line| crosses(own, line)).count();
        texts * 100 + lines
    }
}

/// Whether a straight line goes through a box.
fn crosses(rect: Rect, [a, b]: &[[f32; 2]; 2]) -> bool {
    let (mut from, mut to) = (0f32, 1f32);
    for side in 0..2 {
        let (low, high) = (rect[side], rect[side + 2]);
        let way = b[side] - a[side];
        if way == 0.0 {
            if a[side] <= low || a[side] >= high {
                return false;
            }
            continue;
        }
        let (one, two) = ((low - a[side]) / way, (high - a[side]) / way);
        from = from.max(one.min(two));
        to = to.min(one.max(two));
    }
    from < to
}
