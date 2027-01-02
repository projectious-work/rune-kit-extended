//! The scene drawing trial (F-58): plays scenes of growing size in this window and says how fast
//! they are drawn. The user starts it and copies the result.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, Tx, TxHandler, col, row, text};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::flat::{Figure, Object2, Scene2};
use rune_kit_extended_scene::solid::{Mesh, Object3, Points, Scene3, Shape};
use rune_kit_extended_scene::{
    SceneError, SceneState2, SceneState3, SceneView2, SceneView3, Stage, Tone,
};

use super::App;

/// Seconds before a scene counts, and seconds that count.
const WARM: f64 = 1.0;
const COUNTS: f64 = 5.0;
/// A scene is fast enough if 95 of 100 frames come within this many intervals of the screen.
const SLACK: f64 = 1.5;

/// One frame, as the window reports it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drawn {
    pub update_ms: f64,
    pub encode_ms: f64,
    pub refresh_hz: Option<f64>,
}

#[derive(Debug, Default)]
struct Log {
    counts: bool,
    drawn: Vec<Drawn>,
    gpu_ms: Vec<f64>,
}

/// Where the window puts its figures: what counts, and how many frames it ever drew.
#[derive(Clone, Debug, Default)]
pub struct Frames(Arc<Mutex<Log>>, Arc<AtomicU64>);

/// Seconds without a drawn frame after which a window counts as covered.
const STILL: f64 = 1.0;

/// Notices when a window is covered: the system then stops its drawing, but the clock goes on, and
/// a measurement would count frames that nobody drew.
#[derive(Debug, Default)]
pub struct Watch {
    drawn: u64,
    since: Option<f64>,
}

impl Watch {
    /// Whether nothing was drawn for a while.
    pub fn covered(&mut self, frames: &Frames, clock: f64) -> bool {
        let drawn = frames.1.load(Ordering::Relaxed);
        if self.since.is_none() || self.drawn != drawn {
            (self.drawn, self.since) = (drawn, Some(clock));
        }
        self.since.is_some_and(|since| clock - since > STILL)
    }
}

/// What a page says while its window is covered.
pub const COVERED: &str =
    "The measurement waits: bring this window to the front, nothing of it is drawn.";

/// Whether nearly every frame that counted was drawn.
pub fn all_drawn(drawn: usize, gaps: usize) -> bool {
    drawn * 10 >= gaps * 9
}

