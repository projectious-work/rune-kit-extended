//! A digital twin: a simulated production line in a 3D scene, a table, a live chart and the plan of
//! its maintenance. All of them share one selection.

use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended::model::base::{Id, LinkContext};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Live, Mark, Series};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Finite, RowSource};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{Cx, El, col, row, text};
use rune_kit_extended::rune_kit::{Button, Kit, SegmentedControl};
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::grid::{DataGrid, DataGridEvent, DataGridState};
use rune_kit_extended::view::planning::{GanttEvent, GanttState, GanttView};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::solid::{Mesh, Object3, Scene3, Shape as Form};
use rune_kit_extended_scene::{SceneError, SceneEvent, SceneState3, SceneView3, Stage, Tone};
use rune_kit_extended_sim::physics::d3::{Body, Shape, World};
use rune_kit_extended_sim::{Digest, Model, Settings, SimError, Simulation, Step};

use super::App;

const STEP: Duration = Duration::from_millis(20);
/// Name and seconds for one part of each machine.
const MACHINES: [(&str, &str, f64); 5] = [
    ("infeed", "Infeed", 1.6),
    ("mill", "Mill", 2.0),
    ("drill", "Drill", 1.8),
    ("check", "Check", 1.4),
    ("pack", "Packing", 1.7),
];
const COUNT: usize = MACHINES.len();
/// Parts that wait before a machine at most.
const BELT: usize = 4;
/// From the middle of one machine to that of the next.
const APART: f32 = 3.0;
/// Parts in the bin before it is emptied.
const BIN: usize = 24;
const PART: f32 = 0.32;
const FIRST_HEAT: f64 = 22.0;
/// How often the chart gets a value, in steps.
const EVERY: u64 = 10;

/// What a machine does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    /// Seconds left for the part in it.
    Works(f64),
    /// It has no part.
    Waits,
    /// The next belt is full.
    Blocked,
    /// It broke down and needs someone.
    Broken,
    /// Someone switched it off.
    Off,
}

