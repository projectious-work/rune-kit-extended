//! A navigation mesh and the ways over it.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::NoPath;
use super::ground::{self, Ground, KINDS, MAX_NUMBER, Walker};
use super::route::{Route, RoutePoint, between, length, minus};
use crate::SimError;

/// The most links of a [`NavMesh`].
pub const MAX_LINKS: usize = 10_000;

/// A part of the ground that is flat enough and has no corner inwards.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Polygon {
    pub(super) corners: Vec<u32>,
    /// The polygon behind the edge that starts at the same corner.
    pub(super) next: Vec<Option<u32>>,
    pub(super) kind: u8,
}

/// A way that the ground does not show, such as a ladder, a jump or a teleporter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// Where it starts, near the ground.
    pub from: [f32; 3],
    /// Where it ends, near the ground.
    pub to: [f32; 3],
    /// What it costs, compared with the length of a way over ground of kind 0.
    pub cost: f32,
    /// Whether it leads back too.
    pub both_ways: bool,
}

/// What a walker looks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    /// How far the start and the target may be from the mesh.
    pub reach: f32,
    /// Whether a way as close to the target as possible will do if none leads to it.
    pub partial: bool,
    costs: Vec<f32>,
}

impl Query {
    /// All kinds of ground cost the same, and the way must lead to the target.
    pub fn new(reach: f32) -> Query {
        Query {
            reach,
            partial: false,
            costs: vec![1.0; usize::from(KINDS)],
        }
    }

    /// Takes a way as close to the target as possible if none leads to it.
    pub fn partial(mut self) -> Query {
        self.partial = true;
        self
    }

    /// What a kind of ground costs for each unit of length, at least 0.01. Infinity blocks it.
    pub fn cost(mut self, kind: u8, cost: f32) -> Result<Query, SimError> {
        match self.costs.get_mut(usize::from(kind)) {
            Some(own) if cost >= 0.01 => *own = cost,
            _ => {
                let what = "cost of a kind of ground";
                return Err(SimError::InvalidNumber { what });
            }
        }
        Ok(self)
    }

    fn of(&self, kind: u8) -> f32 {
        let own = self.costs.get(usize::from(kind));
        own.copied().unwrap_or(f32::INFINITY)
    }
}

/// Cells over the plane that hold what reaches into them.
#[derive(Clone, Debug, Default, PartialEq)]
struct Index {
    low: [f32; 2],
    side: f32,
    size: [usize; 2],
    cells: Vec<Vec<u32>>,
}

impl Index {
    /// An index over boxes of left, near, right and far.
    fn new(boxes: &[[f32; 4]]) -> Index {
        let first = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        let all = boxes.iter().fold(first, |a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        });
        if boxes.is_empty() {
            return Index::default();
        }
        let (wide, deep) = (all[2] - all[0], all[3] - all[1]);
        let mut index = Index {
            low: [all[0], all[1]],
            side: (wide * deep / boxes.len() as f32)
                .sqrt()
                .max(wide.max(deep) / 1_000.0)
                .max(1.0e-3),
            ..Index::default()
        };
        // Large boxes above each other would fill every cell, so the cells get larger.
        loop {
            index.size = [wide, deep].map(|n| (n / index.side) as usize + 1);
            let entries = boxes.iter().map(|own| {
                let [across, along] = index.range(*own);
                across.len() * along.len()
            });
            if index.size == [1; 2] || entries.sum::<usize>() <= boxes.len() * 16 + 4_096 {
                break;
            }
            index.side *= 2.0;
        }
        index.cells = vec![Vec::new(); index.size[0] * index.size[1]];
        for (number, own) in (0_u32..).zip(boxes) {
            index.each(*own, |cell| cell.push(number));
        }
        index
    }

    fn range(&self, [left, near, right, far]: [f32; 4]) -> [std::ops::Range<usize>; 2] {
        let range = |low: f32, high: f32, start: f32, size: usize| {
            if high < start || size == 0 {
                return 0..0;
            }
            // A negative number becomes 0.
            let at = |n: f32| ((n - start) / self.side) as usize;
            at(low).min(size)..at(high).saturating_add(1).min(size)
        };
        [
            range(left, right, self.low[0], self.size[0]),
            range(near, far, self.low[1], self.size[1]),
        ]
    }

    fn each(&mut self, own: [f32; 4], mut with: impl FnMut(&mut Vec<u32>)) {
        let [across, along] = self.range(own);
        for y in along {
            for x in across.clone() {
                if let Some(cell) = self.cells.get_mut(y * self.size[0] + x) {
                    with(cell);
                }
            }
        }
    }

    /// What may reach into the box, each once and in order.
    fn near(&self, own: [f32; 4]) -> Vec<u32> {
        let [across, along] = self.range(own);
        let cells = along.flat_map(|y| across.clone().map(move |x| y * self.size[0] + x));
        let mut found: Vec<u32> = cells
            .filter_map(|at| self.cells.get(at))
            .flatten()
            .copied()
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

fn plane(points: &[[f32; 3]]) -> [f32; 4] {
    let first = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    points.iter().fold(first, |b, [x, _, z]| {
        [b[0].min(*x), b[1].min(*z), b[2].max(*x), b[3].max(*z)]
    })
}

/// On which side of the way from `a` to `b` the point `c` lies, seen from above, as twice the area
/// of their triangle.
fn side(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])
}

