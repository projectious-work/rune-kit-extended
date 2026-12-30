//! Lines without corners (`SPR-004`).

use crate::model::plot::Sample;

/// The straight pieces between two values.
const PIECES: u32 = 12;
/// The most values that are smoothed; closer ones show no corners.
const MOST: usize = 5_000;

/// How steep the line is at each point: between the slopes beside it, and flat at a peak, so that
/// it never leaves the range of two neighbours (Fritsch and Carlson).
fn slopes(run: &[(f64, f64)]) -> Vec<f64> {
    let steep = |i: usize| (run[i + 1].1 - run[i].1) / (run[i + 1].0 - run[i].0);
    let last = run.len() - 1;
    let at = |i: usize| {
        if i == 0 {
            return steep(0);
        }
        if i == last {
            return steep(last - 1);
        }
        let (before, after) = (steep(i - 1), steep(i));
        if before * after <= 0.0 {
            return 0.0;
        }
        let (a, b) = (run[i].0 - run[i - 1].0, run[i + 1].0 - run[i].0);
        let (first, second) = (2.0 * b + a, b + 2.0 * a);
        (first + second) / (first / before + second / after)
    };
    (0..run.len()).map(at).collect()
}

fn bend(run: &[(f64, f64)], out: &mut Vec<Sample>) {
    let sample = |(x, y)| Sample { x, y: Some(y) };
    let rises = run.windows(2).all(|p| p[0].0 < p[1].0);
    if run.len() < 3 || !rises {
        out.extend(run.iter().copied().map(sample));
        return;
    }
    let slopes = slopes(run);
    for (i, pair) in run.windows(2).enumerate() {
        let ((x, y), (to, end)) = (pair[0], pair[1]);
        let wide = to - x;
        out.push(sample((x, y)));
        for piece in 1..PIECES {
            let t = f64::from(piece) / f64::from(PIECES);
            let (t2, t3) = (t * t, t * t * t);
            let at = y * (2.0 * t3 - 3.0 * t2 + 1.0)
                + wide * slopes[i] * (t3 - 2.0 * t2 + t)
                + end * (3.0 * t2 - 2.0 * t3)
                + wide * slopes[i + 1] * (t3 - t2);
            let at = if at.is_finite() {
                at.clamp(y.min(end), y.max(end))
            } else {
                y
            };
            out.push(sample((x + wide * t, at)));
        }
    }
    out.extend(run.last().copied().map(sample));
}

/// The samples with places between them, on a line without corners. A missing value stays a gap,
/// unless the line is `bridged`.
pub(super) fn smooth(samples: &[Sample], bridged: bool) -> Vec<Sample> {
    if samples.len() > MOST {
        return samples.to_vec();
    }
    let mut out = Vec::with_capacity(samples.len() * PIECES as usize);
    let mut run: Vec<(f64, f64)> = Vec::new();
    for sample in samples {
        match sample.y {
            Some(y) => run.push((sample.x, y)),
            None if bridged => {}
            None => {
                bend(&run, &mut out);
                run.clear();
                out.push(*sample);
            }
        }
    }
    bend(&run, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spr004_a_smooth_line_goes_through_its_values_and_not_beyond_them() {
        let samples = [(0.0, 1.0), (1.0, 9.0), (2.0, 9.0), (4.0, -3.0), (5.0, 0.0)];
        let samples = samples.map(|(x, y)| Sample { x, y: Some(y) });
        let line = smooth(&samples, false);
        assert_eq!(line.len(), 4 * PIECES as usize + 1);
        assert!(samples.iter().all(|s| line.contains(s)));
        for (pair, part) in samples
            .windows(2)
            .zip(line.windows(PIECES as usize + 1).step_by(12))
        {
            let [a, b] = [pair[0].y, pair[1].y].map(Option::unwrap_or_default);
            assert!(
                part.iter()
                    .all(|s| s.y.is_some_and(|y| y >= a.min(b) && y <= a.max(b)))
            );
            assert!(part.windows(2).all(|p| p[0].x < p[1].x));
        }
    }

    #[test]
    fn spr004_a_gap_stays_a_gap() {
        let at = |x, y| Sample { x, y };
        let samples = [at(0.0, Some(1.0)), at(1.0, None), at(2.0, Some(3.0))];
        assert_eq!(smooth(&samples, false), samples);
        assert_eq!(smooth(&samples, true).len(), 2);
        assert!(smooth(&[], false).is_empty());
    }
}
