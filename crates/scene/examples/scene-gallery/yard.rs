//! A courtyard by day and by night: surfaces with pictures, sun and lamps with shadows, figures
//! that walk on their joints, sparks, and a camera that turns, flies or follows.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, col, row};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, Kit, SegmentedControl};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::flat::Picture;
use rune_kit_extended_scene::solid::{
    Camera3, Chase, Clip, Joint, Keys, Lamp, Lighting, Material, Mesh, Object3, Place3, Pose, Rig,
    Scene3, Skin, Sprite3, Sprites, Sun, Track, Way,
};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage};

use super::App;

const TIMES: [&str; 3] = ["Day", "Evening", "Night"];
const WALKERS: usize = 24;
/// Half of the length of the courtyard in metres.
const HALF: f32 = 11.0;
/// Seconds of two steps.
const STRIDE: f32 = 1.1;

/// Someone who walks in a circle.
struct Walker {
    id: Id,
    far: f32,
    start: f32,
    /// Metres for each second; below zero against the clock.
    speed: f32,
}

pub struct Yard {
    scene: Scene3,
    state: SceneState3,
    walkers: Vec<Walker>,
    rig: Rig,
    skin: Skin,
    walk: Clip,
    chase: Chase,
    /// Which of [`TIMES`].
    pub time: usize,
    pub follows: bool,
    pub runs: bool,
    clock: Option<f64>,
    seconds: f32,
}

/// A picture that fits to itself on all sides; `height` gives how far out each pixel stands.
fn relief(
    size: u32,
    height: impl Fn(u32, u32) -> f32,
    color: impl Fn(u32, u32, f32) -> [f32; 3],
) -> Result<[Arc<Picture>; 2], SceneError> {
    let (mut colors, mut directions) = (Vec::new(), Vec::new());
    for at in 0..size * size {
        let (x, y) = (at % size, at / size);
        let own = height(x, y);
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0) as u8;
        let [r, g, b] = color(x, y, own);
        colors.extend([byte(r), byte(g), byte(b), 255]);
        let right = own - height((x + 1) % size, y);
        let down = own - height(x, (y + 1) % size);
        let long = (right * right + down * down + 1.0).sqrt();
        // y goes up in the picture of directions and down in its pixels.
        let way = [right / long, -down / long, 1.0 / long];
        let [x, y, z] = way.map(|n| byte(n * 0.5 + 0.5));
        directions.extend([x, y, z, 255]);
    }
    let picture = |pixels| Picture::new(size, size, pixels).map(Arc::new);
    Ok([picture(colors)?, picture(directions)?])
}

/// A number from 0 to 1 that looks like chance and is always the same.
fn chance(a: u32, b: u32) -> f32 {
    let mut n = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    ((n ^ (n >> 12)) % 1024) as f32 / 1023.0
}

/// Round stones, eight in each direction.
fn cobbles() -> Result<[Arc<Picture>; 2], SceneError> {
    const CELLS: i32 = 8;
    // The distance to the nearest stone and to the one after it, and which one it is.
    let stone = |x: u32, y: u32| {
        let at = [x as f32 / 32.0, y as f32 / 32.0];
        let (mut first, mut second, mut which) = (9.0_f32, 9.0_f32, 0);
        for step in 0..9 {
            let cell = [at[0] as i32 + step % 3 - 1, at[1] as i32 + step / 3 - 1];
            let wrapped = cell.map(|n| n.rem_euclid(CELLS) as u32);
            let own = wrapped[1] * 8 + wrapped[0];
            let middle = |axis: usize, n: u32| cell[axis] as f32 + 0.2 + chance(own, n) * 0.6;
            let far = (at[0] - middle(0, 1)).hypot(at[1] - middle(1, 2));
            if far < first {
                (second, first, which) = (first, far, own);
            } else {
                second = second.min(far);
            }
        }
        (second - first, which)
    };
    let height = move |x, y| {
        let part = (stone(x, y).0 * 2.5).min(1.0);
        part * part * (3.0 - 2.0 * part) * 5.0
    };
    relief(256, height, move |x, y, own| {
        let tone = 0.42 + chance(stone(x, y).1, 7) * 0.2 + chance(x, y) * 0.03;
        let joint = (own / 2.0).min(1.0) * 0.6 + 0.4;
        [tone * joint, tone * joint * 0.97, tone * joint * 0.9]
    })
}