impl Frames {
    fn with<R>(&self, f: impl FnOnce(&mut Log) -> R) -> R {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Forgets everything and stops counting.
    pub fn clear(&self) {
        self.with(|log| *log = Log::default());
    }

    /// Counts from now on.
    pub fn count(&self) {
        self.with(|log| log.counts = true);
    }

    /// What was counted, and stops counting: the frames and the times of the graphics card.
    pub fn take(&self) -> (Vec<Drawn>, Vec<f64>) {
        let log = self.with(std::mem::take);
        (log.drawn, log.gpu_ms)
    }

    pub fn frame(&self, drawn: Drawn) {
        self.1.fetch_add(1, Ordering::Relaxed);
        self.with(|log| {
            if log.counts {
                log.drawn.push(drawn);
            }
        });
    }

    pub fn gpu(&self, ms: f64) {
        self.with(|log| {
            if log.counts {
                log.gpu_ms.push(ms);
            }
        });
    }
}

/// The scenes of the trial.
const LOADS: [&str; 8] = [
    "3D, 1 object",
    "3D, 1 000 objects",
    "3D, 10 000 objects",
    "3D, 1 000 moving objects",
    "3D, surface with 1 000 000 triangles",
    "3D, 100 000 points",
    "2D, 10 000 objects",
    "2D, 1 000 moving objects",
];

enum Content {
    Solid(Scene3),
    Flat(Scene2),
}

/// The figures of one scene.
#[derive(Clone, Debug)]
struct Figures {
    name: &'static str,
    per_second: f64,
    gap_p95: f64,
    app_p95: f64,
    gpu_p95: Option<f64>,
    fast: bool,
}

/// A scene that plays now.
struct Run {
    at: usize,
    since: Option<f64>,
    last: f64,
    gaps: Vec<f64>,
}

pub struct Trial {
    pub frames: Frames,
    solid: Scene3,
    solid_state: SceneState3,
    flat: Scene2,
    flat_state: SceneState2,
    is_flat: bool,
    run: Option<Run>,
    watch: Watch,
    covered: bool,
    results: Vec<Figures>,
    size: [f32; 2],
}

fn grid_place(at: usize, side: usize, apart: f32) -> [f32; 2] {
    let middle = (side as f32 - 1.0) / 2.0;
    let place = |n: usize| (n as f32 - middle) * apart;
    [place(at % side), place(at / side)]
}

fn cubes(count: usize, time: f32) -> Result<Vec<Object3>, SceneError> {
    let mesh = Arc::new(Mesh::cuboid([0.7; 3])?);
    let side = (count as f64).sqrt().ceil() as usize;
    let cube = |at: usize| {
        let [x, z] = grid_place(at, side, 1.0);
        let up = ((x + z) * 0.4 + time * 2.0).sin() + 1.4;
        let object = Object3::new(
            Id::new(at.to_string()),
            "Cube",
            Shape::from(Arc::clone(&mesh)),
        );
        object
            .at([x, up, z])
            .turn_about([0.0, 1.0, 0.0], time + x)
            .tone(Tone::Series((at % 5) as u8))
    };
    Ok((0..count).map(cube).collect())
}

fn discs(count: usize, time: f32) -> Vec<Object2> {
    let side = (count as f64).sqrt().ceil() as usize;
    let disc = |at: usize| {
        let [x, y] = grid_place(at, side, 10.0);
        let figure = if at.is_multiple_of(2) {
            Figure::Circle { radius: 3.6 }
        } else {
            Figure::Box {
                width: 7.0,
                height: 5.0,
                corner: 1.2,
            }
        };
        let object = Object2::new(Id::new(at.to_string()), "Figure", figure);
        object
            .at([x + (time * 2.0 + y).sin() * 2.0, y])
            .turn(time + x)
            .tone(Tone::Series((at % 5) as u8))
    };
    (0..count).map(disc).collect()
}

/// 708 times 708 places make a little less than a million triangles.
fn surface() -> Result<Mesh, SceneError> {
    const SIDE: u16 = 708;
    let places: Vec<f32> = (0..SIDE).map(|i| f32::from(i) * 0.03).collect();
    let height = |x: f32, z: f32| (x * 0.9).sin() * (z * 0.7).cos() + 1.0;
    let row = |z: &f32| places.iter().map(|x| height(*x, *z)).collect::<Vec<_>>();
    let heights: Vec<f32> = places.iter().flat_map(row).collect();
    let values: Vec<f32> = heights.iter().map(|h| h / 2.0).collect();
    Mesh::surface(&places, &places, &heights, &values)
}

fn cloud() -> Result<Points, SceneError> {
    let point = |i: u32| {
        let (t, layer) = ((i % 1000) as f32 / 1000.0, (i / 1000) as f32 / 100.0);
        let round = t * std::f32::consts::TAU * 3.0 + layer * 6.0;
        let far = 2.0 + 6.0 * layer + (t * 40.0).sin() * 0.4;
        [
            round.cos() * far,
            t * 6.0 + (layer * 30.0).sin(),
            round.sin() * far,
        ]
    };
    let places: Vec<[f32; 3]> = (0..100_000).map(point).collect();
    let values = places.iter().map(|p| (p[1] + 1.0) / 8.0).collect();
    Points::new(places, Some(values), 0.03)
}

fn load(at: usize, time: f32) -> Result<Content, SceneError> {
    let one = |shape: Shape| vec![Object3::new(Id::new("one"), "One", shape).tone(Tone::Ramp)];
    let objects = match at {
        0 => cubes(1, 0.0)?,
        1 => cubes(1_000, 0.0)?,
        2 => cubes(10_000, 0.0)?,
        3 => cubes(1_000, time)?,
        4 => one(surface()?.into()),
        5 => one(cloud()?.into()),
        6 => return Ok(Content::Flat(Scene2::new(discs(10_000, 0.0))?)),
        _ => return Ok(Content::Flat(Scene2::new(discs(1_000, time))?)),
    };
    Ok(Content::Solid(Scene3::new(objects)?))
}

/// The value that 95 of 100 stay below.
pub fn p95(mut all: Vec<f64>) -> Option<f64> {
    all.sort_by(f64::total_cmp);
    let at = (all.len() * 95).div_ceil(100).checked_sub(1)?;
    all.get(at).copied()
}

impl Trial {
    pub fn new() -> Trial {
        Trial {
            frames: Frames::default(),
            solid: Scene3::default(),
            solid_state: SceneState3::new("trial/solid"),
            flat: Scene2::default(),
            flat_state: SceneState2::new("trial/flat"),
            is_flat: false,
            run: None,
            watch: Watch::default(),
            covered: false,
            results: Vec::new(),
            size: [0.0; 2],
        }
    }

