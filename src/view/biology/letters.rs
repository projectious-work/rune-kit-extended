//! Letters as areas, which a sequence logo stretches to any height. Fonts cannot be stretched without a
//! picture of each letter, so these are drawn from strokes.

use std::f32::consts::PI;

/// Half of the thickness of a stroke, in parts of the shorter side of a letter.
const PEN: f32 = 0.095;
const LOW: f32 = PEN;
const HIGH: f32 = 1.0 - PEN;
const MIDDLE: f32 = 0.5;
/// The pieces of a quarter of a circle.
const PIECES: usize = 6;

type Line = Vec<[f32; 2]>;

/// A part of an ellipse around `at`, from one angle to another in quarters of a turn, clockwise from the
/// right.
fn bow(at: [f32; 2], half: [f32; 2], from: f32, to: f32) -> Line {
    let count = ((to - from).abs() * PIECES as f32).ceil().max(1.0) as usize;
    (0..=count)
        .map(|n| {
            let angle = (from + (to - from) * n as f32 / count as f32) * PI / 2.0;
            [at[0] + half[0] * angle.cos(), at[1] + half[1] * angle.sin()]
        })
        .collect()
}

/// The strokes of a letter with a bow; none for another one.
fn bowed(letter: char) -> Option<Vec<Line>> {
    let whole = HIGH - LOW;
    let line = |points: &[[f32; 2]]| points.to_vec();
    let stem = line(&[[LOW, LOW], [LOW, HIGH]]);
    let round = |from, to| bow([MIDDLE, MIDDLE], [whole / 2.0; 2], from, to);
    // The belly of P and R, between two heights, closed on the left.
    let belly = |top: f32, bottom: f32| {
        let high = (bottom - top) / 2.0;
        let mut belly = vec![[LOW, top]];
        belly.extend(bow(
            [HIGH - high * 1.2, top + high],
            [high * 1.2, high],
            -1.0,
            1.0,
        ));
        belly.push([LOW, bottom]);
        belly
    };
    Some(match letter {
        'C' => vec![round(0.6, 3.4)],
        'D' => vec![stem, belly(LOW, HIGH)],
        'G' => {
            let mut open = round(0.0, 3.4);
            open.insert(0, [0.55, MIDDLE]);
            vec![open]
        }
        'P' => vec![stem, belly(LOW, 0.58)],
        'Q' => vec![round(0.0, 4.0), line(&[[0.62, 0.66], [HIGH, HIGH]])],
        'R' => vec![
            stem,
            belly(LOW, 0.56),
            line(&[[MIDDLE, 0.56], [HIGH, HIGH]]),
        ],
        'S' => {
            let (high, wide) = (whole / 4.0, whole / 2.0);
            let mut open = bow([MIDDLE, LOW + high], [wide, high], -0.35, -3.0);
            open.extend(bow([MIDDLE, HIGH - high], [wide, high], -1.0, 1.65));
            vec![open]
        }
        'U' => {
            let mut open = vec![[LOW, LOW]];
            open.extend(bow([MIDDLE, 0.58], [whole / 2.0, HIGH - 0.58], 2.0, 0.0));
            open.push([HIGH, LOW]);
            vec![open]
        }
        _ => return None,
    })
}

