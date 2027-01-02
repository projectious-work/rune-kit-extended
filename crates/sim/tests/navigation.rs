//! Ways over navigation meshes.

#![cfg(feature = "navigation-mesh")]
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]

use rune_kit_extended_sim::Random;
use rune_kit_extended_sim::navigation::{
    Ground, Link, NavMesh, NoPath, PathGrid, PlaneMesh, Query, Steps, Walker,
};

/// A rectangle at a height, counter-clockwise from above.
fn floor(ground: &mut Ground, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], y: [f32; 2], kind: u8) {
    let first = ground.corners.len() as u32;
    let [low, high] = y;
    ground
        .corners
        .extend([[x0, low, z0], [x0, low, z1], [x1, high, z1], [x1, high, z0]]);
    ground
        .triangles
        .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
    ground.kinds.extend([kind; 2]);
}

fn length(points: &[[f32; 2]]) -> f32 {
    points
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum()
}

fn square([x, y]: [f32; 2], half: f32) -> Vec<[f32; 2]> {
    vec![
        [x - half, y - half],
        [x + half, y - half],
        [x + half, y + half],
        [x - half, y + half],
    ]
}

/// How far a point is from a square, 0 within it.
fn apart([x, y]: [f32; 2], [sx, sy]: [f32; 2], half: f32) -> f32 {
    ((x - sx).abs() - half)
        .max(0.0)
        .hypot(((y - sy).abs() - half).max(0.0))
}

#[test]
fn way020_a_way_bends_around_an_obstacle_at_the_distance_of_the_walker() {
    let wall = vec![[9.0, 0.0], [11.0, 0.0], [11.0, 15.0], [9.0, 15.0]];
    let mesh = PlaneMesh::new([0.0, 0.0], [20.0, 20.0], &[wall], 0.6).unwrap();
    let way = mesh
        .find([2.0, 5.0], [18.0, 5.0], &Query::new(1.0))
        .unwrap();
    assert_eq!((way[0], *way.last().unwrap()), ([2.0, 5.0], [18.0, 5.0]));
    assert!((4..=6).contains(&way.len()), "{way:?}");
    for corner in &way[1..way.len() - 1] {
        assert!((15.3..16.3).contains(&corner[1]), "{way:?}");
    }
    // Around both corners at a distance of 0.6.
    let best = 2.0 * (6.4_f32.hypot(10.6)) + 3.2;
    assert!(length(&way) < best * 1.05, "{} {best}", length(&way));
    let straight = mesh
        .find([2.0, 5.0], [7.0, 12.0], &Query::new(1.0))
        .unwrap();
    assert_eq!(straight, [[2.0, 5.0], [7.0, 12.0]]);
}

#[test]
fn way020_the_distance_is_kept_with_coarse_and_with_fine_cells() {
    let radius = 10.0_f32;
    for cells in [3.0, 30.0, 60.0] {
        let cell = radius / cells;
        for turn in [0.0, 0.26, 0.52, 0.79] {
            let corner = |i: u8| {
                let (sin, cos) = (turn + f32::from(i) * std::f32::consts::FRAC_PI_2).sin_cos();
                [40.0 + 8.0 * cos, 40.0 + 8.0 * sin]
            };
            let wall = [0, 1, 2, 3].map(corner);
            let all = [wall.to_vec()];
            let mesh = PlaneMesh::with_cells([0.0; 2], [80.0; 2], &all, radius, cell).unwrap();
            let mut least = f32::INFINITY;
            for step in 0..24_u8 {
                let (sin, cos) = (f32::from(step) * 0.262).sin_cos();
                let (from, to) = ([40.0 + 28.0 * cos, 40.0 + 28.0 * sin], 28.0);
                let to = [40.0 - to * cos, 40.0 - to * sin];
                let way = mesh.find(from, to, &Query::new(5.0)).unwrap();
                for pair in way.windows(2) {
                    for part in 0..=40_u8 {
                        let part = f32::from(part) / 40.0;
                        let at = [0, 1].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * part);
                        least = least.min(from_outline(at, &wall));
                    }
                }
            }
            assert!(least > radius - cell * 1.5, "{cells} {turn}: {least}");
            assert!(least < radius + cell * 2.0, "{cells} {turn}: {least}");
        }
    }
}

