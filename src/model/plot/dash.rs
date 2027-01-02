//! Broken lines: where the dashes or dots of a line are.
//!
//! A pattern that is counted from the first visible point runs along the line whenever the plot
//! moves, because that point is another one then. So the pattern is tied to places of the data
//! instead: at every [`Anchors`] place a dash has its middle, and between two of them the
//! pattern is stretched a little, so that it fits a whole number of times.

use super::primitive::StrokePattern;

/// Places along x that belong to the data: one at `at` and one after each `step`, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Anchors {
    pub(crate) at: f32,
    pub(crate) step: f32,
}

/// The least distance of two anchors, in points; the largest is twice as much. Long enough that
/// the pattern hardly has to stretch.
const APART: f64 = 60.0;

impl Anchors {
    /// The anchors of an axis that is `width` points wide and shows `from` to `to`, which on a
    /// logarithmic axis are logarithms. Their distance is a power of two, so that it stays the
    /// same while the plot moves, and mostly while it zooms.
    pub(crate) fn of([from, to]: [f64; 2], width: f32) -> Option<Anchors> {
        let width = f64::from(width);
        let step = ((to - from) / width * APART).log2().ceil().exp2();
        let first = (from / step).ceil() * step;
        let point = |v: f64| (v / (to - from) * width) as f32;
        let anchors = Anchors {
            at: point(first - from),
            step: point(step),
        };
        (anchors.at.is_finite() && anchors.step.is_finite() && anchors.step >= 1.0)
            .then_some(anchors)
    }

    /// The same, moved by a distance.
    #[cfg(feature = "charts-special-base")]
    pub(crate) fn moved(self, by: f32) -> Anchors {
        Anchors {
            at: self.at + by,
            ..self
        }
    }

    fn number(self, x: f32) -> f32 {
        ((x - self.at) / self.step).floor()
    }
}

/// More marks than this on one part of a line are no pattern any more.
const MOST: f32 = 4_000.0;
/// A part this many times as long as its box goes up and down so densely that dashes along it
/// would be noise; there they are counted along x.
const DENSE: f32 = 3.0;

/// The length of a dash and of the room after it. Dots are round, so theirs is their diameter.
fn lengths(pattern: StrokePattern, width: f32) -> Option<[f32; 2]> {
    match pattern {
        StrokePattern::Solid => None,
        StrokePattern::Dashed => Some([4.0 * width, 2.5 * width]),
        StrokePattern::Dotted => Some([dot(width), 3.0 * width - dot(width)]),
    }
}

/// The diameter of the dots of a line of this width.
pub(crate) fn dot(width: f32) -> f32 {
    1.25 * width
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn between(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The parts of a line between the anchors, each with whether it begins and ends at one.
fn parts(points: &[[f32; 2]], anchors: Option<Anchors>) -> Vec<(Vec<[f32; 2]>, [bool; 2])> {
    let mut out = Vec::new();
    let mut part: Vec<[f32; 2]> = points.first().copied().into_iter().collect();
    let mut begins = false;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if let Some(anchors) = anchors.filter(|_| a[0] != b[0]) {
            let (from, to) = (anchors.number(a[0]), anchors.number(b[0]));
            // Lines are cut close to the plot, so there are only a few.
            let count = (to - from).abs().min(MOST) as usize;
            for i in 0..count {
                let number = if to > from {
                    from + 1.0 + i as f32
                } else {
                    from - i as f32
                };
                let x = anchors.at + number * anchors.step;
                let t = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                let at = between(a, b, t);
                part.push(at);
                out.push((std::mem::replace(&mut part, vec![at]), [begins, true]));
                begins = true;
            }
        }
        part.push(b);
    }
    out.push((part, [begins, false]));
    out
}

/// How far along its pattern each corner of a part is.
fn along(part: &[[f32; 2]]) -> Vec<f32> {
    let run = |far: &dyn Fn([f32; 2], [f32; 2]) -> f32| -> Vec<f32> {
        let mut sum = 0.0;
        let next = part.windows(2).map(|p| {
            sum += far(p[0], p[1]);
            sum
        });
        std::iter::once(0.0).chain(next).collect()
    };
    let exact = run(&far);
    let length = exact.last().copied().unwrap_or(0.0);
    let reach = |i: usize| {
        let (low, high) = part
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), p| {
                (l.min(p[i]), h.max(p[i]))
            });
        high - low
    };
    let forward = part.windows(2).all(|p| p[1][0] >= p[0][0]);
    if forward && reach(0) > 0.0 && length > DENSE * (reach(0) + reach(1)) {
        run(&|a, b| b[0] - a[0])
    } else {
        exact
    }
}

