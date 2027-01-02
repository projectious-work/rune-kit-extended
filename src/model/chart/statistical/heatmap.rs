//! The cells of a heatmap (`STA-030` to `STA-032`).

use std::sync::Arc;

use super::{BINS, CELLS, Reading, bin_of, check_edges, limit};
use crate::model::base::{Id, ModelError};

/// One axis of a heatmap.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum HeatAxis {
    /// Named categories.
    Categories(Arc<[String]>),
    /// The edges of bins, strictly increasing.
    Edges(Arc<[f64]>),
}

impl HeatAxis {
    /// The number of categories or bins.
    pub fn len(&self) -> usize {
        match self {
            HeatAxis::Categories(names) => names.len(),
            HeatAxis::Edges(edges) => edges.len().saturating_sub(1),
        }
    }

    /// Whether the axis has no category or bin.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn check(&self) -> Result<(), ModelError> {
        match self {
            HeatAxis::Categories(names) => limit(names.len(), BINS, "statistical.bins"),
            HeatAxis::Edges(edges) => check_edges(edges),
        }
    }

    fn bin(&self, value: f64) -> Option<usize> {
        match self {
            HeatAxis::Categories(_) => None,
            HeatAxis::Edges(edges) => bin_of(edges, value),
        }
    }
}

/// The value of one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeatCell {
    /// The position on the column axis.
    pub column: usize,
    /// The position on the row axis.
    pub row: usize,
    /// Its value; `None` is missing.
    pub value: Option<f64>,
}

/// Where the values of a heatmap come from.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum HeatData {
    /// A value for each cell; a cell not listed is missing.
    Values(Arc<[HeatCell]>),
    /// Points on two binned axes, as (column value, row value), counted for each cell.
    Points(Arc<[Option<(f64, f64)>]>),
}

/// How values become colors.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ColorScale {
    /// From the smallest value to the largest.
    Sequential,
    /// Two colors away from `middle`, reaching equally far to both sides.
    Diverging {
        /// The value of the neutral color.
        middle: f64,
    },
}

/// A heatmap: two axes, the values of their cells and the color scale.
#[derive(Clone, Debug)]
pub struct Heatmap {
    /// The horizontal axis.
    pub columns: HeatAxis,
    /// The vertical axis. The first category is at the top, the first bin at the bottom.
    pub rows: HeatAxis,
    /// The values.
    pub data: HeatData,
    /// The color scale.
    pub scale: ColorScale,
}

/// The cells of a heatmap and what they leave out.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatFigures {
    /// The number of columns.
    pub columns: usize,
    /// The number of rows.
    pub rows: usize,
    /// Row by row, the cell of each column.
    pub cells: Vec<Reading>,
    /// Cells without a value.
    pub missing: usize,
    /// Cells whose value is not finite.
    pub not_finite: usize,
    /// Points that are missing.
    pub points_missing: usize,
    /// Points with a coordinate that is not finite.
    pub points_not_finite: usize,
    /// Points outside the edges.
    pub outside: usize,
    /// The smallest and largest value of the cells.
    pub range: Option<(f64, f64)>,
    /// The first cell with the smallest value, as a position in `cells`.
    pub smallest: Option<usize>,
    /// The first cell with the largest value.
    pub largest: Option<usize>,
}

impl HeatFigures {
    /// The share of the color scale at `value`: 0 to 1; with a middle, 0.5 is the middle.
    pub fn share(&self, scale: ColorScale, value: f64) -> f64 {
        let (low, high) = self.ends(scale).unwrap_or((value, value));
        // Halved before the difference, which could else be beyond all numbers.
        let width = high / 2.0 - low / 2.0;
        if width > 0.0 {
            ((value / 2.0 - low / 2.0) / width).clamp(0.0, 1.0)
        } else {
            0.5
        }
    }

    /// The values at both ends of the color scale.
    pub fn ends(&self, scale: ColorScale) -> Option<(f64, f64)> {
        let (low, high) = self.range?;
        Some(match scale {
            ColorScale::Sequential => (low, high),
            ColorScale::Diverging { middle } => {
                let reach = (high - middle).abs().max((low - middle).abs());
                (middle - reach, middle + reach)
            }
        })
    }
}

/// The cells of listed values.
fn listed(cells: &[HeatCell], figures: &mut HeatFigures) -> Result<(), ModelError> {
    let mut given = vec![false; figures.cells.len()];
    for cell in cells {
        if cell.column >= figures.columns || cell.row >= figures.rows {
            return Err(ModelError::InvalidDomain);
        }
        let at = cell.row * figures.columns + cell.column;
        if std::mem::replace(&mut given[at], true) {
            let id = Id::new(format!("{},{}", cell.column, cell.row));
            return Err(ModelError::DuplicateId { id });
        }
        figures.cells[at] = Reading::of(cell.value);
    }
    Ok(())
}

/// The cells of counted points: every cell has a count, and zero is a value.
fn counted(map: &Heatmap, points: &[Option<(f64, f64)>], figures: &mut HeatFigures) {
    let mut counts = vec![0_usize; figures.cells.len()];
    for point in points {
        match point {
            None => figures.points_missing += 1,
            Some((x, y)) if !(x.is_finite() && y.is_finite()) => figures.points_not_finite += 1,
            Some((x, y)) => match (map.columns.bin(*x), map.rows.bin(*y)) {
                (Some(column), Some(row)) => counts[row * figures.columns + column] += 1,
                _ => figures.outside += 1,
            },
        }
    }
    figures.cells = counts
        .into_iter()
        .map(|c| Reading::Value(c as f64))
        .collect();
}

fn extremes(figures: &mut HeatFigures) {
    for (at, cell) in figures.cells.iter().enumerate() {
        match *cell {
            Reading::Missing => figures.missing += 1,
            Reading::NotFinite => figures.not_finite += 1,
            Reading::Value(v) => {
                let (low, high) = figures.range.unwrap_or((v, v));
                if figures.smallest.is_none() || v < low {
                    figures.smallest = Some(at);
                }
                if figures.largest.is_none() || v > high {
                    figures.largest = Some(at);
                }
                figures.range = Some((low.min(v), high.max(v)));
            }
        }
    }
}

pub(super) fn figures(map: &Heatmap) -> Result<HeatFigures, ModelError> {
    map.columns.check()?;
    map.rows.check()?;
    if let ColorScale::Diverging { middle } = map.scale
        && !middle.is_finite()
    {
        return Err(ModelError::InvalidDomain);
    }
    let (columns, rows) = (map.columns.len(), map.rows.len());
    limit(columns.saturating_mul(rows), CELLS, "statistical.cells")?;
    let mut figures = HeatFigures {
        columns,
        rows,
        cells: vec![Reading::Missing; columns * rows],
        missing: 0,
        not_finite: 0,
        points_missing: 0,
        points_not_finite: 0,
        outside: 0,
        range: None,
        smallest: None,
        largest: None,
    };
    match &map.data {
        HeatData::Values(cells) => listed(cells, &mut figures)?,
        HeatData::Points(points) => {
            let binned = |a: &HeatAxis| matches!(a, HeatAxis::Edges(_));
            if !(binned(&map.columns) && binned(&map.rows)) {
                return Err(ModelError::InvalidDomain);
            }
            counted(map, points, &mut figures);
        }
    }
    extremes(&mut figures);
    Ok(figures)
}