/// How far a place is from the outline of something.
fn from_outline(at: [f32; 2], outline: &[[f32; 2]]) -> f32 {
    let edges = outline.iter().zip(outline.iter().cycle().skip(1));
    let far = edges.map(|(a, b)| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let to = [at[0] - a[0], at[1] - a[1]];
        let part = (way[0] * to[0] + way[1] * to[1]) / (way[0] * way[0] + way[1] * way[1]);
        let part = part.clamp(0.0, 1.0);
        (to[0] - way[0] * part).hypot(to[1] - way[1] * part)
    });
    far.fold(f32::INFINITY, f32::min)
}

#[test]
fn way021_ways_among_many_obstacles_are_short_and_keep_away() {
    let mut random = Random::new(3);
    for round in 0..5 {
        let mut place = || {
            [
                random.range(4.0, 46.0) as f32,
                random.range(4.0, 46.0) as f32,
            ]
        };
        let blocks: Vec<_> = (0..45).map(|_| place()).collect();
        let outlines: Vec<_> = blocks.iter().map(|at| square(*at, 1.5)).collect();
        let mesh = PlaneMesh::new([0.0; 2], [50.0; 2], &outlines, 0.5).unwrap();
        let way = mesh.find([1.0, 1.0], [49.0, 49.0], &Query::new(1.0));
        // A fine grid of the same place, with steps in eight directions.
        let mut grid = PathGrid::new(200, 200).unwrap();
        let mut blocked = vec![];
        for x in 0..200_u32 {
            for y in 0..200_u32 {
                let at = [x as f32 * 0.25 + 0.125, y as f32 * 0.25 + 0.125];
                if blocks.iter().any(|b| apart(at, *b, 1.5) < 0.5) {
                    grid.set([x, y], 0);
                    blocked.push([x, y]);
                }
            }
        }
        let steps = grid.find([4, 4], [195, 195], Steps::Diagonal);
        let Ok(way) = way else {
            assert!(steps.is_err(), "round {round}: the grid has a way");
            continue;
        };
        for pair in way.windows(2) {
            for part in 0..=20 {
                let part = part as f32 / 20.0;
                let at = [0, 1].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * part);
                let near = blocks
                    .iter()
                    .map(|b| apart(at, *b, 1.5))
                    .fold(f32::MAX, f32::min);
                assert!(near > 0.25, "round {round}: {near} at {at:?}");
            }
        }
        if let Ok(steps) = steps {
            let of_grid = steps.cost as f32 / 10.0 * 0.25;
            assert!(
                length(&way) < of_grid * 1.04,
                "round {round}: {} {of_grid}",
                length(&way)
            );
        }
    }
}

#[test]
fn way022_ramps_and_steps_lead_up_but_walls_do_not() {
    let mut ground = Ground::default();
    floor(&mut ground, [0.0, 0.0], [10.0, 10.0], [0.0; 2], 0);
    // A ramp from 0 to 2, a platform at 2 and another at 5 without a way.
    floor(&mut ground, [10.0, 0.0], [16.0, 3.0], [0.0, 2.0], 0);
    floor(&mut ground, [16.0, 0.0], [26.0, 10.0], [2.0; 2], 0);
    floor(&mut ground, [26.0, 0.0], [36.0, 10.0], [5.0; 2], 0);
    let mut mesh = NavMesh::new(&ground, &Walker::new(0.5, 1.8)).unwrap();
    let query = Query::new(1.0);
    let up = mesh
        .find([5.0, 0.0, 8.0], [20.0, 2.0, 8.0], &query)
        .unwrap();
    assert!(up.is_complete() && up.length() > 18.0, "{up:?}");
    let middle = up.along(up.length() / 2.0).at;
    let ground_there = mesh.on_ground(middle).unwrap();
    assert!((ground_there[1] - middle[1]).abs() < 1.0);
    let on_ramp = mesh.on_ground([13.0, 1.5, 1.5]).unwrap();
    assert!((on_ramp[1] - 1.0).abs() < 1.0e-4, "{on_ramp:?}");
    assert_eq!(mesh.on_ground([-5.0, 0.0, 0.0]), None);

    let high = [30.0, 5.0, 5.0];
    let none = mesh.find([5.0, 0.0, 8.0], high, &query);
    assert_eq!(none.unwrap_err(), NoPath::Unreachable);
    let close = mesh
        .find([5.0, 0.0, 8.0], high, &query.clone().partial())
        .unwrap();
    assert!(!close.is_complete());
    assert!(close.points().last().unwrap().at[0] > 24.0, "{close:?}");

    let ladder = Link {
        from: [25.0, 2.0, 5.0],
        to: [27.0, 5.0, 5.0],
        cost: 4.0,
        both_ways: false,
    };
    assert_eq!(mesh.link(ladder, 1.5).unwrap(), 0);
    let climbs = mesh.find([5.0, 0.0, 8.0], high, &query).unwrap();
    let used: Vec<_> = climbs.points().iter().filter_map(|p| p.link).collect();
    assert_eq!(used, [0]);
    assert_eq!(climbs.points().last().unwrap().at[0], 30.0);
    let back = mesh.find(high, [5.0, 0.0, 8.0], &query);
    assert_eq!(back.unwrap_err(), NoPath::Unreachable, "it leads up only");
    let lost = mesh.link(
        Link {
            from: [-90.0, 0.0, 0.0],
            ..ladder
        },
        1.0,
    );
    assert_eq!(lost.unwrap_err().code(), "unknown_id");
}

