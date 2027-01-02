//! A flag in the wind, a load on a rope, a cushion, a balloon and a sheet that tears, all in one world.

use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, col, row, text};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::solid::{Camera3, Mesh, Object3, Points, Scene3, Shape};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage, Tone};
use rune_kit_extended_sim::physics::d3::{self, Body, SoftBody, SoftShape, World};
use rune_kit_extended_sim::{SimClock, SimError};

use super::App;

const STEP: Duration = Duration::from_micros(16_667);
/// A quarter turn about X: what lay flat now hangs.
const UPRIGHT: [f32; 4] = [
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
];
const POLE: [f32; 3] = [-4.2, 0.0, 0.0];
/// The most stones that lie about; then the oldest goes.
const STONES: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Floor,
    Pole,
    Load,
    Stone(u32),
    Flag,
    Rope,
    Cushion,
    Balloon,
    Sheet,
}

/// What is soft, with its name and its color.
const SOFT: [(Thing, &str, Tone); 5] = [
    (Thing::Flag, "Flag", Tone::Series(0)),
    (Thing::Rope, "Rope", Tone::Warning),
    (Thing::Cushion, "Cushion", Tone::Series(1)),
    (Thing::Balloon, "Balloon", Tone::Series(3)),
    (Thing::Sheet, "Sheet", Tone::Series(2)),
];

pub struct Soft {
    world: World<Thing>,
    clock: SimClock,
    last: Option<f64>,
    /// The size for which the camera stands right.
    size: Option<[f32; 2]>,
    stones: u32,
    tears: usize,
    ball: Arc<Mesh>,
    cube: Arc<Mesh>,
    pole: Arc<Mesh>,
    pub scene: Scene3,
    pub state: SceneState3,
}

fn world() -> Result<World<Thing>, SimError> {
    let mut world = World::new([0.0, -9.81, 0.0], STEP)?;
    let floor = d3::Shape::Box {
        half: [30.0, 0.5, 30.0],
    };
    world.insert(Thing::Floor, Body::fixed(floor).at([0.0, -0.5, 0.0]))?;
    let pole = d3::Shape::Capsule {
        half_height: 2.0,
        radius: 0.06,
    };
    world.insert(Thing::Pole, Body::fixed(pole).at([POLE[0], 2.0, POLE[2]]))?;
    let mut flag = SoftBody::cloth([1.0, 0.6], 0.1)
        .turned(UPRIGHT)
        .at([POLE[0] + 1.1, 3.3, 0.0])
        .mass(0.4);
    for height in 0..=6 {
        let at = [POLE[0] + 0.1, 2.7 + 0.2 * height as f32, 0.0];
        flag = flag.held_near(at, 0.06);
    }
    world.insert_soft(Thing::Flag, flag)?;
    let (top, end) = ([-1.0, 4.0, 0.0], [0.6, 2.8, 0.0]);
    let load = d3::Shape::Ball { radius: 0.3 };
    world.insert(
        Thing::Load,
        Body::dynamic(load).at([0.85, 2.6, 0.0]).density(30.0),
    )?;
    let rope = SoftBody::rope(top, end, 0.1).held_near(top, 0.02).mass(0.5);
    world.insert_soft(Thing::Rope, rope.thickness(0.04))?;
    world.tie(&Thing::Rope, end, 0.02, &Thing::Load)?;
    let cushion = SoftBody::block([0.8, 0.35, 0.8], 0.25)
        .stiffness(6.0)
        .mass(4.0);
    world.insert_soft(Thing::Cushion, cushion.at([1.6, 0.4, 1.8]))?;
    let balloon = SoftBody::ball(0.55, 0.3).stiffness(12.0).mass(0.6);
    world.insert_soft(Thing::Balloon, balloon.at([1.6, 2.0, 1.7]))?;
    let mut sheet = SoftBody::cloth([1.2, 1.2], 0.2).at([4.0, 2.0, 0.0]);
    for (x, z) in [(-1.2, -1.2), (1.2, -1.2), (-1.2, 1.2), (1.2, 1.2)] {
        sheet = sheet.held_near([4.0 + x, 2.0, z], 0.45);
    }
    world.insert_soft(Thing::Sheet, sheet.mass(0.6).tears_at(0.35))?;
    Ok(world)
}

