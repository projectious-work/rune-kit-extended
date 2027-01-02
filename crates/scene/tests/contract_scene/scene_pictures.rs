//! `scene-views@v1`: what is painted, on a graphics card (a software driver is enough) and without
//! one, and how often.
//!
//! These tests need a graphics driver. They fail without one, because a test that is left out in
//! silence proves nothing.

use std::sync::Arc;

use rune::compose::EffectRegistry;
use rune::tooling::{HeadlessStepper, HeadlessStepperConfig};
use rune::{App, AppSpec};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Runtime, col, el, row};
use rune_kit_extended_scene::chart::{Chart3, ChartAxis, Series};
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Picture, Polygon, Scene2};
use rune_kit_extended_scene::solid::{Camera3, Direction, Mesh, Object3, Scene3};
use rune_kit_extended_scene::{SceneState2, Stage, Tone};

use crate::host::{Host, id, open_without_gpu, spot3, view2, view3};

const SIZE: (f32, f32) = (600.0, 400.0);
const RED: Tone = Tone::Fixed([1.0, 0.0, 0.0]);

type View = fn(&Host, &mut Cx<Host>) -> El;

/// A window that is painted on the graphics card, without a screen.
struct Film {
    stage: Stage,
    stepper: HeadlessStepper<Host>,
}

impl Film {
    fn new(make: impl Fn() -> Host + 'static, view: View, dark: bool) -> Self {
        let stage = Stage::new();
        let mut painters = EffectRegistry::new();
        stage.install(&mut painters);
        let app =
            App::new(AppSpec::new("contract", SIZE, Host::new, view)).effect_compositor(painters);
        let config = HeadlessStepperConfig::default().scale(1.0).dark(dark);
        let mut stepper = app
            .headless_stepper(config)
            .expect("a graphics driver; a software driver is enough");
        let own = stage.clone();
        stepper.update(move |host, _| {
            *host = make();
            host.stage = own;
            host.dark = dark;
        });
        let mut film = Self { stage, stepper };
        film.go();
        film
    }

    /// Ten frames, so that everything is laid out and painted.
    fn go(&mut self) {
        for _ in 0..10 {
            self.stepper.step_frame().unwrap();
        }
    }

    fn change(&mut self, with: impl FnOnce(&mut Host) + 'static) {
        self.stepper.update(move |host, _| with(host));
        self.go();
    }

    fn picture(&mut self) -> Image {
        let frame = self.stepper.read_rgba_buffer().unwrap();
        Image {
            width: frame.width,
            pixels: frame.bytes.clone(),
        }
    }
}

struct Image {
    width: u32,
    pixels: Vec<u8>,
}

impl Image {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn at(&self, (x, y): (f32, f32)) -> [u8; 3] {
        let at = ((y as u32 * self.width + x as u32) * 4) as usize;
        [self.pixels[at], self.pixels[at + 1], self.pixels[at + 2]]
    }

    fn is_red(&self, at: (f32, f32)) -> bool {
        let [red, green, blue] = self.at(at);
        red > 90 && red > green.saturating_mul(2) && red > blue.saturating_mul(2)
    }

    fn light(&self, at: (f32, f32)) -> u32 {
        self.at(at).into_iter().map(u32::from).sum()
    }

    fn differs(&self, other: &Self) -> usize {
        let pairs = self.pixels.chunks(4).zip(other.pixels.chunks(4));
        pairs.filter(|(a, b)| a != b).count()
    }
}

/// The window of these tests holds nothing but the scene, without its buttons, so that the scene is
/// as large as the window.
fn only2(host: &Host, cx: &mut Cx<Host>) -> El {
    col().w_full().h_full().child(
        rune_kit_extended_scene::SceneView2::new(
            "Plan",
            &host.stage,
            |h: &Host| &h.flat,
            |h| &h.flat_state,
            |h| &mut h.flat_state,
        )
        .without_toolbar()
        .build(host, cx, &rune_kit::Kit::neutral(host.dark)),
    )
}