#[test]
fn way023_dear_ground_is_avoided_and_can_be_blocked() {
    let mut ground = Ground::default();
    floor(&mut ground, [0.0, 0.0], [10.0, 20.0], [0.0; 2], 0);
    floor(&mut ground, [10.0, 0.0], [14.0, 15.0], [0.0; 2], 1);
    floor(&mut ground, [10.0, 15.0], [14.0, 20.0], [0.0; 2], 0);
    floor(&mut ground, [14.0, 0.0], [24.0, 20.0], [0.0; 2], 0);
    let mesh = NavMesh::new(&ground, &Walker::new(0.5, 1.8)).unwrap();
    let highest = |query: &Query| {
        let way = mesh.find([2.0, 0.0, 5.0], [22.0, 0.0, 5.0], query).unwrap();
        way.points().iter().map(|p| p.at[2]).fold(0.0, f32::max)
    };
    assert!(highest(&Query::new(1.0)) < 7.0);
    assert!(highest(&Query::new(1.0).cost(1, 8.0).unwrap()) > 14.5);
    assert!(highest(&Query::new(1.0).cost(1, f32::INFINITY).unwrap()) > 14.5);
    assert!(Query::new(1.0).cost(1, 0.0).is_err());
    assert!(Query::new(1.0).cost(63, 1.0).is_err());
    assert!(Query::new(1.0).cost(1, f32::NAN).is_err());
}