/// The strokes of a letter in a square, from its upper left corner.
fn strokes(letter: char) -> Vec<Line> {
    let line = |points: &[[f32; 2]]| points.to_vec();
    let stem = line(&[[LOW, LOW], [LOW, HIGH]]);
    match letter {
        'A' => vec![
            line(&[[LOW, HIGH], [MIDDLE, LOW], [HIGH, HIGH]]),
            line(&[[0.27, 0.66], [0.73, 0.66]]),
        ],
        'E' => vec![
            line(&[[HIGH, LOW], [LOW, LOW], [LOW, HIGH], [HIGH, HIGH]]),
            line(&[[LOW, MIDDLE], [0.8, MIDDLE]]),
        ],
        'F' => vec![
            line(&[[HIGH, LOW], [LOW, LOW], [LOW, HIGH]]),
            line(&[[LOW, MIDDLE], [0.8, MIDDLE]]),
        ],
        'H' => vec![
            stem,
            line(&[[HIGH, LOW], [HIGH, HIGH]]),
            line(&[[LOW, MIDDLE], [HIGH, MIDDLE]]),
        ],
        'I' => vec![
            line(&[[MIDDLE, LOW], [MIDDLE, HIGH]]),
            line(&[[0.25, LOW], [0.75, LOW]]),
            line(&[[0.25, HIGH], [0.75, HIGH]]),
        ],
        'K' => vec![
            stem,
            line(&[[HIGH, LOW], [LOW, 0.6]]),
            line(&[[0.38, 0.44], [HIGH, HIGH]]),
        ],
        'L' => vec![line(&[[LOW, LOW], [LOW, HIGH], [HIGH, HIGH]])],
        'M' => vec![line(&[
            [LOW, HIGH],
            [LOW, LOW],
            [MIDDLE, 0.7],
            [HIGH, LOW],
            [HIGH, HIGH],
        ])],
        'N' => vec![line(&[[LOW, HIGH], [LOW, LOW], [HIGH, HIGH], [HIGH, LOW]])],
        'T' => vec![
            line(&[[LOW, LOW], [HIGH, LOW]]),
            line(&[[MIDDLE, LOW], [MIDDLE, HIGH]]),
        ],
        'V' => vec![line(&[[LOW, LOW], [MIDDLE, HIGH], [HIGH, LOW]])],
        'W' => vec![line(&[
            [LOW, LOW],
            [0.29, HIGH],
            [MIDDLE, 0.3],
            [0.71, HIGH],
            [HIGH, LOW],
        ])],
        'Y' => vec![
            line(&[[LOW, LOW], [MIDDLE, 0.52], [HIGH, LOW]]),
            line(&[[MIDDLE, 0.52], [MIDDLE, HIGH]]),
        ],
        // Letters that stand for several residues are rare in a logo: a frame.
        _ => vec![line(&[
            [LOW, LOW],
            [HIGH, LOW],
            [HIGH, HIGH],
            [LOW, HIGH],
            [LOW, LOW],
        ])],
    }
}

/// The triangles of a letter that fills the box `[left, top, width, height]`.
pub(super) fn letter(letter: char, [left, top, wide, high]: [f32; 4]) -> Vec<[f32; 2]> {
    let mut corners = Vec::new();
    // The same thickness in all directions, so that a high letter has no heavy foot.
    let pen = PEN * wide.min(high);
    let place = |[x, y]: [f32; 2]| {
        let [x, y] = [x, y].map(|v| (v - LOW) / (HIGH - LOW));
        [pen + x * (wide - 2.0 * pen), pen + y * (high - 2.0 * pen)]
    };
    for line in bowed(letter).unwrap_or_else(|| strokes(letter)) {
        for ends in line.windows(2) {
            let (from, to) = (place(ends[0]), place(ends[1]));
            let long = (to[0] - from[0]).hypot(to[1] - from[1]).max(1e-6);
            let way = [
                (to[0] - from[0]) / long * pen,
                (to[1] - from[1]) / long * pen,
            ];
            // Each piece reaches half a stroke beyond its ends, so that corners are full; what would
            // stick out of the box is cut straight.
            let corner = |at: [f32; 2], along: f32, side: f32| {
                let x = at[0] + way[0] * along - way[1] * side;
                let y = at[1] + way[1] * along + way[0] * side;
                [left + x.clamp(0.0, wide), top + y.clamp(0.0, high)]
            };
            let [a, b] = [corner(from, -1.0, -1.0), corner(from, -1.0, 1.0)];
            let [c, d] = [corner(to, 1.0, 1.0), corner(to, 1.0, -1.0)];
            corners.extend([a, b, c, a, c, d]);
        }
    }
    corners
}

#[cfg(test)]
mod tests {
    use super::letter;

    #[test]
    fn bio004_letters_fill_their_box() {
        for sign in "ACDEFGHIKLMNPQRSTUVWYX".chars() {
            let corners = letter(sign, [10.0, 20.0, 8.0, 40.0]);
            let edge = |i: usize, low: bool| {
                let all = corners.iter().map(|c| c[i]);
                if low {
                    all.fold(f32::MAX, f32::min)
                } else {
                    all.fold(f32::MIN, f32::max)
                }
            };
            let [left, right] = [edge(0, true), edge(0, false)];
            let [top, bottom] = [edge(1, true), edge(1, false)];
            assert!(left >= 10.0 && right <= 18.0, "{sign} {left} {right}");
            assert!(
                (top - 20.0).abs() < 0.8 && (bottom - 60.0).abs() < 0.8,
                "{sign} {top} {bottom}"
            );
        }
    }
}