/// Bricks in eight rows.
fn bricks() -> Result<[Arc<Picture>; 2], SceneError> {
    let edge = |x: u32, y: u32| {
        let (row, x) = (y / 32, x + y / 32 % 2 * 32);
        let (dx, dy) = (x % 64, y % 32);
        let near = dx.min(63 - dx).min(dy.min(31 - dy));
        (near as f32, row * 4 + x / 64 % 4)
    };
    let height = move |x, y| (edge(x, y).0 / 4.0).min(1.0) * 3.0 + chance(x / 3, y / 3) * 0.4;
    relief(256, height, move |x, y, _| {
        let (near, which) = edge(x, y);
        let tone = 0.8 + chance(which, 3) * 0.35 + chance(x, y) * 0.06;
        if near < 2.0 {
            [0.55, 0.53, 0.5]
        } else {
            [0.62 * tone, 0.36 * tone, 0.28 * tone]
        }
    })
}

/// Parts of the body, each a tube with round ends from joint to joint.
#[derive(Default)]
struct Clay {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[u8; 4]>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    triangles: Vec<[u32; 3]>,
}

const SIDES: u32 = 12;
const RINGS: u32 = 17;

impl Clay {
    /// A tube upright from `from` down by `long`. It follows the first joint, and from `bend` on
    /// the second one. Below `bend` it has the second color.
    fn tube(
        &mut self,
        from: [f32; 3],
        long: f32,
        [wide, deep]: [f32; 2],
        joints: [u16; 2],
        bend: f32,
        colors: [[u8; 4]; 2],
    ) {
        let first = self.positions.len() as u32;
        let round = wide.min(deep);
        for ring in 0..RINGS {
            // The ends are half balls; more rings are there than in the middle.
            let (down, part, slope) = match ring {
                0..=4 => {
                    let angle = f32::from(ring as u8) / 4.0 * PI / 2.0;
                    (round * (1.0 - angle.cos()), angle.sin(), angle.cos())
                }
                12.. => {
                    let angle = f32::from((16 - ring) as u8) / 4.0 * PI / 2.0;
                    (
                        long - round * (1.0 - angle.cos()),
                        angle.sin(),
                        -angle.cos(),
                    )
                }
                _ => {
                    let part = f32::from((ring - 4) as u8) / 8.0;
                    (round + (long - 2.0 * round) * part, 1.0, 0.0)
                }
            };
            let below = ((down - bend) / 0.12 + 0.5).clamp(0.0, 1.0);
            for side in 0..SIDES {
                let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
                self.positions.push([
                    from[0] + cos * wide * part,
                    from[1] - down,
                    from[2] + sin * deep * part,
                ]);
                let flat = (1.0 - slope * slope).sqrt();
                self.normals.push([cos * flat, slope, sin * flat]);
                self.colors.push(colors[usize::from(down > bend)]);
                self.joints.push([joints[0], joints[1], 0, 0]);
                self.weights.push([1.0 - below, below, 0.0, 0.0]);
                if ring + 1 < RINGS {
                    let at = |ring: u32, side: u32| first + ring * SIDES + side % SIDES;
                    let (a, b) = (at(ring, side), at(ring, side + 1));
                    let (c, d) = (at(ring + 1, side + 1), at(ring + 1, side));
                    self.triangles.extend([[a, b, c], [a, c, d]]);
                }
            }
        }
    }

    fn mesh(self) -> Result<Mesh, SceneError> {
        Mesh::new(self.positions, Some(self.normals), None, self.triangles)?
            .with_colors(self.colors)?
            .with_skin(self.joints, self.weights)
    }
}

/// Name, joint above and place within it.
const JOINTS: [(&str, Option<usize>, [f32; 3]); 11] = [
    ("hips", None, [0.0, 0.92, 0.0]),
    ("chest", Some(0), [0.0, 0.25, 0.0]),
    ("head", Some(1), [0.0, 0.32, 0.0]),
    ("arm left", Some(1), [0.21, 0.22, 0.0]),
    ("hand left", Some(3), [0.0, -0.28, 0.0]),
    ("arm right", Some(1), [-0.21, 0.22, 0.0]),
    ("hand right", Some(5), [0.0, -0.28, 0.0]),
    ("leg left", Some(0), [0.1, -0.04, 0.0]),
    ("foot left", Some(7), [0.0, -0.42, 0.0]),
    ("leg right", Some(0), [-0.1, -0.04, 0.0]),
    ("foot right", Some(9), [0.0, -0.42, 0.0]),
];

