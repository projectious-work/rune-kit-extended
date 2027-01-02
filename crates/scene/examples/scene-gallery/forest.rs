//! A wide landscape with woods, meadows and water, drawn to look real: a tour through it, a walk of
//! one's own, and a measurement of how fast this computer draws it.

use std::sync::Arc;

use rune_kit_extended::rune::{Cx, El, Tx, TxHandler, col, row, text};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, Kit, SegmentedControl};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::land::{LandDetail, LandPlan, LandTimes, Landscape, Weather};
use rune_kit_extended_scene::solid::{Camera3, Lens, Scene3};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage, Tool};

use super::trial::{COVERED, Frames, Watch, all_drawn, p95};
use super::{App, scans};

const TIMES: [&str; 4] = ["Morning", "Noon", "Afternoon", "Evening"];
/// Around from the north and up, in degrees.
const SUNS: [[f32; 2]; 4] = [[78.0, 17.0], [165.0, 54.0], [238.0, 38.0], [275.0, 7.0]];
const DETAILS: [(&str, LandDetail); 3] = [
    ("Low", LandDetail::LOW),
    ("Medium", LandDetail::MEDIUM),
    ("High", LandDetail::HIGH),
];
const TREES: [(&str, u32); 3] = [
    ("1 million", 1_000_000),
    ("4 million", 4_000_000),
    ("10 million", 10_000_000),
];

/// The places of the tour.
const SHOTS: [&str; 7] = [
    "On the path",
    "Close to the ground",
    "By the lake",
    "Over the tree tops",
    "A clearing from above",
    "The whole valley",
    "In the meadow",
];
/// Seconds at each place.
pub const STAY: f32 = 11.0;
/// Seconds at each place of a measurement, before it counts and while it does.
const WARM: f64 = 1.5;
const COUNTS: f64 = 5.0;
/// Seconds after that in which each step of the graphics card is measured by itself, and how many
/// of them do not count.
const STEPS: f64 = 2.5;
const SETTLES: f64 = 0.5;
/// The times of day of a measurement: short shadows and long ones.
const LIGHTS: [usize; 2] = [1, 0];
/// How high the eye of somebody who walks is.
const EYE: f32 = 1.7;

/// What the camera does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Tour,
    Walk,
    Fly,
}

const MODES: [(&str, Mode); 3] = [
    ("Tour", Mode::Tour),
    ("Walk", Mode::Walk),
    ("Fly", Mode::Fly),
];

/// The figures of one place.
#[derive(Clone, Debug)]
struct Figures {
    time: &'static str,
    name: &'static str,
    per_second: f64,
    gap_p95: f64,
    app_p95: f64,
    gpu: Option<f64>,
    steps: Option<LandTimes>,
}

/// What a measurement does at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// It counts frames.
    Whole,
    /// It measures each step, before and after they settle.
    Settles,
    Steps,
}

/// A measurement that runs.
struct Run {
    /// Which place in which light.
    at: usize,
    part: Part,
    since: Option<f64>,
    last: f64,
    gaps: Vec<f64>,
}

impl Run {
    /// The time of day that it shows.
    fn time(&self) -> usize {
        LIGHTS[(self.at / SHOTS.len()).min(LIGHTS.len() - 1)]
    }
}

/// A landscape that grows, beside the window where the system has threads.
type Growing = std::sync::mpsc::Receiver<Result<Landscape, SceneError>>;

fn grow(old: Option<Arc<Landscape>>, trees: u32) -> Growing {
    let (send, growing) = std::sync::mpsc::channel();
    let work = move || {
        let land = match old {
            Some(land) => land.replant(trees),
            None => Landscape::grow_with(LandPlan::new().trees(trees), scans::load()),
        };
        // Nobody waits for it once the window is closed.
        drop(send.send(land));
    };
    #[cfg(not(target_family = "wasm"))]
    #[allow(clippy::disallowed_methods)]
    std::thread::spawn(work);
    #[cfg(target_family = "wasm")]
    work();
    growing
}

