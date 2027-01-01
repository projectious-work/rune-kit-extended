//! Surfaces, light, shadows, sprites and figures, drawn by a GPU. Where there is none, these tests
//! pass without a look (`SCENE_TESTS_NEED_GPU` makes that a failure).

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;

use common::Window;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::flat::Picture;
use rune_kit_extended_scene::solid::{
    Camera3, Joint, Lamp, Lighting, Material, Mesh, Object3, Place3, Points, Pose, Rig, Scene3,
    Skin, Sprite3, Sprites, Sun,
};
use rune_kit_extended_scene::tools::{Axis, Section};
use rune_kit_extended_scene::{SceneState3, SceneView3, Stage};

const SIZE: (u32, u32) = (400, 300);

struct App {
    stage: Stage,
    scene: Scene3,
    state: SceneState3,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    SceneView3::new(
        "Lit",
        &app.stage,
        |a: &App| &a.scene,
        |a| &a.state,
        |a| &mut a.state,
    )
    .without_toolbar()
    .build(app, cx, &Kit::neutral(false))
}

/// A picture of a scene, and the camera that saw it.
struct Shot {
    pixels: Vec<u8>,
    camera: Camera3,
    window: Window<App>,
    size: (u32, u32),
}

impl Shot {
    fn sharp(scene: Scene3, camera: Camera3, size: (u32, u32), scale: f32) -> Option<Shot> {
        let stage = Stage::new();
        let mut state = SceneState3::new("lit");
        state.set_camera(camera);
        let app = App {
            stage: stage.clone(),
            scene,
            state,
        };
        let mut window = Window::new(app, view, &stage, size, false, scale)?;
        let pixels = window.settled();
        Some(Shot {
            pixels,
            camera,
            window,
            size,
        })
    }

    fn new(scene: Scene3, camera: Camera3, name: &str) -> Option<Shot> {
        let shot = Shot::sharp(scene, camera, SIZE, 1.0)?;
        shot.window.save(&shot.pixels, name);
        Some(shot)
    }

    /// The color where a place of the scene shows.
    fn at(&self, place: [f32; 3]) -> [u8; 3] {
        let size = [self.size.0 as f32, self.size.1 as f32];
        let [x, y] = self.camera.to_view(place, size).unwrap();
        self.window.at(&self.pixels, x, y)
    }

    /// How bright a place shows, from 0 to 255.
    fn bright(&self, place: [f32; 3]) -> i32 {
        let [r, g, b] = self.at(place).map(i32::from);
        (r + g + b) / 3
    }

    fn again(&mut self, change: impl FnOnce(&mut App)) {
        change(&mut self.window.rt.state);
        self.pixels = self.window.settled();
        self.camera = self.window.rt.state.state.camera();
    }
}

fn from(place: [f32; 3], target: [f32; 3]) -> Camera3 {
    Camera3::between(place, target).unwrap()
}

fn object(name: &str, mesh: Mesh) -> Object3 {
    Object3::new(Id::new(name), name, mesh).white()
}

/// A floor at the height 0, 20 units wide.
fn floor() -> Object3 {
    object("floor", Mesh::cuboid([20.0, 0.2, 20.0]).unwrap()).at([0.0, -0.1, 0.0])
}

fn lit(objects: Vec<Object3>, lighting: Lighting) -> Scene3 {
    Scene3::new(objects).unwrap().lit(lighting).unwrap()
}

/// Only a sun, so that what it does not reach is black.
fn only_sun(toward: [f32; 3]) -> Lighting {
    Lighting {
        sun: Some(Sun::new(toward)),
        around: 0.0,
        ..Lighting::default()
    }
}

/// Only lamps.
fn only(lamps: Vec<Lamp>) -> Lighting {
    Lighting {
        lamps,
        around: 0.0,
        ..Lighting::night()
    }
}