/// The height of a triangle at a place inside it, seen from above.
fn height([a, b, c]: [[f32; 3]; 3], at: [f32; 3]) -> Option<f32> {
    let all = side(a, b, c);
    if all == 0.0 {
        return None;
    }
    let [wa, wb, wc] = [side(b, c, at), side(c, a, at), side(a, b, at)].map(|n| n / all);
    let inside = wa >= -1.0e-5 && wb >= -1.0e-5 && wc >= -1.0e-5;
    inside.then_some(a[1] * wa + b[1] * wb + c[1] * wc)
}

/// The place on the line from `a` to `b` that is closest to `at`.
fn closest(a: [f32; 3], b: [f32; 3], at: [f32; 3]) -> [f32; 3] {
    let (way, to) = (minus(b, a), minus(at, a));
    let dot = |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let long = dot(way, way);
    let part = if long > 0.0 { dot(way, to) / long } else { 0.0 };
    between(a, b, part.clamp(0.0, 1.0))
}

/// Ground on which a walker can go, as polygons, with the ways between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavMesh {
    corners: Vec<[f32; 3]>,
    polygons: Vec<Polygon>,
    index: Index,
    links: Vec<Link>,
    /// The ends of links by polygon: the polygon, the link, whether it is used backwards, and the
    /// polygon to which it leads.
    doors: Vec<(u32, usize, bool, u32)>,
    /// Triangles that can be walked on, for the exact height.
    surface: Vec<[[f32; 3]; 3]>,
    surface_index: Index,
}

/// Where a search came to a polygon.
#[derive(Clone, Copy, Debug)]
struct Seen {
    cost: f32,
    at: [f32; 3],
    from: Option<Came>,
    done: bool,
}

#[derive(Clone, Copy, Debug)]
struct Came {
    polygon: u32,
    way: Way,
}

/// How one gets from one polygon to the next.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Over the edge between two corners.
    Edge([f32; 3], [f32; 3]),
    Link(usize, bool),
}

/// Something to look at next: the least estimate first, then the lowest number.
#[derive(Clone, Copy, PartialEq)]
struct Next {
    all: f32,
    cost: f32,
    polygon: u32,
}

impl Eq for Next {}

impl Ord for Next {
    fn cmp(&self, other: &Next) -> Ordering {
        let least = other.all.total_cmp(&self.all);
        least.then_with(|| other.polygon.cmp(&self.polygon))
    }
}

impl PartialOrd for Next {
    fn partial_cmp(&self, other: &Next) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl NavMesh {
    /// The mesh of everything that the walker can reach by foot on this ground. It takes from
    /// milliseconds to seconds, depending on the number of cells. Ground without a place for the
    /// walker gives an empty mesh.
    pub fn new(ground: &Ground, walker: &Walker) -> Result<NavMesh, SimError> {
        ground::build(ground, walker, None::<fn(&mut _)>)
    }

    pub(super) fn assemble(
        corners: Vec<[f32; 3]>,
        polygons: Vec<Polygon>,
        ground: &Ground,
        walker: &Walker,
    ) -> NavMesh {
        let corner = |i: &u32| ground.corners.get(*i as usize).copied().unwrap_or_default();
        let (_, steep) = walker.slope.sin_cos();
        let surface: Vec<[[f32; 3]; 3]> = ground
            .triangles
            .iter()
            .map(|t| [corner(&t[0]), corner(&t[1]), corner(&t[2])])
            .filter(|[a, b, c]| {
                let (u, v) = (minus(*b, *a), minus(*c, *a));
                let normal = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                normal[1] > steep * length(normal)
            })
            .collect();
        let boxes: Vec<_> = surface.iter().map(|t| plane(t)).collect();
        let mut mesh = NavMesh {
            corners,
            polygons,
            surface,
            surface_index: Index::new(&boxes),
            ..NavMesh::default()
        };
        let boxes: Vec<_> = mesh
            .polygons
            .iter()
            .map(|p| plane(&mesh.outline(p)))
            .collect();
        mesh.index = Index::new(&boxes);
        mesh
    }

    fn outline(&self, polygon: &Polygon) -> Vec<[f32; 3]> {
        let corner = |i: &u32| self.corners.get(*i as usize).copied().unwrap_or_default();
        polygon.corners.iter().map(corner).collect()
    }

    /// Whether there is nowhere to go.
    pub fn is_empty(&self) -> bool {
        self.polygons.is_empty()
    }

    /// The outlines of its parts and their kinds of ground, such as for drawing them.
    pub fn parts(&self) -> impl Iterator<Item = (Vec<[f32; 3]>, u8)> + '_ {
        self.polygons.iter().map(|p| (self.outline(p), p.kind))
    }

