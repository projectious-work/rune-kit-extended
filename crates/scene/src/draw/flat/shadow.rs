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
    use super::*;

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
}