fn picture(size: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Arc<Picture> {
    let pixels = (0..size * size).flat_map(|i| pixel(i % size, i / size));
    Arc::new(Picture::new(size, size, pixels.collect()).unwrap())
}

/// Stones in rows with their directions.
fn stones() -> [Arc<Picture>; 2] {
    let size = 256;
    let beside = |x: u32, y: u32| {
        let row = y / 32;
        let x = (x + row % 2 * 32) % 64;
        let y = y % 32;
        let edge = |at: u32, long: u32| at.min(long - 1 - at);
        (edge(x, 64), edge(y, 32), x < 32, y < 16, row)
    };
    let color = picture(size, |x, y| {
        let (dx, dy, _, _, row) = beside(x, y);
        let grain = (x * 31 + y * 17 + x * y) % 13;
        if dx.min(dy) < 2 {
            [120, 116, 110, 255]
        } else {
            let own = 168 + (row * 37 + (x / 64) * 11) % 30 + grain;
            [own as u8, (own - 62) as u8, (own - 90) as u8, 255]
        }
    });
    let directions = picture(size, |x, y| {
        let (dx, dy, left, top, _) = beside(x, y);
        let lean = |edge: u32| if edge < 5 { 70 } else { 0 };
        let (sx, sy) = (lean(dx), lean(dy));
        let u = if left { 128 - sx } else { 128 + sx };
        let v = if top { 128 + sy } else { 128 - sy };
        [u as u8, v as u8, 235, 255]
    });
    [color, directions]
}

#[test]
fn lsc001_a_lit_scene_for_people_to_look_at() {
    let [color, directions] = stones();
    let wall = Material::new()
        .picture(color)
        .directions(directions)
        .rough(0.85)
        .tiles([3.0, 1.0]);
    let mut objects = vec![
        floor().material(Material::new().color([0.62, 0.64, 0.66, 1.0]).rough(0.7)),
        object("wall", Mesh::cuboid([6.0, 2.0, 0.4]).unwrap())
            .at([0.0, 1.0, -3.0])
            .material(wall),
    ];
    for i in 0..5_u8 {
        let part = f32::from(i) / 4.0;
        for (metal, z) in [(0.0, 0.0), (1.0, 1.5)] {
            let name = format!("ball {i} {metal}");
            let own = Material::new()
                .color([0.95, 0.62, 0.3, 1.0])
                .rough(part)
                .metal(metal);
            let ball = object(&name, Mesh::ball(0.55).unwrap());
            objects.push(ball.at([f32::from(i) * 1.3 - 2.6, 0.55, z]).material(own));
        }
    }
    let glass = object("glass", Mesh::cuboid([0.8, 1.2, 0.8]).unwrap());
    objects.push(glass.at([3.6, 0.6, 1.5]).opacity(0.4));
    let glows = Material::new()
        .color([0.1, 0.1, 0.1, 1.0])
        .glow([0.2, 0.9, 1.0]);
    let sign = object("sign", Mesh::cuboid([1.4, 0.3, 0.1]).unwrap());
    objects.push(sign.at([0.0, 2.4, -2.9]).material(glows));
    let scene = lit(objects, Lighting::new().with_sky());
    let camera = from([3.5, 3.2, 7.0], [0.0, 0.7, -0.5]);
    let size = (900, 560);
    let Some(mut shot) = Shot::sharp(scene, camera, size, common::sharp()) else {
        return;
    };
    shot.window.save(&shot.pixels, "lit-day");
    shot.again(|app| {
        let lamp = |at, color, strength| Lamp::new(at, strength, 9.0).color(color);
        let lighting = Lighting::night()
            .with_sky()
            .lamp(lamp([-2.5, 2.0, 2.6], [1.0, 0.7, 0.4], 3.0).shadows())
            .lamp(lamp([2.5, 1.5, -1.0], [0.4, 0.6, 1.0], 2.0))
            .lamp(
                lamp([0.5, 4.0, 3.5], [1.0, 1.0, 0.9], 12.0)
                    .spot([0.0, -1.0, -0.8], 0.35)
                    .shadows(),
            );
        app.scene.set_lighting(Some(lighting)).unwrap();
    });
    shot.window.save(&shot.pixels, "lit-night");
}

/// A wall that faces the camera, 4 units wide.
fn wall(material: Material) -> Object3 {
    let wall = object("wall", Mesh::cuboid([4.0, 4.0, 0.2]).unwrap());
    wall.at([0.0, 0.0, -0.1]).material(material)
}

fn ahead() -> Camera3 {
    from([0.0, 0.0, 6.0], [0.0, 0.0, 0.0])
}

fn near(a: [u8; 3], b: [u8; 3], slack: u8) -> bool {
    a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= slack)
}

/// Red, green, blue and white in four quarters.
fn quarters() -> Arc<Picture> {
    picture(64, |x, y| match (x < 32, y < 32) {
        (true, true) => [255, 0, 0, 255],
        (false, true) => [0, 255, 0, 255],
        (true, false) => [0, 0, 255, 255],
        (false, false) => [255; 4],
    })
}

#[test]
fn lsc002_a_scene_without_light_shows_pictures_and_lsc011_places_them() {
    let scene = Scene3::new(vec![wall(Material::new().picture(quarters()))]).unwrap();
    let Some(mut shot) = Shot::new(scene, ahead(), "picture-even") else {
        return;
    };
    let strongest = |[r, g, b]: [u8; 3]| match (r > 120, g > 120, b > 120) {
        (true, false, false) => "red",
        (false, true, false) => "green",
        (false, false, true) => "blue",
        (true, true, true) => "white",
        _ => "other",
    };
    let corners = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let names = |shot: &Shot, part: f32| {
        corners.map(|[x, y]| strongest(shot.at([x * part, y * part, 0.0])))
    };
    assert_eq!(names(&shot, 1.0), ["red", "green", "blue", "white"]);
    // The same with light of its own.
    shot.again(|app| {
        let light = only_sun([0.0, 0.0, 1.0]);
        app.scene.set_lighting(Some(light)).unwrap();
    });
    assert_eq!(names(&shot, 1.0), ["red", "green", "blue", "white"]);
    // Twice in each direction: the upper left quarter of the wall holds all four.
    shot.again(|app| {
        let twice = Material::new().picture(quarters()).tiles([2.0, 2.0]);
        app.scene.set(vec![wall(twice)]).unwrap();
    });
    let inner = [[-1.5, 1.5], [-0.5, 1.5], [-1.5, 0.5], [-0.5, 0.5]];
    let inner = inner.map(|[x, y]| strongest(shot.at([x, y, 0.0])));
    assert_eq!(inner, ["red", "green", "blue", "white"]);
}

