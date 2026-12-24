//! The gallery: every part of rune-kit-extended that exists so far, in a window or a browser
//! (`gallery-application@v1`, `docs/gallery.md`).

#[path = "app.rs"]
mod app;
#[cfg(not(target_arch = "wasm32"))]
mod native;

use app::{Frame, Gallery, Log, Outcome, Report};
use rune::time::Instant;
use rune::{AppSpec, FrameEncoded, FrameGate, FrameObservation, FrameOutcome, Tx};

/// `example.window`.
const TITLE: &str = "rune-kit-extended gallery";
const SIZE: (f32, f32) = (1200.0, 800.0);
const MIN_SIZE: (f32, f32) = (800.0, 560.0);

/// Runs once per frame and at each wake: the standard test and the indicator live on it.
fn poll(state: &mut Gallery, _: f64, tx: &mut Tx) -> bool {
    let tick = state.tick();
    if let Some(wake) = tick.wake {
        tx.wake_after(wake);
    }
    // In a browser the page stays; a native standard test ends the application (GAL-035).
    if tick.finished && !cfg!(target_arch = "wasm32") {
        tx.quit();
    }
    // A frame that is only wanted by the clock was asked for with `wake_after`; `true` would
    // rebuild the view on each and distort `update_ms`.
    let news = state.log().take_news();
    tick.changed || news
}

fn report(frame: &FrameEncoded) -> Report {
    let outcome = match frame.outcome() {
        FrameOutcome::Drawn => Outcome::Drawn,
        FrameOutcome::Unchanged => Outcome::Unchanged,
        _ => Outcome::Skipped,
    };
    let stats = frame.gpu_stats();
    Report {
        started: frame.started().unwrap_or_else(|| frame.at()),
        frame: Frame {
            t: 0.0,
            seq: frame.seq(),
            outcome,
            gap_ms: None,
            update_ms: frame.update_ms(),
            encode_ms: frame.encode_ms(),
            input_ms: frame.input_to_frame().map(|d| d.as_secs_f64() * 1000.0),
            refresh_hz: frame.refresh_hz(),
            skipped: frame.skipped().map(|s| format!("{s:?}").to_lowercase()),
            draw_calls: stats.map(|s| u64::from(s.draw_calls)),
            passes: stats.map(|s| u64::from(s.render_passes)),
        },
    }
}

fn run(gallery: Gallery, main_start: Instant) -> Result<(), String> {
    let log: Log = gallery.log().clone();
    let mut spec = AppSpec::without_init(TITLE, SIZE, app::view);
    spec.min_size = Some(MIN_SIZE);
    spec.poll = Some(poll);
    spec.on_key = Some(app::on_key);
    spec.setup = Some(|state: &mut Gallery, waker| state.log().set_waker(waker));
    let gate = FrameGate::new(log.running());
    log.set_gate(gate.clone());
    let frames = log.clone();
    let times = log;
    let app = spec
        .with_state(gallery)
        // Rune reads options of its own from the arguments; the gallery's are read already.
        .args([])
        .on_frame_encoded(move |frame| frames.frame(report(frame), main_start))
        .on_frame_observation_when(gate, move |observation| {
            if let FrameObservation::GpuTime(gpu) = observation {
                times.gpu_time(gpu.seq, f64::from(gpu.gpu_us) / 1000.0);
            }
        });
    start(app)
}

#[cfg(target_arch = "wasm32")]
fn start(app: rune::App<Gallery>) -> Result<(), String> {
    app.run();
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn start(app: rune::App<Gallery>) -> Result<(), String> {
    app.on_quit_request(|state: &mut Gallery, _| {
        state.log().stop(app::Reason::Closed);
        rune::QuitResponse::Quit
    })
    .try_run()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    let main_start = Instant::now();
    if let Err(error) = run(Gallery::new(), main_start) {
        web_sys::console::error_1(&error.into());
    }
}

#[cfg(not(target_arch = "wasm32"))]
// The measure of start_ms begins here.
#[allow(clippy::disallowed_methods)]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    let main_start = Instant::now();
    let options = match native::parse(std::env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            let _ = std::io::Write::write_all(
                &mut std::io::stdout(),
                format!("{}\n", native::USAGE).as_bytes(),
            );
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            native::complain(&format!("{error}\n{}", native::USAGE));
            return ExitCode::from(2);
        }
    };
    let mut gallery = Gallery::new();
    if let Some(path) = &options.record {
        let log = gallery.log().clone();
        if let Err(error) = native::create(&log, path) {
            native::complain(&format!("cannot create {}: {error}", path.display()));
            return ExitCode::from(1);
        }
        gallery.start_recording(options.standard_test, options.host);
        native::record_panics(log.clone());
        native::write_in_background(log);
    }
    let log = gallery.log().clone();
    let result = run(gallery, main_start);
    // The window was closed; after a standard test the recording has ended already.
    log.stop(app::Reason::Closed);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            native::complain(&error);
            ExitCode::from(1)
        }
    }
}
