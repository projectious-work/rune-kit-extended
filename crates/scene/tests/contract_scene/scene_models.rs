//! `scene-views@v1`: what the models of the two scenes take and refuse, and what lies where.

use std::sync::Arc;

use rune_kit_extended_scene::flat::{
    Figure, MAX_CORNERS, MAX_OBJECTS, MAX_PICTURE, MAX_POINTS, Object2, Picture, Polygon, Scene2,
};
use rune_kit_extended_scene::solid::{
    Line3, MAX_LINES, MAX_TRIANGLES, MAX_VERTICES, Mesh, Note3, Object3, Points, Ray, Scene3,
};
use rune_kit_extended_scene::{MAX_NUMBER, SceneError, Tone};

use crate::host::{above, id};

fn disc(name: &str, radius: f32) -> Object2 {
    Object2::new(id(name), name, Figure::Circle { radius })
}

fn cube(name: &str) -> Object3 {
    Object3::new(id(name), name, Mesh::cuboid([1.0, 1.0, 1.0]).unwrap())
}

/// Whether a place lies in the polygon: a ray to the right crosses the edge an odd number of times.
fn inside(corners: &[[f32; 2]], [x, y]: [f32; 2]) -> bool {
    let mut odd = false;
    for (at, a) in corners.iter().enumerate() {
        let b = corners[(at + 1) % corners.len()];
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}

/// `SCV-002`: a polygon with two notches, written in both directions, is found exactly where it has
/// area.
#[test]
fn scv002_a_polygon_covers_exactly_its_area() {
    // A comb: three teeth of width 2 and height 4 on a back of height 2.
    let comb = vec![
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 6.0],
        [8.0, 6.0],
        [8.0, 2.0],
        [6.0, 2.0],
        [6.0, 6.0],
        [4.0, 6.0],
        [4.0, 2.0],
        [2.0, 2.0],
        [2.0, 6.0],
        [0.0, 6.0],
    ];
    let mut turned = comb.clone();
    turned.reverse();
    for corners in [comb, turned] {
        let polygon = Polygon::new(corners.clone()).unwrap();
        assert_eq!(polygon.corners().len(), 12);
        let object = Object2::new(id("comb"), "Comb", Figure::Polygon(Arc::new(polygon)));
        let scene = Scene2::new(vec![object]).unwrap();
        let mut hits = 0;
        // The places lie half a quarter beside every edge, so that none lies on one.
        for column in -4_i16..44 {
            for row in -4_i16..28 {
                let place = [
                    f32::from(column).mul_add(0.25, 0.125),
                    f32::from(row).mul_add(0.25, 0.125),
                ];
                let found = scene.pick(place, 0.0).is_some();
                assert_eq!(found, inside(&corners, place), "at {place:?}");
                hits += usize::from(found);
            }
        }
        // Back 10 x 2 = 20, teeth 3 x 2 x 4 = 24: 44 units with 16 places each.
        assert_eq!(hits, 44 * 16);
    }
}

/// `SCV-002`: a bow tie crosses itself and is refused.
#[test]
fn scv002_a_polygon_that_crosses_itself_is_refused() {
    let bow = vec![[0.0, 0.0], [4.0, 4.0], [4.0, 0.0], [0.0, 4.0]];
    let error = Polygon::new(bow).unwrap_err();
    assert_eq!(error.code(), "bad_shape");
    // A star drawn in one line: each of its five edges crosses two others.
    let star = [0_u8, 2, 4, 1, 3].map(|at| {
        let angle = f32::from(at) * std::f32::consts::TAU / 5.0;
        [angle.cos(), angle.sin()]
    });
    assert_eq!(Polygon::new(star.to_vec()).unwrap_err().code(), "bad_shape");
}

fn round(corners: u16) -> Vec<[f32; 2]> {
    let all = (0..corners).map(|at| {
        let angle = f32::from(at) * std::f32::consts::TAU / f32::from(corners);
        [angle.cos() * 100.0, angle.sin() * 100.0]
    });
    all.collect()
}