#[test]
fn lsc010_the_colors_of_object_corner_material_and_picture_are_multiplied() {
    let grey = picture(4, |_, _| [188, 188, 188, 255]);
    let mesh = Mesh::cuboid([4.0, 4.0, 0.2]).unwrap();
    let corners = vec![[255, 128, 255, 255]; 24];
    let mesh = mesh.with_colors(corners).unwrap();
    let material = Material::new()
        .picture(grey)
        .color([1.0, 1.0, 0.5, 1.0])
        .rough(1.0);
    let wall = object("wall", mesh).at([0.0, 0.0, -0.1]).material(material);
    let scene = lit(vec![wall], only_sun([0.0, 0.0, 1.0]));
    let Some(shot) = Shot::new(scene, ahead(), "colors") else {
        return;
    };
    let [red, green, blue] = shot.at([0.5, 0.5, 0.0]);
    assert!((170..=205).contains(&red), "{red}");
    for half in [green, blue] {
        let part = f32::from(half) / f32::from(red);
        assert!((0.42..0.62).contains(&part), "{part}");
    }
}

#[test]
fn lsc012_a_picture_is_calm_at_a_distance() {
    let checks = picture(256, |x, y| {
        let tone = if (x + y) % 2 == 0 { 255 } else { 0 };
        [tone, tone, tone, 255]
    });
    let material = Material::new().picture(checks).tiles([8.0, 8.0]);
    let scene = Scene3::new(vec![wall(material)]).unwrap();
    let Some(shot) = Shot::new(scene, ahead(), "calm") else {
        return;
    };
    let places = (0..40_u8).map(|i| shot.bright([f32::from(i) * 0.04 - 0.8, 0.3, 0.0]));
    let all: Vec<i32> = places.collect();
    let (low, high) = (all.iter().min().unwrap(), all.iter().max().unwrap());
    assert!(high - low < 12, "{low} to {high}");
}

#[test]
fn lsc013_rough_and_smooth_and_metal() {
    let ball = |name: &str, x: f32, material: Material| {
        let ball = object(name, Mesh::ball(0.9).unwrap());
        ball.at([x, 0.0, 0.0]).material(material)
    };
    let own = || Material::new().color([0.9, 0.2, 0.2, 1.0]);
    let scene = lit(
        vec![
            ball("smooth", -2.0, own().rough(0.25)),
            ball("rough", 0.0, own().rough(1.0)),
            ball("metal", 2.0, own().rough(0.25).metal(1.0)),
        ],
        only_sun([0.0, 0.0, 1.0]),
    );
    let Some(shot) = Shot::new(scene, from([0.0, 0.0, 9.0], [0.0; 3]), "rough") else {
        return;
    };
    // Green shows only in the highlight.
    let green = |x: f32, y: f32| i32::from(shot.at([x, y, 0.9])[1]);
    assert!(green(-1.9, 0.0) > green(0.0, 0.0) + 40, "a small highlight");
    let fades = |x: f32| green(x, 0.0) - green(x, 0.45);
    assert!(fades(-1.9) > fades(0.0) + 40);
    // A metal has no even light: away from the highlight it is dark, and the highlight is red.
    let [red, green, _] = shot.at([2.0, 0.55, 0.9]);
    assert!(red < 60 && green < 60, "{red} {green}");
    let [red, green, _] = shot.at([2.1, 0.1, 0.9]);
    assert!(red > green, "{red} {green}");
}

#[test]
fn lsc014_a_picture_of_directions_bends_the_light() {
    // The left half leans to the right of the picture, the right half down in it. As in glTF, the
    // upper end of a picture is +y.
    let leans = picture(64, |x, _| {
        if x < 32 {
            [218, 128, 218, 255]
        } else {
            [128, 38, 218, 255]
        }
    });
    let material = Material::new().directions(leans).rough(1.0);
    let scene = lit(vec![wall(material)], only_sun([1.0, 0.0, 1.0]));
    let Some(mut shot) = Shot::new(scene, ahead(), "directions") else {
        return;
    };
    let light = |shot: &Shot| [shot.bright([-1.0, 0.0, 0.0]), shot.bright([1.0, 0.0, 0.0])];
    let [left, right] = light(&shot);
    assert!(left > right + 30, "sun from the right: {left} {right}");
    for (toward, sign) in [
        ([-1.0, 0.0, 1.0], -1),
        ([0.0, -1.0, 1.0], -1),
        ([0.0, 1.0, 1.0], 1),
    ] {
        shot.again(|app| app.scene.set_lighting(Some(only_sun(toward))).unwrap());
        let [left, right] = light(&shot);
        assert!((left - right) * sign > 30, "{toward:?}: {left} {right}");
    }
}

