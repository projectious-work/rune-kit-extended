//! The transform step: which items of a layer the viewport shows, reduced where a line has more
//! samples than the screen has pixels (`RTR-026`, `RTR-030`).

use super::layer::Data;
use super::marks::{BodyWidth, candle_reach};
use super::project::Projection;
use super::reduce::reduce_line;
use super::types::{Candle, IntervalItem, Sample};

/// The result of the step, as indices into the layer's data.
#[derive(Clone, Debug)]
pub(super) enum Selection {
    /// The runs of a line between its gaps.
    Runs(Vec<Vec<usize>>),
    /// Items in the order of the data.
    Items(Vec<usize>),
}

impl Default for Selection {
    fn default() -> Selection {
        Selection::Items(Vec::new())
    }
}

pub(super) fn select(data: &Data, body: BodyWidth, p: &Projection) -> Selection {
    if p.is_empty() {
        return Selection::default();
    }
    match data {
        Data::Line(samples) => Selection::Runs(runs(samples, p)),
        Data::Scatter(samples) => Selection::Items(where_index(samples, |s| {
            s.y.is_some_and(|y| p.view.x.contains(s.x) && p.view.y.contains(y))
        })),
        Data::Bars(samples, width) => Selection::Items(where_index(samples, |s| {
            s.y.is_some_and(|y| {
                p.view.x.meets(s.x - width / 2.0, s.x + width / 2.0)
                    && p.view.y.meets(y.min(0.0), y.max(0.0))
            })
        })),
        Data::Candles(candles) => Selection::Items(visible_candles(candles, body, p)),
        Data::Intervals(items) => {
            Selection::Items(where_index(items, |item| interval_visible(item, p)))
        }
    }
}

fn where_index<T>(items: &[T], keep: impl Fn(&T) -> bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter_map(|(i, v)| keep(v).then_some(i))
        .collect()
}

fn interval_visible(item: &IntervalItem, p: &Projection) -> bool {
    let (start, end) = (item.span.start_ms as f64, item.span.end_ms as f64);
    let in_time = if item.span.start_ms == item.span.end_ms {
        p.view.x.contains(start)
    } else {
        // The span excludes its end.
        start < p.view.x.end() && end > p.view.x.start()
    };
    in_time && p.row(item.row).is_some()
}

fn visible_candles(candles: &[Candle], body: BodyWidth, p: &Projection) -> Vec<usize> {
    let reach = candle_reach(body, p);
    let first = candles.partition_point(|c| (c.t_ms as f64) < p.view.x.start() - reach);
    candles[first..]
        .iter()
        .take_while(|c| (c.t_ms as f64) <= p.view.x.end() + reach)
        .enumerate()
        .filter(|(_, c)| p.view.y.meets(c.low, c.high))
        .map(|(i, _)| first + i)
        .collect()
}

/// The reduced samples of the window, and the neighbour beyond each edge that the line runs to,
/// split where samples are missing.
fn runs(samples: &[Sample], p: &Projection) -> Vec<Vec<usize>> {
    let window = p.view.x;
    let low = samples.partition_point(|s| s.x < window.start());
    let high = samples.partition_point(|s| s.x <= window.end());
    let present = |i: usize| samples.get(i).is_some_and(|s| s.y.is_some());
    let columns = (f64::from(p.width) * f64::from(p.scale)).ceil() as u32;

    let mut kept = Vec::new();
    // An edge sample counts only if no gap separates it from the window's samples.
    if low > 0 && present(low - 1) && (low == samples.len() || present(low)) {
        kept.push(low - 1);
    }
    let inside = reduce_line(&samples[low..high], window, columns);
    kept.extend(inside.into_iter().map(|i| low + i));
    if present(high) && (high == 0 || present(high - 1)) {
        kept.push(high);
    }

    let mut runs: Vec<Vec<usize>> = Vec::new();
    let mut before: Option<usize> = None;
    for index in kept.into_iter().filter(|&i| present(i)) {
        let joined = before.is_some_and(|b| samples[b + 1..index].iter().all(|s| s.y.is_some()));
        match runs.last_mut() {
            Some(run) if joined => run.push(index),
            _ => runs.push(vec![index]),
        }
        before = Some(index);
    }
    runs
}