/// `SCV-004`: the limits of the interface catalog: 512 corners, 10,000 points, a picture of 8,192
/// pixels on a side. One more is refused.
#[test]
fn scv004_figures_are_bounded() {
    assert_eq!((MAX_CORNERS, MAX_POINTS, MAX_PICTURE), (512, 10_000, 8_192));
    Polygon::new(round(512)).unwrap();
    let error = Polygon::new(round(513)).unwrap_err();
    assert!(matches!(error, SceneError::TooMany { limit: 512, .. }));
    assert_eq!(error.code(), "limit_exceeded");

    let line = |points: u16| {
        let points = (0..points).map(|at| [f32::from(at), 0.0]).collect();
        let figure = Figure::Line { points, width: 1.0 };
        Scene2::new(vec![Object2::new(id("line"), "Line", figure)])
    };
    line(10_000).unwrap();
    let error = line(10_001).unwrap_err();
    assert!(matches!(error, SceneError::TooMany { limit: 10_000, .. }));

    assert_eq!(
        Picture::new(8_192, 1, vec![0; 8_192 * 4]).unwrap().size(),
        [8_192, 1]
    );
    for (width, height) in [(8_193_u32, 1_u32), (1, 8_193)] {
        let error = Picture::new(width, height, vec![0; 8_193 * 4]).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded", "{width} x {height}");
    }
    // A picture without size, and one whose pixels do not fill it.
    for (width, height, bytes) in [(0, 1, 0), (1, 0, 0), (2, 2, 15), (2, 2, 17)] {
        assert!(Picture::new(width, height, vec![0; bytes]).is_err());
    }
}

/// `SCV-004`: 100,000 objects are taken, one more is refused, in both scenes.
#[test]
fn scv004_objects_are_bounded() {
    assert_eq!(MAX_OBJECTS, 100_000);
    let discs = |count: usize| (0..count).map(|at| disc(&at.to_string(), 1.0)).collect();
    let mut scene = Scene2::new(discs(100_000)).unwrap();
    assert_eq!(scene.objects().len(), 100_000);
    let error = Scene2::new(discs(100_001)).unwrap_err();
    assert!(matches!(error, SceneError::TooMany { limit: 100_000, .. }));
    assert_eq!(error.code(), "limit_exceeded");
    assert!(scene.set(discs(100_001)).is_err());
    assert_eq!(scene.objects().len(), 100_000);

    let mesh = Arc::new(Mesh::cuboid([1.0, 1.0, 1.0]).unwrap());
    let cubes = |count: usize| {
        let all = (0..count).map(|at| {
            let name = at.to_string();
            Object3::new(id(&name), name, Arc::clone(&mesh))
        });
        all.collect()
    };
    assert_eq!(
        Scene3::new(cubes(100_000)).unwrap().objects().len(),
        100_000
    );
    let error = Scene3::new(cubes(100_001)).unwrap_err();
    assert!(matches!(error, SceneError::TooMany { limit: 100_000, .. }));
}

