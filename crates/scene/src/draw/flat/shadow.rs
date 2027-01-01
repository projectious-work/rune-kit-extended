//! Which places a light reaches.

use std::f32::consts::{PI, TAU};

/// An edge that stops light, from the place of the light.
pub(crate) type Edge = [[f32; 2]; 2];

fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// The part of an edge within the square of this half side (*Liang and Barsky*).
fn clipped([[ax, ay], [bx, by]]: Edge, half: f32) -> Option<Edge> {
    let (dx, dy) = (bx - ax, by - ay);
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for (way, room) in [
        (-dx, ax + half),
        (dx, half - ax),
        (-dy, ay + half),
        (dy, half - ay),
    ] {
        if way == 0.0 {
            if room < 0.0 {
                return None;
            }
        } else if way < 0.0 {
            from = from.max(room / way);
        } else {
            to = to.min(room / way);
        }
    }
    let at = |part: f32| [ax + dx * part, ay + dy * part];
    (from < to).then(|| [at(from), at(to)])
}

/// An edge with the angles between which it is seen, the smaller first.
#[derive(Clone, Copy)]
struct Seen {
    from: f32,
    to: f32,
    edge: Edge,
}

/// How far the edge is in a direction.
fn far(edge: Edge, way: [f32; 2]) -> f32 {
    let [a, b] = edge;
    let along = [b[0] - a[0], b[1] - a[1]];
    let across = cross(way, along);
    let far = cross(a, along) / across;
    if far.is_finite() {
        far.max(0.0)
    } else {
        f32::INFINITY
    }
}

fn way(angle: f32) -> [f32; 2] {
    // Both ends of the circle are the same place.
    if angle.abs() >= PI {
        return [-1.0, 0.0];
    }
    let (sin, cos) = angle.sin_cos();
    [cos, sin]
}

/// The angles at which edges are seen, with those that lie across the angle of half a turn in two parts.
fn seen(edges: impl Iterator<Item = Edge>, half: f32) -> Vec<Seen> {
    let mut all = Vec::new();
    for edge in edges.filter_map(|edge| clipped(edge, half)) {
        let [a, b] = edge;
        let turn = cross(a, b);
        // Seen from its end it stops nothing.
        if turn.abs() <= half * half * 1.0e-9 {
            continue;
        }
        let (a, b) = if turn > 0.0 { (a, b) } else { (b, a) };
        let (from, to) = (a[1].atan2(a[0]), b[1].atan2(b[0]));
        if from <= to {
            all.push(Seen { from, to, edge });
        } else {
            all.push(Seen { from, to: PI, edge });
            all.push(Seen {
                from: -PI,
                to,
                edge,
            });
        }
    }
    all
}

/// A part of an edge that a light sees.
struct Span {
    edge: Edge,
    from: f32,
    to: f32,
    ends: Edge,
}

/// Angles closer than this are the same.
const SAME: f32 = 1.0e-5;

/// What a light at the origin reaches within the square of this half side, as triangles without
/// gaps between them. `cone` is a direction and the angle to its edge.
pub(super) fn reach(
    edges: impl Iterator<Item = Edge>,
    half: f32,
    cone: Option<[f32; 2]>,
) -> Vec<[[f32; 2]; 3]> {
    triangles(&spans(edges, half, cone))
}

