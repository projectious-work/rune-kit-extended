//! The scenes that are measured.

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Scene2};
use rune_kit_extended_scene::solid::{Lighting, Mesh, Object3, Points, Pose3, Scene3, Shape};
use rune_kit_extended_scene::{
    SceneError, SceneState2, SceneState3, SceneView2, SceneView3, Stage, Tone,
};

use crate::lit::{self, Crowd};

/// What plays; the names are the first column of the result.
pub const LOADS: [&str; 15] = [
    "3D, 1 000 cubes",
    "3D, 10 000 cubes",
    "3D, 100 000 cubes",
    "3D, 100 000 cubes, camera among them",
    "3D, 10 000 moving cubes",
    "3D, 100 000 cubes, 100 of them moving",
    "3D, 10 000 balls with 2 000 triangles each",
    "3D, surface with 1 000 000 triangles",
    "3D, 1 000 000 points",
    "2D, 10 000 figures",
    "2D, 100 000 figures",
    "2D, 10 000 moving figures",
    "3D, 10 000 cubes moved by poses",
    "3D, 10 000 cubes with pictures, sun, shadows and 64 lamps",
    "3D, 200 moving figures with 40 joints each",
];

pub struct App {
    crowd: Option<Crowd>,
    load: usize,
    cube: Arc<Mesh>,
    stage: Stage,
    solid: Scene3,
    solid_state: SceneState3,
    flat: Scene2,
    flat_state: SceneState2,
    bounds: [[f32; 3]; 2],
}

fn grid_place(at: usize, side: usize, apart: f32) -> [f32; 2] {
    let middle = (side as f32 - 1.0) / 2.0;
    let place = |n: usize| (n as f32 - middle) * apart;
    [place(at % side), place(at / side)]
}

fn side(count: usize) -> usize {
    (count as f64).sqrt().ceil() as usize
}

fn body(at: usize, count: usize, time: f32) -> ([f32; 3], f32) {
    let [x, z] = grid_place(at, side(count), 1.0);
    ([x, ((x + z) * 0.4 + time * 2.0).sin() + 1.4, z], time + x)
}

fn bodies(count: usize, time: f32, mesh: &Arc<Mesh>) -> Vec<Object3> {
    let one = |at: usize| {
        let (place, turn) = body(at, count, time);
        let shape = Shape::from(Arc::clone(mesh));
        Object3::new(Id::new(at.to_string()), "Body", shape)
            .at(place)
            .turn_about([0.0, 1.0, 0.0], turn)
            .tone(Tone::Series((at % 5) as u8))
    };
    (0..count).map(one).collect()
}

fn figures(count: usize, time: f32) -> Vec<Object2> {
    let one = |at: usize| {
        let [x, y] = grid_place(at, side(count), 10.0);
        let figure = if at.is_multiple_of(2) {
            Figure::Circle { radius: 3.6 }
        } else {
            Figure::Box {
                width: 7.0,
                height: 5.0,
                corner: 1.2,
            }
        };
        Object2::new(Id::new(at.to_string()), "Figure", figure)
            .at([x + (time * 2.0 + y).sin() * 2.0, y])
            .turn(time + x)
            .tone(Tone::Series((at % 5) as u8))
    };
    (0..count).map(one).collect()
}

/// 708 times 708 places make a little more than a million triangles.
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
        let (t, layer) = ((i % 10_000) as f32 / 1e4, (i / 10_000) as f32 / 100.0);
        let round = t * std::f32::consts::TAU * 3.0 + layer * 6.0;
        let far = 2.0 + 6.0 * layer + (t * 40.0).sin() * 0.4;
        let up = t * 6.0 + (layer * 30.0).sin();
        [round.cos() * far, up, round.sin() * far]
    };
    let places: Vec<[f32; 3]> = (0..1_000_000).map(point).collect();
    let values = places.iter().map(|p| (p[1] + 1.0) / 8.0).collect();
    Points::new(places, Some(values), 0.03)
}