#[test]
fn lsc015_what_glows_shows_in_the_dark_and_lights_nothing() {
    let glows = Material::new().glow([0.0, 0.6, 0.0]);
    let ball = object("ball", Mesh::ball(0.5).unwrap()).material(glows);
    let scene = lit(vec![ball.at([0.0, 0.5, 0.0]), floor()], only(Vec::new()));
    let Some(shot) = Shot::new(scene, from([0.0, 3.0, 6.0], [0.0; 3]), "glow") else {
        return;
    };
    assert!(
        near(shot.at([0.0, 0.5, 0.5]), [0, 153, 0], 3),
        "{:?}",
        shot.at([0.0, 0.5, 0.5])
    );
    assert_eq!(shot.bright([1.0, 0.0, 0.5]), 0);
}

/// Opaque in its left half only.
fn half() -> Material {
    let half = picture(64, |x, _| [255, 255, 255, if x < 32 { 255 } else { 0 }]);
    let red = [1.0, 0.0, 0.0, 1.0];
    Material::new().picture(half).cut_out(0.5).color(red)
}

#[test]
fn lsc016_a_cut_out_has_no_pixels_and_no_shadow() {
    let corners = [[-2.0, -1.0], [2.0, -1.0], [2.0, 1.0], [-2.0, 1.0]];
    let places = corners.map(|[x, y]| [x, y, 0.0]).to_vec();
    let uvs = corners
        .map(|[x, y]| [x / 4.0 + 0.5, 0.5 - y / 2.0])
        .to_vec();
    let sheet = Mesh::new(places, None, None, vec![[0, 1, 2], [0, 2, 3]]).unwrap();
    let sheet = object("sheet", sheet.with_uvs(uvs).unwrap());
    let sheet = sheet.at([0.0, 1.0, 0.0]).material(half());
    let scene = lit(vec![sheet, floor()], only_sun([0.0, 1.0, 1.0]));
    let Some(shot) = Shot::new(scene, from([0.0, 9.0, 4.0], [0.0; 3]), "cut-out") else {
        return;
    };
    let is_red = |[r, g, _]: [u8; 3]| r > 100 && g < 60;
    assert!(is_red(shot.at([-1.0, 1.0, 0.0])), "the sheet");
    assert!(near(shot.at([1.0, 1.0, 0.0]), [217; 3], 10), "the gap");
    assert!(shot.bright([1.0, 0.0, -1.5]) > 150, "lit through the gap");
    assert!(shot.bright([-1.0, 0.0, -1.5]) < 20, "in the shadow");
}

#[test]
fn lsc020_lamps_weaken_with_the_square_and_end_at_their_reach() {
    let lamp = Lamp::new([0.0, 1.0, 0.0], 0.5, 6.0);
    let scene = lit(vec![floor()], only(vec![lamp]));
    let Some(mut shot) = Shot::new(scene, from([0.0, 14.0, 0.1], [0.0; 3]), "lamp") else {
        return;
    };
    let light = |shot: &Shot, x: f32| {
        let part = f32::from(shot.at([x, 0.0, 0.0])[0]) / 255.0;
        ((part + 0.055) / 1.055).powf(2.4)
    };
    let (below, beside) = (light(&shot, 0.0), light(&shot, 2.0));
    // The distance is the root of 5 instead of 1, and the light falls on it aslant.
    let expected = (0.2 * (1.0_f32 - (5.0_f32 / 36.0).powi(2)).powi(2)) * 0.2_f32.sqrt();
    let part = beside / below;
    assert!(
        (part / expected - 1.0).abs() < 0.25,
        "{part} instead of {expected}"
    );
    assert!(shot.bright([5.5, 0.0, 0.0]) < 12);
    assert_eq!(shot.bright([6.5, 0.0, 0.0]), 0, "beyond the reach");
    shot.again(|app| {
        let spot = Lamp::new([0.0, 4.0, 0.0], 12.0, 20.0).spot([0.0, -1.0, 0.0], 0.4);
        app.scene.set_lighting(Some(only(vec![spot]))).unwrap();
    });
    assert!(shot.bright([1.0, 0.0, 0.0]) > 60, "within the angle");
    assert_eq!(shot.bright([2.2, 0.0, 0.0]), 0, "outside of the angle");
}

#[test]
fn lsc021_a_white_wall_in_the_sun_is_bright() {
    let material = Material::new().rough(1.0);
    let scene = lit(vec![wall(material)], only_sun([0.0, 0.0, 1.0]));
    let Some(shot) = Shot::new(scene, ahead(), "white") else {
        return;
    };
    let white = shot.bright([0.3, 0.3, 0.0]);
    assert!(white >= 217, "{white}");
}

