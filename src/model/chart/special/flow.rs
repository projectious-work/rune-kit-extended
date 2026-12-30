//! A direction and a strength at each place, such as wind or a current.

use super::{limit, range};
use std::f64::consts::TAU;

use crate::model::base::ModelError;

/// The most vectors.
const MOST: usize = 10_000;
/// How many cells the picture has along each side, of which each holds at most one line.
const CELLS: usize = 26;
/// How far a line goes in one step, as a share of the picture.
const STEP: f64 = 0.004;
/// The most steps of a line to each side.
const STEPS: usize = 1_000;
/// Lines shorter than this many steps are left out.
const SHORT: usize = 20;

/// Vectors on a grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    x: Vec<f64>,
    y: Vec<f64>,
    vectors: Vec<Option<[f64; 2]>>,
    strongest: f64,
    lines: Vec<Vec<[f64; 2]>>,
}

fn rising(places: &[f64]) -> Result<(), ModelError> {
    if let Some(index) = places.iter().position(|v| !v.is_finite()) {
        return Err(ModelError::NonFinite { index });
    }
    if let Some(index) = places.windows(2).position(|p| p[1] <= p[0]) {
        return Err(ModelError::OutOfOrder { index: index + 1 });
    }
    match places {
        [first, .., last] => range(*first, *last),
        _ => Err(ModelError::InvalidDomain),
    }
}

impl Flow {
    /// The vectors at each crossing of the places along x and y, one row after the other from the
    /// lowest `y` on. A missing vector, and one that is not finite, leaves a hole.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] and [`ModelError::OutOfOrder`] for the places,
    /// [`ModelError::LimitExceeded`] for more than 10,000 vectors, and
    /// [`ModelError::InvalidDomain`] for fewer than two places or another number of vectors.
    pub fn new(
        x: Vec<f64>,
        y: Vec<f64>,
        vectors: Vec<Option<[f64; 2]>>,
    ) -> Result<Flow, ModelError> {
        limit(x.len().saturating_mul(y.len()), MOST, "special.vectors")?;
        rising(&x)?;
        rising(&y)?;
        if vectors.len() != x.len() * y.len() {
            return Err(ModelError::InvalidDomain);
        }
        let strengths = vectors.iter().flatten().map(|&v| Flow::strength(v));
        let strongest = strengths.filter(|s| s.is_finite()).fold(0.0, f64::max);
        let mut flow = Flow {
            x,
            y,
            vectors,
            strongest,
            lines: Vec::new(),
        };
        flow.lines = flow.streamlines();
        Ok(flow)
    }

    /// The vectors that `f` gives on an even grid of `[columns, rows]`.
    ///
    /// # Errors
    ///
    /// As [`Flow::new`].
    pub fn of(
        x: [f64; 2],
        y: [f64; 2],
        [columns, rows]: [usize; 2],
        f: impl Fn(f64, f64) -> [f64; 2],
    ) -> Result<Flow, ModelError> {
        limit(columns.saturating_mul(rows), MOST, "special.vectors")?;
        limit(columns.max(rows), MOST, "special.vectors")?;
        range(x[0], x[1])?;
        range(y[0], y[1])?;
        let places = |[from, to]: [f64; 2], count: usize| -> Vec<f64> {
            let last = count.saturating_sub(1).max(1) as f64;
            let at = |i: usize| from + (to - from) * (i as f64 / last);
            (0..count).map(at).collect()
        };
        let (x, y) = (places(x, columns), places(y, rows));
        let vectors = y.iter().flat_map(|&y| x.iter().map(move |&x| (x, y)));
        let vectors = vectors.map(|(x, y)| Some(f(x, y))).collect();
        Flow::new(x, y, vectors)
    }

    /// The places along x.
    pub fn x(&self) -> &[f64] {
        &self.x
    }

    /// The places along y.
    pub fn y(&self) -> &[f64] {
        &self.y
    }

    /// The vector as the host gave it.
    pub fn given(&self, column: usize, row: usize) -> Option<[f64; 2]> {
        self.vectors
            .get(row * self.x.len() + column)
            .copied()
            .flatten()
    }

    /// The vector, if there is a finite one.
    pub fn vector(&self, column: usize, row: usize) -> Option<[f64; 2]> {
        let vector = self.given(column, row)?;
        Flow::strength(vector).is_finite().then_some(vector)
    }

    /// How strong a vector is.
    pub fn strength([u, v]: [f64; 2]) -> f64 {
        u.hypot(v)
    }

    /// The angle of a vector in degrees from the right against the clock, from 0 to 360; `None` for
    /// one without a length.
    pub fn angle([u, v]: [f64; 2]) -> Option<f64> {
        let turned = v.atan2(u).to_degrees();
        let angle = if turned < 0.0 { turned + 360.0 } else { turned };
        (u != 0.0 || v != 0.0).then_some(if angle >= 360.0 { 0.0 } else { angle })
    }

    /// The largest strength; zero without a vector.
    pub fn strongest(&self) -> f64 {
        self.strongest
    }

    /// Lines that follow the vectors, evenly over the picture: places as shares of its width and,
    /// from the bottom, of its height.
    pub fn lines(&self) -> &[Vec<[f64; 2]>] {
        &self.lines
    }