/// `SCV-004`: 2,000,000 corners and 4,000,000 triangles of a mesh, 10,000 lines. One more is refused.
#[test]
fn scv004_bodies_and_lines_are_bounded() {
    assert_eq!(
        (MAX_VERTICES, MAX_TRIANGLES, MAX_LINES),
        (2_000_000, 4_000_000, 10_000)
    );
    // The corners repeat, so that the mesh stays simple.
    let corners = |count: usize| {
        let all = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].into_iter();
        all.cycle().take(count).collect::<Vec<[f32; 3]>>()
    };
    Mesh::new(corners(2_000_000), None, None, vec![[0, 1, 2]]).unwrap();
    let error = Mesh::new(corners(2_000_001), None, None, vec![[0, 1, 2]]).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");

    let mesh = Mesh::new(corners(3), None, None, vec![[0, 1, 2]; 4_000_000]).unwrap();
    assert_eq!(mesh.triangle_count(), 4_000_000);
    let error = Mesh::new(corners(3), None, None, vec![[0, 1, 2]; 4_000_001]).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");

    let lines = |count: usize| {
        let line = Line3 {
            from: [0.0; 3],
            to: [1.0; 3],
            tone: Tone::Neutral,
            width: 1.0,
        };
        vec![line; count]
    };
    let mut scene = Scene3::default();
    scene.set_lines(lines(10_000), Vec::new()).unwrap();
    let error = scene.set_lines(lines(10_001), Vec::new()).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    assert_eq!(scene.lines().len(), 10_000);
}

/// `SCV-004`: numbers up to 1,000,000 are taken; larger ones and those that are not finite are
/// refused with their code.
#[test]
fn scv004_numbers_have_to_be_finite_and_small_enough() {
    assert!((MAX_NUMBER - 1_000_000.0).abs() < f32::EPSILON);
    Scene2::new(vec![disc("far", 1.0).at([MAX_NUMBER, -MAX_NUMBER])]).unwrap();
    Scene3::new(vec![cube("far").at([MAX_NUMBER, 0.0, -MAX_NUMBER])]).unwrap();
    for bad in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        above(MAX_NUMBER),
        -above(MAX_NUMBER),
    ] {
        let flat = [
            disc("a", 1.0).at([bad, 0.0]),
            disc("a", 1.0).at([0.0, bad]),
            disc("a", 1.0).turn(bad),
        ];
        for object in flat {
            assert_eq!(
                Scene2::new(vec![object]).unwrap_err().code(),
                "bad_number",
                "{bad}"
            );
        }
        let solid = [
            cube("a").at([bad, 0.0, 0.0]),
            cube("a").at([0.0, 0.0, bad]),
            cube("a").scale([1.0, bad, 1.0]),
            cube("a").turn([0.0, 0.0, 0.0, bad]),
        ];
        for object in solid {
            assert_eq!(
                Scene3::new(vec![object]).unwrap_err().code(),
                "bad_number",
                "{bad}"
            );
        }
        assert!(Scene2::new(vec![disc("a", bad)]).is_err());
        assert!(Polygon::new(vec![[0.0, 0.0], [bad, 0.0], [0.0, 1.0]]).is_err());
        assert!(Mesh::cuboid([1.0, bad, 1.0]).is_err());
        assert!(Mesh::ball(bad).is_err());
        assert!(Points::new(vec![[0.0, bad, 0.0]], None, 1.0).is_err());
        assert!(Points::new(vec![[0.0; 3]], None, bad).is_err());
        assert!(Scene2::default().grid(bad).is_err());
        assert!(Scene3::default().grid(bad).is_err());
        let note = Note3 {
            at: [bad, 0.0, 0.0],
            text: "x".to_owned(),
        };
        assert!(Scene3::default().set_lines(Vec::new(), vec![note]).is_err());
    }
}