/// A mesh with a light that runs smoothly over its surface. Thin cloth has two sides.
fn mesh(shape: &SoftShape, thin: bool) -> Result<Mesh, SceneError> {
    let mut normals = vec![[0.0_f32; 3]; shape.points.len()];
    for face in &shape.faces {
        let [a, b, c] = face.map(|i| shape.points[i as usize]);
        let (u, v): ([f32; 3], [f32; 3]) = (
            std::array::from_fn(|i| b[i] - a[i]),
            std::array::from_fn(|i| c[i] - a[i]),
        );
        let across: [f32; 3] = std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            u[j] * v[k] - u[k] * v[j]
        });
        for corner in face {
            for (sum, part) in normals[*corner as usize].iter_mut().zip(across) {
                *sum += part;
            }
        }
    }
    for normal in &mut normals {
        let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt().max(1e-9);
        *normal = normal.map(|n| n / length);
    }
    let (mut points, mut faces) = (shape.points.clone(), shape.faces.clone());
    if thin {
        let first = points.len() as u32;
        points.extend_from_within(..);
        let back: Vec<_> = normals.iter().map(|n| n.map(|n| -n)).collect();
        normals.extend(back);
        faces.extend(
            shape
                .faces
                .iter()
                .map(|[a, b, c]| [a + first, c + first, b + first]),
        );
    }
    Mesh::new(points, Some(normals), None, faces)
}

impl Soft {
    pub fn new() -> Result<Soft, Box<dyn std::error::Error>> {
        let mut clock = SimClock::new(STEP)?.max_steps(4);
        clock.run();
        let mut soft = Soft {
            world: world()?,
            clock,
            last: None,
            size: None,
            stones: 0,
            tears: 0,
            ball: Arc::new(Mesh::ball(0.3)?),
            cube: Arc::new(Mesh::cuboid([1.0; 3])?),
            pole: Arc::new(Mesh::cylinder(0.06, 4.1)?),
            scene: Scene3::default(),
            state: SceneState3::new("soft"),
        };
        soft.state.set_camera(Camera3 {
            target: [0.6, 1.4, 0.4],
            around: 0.25,
            up: 0.28,
            distance: 12.5,
            ..Camera3::default()
        });
        soft.draw()?;
        Ok(soft)
    }

    fn restart(&mut self) {
        if let Ok(world) = world() {
            (self.world, self.stones, self.tears) = (world, 0, 0);
        }
    }

    /// Drops a heavy stone on the sheet.
    fn stone(&mut self) {
        if self.stones >= STONES {
            let _ = self.world.remove(&Thing::Stone(self.stones - STONES));
        }
        let shape = d3::Shape::Ball { radius: 0.3 };
        let x = 4.0 + 0.3 * (self.stones % 3) as f32 - 0.3;
        let body = Body::dynamic(shape).at([x, 4.0, 0.1]).density(1_500.0);
        if self.world.insert(Thing::Stone(self.stones), body).is_ok() {
            self.stones += 1;
        }
    }

    fn push(&mut self) {
        let _ = self.world.push(&Thing::Load, [-8.0, 0.0, 6.0]);
        let _ = self.world.push_soft(&Thing::Balloon, [0.3, 2.4, 0.2]);
        let _ = self.world.push_soft(&Thing::Cushion, [0.0, 12.0, 0.0]);
    }

    fn release(&mut self) {
        for (thing, ..) in SOFT {
            let _ = self.world.release(&thing);
        }
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.last.map_or(0.0, |was| (clock - was).clamp(0.0, 0.25));
        self.last = Some(clock);
        for _ in 0..self.clock.advance(Duration::from_secs_f64(passed)).steps {
            let time = clock as f32;
            let gust = 0.11 + 0.04 * (time * 1.7).sin();
            let wind = [gust, 0.0, 0.05 * (time * 5.0).sin()];
            let _ = self.world.push_soft(&Thing::Flag, wind);
            self.world.step();
            self.tears += self.world.torn().len();
        }
        self.stand();
        let drawn = self.draw();
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        true
    }

