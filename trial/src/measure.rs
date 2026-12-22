//! `measure`: every workload three times, each in a child process, then the results (`RTR-058`).

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::KeepAwakeGuard;
use serde_json::Value;

use crate::figures::{counted, parse_log};
use crate::machine::{self, Machine};
use crate::results::{Run, Session, civil, redact, sanitize_log};
use crate::window::REPORT;
use crate::workload::Workload;

const RUNS: u32 = 3;

/// What a finished child process left.
pub struct Child {
    /// It exited with 0.
    pub ok: bool,
    /// Its standard output.
    pub stdout: String,
}

/// Measures and writes the output directory. Returns `false` if a run failed.
///
/// # Errors
///
/// If the output directory or its files cannot be written.
pub fn measure(seconds: u32) -> Result<bool, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("the clock is before 1970: {e}"))?
        .as_secs();
    let program = std::env::current_exe().map_err(|e| format!("cannot find the program: {e}"))?;
    // A display that goes to sleep draws fewer frames. The parent holds this for the whole
    // session, so that the gaps between the runs are covered too.
    let _awake = keep_display_awake();
    let (_, stamp) = civil(now);
    let root = Path::new("trial-results");
    std::fs::create_dir_all(root).map_err(|e| format!("cannot create trial-results/: {e}"))?;
    let dir = root.join(stamp);
    std::fs::create_dir(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let machine = machine::read(now);
    let session = measure_with(&dir, civil(now).0, seconds, machine, |workload, log| {
        child(&program, workload, seconds, log)
    });
    let results = dir.join("results.toml");
    std::fs::write(&results, session.to_toml())
        .map_err(|e| format!("cannot write {}: {e}", results.display()))?;
    for row in session.rows() {
        println!("{row}");
    }
    println!("results: {}", dir.display());
    Ok(!session.failed())
}

/// Keeps the display from sleeping while the guard lives; on macOS a power assertion, which needs
/// no event loop and starts no program. Where that cannot be had, says so and returns `None`.
pub fn keep_display_awake() -> Option<KeepAwakeGuard> {
    KeepAwakeGuard::display("rendering trial")
        .map_err(|problem| {
            let problem = redact(&problem.to_string());
            eprintln!("rendering-trial: the display may go to sleep: {problem}");
        })
        .ok()
}

/// Makes every run with `start`, which gets the workload and the file for its frame log, and
/// writes the logs into `dir`.
pub fn measure_with(
    dir: &Path,
    date: String,
    seconds: u32,
    machine: Machine,
    mut start: impl FnMut(Workload, &Path) -> Child,
) -> Session {
    let mut runs = Vec::new();
    for workload in Workload::ALL {
        for n in 1..=RUNS {
            eprintln!("rendering-trial: {} {n} of {RUNS}", workload.id());
            let log = dir.join(format!("{}-{n}.jsonl", workload.id()));
            let child = start(workload, &log);
            let run = collect(workload, seconds, &log, &child);
            if run.failed {
                eprintln!("rendering-trial: {} {n} failed", workload.id());
            }
            runs.push(run);
        }
    }
    Session {
        date,
        release: !cfg!(debug_assertions),
        seconds,
        machine,
        runs,
    }
}

/// Reads a child's frame log, removes the paths from it, and takes the child's report.
fn collect(workload: Workload, seconds: u32, log: &Path, child: &Child) -> Run {
    let text = std::fs::read_to_string(log).map(|t| sanitize_log(&t));
    let mut frames = Vec::new();
    if let Ok(text) = text {
        frames = counted(&parse_log(&text), seconds);
        if std::fs::write(log, text).is_err() {
            // A log that cannot be cleaned must not stay (`RTR-073`).
            std::fs::remove_file(log).ok();
            frames.clear();
        }
    }
    let report = child
        .stdout
        .lines()
        .filter_map(|l| l.strip_prefix(REPORT))
        .find_map(|l| serde_json::from_str::<Value>(l).ok());
    let number = |name: &str| report.as_ref()?.get(name)?.as_f64();
    Run {
        workload,
        failed: !child.ok || report.is_none() || frames.is_empty(),
        frames,
        cpu_ms: number("cpu_ms"),
        wall_ms: number("wall_ms"),
        memory_bytes: report
            .as_ref()
            .and_then(|r| r.get("memory_bytes")?.as_u64()),
        start_ms: number("start_ms"),
        scale: number("scale").unwrap_or(1.0),
    }
}

/// Runs this program again for one workload, with Rune's frame log in `log`.
fn child(program: &Path, workload: Workload, seconds: u32, log: &Path) -> Child {
    let output = Command::new(program)
        .args(["run", workload.id(), "--seconds", &seconds.to_string()])
        .env("RUNE_FRAME_LOG", log)
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(out) => {
            // Passed on without paths, which Rune's messages can name.
            eprint!("{}", redact(&String::from_utf8_lossy(&out.stderr)));
            Child {
                ok: out.status.success(),
                stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            }
        }
        Err(problem) => {
            eprintln!("rendering-trial: cannot start a run: {problem}");
            Child {
                ok: false,
                stdout: String::new(),
            }
        }
    }
}