    /// The links in the order of their numbers.
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Adds a link and returns its number. Its ends move to the nearest places of the mesh within
    /// `reach`; an end without one is refused as `unknown_id`.
    pub fn link(&mut self, link: Link, reach: f32) -> Result<usize, SimError> {
        let ends = [link.from, link.to];
        let fits = |n: &f32| n.is_finite() && n.abs() <= MAX_NUMBER;
        if !ends.as_flattened().iter().all(fits) || !(link.cost >= 0.0 && link.cost.is_finite()) {
            let what = "end or cost of a link";
            return Err(SimError::InvalidNumber { what });
        }
        if self.links.len() >= MAX_LINKS {
            let (what, limit) = ("links", MAX_LINKS as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        let (from, start) = self.place(link.from, reach).ok_or(SimError::UnknownId)?;
        let (to, end) = self.place(link.to, reach).ok_or(SimError::UnknownId)?;
        let number = self.links.len();
        self.links.push(Link {
            from: start,
            to: end,
            ..link
        });
        self.doors.push((from, number, false, to));
        if link.both_ways {
            self.doors.push((to, number, true, from));
        }
        self.doors.sort_unstable();
        Ok(number)
    }

    /// The place of the mesh that is nearest to `at`, within `reach`.
    pub fn nearest(&self, at: [f32; 3], reach: f32) -> Option<[f32; 3]> {
        self.place(at, reach).map(|(_, place)| place)
    }

    fn place(&self, at: [f32; 3], reach: f32) -> Option<(u32, [f32; 3])> {
        if !at.iter().all(|n| n.is_finite()) || reach.is_nan() {
            return None;
        }
        let [x, _, z] = at;
        let near = self
            .index
            .near([x - reach, z - reach, x + reach, z + reach]);
        let mut best: Option<(f32, u32, [f32; 3])> = None;
        for number in near {
            let Some(polygon) = self.polygons.get(number as usize) else {
                continue;
            };
            let place = on(&self.outline(polygon), at);
            let far = length(minus(place, at));
            if far <= reach && best.is_none_or(|(least, ..)| far < least) {
                best = Some((far, number, place));
            }
        }
        best.map(|(_, number, place)| (number, place))
    }

    /// The same place at the exact height of the ground, for a walker who follows a [`Route`] over
    /// hills and steps. `None` if no ground is near.
    pub fn on_ground(&self, at: [f32; 3]) -> Option<[f32; 3]> {
        if !at.iter().all(|n| n.is_finite()) {
            return None;
        }
        let [x, y, z] = at;
        let near = self.surface_index.near([x, z, x, z]);
        let heights = near.into_iter().filter_map(|number| {
            let triangle = self.surface.get(number as usize)?;
            height(*triangle, at)
        });
        let nearest = heights.min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))?;
        // The place may lie on the line between the foot and the top of a slope.
        Some([x, nearest, z])
    }

