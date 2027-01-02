//! Landscapes, drawn by a GPU. Where there is none, these tests pass without a look
//! (`SCENE_TESTS_NEED_GPU` makes that a failure).

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;

use common::Window;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::land::{LandDetail, LandPlan, Landscape, Weather};
use rune_kit_extended_scene::solid::{Camera3, Lens, Mesh, Object3, Scene3};
use rune_kit_extended_scene::{SceneState3, SceneView3, Stage};

const SIZE: (u32, u32) = (240, 160);

struct App {
    stage: Stage,
    scene: Scene3,
    state: SceneState3,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    SceneView3::new(
        "Land",
        &app.stage,
        |a: &App| &a.scene,
        |a| &a.state,
        |a| &mut a.state,
    )
    .without_toolbar()
    .build(app, cx, &Kit::neutral(false))
}

struct Shots {
    land: Arc<Landscape>,
    window: Window<App>,
}

impl Shots {
    /// Nothing without a graphics card.
    fn new() -> Option<Shots> {
        let stage = Stage::new();
        let app = App {
            stage: stage.clone(),
            scene: Scene3::default(),
            state: SceneState3::new("land"),
        };
        let window = Window::new(app, view, &stage, SIZE, false, 1.0)?;
        let land = Arc::new(Landscape::grow(LandPlan::new().trees(200_000)).unwrap());
        Some(Shots { land, window })
    }

    /// Some frames from a place to another.
    fn shot(&mut self, from: [f32; 3], to: [f32; 3], weather: Option<Weather>) -> Vec<u8> {
        let camera = Camera3::between(from, to).unwrap();
        self.window.rt.state.state.set_camera(Camera3 {
            lens: Lens::Perspective(0.9),
            ..camera
        });
        let mut pixels = Vec::new();
        for _ in 0..2 {
            let own = weather.map(|own| (Arc::clone(&self.land), own));
            self.window.rt.state.scene.set_landscape(own).unwrap();
            pixels = self.window.frame();
        }
        pixels
    }
}

fn apart(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (i32::from(*a) - i32::from(b)).abs())
        .sum()
}

/// The average color of a part of a picture.
fn mean(window: &Window<App>, pixels: &[u8], x: [u32; 2], y: [u32; 2]) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for at_y in y[0]..y[1] {
        for at_x in x[0]..x[1] {
            let own = window.at(pixels, at_x as f32, at_y as f32);
            for (sum, own) in sum.iter_mut().zip(own) {
                *sum += f32::from(own);
            }
        }
    }
    sum.map(|own| own / ((x[1] - x[0]) * (y[1] - y[0])) as f32)
}

#[test]
fn lnd010_a_landscape_shows_in_every_detail_and_things_stand_in_it() {
    let Some(mut shots) = Shots::new() else {
        return;
    };
    // Over the wood towards the mountains.
    let high = shots.land.height(-420.0, 300.0) + 44.0;
    let (from, to) = ([-420.0, high, 300.0], [-411.0, high - 1.6, 296.0]);
    for (detail, name) in [
        (LandDetail::HIGH, "high"),
        (LandDetail::MEDIUM, "medium"),
        (LandDetail::LOW, "low"),
    ] {
        let mut weather = Weather::new();
        weather.detail = detail;
        let pixels = shots.shot(from, to, Some(weather));
        shots.window.save(&pixels, &format!("land-{name}"));
        let [red, _, blue] = mean(&shots.window, &pixels, [20, 220], [8, 24]);
        assert!(blue > red + 15.0 && blue > 90.0, "{name}: no sky");
        let [red, green, blue] = mean(&shots.window, &pixels, [20, 220], [110, 150]);
        assert!(green > red && green > blue + 8.0, "{name}: no wood");
    }

    // A box in the air before the camera shows, and one below the ground does not.
    let weather = Some(Weather::new());
    let middle = |shots: &Shots, pixels: &[u8]| mean(&shots.window, pixels, [116, 124], [76, 84]);
    let empty = shots.shot(from, to, weather);
    let empty = middle(&shots, &empty);
    for (far, shows) in [(1.5, true), (60.0, false)] {
        let place = std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * far);
        assert_eq!(place[1] > shots.land.height(place[0], place[2]), shows);
        let own = Object3::new(Id::new("box"), "Box", Mesh::cuboid([3.0; 3]).unwrap()).at(place);
        shots.window.rt.state.scene = Scene3::new(vec![own]).unwrap();
        let pixels = shots.shot(from, to, weather);
        let own = middle(&shots, &pixels);
        let other: f32 = own.iter().zip(empty).map(|(a, b)| (a - b).abs()).sum();
        assert_eq!(other > 16.0, shows, "{far}: {own:?}, {empty:?}");
    }

    // Without the landscape nothing of it stays.
    shots.window.rt.state.scene = Scene3::default();
    let pixels = shots.shot(from, to, None);
    let corner = shots.window.at(&pixels, 30.0, 30.0);
    assert!(apart(corner, shots.window.at(&pixels, 120.0, 130.0)) < 6);
}

#[test]
fn lnd034_the_graphics_card_says_how_long_each_step_takes() {
    let Some(mut shots) = Shots::new() else {
        return;
    };
    let stage = shots.window.rt.state.stage.clone();
    let high = shots.land.height(-420.0, 300.0) + 3.0;
    let (from, to) = ([-420.0, high, 300.0], [-411.0, high - 0.6, 296.0]);
    let weather = Some(Weather::new());
    shots.shot(from, to, weather);
    assert_eq!(stage.landscape_times(), None, "nobody asked");

    stage.time_landscapes(true);
    for _ in 0..4 {
        shots.shot(from, to, weather);
    }
    let timed = shots.window.gpu.device.features();
    if timed.contains(rune_kit_extended::rune::wgpu::Features::TIMESTAMP_QUERY) {
        let times = stage.landscape_times().unwrap();
        assert!(times.frames >= 2, "{times:?}");
        let all = [
            times.shadows,
            times.trees,
            times.plants,
            times.grass,
            times.ground,
            times.light,
            times.finish,
        ];
        assert!(all.iter().all(|ms| *ms > 0.0), "{times:?}");
    }
    stage.time_landscapes(false);
    assert_eq!(stage.landscape_times(), None);
}
