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
