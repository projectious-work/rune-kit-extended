//! Scenes drawn by a GPU. Where there is none, these tests pass without a look
//! (`SCENE_TESTS_NEED_GPU` makes that a failure).

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;

use common::Window;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::chart::{Chart3, ChartAxis, Series};
use rune_kit_extended_scene::flat::{Figure, Object2, Polygon, Scene2};
use rune_kit_extended_scene::solid::{Mesh, Object3, Points, Pose3, Scene3};
use rune_kit_extended_scene::{
    SceneState2, SceneState3, SceneView2, SceneView3, Stage, Tone, Tool,
};

struct App {
    stage: Stage,
    solid: Scene3,
    solid_state: SceneState3,
    flat: Scene2,
    flat_state: SceneState2,
    chart: Chart3,
    chart_state: SceneState3,
    dark: bool,
}

fn page(app: &App, inner: El) -> El {
    let kit = Kit::neutral(app.dark);
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(16.0)
        .child(inner)
}

fn solid_view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let view = SceneView3::new(
        "Bodies",
        &app.stage,
        |a: &App| &a.solid,
        |a| &a.solid_state,
        |a| &mut a.solid_state,
    );
    page(app, view.tools().build(app, cx, &kit))
}

fn flat_view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let view = SceneView2::new(
        "Figures",
        &app.stage,
        |a: &App| &a.flat,
        |a| &a.flat_state,
        |a| &mut a.flat_state,
    );
    page(app, view.build(app, cx, &kit))
}

fn chart_view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let view = SceneView3::chart(
        "Heat of the hall",
        &app.stage,
        |a: &App| &a.chart,
        |a| &a.chart_state,
        |a| &mut a.chart_state,
    );
    page(app, view.build(app, cx, &kit))
}

fn surface() -> Chart3 {
    let axes = ["Length in m", "Heat in °C", "Width in m"].map(ChartAxis::new);
    let places: Vec<f64> = (0..40).map(|i| f64::from(i) * 0.5).collect();
    let heat = |x: f64, z: f64| {
        let far = |a: f64, b: f64| ((x - a).powi(2) + (z - b).powi(2)) / 12.0;
        18.0 + 14.0 * (-far(5.0, 6.0)).exp() + 9.0 * (-far(14.0, 13.0)).exp()
    };
    let heights: Vec<f64> = places
        .iter()
        .flat_map(|z| places.iter().map(|x| heat(*x, *z)))
        .collect();
    Chart3::surface("Heat", axes, &places, &places, &heights).unwrap()
}

fn cloud() -> Chart3 {
    let axes = ["Age in days", "Effort in h", "Size in lines"].map(ChartAxis::new);
    let series = ["Bugs", "Features", "Tasks"].into_iter().zip(0_u16..);
    let series = series.map(|(name, own)| Series {
        name: name.into(),
        values: (0..60_u16)
            .map(|i| {
                let t = f64::from(i * 7 % 60) / 6.0 + f64::from(own);
                let u = f64::from(i * 13 % 60) / 6.0;
                [t, t * 0.6 + u.sin() + f64::from(own) * 2.0, u * 40.0]
            })
            .collect(),
    });
    Chart3::points(axes, series.collect()).unwrap()
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn solid() -> Scene3 {
    let cube = Arc::new(Mesh::cuboid([1.0, 1.0, 1.0]).unwrap());
    let cloud = (0..600_u16).map(|i| {
        let t = f32::from(i) * 0.1;
        [t.cos() * t * 0.02, f32::from(i) * 0.004, t.sin() * t * 0.02]
    });
    let values = (0..600_u16).map(|i| f32::from(i) / 599.0).collect();
    Scene3::new(vec![
        Object3::new(id("cube"), "Cube", Arc::clone(&cube))
            .at([0.0, 0.5, 0.0])
            .tone(Tone::Accent)
            .state("running")
            .movable()
            .labelled(),
        Object3::new(id("long"), "Long cube", cube)
            .at([2.0, 0.25, 0.5])
            .scale([1.0, 0.5, 2.0])
            .tone(Tone::Good),
        Object3::new(id("ball"), "Ball", Mesh::ball(0.6).unwrap())
            .at([-1.6, 0.6, 0.8])
            .tone(Tone::Warning),
        Object3::new(id("cone"), "Cone", Mesh::cone(0.6, 0.0, 1.4).unwrap())
            .at([-1.2, 0.7, -1.4])
            .tone(Tone::Critical),
        Object3::new(id("glass"), "Glass", Mesh::cylinder(0.6, 1.6).unwrap())
            .at([1.0, 0.8, -1.6])
            .opacity(0.4),
        Object3::new(
            id("cloud"),
            "Cloud",
            Points::new(cloud.collect(), Some(values), 0.04).unwrap(),
        )
        .at([3.2, 0.0, -1.4])
        .tone(Tone::Ramp),
    ])
    .unwrap()
    .grid(0.5)
    .unwrap()
}

fn flat() -> Scene2 {
    let arrow = Polygon::new(vec![
        [-30.0, -8.0],
        [5.0, -8.0],
        [5.0, -20.0],
        [35.0, 0.0],
        [5.0, 20.0],
        [5.0, 8.0],
        [-30.0, 8.0],
    ]);
    let way = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 50.0], [160.0, 50.0]];
    Scene2::new(vec![
        Object2::new(id("disc"), "Disc", Figure::Circle { radius: 30.0 })
            .at([0.0, 0.0])
            .tone(Tone::Accent)
            .labelled(),
        Object2::new(
            id("box"),
            "Box",
            Figure::Box {
                width: 80.0,
                height: 40.0,
                corner: 8.0,
            },
        )
        .at([120.0, 0.0])
        .turn(0.3)
        .tone(Tone::Good)
        .labelled(),
        Object2::new(
            id("arrow"),
            "Arrow",
            Figure::Polygon(Arc::new(arrow.unwrap())),
        )
        .at([240.0, 10.0])
        .tone(Tone::Warning),
        Object2::new(
            id("way"),
            "Way",
            Figure::Line {
                points: way,
                width: 6.0,
            },
        )
        .at([40.0, 60.0])
        .tone(Tone::Neutral),
    ])
    .unwrap()
    .grid(20.0)
    .unwrap()
}