    /// A short way from `from` to `to`. It is the shortest within the polygons that it crosses, and
    /// they are found by an estimate, so that now and then another way is a little shorter.
    pub fn find(&self, from: [f32; 3], to: [f32; 3], query: &Query) -> Result<Route, NoPath> {
        let place = |at| self.place(at, query.reach).ok_or(NoPath::Outside);
        let ((start, from), (end, to)) = (place(from)?, place(to)?);
        let costs = |number: u32| {
            let polygon = self.polygons.get(number as usize);
            polygon.map_or(f32::INFINITY, |polygon| query.of(polygon.kind))
        };
        if !costs(start).is_finite() || !(costs(end).is_finite() || query.partial) {
            return Err(NoPath::Outside);
        }
        let least = query.costs.iter().copied().fold(f32::INFINITY, f32::min);
        // A link may be shorter than the way that it replaces.
        let least = self.links.iter().fold(least, |least, link| {
            let long = length(minus(link.from, link.to));
            if long > 0.0 {
                least.min(link.cost / long)
            } else {
                least
            }
        });
        let ahead = |at: [f32; 3]| length(minus(to, at)) * least;
        let mut seen: Vec<Option<Seen>> = vec![None; self.polygons.len()];
        if let Some(first) = seen.get_mut(start as usize) {
            *first = Some(Seen {
                cost: 0.0,
                at: from,
                from: None,
                done: false,
            });
        }
        let mut open = BinaryHeap::new();
        open.push(Next {
            all: ahead(from),
            cost: 0.0,
            polygon: start,
        });
        let mut nearest = (f32::INFINITY, start);
        while let Some(Next { cost, polygon, .. }) = open.pop() {
            let Some(Some(own)) = seen.get_mut(polygon as usize) else {
                continue;
            };
            if own.done || own.cost < cost {
                continue;
            }
            own.done = true;
            let own = *own;
            if polygon == end {
                return Ok(self.route(&seen, start, end, from, to, true));
            }
            let far = self.far(polygon, to);
            if far < nearest.0 {
                nearest = (far, polygon);
            }
            self.each_way(polygon, |next, way| {
                let over = costs(next);
                if !over.is_finite() {
                    return;
                }
                let (at, more) = match way {
                    Way::Edge(a, b) => {
                        let at = crossing(own.at, to, a, b);
                        (at, length(minus(at, own.at)) * costs(polygon))
                    }
                    Way::Link(number, back) => {
                        let Some(link) = self.links.get(number) else {
                            return;
                        };
                        let (enter, leave) = ends(link, back);
                        let walk = length(minus(enter, own.at)) * costs(polygon);
                        (leave, walk + link.cost)
                    }
                };
                let cost = own.cost + more;
                let Some(other) = seen.get_mut(next as usize) else {
                    return;
                };
                if other.is_some_and(|other| other.done || other.cost <= cost) {
                    return;
                }
                *other = Some(Seen {
                    cost,
                    at,
                    from: Some(Came { polygon, way }),
                    done: false,
                });
                open.push(Next {
                    all: cost + ahead(at),
                    cost,
                    polygon: next,
                });
            });
        }
        if !query.partial {
            return Err(NoPath::Unreachable);
        }
        let close = nearest.1;
        let target = self.polygons.get(close as usize);
        let to = target.map_or(from, |polygon| on(&self.outline(polygon), to));
        Ok(self.route(&seen, start, close, from, to, false))
    }

    fn far(&self, polygon: u32, to: [f32; 3]) -> f32 {
        let polygon = self.polygons.get(polygon as usize);
        polygon.map_or(f32::INFINITY, |p| {
            length(minus(on(&self.outline(p), to), to))
        })
    }

    /// The edges and links out of a polygon.
    fn each_way(&self, polygon: u32, mut with: impl FnMut(u32, Way)) {
        let Some(own) = self.polygons.get(polygon as usize) else {
            return;
        };
        let outline = self.outline(own);
        let edges = outline.iter().zip(outline.iter().cycle().skip(1));
        for ((a, b), next) in edges.zip(&own.next) {
            if let Some(next) = next {
                with(*next, Way::Edge(*a, *b));
            }
        }
        let first = self.doors.partition_point(|(at, ..)| *at < polygon);
        let doors = self.doors.iter().skip(first);
        for (_, number, back, next) in doors.take_while(|(at, ..)| *at == polygon) {
            with(*next, Way::Link(*number, *back));
        }
    }

    fn route(
        &self,
        seen: &[Option<Seen>],
        start: u32,
        end: u32,
        from: [f32; 3],
        to: [f32; 3],
        complete: bool,
    ) -> Route {
        let mut ways = Vec::new();
        let mut at = end;
        while at != start {
            let Some(came) = seen.get(at as usize).and_then(|own| (*own)?.from) else {
                break;
            };
            ways.push((came.polygon, came.way));
            at = came.polygon;
        }
        ways.reverse();
        let mut points = vec![RoutePoint {
            at: from,
            link: None,
        }];
        let mut leg = from;
        let mut edges = Vec::new();
        for (polygon, way) in ways {
            match way {
                Way::Edge(a, b) => edges.push(self.turned(polygon, a, b)),
                Way::Link(number, back) => {
                    let Some(link) = self.links.get(number) else {
                        continue;
                    };
                    let (enter, leave) = ends(link, back);
                    tighten(leg, enter, &edges, &mut points);
                    edges.clear();
                    if let Some(last) = points.last_mut() {
                        last.link = Some(number);
                    }
                    points.push(RoutePoint {
                        at: leave,
                        link: None,
                    });
                    leg = leave;
                }
            }
        }
        tighten(leg, to, &edges, &mut points);
        Route::new(points, complete)
    }

