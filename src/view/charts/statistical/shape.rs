//! Where each item of a statistical chart stands, in values of the axes.

use std::sync::Arc;

use crate::model::chart::{
    BESIDE, Figures, HeatAxis, HeatData, Heatmap, StatData, StatSpec, WaterfallKind, bin_of, wider,
};
use crate::model::plot::{Axis, Viewport, Window};

/// The room above and below the values, as a part of their height: a value above the tallest bar
/// needs a line.
const HEADROOM: f64 = 0.1;

/// What the axes of a chart show.
#[derive(Clone, Debug)]
pub(super) struct Frame {
    pub(super) axes: (Axis, Axis),
    /// The viewport that shows everything.
    pub(super) home: Viewport,
    /// The names of the categories of each axis; empty for an axis of numbers.
    pub(super) x_names: Arc<[String]>,
    pub(super) y_names: Arc<[String]>,
    /// Which of the steps or categories with its name each one is, in the order given.
    #[cfg(feature = "marks")]
    pub(super) nth: Arc<[usize]>,
}

/// How many before each name are the same.
#[cfg(feature = "marks")]
fn nth<'a>(names: impl Iterator<Item = &'a String>) -> Vec<usize> {
    let mut seen = std::collections::HashMap::new();
    let count = |name| {
        let all: &mut usize = seen.entry(name).or_default();
        *all += 1;
        *all - 1
    };
    names.map(count).collect()
}

/// The same for the items of a chart in the order in which it shows them.
#[cfg(feature = "marks")]
fn nth_of(spec: &StatSpec, figures: &Figures) -> Arc<[usize]> {
    match (spec.data(), figures) {
        (StatData::Waterfall(steps), _) => nth(steps.iter().map(|s| &s.title)).into(),
        (StatData::Pareto(items), Figures::Pareto(p)) => {
            let given = nth(items.iter().map(|i| &i.title));
            let sorted = p.bars.iter().map(|b| b.item);
            let order = sorted.chain(p.left_out.iter().map(|l| l.0));
            order.map(|i| given[i]).collect()
        }
        _ => Arc::from([]),
    }
}

/// The number of items: bins, groups, cells, steps or categories.
pub(super) fn count(figures: &Figures) -> usize {
    match figures {
        Figures::Histogram(h) => h.counts.len(),
        Figures::Boxes(groups) => groups.len(),
        Figures::Heatmap(h) => h.cells.len(),
        Figures::Waterfall(w) => w.bars.len(),
        Figures::Pareto(p) => p.bars.len() + p.left_out.len(),
    }
}

/// The window from `low` to `high` with room around it; `zero` stays an edge where the values do
/// not cross it.
fn values(low: f64, high: f64, zero: bool) -> Option<Window> {
    let (low, high) = if zero {
        (low.min(0.0), high.max(0.0))
    } else {
        (low, high)
    };
    // Zeros only stand on the lower edge; other values that are as one are in the middle.
    let range = if zero && low == 0.0 && high == 0.0 {
        Window::new(0.0, 1.0).ok()?
    } else {
        Window::readable(Axis::Linear, low, high)?
    };
    let (mut low, mut high) = (range.start(), range.end());
    let pad = (high - low) * HEADROOM;
    if !(zero && low == 0.0) {
        low -= pad;
    }
    if !(zero && high == 0.0) {
        high += pad;
    }
    // At the end of the numbers there is only the room that is left.
    Window::new(low.max(-f64::MAX), high.min(f64::MAX)).ok()
}

fn bands(count: usize) -> Option<Window> {
    Window::new(0.0, count.max(1) as f64).ok()
}

/// The range of the edges, or of the categories.
fn heat_axis(axis: &HeatAxis) -> (Axis, Option<Window>) {
    match axis {
        HeatAxis::Categories(names) => (Axis::Band, bands(names.len())),
        HeatAxis::Edges(edges) => {
            let ends = edges.first().zip(edges.last());
            (
                Axis::Linear,
                ends.and_then(|(&a, &b)| Window::readable(Axis::Linear, a, b)),
            )
        }
    }
}

