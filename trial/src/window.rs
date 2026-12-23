//! `run`: one workload in a window (`trial.window`, `trial.timing`). The plot is drawn by
//! [`PlotSurface`] and changed through its state only (`RTR-049`).

use std::cell::Cell;
use std::io::Write as _;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rune::{App, AppSpec, Cx, El, Tx, col};
use rune_kit::Kit;
use rune_kit_extended::view::render::{LabelPlace, PlotSurface};

use crate::figures::WARMUP_S;
use crate::results::redact;
use crate::scenario::Scenario;
use crate::workload::Workload;

/// The start of the line with which a run reports its figures to `measure`.
pub const REPORT: &str = "trial-child ";

/// How long a run may take beyond its time before it is given up as hung.
const PATIENCE_S: u64 = 60;

struct Trial {
    scenario: Scenario,
    seconds: u32,
    /// The start of `main`.
    start: Instant,
    /// When the first frame was drawn.
    first_frame: Rc<Cell<Option<Instant>>>,
    finished: Rc<Cell<bool>>,
}

/// Opens the window, plays the workload and quits. Returns `false` if the window closed before
/// the run's time was over.
///
/// # Errors
///
/// If the data are refused or Rune cannot open a window.
pub fn run(workload: Workload, seconds: u32, start: Instant) -> Result<bool, String> {
    let scenario = Scenario::new(workload).map_err(|e| format!("cannot make the data: {e}"))?;
    let first_frame = Rc::new(Cell::new(None));
    let finished = Rc::new(Cell::new(false));
    let drawn = Rc::clone(&first_frame);
    let trial = Trial {
        scenario,
        seconds,
        start,
        first_frame,
        finished: Rc::clone(&finished),
    };
    watchdog(u64::from(WARMUP_S + seconds) + PATIENCE_S);
    let title = format!("rendering-trial {}", workload.id());
    let spec = AppSpec {
        poll: Some(poll),
        ..AppSpec::without_init(title, (1280.0, 800.0), view)
    };
    App::new(spec)
        .with_state(trial)
        // The command line is this program's own.
        .args(Vec::<String>::new())
        .on_frame_drawn(move |_| {
            if drawn.get().is_none() {
                drawn.set(Some(Instant::now()));
            }
        })
        .try_run()?;
    Ok(finished.get())
}

/// Ends a run whose window never draws, so that `measure` can go on.
fn watchdog(seconds: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        eprintln!("rendering-trial: the run did not end in time");
        std::process::exit(1);
    });
}

fn view(trial: &Trial, _: &mut Cx<Trial>) -> El {
    let plot = PlotSurface::new("plot", "Trial", &trial.scenario.plot)
        // As in the trial's own measurements, so that the numbers stay comparable.
        .labels(LabelPlace::Inside)
        .on_input(|trial: &mut Trial, input, _| {
            // A new viewport needs nothing from the host here.
            let _event = trial.scenario.plot.apply(input);
        })
        .build(&Kit::neutral(false));
    col().w_full().h_full().child(plot)
}

/// Once per frame: plays the script for the time since the first frame, or ends the run.
fn poll(trial: &mut Trial, _clock: f64, tx: &mut Tx) -> bool {
    // Keeps the window drawing at the display's rate.
    tx.wake_after(Duration::ZERO);
    let Some(first) = trial.first_frame.get() else {
        return false;
    };
    let t = first.elapsed().as_secs_f64();
    if t < f64::from(WARMUP_S + trial.seconds) {
        trial.scenario.step(t, trial.seconds);
        return true;
    }
    if !trial.finished.replace(true) {
        report(trial.start, first, tx.scale());
        tx.quit();
    }
    false
}

/// The line `measure` reads, written before the quit, after which the host may end the process.
fn report(start: Instant, first_frame: Instant, scale: f32) {
    let usage = procwatch::usage();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let peak = if cfg!(target_os = "macos") {
        usage.footprint_peak
    } else {
        usage.resident_peak
    };
    let figures = serde_json::json!({
        "start_ms": ms(first_frame.saturating_duration_since(start)),
        "wall_ms": ms(start.elapsed()),
        "cpu_ms": usage.cpu_time.map(ms),
        "memory_bytes": peak,
        "scale": scale,
    });
    let mut out = std::io::stdout().lock();
    let written = writeln!(out, "{REPORT}{figures}").and_then(|()| out.flush());
    if let Err(problem) = written {
        eprintln!("rendering-trial: {}", redact(&problem.to_string()));
    }
}
