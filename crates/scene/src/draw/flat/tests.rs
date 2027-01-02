//! What stays from picture to picture looks the same as what is made anew.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;

use super::{Drawing2, Look2, SHEET};
use crate::draw::raster;
use crate::flat::{Camera2, Figure, Light2, Lighting, Object2, Picture, Pose2, Scene2, Spark};
use crate::flat::{Sparks, Tiles};
use crate::tone::{SceneTokens, Tone};

const SIZE: [f32; 2] = [160.0, 120.0];

fn id(at: usize) -> Id {
    Id::new(at.to_string())
}

/// Discs, boxes, lines, a map and sparks in two layers, more than two sheets of them.
fn scene() -> Scene2 {
    let mut objects: Vec<Object2> = (0..SHEET * 3)
        .map(|at| {
            let figure = match at % 3 {
                0 => Figure::Circle { radius: 4.0 },
                1 => Figure::Box {
                    width: 9.0,
                    height: 6.0,
                    corner: 2.0,
                },
                _ => Figure::Line {
                    points: vec![[-5.0, 0.0], [0.0, 3.0], [5.0, 0.0]],
                    width: 1.5,
                },
            };
            let place = [(at % 32) as f32 * 10.0, (at / 32) as f32 * 10.0];
            Object2::new(id(at), "Figure", figure)
                .at(place)
                .turn(at as f32)
                .tone(Tone::Series((at % 5) as u8))
                .layer((at % 7 == 0).into())
        })
        .collect();
    let pixels = (0..16_u8).flat_map(|n| [n * 16, 255 - n * 16, 90, 255]);
    let picture = Arc::new(Picture::new(4, 4, pixels.collect()).unwrap());
    let cells = (0..40 * 30).map(|n| n % 5).collect();
    let tiles = Tiles::new(picture, [2, 2], [40, 30], cells, [8.0, 8.0]).unwrap();
    let map = Figure::Tiles(Arc::new(tiles));
    objects.push(Object2::new(id(9_001), "Map", map).scenery().layer(-1));
    let spark = |at: u8| Spark {
        at: [f32::from(at) * 3.0, f32::from(at)],
        size: 5.0,
        turn: 0.0,
        color: [1.0, 0.5, 0.2, 0.6],
    };
    let sparks = Figure::Sparks(Arc::new(Sparks::new((0..90).map(spark).collect()).unwrap()));
    objects.push(Object2::new(id(9_002), "Sparks", sparks).layer(3));
    Scene2::new(objects).unwrap().grid(20.0).unwrap()
}

/// What a view shows besides its scene.
#[derive(Default)]
struct View {
    camera: Camera2,
    selection: BTreeSet<Id>,
    hover: Option<Id>,
    moved: Option<(Id, [f32; 2])>,
}

impl View {
    fn draw(&self, scene: &Scene2, old: Option<&Drawing2>) -> Drawing2 {
        let tokens = rune_kit::Kit::neutral(false)
            .ext::<SceneTokens>()
            .into_owned();
        let look = Look2 {
            scene,
            camera: self.camera,
            size: SIZE,
            selection: &self.selection,
            hover: self.hover.as_ref(),
            moved: self.moved.as_ref().map(|(id, at)| (id, *at)),
            tokens: &tokens,
        };
        Drawing2::new(&look, old)
    }

    /// Draws on from `old` and checks that it looks the same as without it.
    fn follow(&self, scene: &Scene2, old: &Drawing2, what: &str) -> Drawing2 {
        let (next, fresh) = (self.draw(scene, Some(old)), self.draw(scene, None));
        let [wide, high] = SIZE.map(|n| n as usize);
        let paint = |drawing| raster::paint(drawing, wide, high, 1.0);
        let (a, b) = (paint(&next), paint(&fresh));
        let differs = |at: &usize| {
            let (x, y) = (at % wide, at / wide);
            let pairs = a.at(x, y).into_iter().zip(b.at(x, y));
            pairs.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) > 0.02
        };
        let wrong = (0..wide * high).filter(differs).count();
        // A sample on an edge may fall to either side of it.
        assert!(wrong < 60, "{what}: {wrong} pixels differ");
        next
    }
}

fn kept(old: &Drawing2, new: &Drawing2) -> usize {
    let pairs = old.sheets.iter().zip(&new.sheets);
    pairs.filter(|(a, b)| Rc::ptr_eq(a, b)).count()
}