pub struct Forest {
    stage: Stage,
    /// Nothing until somebody opens the page, because it takes some seconds.
    land: Option<Arc<Landscape>>,
    growing: Option<Growing>,
    /// The choice of trees that was planted last.
    planted: usize,
    /// How many frames showed the words that it grows.
    waits: u8,
    pub scene: Scene3,
    state: SceneState3,
    pub mode: Mode,
    pub time: usize,
    pub detail: usize,
    pub trees: usize,
    clock: Option<f64>,
    /// Seconds of the wind, and of the tour.
    seconds: f32,
    pub tour: f32,
    frames: Frames,
    run: Option<Run>,
    watch: Watch,
    covered: bool,
    results: Vec<Figures>,
    window: [f32; 2],
    failed: Option<SceneError>,
}

/// A direction from angles in degrees: around from the north, and up.
fn way(around: f32, up: f32) -> [f32; 3] {
    let (around, up) = (around.to_radians(), up.to_radians());
    [around.sin() * up.cos(), up.sin(), -around.cos() * up.cos()]
}

/// The camera of a place of the tour after some seconds there.
fn shot(land: &Landscape, at: usize, t: f32) -> Option<Camera3> {
    let over = |x: f32, z: f32, above: f32| [x, land.height(x, z).max(0.0) + above, z];
    let look = |from: [f32; 3], around: f32, up: f32| {
        let way = way(around, up);
        let to = std::array::from_fn(|axis| from[axis] + way[axis] * 10.0);
        Camera3::between(from, to)
    };
    let along = |x: f32, above: f32, ahead: f32| {
        let (here, there) = (land.path(x), land.path(x + ahead));
        let from = [here[0], here[1] + above, here[2]];
        Camera3::between(from, [there[0], there[1] + above * 1.05, there[2]])
    };
    let camera = match at {
        0 => along(-60.0 + t * 1.5, EYE, 9.0),
        1 => along(-330.0 + t * 0.5, 0.55, 5.0),
        2 => look(over(455.0 + t * 1.1, 150.0, 2.2), -22.0 + t * 2.0, 3.0),
        3 => look(over(-420.0 + t * 11.0, 300.0, 44.0), 62.0 + t, -12.0),
        4 => look(over(-880.0 + t * 7.0, 800.0, 90.0), 24.0, -17.0),
        5 => look(
            [-900.0 + t * 14.0, 330.0, 1050.0 - t * 6.0],
            28.0 + t * 0.8,
            -15.0,
        ),
        _ => look(over(240.0 + t * 0.5, -360.0, 1.5), 165.0 - t * 2.0, -1.0),
    }?;
    Some(Camera3 {
        lens: Lens::Perspective(0.92),
        ..camera
    })
}

impl Forest {
    pub fn new(stage: &Stage) -> Forest {
        Forest {
            stage: stage.clone(),
            land: None,
            growing: None,
            planted: 0,
            waits: 0,
            scene: Scene3::default(),
            state: SceneState3::new("forest"),
            mode: Mode::Tour,
            time: 0,
            detail: 1,
            trees: 0,
            clock: None,
            seconds: 0.0,
            tour: 0.0,
            frames: Frames::default(),
            run: None,
            watch: Watch::default(),
            covered: false,
            results: Vec::new(),
            window: [0.0; 2],
            failed: None,
        }
    }

    pub fn frames(&self) -> Frames {
        self.frames.clone()
    }

    pub fn window(&mut self, size: [f32; 2]) {
        self.window = size;
    }

    pub fn rest(&mut self) {
        (self.clock, self.run) = (None, None);
        self.stage.time_landscapes(false);
    }

    /// Plants the chosen number of trees.
    fn plant(&mut self) {
        let trees = TREES.get(self.trees).map_or(1_000_000, |own| own.1);
        self.planted = self.trees;
        self.growing = Some(grow(self.land.clone(), trees));
    }

    /// Takes the landscape once it has grown.
    fn take(&mut self) {
        match self.growing.as_ref().map(|own| own.try_recv()) {
            Some(Ok(Ok(land))) => (self.land, self.growing) = (Some(Arc::new(land)), None),
            Some(Ok(Err(error))) => (self.failed, self.growing) = (Some(error), None),
            _ => {}
        }
    }