fn person(shirt: [u8; 4], trousers: [u8; 4]) -> Result<Mesh, SceneError> {
    let (skin, shoe) = ([224, 172, 138, 255], [52, 44, 40, 255]);
    let mut clay = Clay::default();
    let body = [shirt, trousers];
    clay.tube([0.0, 1.47, 0.0], 0.66, [0.19, 0.12], [1, 0], 0.5, body);
    clay.tube([0.0, 1.79, 0.0], 0.36, [0.1, 0.11], [2, 1], 0.32, [skin; 2]);
    for (side, arm, leg) in [(1.0, 3, 7), (-1.0, 5, 9)] {
        let sleeve = [shirt, skin];
        let at = [0.22 * side, 1.43, 0.0];
        clay.tube(at, 0.64, [0.05, 0.055], [arm, arm + 1], 0.32, sleeve);
        let at = [0.1 * side, 0.94, 0.0];
        let joints = [leg, leg + 1];
        clay.tube(at, 0.9, [0.078, 0.085], joints, 0.48, [trousers; 2]);
        let at = [0.1 * side, 0.1, 0.045];
        let foot = [leg + 1, leg + 1];
        clay.tube(at, 0.1, [0.055, 0.12], foot, 0.05, [shoe; 2]);
    }
    clay.mesh()
}

/// Two steps: arms and legs swing against each other, and knees and elbows bend.
fn walk() -> Result<Clip, SceneError> {
    const KEYS: u8 = 16;
    let times = || (0..=KEYS).map(|key| f32::from(key) / f32::from(KEYS) * STRIDE);
    let about_x = |joint: usize, angle: &dyn Fn(f32) -> f32| {
        let keys = (0..=KEYS).map(|key| {
            let half = angle(f32::from(key) / f32::from(KEYS) * TAU) / 2.0;
            [half.sin(), 0.0, 0.0, half.cos()]
        });
        Track {
            joint,
            times: times().collect(),
            keys: Keys::Turn(keys.collect()),
            way: Way::Line,
        }
    };
    let bob = (0..=KEYS).map(|key| {
        let part = f32::from(key) / f32::from(KEYS) * TAU;
        [0.0, 0.9 + (2.0 * part).cos() * -0.015, 0.0]
    });
    let mut tracks = vec![Track {
        joint: 0,
        times: times().collect(),
        keys: Keys::At(bob.collect()),
        way: Way::Line,
    }];
    for (arm, leg, shift) in [(3, 7, 0.0), (5, 9, PI)] {
        tracks.push(about_x(leg, &|t| -(t + shift).sin() * 0.5));
        let knee = move |t: f32| ((t + shift).cos().max(0.0) * 0.9) + 0.08;
        tracks.push(about_x(leg + 1, &knee));
        tracks.push(about_x(arm, &|t| (t + shift).sin() * 0.45));
        tracks.push(about_x(arm + 1, &|t| {
            -0.3 - (t + shift).sin().min(0.0) * -0.3
        }));
    }
    Clip::new("walk", tracks)
}

fn turned(angle: f32) -> [f32; 4] {
    let (sin, cos) = (angle / 2.0).sin_cos();
    [0.0, sin, 0.0, cos]
}

