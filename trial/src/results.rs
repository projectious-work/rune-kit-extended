//! What a session records (`results`): the results file, the rows for `docs/performance.md`, and
//! the removal of paths from everything that is kept or shown (`RTR-073`).

use std::fmt::Write as _;

use serde_json::Value;

use crate::figures::{MIN_FRAMES_PER_S, frames_per_s};
use crate::figures::{cpu_percent, median, memory_mb, percentile};
use crate::machine::Machine;
use crate::workload::Workload;

/// The first 12 characters of the Rune revision in `Cargo.toml`; a test compares them.
pub const RUNE_REV: &str = "6e57ad774e94";

/// The frame time within which a workload is on target (`RTR-069`), in nanoseconds.
const TARGET_NS: u64 = 16_700_000;

/// One child process.
#[derive(Clone, Debug)]
pub struct Run {
    /// Its workload.
    pub workload: Workload,
    /// The frame times of its counted frames, in nanoseconds.
    pub frames: Vec<u64>,
    /// Processor time at quit; `None`, like the other times, if it could not be read.
    pub cpu_ms: Option<f64>,
    /// Wall time from the start of `main` to quit.
    pub wall_ms: Option<f64>,
    /// The peak of its memory.
    pub memory_bytes: Option<u64>,
    /// From the start of `main` to the first drawn frame.
    pub start_ms: Option<f64>,
    /// The window's scale.
    pub scale: f64,
    /// It failed, or logged no counted frame.
    pub failed: bool,
}

/// One `measure`.
#[derive(Clone, Debug)]
pub struct Session {
    /// The day in UTC, `YYYY-MM-DD`.
    pub date: String,
    /// Built with the release profile.
    pub release: bool,
    /// Measured seconds per run.
    pub seconds: u32,
    /// The computer.
    pub machine: Machine,
    /// Every run, in the order made.
    pub runs: Vec<Run>,
}

/// The figures of one workload.
struct Summary {
    id: &'static str,
    frames: usize,
    frames_per_s: Option<f64>,
    /// p50, p95, p99 in milliseconds; `None` without a frame.
    percentiles: [Option<f64>; 3],
    cpu: Option<f64>,
    memory: Option<f64>,
    within: &'static str,
}

impl Session {
    /// Whether a run failed.
    pub fn failed(&self) -> bool {
        self.runs.iter().any(|r| r.failed)
    }

    /// Whether the session meets every condition of `results.evidence`.
    pub fn evidence(&self) -> bool {
        let m = &self.machine;
        m.model.as_deref() == Some("Mac14,15")
            && m.chip.as_deref() == Some("Apple M2")
            && m.memory_gb == Some(16)
            && m.display == Some("built-in")
            && m.complete()
            && self.release
            && self.seconds == 10
            && self.runs.len() == 3 * Workload::ALL.len()
            && !self.failed()
    }

    fn summary(&self, workload: Workload) -> Summary {
        // A failed run's frames are not comparable; its figures are left out.
        let runs: Vec<&Run> = self
            .runs
            .iter()
            .filter(|r| r.workload == workload && !r.failed)
            .collect();
        let mut times: Vec<u64> = runs.iter().flat_map(|r| r.frames.iter().copied()).collect();
        times.sort_unstable();
        let p95 = percentile(&times, 95);
        let rate = frames_per_s(times.len(), runs.len(), self.seconds);
        let within = match p95 {
            None => "no data",
            Some(_) if workload.stress() => "no target",
            Some(ns) if ns <= TARGET_NS && rate.is_some_and(|r| r >= MIN_FRAMES_PER_S) => "yes",
            Some(_) => "no",
        };
        let ms = |p| percentile(&times, p).map(|ns| ns as f64 / 1e6);
        // A run counts only if both of its times were read.
        let cpu: Vec<(f64, f64)> = runs
            .iter()
            .filter_map(|r| r.cpu_ms.zip(r.wall_ms))
            .collect();
        let peaks: Vec<u64> = runs.iter().filter_map(|r| r.memory_bytes).collect();
        Summary {
            id: workload.id(),
            frames: times.len(),
            frames_per_s: rate,
            percentiles: [ms(50), ms(95), ms(99)],
            cpu: cpu_percent(&cpu),
            memory: memory_mb(&peaks),
            within,
        }
    }

    /// The start times: cold is the session's first run, warm the median of the others.
    fn starts(&self) -> [Option<f64>; 2] {
        let cold = self
            .runs
            .first()
            .filter(|r| !r.failed)
            .and_then(|r| r.start_ms);
        let warm: Vec<f64> = self
            .runs
            .iter()
            .skip(1)
            .filter(|r| !r.failed)
            .filter_map(|r| r.start_ms)
            .collect();
        [cold, median(&warm)]
    }