    /// An edge so that the first corner is on the same side for everyone who leaves the polygon.
    fn turned(&self, polygon: u32, a: [f32; 3], b: [f32; 3]) -> [[f32; 3]; 2] {
        let outline = self.polygons.get(polygon as usize);
        let outline = outline.map(|p| self.outline(p)).unwrap_or_default();
        let count = outline.len().max(1) as f32;
        let middle = outline.iter().fold([0.0; 3], |m, c| {
            [
                m[0] + c[0] / count,
                m[1] + c[1] / count,
                m[2] + c[2] / count,
            ]
        });
        if side(middle, a, b) > 0.0 {
            [a, b]
        } else {
            [b, a]
        }
    }
}

fn ends(link: &Link, back: bool) -> ([f32; 3], [f32; 3]) {
    if back {
        (link.to, link.from)
    } else {
        (link.from, link.to)
    }
}

/// The place of a polygon without corners inwards that is closest to `at`; above or below it the
/// place at the same spot.
fn on(outline: &[[f32; 3]], at: [f32; 3]) -> [f32; 3] {
    let Some(first) = outline.first() else {
        return at;
    };
    let fan = outline.windows(2).skip(1);
    for pair in fan {
        if let [b, c] = pair
            && let Some(y) = height([*first, *b, *c], at)
        {
            return [at[0], y, at[2]];
        }
    }
    let edges = outline.iter().zip(outline.iter().cycle().skip(1));
    let places = edges.map(|(a, b)| closest(*a, *b, at));
    let far = |place: &[f32; 3]| length(minus(*place, at));
    places
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(at)
}

/// Where the straight way from `from` to `to` crosses the edge, or the corner next to it.
fn crossing(from: [f32; 3], to: [f32; 3], a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let (to_a, to_b) = (side(from, to, a), side(from, to, b));
    let part = to_a / (to_a - to_b);
    if part.is_finite() && (0.0..=1.0).contains(&part) {
        return between(a, b, part);
    }
    // Both corners are on one side. The one that is less out of the way.
    let out = |corner| length(minus(corner, from)) + length(minus(to, corner));
    if out(a) <= out(b) { a } else { b }
}

/// Pulls a string from `from` to `to` through the edges and adds its corners and `to`.
fn tighten(from: [f32; 3], to: [f32; 3], edges: &[[[f32; 3]; 2]], points: &mut Vec<RoutePoint>) {
    let mut add = |at: [f32; 3]| {
        if points.last().is_none_or(|last| last.at != at) {
            points.push(RoutePoint { at, link: None });
        }
    };
    let edge = |i: usize| edges.get(i).copied().unwrap_or([to, to]);
    let mut tip = from;
    let [mut low, mut high] = edge(0);
    let (mut low_at, mut high_at) = (0, 0);
    let mut i = 0;
    while i <= edges.len() {
        let [next_low, next_high] = edge(i);
        // The low border turns towards the high one.
        if side(tip, low, next_low) >= 0.0 {
            if tip == low || side(tip, high, next_low) < 0.0 {
                (low, low_at) = (next_low, i);
            } else {
                // It crosses the high border: that corner is part of the way.
                add(high);
                (tip, i) = (high, high_at + 1);
                [low, high] = [tip, tip];
                (low_at, high_at) = (high_at, high_at);
                continue;
            }
        }
        if side(tip, high, next_high) <= 0.0 {
            if tip == high || side(tip, low, next_high) > 0.0 {
                (high, high_at) = (next_high, i);
            } else {
                add(low);
                (tip, i) = (low, low_at + 1);
                [low, high] = [tip, tip];
                (low_at, high_at) = (low_at, low_at);
                continue;
            }
        }
        i += 1;
    }
    add(to);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn way025_large_triangles_above_each_other_need_little_room() {
        let boxes = vec![[0.0, 0.0, 1.0, 1.0]; 20_000];
        let index = Index::new(&boxes);
        let entries: usize = index.cells.iter().map(Vec::len).sum();
        assert!(entries <= 20_000 * 16 + 4_096, "{entries}");
        assert_eq!(index.near([0.5; 4]).len(), 20_000);
        // Small ones keep small cells.
        let row = (0..1_000_u16).map(|i| f32::from(i) * 2.0);
        let boxes: Vec<_> = row.map(|x| [x, x, x + 1.0, x + 1.0]).collect();
        assert!(Index::new(&boxes).near([500.5; 4]).len() < 100);
    }
}