/// What stands still.
fn stones() -> Result<Vec<Object3>, SceneError> {
    let [floor, floor_way] = cobbles()?;
    let [brick, brick_way] = bricks()?;
    let brick = Material::new()
        .picture(brick)
        .directions(brick_way)
        .rough(0.9);
    let floor = Material::new()
        .picture(floor)
        .directions(floor_way)
        .rough(0.75);
    let (wall, tower) = (
        Arc::new(brick.clone().tiles([8.0, 1.3])),
        Arc::new(brick.clone().tiles([4.0, 2.2])),
    );
    let roof = Arc::new(Material::new().color([0.36, 0.2, 0.17, 1.0]).rough(0.8));
    let iron = Arc::new(
        Material::new()
            .color([0.32, 0.34, 0.38, 1.0])
            .rough(0.4)
            .metal(1.0),
    );
    let wood = Arc::new(Material::new().color([0.52, 0.36, 0.2, 1.0]).rough(0.85));
    let glass = Material::new()
        .color([0.9, 0.8, 0.6, 1.0])
        .glow([1.0, 0.82, 0.5]);
    let glass = Arc::new(glass);
    let object = |name: &str, kind: &str, mesh: &Arc<Mesh>, material: &Arc<Material>| {
        Object3::new(Id::new(name), kind, Arc::clone(mesh))
            .white()
            .material(Arc::clone(material))
            .scenery()
    };
    let ground = Arc::new(Mesh::cuboid([HALF * 2.0 + 2.0, 0.2, HALF * 2.0 + 2.0])?);
    let floor = Arc::new(floor.tiles([7.0, 7.0]));
    let mut all = vec![object("floor", "Floor", &ground, &floor).at([0.0, -0.1, 0.0])];
    let side = Arc::new(Mesh::cuboid([HALF * 2.0, 2.4, 0.6])?);
    let round = Arc::new(Mesh::cylinder(1.5, 4.2)?);
    let hat = Arc::new(Mesh::cone(1.8, 0.0, 1.9)?);
    let post = Arc::new(Mesh::cylinder(0.05, 2.9)?);
    let light = Arc::new(Mesh::ball(0.16)?);
    for at in 0..4_u8 {
        let turn = f32::from(at) * PI / 2.0;
        let (sin, cos) = turn.sin_cos();
        // One side is open, so that the evening sun and the eye get in.
        if at != 0 {
            let name = format!("wall {at}");
            let wall = object(&name, "Wall", &side, &wall);
            all.push(wall.at([sin * HALF, 1.2, cos * HALF]).turn(turned(turn)));
        }
        let corner = [(sin + cos) * HALF, 2.1, (cos - sin) * HALF];
        let name = format!("tower {at}");
        all.push(object(&name, "Tower", &round, &tower).at(corner));
        let above = [corner[0], 5.15, corner[2]];
        all.push(object(&format!("roof {at}"), "Roof", &hat, &roof).at(above));
    }
    for (at, [x, _, z]) in lanterns().into_iter().enumerate() {
        let name = format!("post {at}");
        all.push(object(&name, "Post", &post, &iron).at([x, 1.45, z]));
        let name = format!("light {at}");
        all.push(object(&name, "Light", &light, &glass).at([x, 3.0, z]));
    }
    let crate_mesh = Arc::new(Mesh::cuboid([0.9; 3])?);
    for (at, (place, turn)) in [
        ([-8.4, 0.45, -7.6], 0.2),
        ([-7.3, 0.45, -8.3], 0.5),
        ([-7.9, 1.35, -8.0], 0.9),
        ([8.6, 0.45, -5.2], 0.1),
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("crate {at}");
        let object = Object3::new(
            Id::new(&name),
            format!("Crate {}", at + 1),
            Arc::clone(&crate_mesh),
        );
        let object = object.white().material(Arc::clone(&wood));
        all.push(object.at(place).turn(turned(turn)));
    }
    let log = Arc::new(Mesh::cylinder(0.09, 1.1)?);
    for at in 0..5_u8 {
        let turn = f32::from(at) / 5.0 * TAU;
        let (sin, cos) = turn.sin_cos();
        // Each leans to the middle.
        let lean = 0.95_f32 / 2.0;
        let across = [cos * lean.sin(), 0.0, -sin * lean.sin(), -lean.cos()];
        let name = format!("log {at}");
        let log = object(&name, "Log", &log, &wood);
        all.push(log.at([sin * 0.32, 0.32, cos * 0.32]).turn(across));
    }
    Ok(all)
}

/// The feet of the lanterns.
fn lanterns() -> [[f32; 3]; 6] {
    std::array::from_fn(|at| {
        let (sin, cos) = ((at as f32 + 0.5) / 6.0 * TAU).sin_cos();
        [sin * 7.6, 0.0, cos * 7.6]
    })
}