/// Where the marks of a part of this length are, from and to.
fn marks(length: f32, [on, off]: [f32; 2], ends: [bool; 2]) -> Vec<[f32; 2]> {
    let period = on + off;
    if length <= 0.0 || length > MOST * period {
        return vec![[0.0, length]];
    }
    if ends == [false, false] {
        // A line of its own begins and ends with a whole mark.
        // One mark alone would look like a solid line, so a short one, as in a legend, has two.
        let least = if length > period { 2.0 } else { 1.0 };
        let count = ((length + off) / period).round().max(least);
        let by = length / (count * period - off);
        return (0..count as usize)
            .map(|k| k as f32 * period * by)
            .map(|from| [from, from + on * by])
            .collect();
    }
    // Between anchors the marks have their middle at the ends. A part that ends with the line has
    // no need to fit.
    let count = (length / period).round().max(1.0);
    let by = if ends == [true, true] {
        length / (count * period)
    } else {
        1.0
    };
    let (period, half) = (period * by, on * by / 2.0);
    let whole = (length / period + 0.5).ceil() as usize;
    let middles = (0..=whole).map(|k| k as f32 * period);
    middles
        .map(|m| if ends[0] { m } else { length - m })
        .map(|m| [(m - half).max(0.0), (m + half).min(length)])
        .filter(|[from, to]| to > from)
        .collect()
}