/// Two triangles that share a side need the same corners there. So where the end of one lies within
/// the side of the other, the other is cut at it.
fn triangles(spans: &[Span]) -> Vec<[[f32; 2]; 3]> {
    let count = spans.len();
    let mut all = Vec::with_capacity(count * 2);
    let far = |[x, y]: [f32; 2]| x.hypot(y);
    let meets = |before: &Span, after: &Span| {
        let gap = after.from - before.to;
        gap.abs() <= SAME || (gap + TAU).abs() <= SAME
    };
    for (at, span) in spans.iter().enumerate() {
        let [a, b] = span.ends;
        let before = spans.get((at + count - 1) % count);
        let before = before.filter(|own| meets(own, span)).map(|own| own.ends[1]);
        let before = before.filter(|own| far(*own) < far(a));
        let after = spans.get((at + 1) % count);
        let after = after.filter(|own| meets(span, own)).map(|own| own.ends[0]);
        let after = after.filter(|own| far(*own) < far(b));
        let start = before.unwrap_or(a);
        all.push([[0.0; 2], start, after.unwrap_or(b)]);
        if before.is_some() {
            all.push([start, a, b]);
        }
        if let Some(after) = after {
            all.push([start, b, after]);
        }
    }
    all
}

/// What the light sees from one angle to the next.
fn spans(edges: impl Iterator<Item = Edge>, half: f32, cone: Option<[f32; 2]>) -> Vec<Span> {
    let corners = [[-half, -half], [half, -half], [half, half], [-half, half]];
    let border = (0..4).map(|i| [corners[i], corners[(i + 1) % 4]]);
    let mut all = seen(border.chain(edges), half);
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut angles: Vec<f32> = all.iter().flat_map(|own| [own.from, own.to]).collect();
    let within = |angle: f32| {
        cone.is_none_or(|[direction, wide]| {
            let off = (angle - direction + PI).rem_euclid(TAU) - PI;
            off.abs() <= wide.max(0.0)
        })
    };
    if let Some([direction, wide]) = cone.filter(|[_, wide]| *wide < PI) {
        let turned = |angle: f32| (angle + PI).rem_euclid(TAU) - PI;
        angles.extend([turned(direction - wide), turned(direction + wide)]);
    }
    angles.sort_by(f32::total_cmp);
    angles.dedup();
    let mut next = all.iter().peekable();
    let mut active: Vec<Seen> = Vec::new();
    let mut found: Vec<Span> = Vec::new();
    for pair in angles.windows(2) {
        let &[from, to] = pair else { continue };
        while let Some(own) = next.next_if(|own| own.from <= from) {
            active.push(*own);
        }
        active.retain(|own| own.to > from);
        if to - from < 1.0e-6 || !within((from + to) / 2.0) {
            continue;
        }
        let nearest = |angle: f32| {
            let way = way(angle);
            let edges = active.iter().map(|own| own.edge);
            edges.min_by(|a, b| far(*a, way).total_cmp(&far(*b, way)))
        };
        let inwards = (to - from) * 0.01;
        let (Some(first), Some(second)) = (nearest(from + inwards), nearest(to - inwards)) else {
            continue;
        };
        let parts = match crossing(first, second) {
            Some(middle) if first != second && middle > from && middle < to => {
                vec![(first, from, middle), (second, middle, to)]
            }
            _ => vec![(first, from, to)],
        };
        for (edge, from, to) in parts {
            let place = |angle: f32| {
                let way = way(angle);
                let far = far(edge, way).min(half * 1.5);
                [way[0] * far, way[1] * far]
            };
            match found.last_mut() {
                // The same edge goes on.
                Some(own) if own.edge == edge && from - own.to <= SAME => {
                    (own.to, own.ends[1]) = (to, place(to));
                }
                _ => found.push(Span {
                    edge,
                    from,
                    to,
                    ends: [place(from), place(to)],
                }),
            }
        }
    }
    found
}

