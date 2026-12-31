//! 2D scenes without a graphics card: Rune paints on the processor, the scene does too.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::unwrap_used
)]

mod common;

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::compose::EffectRegistry;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Picture, Polygon, Scene2};
use rune_kit_extended_scene::{SceneState2, SceneView2, Stage, Tone};

const SIZE: (u32, u32) = (480, 360);

struct App {
    stage: Stage,
    scene: Scene2,
    state: SceneState2,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let scene = SceneView2::new(
        "Plan",
        &app.stage,
        |a: &App| &a.scene,
        |a| &a.state,
        |a| &mut a.state,
    );
    col()
        .w_full()
        .h_full()
        .child(scene.build(app, cx, &Kit::neutral(false)))
}

/// Left half red, right half blue.
fn picture() -> Picture {
    let row = |x: usize| {
        if x < 4 {
            [255, 0, 0, 255]
        } else {
            [0, 0, 255, 255]
        }
    };
    let pixels = (0..64).flat_map(|at| row(at % 8)).collect();
    Picture::new(8, 8, pixels).unwrap()
}

fn sprite(mirrored: bool) -> Figure {
    Figure::Sprite {
        picture: Arc::new(picture()),
        part: [0, 0, 8, 8],
        width: 80.0,
        height: 80.0,
        mirrored,
    }
}

fn scene() -> Scene2 {
    let object = |name: &str, figure, at| Object2::new(Id::new(name), name, figure).at(at);
    let triangle = Polygon::new(vec![[0.0, 0.0], [80.0, 0.0], [0.0, 80.0]]).unwrap();
    let round = Figure::Circle { radius: 40.0 };
    Scene2::new(vec![
        object("Picture", sprite(false), [-120.0, -80.0]),
        object("Mirrored", sprite(true), [0.0, -80.0]),
        object("Round", round, [120.0, -80.0]).tone(Tone::Critical),
        object(
            "Corner",
            Figure::Polygon(Arc::new(triangle)),
            [-160.0, 40.0],
        )
        .tone(Tone::Good),
    ])
    .unwrap()
}

#[test]
fn scv005_a_2d_scene_shows_without_a_graphics_card() {
    let stage = Stage::new();
    let mut painters = EffectRegistry::new();
    stage.install(&mut painters);
    let mut state = SceneState2::new("plan");
    state.set_camera(Some(Camera2 {
        center: [0.0, 0.0],
        zoom: 1.0,
    }));
    let app = App {
        stage,
        scene: scene(),
        state,
    };
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    for _ in 0..20 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let pixels = common::paint_on_cpu(&rt, &mut painters, SIZE);
    common::save(&pixels, SIZE, "cpu-flat");

    let [left, top, wide, high] = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("plan/canvas"))
        .unwrap()
        .rect;
    let at = |x: f32, y: f32| {
        let x = (left + wide / 2.0 + x) as usize;
        let y = (top + high / 2.0 + y) as usize;
        let from = (y * SIZE.0 as usize + x) * 4;
        <[u8; 3]>::try_from(&pixels[from..from + 3]).unwrap()
    };
    let (red, blue) = ([255, 0, 0], [0, 0, 255]);
    assert_eq!([at(-140.0, -80.0), at(-100.0, -80.0)], [red, blue]);
    assert_eq!([at(-20.0, -80.0), at(20.0, -80.0)], [blue, red]);
    let floor = at(0.0, 60.0);
    assert_ne!(at(120.0, -80.0), floor, "the circle");
    assert_eq!(at(120.0 + 36.0, -80.0 - 36.0), floor, "beside the circle");
    assert_ne!(at(-150.0, 50.0), floor, "the triangle");
    assert_eq!(at(-90.0, 110.0), floor, "beside the triangle");
}