    pub fn window(&mut self, size: [f32; 2]) {
        self.size = size;
    }

    fn start(&mut self) {
        self.results.clear();
        self.begin(0);
    }

    fn begin(&mut self, at: usize) {
        self.frames.with(|log| *log = Log::default());
        self.show(at, 0.0);
        (self.solid_state, self.flat_state) = (
            SceneState3::new("trial/solid"),
            SceneState2::new("trial/flat"),
        );
        self.run = Some(Run {
            at,
            since: None,
            last: 0.0,
            gaps: Vec::new(),
        });
    }

    fn show(&mut self, at: usize, time: f32) {
        // The scenes are made here from numbers that fit.
        match load(at, time) {
            Ok(Content::Solid(scene)) => (self.solid, self.is_flat) = (scene, false),
            Ok(Content::Flat(scene)) => (self.flat, self.is_flat) = (scene, true),
            Err(error) => debug_assert!(false, "{error}"),
        }
    }

    pub fn rest(&mut self) {
        self.run = None;
    }

    /// Moves the scene that plays, and goes on to the next one.
    pub fn frame(&mut self, clock: f64) -> bool {
        let Some(run) = &mut self.run else {
            self.watch = Watch::default();
            return false;
        };
        self.covered = self.watch.covered(&self.frames, clock);
        if self.covered {
            // This scene starts again once the window shows.
            (run.since, run.last) = (None, 0.0);
            run.gaps.clear();
            self.frames.clear();
            return true;
        }
        let since = *run.since.get_or_insert(clock);
        let time = clock - since;
        if time > WARM {
            if run.last > 0.0 {
                run.gaps.push((clock - run.last) * 1000.0);
            }
            run.last = clock;
            self.frames.with(|log| log.counts = true);
        }
        let at = run.at;
        if time > WARM + COUNTS {
            self.end();
            return true;
        }
        let time = time as f32;
        if at == 3 || at == 7 {
            self.show(at, time);
        }
        // Every frame shows something else, so that every frame is drawn.
        if self.is_flat {
            if let Some(mut camera) = self.flat_state.camera() {
                camera.center = [(time * 1.5).sin() * 40.0, 0.0];
                self.flat_state.set_camera(Some(camera));
            } else {
                let zoom = if at == 6 { 0.6 } else { 1.8 };
                let camera = rune_kit_extended_scene::flat::Camera2 {
                    center: [0.0; 2],
                    zoom,
                };
                self.flat_state.set_camera(Some(camera));
            }
        } else {
            let mut camera = self.solid_state.camera();
            if let Some(bounds) = self.solid.bounds() {
                camera.around = 0.6 + time * 0.4;
                camera.fit(bounds, [16.0, 9.0], 0.0);
            }
            self.solid_state.set_camera(camera);
        }
        true
    }

    fn end(&mut self) {
        let Some(run) = self.run.take() else {
            return;
        };
        let log = self.frames.with(std::mem::take);
        let gaps = run.gaps;
        if !all_drawn(log.drawn.len(), gaps.len()) {
            self.begin(run.at);
            return;
        }
        let total: f64 = gaps.iter().sum();
        let refresh = log.drawn.iter().filter_map(|d| d.refresh_hz).next_back();
        let per_second = gaps.len() as f64 / (total / 1000.0).max(1e-3);
        let gap_p95 = p95(gaps).unwrap_or(f64::INFINITY);
        let app = log.drawn.iter().map(|d| d.update_ms + d.encode_ms);
        self.results.push(Figures {
            name: LOADS[run.at],
            per_second,
            gap_p95,
            app_p95: p95(app.collect()).unwrap_or(0.0),
            gpu_p95: p95(log.gpu_ms),
            fast: gap_p95 <= SLACK * 1000.0 / refresh.unwrap_or(60.0).clamp(60.0, 120.0),
        });
        if run.at + 1 < LOADS.len() {
            self.begin(run.at + 1);
        }
    }