    /// The text of `results.toml`. A figure without data is left out.
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        let scale = self.runs.iter().find(|r| !r.failed).map(|r| r.scale);
        let profile = if self.release { "release" } else { "debug" };
        let [cold, warm] = self.starts();
        // Writing to a String does not fail.
        writeln!(out, "date = {}", quoted(&self.date)).ok();
        writeln!(out, "evidence = {}", self.evidence()).ok();
        writeln!(out, "rune_rev = {}", quoted(RUNE_REV)).ok();
        writeln!(out, "profile = {}", quoted(profile)).ok();
        writeln!(out, "seconds = {}", self.seconds).ok();
        number(&mut out, "scale", scale, 1);
        number(&mut out, "cold_start_ms", cold, 2);
        number(&mut out, "warm_start_ms", warm, 2);
        machine_table(&mut out, &self.machine);
        for workload in Workload::ALL {
            let s = self.summary(workload);
            out.push_str("\n[[workload]]\n");
            writeln!(out, "id = {}", quoted(s.id)).ok();
            writeln!(out, "frames = {}", s.frames).ok();
            number(&mut out, "frames_per_s", s.frames_per_s, 1);
            for (name, value) in ["p50_ms", "p95_ms", "p99_ms"]
                .into_iter()
                .zip(s.percentiles)
            {
                number(&mut out, name, value, 2);
            }
            number(&mut out, "cpu_percent", s.cpu, 1);
            number(&mut out, "memory_peak_mb", s.memory, 1);
            writeln!(out, "within_target = {}", quoted(s.within)).ok();
        }
        out
    }

    /// The rows of `performance_doc.rows`, one per workload.
    pub fn rows(&self) -> Vec<String> {
        let [cold, warm] = self.starts();
        let cell = |value: Option<f64>, decimals: usize| {
            value.map_or_else(|| "-".to_owned(), |v| format!("{v:.decimals$}"))
        };
        let row = |workload| {
            let s = self.summary(workload);
            let [p50, p95, p99] = s.percentiles.map(|v| cell(v, 2));
            format!(
                "| {} | {RUNE_REV} | {} | {} | {p50} | {p95} | {p99} | {} | {} | {} | {} | {} |",
                self.date,
                s.id,
                cell(s.frames_per_s, 1),
                cell(s.cpu, 1),
                cell(s.memory, 1),
                cell(cold, 2),
                cell(warm, 2),
                s.within,
            )
        };
        Workload::ALL.into_iter().map(row).collect()
    }
}

/// A line `name = value`, left out without a value.
fn number(out: &mut String, name: &str, value: Option<f64>, decimals: usize) {
    if let Some(v) = value {
        writeln!(out, "{name} = {v:.decimals$}").ok();
    }
}

/// A TOML basic string; the values here have no control characters, which JSON writes alike.
fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

fn machine_table(out: &mut String, m: &Machine) {
    let unknown = || quoted("unknown");
    let text = |v: Option<&str>| v.map_or_else(unknown, quoted);
    let whole = |v: Option<u64>| v.map_or_else(unknown, |n| n.to_string());
    let rows = [
        ("model", text(m.model.as_deref())),
        ("chip", text(m.chip.as_deref())),
        ("memory_gb", whole(m.memory_gb)),
        ("macos", text(m.macos.as_deref())),
        ("display", text(m.display)),
        ("resolution", text(m.resolution.as_deref())),
        ("uptime_min", whole(m.uptime_min)),
    ];
    out.push_str("\n[machine]\n");
    for (name, value) in rows {
        writeln!(out, "{name} = {value}").ok();
    }
}

/// The date and the directory stamp (`YYYY-MM-DDTHHMMSSZ`) of a Unix time in UTC.
pub fn civil(unix_s: u64) -> (String, String) {
    let (days, seconds) = (unix_s / 86_400, unix_s % 86_400);
    // Howard Hinnant's days-to-civil algorithm, for days from 1970-01-01 on.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    let date = format!("{year:04}-{month:02}-{day:02}");
    let (h, m, s) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
    let stamp = format!("{date}T{h:02}{m:02}{s:02}Z");
    (date, stamp)
}

/// Whether a word names a place in a file system.
fn is_path(word: &str) -> bool {
    let word = word.trim_start_matches(|c: char| "\"'`([{<".contains(c));
    let word = word.rsplit('=').next().unwrap_or(word);
    let word = word.trim_start_matches(|c: char| "\"'`([{<".contains(c));
    word.starts_with('/') && word.len() > 1 || word.contains(":\\") || word.starts_with("~/")
}

/// The text with every absolute path replaced by `<path>`. A path with a space in it keeps its
/// part after the space, which no longer says where it is from the root.
pub fn redact(text: &str) -> String {
    let word = |w: &str| {
        let bare = w.trim_end();
        if is_path(bare) {
            format!("<path>{}", &w[bare.len()..])
        } else {
            w.to_owned()
        }
    };
    text.split_inclusive(char::is_whitespace)
        .map(word)
        .collect()
}

/// A frame log without the places in source files that Rune writes into it: the fields `asked`
/// and `wakers` are dropped, any other path is replaced, and so is any line that is not JSON,
/// such as one cut short when a run was killed.
pub fn sanitize_log(log: &str) -> String {
    let mut out = String::with_capacity(log.len());
    for line in log.lines() {
        let Ok(Value::Object(mut frame)) = serde_json::from_str(line) else {
            continue;
        };
        frame.remove("asked");
        frame.remove("wakers");
        let mut frame = Value::Object(frame);
        clean(&mut frame);
        writeln!(out, "{frame}").ok();
    }
    out
}

fn clean(value: &mut Value) {
    match value {
        Value::String(s) => *s = redact(s),
        Value::Array(items) => items.iter_mut().for_each(clean),
        Value::Object(fields) => fields.values_mut().for_each(clean),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