/// The angle at which two edges cross.
fn crossing(a: Edge, b: Edge) -> Option<f32> {
    let way = |[from, to]: Edge| [to[0] - from[0], to[1] - from[1]];
    let (along, other) = (way(a), way(b));
    let apart = [b[0][0] - a[0][0], b[0][1] - a[0][1]];
    let part = cross(apart, other) / cross(along, other);
    let [x, y] = [a[0][0] + along[0] * part, a[0][1] + along[1] * part];
    part.is_finite().then(|| y.atan2(x))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::flat::{Picture, Tiles};

    fn square([x, y]: [f32; 2], half: f32) -> [Edge; 4] {
        let c = [
            [x - half, y - half],
            [x + half, y - half],
            [x + half, y + half],
            [x - half, y + half],
        ];
        [0, 1, 2, 3].map(|i| [c[i], c[(i + 1) % 4]])
    }

    fn lit(found: &[[[f32; 2]; 3]], at: [f32; 2]) -> bool {
        found.iter().any(|[a, b, c]| {
            let side = |p: [f32; 2], q: [f32; 2]| {
                cross([q[0] - p[0], q[1] - p[1]], [at[0] - p[0], at[1] - p[1]])
            };
            let sides = [side(*a, *b), side(*b, *c), side(*c, *a)];
            sides.iter().all(|s| *s >= 0.0)
        })
    }

    /// Whether an edge lies between the light and the place.
    fn hidden(edges: &[Edge], at: [f32; 2]) -> bool {
        edges.iter().any(|[a, b]| {
            let (long, along) = (at, [b[0] - a[0], b[1] - a[1]]);
            let all = cross(long, along);
            let (t, u) = (cross(*a, along) / all, cross(*a, long) / all);
            (0.0..1.0).contains(&t) && (0.0..=1.0).contains(&u)
        })
    }

    #[test]
    fn slt001_without_obstacles_the_whole_square_is_lit() {
        let found = reach(std::iter::empty(), 10.0, None);
        let area: f32 = found.iter().map(|[_, a, b]| cross(*a, *b) / 2.0).sum();
        assert!((area - 400.0).abs() < 0.01, "{area}");
        assert!(found.len() <= 5);
    }

    #[test]
    fn slt002_light_and_shadow_agree_with_the_line_of_sight() {
        // A simple row of numbers that looks like chance.
        let mut seed = 7_u32;
        let mut chance = move |range: f32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            ((seed >> 16) & 0x7fff) as f32 / 32_767.0 * 2.0 * range - range
        };
        let mut wrong = 0;
        for _ in 0..40 {
            let edges: Vec<Edge> = (0..25)
                .flat_map(|_| square([chance(9.0), chance(9.0)], 0.7))
                .collect();
            let found = reach(edges.iter().copied(), 10.0, None);
            for _ in 0..200 {
                let at = [chance(9.9), chance(9.9)];
                wrong += usize::from(lit(&found, at) == hidden(&edges, at));
            }
        }
        // Where three edges cross within one part the nearest one is a guess.
        assert!(wrong < 40, "{wrong} of 8000");
    }

    #[test]
    fn slt003_a_cone_lights_only_its_direction() {
        for direction in [0.0, 1.0, PI, -3.0, 12.0] {
            let found = reach(std::iter::empty(), 10.0, Some([direction, 0.5]));
            let at = |angle: f32| {
                let (sin, cos) = (direction + angle).sin_cos();
                [cos * 5.0, sin * 5.0]
            };
            assert!(lit(&found, at(0.0)) && lit(&found, at(0.45)) && lit(&found, at(-0.45)));
            assert!(!lit(&found, at(0.55)) && !lit(&found, at(-0.55)) && !lit(&found, at(PI)));
        }
        assert!(reach(std::iter::empty(), 10.0, Some([0.0, 0.0])).is_empty());
        let all = reach(std::iter::empty(), 10.0, Some([0.0, 9.0]));
        assert!(lit(&all, [-5.0, 0.1]));
    }

    /// Compares the lit places of a map with lines of sight, which end where they leave the cells
    /// that they met first. Gives how many are lit and dark.
    fn compare(rows: &[&str], lamp: [f32; 2]) -> [u32; 2] {
        let size = [rows[0].len() as u32, rows.len() as u32];
        let marks: Vec<_> = rows.iter().flat_map(|row| row.chars()).collect();
        let cells = marks.iter().map(|mark| u32::from(*mark == '#') + 1);
        let picture = Arc::new(Picture::new(2, 1, vec![255; 8]).unwrap());
        let tiles = Tiles::new(picture, [1, 1], size, cells.collect(), [1.0, 1.0]);
        let tiles = tiles.unwrap().opaque(|picture| picture == 2);
        let edges = tiles.blocks(lamp, 30.0);
        let edges = edges.map(|edge| edge.map(|p| [p[0] - lamp[0], p[1] - lamp[1]]));
        let found = reach(edges, 20.0, None);
        let solid = |at: [f32; 2]| {
            let [x, y] = at.map(|n| n.floor() as i64);
            let inside =
                (0..i64::from(size[0])).contains(&x) && (0..i64::from(size[1])).contains(&y);
            inside && marks[(y * i64::from(size[0]) + x) as usize] == '#'
        };
        let mut count = [0; 2];
        for at in 0..size[0] * size[1] * 16 {
            let (x, y) = (at % (size[0] * 4), at / (size[0] * 4));
            let to = [x as f32 * 0.25 + 0.126, y as f32 * 0.25 + 0.127];
            let way = (1..1_000_u16).map(|k| f32::from(k) * 0.001);
            let way = way.map(|k| [0, 1].map(|i| lamp[i] + (to[i] - lamp[i]) * k));
            let inside = [-0.01, 0.01].map(|x| [-0.01, 0.01].map(|y| [lamp[0] + x, lamp[1] + y]));
            let inside = inside.as_flattened().iter().all(|at| solid(*at));
            // Free places only: how deep light goes into the cells is for the eye.
            let met = way.skip_while(|at| inside && solid(*at)).any(solid);
            if solid(to) {
                continue;
            }
            let own = lit(&found, [to[0] - lamp[0], to[1] - lamp[1]]);
            assert_eq!(own, !met, "{to:?} from {lamp:?} in {rows:#?}");
            count[usize::from(met)] += 1;
        }
        count
    }

    #[test]
    fn slt002_cells_throw_whole_shadows() {
        let pillar = ["......", "......", "..#...", "......", "......"];
        let wall = [".......", ".......", ".#####.", ".......", "......."];
        let steps = ["......", "...#..", "..#...", ".#....", "......"];
        for (rows, lamp) in [
            (pillar, [5.31, 2.43]),
            (pillar, [0.6, 0.4]),
            (wall, [3.55, 0.4]),
            (wall, [0.3, 2.6]),
            (steps, [1.3, 1.4]),
            (steps, [5.2, 4.3]),
        ] {
            let [open, dark] = compare(&rows, lamp);
            assert!(open > 100 && dark > 10, "{open} {dark}");
        }
    }

    #[test]
    fn slt002_a_lamp_on_a_surface_stands_before_it() {
        let floor = [".......", ".......", ".......", "#######", "......."];
        let block = [".......", ".......", "..##...", "..##...", "......."];
        for (rows, lamp) in [
            (floor, [3.3, 3.0]),
            (floor, [3.0, 3.0]),
            (floor, [3.3, 4.0]),
            (block, [2.0, 2.6]),
            (block, [2.7, 2.0]),
            (block, [4.0, 3.3]),
            (block, [2.7, 4.0]),
            (block, [2.0, 2.0]),
            (block, [4.0, 4.0]),
        ] {
            let [open, dark] = compare(&rows, lamp);
            assert!(open > 100 && dark > 60, "{open} {dark} {lamp:?}");
        }
        // Within the block, where four of its cells meet.
        let [open, dark] = compare(&block, [3.0, 3.0]);
        assert!(open > 300 && dark == 0, "{open} {dark}");
    }

    #[test]
    fn slt010_a_lamp_within_cells_shines_out_of_them() {
        let rows = [".......", ".##....", ".##..#.", ".......", "......."];
        let [open, dark] = compare(&rows, [1.7, 1.6]);
        assert!(open > 300 && dark > 10, "{open} {dark}");
    }
}