impl Work {
    fn name(self) -> &'static str {
        match self {
            Work::Works(_) => "running",
            Work::Waits => "waiting",
            Work::Blocked => "blocked",
            Work::Broken => "broken",
            Work::Off => "off",
        }
    }

    fn tone(self) -> Tone {
        match self {
            Work::Works(_) => Tone::Good,
            Work::Waits | Work::Off => Tone::Neutral,
            Work::Blocked => Tone::Warning,
            Work::Broken => Tone::Critical,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Switches a machine off or on, or repairs it.
    Toggle(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    work: Work,
    heat: f64,
    /// Parts that wait before it.
    belt: usize,
    done: u32,
}

/// The line and the bin into which the finished parts fall.
struct Line {
    machines: [Machine; COUNT],
    bin: World<u32>,
    /// The first and the next part in the bin.
    parts: [u32; 2],
}

/// Where a part in the bin is and how it is turned.
type Placed = ([f32; 3], [f32; 4]);

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    machines: [Machine; COUNT],
    bin: Vec<(u32, Placed)>,
}

/// Where a machine stands.
fn stand(machine: usize) -> f32 {
    (machine as f32 - (COUNT as f32 - 1.0) / 2.0) * APART
}

/// The middle of the bin.
const fn bin_at() -> [f32; 3] {
    [(COUNT as f32) / 2.0 * APART + 0.4, 0.0, 0.0]
}

impl Line {
    fn new() -> Result<Line, SimError> {
        let mut bin = World::new([0.0, -9.81, 0.0], STEP)?;
        let [x, _, z] = bin_at();
        let walls = [
            ([x, -0.1, z], [1.0, 0.1, 1.0]),
            ([x - 1.0, 0.5, z], [0.05, 0.5, 1.0]),
            ([x + 1.0, 0.5, z], [0.05, 0.5, 1.0]),
            ([x, 0.5, z - 1.0], [1.0, 0.5, 0.05]),
            ([x, 0.5, z + 1.0], [1.0, 0.5, 0.05]),
        ];
        for (at, (middle, half)) in (0_u32..).zip(walls) {
            // Walls have the highest identities, the parts count up from zero.
            bin.insert(u32::MAX - at, Body::fixed(Shape::Box { half }).at(middle))?;
        }
        let machine = Machine {
            work: Work::Waits,
            heat: FIRST_HEAT,
            belt: 1,
            done: 0,
        };
        Ok(Line {
            machines: [machine; COUNT],
            bin,
            parts: [0, 0],
        })
    }

    /// A finished part falls into the bin; a full bin is emptied before.
    fn drop_part(&mut self, beside: f64) -> Result<(), SimError> {
        let [first, next] = self.parts;
        if (next - first) as usize >= BIN {
            for part in first..next {
                self.bin.remove(&part)?;
            }
            self.parts[0] = next;
        }
        let [x, _, z] = bin_at();
        let half = [PART / 2.0; 3];
        let at = [x - 0.4, 1.8, z + beside as f32 * 0.5];
        let body = Body::dynamic(Shape::Box { half }).at(at);
        self.bin.insert(next, body.velocity([0.6, 0.0, 0.0]))?;
        self.parts[1] += 1;
        Ok(())
    }

    fn turn(&mut self, step: &mut Step<'_, Command>) -> Result<(), SimError> {
        for Command::Toggle(at) in step.commands {
            if let Some(machine) = self.machines.get_mut(*at) {
                machine.work = match machine.work {
                    Work::Broken | Work::Off => Work::Waits,
                    _ => Work::Off,
                };
            }
        }
        // From the end to the start, so that a part leaves before the next one comes.
        for at in (0..COUNT).rev() {
            let Machine {
                work, heat, belt, ..
            } = self.machines[at];
            let full = self
                .machines
                .get(at + 1)
                .is_some_and(|next| next.belt >= BELT);
            let chance = step.random.stream(MACHINES[at].0);
            let next = match work {
                Work::Works(left) if left > step.seconds => {
                    // A hot machine breaks down more often.
                    let risk = ((heat - 60.0) / 10.0).max(0.0) * step.seconds * 0.02;
                    if chance.chance(risk) {
                        Work::Broken
                    } else {
                        Work::Works(left - step.seconds)
                    }
                }
                Work::Works(_) | Work::Blocked if full => Work::Blocked,
                Work::Works(_) | Work::Blocked => {
                    let beside = chance.range(-1.0, 1.0);
                    self.machines[at].done += 1;
                    match self.machines.get_mut(at + 1) {
                        Some(next) => next.belt += 1,
                        None => self.drop_part(beside)?,
                    }
                    Work::Waits
                }
                Work::Waits if at == 0 || belt > 0 => {
                    let seconds = MACHINES[at].2 * chance.range(0.8, 1.3);
                    self.machines[at].belt = if at == 0 { 1 } else { belt - 1 };
                    Work::Works(seconds)
                }
                other => other,
            };
            let goal = if matches!(next, Work::Works(_)) {
                58.0 + 4.0 * at as f64
            } else {
                FIRST_HEAT
            };
            let machine = &mut self.machines[at];
            machine.work = next;
            machine.heat += (goal - heat) * step.seconds / 25.0;
        }
        self.bin.step();
        Ok(())
    }
}

impl Model for Line {
    type Command = Command;
    type State = Moment;

    fn step(&mut self, step: &mut Step<'_, Command>) {
        // Every number and identity is of this file.
        let done = self.turn(step);
        debug_assert!(done.is_ok(), "{done:?}");
    }

    fn state(&self) -> Moment {
        let [first, next] = self.parts;
        let parts = (first..next).filter_map(|part| {
            let place = self.bin.placement(&part)?;
            Some((part, (place.at, place.turn)))
        });
        Moment {
            machines: self.machines,
            bin: parts.collect(),
        }
    }

    fn digest(&self, digest: &mut Digest) {
        for machine in &self.machines {
            digest.f64(machine.heat);
            digest.u64(machine.belt as u64);
        }
        self.bin.digest(digest);
    }
}

/// The rows of the table.
pub struct Rows {
    ids: Vec<Id>,
    machines: [Machine; COUNT],
}

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.ids.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.ids[row]
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let machine = &self.machines[row];
        match column.as_str() {
            "name" => CellValue::Text(MACHINES[row].1.to_owned()),
            "state" => CellValue::Text(machine.work.name().to_owned()),
            "heat" => {
                let rounded = (machine.heat * 10.0).round() / 10.0;
                Finite::new(rounded).map_or(CellValue::Missing, CellValue::Float)
            }
            _ => CellValue::Integer(i64::from(machine.done)),
        }
    }
}

/// Which part stands below the scene in a narrow window.
const PARTS: [&str; 3] = ["Table", "Chart", "Plan"];