#[test]
fn lsc022_all_lamps_light_at_once() {
    let places = (0..256_u16).map(|i| [f32::from(i % 16) - 7.5, f32::from(i / 16) - 7.5]);
    let places: Vec<[f32; 2]> = places.collect();
    let lamps = places
        .iter()
        .map(|[x, z]| Lamp::new([*x, 0.3, *z], 0.06, 0.7));
    let scene = lit(vec![floor()], only(lamps.collect()));
    let camera = from([1.0, 25.0, 9.0], [0.0; 3]);
    let Some(shot) = Shot::sharp(scene, camera, SIZE, 2.0) else {
        return;
    };
    shot.window.save(&shot.pixels, "lamps");
    for [x, z] in places {
        let (below, between) = (
            shot.bright([x, 0.0, z]),
            shot.bright([x + 0.5, 0.0, z + 0.5]),
        );
        assert!(below > between + 40, "{x} {z}: {below} {between}");
    }
}

#[test]
fn lsc023_the_sky_shows_and_haze_hides_what_is_far() {
    let ball = |name: &str, z: f32| {
        let black = Material::new().color([0.0, 0.0, 0.0, 1.0]).rough(1.0);
        object(name, Mesh::ball(1.0).unwrap())
            .at([z * 0.3, 0.0, z])
            .material(black)
    };
    let lighting = Lighting::new().with_sky();
    let scene = lit(vec![ball("near", 2.0), ball("far", -40.0)], lighting);
    let Some(mut shot) = Shot::new(scene, from([0.0, 0.0, 8.0], [0.0; 3]), "sky") else {
        return;
    };
    let (sky, ground) = (shot.at([0.0, 2.5, 0.0]), shot.at([-2.0, -2.5, 0.0]));
    assert!(sky[2] > sky[0] + 15, "blue above: {sky:?}");
    assert!(ground[0] > ground[2], "brown below: {ground:?}");
    let far = [-12.0, 0.3, -40.0];
    assert!(shot.bright(far) < 110, "clear: {}", shot.bright(far));
    shot.again(|app| {
        let hazy = Lighting::new().with_sky().with_haze(15.0);
        app.scene.set_lighting(Some(hazy)).unwrap();
    });
    let rim = shot.at([3.0, 0.3, 0.0]);
    assert!(near(shot.at(far), rim, 30), "{:?} {rim:?}", shot.at(far));
    assert!(shot.bright([0.6, 0.3, 3.0]) < 170, "what is near stays");
}

/// A box above the floor and a camera that looks down beside it.
fn box_above() -> Vec<Object3> {
    let above = object("box", Mesh::cuboid([1.0, 1.0, 1.0]).unwrap()).at([0.0, 2.0, 0.0]);
    vec![floor(), above]
}

#[test]
fn lsc030_the_sun_casts_shadows_also_from_outside_of_the_view() {
    // Towards +x: the shadow of the box lies at x = -2.
    let scene = lit(box_above(), only_sun([1.0, 1.0, 0.0]));
    let Some(mut shot) = Shot::new(scene, from([-2.0, 4.0, 5.0], [-2.0, 0.0, 0.0]), "sun") else {
        return;
    };
    assert!(shot.bright([-2.0, 0.0, 0.0]) < 10, "the shadow");
    assert!(shot.bright([-3.5, 0.0, 0.0]) > 150, "beside it");
    // From near above the floor the box itself does not show.
    shot.again(|app| {
        app.state
            .set_camera(from([-2.0, 1.5, 1.6], [-2.0, 0.0, 0.0]));
    });
    let view = [SIZE.0 as f32, SIZE.1 as f32];
    let [x, _] = shot.camera.to_view([-0.5, 1.6, 0.0], view).unwrap();
    assert!(x > view[0], "the box stands beside the view: {x}");
    assert!(shot.bright([-2.0, 0.0, 0.0]) < 10, "still the shadow");
    shot.again(|app| {
        let mut light = only_sun([1.0, 1.0, 0.0]);
        light.sun.as_mut().unwrap().shadows = false;
        app.scene.set_lighting(Some(light)).unwrap();
    });
    assert!(shot.bright([-2.0, 0.0, 0.0]) > 150, "without shadows");
}

#[test]
fn lsc032_spots_and_lamps_cast_shadows() {
    let places = [
        ([0.0, 5.0, 0.0], [0.0, 0.0, 0.0], [1.6, 0.0, 0.0]),
        ([2.5, 4.0, 0.0], [-2.2, 0.0, 0.0], [2.0, 0.0, 0.0]),
        ([0.0, 4.0, -2.5], [0.0, 0.0, 2.2], [0.0, 0.0, -2.0]),
    ];
    let Some(mut shot) = Shot::new(
        lit(box_above(), only(Vec::new())),
        from([5.0, 6.0, 8.0], [0.0; 3]),
        "dark",
    ) else {
        return;
    };
    for (i, (at, dark, bright)) in places.into_iter().enumerate() {
        let along = [-at[0], -at[1], -at[2]];
        let lamp = Lamp::new(at, 20.0, 15.0).shadows();
        for (name, lamp) in [("lamp", lamp), ("spot", lamp.spot(along, 0.9))] {
            shot.again(|app| {
                app.scene.set_lighting(Some(only(vec![lamp]))).unwrap();
            });
            shot.window.save(&shot.pixels, &format!("{name}-{i}"));
            assert!(shot.bright(dark) < 10, "{name} {i}: {}", shot.bright(dark));
            assert!(
                shot.bright(bright) > 80,
                "{name} {i}: {}",
                shot.bright(bright)
            );
        }
    }
}

