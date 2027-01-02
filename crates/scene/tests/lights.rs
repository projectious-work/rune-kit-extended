//! Tile maps, sparks and light with shadows, drawn by a GPU and on the processor.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::unwrap_used
)]

mod common;

use std::sync::Arc;

use common::Window;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::compose::EffectRegistry;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::flat::{
    Camera2, Figure, Light2, Lighting, Object2, Picture, Polygon, Scene2, Spark, Sparks, Tiles,
};
use rune_kit_extended_scene::{SceneState2, SceneView2, Stage, Tone};

const SIZE: (u32, u32) = (480, 360);

struct App {
    stage: Stage,
    scene: Scene2,
    state: SceneState2,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let scene = SceneView2::new(
        "Cave",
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

fn app(scene: Scene2, zoom: f32) -> App {
    let mut state = SceneState2::new("cave");
    state.set_camera(Some(Camera2 {
        center: [0.0, 0.0],
        zoom,
    }));
    let stage = Stage::new();
    App {
        stage,
        scene,
        state,
    }
}

/// A picture of a scene with the color at each place around its middle, in points.
struct Seen {
    pixels: Vec<u8>,
    middle: [f32; 2],
}

impl Seen {
    fn new(rt: &Runtime<App>, pixels: Vec<u8>) -> Seen {
        let elements = rt.elements();
        let canvas = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("cave/canvas"));
        let [left, top, wide, high] = canvas.unwrap().rect;
        let middle = [left + wide / 2.0, top + high / 2.0];
        Seen { pixels, middle }
    }

    fn at(&self, [x, y]: [f32; 2]) -> [i32; 3] {
        let (x, y) = ((self.middle[0] + x) as usize, (self.middle[1] + y) as usize);
        let at = (y * SIZE.0 as usize + x) * 4;
        [0, 1, 2].map(|i| i32::from(self.pixels[at + i]))
    }

    fn bright(&self, at: [f32; 2]) -> i32 {
        self.at(at).iter().sum()
    }
}

/// The scene as the processor paints it, and as the GPU does where there is one.
fn both(scene: &Scene2, zoom: f32, name: &str) -> Vec<Seen> {
    let mut painters = EffectRegistry::new();
    let own = app(scene.clone(), zoom);
    own.stage.install(&mut painters);
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(own, view, size, Env::new(false, 1.0));
    for _ in 0..20 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let pixels = common::paint_on_cpu(&rt, &mut painters, SIZE);
    common::save(&pixels, SIZE, &format!("{name}-cpu"));
    let mut all = vec![Seen::new(&rt, pixels)];
    let own = app(scene.clone(), zoom);
    let stage = own.stage.clone();
    if let Some(mut window) = Window::new(own, view, &stage, SIZE, false, 1.0) {
        let pixels = window.settled();
        window.save(&pixels, &format!("{name}-gpu"));
        all.push(Seen::new(&window.rt, pixels));
    }
    all
}

/// Two tiles of 8 x 8 pixels: a floor whose left top quarter is red, and a gray wall.
fn tiles(size: [u32; 2], cells: Vec<u32>) -> Tiles {
    let pixel = |at: usize| match (at % 16, at / 16) {
        (0..4, 0..4) => [255, 0, 0, 255],
        (0..8, _) => [200, 160, 110, 255],
        _ => [150, 150, 150, 255],
    };
    let pixels = (0..16 * 8).flat_map(pixel).collect();
    let picture = Arc::new(Picture::new(16, 8, pixels).unwrap());
    Tiles::new(picture, [8, 8], size, cells, [20.0, 20.0]).unwrap()
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn scenery(name: &str, figure: Figure, at: [f32; 2]) -> Object2 {
    Object2::new(id(name), name, figure).at(at).scenery()
}

/// A room of 22 x 14 cells with a wall across, which leaves a gap below.
fn room() -> Scene2 {
    let cell = |at: u32| {
        let (x, y) = (at % 22, at / 22);
        let edge = x == 0 || y == 0 || x == 21 || y == 13;
        let across = (13..15).contains(&x) && y < 9;
        if edge || across { 2 } else { 1 }
    };
    let map = tiles([22, 14], (0..22 * 14).map(cell).collect()).opaque(|own| own == 2);
    let map = Figure::Tiles(Arc::new(map));
    let post = Figure::Circle { radius: 14.0 };
    let lamp = Figure::Circle { radius: 5.0 };
    let shape = vec![[0.0, 0.0], [30.0, 0.0], [30.0, 30.0]];
    let wedge = Figure::Polygon(Arc::new(Polygon::new(shape).unwrap()));
    let fire = (0..40_u8).map(|i| {
        let t = f32::from(i);
        Spark {
            at: [(t * 2.4).sin() * t * 0.4, -t],
            size: 16.0 - t * 0.3,
            turn: 0.0,
            color: [1.0, 0.45, 0.1, 0.25],
        }
    });
    let fire = Sparks::new(fire.collect()).unwrap().soft(1.0).adding();
    let mut scene = Scene2::new(vec![
        scenery("Map", map, [-220.0, -140.0]).casting(),
        Object2::new(id("Post"), "Post", post)
            .at([-60.0, 20.0])
            .tone(Tone::Accent)
            .casting(),
        scenery("Wedge", wedge, [-180.0, 60.0]).casting(),
        scenery("Lamp", lamp, [-120.0, -40.0])
            .tone(Tone::Warning)
            .glowing(),
        scenery("Fire", Figure::Sparks(Arc::new(fire)), [170.0, 90.0]),
    ])
    .unwrap();
    let lights = vec![
        Light2::new([-120.0, -40.0], 260.0).color([1.0, 0.9, 0.7]),
        Light2::new([170.0, 80.0], 90.0)
            .color([1.0, 0.5, 0.2])
            .strength(0.8),
    ];
    scene.set_lighting(Some(Lighting::new([0.1, 0.1, 0.16], lights).unwrap()));
    scene
}

#[test]
fn slt010_walls_and_bodies_throw_shadows() {
    for seen in both(&room(), 1.0, "room") {
        let near = seen.bright([-100.0, -10.0]);
        assert!(near > 350, "near the lamp: {near}");
        let behind = seen.bright([110.0, -50.0]);
        assert!(behind < 120, "behind the wall: {behind}");
        let first = seen.bright([50.0, -50.0]);
        let second = seen.bright([70.0, -50.0]);
        assert!(first > 100 && second < 70, "the wall: {first}, {second}");
        // The post lies between the lamp and this place, and the other one is as far away.
        let (shadow, open) = (seen.bright([-20.0, 60.0]), seen.bright([-20.0, -110.0]));
        assert!(shadow < 90 && open > 180, "{shadow}, {open}");
        assert!(seen.bright([-64.0, 16.0]) > 100, "the post itself");
        // No gaps between the parts of the light, above the post: a pixel is not much darker than both neighbours.
        for y in -115..0 {
            for x in -190..40 {
                let at = |dx: i32| seen.bright([(x + dx) as f32, y as f32]);
                let (own, beside) = (at(0), at(-1).min(at(1)));
                assert!(own * 2 + 20 > beside, "{own} beside {beside} at {x}, {y}");
            }
        }
        // The fire lights its place, which the lamp does not reach.
        assert!(seen.bright([170.0, 84.0]) > 300);
    }
}

#[test]
fn slt011_what_glows_keeps_its_color_in_the_dark() {
    let disc = |name: &str, x: f32| {
        scenery(name, Figure::Circle { radius: 30.0 }, [x, 0.0]).tone(Tone::Good)
    };
    let objects = vec![disc("Lit", -60.0).glowing(), disc("Dark", 60.0)];
    let mut scene = Scene2::new(objects).unwrap();
    let day = both(&scene, 1.0, "day");
    scene.set_lighting(Some(Lighting::new([0.0; 3], Vec::new()).unwrap()));
    for (day, night) in day.iter().zip(both(&scene, 1.0, "night")) {
        assert_eq!(day.at([-60.0, 0.0]), night.at([-60.0, 0.0]));
        assert_eq!(night.at([60.0, 0.0]), [0; 3]);
        assert_eq!(night.at([0.0, 0.0]), [0; 3], "the ground");
    }
}

#[test]
fn slt012_tiles_show_turned_and_without_their_neighbours() {
    let (mirrored, down, swapped) = (1 << 31, 1 << 30, 1 << 29);
    let cells = vec![1, 1 | mirrored, 1 | down, 1 | swapped | mirrored, 0, 2];
    let map = Figure::Tiles(Arc::new(tiles([6, 1], cells)));
    // 2.3 points for each unit, so that edges of cells lie within pixels.
    let scene = Scene2::new(vec![scenery("Map", map, [-60.0, -10.0])]).unwrap();
    let red = [255, 0, 0];
    for seen in both(&scene, 2.3, "tiles") {
        let quarter = |cell: f32, x: f32, y: f32| {
            let at = [-50.0 + cell * 20.0 + x * 5.0, y * 5.0];
            seen.at(at.map(|n| n * 2.3))
        };
        assert_eq!(quarter(0.0, -1.0, -1.0), red);
        assert_ne!(quarter(0.0, 1.0, -1.0), red);
        assert_eq!(quarter(1.0, 1.0, -1.0), red);
        assert_eq!(quarter(2.0, -1.0, 1.0), red);
        // A quarter turn clockwise.
        assert_eq!(quarter(3.0, 1.0, -1.0), red);
        assert_eq!(quarter(4.0, 0.0, 0.0), seen.at([0.0, 100.0]), "empty");
        // No pixel along the gray tile is anything between it and the floor.
        let (gray, ground) = ([150; 3], seen.at([0.0, 100.0]));
        for x in 93..139 {
            let own = seen.at([x as f32, 0.0]);
            let between = (0..3).all(|i| own[i] >= 150 && own[i] <= ground[i]);
            assert!(own == gray || between, "{own:?} at {x}");
        }
    }
}

#[test]
fn slt013_sparks_are_round_or_pictures_and_can_add() {
    let spark = |x: f32| Spark {
        at: [x, 0.0],
        size: 40.0,
        turn: 0.0,
        color: [0.0, 0.5, 0.0, 1.0],
    };
    let sharp = Sparks::new(vec![spark(-100.0)]).unwrap();
    let soft = Sparks::new(vec![spark(0.0)]).unwrap().soft(1.0);
    let adding = Sparks::new(vec![spark(100.0), spark(110.0)])
        .unwrap()
        .adding();
    let black = Figure::Box {
        width: 400.0,
        height: 200.0,
        corner: 0.0,
    };
    let figure = |own| Figure::Sparks(Arc::new(own));
    let mut scene = Scene2::new(vec![
        scenery("Ground", black, [0.0, 0.0]),
        scenery("Sharp", figure(sharp), [0.0, 0.0]).glowing(),
        scenery("Soft", figure(soft), [0.0, 0.0]).glowing(),
        scenery("Adding", figure(adding), [0.0, 0.0]),
    ])
    .unwrap();
    scene.set_lighting(Some(Lighting::new([0.0; 3], Vec::new()).unwrap()));
    for seen in both(&scene, 1.0, "sparks") {
        assert_eq!(seen.at([-100.0, 0.0]), [0, 128, 0]);
        assert_eq!(seen.at([-84.0, 16.0]), [0; 3], "outside of the circle");
        assert_eq!(seen.at([-100.0, 17.0]), [0, 128, 0], "within it");
        let [_, middle, _] = seen.at([0.0, 0.0]);
        let [_, edge, _] = seen.at([14.0, 0.0]);
        assert!(middle > 110 && edge < 60 && edge > 5, "{middle}, {edge}");
        let [_, twice, _] = seen.at([105.0, 0.0]);
        assert!(twice >= 254, "{twice}");
    }
}

#[test]
fn slt014_impossible_maps_sparks_and_lights_are_refused() {
    let picture = || Arc::new(Picture::new(16, 8, vec![0; 512]).unwrap());
    let map = |tile, size, cells: Vec<u32>, cell| Tiles::new(picture(), tile, size, cells, cell);
    assert!(map([8, 8], [2, 1], vec![2, 1 << 31], [1.0; 2]).is_ok());
    for refused in [
        map([8, 8], [2, 1], vec![3, 0], [1.0; 2]),
        map([8, 8], [2, 2], vec![0; 3], [1.0; 2]),
        map([0, 8], [1, 1], vec![0], [1.0; 2]),
        map([32, 8], [1, 1], vec![1], [1.0; 2]),
        map([8, 8], [0, 1], Vec::new(), [1.0; 2]),
        map([8, 8], [1, 1], vec![0], [0.0, 1.0]),
        map([8, 8], [1, 1], vec![0], [f32::NAN, 1.0]),
        map([8, 8], [1, 1], vec![0], [1.0e30, 1.0]),
    ] {
        assert!(refused.is_err());
    }
    let spark = Spark {
        at: [0.0; 2],
        size: f32::NAN,
        turn: 0.0,
        color: [1.0; 4],
    };
    assert_eq!(Sparks::new(vec![spark]).unwrap_err().code(), "bad_number");
    let sparks = Sparks::new(Vec::new()).unwrap();
    assert!(sparks.picture(picture(), [9, 0, 8, 8]).is_err());
    let refused = |light| Lighting::new([0.0; 3], vec![light]).is_err();
    assert!(refused(Light2::new([0.0; 2], 0.0)));
    assert!(refused(Light2::new([0.0; 2], f32::INFINITY)));
    assert!(refused(Light2::new([0.0; 2], 1.0).cone(f32::NAN, 1.0)));
    let many = vec![Light2::new([0.0; 2], 1.0); 257];
    assert_eq!(
        Lighting::new([0.0; 3], many).unwrap_err().code(),
        "limit_exceeded"
    );
}

#[test]
fn slt015_a_map_can_be_chosen_where_it_has_tiles() {
    let map = Figure::Tiles(Arc::new(tiles([3, 1], vec![1, 0, 1])));
    let map = Object2::new(id("Map"), "Map", map).at([100.0, 50.0]);
    assert_eq!(map.bounds(), [100.0, 50.0, 160.0, 70.0]);
    let scene = Scene2::new(vec![map]).unwrap();
    assert!(scene.pick([110.0, 60.0], 0.0).is_some());
    assert!(scene.pick([130.0, 60.0], 5.0).is_none());
    assert!(scene.pick([99.0, 60.0], 0.0).is_none());
}

#[test]
fn slt016_lamps_that_overlap_keep_their_color() {
    let ground = Figure::Box {
        width: 400.0,
        height: 200.0,
        corner: 0.0,
    };
    let mut scene = Scene2::new(vec![
        scenery("Ground", ground, [0.0, 0.0]).tone(Tone::Fixed([1.0; 3])),
    ])
    .unwrap();
    let lamp = || Light2::new([0.0, 0.0], 100.0).color([1.0, 0.5, 0.25]);
    for count in [1, 4] {
        let lights = (0..count).map(|_| lamp()).collect();
        scene.set_lighting(Some(Lighting::new([0.0; 3], lights).unwrap()));
        for seen in both(&scene, 1.0, "overlap") {
            let [red, green, blue] = seen.at([0.0, 0.0]);
            assert!(red >= 250, "{red}");
            assert!((green - 128).abs() < 6 && (blue - 64).abs() < 6);
        }
    }
}

#[test]
fn slt017_white_light_shows_the_scene_as_it_is() {
    let mut scene = room();
    scene.set_lighting(None);
    let without = both(&scene, 1.0, "room-day");
    scene.set_lighting(Some(Lighting::new([1.0; 3], Vec::new()).unwrap()));
    for (without, lit) in without.iter().zip(both(&scene, 1.0, "room-white")) {
        let pairs = without.pixels.iter().zip(&lit.pixels);
        assert!(pairs.clone().all(|(a, b)| a.abs_diff(*b) <= 1));
    }
}

/// `cargo test -p rune-kit-extended-scene --all-features --test lights slt002_the -- --ignored
/// --nocapture`. The time holds the whole frame up to its painting, so the scene needs less.
#[test]
#[ignore = "measures a time"]
#[allow(clippy::disallowed_methods, clippy::print_stdout)]
fn slt002_the_promised_time() {
    let cells = (0..2_000_u32).map(|at| u32::from(at * 7 % 11 == 0) + 1);
    let map = tiles([50, 40], cells.collect()).opaque(|picture| picture == 2);
    let mut map = Object2::new(id("map"), "Map", Figure::Tiles(Arc::new(map)));
    map.at = [-500.0, -400.0];
    map.casts = true;
    let scene = Scene2::new(vec![map]).unwrap();
    let mut rt = Runtime::new(
        app(scene, 1.0),
        view,
        (1_000.0, 800.0),
        Env::new(false, 1.0),
    );
    let mut most = 0.0_f64;
    for frame in 0..40_u16 {
        let lamp = |at: u16| {
            let [x, y] = [f32::from(at % 4), f32::from(at / 4)];
            let x = x * 250.0 - 370.0 + f32::from(frame);
            Light2::new([x, y * 260.0 - 250.0], 200.0)
        };
        let lighting = Lighting::new([0.1; 3], (0..12).map(lamp).collect());
        rt.state.scene.set_lighting(Some(lighting.unwrap()));
        rt.invalidate();
        let begin = std::time::Instant::now();
        rt.frame(1.0 / 60.0);
        // The first frames read fonts and find the size.
        if frame >= 20 {
            most = most.max(begin.elapsed().as_secs_f64() * 1_000.0);
        }
    }
    println!("2,000 tiles and 12 lamps: {most:.2} ms, at most 4");
    assert!(cfg!(debug_assertions) || most <= 4.0, "{most}");
}