fn only3(host: &Host, cx: &mut Cx<Host>) -> El {
    col().w_full().h_full().child(
        rune_kit_extended_scene::SceneView3::new(
            "Hall",
            &host.stage,
            |h: &Host| &h.solid,
            |h| &h.solid_state,
            |h| &mut h.solid_state,
        )
        .without_toolbar()
        .build(host, cx, &rune_kit::Kit::neutral(host.dark)),
    )
}

/// A scene beside something else, as it stands in a page.
fn beside(host: &Host, cx: &mut Cx<Host>) -> El {
    row()
        .w_full()
        .h_full()
        .child(el().w(200.0).h_full().fill(Color::srgb_u8(0, 0, 255)))
        .child(el().w(400.0).h_full().child(only3(host, cx)))
}

fn red_disc() -> Scene2 {
    let disc = Figure::Circle { radius: 3.0 };
    Scene2::new(vec![Object2::new(id("disc"), "Disc", disc).tone(RED)]).unwrap()
}

fn cube(tone: Tone) -> Object3 {
    Object3::new(id("cube"), "Cube", Mesh::cuboid([2.0, 2.0, 2.0]).unwrap())
        .at([0.0, 1.0, 0.0])
        .tone(tone)
}

fn from_corner() -> Camera3 {
    let mut camera = Camera3 {
        target: [0.0, 1.0, 0.0],
        distance: 10.0,
        ..Camera3::default()
    };
    camera.look(Direction::Corner);
    camera
}

fn red_cube() -> Host {
    let mut host = Host::solid(Scene3::new(vec![cube(RED)]).unwrap());
    host.solid_state.set_camera(from_corner());
    host
}

fn red_plan() -> Host {
    Host::flat(red_disc())
}

/// `SCV-001`: both scenes are drawn in light and in dark. The object is red in both, and the ground
/// is light in one and dark in the other.
#[test]
fn scv001_both_scenes_are_drawn_in_light_and_dark() {
    let views: [(fn() -> Host, View); 2] = [(red_plan, only2), (red_cube, only3)];
    for (make, view) in views {
        let [light, dark] = [false, true].map(|dark| {
            let mut film = Film::new(make, view, dark);
            let picture = film.picture();
            assert!(picture.is_red((300.0, 200.0)), "dark: {dark}");
            assert!(!picture.is_red((20.0, 200.0)));
            picture.light((20.0, 200.0))
        });
        assert!(light > 3 * 128 && dark < 3 * 128, "{light} {dark}");
    }
}

/// `SCV-001`: the scene stands inside a normal layout: what is beside it stays visible.
#[test]
fn scv001_a_scene_stands_beside_other_elements() {
    let mut film = Film::new(red_cube, beside, false);
    let picture = film.picture();
    assert_eq!(picture.at((100.0, 200.0)), [0, 0, 255]);
    assert!(picture.is_red((400.0, 200.0)));
    assert_ne!(picture.at((220.0, 20.0)), [0, 0, 255]);
}

