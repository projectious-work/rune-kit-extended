//! The host of the gallery, the same for the example and for the apps of phones (`examples/mobile`):
//! the window, the fonts and the measurements of each frame.

use crate::app::{self, Frame, Gallery, Log, Outcome, Report, loading};
use rune::time::Instant;
use rune::{AppSpec, FrameEncoded, FrameGate, FrameObservation, FrameOutcome};
use rune_kit_extended::view::theme_projectious;

/// `example.window`.
const TITLE: &str = "rune-kit-extended gallery";
const SIZE: (f32, f32) = (1200.0, 800.0);
const MIN_SIZE: (f32, f32) = (800.0, 560.0);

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

/// Shows `gallery` until its window closes; on a phone it does not come back. `for_rune` are options
/// of Rune itself.
///
/// # Errors
///
/// Why there is no window.
pub fn run(gallery: Gallery, main_start: Instant, for_rune: Vec<String>) -> Result<(), String> {
    let log: Log = gallery.log().clone();
    let mut spec = AppSpec::without_init(TITLE, SIZE, app::view);
    spec.min_size = Some(MIN_SIZE);
    spec.fonts = theme_projectious::FONTS;
    spec.poll = Some(app::poll);
    spec.on_key = Some(app::on_key);
    spec.setup = Some(|state: &mut Gallery, waker| {
        let diagrams = waker.clone();
        rune_kit_extended::rune_kit::mermaid::set_web_waker(move || diagrams());
        loading::set_waker(state, &waker);
        state.log().set_waker(waker);
    });
    let gate = FrameGate::new(log.running());
    log.set_gate(gate.clone());
    let frames = log.clone();
    let times = log;
    let app = app::hooks(spec.with_state(gallery))
        .titlebar(rune::Titlebar::new(app::BAR))
        // Without this, Rune would look for options of its own in those of the gallery.
        .args(for_rune)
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
