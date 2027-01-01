//! A land without an end, far from zero: near parts in full detail, distant ones as coarse blocks.

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, Drag, El, Phase, Tx, col, el, row, text};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, Kit};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::blocks::Blocks;
use rune_kit_extended_scene::solid::{Camera3, Mesh, Object3, Scene3, Shape};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage, Tone};
use rune_kit_extended_sim::regions::{Order, Origin, Part, Plan, Region, Regions, Viewer};
use rune_kit_extended_sim::{Digest, Random};

use super::App;

/// The length of the sides of a region in metres.
const SIDE: f64 = 150.0;
/// Full detail, blocks of 1.5 metres, blocks of 3 metres.
const REACH: [f64; 3] = [240.0, 500.0, 900.0];
const BLOCK: f32 = 1.5;
/// Squares of the ground along a side of a region.
const GRID: usize = 15;
/// Thousands of kilometres from zero, where numbers of 32 bits know only whole metres.
const START: [f64; 2] = [12_000_000.0, -7_000_000.0];
/// Metres a second.
const SPEED: f64 = 45.0;

/// What is drawn of a region, with places from its corner.
struct Content {
    objects: Vec<Object3>,
}

pub struct Land {
    regions: Regions<Content>,
    origin: Origin,
    forms: Forms,
    at: [f64; 2],
    heading: f32,
    /// To the left or to the right.
    turning: i8,
    flies: bool,
    /// Whether each grade of detail has a color of its own.
    graded: bool,
    last: Option<f64>,
    pub scene: Scene3,
    pub state: SceneState3,
}

struct Forms {
    cube: Arc<Mesh>,
    roof: Arc<Mesh>,
    tree: Arc<Mesh>,
}

/// The height of the ground. Hills of different sizes lie over each other.
fn height([x, z]: [f64; 2]) -> f32 {
    let wave = |length: f64, turn: f64| {
        let (sin, cos) = turn.sin_cos();
        ((x * cos + z * sin) / length).sin()
    };
    (wave(170.0, 0.4) * wave(210.0, 2.0) * 14.0 + wave(61.0, 1.2) * 2.5 + wave(37.0, 2.9)) as f32
}

/// The ground of a region. Its edges reach down, so that no gap shows beside coarser neighbours.
fn ground(corner: [f64; 2]) -> Result<Mesh, SceneError> {
    let step = SIDE / (GRID - 2) as f64;
    let place = |i: usize, k: usize| {
        let inner = |n: usize| (n.clamp(1, GRID - 1) - 1) as f64 * step;
        let (x, z) = (inner(i), inner(k));
        let edge = i == 0 || k == 0 || i == GRID || k == GRID;
        let down = if edge { 8.0 } else { 0.0 };
        let level = height([corner[0] + x, corner[1] + z]);
        [x as f32, level - down, z as f32]
    };
    let wide = GRID + 1;
    let points = (0..wide * wide).map(|n| place(n / wide, n % wide));
    let faces = (0..GRID * GRID).flat_map(|n| {
        let (i, k) = (n / GRID, n % GRID);
        let at = |i: usize, k: usize| (i * wide + k) as u32;
        let (a, b, c, d) = (at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k));
        [[a, b, c], [a, c, d]]
    });
    Mesh::new(points.collect(), None, None, faces.collect())
}

/// Four sides over a square, a little wider than the house below.
fn roof() -> Result<Mesh, SceneError> {
    let (wide, high) = (0.6, 0.5);
    let corners = [[-wide, -wide], [wide, -wide], [wide, wide], [-wide, wide]];
    let mut points: Vec<[f32; 3]> = corners.map(|[x, z]| [x, -high, z]).into();
    points.push([0.0, high, 0.0]);
    let sides = [
        [0, 4, 1],
        [1, 4, 2],
        [2, 4, 3],
        [3, 4, 0],
        [0, 1, 2],
        [0, 2, 3],
    ];
    Mesh::new(points, None, None, sides.into())
}