/// `SCV-004`: shapes without size are refused, in both scenes.
#[test]
fn scv004_shapes_without_size_are_refused() {
    let side = |width, height| Figure::Box {
        width,
        height,
        corner: 0.0,
    };
    let line = |points, width| Figure::Line { points, width };
    let figures = [
        Figure::Circle { radius: 0.0 },
        Figure::Circle { radius: -1.0 },
        side(0.0, 1.0),
        side(1.0, 0.0),
        line(vec![[0.0, 0.0], [1.0, 0.0]], 0.0),
        line(Vec::new(), 1.0),
    ];
    for figure in figures {
        let what = format!("{figure:?}");
        let scene = Scene2::new(vec![Object2::new(id("a"), "A", figure)]);
        assert!(scene.is_err(), "{what}");
    }
    // Two corners and three on one line enclose nothing.
    for corners in [
        vec![[0.0, 0.0], [1.0, 0.0]],
        vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]],
    ] {
        assert_eq!(Polygon::new(corners).unwrap_err().code(), "bad_shape");
    }
    assert!(Mesh::cuboid([0.0, 1.0, 1.0]).is_err());
    assert!(Mesh::ball(0.0).is_err());
    assert!(Mesh::cylinder(0.0, 1.0).is_err());
    assert!(Mesh::cylinder(1.0, 0.0).is_err());
    assert!(Mesh::cone(0.0, 0.0, 1.0).is_err());
    assert!(Mesh::cone(1.0, 0.5, 0.0).is_err());
    assert!(Mesh::arrow(0.0, 1.0).is_err());
    assert!(Mesh::new(vec![[0.0; 3]], None, None, Vec::new()).is_err());
    assert!(Points::new(vec![[0.0; 3]], None, 0.0).is_err());
}

/// `SCV-004`: a triangle has to name corners that are there, and lists have to fit.
#[test]
fn scv004_a_mesh_whose_lists_do_not_fit_is_refused() {
    let corners = || vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    Mesh::new(corners(), None, None, vec![[0, 1, 2]]).unwrap();
    for mesh in [
        Mesh::new(corners(), None, None, vec![[0, 1, 3]]),
        Mesh::new(
            corners(),
            Some(vec![[0.0, 0.0, 1.0]; 2]),
            None,
            vec![[0, 1, 2]],
        ),
        Mesh::new(corners(), None, Some(vec![0.0; 4]), vec![[0, 1, 2]]),
    ] {
        assert!(mesh.is_err());
    }
}

/// `SCV-004`: an identity that occurs twice is refused by name, and an unknown one too. The scene
/// stays as it was after each refusal.
#[test]
fn scv004_a_refused_change_leaves_the_plan_as_it_was() {
    let error = Scene2::new(vec![disc("a", 1.0), disc("a", 2.0)]).unwrap_err();
    assert!(matches!(&error, SceneError::DuplicateId(twice) if *twice == id("a")));
    assert_eq!(error.code(), "duplicate_id");

    let mut scene = Scene2::new(vec![disc("a", 1.0), disc("b", 2.0).at([5.0, 0.0])]).unwrap();
    let (before, revision) = (format!("{:?}", scene.objects()), scene.revision());
    let refused = [
        scene.set(vec![disc("c", 1.0), disc("c", 1.0)]),
        scene.set(vec![disc("c", 1.0), disc("d", 0.0)]),
        scene.change(&id("a"), |a| a.at = [f32::NAN, 0.0]),
        scene.change(&id("a"), |a| a.figure = Figure::Circle { radius: 0.0 }),
        scene.change(&id("a"), |a| a.id = id("b")),
    ];
    assert!(refused.iter().all(Result::is_err), "{refused:?}");
    let error = scene.change(&id("x"), |_| ()).unwrap_err();
    assert_eq!(error.code(), "unknown_object");
    assert_eq!(format!("{:?}", scene.objects()), before);
    assert_eq!(scene.revision(), revision);
    assert!(scene.get(&id("c")).is_none());

    scene.change(&id("a"), |a| a.at = [1.0, 1.0]).unwrap();
    assert_ne!(scene.revision(), revision);
}