#[test]
fn lsc033_no_surface_shades_itself_and_shadows_start_at_the_foot() {
    let foot = object("box", Mesh::cuboid([1.0, 1.0, 1.0]).unwrap()).at([0.0, 0.5, 0.0]);
    let ball = object("ball", Mesh::ball(1.0).unwrap()).at([3.0, 1.0, 0.0]);
    let lights = [
        ("sun", only_sun([1.0, 0.6, 0.3])),
        ("flat sun", only_sun([1.0, 0.12, 0.2])),
        (
            "lamp",
            only(vec![Lamp::new([6.0, 3.0, 2.0], 30.0, 30.0).shadows()]),
        ),
    ];
    let camera = from([4.0, 5.0, 9.0], [0.0; 3]);
    let scene = lit(vec![floor(), foot, ball], only(Vec::new()));
    let Some(mut shot) = Shot::new(scene, camera, "foot-0") else {
        return;
    };
    for (i, (name, light)) in lights.into_iter().enumerate() {
        shot.again(|app| app.scene.set_lighting(Some(light)).unwrap());
        shot.window.save(&shot.pixels, &format!("foot-{}", i + 1));
        // The open floor changes only slowly from pixel to pixel.
        let row: Vec<i32> = (0..120_u8)
            .map(|i| shot.bright([f32::from(i) * 0.03 - 2.0, 0.0, 4.0]))
            .collect();
        let steps = row.windows(2).map(|pair| pair[0].abs_diff(pair[1]));
        assert!(row.iter().all(|own| *own > 20), "{name}: {row:?}");
        assert!(steps.max().unwrap() <= 4, "{name}: {row:?}");
        let foot = shot.bright([-0.56, 0.0, 0.42]);
        assert!(foot < 40, "{name}: the shadow starts at the foot: {foot}");
    }
}

#[test]
fn lsc034_what_is_cut_away_or_see_through_casts_no_shadow() {
    let scene = lit(box_above(), only_sun([1.0, 1.0, 0.0]));
    let camera = from([-2.0, 4.0, 5.0], [-2.0, 0.0, 0.0]);
    let Some(mut shot) = Shot::new(scene, camera, "cut-0") else {
        return;
    };
    let shadow = [-2.0, 0.0, 0.0];
    assert!(shot.bright(shadow) < 10);
    shot.again(|app| {
        let plane = Section::new(Axis::Y, 1.0);
        app.state.set_section(Some(plane));
    });
    assert!(shot.bright(shadow) > 150, "the box is cut away");
    shot.again(|app| {
        app.state.set_section(None);
        let id = Id::new("box");
        app.scene.change(&id, |own| own.opacity = 0.5).unwrap();
    });
    assert!(shot.bright(shadow) > 150, "the box is see-through");
}

#[test]
fn lsc040_sprites_face_the_camera_and_bodies_hide_them() {
    let sprite = |at, color| Sprite3 {
        at,
        size: 1.6,
        turn: 0.0,
        color,
    };
    let blocker = object("box", Mesh::cuboid([1.0, 1.0, 1.0]).unwrap()).at([0.0, 0.0, 3.0]);
    let red = [1.0, 0.0, 0.0, 1.0];
    let all = vec![
        sprite([0.0, 0.0, 0.0], red),
        sprite([-2.5, 0.0, 0.0], red),
        // Before the one that is given later.
        sprite([2.5, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]),
        sprite([2.7, 0.0, -1.0], red),
    ];
    let whole = picture(8, |_, y| [255, if y < 4 { 255 } else { 0 }, 255, 255]);
    let mut scene = lit(vec![blocker], only(Vec::new()));
    let sprites = Sprites::new(all, Some(whole), false).unwrap();
    scene.set_sprites(vec![sprites]).unwrap();
    let Some(mut shot) = Shot::new(scene, from([0.0, 0.0, 9.0], [0.0; 3]), "sprites") else {
        return;
    };
    assert_eq!(shot.at([0.0, 0.0, 3.5]), [0, 0, 0], "behind the box");
    assert!(near(shot.at([-2.5, 0.3, 0.0]), [255, 0, 0], 2));
    assert!(
        near(shot.at([2.5, 0.3, 1.0]), [0, 0, 255], 2),
        "the nearer one"
    );
    // From the side they show just as wide.
    shot.again(|app| {
        app.state
            .set_camera(from([-9.0, 0.0, 0.0], [-2.5, 0.0, 0.0]))
    });
    assert!(near(shot.at([-2.5, 0.3, 0.6]), [255, 0, 0], 2));
    // Light is added where they glow.
    shot.again(|app| {
        let green = sprite([-2.5, 0.0, 0.0], [0.0, 1.0, 0.0, 1.0]);
        let red = sprite([-2.4, 0.0, 0.0], red);
        let all = Sprites::new(vec![red, green], None, true).unwrap();
        app.scene.set_sprites(vec![all]).unwrap();
    });
    let [red, green, _] = shot.at([-2.5, 0.0, 0.0]);
    assert!(red > 200 && green > 200, "{red} {green}");
}