impl Forms {
    fn new() -> Result<Forms, SceneError> {
        Ok(Forms {
            cube: Arc::new(Mesh::cuboid([1.0; 3])?),
            roof: Arc::new(roof()?),
            tree: Arc::new(Mesh::cone(1.0, 0.05, 2.0)?),
        })
    }

    /// Ground, houses and trees of a region. The same region looks the same each time.
    fn build(&self, plan: &Plan, region: Region) -> Result<Vec<Object3>, SceneError> {
        let mut digest = Digest::default();
        digest.bytes(&region.x.to_le_bytes());
        digest.bytes(&region.z.to_le_bytes());
        let mut random = Random::new(digest.value());
        let corner = plan.corner(region);
        let form = |mesh: &Arc<Mesh>| Shape::from(Arc::clone(mesh));
        let object = |shape: Shape, tone: Tone| Object3::new(Id::new(""), "", shape).tone(tone);
        let mut objects = vec![object(ground(corner)?.into(), Tone::Quiet)];
        let village = random.chance(0.45);
        for _ in 0..if village { 14 } else { 1 } {
            let (x, z) = (
                random.range(10.0, SIDE - 10.0),
                random.range(10.0, SIDE - 10.0),
            );
            let level = height([corner[0] + x, corner[1] + z]);
            let size: [f32; 3] = [
                random.range(7.0, 12.0) as f32,
                random.range(5.0, 11.0) as f32,
                random.range(7.0, 12.0) as f32,
            ];
            let tone = *random
                .pick(&[Tone::Series(0), Tone::Series(1), Tone::Neutral])
                .unwrap_or(&Tone::Neutral);
            let at = [x as f32, level + size[1] / 2.0 - 1.0, z as f32];
            objects.push(object(form(&self.cube), tone).at(at).scale(size));
            let roof = [x as f32, level + size[1] + 0.8, z as f32];
            let wide = [size[0], 3.6, size[2]];
            objects.push(
                object(form(&self.roof), Tone::Critical)
                    .at(roof)
                    .scale(wide),
            );
        }
        for _ in 0..if village { 10 } else { 45 } {
            let (x, z) = (random.range(0.0, SIDE), random.range(0.0, SIDE));
            let level = height([corner[0] + x, corner[1] + z]);
            let size = random.range(2.0, 4.0) as f32;
            let at = [x as f32, level + size * 1.3, z as f32];
            let scale = [size, size * 1.5, size];
            objects.push(object(form(&self.tree), Tone::Good).at(at).scale(scale));
        }
        Ok(objects)
    }

    fn load(&self, plan: &Plan, part: Part) -> Result<Content, SceneError> {
        let objects = self.build(plan, part.region)?;
        if part.detail == 0 {
            return Ok(Content { objects });
        }
        let mut blocks = Blocks::new(BLOCK)?;
        for object in &objects {
            blocks.add(object)?;
        }
        for _ in 1..part.detail {
            blocks = blocks.coarser();
        }
        let objects = blocks
            .meshes()?
            .into_iter()
            .map(|(tone, mesh)| Object3::new(Id::new(""), "", mesh).tone(tone));
        Ok(Content {
            objects: objects.collect(),
        })
    }
}

impl Land {
    pub fn new() -> Result<Land, Box<dyn std::error::Error>> {
        let plan = Plan::new(SIDE, &REACH)?.at_once(3);
        Ok(Land {
            regions: Regions::new(plan),
            origin: Origin::default(),
            forms: Forms::new()?,
            at: START,
            heading: 0.6,
            turning: 0,
            flies: true,
            graded: false,
            last: None,
            scene: Scene3::default(),
            state: SceneState3::new("land"),
        })
    }

    pub fn rest(&mut self) {
        (self.last, self.turning) = (None, 0);
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.last.map_or(0.0, |was| (clock - was).clamp(0.0, 0.1));
        self.last = Some(clock);
        self.heading += f32::from(self.turning) * passed as f32 * 0.9;
        // The camera looks against its own back.
        let (sin, cos) = f64::from(self.heading).sin_cos();
        let way = if self.flies { SPEED } else { 0.0 };
        self.at = [
            self.at[0] - sin * way * passed,
            self.at[1] - cos * way * passed,
        ];
        let drawn = self.load([-sin * way * 2.0, -cos * way * 2.0]);
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        self.look();
        true
    }