#[test]
fn way024_low_ceilings_and_steep_slopes_are_left_out() {
    let mut ground = Ground::default();
    floor(&mut ground, [0.0, 0.0], [20.0, 6.0], [0.0; 2], 0);
    floor(&mut ground, [8.0, 0.0], [12.0, 6.0], [1.2; 2], 0);
    let find = |height| {
        let mesh = NavMesh::new(
            &ground,
            &Walker {
                step: 0.3,
                ..Walker::new(0.4, height)
            },
        )
        .unwrap();
        mesh.find([2.0, 0.0, 3.0], [18.0, 0.0, 3.0], &Query::new(1.0))
            .is_ok()
    };
    assert!(find(1.0));
    assert!(!find(1.8));
    let mut steep = Ground::default();
    floor(&mut steep, [0.0, 0.0], [5.0, 5.0], [0.0, 9.0], 0);
    assert!(
        NavMesh::new(&steep, &Walker::new(0.4, 1.8))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn way025_what_cannot_be_used_is_refused() {
    let walker = Walker::new(0.5, 1.8);
    let empty = NavMesh::new(&Ground::default(), &walker).unwrap();
    assert!(empty.is_empty());
    let none = empty.find([0.0; 3], [1.0; 3], &Query::new(9.0));
    assert_eq!(none.unwrap_err(), NoPath::Outside);
    let code = |ground: &Ground, walker: &Walker| NavMesh::new(ground, walker).unwrap_err().code();
    let mut ground = Ground::default();
    floor(&mut ground, [0.0, 0.0], [5.0, 5.0], [0.0; 2], 0);
    for bad in [
        Walker {
            cell: 0.0,
            ..walker
        },
        Walker {
            radius: f32::NAN,
            ..walker
        },
        Walker {
            slope: 2.0,
            ..walker
        },
        Walker {
            height: f32::INFINITY,
            ..walker
        },
    ] {
        assert_eq!(code(&ground, &bad), "invalid_number");
    }
    let mut wide = ground.clone();
    wide.corners[0] = [-9.0e5, 0.0, -9.0e5];
    assert_eq!(code(&wide, &walker), "limit_exceeded");
    let mut odd = ground.clone();
    odd.triangles[0][0] = 99;
    assert_eq!(code(&odd, &walker), "invalid_number");
    let mut odd = ground.clone();
    odd.corners[0][1] = f32::NAN;
    assert_eq!(code(&odd, &walker), "invalid_number");
    let mut odd = ground;
    odd.kinds = vec![63, 63];
    assert_eq!(code(&odd, &walker), "invalid_number");
    let wall = vec![[1.0, 1.0], [2.0, 1.0], [2.0, 2.0]];
    for radius in [0.0, -1.0, f32::NAN] {
        let plane = PlaneMesh::new([0.0; 2], [9.0; 2], std::slice::from_ref(&wall), radius);
        assert_eq!(plane.unwrap_err().code(), "invalid_number");
    }
}

#[test]
fn way026_any_heap_of_triangles_gives_a_mesh_without_panic() {
    let mut random = Random::new(11);
    for _ in 0..100 {
        let count = 1 + random.below(40) as u32;
        let scale = [0.01, 1.0, 20.0][random.below(3) as usize];
        // Half of the worlds lie far from zero.
        let off = [0.0, random.range(-9.0e5, 9.0e5)][random.below(2) as usize];
        let mut number = |part: f64| (off + random.range(-1.0, 1.0) * scale * part) as f32;
        let corners = (0..count * 3)
            .map(|_| [number(1.0), number(0.3), number(1.0)])
            .collect();
        let triangles = (0..count).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]).collect();
        let ground = Ground {
            corners,
            triangles,
            kinds: Vec::new(),
        };
        let Ok(mesh) = NavMesh::new(&ground, &Walker::new(0.3, 0.5)) else {
            continue;
        };
        for _ in 0..5 {
            let mut place = || [0; 3].map(|_| (off + random.range(-1.0, 1.0) * scale) as f32);
            let (from, to) = (place(), place());
            if let Ok(way) = mesh.find(from, to, &Query::new(50.0).partial()) {
                assert!(way.points().iter().flat_map(|p| p.at).all(f32::is_finite));
            }
        }
    }
}

#[test]
fn way026_any_outline_is_a_possible_obstacle() {
    let mut random = Random::new(12);
    for _ in 0..100 {
        let count = random.below(9);
        let outline = (0..count).map(|_| [0; 2].map(|_| random.range(-20.0, 30.0) as f32));
        let outline = vec![
            outline.collect::<Vec<_>>(),
            vec![[1.0e6, 5.0], [5.0, -1.0e6], [5.0, 5.0]],
        ];
        let mesh = PlaneMesh::new([0.0; 2], [10.0; 2], &outline, 0.4).unwrap();
        let _ = mesh.find([1.0; 2], [9.0; 2], &Query::new(20.0));
    }
    // Beside the plane it takes nothing away.
    let beside = vec![[-5.0, -1.0e6], [-5.0, 1.0e6], [-6.0, 0.0]];
    let mesh = PlaneMesh::new([0.0; 2], [20.0; 2], &[beside], 0.5).unwrap();
    assert!(mesh.parts().count() > 0);
    let bad = PlaneMesh::new([0.0; 2], [20.0; 2], &[vec![[3.0e38, 0.0]; 3]], 0.5);
    assert_eq!(bad.unwrap_err().code(), "invalid_number");
    let bad = PlaneMesh::new([0.0; 2], [0.0; 2], &[], 1.0);
    assert_eq!(bad.unwrap_err().code(), "invalid_number");
}