/// A bar of three boxes along y whose upper half follows a second joint.
fn bar() -> (Mesh, Rig, Skin) {
    let (mut positions, mut triangles, mut joints, mut weights) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for row in 0..9_u16 {
        let y = f32::from(row) * 0.25;
        for [x, z] in [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]] {
            positions.push([x, y, z]);
            joints.push([0, 1, 0, 0]);
            let upper = ((y - 0.75) / 0.5).clamp(0.0, 1.0);
            weights.push([1.0 - upper, upper, 0.0, 0.0]);
        }
        for side in 0..4_u32 {
            let at = |row: u32, side: u32| row * 4 + side % 4;
            let row = u32::from(row);
            if row < 8 {
                let (a, b) = (at(row, side), at(row, side + 1));
                let (c, d) = (at(row + 1, side + 1), at(row + 1, side));
                triangles.extend([[a, c, b], [a, d, c]]);
            }
        }
    }
    let mesh = Mesh::new(positions, None, None, triangles).unwrap();
    let mesh = mesh.with_skin(joints, weights).unwrap();
    let joint = |name: &str, parent, at| Joint {
        name: name.to_owned(),
        parent,
        rest: Place3::at(at),
    };
    let rig = Rig::new(vec![
        joint("foot", None, [0.0, 0.0, 0.0]),
        joint("knee", Some(0), [0.0, 1.0, 0.0]),
    ])
    .unwrap();
    let skin = Skin::new(&rig, vec![0, 1], &rig.rest()).unwrap();
    (mesh, rig, skin)
}

#[test]
fn mvf002_a_figure_bends_casts_its_shadow_and_can_stand_many_times() {
    let (mesh, rig, skin) = bar();
    let mesh = Arc::new(mesh);
    let bent = |turn: f32| {
        let Pose(mut places) = rig.rest();
        places[1].turn = [0.0, 0.0, (turn / 2.0).sin(), (turn / 2.0).cos()];
        skin.posture(&rig, &Pose(places)).unwrap()
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    let figure = |name: &str, x: f32, turn: f32| {
        Object3::new(Id::new(name), name, Arc::clone(&mesh))
            .white()
            .at([x, 0.0, 0.0])
            .posture(bent(turn))
    };
    let back = object("back", Mesh::cuboid([12.0, 6.0, 0.1]).unwrap()).at([0.0, 2.0, -1.0]);
    let mut objects = vec![
        figure("left", -2.0, quarter),
        figure("middle", 0.0, 0.0),
        figure("right", 2.0, -quarter),
    ];
    for object in &mut objects {
        let red = Material::new().color([1.0, 0.0, 0.0, 1.0]);
        object.material = Some(Arc::new(red));
    }
    objects.push(back);
    let scene = lit(objects, only_sun([0.0, 1.0, 1.0]));
    let Some(mut shot) = Shot::new(scene, from([0.0, 1.5, 9.0], [0.0, 1.5, 0.0]), "figure") else {
        return;
    };
    let is_red = |[r, g, _]: [u8; 3]| r > 100 && g < 90;
    let tips = [[-2.7, 1.0, 0.2], [0.0, 1.7, 0.2], [2.7, 1.0, 0.2]];
    for tip in tips {
        assert!(is_red(shot.at(tip)), "{tip:?}: {:?}", shot.at(tip));
    }
    for empty in [[-2.0, 1.7, 0.0], [2.0, 1.7, 0.0], [0.7, 1.0, 0.0]] {
        assert!(!is_red(shot.at(empty)), "{empty:?}");
    }
    // The shadow on the wall behind lies lower by the distance and is bent as well.
    assert!(
        shot.bright([-2.7, 0.0, -0.95]) < 10,
        "the shadow of the bent part"
    );
    assert!(shot.bright([-3.3, 0.0, -0.95]) > 100, "beside it");
    // Selected, its line goes around the bent figure.
    shot.again(|app| app.state.select([Id::new("left")]));
    shot.window.save(&shot.pixels, "figure-selected");
}

#[test]
fn lsc010_clouds_of_points_are_lit() {
    let cloud = Points::new(vec![[0.0; 3]], None, 1.0).unwrap();
    let cloud = Object3::new(Id::new("cloud"), "Cloud", cloud).white();
    let scene = lit(vec![cloud], only_sun([1.0, 0.0, 0.0]));
    let Some(shot) = Shot::new(scene, from([0.0, 0.0, 6.0], [0.0; 3]), "points") else {
        return;
    };
    let (bright, dark) = (shot.bright([0.7, 0.0, 0.5]), shot.bright([-0.7, 0.0, 0.5]));
    assert!(bright > 150 && dark < 10, "{bright} {dark}");
}

#[test]
fn lsc035_shadows_are_computed_anew_only_when_something_changed() {
    let scene = lit(
        box_above(),
        only(vec![Lamp::new([0.0, 5.0, 0.0], 20.0, 15.0).shadows()]),
    );
    let camera = from([5.0, 6.0, 8.0], [0.0; 3]);
    let Some(mut shot) = Shot::new(scene, camera, "again") else {
        return;
    };
    let painted = |shot: &Shot| {
        let stage = &shot.window.rt.state.stage;
        (stage.painted(), stage.shadows_painted())
    };
    assert_eq!(painted(&shot).1, 6, "six sides of the lamp");
    let before = painted(&shot);
    shot.again(|app| app.state.set_camera(from([-5.0, 6.0, 8.0], [0.0; 3])));
    let after = painted(&shot);
    assert!(after.0 > before.0, "the view is new");
    assert_eq!(after.1, before.1, "what the lamp shines on is the same");
    shot.again(|app| {
        let id = Id::new("box");
        app.scene.change(&id, |own| own.at[0] = 1.0).unwrap();
    });
    assert_eq!(painted(&shot).1, before.1 + 6);
}

/// How many pixels of two pictures are not alike.
fn unlike(a: &[u8], b: &[u8]) -> usize {
    let pairs = a.chunks(4).zip(b.chunks(4));
    let far = |(a, b): &(&[u8], &[u8])| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 6);
    pairs.filter(far).count()
}