impl App {
    pub fn new(load: usize, stage: Stage) -> Result<App, SceneError> {
        let one = |shape: Shape| vec![Object3::new(Id::new("one"), "One", shape).tone(Tone::Ramp)];
        let cube = Arc::new(Mesh::cuboid([0.7; 3])?);
        let crowd = (load == 14).then(Crowd::new).transpose()?;
        let solid = match load {
            0 => bodies(1_000, 0.0, &cube),
            1 | 4 | 12 => bodies(10_000, 0.0, &cube),
            2 | 3 | 5 => bodies(100_000, 0.0, &cube),
            6 => bodies(10_000, 0.0, &Arc::new(Mesh::ball(0.4)?)),
            13 => lit::painted(bodies(10_000, 0.0, &cube))?,
            14 => crowd.as_ref().map_or(Ok(Vec::new()), |own| own.at(0.0))?,
            7 => one(surface()?.into()),
            8 => one(cloud()?.into()),
            _ => Vec::new(),
        };
        let flat = match load {
            9 | 11 => figures(10_000, 0.0),
            10 => figures(100_000, 0.0),
            _ => Vec::new(),
        };
        let light = match load {
            13 => Some(lit::lamps()),
            14 => Some(Lighting::new()),
            _ => None,
        };
        let mut solid = Scene3::new(solid)?;
        solid.set_lighting(light)?;
        Ok(App {
            crowd,
            load,
            cube,
            stage,
            bounds: solid.bounds().unwrap_or_default(),
            solid,
            solid_state: SceneState3::new("solid"),
            flat: Scene2::new(flat)?,
            flat_state: SceneState2::new("flat"),
        })
    }

    fn is_flat(&self) -> bool {
        (9..12).contains(&self.load)
    }

    /// Goes on to the next picture, as a host does between two frames.
    pub fn step(&mut self, time: f32) -> Result<(), SceneError> {
        if self.is_flat() {
            if self.load == 11 {
                self.flat.set(figures(10_000, time))?;
            }
            let center = [(time * 1.5).sin() * 40.0, 0.0];
            let zoom = if self.load == 10 { 0.25 } else { 0.8 };
            self.flat_state.set_camera(Some(Camera2 { center, zoom }));
            return Ok(());
        }
        match self.load {
            4 => self.solid.set(bodies(10_000, time, &self.cube))?,
            5 => {
                for at in (0..100_000).step_by(1_000) {
                    let (place, turn) = body(at, 100_000, time);
                    self.solid.change(&Id::new(at.to_string()), |object| {
                        *object = object.clone().at(place).turn_about([0.0, 1.0, 0.0], turn);
                    })?;
                }
            }
            12 => {
                let poses: Vec<Pose3> = (0..10_000)
                    .map(|at| {
                        let (at, turn) = body(at, 10_000, time);
                        let (sin, cos) = (turn / 2.0).sin_cos();
                        let turn = [0.0, sin, 0.0, cos];
                        Pose3 { at, turn }
                    })
                    .collect();
                self.solid.set_poses(0, &poses)?;
            }
            14 => {
                if let Some(crowd) = &self.crowd {
                    self.solid.set(crowd.at(time)?)?;
                }
            }
            _ => {}
        }
        let mut camera = self.solid_state.camera();
        camera.around = 0.6 + time * 0.4;
        camera.fit(self.bounds, [16.0, 9.0], 0.0);
        if self.load == 3 {
            (camera.target, camera.distance, camera.up) = ([0.0, 1.0, 0.0], 12.0, 0.15);
        }
        self.solid_state.set_camera(camera);
        Ok(())
    }
}

pub fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(false);
    let page = col().w_full().h_full().fill(kit.c.bg_base);
    if app.is_flat() {
        let view = SceneView2::new(
            "Speed",
            &app.stage,
            |a: &App| &a.flat,
            |a| &a.flat_state,
            |a| &mut a.flat_state,
        );
        return page.child(view.without_toolbar().build(app, cx, &kit));
    }
    let view = SceneView3::new(
        "Speed",
        &app.stage,
        |a: &App| &a.solid,
        |a| &a.solid_state,
        |a| &mut a.solid_state,
    );
    page.child(view.without_toolbar().build(app, cx, &kit))
}