#[test]
fn spd002_what_stays_looks_like_what_is_made_anew() {
    let mut scene = scene();
    let mut view = View::default();
    view.camera.center = [80.0, 60.0];
    let mut last = view.draw(&scene, None);
    // Out of what was made at first, then within the room around it.
    for step in 1..6_u8 {
        view.camera.pan([f32::from(step) * 7.3, 4.1]);
        last = view.follow(&scene, &last, "panned");
    }
    view.hover = Some(id(300));
    view.selection = [id(100), id(310), id(9_001)].into();
    last = view.follow(&scene, &last, "with lines around objects");
    view.moved = Some((id(310), [view.camera.center[0], 70.0]));
    last = view.follow(&scene, &last, "while one is moved");
    view.camera.zoom = 1.7;
    last = view.follow(&scene, &last, "closer");
    view.moved = None;
    scene
        .change(&id(310), |own| own.at = [150.0, 70.0])
        .unwrap();
    last = view.follow(&scene, &last, "after a change");
    scene.change(&id(311), |own| own.layer = 5).unwrap();
    last = view.follow(&scene, &last, "in another order");
    let poses = [Pose2 {
        at: [140.0, 66.0],
        turn: 0.4,
    }; 3];
    scene.set_poses(200, &poses).unwrap();
    last = view.follow(&scene, &last, "after poses");
    view.selection = (0..SHEET * 2).map(id).collect();
    last = view.follow(&scene, &last, "with many lines around objects");
    let light = Light2::new([140.0, 70.0], 90.0);
    let lighting = Lighting::new([0.2; 3], vec![light]).unwrap();
    scene.set_lighting(Some(lighting));
    last = view.follow(&scene, &last, "lit");
    view.camera.pan([5.0, 3.0]);
    view.follow(&scene, &last, "lit and panned");
}

#[test]
fn spd002_only_what_changed_is_made_anew() {
    let mut scene = scene();
    let mut view = View {
        camera: Camera2::fit(scene.bounds().unwrap(), SIZE, 0.0),
        ..View::default()
    };
    let first = view.draw(&scene, None);
    let count = first.sheets.len();
    view.camera.pan([30.0, 10.0]);
    view.hover = Some(id(5));
    view.selection = [id(7)].into();
    let panned = view.draw(&scene, Some(&first));
    assert_eq!(kept(&first, &panned), count, "panned and chosen");
    scene.change(&id(40), |own| own.turn += 1.0).unwrap();
    let changed = view.draw(&scene, Some(&panned));
    assert_eq!(kept(&panned, &changed), count - 1, "one object changed");
    // Few vertices, so each zoom gives lines of the right width.
    view.camera.zoom *= 1.1;
    assert_eq!(kept(&changed, &view.draw(&scene, Some(&changed))), 0);
    let copy = scene.clone();
    scene.set(copy.objects().to_vec()).unwrap();
    assert!(scene.changed(copy.revision()).is_some(), "the same objects");
}

#[test]
fn spd002_after_a_long_way_figures_stand_where_a_new_picture_has_them() {
    let small = |at: usize| {
        let (width, height, corner) = (1.13, 1.0, 0.0);
        let figure = Figure::Box {
            width,
            height,
            corner,
        };
        Object2::new(id(at), "Figure", figure).at([at as f32 * 1.537 + 0.01, 0.0])
    };
    let scene = Scene2::new((0..20).map(small).collect()).unwrap();
    let at = |x: f32| View {
        camera: Camera2 {
            center: [x, 0.0],
            zoom: 20.0,
        },
        ..View::default()
    };
    let mut kept = at(3.0e5).draw(&scene, None);
    for step in (0..30_u8).rev() {
        kept = at(f32::from(step) * 1.0e4 + 2.3).draw(&scene, Some(&kept));
    }
    let places = |drawing: &Drawing2| -> Vec<[f32; 2]> {
        let all = drawing.sheets.iter().flat_map(|own| own.vertices.iter());
        all.map(|own| drawing.shift.to_view(own.at)).collect()
    };
    let (kept, new) = (places(&kept), places(&at(2.3).draw(&scene, None)));
    assert!(!new.is_empty() && kept.len() == new.len());
    for (a, b) in kept.iter().zip(&new) {
        let off = (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
        assert!(off < 0.02, "{off}");
    }
}