/// The marks of a broken line through `points`: a line for each dash, one point for each dot, and
/// the line itself where the pattern is solid.
pub(crate) fn broken(
    points: &[[f32; 2]],
    width: f32,
    pattern: StrokePattern,
    anchors: Option<Anchors>,
) -> Vec<Vec<[f32; 2]>> {
    let Some(lengths) = lengths(pattern, width).filter(|_| points.len() > 1) else {
        return vec![points.to_vec()];
    };
    let closed = points.first() == points.last();
    let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
    for (part, ends) in parts(points, anchors) {
        // The two ends of a closed line are one place.
        let ends = if closed && ends == [false, false] {
            [true, true]
        } else {
            ends
        };
        let along = along(&part);
        let length = along.last().copied().unwrap_or(0.0);
        let mut marks = marks(length, lengths, ends);
        marks.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let place = |at: f32| {
            let next = along.partition_point(|&l| l < at).clamp(1, part.len() - 1);
            let (from, to) = (along[next - 1], along[next]);
            let t = if to > from {
                (at - from) / (to - from)
            } else {
                1.0
            };
            between(part[next - 1], part[next], t.clamp(0.0, 1.0))
        };
        for [from, to] in marks {
            if pattern == StrokePattern::Dotted {
                // A half mark at an anchor has its middle there.
                let at = match (from <= 0.0 && ends[0], to >= length && ends[1]) {
                    (true, _) => part[0],
                    (_, true) => place(length),
                    _ => place(f32::midpoint(from, to)),
                };
                if out.last().is_none_or(|l| l[..] != [at]) {
                    out.push(vec![at]);
                }
                continue;
            }
            let inside = part
                .iter()
                .zip(&along)
                .filter(|(_, l)| (from..=to).contains(*l))
                .map(|(p, _)| *p);
            let mut dash = vec![place(from)];
            dash.extend(inside);
            dash.push(place(to));
            dash.dedup();
            // The two halves around an anchor are one dash.
            match out.last_mut() {
                Some(before) if from <= 0.0 && before.last() == dash.first() => {
                    before.extend(dash.into_iter().skip(1));
                }
                _ => out.push(dash),
            }
        }
    }
    if pattern == StrokePattern::Dashed {
        // What is left of a dash at the end of the line may be so short that it looks like dirt.
        let long = |l: &Vec<[f32; 2]>| l.windows(2).map(|p| far(p[0], p[1])).sum::<f32>();
        let lone = out.len() < 3;
        out.retain(|l| l.len() > 1 && (lone || long(l) >= width));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: f32 = 1.5;

    /// A course over the data from 0 to 400, as a plot shows it that begins at `from`.
    fn seen(from: f64, value: &dyn Fn(f64) -> f64, pattern: StrokePattern) -> Vec<Vec<[f32; 2]>> {
        let anchors = Anchors::of([from, from + 300.0], 300.0);
        let points: Vec<[f32; 2]> = (0..=400)
            .map(|x| [(f64::from(x) - from) as f32, value(f64::from(x)) as f32])
            .collect();
        broken(&points, WIDTH, pattern, anchors)
    }

    fn middle(dash: &[[f32; 2]]) -> f32 {
        f32::midpoint(dash[0][0], dash[dash.len() - 1][0])
    }

    #[test]
    fn ple048_marks_stay_at_their_data_while_the_plot_moves() {
        for pattern in [StrokePattern::Dashed, StrokePattern::Dotted] {
            for value in [
                (|x| 50.0 + 40.0 * (x / 30.0).sin()) as fn(f64) -> f64,
                |x| x / 2.0,
                |x| if x as i64 % 2 == 0 { 0.0 } else { 90.0 },
            ] {
                let still = seen(0.0, &value, pattern);
                for from in [0.25, 3.0, 17.4, 77.0] {
                    let moved = seen(from, &value, pattern);
                    assert_eq!(still.len(), moved.len());
                    for (a, b) in still.iter().zip(&moved) {
                        let by = middle(a) - middle(b) - from as f32;
                        assert!(by.abs() < 0.05, "{pattern:?} moved by {by}");
                    }
                }
            }
        }
    }

    #[test]
    fn ple048_marks_are_alike_and_evenly_apart() {
        let line = seen(0.0, &|_| 10.0, StrokePattern::Dashed);
        let inner = &line[1..line.len() - 1];
        for pair in inner.windows(2) {
            let period = middle(&pair[1]) - middle(&pair[0]);
            assert!((period - 9.75).abs() < 1.0, "{period}");
        }
    }

    #[test]
    fn ple048_a_line_of_its_own_begins_and_ends_with_a_whole_mark() {
        let line = [[0.0, 5.0], [16.0, 5.0]];
        let dashes = broken(&line, 2.0, StrokePattern::Dashed, None);
        assert_eq!(dashes.len(), 2);
        assert_eq!(dashes[0][0], line[0]);
        assert!((dashes[1][1][0] - 16.0).abs() < 1e-3);
        let long = |d: &[[f32; 2]]| d[1][0] - d[0][0];
        assert!((long(&dashes[0]) - long(&dashes[1])).abs() < 1e-3);
    }

    #[test]
    fn ple048_corners_stay_in_their_dash() {
        let line = [[0.0, 0.0], [3.0, 0.0], [3.0, 40.0]];
        let dashes = broken(&line, 1.5, StrokePattern::Dashed, None);
        assert!(dashes[0].contains(&[3.0, 0.0]));
    }

    #[test]
    fn ple048_odd_lines_do_not_stop_it() {
        for line in [
            vec![],
            vec![[1.0, 1.0]],
            vec![[1.0, 1.0]; 3],
            vec![[0.0, 0.0], [1e9, 0.0]],
            vec![[-1e6, 0.0], [1e6, 1e6]],
        ] {
            for pattern in [StrokePattern::Dashed, StrokePattern::Dotted] {
                let anchors = Anchors::of([0.0, 1.0], 100.0);
                assert!(broken(&line, 1.0, pattern, anchors).len() < 400_000);
            }
        }
        assert_eq!(Anchors::of([0.0, 0.0], 100.0), None);
        assert_eq!(Anchors::of([0.0, 1.0], 0.0), None);
    }
}