    /// The result as text, to be sent to whoever asked for it.
    pub fn report(&self) -> String {
        let place = if cfg!(target_arch = "wasm32") {
            "browser"
        } else {
            std::env::consts::OS
        };
        let build = if cfg!(debug_assertions) {
            "debug, not for a verdict"
        } else {
            "release"
        };
        let [wide, high] = self.size;
        let mut out = format!(
            "scene trial 1 | {place} | {build} | window {wide:.0} x {high:.0}\n\
             scene | frames/s | gap p95 ms | app p95 ms | gpu p95 ms | fast enough\n",
        );
        for r in &self.results {
            let gpu = r.gpu_p95.map_or("-".to_owned(), |ms| format!("{ms:.2}"));
            out += &format!(
                "{} | {:.1} | {:.2} | {:.2} | {gpu} | {}\n",
                r.name,
                r.per_second,
                r.gap_p95,
                r.app_p95,
                if r.fast { "yes" } else { "no" },
            );
        }
        out
    }
}

fn lines(trial: &Trial, kit: &Kit) -> El {
    let space = kit.ext::<Design>().spacing();
    let word = |words: String| text(words).font(kit.ty.ui).color(kit.c.text_base);
    let rows = trial.results.iter().map(|r| {
        let verdict = if r.fast { "fast enough" } else { "too slow" };
        let figures = format!(
            "{:.0} frames/s, 95% within {:.1} ms",
            r.per_second, r.gap_p95
        );
        row()
            .flex_wrap()
            .gap(space.related)
            .child(word(r.name.to_owned()).w(280.0))
            .child(word(figures).w(260.0))
            .child(word(verdict.to_owned()).color(if r.fast {
                kit.c.text_muted
            } else {
                kit.c.text_base
            }))
    });
    col().gap(space.control).children(rows)
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let (trial, space) = (&app.trial, kit.ext::<Design>().spacing());
    let page = col().grow(1.0).self_stretch().min_h(0.0).gap(space.group);
    let muted = |words: String| text(words).font(kit.ty.ui).color(kit.c.text_muted).wrap();
    if let Some(run) = &trial.run {
        let words = if trial.covered {
            COVERED.to_owned()
        } else {
            format!("{} of {}: {}", run.at + 1, LOADS.len(), LOADS[run.at])
        };
        let scene = if trial.is_flat {
            SceneView2::new(
                "Trial",
                stage,
                |a: &App| &a.trial.flat,
                |a| &a.trial.flat_state,
                |a| &mut a.trial.flat_state,
            )
            .without_toolbar()
            .build(app, cx, kit)
        } else {
            SceneView3::new(
                "Trial",
                stage,
                |a: &App| &a.trial.solid,
                |a| &a.trial.solid_state,
                |a| &mut a.trial.solid_state,
            )
            .without_toolbar()
            .build(app, cx, kit)
        };
        return page.child(muted(words)).child(scene);
    }
    let start = Button::new("Start the trial")
        .on_press(|a: &mut App| a.trial.start())
        .build(kit)
        .key("trial/start");
    let copy = Button::new("Copy the result")
        .disabled(trial.results.is_empty())
        .on_press(TxHandler::new(|a: &mut App, tx: &mut Tx| {
            tx.copy(a.trial.report());
        }))
        .build(kit)
        .key("trial/copy");
    let help = "Plays eight scenes, about 50 seconds in all. Keep the window in front and do not \
                touch the computer until the result is there.";
    page.child(
        row()
            .flex_wrap()
            .gap(space.related)
            .child(start)
            .child(copy),
    )
    .child(muted(help.to_owned()))
    .child(lines(trial, kit))
}