fn names(axis: &HeatAxis) -> Arc<[String]> {
    match axis {
        HeatAxis::Categories(names) => Arc::clone(names),
        HeatAxis::Edges(_) => Arc::from([]),
    }
}

/// The range of the values of a chart with a linear value axis.
fn reach(figures: &Figures) -> Option<(f64, f64)> {
    let all: Vec<f64> = match figures {
        Figures::Histogram(h) => h.counts.iter().map(|&c| c as f64).collect(),
        Figures::Boxes(groups) => groups
            .iter()
            .filter_map(|g| Some((g, g.spread?)))
            .flat_map(|(g, s)| {
                let ends = [g.outliers.first(), g.outliers.last()];
                [s.low, s.q1, s.q3, s.high]
                    .into_iter()
                    .chain(ends.into_iter().flatten().copied())
            })
            .collect(),
        Figures::Waterfall(w) => w.bars.iter().flat_map(|b| [b.from, b.to]).collect(),
        Figures::Pareto(p) => vec![p.total],
        Figures::Heatmap(_) => Vec::new(),
    };
    let first = *all.first()?;
    Some(
        all.iter()
            .fold((first, first), |(a, b), &v| (a.min(v), b.max(v))),
    )
}

/// The axes of a chart; `None` for values too far apart for one window.
pub(super) fn frame(spec: &StatSpec, figures: &Figures) -> Option<Frame> {
    let empty: Arc<[String]> = Arc::from([]);
    if let StatData::Heatmap(Heatmap { columns, rows, .. }) = spec.data() {
        let ((x_axis, x), (y_axis, y)) = (heat_axis(columns), heat_axis(rows));
        return Some(Frame {
            axes: (x_axis, y_axis),
            home: Viewport { x: x?, y: y? },
            x_names: names(columns),
            y_names: names(rows),
            #[cfg(feature = "marks")]
            nth: nth_of(spec, figures),
        });
    }
    let x_names: Arc<[String]> = match (spec.data(), figures) {
        (StatData::Boxes(groups), _) => groups.iter().map(|g| g.title.clone()).collect(),
        (StatData::Waterfall(steps), _) => steps.iter().map(|s| s.title.clone()).collect(),
        (StatData::Pareto(items), Figures::Pareto(p)) => {
            let sorted = p.bars.iter().map(|b| b.item);
            let order = sorted.chain(p.left_out.iter().map(|l| l.0));
            order.map(|i| items[i].title.clone()).collect()
        }
        _ => Arc::clone(&empty),
    };
    let (x_axis, x) = match figures {
        Figures::Histogram(h) => {
            let ends = h.edges.first().zip(h.edges.last());
            let window = ends.and_then(|(&a, &b)| {
                let (low, high) = wider(Axis::Linear, (a, b), BESIDE);
                Window::readable(Axis::Linear, low, high)
            });
            (Axis::Linear, window.or_else(|| Window::new(0.0, 1.0).ok()))
        }
        _ => (Axis::Band, bands(count(figures))),
    };
    let zero = !matches!(figures, Figures::Boxes(_));
    let (low, high) = reach(figures).unwrap_or((0.0, 1.0));
    Some(Frame {
        axes: (x_axis, Axis::Linear),
        home: Viewport {
            x: x?,
            y: values(low, high, zero)?,
        },
        x_names,
        y_names: empty,
        #[cfg(feature = "marks")]
        nth: nth_of(spec, figures),
    })
}

/// The column and row of the cell at `at`.
pub(super) fn cell_of(at: usize, columns: usize) -> (usize, usize) {
    (at % columns.max(1), at / columns.max(1))
}

fn map_of(spec: &StatSpec) -> Option<&Heatmap> {
    match spec.data() {
        StatData::Heatmap(map) => Some(map),
        _ => None,
    }
}