    /// Loads what comes near, lets go what is far, and shows the change.
    fn load(&mut self, heading: [f64; 2]) -> Result<(), Box<dyn std::error::Error>> {
        let viewer = Viewer::at(self.at).heading(heading);
        let mut changed = self
            .origin
            .follow([self.at[0], 0.0, self.at[1]], 2_000.0)
            .is_some();
        // A real host loads on another thread and hands the parts in when they are there.
        for order in self.regions.look(&[viewer])? {
            if let Order::Load(part) = order {
                let content = self.forms.load(self.regions.plan(), part)?;
                self.regions.ready(part, content);
            }
            changed = true;
        }
        if changed {
            self.draw()?;
        }
        Ok(())
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let mut objects = Vec::new();
        for (part, content) in self.regions.iter() {
            let [x, z] = self.regions.plan().corner(part.region);
            let corner = self.origin.local([x, 0.0, z]);
            for object in &content.objects {
                let mut object = object.clone().scenery();
                object.id = Id::new(objects.len().to_string());
                object.at = std::array::from_fn(|i| object.at[i] + corner[i]);
                if self.graded {
                    object.tone = Tone::Series(part.detail as u8);
                }
                objects.push(object);
            }
        }
        self.scene.set(objects)
    }

    /// The camera flies over the ground and looks ahead.
    fn look(&mut self) {
        let [x, z] = self.at;
        let mut target = self.origin.local([x, 0.0, z]);
        target[1] = height(self.at) * 0.3 + 12.0;
        self.state.set_camera(Camera3 {
            target,
            around: self.heading,
            up: 0.27,
            distance: 130.0,
            ..Camera3::default()
        });
    }

    fn words(&self) -> String {
        let progress = self.regions.progress();
        let [x, z] = self.at.map(|n| n / 1000.0);
        format!(
            "{x:.2} km east, {:.2} km north · {} of {} parts",
            -z,
            progress.ready + progress.coarse,
            progress.wanted,
        )
    }
}

/// A button that turns as long as it is pressed.
fn hold(kit: &Kit, name: &str, label: &str, way: i8) -> El {
    Button::new(name.to_owned())
        .build(kit)
        .key(format!("land/turn/{way}"))
        .label(label.to_owned())
        .min_w(56.0)
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            app.land.turning = if drag.phase == Phase::Up { 0 } else { way };
        })
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let (land, space) = (&app.land, kit.ext::<Design>().spacing());
    let place = el()
        .absolute(space.related, space.related)
        .fill(kit.c.layer_01)
        .radius(6.0)
        .px(space.related)
        .py(space.control)
        .child(text(land.words()).font(kit.ty.ui).color(kit.c.text_base));
    let scene = SceneView3::new(
        "Large world",
        stage,
        |a: &App| &a.land.scene,
        |a| &a.land.state,
        |a| &mut a.land.state,
    )
    .hud(place)
    .without_toolbar()
    .build(app, cx, kit);
    let fly = Button::new(if land.flies { "Stop" } else { "Fly" })
        .on_press(|a: &mut App| a.land.flies = !a.land.flies)
        .build(kit)
        .key("land/fly");
    let graded = Button::new("Color by detail")
        .variant(if land.graded {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Ghost
        })
        .pressed(land.graded)
        .on_press(|a: &mut App| {
            a.land.graded = !a.land.graded;
            let drawn = a.land.draw();
            debug_assert!(drawn.is_ok(), "{drawn:?}");
        })
        .build(kit)
        .key("land/graded");
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(fly)
        .child(hold(kit, "◀", "Turn left", 1))
        .child(hold(kit, "▶", "Turn right", -1))
        .child(graded);
    let hint = "Parts of 150 metres load ahead of you. From 240 metres on they are blocks of 1.5 \
                metres, from 500 metres on of 3 metres.";
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(controls)
        .child(scene)
        .child(text(hint).font(kit.ty.ui).color(kit.c.text_muted).wrap())
}