/// Flames that go up and fade, and smoke above them.
fn fire(seconds: f32) -> Result<Vec<Sprites>, SceneError> {
    let part = |at: u32, speed: f32| (seconds * speed + chance(at, 5)).fract();
    let beside = |at: u32, far: f32| {
        let (sin, cos) = (chance(at, 1) * TAU).sin_cos();
        [sin * far * chance(at, 2), cos * far * chance(at, 2)]
    };
    let flames = (0..70).map(|at| {
        let (up, [x, z]) = (part(at, 0.9), beside(at, 0.34));
        Sprite3 {
            at: [x * (1.0 - up * 0.7), 0.15 + up * 1.25, z * (1.0 - up * 0.7)],
            size: 0.5 * (1.0 - up) + 0.06,
            turn: 0.0,
            color: [1.0, 0.5 * (1.0 - up) + 0.12, 0.08, (1.0 - up) * 0.5],
        }
    });
    let sparks = (100..140).map(|at| {
        let (up, [x, z]) = (part(at, 0.35), beside(at, 0.5));
        let sway = (seconds * 2.0 + at as f32).sin() * 0.15 * up;
        Sprite3 {
            at: [x * (1.0 + up) + sway, 0.4 + up * 3.4, z * (1.0 + up)],
            size: 0.05,
            turn: 0.0,
            color: [1.0, 0.7, 0.3, 1.0 - up],
        }
    });
    let smoke = (200..230).map(|at| {
        let (up, [x, z]) = (part(at, 0.16), beside(at, 0.4));
        Sprite3 {
            at: [x + up * up * 1.6, 1.3 + up * 4.0, z],
            size: 0.5 + up * 1.5,
            turn: 0.0,
            color: [0.35, 0.34, 0.34, 0.16 * (1.0 - up) * (up * 6.0).min(1.0)],
        }
    });
    Ok(vec![
        Sprites::new(smoke.collect(), None, false)?,
        Sprites::new(flames.chain(sparks).collect(), None, true)?,
    ])
}

fn lighting(time: usize, seconds: f32) -> Lighting {
    // The fire breathes slowly.
    let breath = 1.0 + (seconds * 2.3).sin() * 0.06 + (seconds * 3.7).sin() * 0.05;
    let fire = |strength: f32| {
        let lamp = Lamp::new([0.0, 1.0, 0.0], strength * breath, 14.0);
        lamp.color([1.0, 0.62, 0.3]).shadows()
    };
    let lantern = |[x, _, z]: [f32; 3]| {
        let lamp = Lamp::new([x, 2.8, z], 9.0, 9.0).color([1.0, 0.85, 0.6]);
        lamp.spot([-x * 0.06, -1.0, -z * 0.06], 1.05).shadows()
    };
    match time {
        0 => Lighting::new().with_sky().lamp(fire(1.5)),
        1 => {
            let mut sun = Sun::new([0.5, 0.3, 1.0]);
            (sun.color, sun.strength) = ([1.0, 0.72, 0.46], 1.1);
            let lighting = Lighting {
                sky: [0.55, 0.58, 0.72],
                ground: [0.45, 0.36, 0.3],
                around: 0.35,
                ..Lighting::new().sun(Some(sun))
            };
            lighting.with_sky().with_haze(70.0).lamp(fire(5.0))
        }
        _ => {
            let night = Lighting::night().with_sky().lamp(fire(8.0));
            lanterns()
                .into_iter()
                .fold(night, |night, at| night.lamp(lantern(at)))
        }
    }
}