#[test]
fn lsc001_a_scene_whose_light_was_taken_away_looks_as_one_that_never_had_any() {
    let objects = || {
        let own = object("box", Mesh::cuboid([2.0; 3]).unwrap()).at([0.0, 1.0, 0.0]);
        vec![floor(), own]
    };
    let camera = from([5.0, 5.0, 7.0], [0.0; 3]);
    let plain = Scene3::new(objects()).unwrap();
    let Some(never) = Shot::new(plain, camera, "never-lit") else {
        return;
    };
    let scene = lit(objects(), Lighting::new());
    let mut shot = Shot::new(scene, camera, "no-longer-lit").unwrap();
    assert!(unlike(&never.pixels, &shot.pixels) > 1000, "light shows");
    shot.again(|app| app.scene.set_lighting(None).unwrap());
    assert!(never.pixels == shot.pixels);
    // The even light of `scene-views@v1`: a face gets brighter the more it looks to the lamp, and
    // none of them is black.
    let sides = [[0.0, 2.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 0.0]].map(|at| never.bright(at));
    assert!(
        sides.iter().all(|side| (90..=255).contains(side)),
        "{sides:?}"
    );
    assert!(sides[0] > sides[1] && sides[0] > sides[2], "{sides:?}");
}

#[test]
fn lsc010_a_mirrored_body_looks_like_the_same_body() {
    let (mesh, rig, skin) = bar();
    let (figure, cube) = (Arc::new(mesh), Arc::new(Mesh::cuboid([1.5; 3]).unwrap()));
    let posture = |mirrored: bool| {
        let Pose(mut places) = rig.rest();
        places[0].scale[0] = if mirrored { -1.0 } else { 1.0 };
        skin.posture(&rig, &Pose(places)).unwrap()
    };
    // Both meshes look the same in a mirror.
    let scene = |scale: [f32; 3], joints: bool, light: bool| {
        let own = |name: &str, x: f32, mesh: &Arc<Mesh>| {
            let mut own = Object3::new(Id::new(name), name, Arc::clone(mesh));
            (own.at, own.scale) = ([x, 1.0, 0.0], scale);
            own.white()
        };
        let mut clear = own("clear", 2.5, &cube);
        clear.opacity = 0.5;
        let mut stiff = own("figure", -2.5, &figure).posture(posture(joints));
        stiff.at[1] = 0.0;
        let objects = vec![own("box", 0.0, &cube), clear, stiff];
        let scene = Scene3::new(objects).unwrap();
        if light {
            scene.lit(Lighting::new()).unwrap()
        } else {
            scene
        }
    };
    let camera = from([2.0, 4.0, 8.0], [0.0, 1.0, 0.0]);
    let Some(mut shot) = Shot::new(scene([1.0; 3], false, false), camera, "straight") else {
        return;
    };
    for light in [false, true] {
        for selected in [false, true] {
            let mut show = |scale: [f32; 3], joints: bool, name: &str| {
                shot.again(|app| {
                    app.scene = scene(scale, joints, light);
                    let all = ["box", "figure"].map(Id::new);
                    app.state.select(all.into_iter().filter(|_| selected));
                });
                let name = format!("{name}-{light}-{selected}");
                shot.window.save(&shot.pixels, &name);
                shot.pixels.clone()
            };
            let right = show([1.0; 3], false, "straight");
            let scaled = show([-1.0, 1.0, 1.0], false, "mirrored");
            let bent = show([1.0; 3], true, "mirrored-joints");
            for (what, other) in [("scale", scaled), ("joints", bent)] {
                let count = unlike(&right, &other);
                // The line around a body differs at its edge, as other triangles make it; a line
                // that covered the bodies would take some 8,000 pixels.
                let most = if selected { 600 } else { 30 };
                assert!(count < most, "{what}, {light}, {selected}: {count}");
            }
        }
    }
}