    /// The vector at a share of the width and height, between its neighbours. `None` beside a hole.
    pub fn between(&self, [across, up]: [f64; 2]) -> Option<[f64; 2]> {
        let find = |places: &[f64], share: f64| {
            let (first, last) = (*places.first()?, *places.last()?);
            let at = first + (last - first) * share;
            if !(0.0..=1.0).contains(&share) {
                return None;
            }
            let low = places
                .partition_point(|&p| p <= at)
                .clamp(1, places.len() - 1)
                - 1;
            let along = (at - places[low]) / (places[low + 1] - places[low]);
            Some((low, along.clamp(0.0, 1.0)))
        };
        let (column, a) = find(&self.x, across)?;
        let (row, b) = find(&self.y, up)?;
        let corners = [
            (self.vector(column, row)?, (1.0 - a) * (1.0 - b)),
            (self.vector(column + 1, row)?, a * (1.0 - b)),
            (self.vector(column, row + 1)?, (1.0 - a) * b),
            (self.vector(column + 1, row + 1)?, a * b),
        ];
        let part = |i: usize| corners.iter().map(|(v, w)| v[i] * w).sum::<f64>();
        Some([part(0), part(1)])
    }

    /// The direction in the picture, of length one.
    fn heading(&self, at: [f64; 2]) -> Option<[f64; 2]> {
        let span = |p: &[f64]| p.last().zip(p.first()).map(|(b, a)| b - a);
        let (wide, high) = (span(&self.x)?, span(&self.y)?);
        let most = self.strongest_nonzero()?;
        let [u, v] = self.between(at)?;
        // First by the strongest, so that no quotient of tiny numbers is lost.
        let to = [u / most / wide, v / most / high];
        let long = to[0].hypot(to[1]);
        (long.is_finite() && long > 0.0).then(|| to.map(|d| d / long))
    }

    fn strongest_nonzero(&self) -> Option<f64> {
        Some(self.strongest()).filter(|&s| s > 0.0)
    }

    /// The way from a place along the vectors, or against them, until it leaves the picture or comes
    /// to a cell in which another line is. `turned` counts how far the line goes round; after one
    /// full turn it would run beside itself.
    fn follow(&self, from: [f64; 2], sign: f64, turned: &mut f64, taken: &[bool]) -> Vec<[f64; 2]> {
        let mut out = vec![from];
        let mut before: Option<[f64; 2]> = None;
        let mut at = from;
        for _ in 0..STEPS {
            let go = |to: [f64; 2], by: f64| [at[0] + sign * by * to[0], at[1] + sign * by * to[1]];
            // Half a step ahead the direction is that of the whole step.
            let Some(first) = self.heading(at) else { break };
            let Some(ahead) = self.heading(go(first, STEP / 2.0)) else {
                break;
            };
            let next = go(ahead, STEP);
            if let Some(b) = before.replace(ahead) {
                let by =
                    (b[0] * ahead[1] - b[1] * ahead[0]).atan2(b[0] * ahead[0] + b[1] * ahead[1]);
                *turned += sign * by;
            }
            if turned.abs() > TAU {
                break;
            }
            if cell(next).is_none_or(|c| taken[c]) {
                break;
            }
            // Around a place without a direction the way would tremble on the spot.
            let back = out.len().checked_sub(8).map(|i| out[i]);
            if back.is_some_and(|b| (next[0] - b[0]).hypot(next[1] - b[1]) < STEP) {
                break;
            }
            out.push(next);
            at = next;
        }
        out
    }

    fn streamlines(&self) -> Vec<Vec<[f64; 2]>> {
        let mut taken = vec![false; CELLS * CELLS];
        let mut lines = Vec::new();
        if self.strongest_nonzero().is_none() {
            return lines;
        }
        for start in 0..CELLS * CELLS {
            // The bits in reverse spread the starts over the picture from the first on.
            let start = spread(start);
            if taken[start] {
                continue;
            }
            let middle = |i: usize| (i as f64 + 0.5) / CELLS as f64;
            let from = [middle(start % CELLS), middle(start / CELLS)];
            let mut turned = 0.0;
            let mut line = self.follow(from, -1.0, &mut turned, &taken);
            line.reverse();
            line.pop();
            line.extend(self.follow(from, 1.0, &mut turned, &taken));
            if line.len() < SHORT {
                continue;
            }
            for &at in &line {
                if let Some(cell) = cell(at) {
                    taken[cell] = true;
                }
            }
            lines.push(line);
        }
        lines
    }
}

/// A permutation of the cells in which neighbours are far apart.
fn spread(i: usize) -> usize {
    // Has no factor in common with the number of cells.
    (i * 419) % (CELLS * CELLS)
}

/// The cell of a place in the picture.
fn cell(at: [f64; 2]) -> Option<usize> {
    let [column, row] = at.map(|v| (v * CELLS as f64).floor());
    let inside = |v: f64| (0.0..CELLS as f64).contains(&v);
    (inside(column) && inside(row)).then_some(row as usize * CELLS + column as usize)
}