fn app(dark: bool) -> App {
    App {
        stage: Stage::new(),
        solid: solid(),
        solid_state: SceneState3::new("solid"),
        flat: flat(),
        flat_state: SceneState2::new("flat"),
        chart: surface(),
        chart_state: SceneState3::new("chart"),
        dark,
    }
}

type View = fn(&App, &mut Cx<App>) -> El;

fn window(app: App, view: View, size: (u32, u32)) -> Option<Window<App>> {
    let (stage, dark) = (app.stage.clone(), app.dark);
    Window::new(app, view, &stage, size, dark, common::sharp())
}

fn pictures(view: View, name: &str) {
    for (dark, look, size) in [
        (false, "light", (900, 560)),
        (true, "dark", (900, 560)),
        (false, "narrow", (390, 760)),
    ] {
        let mut app = app(dark);
        app.solid_state.select([id("cube")]);
        app.flat_state.select([id("box")]);
        app.chart_state.select([id("492")]);
        if name == "cloud" {
            app.chart = cloud();
            app.chart_state.select([id("100")]);
            app.chart_state.open_list(true);
        }
        app.solid_state.set_tool(Tool::Move);
        app.solid_state.open_list(true);
        app.flat_state.open_list(true);
        let Some(mut window) = window(app, view, size) else {
            return;
        };
        let pixels = window.settled();
        window.save(&pixels, &format!("{name}-{look}"));
    }
}

#[test]
fn scv001_the_pictures_of_a_3d_scene() {
    pictures(solid_view, "solid");
}

#[test]
fn scv001_the_pictures_of_a_2d_scene() {
    pictures(flat_view, "flat");
}

#[test]
fn ctd010_the_pictures_of_a_surface() {
    pictures(chart_view, "surface");
}

#[test]
fn ctd010_the_pictures_of_a_cloud() {
    pictures(chart_view, "cloud");
}

/// Boxes above the grid, like the machines of a plant.
fn row_of_boxes(grid: f32) -> App {
    let cube = Arc::new(Mesh::cuboid([1.3, 1.4, 1.5]).unwrap());
    let boxes = (0..5_u8).map(|i| {
        let x = f32::from(i) * 3.0 - 6.0;
        let name = format!("{i}");
        Object3::new(id(&name), name, Arc::clone(&cube)).at([x, 1.1, 0.0])
    });
    let mut app = app(false);
    app.solid = Scene3::new(boxes.collect()).unwrap().grid(grid).unwrap();
    app
}

