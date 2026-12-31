//! Many points, counted in hexagons.

use std::collections::BTreeMap;

use super::{MANY, extent, limit, widened};
use crate::model::base::ModelError;

/// The fewest and the most hexagons side by side.
const ACROSS: [usize; 2] = [4, 60];

/// A hexagon with at least one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HexCell {
    /// Its column and row; every second row is moved by half a column.
    pub at: [usize; 2],
    /// Its middle in the values of the data.
    pub middle: [f64; 2],
    /// How many points it holds.
    pub count: usize,
}

/// Points counted in hexagons that lie side by side without gaps. The same points always give the
/// same counts, whatever size the chart has.
#[derive(Clone, Debug, PartialEq)]
pub struct Hexbin {
    cells: Vec<HexCell>,
    scale: [[f64; 2]; 2],
    step: [f64; 2],
    count: usize,
    left_out: usize,
    most: usize,
}

impl Hexbin {
    /// `points` counted in hexagons, `across` of them side by side. A point with a value that is not
    /// finite is left out and counted.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for fewer than 4 or more than 60 hexagons or for points too far
    /// apart, and [`ModelError::LimitExceeded`].
    pub fn new(points: &[[f64; 2]], across: usize) -> Result<Hexbin, ModelError> {
        limit(points.len(), MANY, "special.many")?;
        if !(ACROSS[0]..=ACROSS[1]).contains(&across) {
            return Err(ModelError::InvalidDomain);
        }
        let good = || {
            let whole = |p: &&[f64; 2]| p.iter().all(|v| v.is_finite());
            points.iter().filter(whole)
        };
        let count = good().count();
        let ends = |i: usize| match extent(good().map(|p| p[i])) {
            Some(ends) => Ok(widened(ends)),
            None if count == 0 => Ok([0.0, 1.0]),
            None => Err(ModelError::InvalidDomain),
        };
        let data = [ends(0)?, ends(1)?];
        // Regular hexagons in a plot half as wide again as it is high.
        let rows = (across as f64 * 2.0 / 3.0 / (3.0_f64.sqrt() / 2.0))
            .round()
            .max(2.0);
        let step = [
            (data[0][1] - data[0][0]) / across as f64,
            (data[1][1] - data[1][0]) / rows,
        ];
        let mut found: BTreeMap<[usize; 2], usize> = BTreeMap::new();
        for p in good() {
            *found.entry(nearest(p, &data, step)).or_default() += 1;
        }
        let cells: Vec<HexCell> = found
            .into_iter()
            .map(|(at, count)| HexCell {
                at,
                middle: middle(at, &data, step),
                count,
            })
            .collect();
        let most = cells.iter().map(|c| c.count).max().unwrap_or(0);
        // Room for the hexagons at the edges.
        let around = |i: usize, by: f64| [data[i][0] - step[i] * by, data[i][1] + step[i] * by];
        Ok(Hexbin {
            cells,
            scale: [around(0, 1.0), around(1, 0.75)],
            step,
            count,
            left_out: points.len() - count,
            most,
        })
    }

    /// The hexagons that hold points, column by column.
    pub fn cells(&self) -> &[HexCell] {
        &self.cells
    }

    /// The ends of both axes.
    pub fn scale(&self) -> [[f64; 2]; 2] {
        self.scale
    }

    /// The width of a hexagon and the distance of two rows.
    pub fn step(&self) -> [f64; 2] {
        self.step
    }

    /// How many points are counted, and how many are left out because a value is not finite.
    pub fn counts(&self) -> [usize; 2] {
        [self.count, self.left_out]
    }

    /// The most points in one hexagon.
    pub fn most(&self) -> usize {
        self.most
    }
}

fn middle([column, row]: [usize; 2], data: &[[f64; 2]; 2], step: [f64; 2]) -> [f64; 2] {
    let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
    [
        data[0][0] + (column as f64 + shift) * step[0],
        data[1][0] + row as f64 * step[1],
    ]
}

/// The hexagon whose middle is nearest, measured in hexagons that are regular.
fn nearest(point: &[f64; 2], data: &[[f64; 2]; 2], step: [f64; 2]) -> [usize; 2] {
    let high = 3.0_f64.sqrt() / 2.0;
    let x = (point[0] - data[0][0]) / step[0];
    let y = (point[1] - data[1][0]) / step[1];
    let row = y.floor().max(0.0);
    let candidates = [row, row + 1.0].map(|row| {
        let shift = if row % 2.0 == 1.0 { 0.5 } else { 0.0 };
        let column = (x - shift).round().max(0.0);
        let away = (x - shift - column).powi(2) + ((y - row) * high).powi(2);
        (away, [column as usize, row as usize])
    });
    if candidates[1].0 < candidates[0].0 {
        candidates[1].1
    } else {
        candidates[0].1
    }
}
