//! The figures (`figures`): frame times from Rune's frame log, percentiles, processor, memory and
//! start-up.

use serde_json::Value;

/// Seconds of a run that are not counted (`trial.timing`).
pub const WARMUP_S: u32 = 2;

/// One drawn frame of a frame log, in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// When the draw began.
    pub t: u64,
    /// The work of the frame, without the waits for the display.
    pub time: u64,
}

/// The work of a frame. `acquire` and `present` wait for the display. `wake` is left out too: on
/// macOS Rune draws inside a wake, so it holds the whole frame before, waits included.
const PARTS: [&str; 6] = ["input", "prebuild", "build", "upload", "encode", "submit"];

/// The frames of a log: one per line that has the field `build`.
pub fn parse_log(log: &str) -> Vec<Frame> {
    let frame = |line: &str| {
        let value: Value = serde_json::from_str(line).ok()?;
        value.get("build")?;
        let field = |name: &str| value.get(name).and_then(Value::as_u64).unwrap_or(0);
        Some(Frame {
            t: field("t"),
            time: PARTS.iter().map(|p| field(p)).sum(),
        })
    };
    log.lines().filter_map(frame).collect()
}

/// The frame times of the counted frames: those in the `seconds` after the warm-up, counted from
/// the first logged frame.
pub fn counted(frames: &[Frame], seconds: u32) -> Vec<u64> {
    const S: u64 = 1_000_000_000;
    let Some(first) = frames.first() else {
        return Vec::new();
    };
    let from = u64::from(WARMUP_S) * S;
    let to = from + u64::from(seconds) * S;
    frames
        .iter()
        .filter(|f| (from..to).contains(&f.t.saturating_sub(first.t)))
        .map(|f| f.time)
        .collect()
}

/// The nearest-rank percentile of ascending values.
pub fn percentile(ascending: &[u64], p: usize) -> Option<u64> {
    let rank = (ascending.len() * p).div_ceil(100).max(1);
    ascending.get(rank - 1).copied()
}

/// Processor time as a share of wall time, from `(processor, wall)` pairs in one unit.
pub fn cpu_percent(runs: &[(f64, f64)]) -> Option<f64> {
    let (cpu, wall) = runs
        .iter()
        .fold((0.0, 0.0), |(c, w), &(cpu, wall)| (c + cpu, w + wall));
    (wall > 0.0).then(|| 100.0 * cpu / wall)
}

/// The largest peak, in units of 1,048,576 bytes.
pub fn memory_mb(peaks: &[u64]) -> Option<f64> {
    peaks.iter().max().map(|&bytes| bytes as f64 / 1_048_576.0)
}

/// The frames per second without which a workload is not within target: 95 % of the reference
/// desktop's 60 Hz (`figures.min_frames_per_s`).
pub const MIN_FRAMES_PER_S: f64 = 57.0;

/// The counted frames of `runs` runs over their measured time; `None` without a run.
pub fn frames_per_s(frames: usize, runs: usize, seconds: u32) -> Option<f64> {
    let time = runs as f64 * f64::from(seconds);
    (time > 0.0).then(|| frames as f64 / time)
}

/// The median; of an even number of values, the mean of the middle two.
pub fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    let upper = *sorted.get(middle)?;
    Some(if sorted.len() % 2 == 1 {
        upper
    } else {
        (sorted[middle - 1] + upper) / 2.0
    })
}