/// The values that place `index` covers along a heatmap axis; `flipped` puts the first category
/// at the far end (`STA-034`).
pub(super) fn span(axis: &HeatAxis, index: usize, flipped: bool) -> [f64; 2] {
    match axis {
        HeatAxis::Edges(edges) => [edges[index], edges[index + 1]],
        HeatAxis::Categories(names) => {
            let at = if flipped {
                names.len() - 1 - index
            } else {
                index
            };
            [at as f64, at as f64 + 1.0]
        }
    }
}

/// The box of the item at `at` as `[left, right, bottom, top]`; items without a height of their
/// own take the whole height of `view`.
pub(super) fn bounds(
    spec: &StatSpec,
    figures: &Figures,
    view: Viewport,
    at: usize,
) -> Option<[f64; 4]> {
    if at >= count(figures) {
        return None;
    }
    let band = [at as f64, at as f64 + 1.0];
    let whole = [view.y.start(), view.y.end()];
    let between = |a: f64, b: f64| [a.min(b), a.max(b)];
    let (x, y) = match figures {
        Figures::Histogram(h) => (
            [h.edges[at], h.edges[at + 1]],
            between(0.0, h.counts[at] as f64),
        ),
        Figures::Boxes(groups) => {
            let group = &groups[at];
            let y = group.spread.map_or(whole, |s| {
                let low = group.outliers.first().map_or(s.low, |&v| v.min(s.low));
                let high = group.outliers.last().map_or(s.high, |&v| v.max(s.high));
                [low, high]
            });
            (band, y)
        }
        Figures::Heatmap(h) => {
            let map = map_of(spec)?;
            let (column, row) = cell_of(at, h.columns);
            (
                span(&map.columns, column, false),
                span(&map.rows, row, true),
            )
        }
        Figures::Waterfall(w) => (band, between(w.bars[at].from, w.bars[at].to)),
        Figures::Pareto(p) => (band, p.bars.get(at).map_or(whole, |b| [0.0, b.value])),
    };
    Some([x[0], x[1], y[0], y[1]])
}

fn place_on(axis: &HeatAxis, value: f64, flipped: bool) -> Option<usize> {
    match axis {
        HeatAxis::Edges(edges) => bin_of(edges, value),
        HeatAxis::Categories(names) => {
            let at = (value >= 0.0 && value < names.len() as f64).then_some(value as usize)?;
            Some(if flipped { names.len() - 1 - at } else { at })
        }
    }
}

/// The item under the values `x` and `y`: in a heatmap the cell, elsewhere the item of that
/// column, whatever its height.
pub(super) fn item_at(spec: &StatSpec, figures: &Figures, x: f64, y: f64) -> Option<usize> {
    match figures {
        Figures::Histogram(h) => bin_of(&h.edges, x),
        Figures::Heatmap(h) => {
            let map = map_of(spec)?;
            let column = place_on(&map.columns, x, false)?;
            let row = place_on(&map.rows, y, true)?;
            Some(row * h.columns + column)
        }
        _ => (x >= 0.0 && x < count(figures) as f64).then_some(x as usize),
    }
}

/// Whether the cells hold counted points.
pub(super) fn counted(spec: &StatSpec) -> bool {
    map_of(spec).is_some_and(|m| matches!(m.data, HeatData::Points(_)))
}

/// What the step at `at` of a waterfall is.
pub(super) fn step_kind(spec: &StatSpec, at: usize) -> Option<WaterfallKind> {
    match spec.data() {
        StatData::Waterfall(steps) => steps.get(at).map(|s| s.kind),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn sta001_a_window_for_nearly_equal_values_of_any_size() {
        for v in [0.3_f64, 100.1, 1234.1, 1e17, -1e17, f64::MAX / 2.0] {
            let next = f64::from_bits(v.abs().to_bits() + 1).copysign(v);
            let (low, high) = (v.min(next), v.max(next));
            for zero in [false, true] {
                let window = values(low, high, zero);
                let window = window.unwrap_or_else(|| panic!("{v:e} {zero}"));
                assert!(window.start() <= low && high <= window.end(), "{window:?}");
            }
        }
    }
}
