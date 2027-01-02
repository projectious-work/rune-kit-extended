//! The scenes of rune-kit-extended in a window or a browser: alone, linked with other views, as a
//! game and as a digital twin, and the trial that measures how fast they are drawn (F-58).

// The example shows what a host does; its numbers are small and known.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

mod app;

use app::{App, Drawn};
use rune_kit_extended::rune;
use rune_kit_extended::rune::compose::EffectRegistry;
use rune_kit_extended::rune::{AppSpec, FrameGate, FrameObservation};
use rune_kit_extended::view::theme_projectious;

const SIZE: (f32, f32) = (1200.0, 800.0);
const MIN_SIZE: (f32, f32) = (360.0, 560.0);

fn main() {
    let app = match App::new() {
        Ok(app) => app,
        Err(error) => {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "scene-gallery: {error}");
            return;
        }
    };
    let mut painters = EffectRegistry::new();
    app.stage.install(&mut painters);
    // Only the page that measures counts them.
    let logs = [app.trial.frames.clone(), app.forest.frames()];
    let (frames, times) = (logs.clone(), logs);
    let mut spec = AppSpec::without_init("rune-kit-extended scenes", SIZE, app::view);
    spec.min_size = Some(MIN_SIZE);
    spec.fonts = theme_projectious::FONTS;
    spec.poll = Some(app::poll);
    let app: rune::App<App> = spec
        .with_state(app)
        .effect_compositor(painters)
        .on_frame_encoded(move |frame| {
            let drawn = Drawn {
                update_ms: frame.update_ms().unwrap_or(0.0),
                encode_ms: frame.encode_ms().unwrap_or(0.0),
                refresh_hz: frame.refresh_hz(),
            };
            for log in &frames {
                log.frame(drawn);
            }
        })
        .on_frame_observation_when(FrameGate::new(true), move |observation| {
            if let FrameObservation::GpuTime(gpu) = observation {
                for log in &times {
                    log.gpu(f64::from(gpu.gpu_us) / 1000.0);
                }
            }
        });
    app.run();
}
