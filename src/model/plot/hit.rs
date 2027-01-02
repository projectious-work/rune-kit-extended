//! The hit test (`hit`): which item is at a point. It reads the data, never the reduced form, so
//! a hit carries original values (`RKA-033`).

use super::layer::{Data, Layer};
use super::marks::{BodyWidth, IntervalShape, bar_rect, candle_reach};
use super::project::Projection;
use super::types::{Candle, IntervalItem, Sample};
use crate::model::base::Id;

/// An item under a point.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// The layer it belongs to.
    pub layer: Id,
    /// Its position in the layer's data.
    pub index: usize,
    /// The item as the host gave it.
    pub value: HitValue,
}

/// The data of a hit item.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum HitValue {
    /// Of a line, bar or scatter layer.
    Sample(Sample),
    /// Of a candle layer.
    Candle(Candle),
    /// Of an interval layer.
    Interval(IntervalItem),
}

fn contains(rect: [f32; 4], [x, y]: [f32; 2]) -> bool {
    let [left, top, width, height] = rect;
    x >= left && x <= left + width && y >= top && y <= top + height
}

/// Of the present samples, the one nearest in x within 8 points; among equals the lowest index.
/// The samples are ordered by x, so only the neighbourhood of the point is read.
fn line_index(samples: &[Sample], x: f32, p: &Projection) -> Option<usize> {
    let distance = |s: &Sample| (p.x.fraction(s.x) * f64::from(p.width) - f64::from(x)).abs();
    let near = |i: &usize| distance(&samples[*i]) <= 8.0;
    let present = |i: &usize| p.shown(&samples[*i]).is_some();
    let split = samples.partition_point(|s| s.x < p.x.value_at(x, p.width));
    // A gap can be long, so each search ends where no sample could be hit any more.
    let right = (split..samples.len()).take_while(near).find(present);
    let left = (0..split).rev().take_while(near).find(present);
    // Among samples at the same x on the left, the first one has the lowest index.
    let left = left.map(|nearest| {
        let at = samples[nearest].x;
        let first = samples[..nearest].partition_point(|s| s.x < at);
        (first..nearest).find(present).unwrap_or(nearest)
    });
    [left, right]
        .into_iter()
        .flatten()
        .map(|i| (distance(&samples[i]), i))
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, i)| i)
}

/// The nearest present sample within 7 points; among equals the lowest index.
fn scatter_index(samples: &[Sample], [x, y]: [f32; 2], p: &Projection) -> Option<usize> {
    samples
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let dx = p.px(s.x) - x;
            let dy = p.py(p.shown(s)?) - y;
            Some((dx.hypot(dy), i))
        })
        .filter(|&(d, _)| d <= 7.0)
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, i)| i)
}

/// The last candle whose body, at least 4 points wide, and range contain the point. Candles are in
/// time order, so only those near the point are read.
fn candle_index(
    candles: &[Candle],
    body: BodyWidth,
    at: [f32; 2],
    p: &Projection,
) -> Option<usize> {
    let reach = |t: f64| candle_reach(body, p, t).max(p.x_units_at(4.0, t) / 2.0);
    // Some points more, so that rounding cannot lose a candle at the very edge and, on a
    // logarithmic axis, neither can the larger reach of a candle right of the point.
    let value = p.x.value_at(at[0], p.width);
    let around = reach(value) + p.x_units_at(8.0, value);
    let first = candles.partition_point(|c| (c.t_ms as f64) < value - around);
    let end = candles.partition_point(|c| (c.t_ms as f64) <= value + around);
    candles[first..end]
        .iter()
        .rposition(|c| {
            let t = c.t_ms as f64;
            let (left, right) = (p.px(t - reach(t)), p.px(t + reach(t)));
            let (high, low) = (p.py(c.high), p.py(c.low));
            let rect = [left, high.min(low), right - left, (low - high).abs()];
            p.shows_candle(c) && contains(rect, at)
        })
        .map(|i| first + i)
}

fn hit_data(
    layer: &Layer,
    body: BodyWidth,
    at: [f32; 2],
    p: &Projection,
) -> Option<(usize, HitValue)> {
    let sample = |samples: &[Sample], i: usize| (i, HitValue::Sample(samples[i]));
    // Items drawn later are on top, so the search for containing shapes runs backwards.
    match &layer.data {
        Data::Line(_) if layer.extras.values.is_some() => {
            let values = layer.extras.values.as_deref().unwrap_or_default();
            line_index(values, at[0], p).map(|i| sample(values, i))
        }
        Data::Line(samples) | Data::Area(samples, _) => {
            line_index(samples, at[0], p).map(|i| sample(samples, i))
        }
        Data::Scatter(samples) => {
            // A point more than the reach, so that rounding cannot lose a sample.
            let near = samples.near(
                p.x.value_at(at[0] - 8.0, p.width),
                p.x.value_at(at[0] + 8.0, p.width),
            );
            scatter_index(&samples[near.clone()], at, p).map(|i| sample(samples, near.start + i))
        }
        Data::Bars(samples, width) => {
            let under = p.x.value_at(at[0], p.width);
            let near = samples.near(under - width, under + width);
            samples[near.clone()]
                .iter()
                .rposition(|s| {
                    p.shown(s)
                        .is_some_and(|y| contains(bar_rect(s.x, y, *width, p), at))
                })
                .map(|i| sample(samples, near.start + i))
        }
        Data::Candles(candles) => {
            candle_index(candles, body, at, p).map(|i| (i, HitValue::Candle(candles[i])))
        }
        Data::Intervals(items) => items
            .iter()
            .rposition(|item| {
                IntervalShape::of(item.span, item.row, p).is_some_and(|s| contains(s.rect, at))
            })
            .map(|i| (i, HitValue::Interval(items[i].clone()))),
        Data::Spans(s) => {
            let i = s.hit(at, p)?;
            Some((i, HitValue::Sample(s.sample(i)?)))
        }
        Data::Ribbon(r) => line_index(&r.samples, at[0], p).map(|i| sample(&r.samples, i)),
        Data::Bubbles(b) => b.hit(at, p).map(|i| sample(&b.samples, i)),
        Data::Reference(..) => None,
    }
}

/// The item at `at` in the last added layer that has one.
pub(super) fn find<'a>(
    layers: impl DoubleEndedIterator<Item = (&'a Layer, BodyWidth)>,
    at: [f32; 2],
    p: &Projection,
) -> Option<Hit> {
    let [x, y] = at;
    let inside = x >= 0.0 && x <= p.width && y >= 0.0 && y <= p.height;
    if p.is_empty() || !inside {
        return None;
    }
    layers.rev().find_map(|(layer, body)| {
        hit_data(layer, body, at, p).map(|(index, value)| Hit {
            layer: layer.id.clone(),
            index,
            value,
        })
    })
}