    /// Moves the camera, the wind and the clouds. Before, the landscape has to grow.
    pub fn frame(&mut self, clock: f64) -> bool {
        if self.failed.is_some() {
            return false;
        }
        if self.land.is_none() {
            // The words that say so have to show first.
            self.waits = self.waits.saturating_add(1);
            if self.waits == 4 {
                self.plant();
            }
        }
        self.take();
        if self.land.is_none() {
            return true;
        }
        if self.planted != self.trees && self.growing.is_none() {
            self.plant();
        }
        let passed = self
            .clock
            .map_or(0.0, |last| (clock - last).clamp(0.0, 0.1)) as f32;
        self.clock = Some(clock);
        self.seconds += passed;
        self.measure(clock);
        self.show(passed);
        true
    }

    fn show(&mut self, passed: f32) {
        let Some(land) = self.land.clone() else {
            return;
        };
        if let Some(run) = &self.run {
            let t = (self.clock.unwrap_or(0.0) - run.since.unwrap_or(0.0)) as f32;
            if let Some(camera) = shot(&land, run.at % SHOTS.len(), t) {
                self.state.set_camera(camera);
            }
        } else if self.mode == Mode::Tour {
            self.tour = (self.tour + passed) % (STAY * SHOTS.len() as f32);
            if let Some(camera) = shot(&land, (self.tour / STAY) as usize, self.tour % STAY) {
                self.state.set_camera(camera);
            }
        } else {
            // Nobody walks below the ground or beyond the land.
            let mut camera = self.state.camera();
            let [x, y, z] = camera.place();
            let most = Landscape::SIDE / 2.0 - 60.0;
            let (to_x, to_z) = (x.clamp(-most, most), z.clamp(-most, most));
            let least = land.height(to_x, to_z).max(-0.4) + EYE;
            let to_y = if self.mode == Mode::Walk {
                // Small bumps do not shake the eye.
                y + (least - y) * (1.0 - (-passed * 9.0).exp())
            } else {
                y.clamp(least - 0.9, 900.0)
            };
            let target = &mut camera.target;
            *target = [
                target[0] + to_x - x,
                target[1] + to_y - y,
                target[2] + to_z - z,
            ];
            self.state.set_camera(camera);
        }
        let mut weather = Weather::new();
        let time = self.run.as_ref().map_or(self.time, Run::time);
        let [around, up] = SUNS.get(time).copied().unwrap_or(SUNS[1]);
        weather.sun = way(around, up);
        weather.seconds = self.seconds;
        weather.detail = DETAILS
            .get(self.detail)
            .map_or(LandDetail::MEDIUM, |own| own.1);
        if let Err(error) = self.scene.set_landscape(Some((land, weather))) {
            self.failed = Some(error);
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        let tool = if mode == Mode::Tour {
            Tool::Turn
        } else {
            Tool::Fly
        };
        self.state.set_tool(tool);
        if let (true, Some(land)) = (mode == Mode::Walk, &self.land) {
            // Near the path, and as it goes.
            let x = self.state.camera().place()[0].clamp(-1500.0, 1500.0);
            let (here, there) = (land.path(x), land.path(x + 8.0));
            let up = |at: [f32; 3]| [at[0], at[1] + EYE, at[2]];
            if let Some(camera) = Camera3::between(up(here), up(there)) {
                let lens = Lens::Perspective(0.92);
                self.state.set_camera(Camera3 { lens, ..camera });
            }
        }
    }

    pub fn start(&mut self) {
        self.results.clear();
        self.begin(0);
    }

    fn begin(&mut self, at: usize) {
        self.frames.clear();
        self.stage.time_landscapes(false);
        self.run = (at < SHOTS.len() * LIGHTS.len()).then_some(Run {
            at,
            part: Part::Whole,
            since: None,
            last: 0.0,
            gaps: Vec::new(),
        });
    }

    /// Goes on with a measurement, if one runs.
    fn measure(&mut self, clock: f64) {
        let Some(run) = &mut self.run else {
            self.watch = Watch::default();
            return;
        };
        self.covered = self.watch.covered(&self.frames, clock);
        if self.covered {
            // This place starts again once the window shows.
            (run.since, run.last) = (None, 0.0);
            run.gaps.clear();
            self.frames.clear();
            if run.part != Part::Whole {
                let at = run.at;
                self.results.pop();
                self.begin(at);
            }
            return;
        }
        let time = clock - *run.since.get_or_insert(clock);
        if run.part != Part::Whole {
            self.steps(time - WARM - COUNTS);
            return;
        }
        if time > WARM {
            if run.last > 0.0 {
                run.gaps.push((clock - run.last) * 1000.0);
            }
            run.last = clock;
            self.frames.count();
        }
        if time <= WARM + COUNTS {
            return;
        }
        let gaps = std::mem::take(&mut run.gaps);
        let (at, light) = (run.at, run.time());
        run.part = Part::Settles;
        let (drawn, mut gpu) = self.frames.take();
        if !all_drawn(drawn.len(), gaps.len()) {
            self.begin(at);
            return;
        }
        gpu.sort_by(f64::total_cmp);
        self.stage.time_landscapes(true);
        let total: f64 = gaps.iter().sum();
        let app = drawn.iter().map(|own| own.update_ms + own.encode_ms);
        self.results.push(Figures {
            time: TIMES[light],
            name: SHOTS[at % SHOTS.len()],
            per_second: gaps.len() as f64 / (total / 1000.0).max(1e-3),
            gap_p95: p95(gaps).unwrap_or(f64::INFINITY),
            app_p95: p95(app.collect()).unwrap_or(0.0),
            gpu: gpu.get(gpu.len() / 2).copied(),
            steps: None,
        });
    }

    /// Measures each step by itself, after the frames of a place were counted.
    fn steps(&mut self, time: f64) {
        let Some(run) = &mut self.run else {
            return;
        };
        if run.part == Part::Settles && time > SETTLES {
            run.part = Part::Steps;
            self.stage.time_landscapes(true);
        } else if time > STEPS {
            let next = run.at + 1;
            if let Some(own) = self.results.last_mut() {
                own.steps = self.stage.landscape_times();
            }
            self.begin(next);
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
        let [wide, high] = self.window;
        let trees = self.land.as_ref().map_or(0, |land| land.trees());
        let mut out = format!(
            "forest 2 | {place} | {build} | window {wide:.0} x {high:.0} | detail {} | \
             {trees} trees\ntime | place | frames/s | gap p95 ms | app p95 ms | gpu median ms | \
             steps ms: shadows | trees | plants | grass | ground | light | finish\n",
            DETAILS[self.detail.min(2)].0,
        );
        for own in &self.results {
            let gpu = own.gpu.map_or("-".to_owned(), |ms| format!("{ms:.2}"));
            let steps = own.steps.map_or("-".to_owned(), |t| {
                let all = [
                    t.shadows, t.trees, t.plants, t.grass, t.ground, t.light, t.finish,
                ];
                all.map(|ms| format!("{ms:.2}")).join(" | ")
            });
            out += &format!(
                "{} | {} | {:.1} | {:.2} | {:.2} | {gpu} | {steps}\n",
                own.time, own.name, own.per_second, own.gap_p95, own.app_p95
            );
        }
        out
    }

    /// The result of one time of day in a line: its slowest place, and where most time goes there.
    fn sum(&self, time: &str) -> Option<String> {
        let all = self.results.iter().filter(|own| own.time == time);
        let own = all.min_by(|a, b| a.per_second.total_cmp(&b.per_second))?;
        let (name, rate) = (own.name, own.per_second);
        let gpu = own.gpu;
        let gpu = gpu.map_or(String::new(), |ms| format!(", graphics {ms:.1} ms"));
        let steps = own.steps.map(|own| {
            let all = [
                ("shadows", own.shadows),
                ("trees", own.trees),
                ("plants", own.plants),
                ("grass", own.grass),
                ("ground", own.ground),
                ("light", own.light),
                ("finish", own.finish),
            ];
            let most = all.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
            most.map_or(String::new(), |(name, ms)| {
                format!(", most of it {name} with {ms:.1} ms")
            })
        });
        let steps = steps.unwrap_or_default();
        Some(format!(
            "{time}: slowest {name} with {rate:.0} frames/s{gpu}{steps}"
        ))
    }

    /// What the page says below its buttons.
    pub fn words(&self) -> String {
        if let Some(error) = &self.failed {
            return format!("The landscape cannot be shown: {error}");
        }
        let Some(land) = &self.land else {
            return "The landscape grows. This takes some seconds.".to_owned();
        };
        if let Some(run) = &self.run {
            if self.covered {
                return COVERED.to_owned();
            }
            let (at, all) = (run.at + 1, SHOTS.len() * LIGHTS.len());
            let (time, place) = (TIMES[run.time()], SHOTS[run.at % SHOTS.len()]);
            return format!("Measuring {at} of {all}: {time}, {place}");
        }
        if self.growing.is_some() {
            return "The trees grow.".to_owned();
        }
        let trees = land.trees() as f64 / 1e6;
        let place = match self.mode {
            Mode::Tour => SHOTS[((self.tour / STAY) as usize).min(SHOTS.len() - 1)],
            Mode::Walk => "W, A, S and D walk, dragging looks around",
            Mode::Fly => "W, A, S and D fly, E and Q go up and down, dragging looks around",
        };
        format!("{trees:.1} million trees on 16.8 square kilometres. {place}.")
    }
}

fn choice<const N: usize>(
    kit: &Kit,
    name: &str,
    key: &'static str,
    names: [&'static str; N],
    now: usize,
    pick: fn(&mut Forest, usize),
) -> El {
    SegmentedControl::new(&names, Some(now))
        .label(name)
        .fit()
        .key(key)
        .on_pick(move |a: &mut App, at, _| pick(&mut a.forest, at))
        .build(kit)
}

/// The buttons above the landscape.
fn controls(forest: &Forest, kit: &Kit) -> Vec<El> {
    let mode = MODES.iter().position(|own| own.1 == forest.mode);
    let names = MODES.map(|own| own.0);
    let mut all = vec![
        choice(
            kit,
            "Camera",
            "forest/mode",
            names,
            mode.unwrap_or(0),
            |f, at| {
                f.set_mode(MODES.get(at).map_or(Mode::Tour, |own| own.1));
            },
        ),
        choice(
            kit,
            "Time of day",
            "forest/time",
            TIMES,
            forest.time,
            |f, at| {
                f.time = at;
            },
        ),
    ];
    let names = DETAILS.map(|own| own.0);
    all.push(choice(
        kit,
        "Detail",
        "forest/detail",
        names,
        forest.detail,
        |f, at| {
            f.detail = at;
        },
    ));
    let names = TREES.map(|own| own.0);
    all.push(choice(
        kit,
        "Trees",
        "forest/trees",
        names,
        forest.trees,
        |f, at| {
            f.trees = at;
        },
    ));
    let measure = Button::new("Measure")
        .variant(ButtonVariant::Contrast)
        .disabled(forest.run.is_some() || forest.land.is_none() || forest.growing.is_some())
        .on_press(|a: &mut App| a.forest.start())
        .build(kit)
        .key("forest/measure");
    let copy = Button::new("Copy the result")
        .disabled(forest.results.is_empty() || forest.run.is_some())
        .on_press(TxHandler::new(|a: &mut App, tx: &mut Tx| {
            tx.copy(a.forest.report());
        }))
        .build(kit)
        .key("forest/copy");
    all.extend([measure, copy]);
    all
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let forest = &app.forest;
    let scene = SceneView3::new(
        "Landscape",
        stage,
        |a: &App| &a.forest.scene,
        |a| &a.forest.state,
        |a| &mut a.forest.state,
    )
    .flying()
    .without_toolbar();
    let scene = if forest.mode == Mode::Tour || forest.run.is_some() {
        scene.guided()
    } else {
        scene
    };
    let muted = |words: String| text(words).font(kit.ty.ui).color(kit.c.text_muted).wrap();
    let mut results = Vec::new();
    if forest.run.is_none() {
        let times = LIGHTS.iter().filter_map(|at| TIMES.get(*at));
        results.extend(times.filter_map(|time| forest.sum(time)).map(muted));
    }
    let results = row().flex_wrap().gap(space.group).children(results);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.related)
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(space.related)
                .children(controls(forest, kit)),
        )
        .child(muted(forest.words()))
        .child(results)
        .child(scene.build(app, cx, kit))
}