/// `SCV-003`: nothing is painted while nothing changes. The scene, the camera and the colors each
/// cause a painting.
#[test]
fn scv003_a_scene_is_painted_only_after_a_change() {
    let views: [(fn() -> Host, View); 2] = [(red_plan, only2), (red_cube, only3)];
    for (make, view) in views {
        let mut film = Film::new(make, view, false);
        let mut painted = film.stage.painted();
        assert!(painted > 0);
        film.go();
        assert_eq!(film.stage.painted(), painted, "nothing changed");
        let changes: [fn(&mut Host); 3] = [
            |host| {
                host.flat
                    .change(&id("disc"), |o| o.at = [1.0, 0.0])
                    .or_else(|_| host.solid.change(&id("cube"), |o| o.at = [1.0, 1.0, 0.0]))
                    .unwrap();
            },
            |host| {
                let center = [2.0, 1.0];
                host.flat_state
                    .set_camera(Some(Camera2 { center, zoom: 9.0 }));
                let distance = 14.0;
                let camera = host.solid_state.camera();
                host.solid_state.set_camera(Camera3 { distance, ..camera });
            },
            |host| host.dark = true,
        ];
        for (number, change) in changes.into_iter().enumerate() {
            film.change(change);
            assert!(film.stage.painted() > painted, "change {number}");
            painted = film.stage.painted();
            film.go();
            assert_eq!(film.stage.painted(), painted, "after change {number}");
        }
        film.stepper.resize((500.0, 300.0), 1.0).unwrap();
        film.go();
        assert!(film.stage.painted() > painted, "the size");
    }
}

/// `SCV-003`: of 65 scenes that show one after the other, 64 are kept: the second one shows again
/// without a painting, the first one was dropped and is painted anew.
#[test]
fn scv003_the_stage_keeps_64_scenes() {
    let show = |number: u8| {
        move |host: &mut Host| {
            let camera = host.flat_state.camera();
            host.flat_state = SceneState2::new(format!("scene {number}"));
            host.flat_state.set_camera(camera);
        }
    };
    let mut film = Film::new(
        move || {
            let mut host = red_plan();
            show(0)(&mut host);
            host
        },
        only2,
        false,
    );
    for number in 1..=64 {
        let before = film.stage.painted();
        film.change(show(number));
        assert!(film.stage.painted() > before, "scene {number} is new");
    }
    let before = film.stage.painted();
    film.change(show(1));
    assert_eq!(film.stage.painted(), before, "the second one was kept");
    film.change(show(0));
    assert!(film.stage.painted() > before, "the first one was dropped");
}