pub struct Twin {
    run: Simulation<Line>,
    pub link: LinkContext,
    pub scene: Scene3,
    pub state: SceneState3,
    rows: Rows,
    grid: DataGridState,
    chart: ChartState,
    gantt: GanttState,
    clock: Option<f64>,
    /// The step of the last value in the chart.
    charted: u64,
    shapes: [Arc<Mesh>; 2],
    part: usize,
}

type Failure = Box<dyn std::error::Error>;

fn plan() -> Result<Plan, Failure> {
    let day = |n: i64| {
        let first = Date::new(2027, 1, 4).ok_or("no such day")?;
        Date::from_day_number(first.day_number() + n).ok_or("no such day")
    };
    let days = [(0, 2), (2, 5), (5, 7), (8, 9), (9, 11)];
    let mut tasks = Vec::new();
    for ((id, name, _), (from, to)) in MACHINES.into_iter().zip(days) {
        tasks.push(Task::days(
            Id::new(id),
            format!("Service: {name}"),
            day(from)?,
            day(to)?,
        ));
    }
    let after = MACHINES.windows(2).map(|pair| {
        let id = format!("{}-{}", pair[0].0, pair[1].0);
        Dependency::new(Id::new(id), Id::new(pair[0].0), Id::new(pair[1].0))
    });
    Ok(Plan::new(tasks, after.collect())?)
}

fn chart() -> Result<ChartState, Failure> {
    let axis = |name, kind| AxisSpec::new(name, kind);
    let first = ChartSpec::new(
        "Temperature",
        axis("Seconds", AxisKind::Linear),
        axis("°C", AxisKind::Linear),
    );
    let spec = MACHINES.iter().fold(first, |spec, (id, name, _)| {
        spec.series(Series::new(Id::new(*id), *name, Mark::Line, Vec::new()))
    });
    let mut chart = ChartState::new("twin/chart", spec)?;
    chart.go_live(Live::new().history(3_000).span(60.0))?;
    Ok(chart)
}

impl Twin {
    pub fn new() -> Result<Twin, Failure> {
        let run = Simulation::new(Line::new()?, Settings::new(STEP)?.seed(4));
        let column = |id: &str, title: &str, width| ColumnSpec {
            id: Id::new(id),
            title: title.to_owned(),
            width,
            editor: None,
            aggregate: None,
        };
        let columns = vec![
            column("name", "Machine", 110.0),
            column("state", "State", 90.0),
            column("heat", "°C", 70.0),
            column("done", "Parts", 70.0),
        ];
        let mut twin = Twin {
            rows: Rows {
                ids: MACHINES.iter().map(|(id, ..)| Id::new(*id)).collect(),
                machines: run.latest().state.machines,
            },
            run,
            link: LinkContext::default(),
            scene: Scene3::default().grid(1.0)?,
            state: SceneState3::new("twin/scene"),
            grid: DataGridState::new("twin/grid", columns),
            chart: chart()?,
            gantt: GanttState::new("twin/gantt", plan()?, Zone::utc()),
            clock: None,
            charted: 0,
            shapes: [
                Arc::new(Mesh::cuboid([1.0; 3])?),
                Arc::new(Mesh::cuboid([PART; 3])?),
            ],
            part: 0,
        };
        // A line that already runs says more than an empty one.
        for _ in 0..60 {
            twin.run.run(50);
            twin.measure();
        }
        twin.run.clock_mut().run();
        twin.rows.machines = twin.run.latest().state.machines;
        twin.draw()?;
        twin.grid.refresh(&twin.rows)?;
        Ok(twin)
    }

