//! Axes as in a school book: arrows that cross at zero, with short strokes and numbers.

use crate::model::base::ModelError;

/// The least room between two numbers of an axis, in points.
const ROOM: f64 = 40.0;

/// Two axes for a [`Figure`](super::Figure).
#[derive(Clone, Debug, PartialEq)]
pub struct SchoolAxes {
    ranges: [[f64; 2]; 2],
    names: [String; 2],
    grid: bool,
}

impl SchoolAxes {
    /// Axes over these ranges of x and y, named x and y.
    pub fn new(x: [f64; 2], y: [f64; 2]) -> SchoolAxes {
        SchoolAxes {
            ranges: [x, y],
            names: ["x".to_owned(), "y".to_owned()],
            grid: false,
        }
    }

    /// The names at the arrows.
    #[must_use]
    pub fn names(mut self, x: impl Into<String>, y: impl Into<String>) -> SchoolAxes {
        self.names = [x.into(), y.into()];
        self
    }

    /// Squares behind the figure, one line for each number.
    #[must_use]
    pub fn grid(mut self) -> SchoolAxes {
        self.grid = true;
        self
    }

    pub(super) fn check(&self) -> Result<(), ModelError> {
        let good = |[from, to]: &[f64; 2]| from.is_finite() && to.is_finite() && from < to;
        if self.ranges.iter().all(good) {
            Ok(())
        } else {
            Err(ModelError::InvalidDomain)
        }
    }

    pub(super) fn corners(&self) -> [[f64; 2]; 2] {
        let [x, y] = self.ranges;
        [[x[0], y[0]], [x[1], y[1]]]
    }

    pub(crate) fn ranges(&self) -> [[f64; 2]; 2] {
        self.ranges
    }

    pub(crate) fn shown_names(&self) -> [&str; 2] {
        [&self.names[0], &self.names[1]]
    }

    pub(crate) fn has_grid(&self) -> bool {
        self.grid
    }

    /// Where the axes cross: at zero, or at the end of a range that is nearest to it.
    pub(crate) fn origin(&self) -> [f64; 2] {
        self.ranges.map(|[from, to]| 0f64.clamp(from, to))
    }

    /// The numbers of one axis and how many digits they have after the point. `unit` is the length
    /// of 1 in points.
    pub(crate) fn numbers(&self, side: usize, unit: f32) -> (Vec<f64>, usize) {
        let [from, to] = self.ranges[side];
        let least = ROOM / f64::from(unit);
        let power = least.log10().floor();
        let steps = [1.0, 2.0, 5.0, 10.0].map(|s| s * 10f64.powf(power));
        let step = steps.into_iter().find(|s| *s >= least * (1.0 - 1e-9));
        let step = step.unwrap_or(steps[3]);
        // A figure is at most 40,000 points wide, so there are few of them.
        let (first, last) = ((from / step - 1e-9).ceil(), (to / step + 1e-9).floor());
        let count = (last - first).max(-1.0) as usize + 1;
        let numbers = (0..count).map(|n| (first + n as f64) * step).collect();
        let digits = (-(step * (1.0 + 1e-9)).log10().floor()).max(0.0) as usize;
        (numbers, digits)
    }

    /// The parts of a curve inside the axes.
    pub(crate) fn clip(&self, values: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
        let mut parts: Vec<Vec<[f64; 2]>> = Vec::new();
        let mut open = false;
        for pair in values.windows(2) {
            let Some(([a, b], whole)) = self.inside([pair[0], pair[1]]) else {
                open = false;
                continue;
            };
            match parts.last_mut() {
                Some(part) if open => part.push(b),
                _ => parts.push(vec![a, b]),
            }
            open = whole;
        }
        parts
    }

    /// The part of a line inside the axes, and whether its end is.
    fn inside(&self, [a, b]: [[f64; 2]; 2]) -> Option<([[f64; 2]; 2], bool)> {
        if !a.iter().chain(&b).all(|v| v.is_finite()) {
            return None;
        }
        let (mut from, mut to) = (0f64, 1f64);
        for side in 0..2 {
            let [low, high] = self.ranges[side];
            let way = b[side] - a[side];
            if way == 0.0 {
                if a[side] < low || a[side] > high {
                    return None;
                }
                continue;
            }
            let (one, two) = ((low - a[side]) / way, (high - a[side]) / way);
            from = from.max(one.min(two));
            to = to.min(one.max(two));
        }
        let at = |t: f64| [0, 1].map(|s| a[s] + (b[s] - a[s]) * t);
        (from < to).then(|| ([at(from), if to < 1.0 { at(to) } else { b }], to >= 1.0))
    }
}