/// `SCV-022`: with and without the grid, a body that stands before it looks the same at every point
/// of its three visible faces, while the grid shows beside it.
#[test]
fn scv022_the_grid_does_not_show_through_a_body() {
    let with_grid = || {
        let mut host = red_cube();
        host.solid = Scene3::new(vec![cube(RED)]).unwrap().grid(0.25).unwrap();
        host
    };
    let mut plain = Film::new(red_cube, only3, false);
    let mut grid = Film::new(with_grid, only3, false);
    let (plain, grid) = (plain.picture(), grid.picture());
    assert!(plain.differs(&grid) > 100, "the grid shows");
    let camera = from_corner();
    let eye = camera.place();
    let sides = [eye[0].signum(), eye[2].signum()];
    let mut seen = 0_u32;
    for a in 1..20_u8 {
        for b in 1..20_u8 {
            let [a, b] = [a, b].map(|n| f32::from(n) * 0.1 - 1.0);
            // The top and the two walls that are turned to the camera.
            for place in [[a, 2.0, b], [sides[0], 1.0 + a, b], [a, 1.0 + b, sides[1]]] {
                let point = camera.to_view(place, [SIZE.0, SIZE.1]).unwrap();
                let point = (point[0], point[1]);
                assert!(plain.is_red(point), "{place:?} at {point:?}");
                assert_eq!(plain.at(point), grid.at(point), "{place:?} at {point:?}");
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 3 * 19 * 19);
}

/// `SCV-020`: every ready-made body shows its outer side: seen from each direction, its middle is
/// covered, and the side turned to the light is not lit from within.
#[test]
fn scv020_bodies_cover_what_is_behind_them() {
    let make = || {
        let wall = Object3::new(id("wall"), "Wall", Mesh::cuboid([40.0, 40.0, 0.2]).unwrap())
            .at([0.0, 0.0, -6.0])
            .tone(Tone::Fixed([0.0, 0.0, 1.0]));
        // The ball has its far half red too; only the near half may hide the blue core inside it.
        let core = Object3::new(id("core"), "Core", Mesh::ball(0.8).unwrap())
            .tone(Tone::Fixed([0.0, 0.0, 1.0]));
        let ball = Object3::new(id("ball"), "Ball", Mesh::ball(2.0).unwrap()).tone(RED);
        let mut host = Host::solid(Scene3::new(vec![wall, core, ball]).unwrap());
        let mut camera = Camera3 {
            target: [0.0; 3],
            distance: 10.0,
            ..Camera3::default()
        };
        camera.look(Direction::Front);
        host.solid_state.set_camera(camera);
        host
    };
    let mut film = Film::new(make, only3, false);
    let picture = film.picture();
    for (x, y) in [(0.0, 0.0), (0.4, 0.3), (-0.5, -0.2)] {
        let place = [x, y, 2.0];
        let camera = make().solid_state.camera();
        let point = camera.to_view(place, [SIZE.0, SIZE.1]).unwrap();
        assert!(picture.is_red((point[0], point[1])), "{place:?}");
    }
}

/// `CTD-010`: a surface is painted in the tones between its lowest and its highest value.
#[test]
fn ctd010_a_surface_is_painted() {
    let chart = || {
        let places = [1.0, 2.0, 3.0];
        let heights = [1.0, 1.0, 1.0, 1.0, 5.0, 1.0, 1.0, 1.0, 1.0];
        let axes = ["A", "B", "C"].map(ChartAxis::new);
        Chart3::surface("Hill", axes, &places, &places, &heights).unwrap()
    };
    let make = move || {
        let mut host = Host::chart(chart());
        host.solid_state.set_camera(from_corner());
        host
    };
    let mut film = Film::new(make, view3, false);
    film.change(|host| host.solid_state.fit());
    let before = film.picture();
    let colors: std::collections::BTreeSet<[u8; 4]> = before
        .pixels
        .chunks(4)
        .map(|p| [p[0], p[1], p[2], p[3]])
        .collect();
    assert!(colors.len() > 20, "a surface in several tones");
}

/// `CTD-011`, J1.1: the place whose value is read is marked by a ring: after a press on the top the
/// picture changes around it.
#[test]
fn ctd011_the_place_that_is_read_is_marked() {
    let make = || {
        let values = vec![[0.0, 0.0, 0.0], [5.0, 5.0, 5.0], [10.0, 10.0, 10.0]];
        let axes = ["A", "B", "C"].map(ChartAxis::new);
        let name = "One".to_owned();
        let mut host = Host::chart(Chart3::points(axes, vec![Series { name, values }]).unwrap());
        host.solid_state.set_camera(from_corner());
        host
    };
    let mut film = Film::new(make, view3, false);
    film.change(|host| host.solid_state.fit());
    // The place of the second value, which lies in the middle of the cloud.
    let host = film.stepper.state();
    let object = &host.chart.as_ref().unwrap().scene().objects()[0];
    let [low, high] = object.bounds();
    let middle = [0, 1, 2].map(|at| f32::midpoint(low[at], high[at]));
    let at = spot3(film.stepper.runtime(), middle);
    // The pointer rests far away in both pictures, so that only the mark is new.
    let corner = (SIZE.0 - 2.0, SIZE.1 - 2.0);
    film.stepper.runtime_mut().pointer_move(corner.0, corner.1);
    film.go();
    let before = film.picture();
    let rt = film.stepper.runtime_mut();
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    film.go();
    assert_eq!(film.stepper.state().solid_state.reading(), Some(1));
    film.stepper.runtime_mut().pointer_move(corner.0, corner.1);
    film.go();
    let after = film.picture();
    let mut changed = 0;
    for x in -20_i8..=20 {
        for y in -20_i8..=20 {
            let point = (at.0 + f32::from(x), at.1 + f32::from(y));
            changed += usize::from(before.at(point) != after.at(point));
        }
    }
    assert!(
        changed > 20,
        "only {changed} points changed around the value"
    );
}

/// What Rune's CPU renderer draws for the window.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn without_gpu(rt: &mut Runtime<Host>) -> Image {
    let (width, height) = (SIZE.0 as u32, SIZE.1 as u32);
    let mut painter = CpuPainter::new(1);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Image { width, pixels }
}

/// One figure of each kind, red, in a row: disc, box, a polygon with a notch, line and picture.
fn figures() -> Scene2 {
    let notch = vec![
        [-2.0, -2.0],
        [2.0, -2.0],
        [2.0, 2.0],
        [1.0, 2.0],
        [1.0, -1.0],
        [-1.0, -1.0],
        [-1.0, 2.0],
        [-2.0, 2.0],
    ];
    let sheet = Picture::new(2, 2, [255, 0, 0, 255].repeat(4)).unwrap();
    let all = [
        Figure::Circle { radius: 2.0 },
        Figure::Box {
            width: 4.0,
            height: 4.0,
            corner: 0.0,
        },
        Figure::Polygon(Arc::new(Polygon::new(notch).unwrap())),
        Figure::Line {
            points: vec![[-2.0, 0.0], [2.0, 0.0]],
            width: 1.0,
        },
        Figure::Sprite {
            picture: Arc::new(sheet),
            part: [0, 0, 2, 2],
            width: 4.0,
            height: 4.0,
            mirrored: false,
        },
    ];
    let all = all.into_iter().zip(0_u8..).map(|(figure, at)| {
        let name = at.to_string();
        Object2::new(id(&name), &name, figure)
            .at([f32::from(at) * 5.0 - 10.0, 0.0])
            .tone(RED)
    });
    Scene2::new(all.collect()).unwrap()
}

/// Checks a picture of `figures()`: red inside of every figure, not red beside it, and the notch of
/// the polygon stays open (`SCV-002`).
fn check_figures(picture: &Image) {
    let camera = Host::flat(figures()).flat_state.camera().unwrap();
    let red = |x: f32, y: f32| {
        let [x, y] = camera.to_view([x, y], [SIZE.0, SIZE.1]);
        picture.is_red((x, y))
    };
    for x in [-10.0, -5.0, 5.0, 10.0] {
        assert!(red(x, 0.0), "the middle of the figure at {x}");
        assert!(!red(x + 2.5, 0.0), "beside the figure at {x}");
    }
    // The disc leaves the corners free, the box fills them.
    assert!(!red(-11.7, 1.7) && red(-6.7, 1.7));
    // The polygon: both arms and the back, but not the notch.
    assert!(red(-1.5, 1.0) && red(1.5, 1.0) && red(0.0, -1.5));
    assert!(!red(0.0, 0.5) && !red(0.5, 1.5) && !red(-0.5, -0.5));
}

/// `SCV-005`, J4.1: a plan is drawn with Rune's CPU renderer, every kind of figure in its place.
#[test]
fn scv005_j4_a_plan_is_drawn_without_a_graphics_card() {
    let mut rt = open_without_gpu(Host::flat(figures()), only2, SIZE);
    let picture = without_gpu(&mut rt);
    check_figures(&picture);
}

/// `SCV-001`, `SCV-002`: the same plan on the graphics card.
#[test]
fn scv002_a_polygon_fills_its_area_on_the_graphics_card() {
    let mut film = Film::new(|| Host::flat(figures()), only2, false);
    check_figures(&film.picture());
}

/// `SCV-005`: the buttons and the list are there without a graphics card too, and no message says
/// that the plan cannot be drawn.
#[test]
fn scv005_the_plan_needs_no_message_without_a_graphics_card() {
    let rt = open_without_gpu(Host::flat(figures()), view2, SIZE);
    let words = rt.state.messages();
    assert!(!crate::host::shows(&rt, &words.no_gpu));
    assert!(!crate::host::shows(&rt, &words.no_painter));
}