    /// Steps back where the canvas is narrow, until everything fits.
    fn stand(&mut self) {
        let size = self.state.size();
        if let Some([wide, high]) = size.filter(|_| size != self.size) {
            let distance = 12.5 * (1.5 * high / wide.max(1.0)).max(1.0);
            let camera = self.state.camera();
            self.state.set_camera(Camera3 { distance, ..camera });
            self.size = size;
        }
    }

    pub fn rest(&mut self) {
        self.last = None;
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let form = |mesh: &Arc<Mesh>| Shape::from(Arc::clone(mesh));
        let floor = Object3::new(Id::new("floor"), "Floor", form(&self.cube));
        let floor = floor.at([0.5, -0.05, 0.5]).scale([12.0, 0.1, 6.0]);
        let pole = Object3::new(Id::new("pole"), "Pole", form(&self.pole));
        let mut objects = vec![
            floor.tone(Tone::Quiet).scenery(),
            pole.at([POLE[0], 2.05, POLE[2]]),
        ];
        let stones = (0..self.stones).map(Thing::Stone);
        for thing in std::iter::once(Thing::Load).chain(stones) {
            if let Some(place) = self.world.placement(&thing) {
                let name = if thing == Thing::Load {
                    "Load"
                } else {
                    "Stone"
                };
                let id = Id::new(format!("{thing:?}"));
                let ball = Object3::new(id, name, form(&self.ball));
                objects.push(ball.at(place.at).turn(place.turn));
            }
        }
        for (thing, name, tone) in SOFT {
            let Some(shape) = self.world.soft(&thing) else {
                continue;
            };
            let id = Id::new(name.to_lowercase());
            let object = if thing == Thing::Rope {
                // Balls so close together that they look like one rope.
                let between = shape.sections.iter().flat_map(|ends| {
                    let [a, b] = ends.map(|i| shape.points[i as usize]);
                    (0..4).map(move |n| {
                        let part = n as f32 / 4.0;
                        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
                    })
                });
                Object3::new(id, name, Points::new(between.collect(), None, 0.04)?)
            } else {
                let thin = matches!(thing, Thing::Flag | Thing::Sheet);
                Object3::new(id, name, mesh(&shape, thin)?)
            };
            objects.push(object.tone(tone));
        }
        self.scene.set(objects)
    }

    fn words(&self) -> String {
        let parts = self
            .world
            .soft(&Thing::Sheet)
            .map_or(0, |shape| shape.parts);
        let sheet = match (self.tears, parts) {
            (0, _) => "The sheet is whole.".to_owned(),
            (_, 1) => "The sheet has a tear.".to_owned(),
            (_, parts) => format!("The sheet is in {parts} parts."),
        };
        format!("{} points. {sheet}", self.world.soft_points())
    }
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let scene = SceneView3::new(
        "Soft bodies",
        stage,
        |a: &App| &a.soft.scene,
        |a| &a.soft.state,
        |a| &mut a.soft.state,
    )
    .build(app, cx, kit);
    let button = |name: &str, key: &str, press: fn(&mut Soft)| {
        Button::new(name.to_owned())
            .on_press(move |a: &mut App| press(&mut a.soft))
            .build(kit)
            .key(key.to_owned())
    };
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(button("Drop a stone", "soft/stone", Soft::stone))
        .child(button("Push", "soft/push", Soft::push))
        .child(button("Let go", "soft/release", Soft::release))
        .child(button("Start again", "soft/new", Soft::restart));
    let words = text(app.soft.words()).font(kit.ty.ui);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(controls)
        .child(scene)
        .child(words.color(kit.c.text_muted).wrap())
}