    /// One value of each machine for the chart.
    fn measure(&mut self) {
        let now = self.run.latest();
        self.charted = now.tick;
        let x = now.time.seconds();
        let values = now.state.machines.map(|machine| {
            [Sample {
                x,
                y: Some(machine.heat),
            }]
        });
        let ids = MACHINES.iter().map(|(id, ..)| Id::new(*id));
        let batch: Vec<(Id, &[Sample])> = ids.zip(values.iter().map(|v| &v[..])).collect();
        // The series are those of the chart.
        let _ = self.chart.append_batch(&batch);
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| (clock - was).clamp(0.0, 0.25));
        self.clock = Some(clock);
        if self.run.advance(Duration::from_secs_f64(passed)).steps == 0 {
            return false;
        }
        if self.run.latest().tick >= self.charted + EVERY {
            self.measure();
            self.rows.machines = self.run.latest().state.machines;
            let _ = self.grid.refresh(&self.rows);
        }
        let drawn = self.draw();
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        true
    }

    pub fn rest(&mut self) {
        self.clock = None;
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let [cube, part] = &self.shapes;
        let state = &self.run.latest().state;
        let form = |mesh: &Arc<Mesh>| Form::from(Arc::clone(mesh));
        let piece = |id: String, at| {
            let object = Object3::new(Id::new(id), "Part", form(part)).at(at);
            object.tone(Tone::Accent).scenery()
        };
        let mut objects = Vec::new();
        for (at, machine) in state.machines.iter().enumerate() {
            let x = stand(at);
            // The scene and the table say the same, also between two readings.
            let read = &self.rows.machines[at];
            let (id, name, _) = MACHINES[at];
            let height = 1.4 + 0.2 * (at % 2) as f32;
            let body = Object3::new(Id::new(id), name, form(cube));
            objects.push(
                body.at([x, height / 2.0 + 0.4, 0.0])
                    .scale([1.3, height, 1.5])
                    .tone(read.work.tone())
                    .state(format!("{}, {:.0} °C", read.work.name(), read.heat))
                    .labelled(),
            );
            let belt = Object3::new(Id::new(format!("belt-{at}")), "Belt", form(cube));
            objects.push(
                belt.at([x - APART / 2.0, 0.3, 0.0])
                    .scale([APART - 1.3, 0.12, 0.8])
                    .tone(Tone::Quiet)
                    .scenery(),
            );
            objects.extend((0..machine.belt).map(|place| {
                let along = x - 0.95 - 0.4 * place as f32;
                piece(
                    format!("wait-{at}-{place}"),
                    [along, 0.36 + PART / 2.0, 0.0],
                )
            }));
        }
        let [x, _, z] = bin_at();
        for (at, (beside, size)) in [
            ([0.0, 0.02, 0.0], [2.0, 0.04, 2.0]),
            ([1.0, 0.5, 0.0], [0.06, 1.0, 2.0]),
            ([-1.0, 0.5, 0.0], [0.06, 1.0, 2.0]),
            ([0.0, 0.5, -1.0], [2.0, 1.0, 0.06]),
            ([0.0, 0.5, 1.0], [2.0, 1.0, 0.06]),
        ]
        .into_iter()
        .enumerate()
        {
            let wall = Object3::new(Id::new(format!("bin-{at}")), "Bin", form(cube));
            let place = [x + beside[0], beside[1], z + beside[2]];
            objects.push(wall.at(place).scale(size).opacity(0.3).scenery());
        }
        objects.extend(
            (state.bin.iter()).map(|(id, (at, turn))| piece(format!("part-{id}"), *at).turn(*turn)),
        );
        self.scene.set(objects)
    }

    /// Takes over the selection of one view into the others.
    fn select(&mut self, source: &str, chosen: Option<Id>) {
        if self.link.select(Id::new(source), chosen.clone()).is_none() {
            return;
        }
        if source != "scene" {
            self.state.select(chosen.clone());
        }
        match &chosen {
            _ if source == "grid" => {}
            Some(id) => {
                self.grid.select_row(id);
            }
            None => self.grid.clear_selection(),
        }
        if let Some(id) = chosen.as_ref().filter(|_| source != "gantt") {
            self.gantt.go_to(id);
        }
        // The chart shows the chosen machine, or all of them.
        for (id, ..) in MACHINES {
            let shown = chosen.as_ref().is_none_or(|own| own.as_str() == id);
            self.chart.set_shown(&Id::new(id), shown);
        }
    }

    fn chosen(&self) -> Option<usize> {
        let id = self.link.selection().first()?;
        MACHINES.iter().position(|(own, ..)| *own == id.as_str())
    }
}

