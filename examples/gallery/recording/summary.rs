//! `recording.summary`: the figures of each page and each step of the standard test.

use super::{Frame, Outcome};
use serde_json::{Map, Value, json};

/// A gap above this is slow (`slow`).
const SLOW_MS: f64 = 25.0;
/// Outside the moving steps, a gap above this is a rest and does not count.
const REST_MS: f64 = 250.0;
/// `standard_test.moving`.
const MOVING: [&str; 4] = ["mixed", "large", "candles", "gantt"];

/// The frames of one page or step, all visits together.
#[derive(Clone, Debug, Default)]
struct Group {
    name: String,
    seconds: f64,
    drawn: u64,
    skipped: u64,
    work: Vec<f64>,
    gaps: Vec<f64>,
}

/// The groups of one kind in the order of the first visit, and the one now shown.
#[derive(Clone, Debug, Default)]
struct Groups {
    all: Vec<Group>,
    current: Option<(usize, f64)>,
}

impl Groups {
    /// Ends the visit of the group now shown and starts one of `name`.
    fn enter(&mut self, name: &str, t: f64) {
        self.leave(t);
        let index = match self.all.iter().position(|g| g.name == name) {
            Some(index) => index,
            None => {
                self.all.push(Group {
                    name: name.to_owned(),
                    ..Group::default()
                });
                self.all.len() - 1
            }
        };
        self.current = Some((index, t));
    }

    fn leave(&mut self, t: f64) {
        if let Some((index, since)) = self.current.take()
            && let Some(group) = self.all.get_mut(index)
        {
            group.seconds += (t - since).max(0.0);
        }
    }

    fn current(&mut self) -> Option<&mut Group> {
        let (index, _) = self.current?;
        self.all.get_mut(index)
    }

    fn name(&self) -> Option<&str> {
        let (index, _) = self.current?;
        self.all.get(index).map(|g| g.name.as_str())
    }

    fn to_json(&self, key: &str, end: f64) -> Value {
        let mut closed = self.clone();
        closed.leave(end);
        closed.all.iter().map(|g| group_json(key, g)).collect()
    }
}

fn round(value: f64, per_unit: f64) -> f64 {
    (value * per_unit).round() / per_unit
}

/// Nearest rank: the value at position `ceil(percent / 100 * n)`, counting from 1.
fn percentile(sorted: &[f64], percent: usize) -> Value {
    let position = (percent * sorted.len()).div_ceil(100);
    match position.checked_sub(1).and_then(|i| sorted.get(i)) {
        Some(&value) => json!(round(value, 1000.0)),
        None => Value::Null,
    }
}

fn group_json(key: &str, group: &Group) -> Value {
    let mut work = group.work.clone();
    let mut gaps = group.gaps.clone();
    work.sort_by(f64::total_cmp);
    gaps.sort_by(f64::total_cmp);
    let sum: f64 = gaps.iter().sum();
    let fps = (sum > 0.0).then(|| round(1000.0 * gaps.len() as f64 / sum, 10.0));
    let mut out = Map::new();
    out.insert(key.to_owned(), json!(group.name));
    out.insert("seconds".into(), json!(round(group.seconds, 1000.0)));
    out.insert("drawn".into(), json!(group.drawn));
    out.insert("skipped".into(), json!(group.skipped));
    for percent in [50, 95, 99] {
        out.insert(format!("work_p{percent}_ms"), percentile(&work, percent));
        out.insert(format!("gap_p{percent}_ms"), percentile(&gaps, percent));
    }
    let slow = gaps.iter().filter(|&&g| g > SLOW_MS).count();
    out.insert("slow".into(), json!(slow));
    out.insert("fps".into(), json!(fps));
    Value::Object(out)
}

/// Counts frames and events as they come.
#[derive(Clone, Debug, Default)]
pub(super) struct Summary {
    pages: Groups,
    steps: Groups,
    /// The next drawn frame follows an event `page` or `step`, so its gap says nothing.
    gap_is_new: bool,
    /// The last sample's time and processor time.
    cpu: Option<(f64, f64)>,
    memory_peak: Option<f64>,
    errors: u64,
}

impl Summary {
    pub(super) fn frame(&mut self, frame: &Frame) {
        match frame.outcome {
            Outcome::Unchanged => {}
            Outcome::Skipped => {
                for groups in [&mut self.pages, &mut self.steps] {
                    if let Some(group) = groups.current() {
                        group.skipped += 1;
                    }
                }
            }
            Outcome::Drawn => self.drawn(frame),
        }
    }

    fn drawn(&mut self, frame: &Frame) {
        let moving = self.steps.name().is_some_and(|s| MOVING.contains(&s));
        let fresh = std::mem::take(&mut self.gap_is_new);
        let gap = frame.gap_ms.filter(|&g| !fresh && (moving || g <= REST_MS));
        let work = frame.update_ms.zip(frame.encode_ms).map(|(u, e)| u + e);
        for groups in [&mut self.pages, &mut self.steps] {
            if let Some(group) = groups.current() {
                group.drawn += 1;
                group.work.extend(work);
                group.gaps.extend(gap);
            }
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    pub(super) fn sample(&mut self, t: f64, cpu_s: Option<f64>, memory_mb: Option<f64>) {
        if let Some(cpu_s) = cpu_s {
            self.cpu = Some((t, cpu_s));
        }
        self.memory_peak = self
            .memory_peak
            .into_iter()
            .chain(memory_mb)
            .reduce(f64::max);
    }

    pub(super) fn event(&mut self, t: f64, name: &str, data: &Value) {
        let groups = match name {
            "page" => &mut self.pages,
            "step" => &mut self.steps,
            "error" | "panic" => {
                self.errors += 1;
                return;
            }
            _ => return,
        };
        if let Some(to) = data.get(name).and_then(Value::as_str) {
            groups.enter(to, t);
            self.gap_is_new = true;
        }
    }

    /// The object `summary` of the end line, for a recording that ends at `end`.
    pub(super) fn to_json(&self, end: f64) -> Value {
        let cpu = self
            .cpu
            .filter(|&(t, _)| t > 0.0)
            .map(|(t, cpu_s)| round(100.0 * cpu_s / t, 10.0));
        json!({
            "pages": self.pages.to_json("page", end),
            "steps": self.steps.to_json("step", end),
            "cpu_percent": cpu,
            "memory_peak_mb": self.memory_peak.map(|m| round(m, 1000.0)),
            "errors": self.errors,
        })
    }
}
