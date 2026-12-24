//! Synthetic data from a generator with a fixed seed, and the first viewport of each workload.

use std::sync::Arc;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plot::{
    Axis, Candle, IntervalItem, Layer, PlotState, Sample, Span, Viewport, Window,
};

use super::{DAY_MS, LAYER, Script};

/// 2026-01-01T00:00:00Z and 2025-01-01T00:00:00Z.
pub(super) const START_2026: i64 = 1_767_225_600_000;
const START_2025: i64 = 1_735_689_600_000;
const SEED: u64 = 0x2026_1222;
const CANDLES: usize = 10_000;

/// SplitMix64: enough for synthetic data, and the same on every machine.
struct Random(u64);

impl Random {
    /// A value from -1 to 1.
    fn step(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// The window from `low` to `high`, widened by `share` of it on each side.
fn window(low: f64, high: f64, share: f64) -> Result<Window, ModelError> {
    let by = (high - low) * share;
    Window::new(low - by, high + by)
}

/// A plot with one layer.
fn plot(x: Axis, y: Axis, viewport: Viewport, layer: Layer) -> Result<PlotState, ModelError> {
    let mut plot = PlotState::new(x, y, viewport);
    plot.add_layer(layer)?;
    Ok(plot)
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
        (low.min(v), high.max(v))
    })
}

/// A random walk of `count` samples from 0, one every `step_ms` from `start`, showing all data.
pub(super) fn line(count: usize, step_ms: i64, start: i64) -> Result<PlotState, ModelError> {
    let mut random = Random(SEED);
    let mut y = 0.0;
    let samples: Vec<Sample> = (0..count)
        .map(|i| {
            if i > 0 {
                y += random.step();
            }
            let x = (start + i as i64 * step_ms) as f64;
            Sample { x, y: Some(y) }
        })
        .collect();
    let (low, high) = extent(samples.iter().filter_map(|s| s.y));
    let end = start + (count as i64 - 1) * step_ms;
    plot(
        Axis::Time,
        Axis::Linear,
        Viewport {
            x: window(start as f64, end as f64, 0.0)?,
            y: window(low, high, 0.05)?,
        },
        Layer::line(Id::new(LAYER), Arc::from(samples))?,
    )
}

/// The line of a million samples, and the wheel distance that zooms it to one day.
pub(super) fn history() -> Result<(PlotState, Script), ModelError> {
    let plot = line(1_000_000, 60_000, START_2025)?;
    let window = plot.viewport().x;
    let zoom = 100.0 * ((window.end() - window.start()) / DAY_MS as f64).log2();
    Ok((plot, Script::History { zoom }))
}

/// 10,000 one-minute candles, of which the last 600 are shown.
pub(super) fn live() -> Result<(PlotState, Script), ModelError> {
    let mut random = Random(SEED);
    let mut close = 1_000.0;
    let candles: Vec<Candle> = (0..CANDLES)
        .map(|i| {
            let open = close;
            close += random.step();
            Candle {
                t_ms: START_2026 - (CANDLES - i) as i64 * 60_000,
                open,
                high: open.max(close) + random.step().abs(),
                low: open.min(close) - random.step().abs(),
                close,
            }
        })
        .collect();
    let (low, _) = extent(candles.iter().map(|c| c.low));
    let (_, high) = extent(candles.iter().map(|c| c.high));
    let shown = START_2026 - 600 * 60_000;
    let state = plot(
        Axis::Time,
        Axis::Linear,
        Viewport {
            x: window(shown as f64, START_2026 as f64, 0.0)?,
            y: window(low, high, 0.05)?,
        },
        Layer::candles(Id::new(LAYER), Arc::from(candles.as_slice()))?,
    )?;
    Ok((
        state,
        Script::Live {
            candles,
            updates: 0,
        },
    ))
}

/// The `n`th update: the last candle changes; every 60th time one is added and the first removed.
pub(super) fn tick(candles: &mut Vec<Candle>, n: u64) {
    let change = Random(SEED ^ n).step();
    if n.is_multiple_of(60)
        && let Some(&last) = candles.last()
    {
        candles.remove(0);
        candles.push(Candle {
            t_ms: last.t_ms + 60_000,
            open: last.close,
            high: last.close,
            low: last.close,
            close: last.close,
        });
    }
    if let Some(last) = candles.last_mut() {
        last.close += change;
        last.high = last.high.max(last.close);
        last.low = last.low.min(last.close);
    }
}

/// 10,000 bars, one per row, over 90 days and 40 rows.
pub(super) fn gantt() -> Result<(PlotState, Script), ModelError> {
    let items: Vec<IntervalItem> = (0..10_000u32)
        .map(|i| {
            // 73 thousandths of a day per row.
            let start_ms = START_2026 + i64::from(i) * 73 * (DAY_MS / 1_000);
            let days = 1 + i64::from(i % 20);
            IntervalItem {
                id: Id::new(format!("t{i:05}")),
                row: i,
                span: Span {
                    start_ms,
                    end_ms: start_ms + days * DAY_MS,
                },
            }
        })
        .collect();
    let end = START_2026 + 90 * DAY_MS;
    let state = plot(
        Axis::Time,
        Axis::Band,
        Viewport {
            x: window(START_2026 as f64, end as f64, 0.0)?,
            y: window(0.0, 40.0, 0.0)?,
        },
        Layer::intervals(Id::new(LAYER), Arc::from(items.as_slice()))?,
    )?;
    Ok((
        state,
        Script::Gantt {
            items,
            grab: [0.0, 0.0],
        },
    ))
}