/// The controls of the run, and the switch of the chosen machine.
fn controls(twin: &Twin, kit: &Kit) -> El {
    let space = kit.ext::<Design>().spacing();
    let running = twin.run.clock().is_running();
    let go = Button::new(if running { "Pause" } else { "Run" })
        .on_press(|a: &mut App| {
            let clock = a.twin.run.clock_mut();
            if clock.is_running() {
                clock.pause();
            } else {
                clock.run();
            }
        })
        .build(kit)
        .key("twin/run");
    let speeds = ["1×", "4×", "16×"];
    let speed = twin.run.clock().speed();
    let at = [1.0, 4.0, 16.0].iter().position(|s| *s == speed);
    let speeds = SegmentedControl::new(&speeds, at)
        .label("Speed")
        .key("twin/speed")
        .on_pick(|a: &mut App, at, _| {
            let speed = [1.0, 4.0, 16.0].get(at).copied().unwrap_or(1.0);
            let _ = a.twin.run.clock_mut().set_speed(speed);
        })
        .build(kit);
    let mut controls = row()
        .flex_wrap()
        .items_center()
        .gap(space.related)
        .child(go)
        .child(speeds);
    controls = match twin.chosen() {
        Some(at) => {
            let name = MACHINES[at].1;
            let words = match twin.run.latest().state.machines[at].work {
                Work::Broken => format!("Repair {name}"),
                Work::Off => format!("Switch on {name}"),
                _ => format!("Switch off {name}"),
            };
            let toggle = Button::new(words)
                .on_press(move |a: &mut App| {
                    let _ = a.twin.run.send(Command::Toggle(at));
                })
                .build(kit);
            controls.child(toggle.key("twin/toggle"))
        }
        None => controls.child(
            text("Choose a machine in the scene, the table or the plan.")
                .font(kit.ty.ui)
                .color(kit.c.text_muted)
                .wrap(),
        ),
    };
    controls
}

fn scene(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    SceneView3::new(
        "Production line",
        stage,
        |a: &App| &a.twin.scene,
        |a| &a.twin.state,
        |a| &mut a.twin.state,
    )
    .on_event(|a: &mut App, event, _| {
        if let SceneEvent::Selected(ids) = event {
            a.twin.select("scene", ids.first().cloned());
        }
    })
    .build(app, cx, kit)
}

fn table(app: &App, kit: &Kit) -> El {
    DataGrid::new(
        "Machines",
        |a: &App| &a.twin.grid,
        |a: &mut App| &mut a.twin.grid,
        |a: &App| &a.twin.rows,
    )
    .on_event(|a: &mut App, event, _| {
        if let DataGridEvent::SelectionChanged(ids) = event {
            a.twin.select("grid", ids.first().cloned());
        }
    })
    .build(app, kit)
}

fn heat(app: &App, kit: &Kit) -> El {
    ChartView::new(|a: &App| &a.twin.chart, |a| &mut a.twin.chart)
        .format_x(|x| format!("{x:.0} s"))
        .format_value(|_, v| format!("{v:.1} °C"))
        .toolbar(false)
        .legend(true)
        .build(app, kit)
}

fn gantt(app: &App, kit: &Kit) -> El {
    GanttView::new(
        "Maintenance",
        |a: &App| &a.twin.gantt,
        |a: &mut App| &mut a.twin.gantt,
    )
    .on_event(|a: &mut App, event, _| {
        if let GanttEvent::CurrentChanged(id) = event {
            a.twin.select("gantt", Some(id));
        }
    })
    .build(app, kit)
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let room = || col().self_stretch().min_h(0.0).min_w(0.0);
    let line = room().grow(1.0).child(scene(app, cx, kit, stage));
    let page = col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(controls(&app.twin, kit));
    if app.narrow {
        let part = match app.twin.part {
            0 => table(app, kit),
            1 => heat(app, kit),
            _ => gantt(app, kit),
        };
        let choice = SegmentedControl::new(&PARTS, Some(app.twin.part))
            .label("Shown below the scene")
            .key("twin/part")
            .on_pick(|a: &mut App, at, _| a.twin.part = at)
            .build(kit);
        return page
            .child(line)
            .child(choice)
            .child(room().h(240.0).child(part));
    }
    let side = room()
        .w(380.0)
        .gap(space.group)
        .child(room().h(185.0).child(table(app, kit)))
        .child(room().grow(1.0).child(heat(app, kit)));
    let upper = row()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(line)
        .child(side);
    page.child(upper)
        .child(room().h(220.0).child(gantt(app, kit)))
}

impl Twin {
    /// The steps that ran and the speed, for the tests.
    #[allow(dead_code)]
    pub fn pace(&self) -> (u64, f64) {
        (self.run.latest().tick, self.run.clock().speed())
    }

    /// What table, chart and plan show as chosen, for the tests.
    #[allow(dead_code)]
    pub fn views(&self) -> [String; 3] {
        let name = |id: Option<Id>| id.map_or(String::new(), |id| id.as_str().to_owned());
        let shown = MACHINES.iter().map(|(id, ..)| Id::new(*id));
        let shown: Vec<Id> = shown.filter(|id| self.chart.is_shown(id)).collect();
        let shown = (shown.len() == 1).then(|| shown[0].clone());
        [
            name(self.grid.selection().first().cloned()),
            name(shown),
            name(self.gantt.current().cloned()),
        ]
    }
}
