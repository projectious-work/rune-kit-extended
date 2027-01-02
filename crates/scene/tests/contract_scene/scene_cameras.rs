//! `scene-views@v1`: the cameras of the plan and of the hall.

use rune_kit_extended::model::base::Id;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Scene2};
use rune_kit_extended_scene::solid::{Camera3, Direction, Lens, Ray};

const WIDE: [f32; 2] = [800.0, 500.0];
const NARROW: [f32; 2] = [390.0, 700.0];

fn close(a: [f32; 2], b: [f32; 2], within: f32) -> bool {
    (a[0] - b[0]).abs() <= within && (a[1] - b[1]).abs() <= within
}

/// How many points one unit of the scene is long.
fn unit(camera: &Camera2) -> f32 {
    camera.to_view([1.0, 0.0], WIDE)[0] - camera.to_view([0.0, 0.0], WIDE)[0]
}

/// `SCV-010`, J1.1: the place under the pointer stays there, near and far, in and out.
#[test]
fn scv010_zooming_keeps_the_place_under_the_pointer() {
    for pointer in [[0.0, 0.0], [400.0, 250.0], [799.0, 10.0], [123.0, 456.0]] {
        for factor in [0.5, 0.9, 1.1, 2.0, 3.0] {
            let mut camera = Camera2 {
                center: [12.0, -7.0],
                zoom: 4.0,
            };
            let wide = unit(&camera);
            let before = camera.to_scene(pointer, WIDE);
            camera.zoom_at(pointer, factor, WIDE);
            let after = camera.to_view(before, WIDE);
            assert!(close(after, pointer, 0.05), "{factor}: {after:?}");
            // One unit of the scene grows by the factor.
            assert!((unit(&camera) - wide * factor).abs() < 1e-2);
        }
    }
}

/// `SCV-010`, J1.1: what lies under the pointer goes with it by the same number of points.
#[test]
fn scv010_moving_the_view_follows_the_pointer() {
    for zoom in [0.5, 1.0, 16.0] {
        let mut camera = Camera2 {
            center: [3.0, 4.0],
            zoom,
        };
        let place = camera.to_scene([300.0, 200.0], WIDE);
        camera.pan([37.0, -21.0]);
        let now = camera.to_view(place, WIDE);
        assert!(close(now, [337.0, 179.0], 0.05), "{zoom}: {now:?}");
    }
}

/// `SCV-010`: a place of the scene and its point in the view belong to each other.
#[test]
fn scv010_places_and_points_belong_to_each_other() {
    let camera = Camera2 {
        center: [3.0, 4.0],
        zoom: 8.0,
    };
    assert!(close(
        camera.to_view([3.0, 4.0], WIDE),
        [400.0, 250.0],
        0.01
    ));
    for point in [[0.0, 0.0], [800.0, 500.0], [20.0, 400.0]] {
        let there = camera.to_view(camera.to_scene(point, WIDE), WIDE);
        assert!(close(there, point, 0.05));
    }
}

fn cameras() -> Vec<Camera3> {
    let mut all = Vec::new();
    for lens in [Lens::Parallel, Camera3::default().lens] {
        for from in [
            Direction::Corner,
            Direction::Front,
            Direction::Right,
            Direction::Top,
        ] {
            let mut camera = Camera3 {
                lens,
                target: [1.0, 2.0, -1.0],
                distance: 30.0,
                ..Camera3::default()
            };
            camera.look(from);
            all.push(camera);
        }
    }
    all
}

/// How far the place lies beside the ray. Its direction has a length of its own.
fn beside(ray: Ray, place: [f32; 3]) -> f32 {
    let to = [0, 1, 2].map(|at| place[at] - ray.from[at]);
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let along = dot(to, ray.along) / dot(ray.along, ray.along);
    let off = [0, 1, 2].map(|at| to[at] - ray.along[at] * along);
    dot(off, off).sqrt()
}

/// `SCV-021`: the ray through the point where a place shows meets that place.
#[test]
fn scv021_a_ray_meets_the_place_that_shows() {
    for camera in cameras() {
        for size in [WIDE, NARROW] {
            for place in [
                [1.0, 2.0, -1.0],
                [4.0, 2.5, 0.0],
                [-2.0, 0.0, 3.0],
                [0.0, 5.0, -4.0],
            ] {
                let point = camera.to_view(place, size).expect("before the camera");
                let off = beside(camera.ray(point, size), place);
                assert!(off < 0.02, "{camera:?} {place:?}: {off}");
            }
        }
    }
}

/// `SCV-021`: the middle of the look shows in the middle of the view.
#[test]
fn scv021_the_target_shows_in_the_middle() {
    for camera in cameras() {
        let point = camera.to_view(camera.target, WIDE).unwrap();
        assert!(close(point, [400.0, 250.0], 0.1), "{camera:?}: {point:?}");
    }
}

/// `SCV-021`: a place behind the camera has no point.
#[test]
fn scv021_a_place_behind_the_camera_has_no_point() {
    for camera in cameras() {
        if camera.lens == Lens::Parallel {
            continue;
        }
        let place = camera.place();
        // As far behind the camera as the target lies before it.
        let behind = [0, 1, 2].map(|at| 2.0 * place[at] - camera.target[at]);
        assert_eq!(camera.to_view(behind, WIDE), None, "{camera:?}");
        assert!(camera.to_view(camera.target, WIDE).is_some());
    }
}

/// `SCV-021`, J1.1: after showing everything all eight corners of the box lie in the view, also in a
/// narrow window and for flat and long boxes.
#[test]
fn scv021_showing_everything_shows_the_whole_box() {
    let boxes = [
        [[-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]],
        [[0.0, 0.0, 0.0], [100.0, 0.5, 2.0]],
        [[-3.0, 0.0, -40.0], [5.0, 30.0, 40.0]],
    ];
    for camera in cameras() {
        for size in [WIDE, NARROW] {
            for [low, high] in boxes {
                let mut camera = camera;
                camera.fit([low, high], size, 10.0);
                for corner in 0..8_usize {
                    let place = [0, 1, 2].map(|at| {
                        if corner >> at & 1 == 0 {
                            low[at]
                        } else {
                            high[at]
                        }
                    });
                    let [x, y] = camera.to_view(place, size).expect("before the camera");
                    let seen =
                        (-0.5..=size[0] + 0.5).contains(&x) && (-0.5..=size[1] + 0.5).contains(&y);
                    assert!(seen, "{camera:?} {size:?} {place:?}: {x} {y}");
                }
            }
        }
    }
}

/// `SCV-021`: showing everything of a plan shows its whole box.
#[test]
fn scv021_showing_everything_shows_the_whole_plan() {
    let disc =
        |name: &str, at| Object2::new(Id::new(name), name, Figure::Circle { radius: 1.0 }).at(at);
    for size in [WIDE, NARROW] {
        for ends in [[[-1.0, -1.0], [1.0, 1.0]], [[0.0, 10.0], [200.0, 12.0]]] {
            let scene = Scene2::new(vec![disc("a", ends[0]), disc("b", ends[1])]).unwrap();
            let camera = Camera2::fit(scene.bounds().unwrap(), size, 10.0);
            for end in ends {
                for side in [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]] {
                    let [x, y] = camera.to_view([end[0] + side[0], end[1] + side[1]], size);
                    assert!((-0.5..=size[0] + 0.5).contains(&x), "{x}");
                    assert!((-0.5..=size[1] + 0.5).contains(&y), "{y}");
                }
            }
        }
    }
}