/// `SCV-004`: the same in space.
#[test]
fn scv004_a_refused_change_leaves_the_hall_as_it_was() {
    let error = Scene3::new(vec![cube("a"), cube("a")]).unwrap_err();
    assert_eq!(error.code(), "duplicate_id");

    let mut scene = Scene3::new(vec![cube("a"), cube("b").at([5.0, 0.0, 0.0])]).unwrap();
    let (before, revision) = (format!("{:?}", scene.objects()), scene.revision());
    let refused = [
        scene.set(vec![cube("c"), cube("c")]),
        scene.change(&id("a"), |a| a.at = [0.0, f32::INFINITY, 0.0]),
        scene.change(&id("a"), |a| a.scale = [1.0, 0.0, 1.0]),
        scene.change(&id("a"), |a| a.id = id("b")),
    ];
    assert!(refused.iter().all(Result::is_err), "{refused:?}");
    let error = scene.change(&id("x"), |_| ()).unwrap_err();
    assert_eq!(error.code(), "unknown_object");
    assert_eq!(format!("{:?}", scene.objects()), before);
    assert_eq!(scene.revision(), revision);
}

/// `SCV-004`: an error names the identity, never the name that the user gave.
#[test]
fn scv004_errors_do_not_hold_names() {
    let secret =
        |name: &str| Object2::new(id(name), "Payroll office", Figure::Circle { radius: 1.0 });
    let error = Scene2::new(vec![secret("a"), secret("a")]).unwrap_err();
    assert!(!format!("{error} {error:?}").contains("Payroll"));
}

/// The place where a ray from outside first meets the body.
fn first(object: &Object3, from: [f32; 3], along: [f32; 3]) -> Option<[f32; 3]> {
    let scene = Scene3::new(vec![object.clone()]).unwrap();
    scene.pick(Ray { from, along }, None).map(|hit| hit.at)
}

/// `SCV-020`: looked at from each of the six sides, every ready-made body shows the side that is
/// turned to the viewer. A body whose triangles face inwards would show its far side.
#[test]
fn scv020_bodies_show_their_outer_side() {
    let bodies = [
        Mesh::cuboid([2.0, 2.0, 2.0]).unwrap(),
        Mesh::ball(1.0).unwrap(),
        Mesh::cylinder(1.0, 2.0).unwrap(),
        Mesh::cone(1.0, 0.5, 2.0).unwrap(),
    ];
    for (number, mesh) in bodies.into_iter().enumerate() {
        let [low, high] = mesh.bounds();
        let middle = [0, 1, 2].map(|at| f32::midpoint(low[at], high[at]));
        let object = Object3::new(id("body"), "Body", mesh);
        for axis in 0..3 {
            for side in [-1.0_f32, 1.0] {
                let mut from = middle;
                // Beside the middle, so that no ray runs along an edge of a fan of triangles.
                from[(axis + 1) % 3] += 0.11;
                from[(axis + 2) % 3] += 0.07;
                from[axis] += side * 10.0;
                let mut along = [0.0; 3];
                along[axis] = -side;
                let at = first(&object, from, along).expect("the ray meets the body");
                assert!(
                    (at[axis] - middle[axis]) * side > 0.5,
                    "body {number}, axis {axis}, side {side}: {at:?}"
                );
            }
        }
    }
}

/// `SCV-020`: a surface of five by five places without the middle one has a hole there and is closed
/// at its corners.
#[test]
fn scv020_a_surface_has_a_hole_where_a_height_is_missing() {
    let places = [-2.0, -1.0, 0.0, 1.0, 2.0];
    let mut heights = vec![1.0_f32; 25];
    heights[12] = f32::NAN;
    let whole = Mesh::surface(&places, &places, &[1.0; 25], &[0.5; 25]).unwrap();
    let mesh = Mesh::surface(&places, &places, &heights, &[0.5; 25]).unwrap();
    assert!(mesh.triangle_count() < whole.triangle_count());
    let object = Object3::new(id("s"), "S", mesh);
    let down = [0.0, -1.0, 0.0];
    assert!(first(&object, [0.01, 10.0, 0.02], down).is_none());
    for (x, z) in [(-1.6, -1.7), (1.6, -1.7), (-1.6, 1.7), (1.6, 1.7)] {
        let at = first(&object, [x, 10.0, z], down).expect("the surface");
        assert!((at[1] - 1.0).abs() < 1e-4);
    }
}
