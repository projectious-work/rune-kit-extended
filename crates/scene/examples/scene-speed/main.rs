//! How long one frame of a scene takes, without a window and so without the limit of a screen.
//!
//! `cargo run --release -p rune-kit-extended-scene --example scene-speed [part of a name]`
//!
//! Each scene plays 120 frames after 20 that do not count; every frame differs from the one before.
//! `host` is the time for changing the scene, `view` that of Rune and the scene view, `paint` that
//! of filling buffers and commands, `gpu` the wait until the graphics card is done.

// The example measures with the clock and is set by variables; its numbers are small and known.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

mod lit;
mod loads;

use std::time::Instant;

use loads::{App, LOADS};
use rune_kit_extended::rune::compose::{Compositor, EffectRegistry, Frame, StatelessCompositor};
use rune_kit_extended::rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune_kit_extended::rune::wgpu::PollType;
use rune_kit_extended::rune::{Env, Runtime};
use rune_kit_extended_scene::Stage;

const POINTS: (f32, f32) = (1200.0, 800.0);
const WARM: usize = 20;
const COUNTS: usize = 120;
/// The parts of a frame, in the order of the columns.
const PARTS: usize = 4;

type Failure = Box<dyn std::error::Error>;

/// The value that `part` of 100 stay below.
fn percentile(all: &[f64], part: usize) -> f64 {
    let mut all = all.to_vec();
    all.sort_by(f64::total_cmp);
    let at = (all.len() * part).div_ceil(100).max(1) - 1;
    all.get(at).copied().unwrap_or(0.0)
}

fn play(load: usize, counts: usize, scale: f32) -> Result<Vec<[f64; PARTS]>, Failure> {
    let stage = Stage::new();
    let mut painters = EffectRegistry::new();
    stage.install(&mut painters);
    let mut painters = StatelessCompositor::new(painters);
    let features = Compositor::<App>::features(&painters);
    let gpu = Gpu::try_with_features(Gpu::instance(), None, features)
        .map_err(|error| format!("no graphics card: {error:?}"))?;
    let app = App::new(load, stage)?;
    let mut rt = Runtime::new(app, loads::view, POINTS, Env::new(false, scale));
    let mut ui = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    ui.attach_text(&mut rt.text.atlas);
    let size = ((POINTS.0 * scale) as u32, (POINTS.1 * scale) as u32);
    let off = Offscreen::new(&gpu.device, size.0, size.1);
    let dt = 1.0 / 60.0;
    let mut frames = Vec::with_capacity(counts);
    for at in 0..WARM + counts {
        let start = Instant::now();
        rt.state.step(at as f32 * dt as f32)?;
        let changed = Instant::now();
        rt.invalidate();
        rt.frame(dt);
        let viewed = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        painters.render(&mut Frame {
            device: &gpu.device,
            queue: &gpu.queue,
            encoder: &mut encoder,
            target: &off.view,
            format: OFFSCREEN_FORMAT,
            size,
            dt,
            update_ms: 0.0,
            rt: &mut rt,
            ui: &mut ui,
        });
        ui.submit(&gpu.queue, encoder);
        let painted = Instant::now();
        gpu.device.poll(PollType::wait_indefinitely())?;
        let times = [
            changed - start,
            viewed - changed,
            painted - viewed,
            painted.elapsed(),
        ];
        if at >= WARM {
            frames.push(times.map(|time| time.as_secs_f64() * 1000.0));
        }
    }
    Ok(frames)
}

fn main() -> Result<(), Failure> {
    let wanted = std::env::args().nth(1).unwrap_or_default();
    let counts = std::env::var("FRAMES").ok().and_then(|n| n.parse().ok());
    let counts = counts.unwrap_or(COUNTS);
    // Pixels for each point; a small number leaves the graphics card little to do.
    let scale = std::env::var("PIXELS").ok().and_then(|n| n.parse().ok());
    let scale = scale.unwrap_or(2.0);
    let build = if cfg!(debug_assertions) {
        "debug, not for a verdict"
    } else {
        "release"
    };
    println!(
        "scene speed 2 | {} | {build} | {} x {} pixels",
        std::env::consts::OS,
        POINTS.0 * scale,
        POINTS.1 * scale
    );
    println!(
        "scene | host ms | view ms | paint ms | gpu ms | cpu p95 ms | gpu p95 ms | frames/s possible"
    );
    for (load, name) in LOADS.iter().enumerate() {
        if !name.contains(&wanted) {
            continue;
        }
        let frames = play(load, counts, scale)?;
        let of = |part: usize| -> Vec<f64> {
            frames.iter().filter_map(|f| f.get(part).copied()).collect()
        };
        let parts: Vec<f64> = (0..PARTS).map(|part| percentile(&of(part), 50)).collect();
        let cpu: Vec<f64> = frames.iter().map(|[a, b, c, _]| a + b + c).collect();
        // The processor and the graphics card work on two frames at the same time.
        let long = percentile(&cpu, 50).max(percentile(&of(3), 50));
        let parts: Vec<String> = parts.iter().map(|ms| format!("{ms:.2}")).collect();
        println!(
            "{name} | {} | {:.2} | {:.2} | {:.0}",
            parts.join(" | "),
            percentile(&cpu, 95),
            percentile(&of(3), 95),
            1000.0 / long.max(1e-3)
        );
    }
    Ok(())
}
