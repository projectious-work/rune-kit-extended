//! The synthetic data of the plot scenes (`plot_scene`, `GAL-026`): a fixed seed and only
//! additions, multiplications and divisions, so that every platform gets the same numbers.

use super::dates::{DAY_MS, NEW_YEAR_MS};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plot::{Candle, IntervalItem, Sample, Span};

/// The number of samples of the scene `large`.
pub const LARGE: u32 = 100_000;

/// The names of the twelve tasks of the scene `gantt`, row by row.
pub const TASKS: [&str; 12] = [
    "Research",
    "Design",
    "Prototype",
    "Review",
    "Engine",
    "Views",
    "Integration",
    "Testing",
    "Documentation",
    "Pilot",
    "Rollout",
    "Retrospective",
];

/// A xorshift generator.
struct Random(u64);

impl Random {
    fn new(seed: u64) -> Random {
        Random(seed)
    }

    /// The next number from 0 up to 1.
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// A step of at most `size` either way, pulled back towards `centre`.
    fn walk(&mut self, value: f64, centre: f64, size: f64) -> f64 {
        value + (self.next() - 0.5) * 2.0 * size + (centre - value) * 0.02
    }
}

fn day(index: i64) -> i64 {
    NEW_YEAR_MS + index * DAY_MS
}

/// 200 daily values of a line, bars below it and points around it.
pub fn mixed() -> [Vec<Sample>; 3] {
    let mut random = Random::new(0x5eed_0001);
    let mut level = 58.0;
    let mut out: [Vec<Sample>; 3] = Default::default();
    for i in 0..200 {
        let x = day(i) as f64;
        level = random.walk(level, 60.0, 3.0);
        let values = [
            level,
            6.0 + random.next() * 20.0,
            level + (random.next() - 0.5) * 24.0,
        ];
        for (series, value) in out.iter_mut().zip(values) {
            series.push(Sample { x, y: Some(value) });
        }
    }
    out
}

/// One line with [`LARGE`] samples.
pub fn large() -> Vec<Sample> {
    let mut random = Random::new(0x5eed_0002);
    let mut level = 50.0;
    (0..LARGE)
        .map(|i| {
            level += (random.next() - 0.5) * 1.2 + (50.0 - level) * 0.0004;
            Sample {
                x: f64::from(i),
                y: Some(level),
            }
        })
        .collect()
}

/// 500 daily candles.
pub fn candles() -> Vec<Candle> {
    let mut random = Random::new(0x5eed_0003);
    let mut close = 100.0;
    (0..500)
        .map(|i| {
            let open = close;
            close = random.walk(open, 110.0, 3.0);
            Candle {
                t_ms: day(i),
                open,
                high: open.max(close) + random.next() * 2.0,
                low: open.min(close) - random.next() * 2.0,
                close,
            }
        })
        .collect()
}

/// 12 tasks in 12 rows over 60 days, from 2026-01-05.
pub fn tasks() -> Vec<IntervalItem> {
    // (first day, number of days) of each task.
    const PLAN: [(i64, i64); 12] = [
        (0, 8),
        (6, 10),
        (12, 9),
        (19, 4),
        (21, 14),
        (27, 13),
        (36, 8),
        (40, 10),
        (43, 9),
        (48, 7),
        (52, 6),
        (57, 3),
    ];
    (0..12_u32)
        .zip(PLAN)
        .map(|(row, (first, days))| IntervalItem {
            id: Id::new(format!("task-{}", row + 1)),
            row,
            span: Span {
                start_ms: day(4 + first),
                end_ms: day(4 + first + days),
            },
        })
        .collect()
}