impl Yard {
    pub fn new() -> Result<Yard, SceneError> {
        let joints = JOINTS.map(|(name, parent, at)| Joint {
            name: name.to_owned(),
            parent,
            rest: Place3::at(at),
        });
        let rig = Rig::new(joints.into())?;
        let skin = Skin::new(&rig, (0..JOINTS.len()).collect(), &rig.rest())?;
        let people = [
            person([178, 60, 52, 255], [60, 66, 88, 255])?,
            person([64, 118, 168, 255], [92, 78, 62, 255])?,
            person([226, 214, 188, 255], [58, 84, 66, 255])?,
        ]
        .map(Arc::new);
        let cloth = Arc::new(Material::new().rough(0.9));
        let (mut objects, mut walkers) = (stones()?, Vec::new());
        for at in 0..WALKERS {
            let id = Id::new(format!("walker {at}"));
            let number = at as u32;
            let mesh = people.get(at % 3).unwrap_or(&people[0]);
            let name = format!("Walker {}", at + 1);
            let object = Object3::new(id.clone(), name, Arc::clone(mesh));
            objects.push(object.white().material(Arc::clone(&cloth)));
            let way = if at % 2 == 0 { 1.0 } else { -1.0 };
            walkers.push(Walker {
                id,
                far: 2.6 + (at % 4) as f32 * 1.25,
                // Six to a circle, and nobody overtakes.
                start: ((at / 4) as f32 + chance(number, 9) * 0.4) / 6.0 * TAU,
                speed: way * (1.1 + (at % 4) as f32 * 0.1),
            });
        }
        let mut state = SceneState3::new("yard");
        if let Some(camera) = Camera3::between([6.5, 4.2, 13.5], [0.0, 1.0, 0.0]) {
            state.set_camera(camera);
        }
        let mut yard = Yard {
            scene: Scene3::new(objects)?,
            state,
            walkers,
            rig,
            skin,
            walk: walk()?,
            chase: Chase::new(4.5),
            time: 0,
            follows: false,
            runs: true,
            clock: None,
            seconds: 0.0,
        };
        yard.show(0.0)?;
        Ok(yard)
    }

    pub fn rest(&mut self) {
        self.clock = None;
    }

    /// Moves everything by the time since the last frame.
    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self
            .clock
            .map_or(0.0, |last| (clock - last).clamp(0.0, 0.1));
        self.clock = Some(clock);
        if !self.runs {
            return false;
        }
        self.seconds += passed as f32;
        // All numbers are made here and fit.
        let shown = self.show(passed as f32);
        debug_assert!(shown.is_ok(), "{shown:?}");
        true
    }

    fn show(&mut self, passed: f32) -> Result<(), SceneError> {
        let chosen = self.state.selection().first().cloned();
        let followed = self
            .walkers
            .iter()
            .position(|own| Some(&own.id) == chosen.as_ref());
        for (at, walker) in self.walkers.iter().enumerate() {
            let angle = walker.start + self.seconds * walker.speed / walker.far;
            let (sin, cos) = angle.sin_cos();
            let place = [sin * walker.far, 0.0, cos * walker.far];
            let along = walker.speed.signum();
            let pace = (self.seconds * walker.speed.abs() / 1.35 + walker.start).rem_euclid(STRIDE);
            let pose: Pose = self.walk.pose(&self.rig, pace);
            let posture = self.skin.posture(&self.rig, &pose)?;
            self.scene.change(&walker.id, |object| {
                object.at = place;
                object.turn = turned(angle + along * PI / 2.0);
                object.posture = Some(posture);
            })?;
            if self.follows && at == followed.unwrap_or(0) {
                let ahead = [cos * along, 0.0, -sin * along];
                let mut camera = self.state.camera();
                self.chase.step(&mut camera, place, ahead, passed);
                self.state.set_camera(camera);
            }
        }
        self.scene.set_sprites(fire(self.seconds)?)?;
        self.scene
            .set_lighting(Some(lighting(self.time, self.seconds)))
    }

    fn set_time(&mut self, time: usize) {
        self.time = time;
        let _ = self.show(0.0);
    }

    fn follow(&mut self) {
        self.follows = !self.follows;
        self.chase = Chase::new(4.5);
        let _ = self.show(0.0);
    }
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let yard = &app.yard;
    let times = SegmentedControl::new(&TIMES, Some(yard.time))
        .label("Time of day")
        .key("yard/time")
        .on_pick(|a: &mut App, at, _| a.yard.set_time(at))
        .build(kit);
    let run = Button::new(if yard.runs { "Pause" } else { "Go on" })
        .on_press(|a: &mut App| a.yard.runs = !a.yard.runs)
        .build(kit)
        .key("yard/run");
    let follow = Button::new("Follow a walker")
        .variant(if yard.follows {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::default()
        })
        .pressed(yard.follows)
        .on_press(|a: &mut App| a.yard.follow())
        .build(kit)
        .key("yard/follow");
    let scene = SceneView3::new(
        "Courtyard",
        stage,
        |a: &App| &a.yard.scene,
        |a| &a.yard.state,
        |a| &mut a.yard.state,
    )
    .flying();
    let scene = if yard.follows { scene.guided() } else { scene };
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(space.related)
                .child(times)
                .child(run)
                .child(follow),
        )
        .child(scene.build(app, cx, kit))
}
