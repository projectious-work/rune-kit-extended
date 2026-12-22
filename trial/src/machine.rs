//! The computer a session ran on (`results.machine`, `machine_command`). Only the listed value of
//! each command's output is kept, and only if it has the shape of such a value, so that no serial
//! number or name can take its place (`RTR-073`).

use std::process::{Command, Stdio};

use serde_json::Value;

/// What could be read; `None` is written as `unknown`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Machine {
    /// The model identifier, such as `Mac14,15`.
    pub model: Option<String>,
    /// The processor's name.
    pub chip: Option<String>,
    /// Memory in units of 2^30 bytes.
    pub memory_gb: Option<u64>,
    /// The version of macOS.
    pub macos: Option<String>,
    /// `built-in` or `external`, of the main display.
    pub display: Option<&'static str>,
    /// `<width> x <height> points at <rate> Hz`.
    pub resolution: Option<String>,
    /// Minutes since the restart.
    pub uptime_min: Option<u64>,
}

impl Machine {
    /// No value is unknown.
    pub fn complete(&self) -> bool {
        self.model.is_some()
            && self.chip.is_some()
            && self.memory_gb.is_some()
            && self.macos.is_some()
            && self.display.is_some()
            && self.resolution.is_some()
            && self.uptime_min.is_some()
    }
}

/// `Mac14,15`: letters, a number, a comma and a number.
fn model(line: &str) -> Option<String> {
    let (family, minor) = line.split_once(',')?;
    let major = family.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let number = |s: &str| !s.is_empty() && s.len() <= 3 && s.bytes().all(|b| b.is_ascii_digit());
    (major.len() < family.len() && number(major) && number(minor)).then(|| line.to_owned())
}

fn chip(line: &str) -> Option<String> {
    let known = line.starts_with("Apple ") || line.starts_with("Intel(R) ");
    let plain = |c: char| c.is_ascii_alphanumeric() || " ()@.-".contains(c);
    (known && line.len() <= 64 && line.chars().all(plain)).then(|| line.to_owned())
}

/// Bytes, at least 1 GiB, so that no other number passes for them.
fn memory_gb(line: &str) -> Option<u64> {
    let bytes: u64 = line.parse().ok()?;
    let gb = bytes >> 30;
    (1..=4096).contains(&gb).then_some(gb)
}

fn uptime_min(line: &str, now_unix: u64) -> Option<u64> {
    let rest = line.strip_prefix("{ sec = ")?;
    let sec: u64 = rest.split(',').next()?.parse().ok()?;
    now_unix.checked_sub(sec).map(|s| s / 60)
}

fn version(output: &str) -> Option<String> {
    let v = output.trim();
    let numbers = v
        .split('.')
        .all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()));
    numbers.then(|| v.to_owned())
}

/// `1710 x 1107 @ 60.00Hz` as `1710 x 1107 points at 60 Hz`.
fn resolution(text: &str) -> Option<String> {
    let (size, rate) = text.split_once('@')?;
    let (width, height) = size.split_once('x')?;
    let width: u32 = width.trim().parse().ok()?;
    let height: u32 = height.trim().parse().ok()?;
    let rate: f64 = rate.trim().strip_suffix("Hz")?.trim().parse().ok()?;
    rate.is_finite()
        .then(|| format!("{width} x {height} points at {rate} Hz"))
}

/// The entry of the main display.
fn main_display(json: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(json).ok()?;
    let adapters = value.get("SPDisplaysDataType")?.as_array()?;
    adapters
        .iter()
        .filter_map(|a| a.get("spdisplays_ndrvs")?.as_array())
        .flatten()
        .find(|d| d.get("spdisplays_main").and_then(Value::as_str) == Some("spdisplays_yes"))
        .cloned()
}

/// Reads the values from the outputs of the three commands, at `now_unix` seconds.
pub fn parse(sysctl: &str, sw_vers: &str, profiler: &str, now_unix: u64) -> Machine {
    // A line is missing when a value cannot be read, so each is found by its shape.
    let lines = || sysctl.lines().map(str::trim);
    let main = main_display(profiler);
    let text = |key: &str| main.as_ref()?.get(key)?.as_str();
    Machine {
        model: lines().find_map(model),
        chip: lines().find_map(chip),
        memory_gb: lines().find_map(memory_gb),
        macos: version(sw_vers),
        display: main
            .as_ref()
            .map(|_| match text("spdisplays_connection_type") {
                Some("spdisplays_internal") => "built-in",
                _ => "external",
            }),
        resolution: text("_spdisplays_resolution").and_then(resolution),
        uptime_min: lines().find_map(|l| uptime_min(l, now_unix)),
    }
}

/// The output of a command started without a shell; empty if it cannot be run.
fn output(program: &str, args: &[&str]) -> String {
    let result = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match result {
        Ok(out) if !out.stdout.is_empty() => String::from_utf8_lossy(&out.stdout).into_owned(),
        _ => String::new(),
    }
}

/// Reads this computer. Elsewhere than on macOS every value is unknown and no program starts.
pub fn read(now_unix: u64) -> Machine {
    if !cfg!(target_os = "macos") {
        return Machine::default();
    }
    let sysctl = output(
        "/usr/sbin/sysctl",
        &[
            "-n",
            "hw.model",
            "machdep.cpu.brand_string",
            "hw.memsize",
            "kern.boottime",
        ],
    );
    let sw_vers = output("/usr/bin/sw_vers", &["-productVersion"]);
    let displays = output(
        "/usr/sbin/system_profiler",
        &["-json", "SPDisplaysDataType"],
    );
    parse(&sysctl, &sw_vers, &displays, now_unix)
}