#[test]
fn scv022_the_grid_does_not_shine_through_what_stands_above_it() {
    let picture = |grid| {
        let mut window = window(row_of_boxes(grid), solid_view, (900, 560))?;
        let pixels = window.settled();
        window.save(&pixels, &format!("boxes-{grid}"));
        Some(pixels)
    };
    let (Some(with), Some(without)) = (picture(1.0), picture(0.0)) else {
        return;
    };
    // The faces of the boxes are grey between the words and the white floor.
    let is_box = |p: &[u8]| (0x40..0x60).contains(&p[0]);
    let pairs = with.chunks(4).zip(without.chunks(4));
    let wrong = pairs
        .filter(|(a, b)| is_box(b) && a[0].abs_diff(b[0]) > 2)
        .count();
    assert_eq!(wrong, 0, "pixels of the grid on the boxes");
}

#[test]
fn scv003_the_graphics_card_paints_a_scene_only_when_it_changed() {
    let Some(mut window) = window(app(false), solid_view, (480, 400)) else {
        return;
    };
    window.settled();
    let before = window.rt.state.stage.painted();
    assert!(before > 0, "nothing painted");
    for _ in 0..5 {
        window.frame();
    }
    assert_eq!(window.rt.state.stage.painted(), before, "the same picture");
    window.rt.state.solid = Scene3::new(Vec::new()).unwrap();
    window.settled();
    assert!(window.rt.state.stage.painted() > before, "a new picture");
}

/// The mean difference of two pictures in steps of a color.
fn apart(a: &[u8], b: &[u8]) -> f64 {
    let sum: u64 = a
        .iter()
        .zip(b)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    sum as f64 / a.len() as f64
}

/// A window on a 3D scene, drawn once.
fn drawn(scene: Scene3) -> Option<Window<App>> {
    let mut app = app(false);
    app.solid = scene;
    let mut window = window(app, solid_view, (480, 360))?;
    window.settled();
    Some(window)
}

#[test]
fn spd013_a_ball_of_a_cloud_looks_like_a_ball() {
    let places = [[-1.0, 0.0, 0.0], [0.4, 0.3, 0.9], [1.0, -0.4, -0.5]];
    let scale = [1.0, 1.4, 0.7];
    let balls = places.iter().zip(["a", "b", "c"]).map(|(at, name)| {
        let at = std::array::from_fn(|i| at[i] * scale[i]);
        let ball = Mesh::ball(0.45).unwrap();
        let one = Object3::new(id(name), name, ball).at(at).scale(scale);
        one.tone(Tone::Accent)
    });
    let points = Points::new(places.to_vec(), None, 0.45).unwrap();
    let cloud = Object3::new(id("cloud"), "Cloud", points).scale(scale);
    let balls = Scene3::new(balls.collect()).unwrap();
    let cloud = Scene3::new(vec![cloud.tone(Tone::Accent)]).unwrap();
    let (Some(mut balls), Some(mut cloud)) = (drawn(balls), drawn(cloud)) else {
        return;
    };
    let (a, b) = (balls.frame(), cloud.frame());
    balls.save(&a, "balls");
    cloud.save(&b, "cloud");
    assert!(apart(&a, &b) < 0.6, "{}", apart(&a, &b));
}

#[test]
fn spd001_a_scene_that_changed_looks_like_a_new_one() {
    let cube = Arc::new(Mesh::cuboid([0.7; 3]).unwrap());
    let one = |at: usize| {
        let place = [(at % 20) as f32 - 10.0, 0.0, (at / 20) as f32 - 10.0];
        let object = Object3::new(id(&at.to_string()), "Cube", Arc::clone(&cube));
        object.at(place).tone(Tone::Series((at % 5) as u8))
    };
    let Some(mut window) = drawn(Scene3::new((0..400).map(one).collect()).unwrap()) else {
        return;
    };
    let scene = &mut window.rt.state.solid;
    for at in [3, 77, 78, 399] {
        let change = |own: &mut Object3| {
            own.at[1] += 1.5;
            own.tone = Tone::Critical;
        };
        scene.change(&id(&at.to_string()), change).unwrap();
    }
    let pose = |at: usize| Pose3 {
        at: [(at % 20) as f32 - 10.0, 1.0, (at / 20) as f32 - 10.0],
        turn: [0.0, 0.38, 0.0, 0.92],
    };
    let poses: Vec<Pose3> = (200..260).map(pose).collect();
    scene.set_poses(200, &poses).unwrap();
    let whole = Scene3::new(scene.objects().to_vec()).unwrap();
    let now = window.settled();
    let mut fresh = drawn(whole).unwrap();
    let anew = fresh.settled();
    window.save(&now, "changed");
    fresh.save(&anew, "anew");
    assert!(apart(&now, &anew) < 0.01, "{}", apart(&now, &anew));
}
