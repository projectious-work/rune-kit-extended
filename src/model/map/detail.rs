//! The borders of a map as lines that regions share, and the map as fine as a view of a scale can
//! show it. A border between two regions is one line, so both stay side by side when it gets fewer
//! points, and it is drawn once.

use std::collections::HashMap;

use super::layout::{RegionShape, bounds};

type Point = [f32; 2];

/// The most points of a stretch: one that is out of view costs nothing.
const STRETCH: usize = 32;
/// The most points of a line that are looked at together, so that a line folded very often cannot
/// stop the window.
const WINDOW: usize = 128;

/// A line from one place where borders meet, or begin, to the next.
#[derive(Clone, Debug)]
struct Border {
    points: Vec<Point>,
    /// Whether it lies on the edge of the map, where the source cuts regions: it is not drawn.
    hidden: bool,
}

/// A border by its position, and whether it is followed from its end.
type Step = (usize, bool);

/// The borders of a map.
#[derive(Clone, Debug, Default)]
pub(crate) struct Borders {
    all: Vec<Border>,
    /// The borders along each ring of each region.
    regions: Vec<Vec<Vec<Step>>>,
}

/// A part of a border with the box `[left, top, right, bottom]` around it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stretch {
    pub(crate) points: Vec<Point>,
    pub(crate) bounds: [f32; 4],
}

/// The borders with fewer points.
#[derive(Clone, Debug)]
pub(crate) struct Coarse(Vec<Vec<Point>>);

fn key(at: Point) -> [u32; 2] {
    // Both zeros are one place.
    at.map(|v| (v + 0.0).to_bits())
}

/// What is next to a point on all rings together.
struct Beside {
    neighbors: [[u32; 2]; 2],
    hidden: bool,
    /// Whether borders meet there, or the edge of the map begins.
    meets: bool,
}

impl Borders {
    pub(super) fn of(regions: &[Option<RegionShape>]) -> Borders {
        let mut beside: HashMap<[u32; 2], Beside> = HashMap::new();
        for region in regions.iter().flatten() {
            for (ring, hidden) in region.rings.iter().zip(&region.hidden) {
                let count = ring.len();
                for (i, &at) in ring.iter().enumerate() {
                    let (before, after) = (ring[(i + count - 1) % count], ring[(i + 1) % count]);
                    let neighbors = [key(before), key(after)];
                    let found = beside.entry(key(at)).or_insert(Beside {
                        neighbors,
                        hidden: hidden[i],
                        meets: false,
                    });
                    // As a pair: a ring that goes there and back has one neighbor twice.
                    let [one, other] = neighbors;
                    let same = [[one, other], [other, one]].contains(&found.neighbors);
                    let even = [hidden[i], hidden[(i + 1) % count]] == [found.hidden; 2];
                    found.meets |= !same || !even;
                }
            }
        }
        let mut out = Borders::default();
        let mut known: HashMap<[[u32; 2]; 2], usize> = HashMap::new();
        for region in regions {
            let rings = region.iter().flat_map(|r| r.rings.iter().zip(&r.hidden));
            let steps = rings.map(|(ring, hidden)| out.ring(ring, hidden, &beside, &mut known));
            let steps = steps.collect();
            out.regions.push(steps);
        }
        out
    }

    /// The borders along a ring; those that are new are added.
    fn ring(
        &mut self,
        ring: &[Point],
        hidden: &[bool],
        beside: &HashMap<[u32; 2], Beside>,
        known: &mut HashMap<[[u32; 2]; 2], usize>,
    ) -> Vec<Step> {
        let count = ring.len();
        let meets = |i: &usize| beside.get(&key(ring[*i])).is_some_and(|b| b.meets);
        // An island and the lake around it begin at the same point.
        let least = |a: &usize, b: &usize| {
            let (a, b) = (ring[*a], ring[*b]);
            a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
        };
        let Some(start) = (0..count).find(meets).or_else(|| (0..count).min_by(least)) else {
            return Vec::new();
        };
        let mut steps = Vec::new();
        let mut points = vec![ring[start]];
        for i in (start + 1..=start + count).map(|i| i % count) {
            points.push(ring[i]);
            if i != start && !meets(&i) {
                continue;
            }
            let ends = |a: usize, b: usize| [key(points[a]), key(points[b])];
            let last = points.len() - 1;
            let (onward, back) = (ends(0, 1), ends(last, last - 1));
            let turned = back < onward;
            let at = *known.entry(onward.min(back)).or_insert_with(|| {
                let mut points = points.clone();
                if turned {
                    points.reverse();
                }
                let hidden = hidden[i];
                self.all.push(Border { points, hidden });
                self.all.len() - 1
            });
            steps.push((at, turned));
            points = vec![ring[i]];
        }
        steps
    }

    /// The borders without points nearer than `far` to the line that is left without them.
    pub(crate) fn coarse(&self, far: f32) -> Coarse {
        Coarse(self.all.iter().map(|b| fewer(&b.points, far)).collect())
    }

    /// The rings of a region, without those that are too small to enclose anything.
    pub(crate) fn rings(&self, coarse: &Coarse, region: usize) -> Vec<Vec<Point>> {
        let ring = |steps: &Vec<Step>| {
            let mut ring: Vec<Point> = Vec::new();
            for &(at, turned) in steps {
                let border = &coarse.0[at];
                // The last point is the first one of the next.
                if turned {
                    ring.extend(border.iter().skip(1).rev());
                } else {
                    ring.extend(&border[..border.len() - 1]);
                }
            }
            ring
        };
        let rings = self.regions[region].iter().map(ring);
        rings.filter(|ring| ring.len() > 2).collect()
    }

    /// Each border that is drawn, in stretches.
    pub(crate) fn lines(&self, coarse: &Coarse) -> Vec<Vec<Stretch>> {
        let lines = self.all.iter().zip(&coarse.0);
        let line = |(border, points): (&Border, &Vec<Point>)| {
            // An island too small to be seen is left as a point or a line there and back.
            let closed = points.first() == points.last();
            if border.hidden || closed && points.len() < 4 {
                return Vec::new();
            }
            stretches(points)
        };
        lines.map(line).collect()
    }

    /// The borders of a region.
    pub(crate) fn around(&self, region: usize) -> impl Iterator<Item = usize> {
        self.regions[region].iter().flatten().map(|step| step.0)
    }
}

fn stretches(line: &[Point]) -> Vec<Stretch> {
    let mut out = Vec::with_capacity(line.len() / STRETCH + 1);
    let mut from = 0;
    while from + 1 < line.len() {
        let to = (from + STRETCH).min(line.len());
        let points = line[from..to].to_vec();
        let bounds = bounds(points.iter());
        out.push(Stretch { points, bounds });
        // The last point of a stretch is the first one of the next.
        from = to - 1;
    }
    out
}

/// How far a point is from the piece between two others.
fn away(at: Point, from: Point, to: Point) -> f32 {
    let (way, there) = (
        [to[0] - from[0], to[1] - from[1]],
        [at[0] - from[0], at[1] - from[1]],
    );
    let length = way[0] * way[0] + way[1] * way[1];
    let share = if length > 0.0 {
        ((there[0] * way[0] + there[1] * way[1]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (there[0] - way[0] * share).hypot(there[1] - way[1] * share)
}

/// A line without points that are nearer than `far` to it without them (Douglas and Peucker).
fn fewer(line: &[Point], far: f32) -> Vec<Point> {
    let last = line.len() - 1;
    let mut out = vec![line[0]];
    let mut from = 0;
    while from < last {
        let to = (from + WINDOW).min(last);
        // The parts still to look at, the first one on top.
        let mut open = vec![(from, to)];
        while let Some((a, b)) = open.pop() {
            let inner = (a + 1..b).map(|i| (i, away(line[i], line[a], line[b])));
            match inner.max_by(|x, y| x.1.total_cmp(&y.1)) {
                Some((i, most)) if most >= far => open.extend([(i, b), (a, i)]),
                _ => out.push(line[b]),
            }
        }
        from = to;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(rings: Vec<Vec<Point>>) -> Option<RegionShape> {
        let hidden = rings.iter().map(|ring| vec![false; ring.len()]).collect();
        Some(RegionShape {
            bounds: bounds(rings.iter().flatten()),
            main: [0.0; 4],
            middle: [0.0; 2],
            rings,
            hidden,
        })
    }

    /// Two regions side by side with a crooked border, and an island in a lake of the first.
    fn neighbors() -> Vec<Option<RegionShape>> {
        let crooked = |i: u8| [10.0 + f32::from(i % 2) * 0.1, f32::from(i)];
        let mut west: Vec<Point> = vec![[0.0, 20.0], [0.0, 0.0]];
        west.extend((0..=20).map(crooked));
        let mut east: Vec<Point> = vec![[20.0, 0.0], [20.0, 20.0]];
        east.extend((0..=20).rev().map(crooked));
        let lake = vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
        let island = vec![[6.0, 6.0], [6.0, 4.0], [4.0, 4.0], [4.0, 6.0]];
        vec![
            region(vec![west, lake]),
            region(vec![east]),
            region(vec![island]),
        ]
    }

    #[test]
    fn map042_neighbors_share_a_border_and_keep_it_when_it_gets_fewer_points() {
        let borders = Borders::of(&neighbors());
        // Around the west, around the east, between them, and around the island.
        assert_eq!(borders.all.len(), 4);
        for (far, points) in [(0.01, 21), (0.5, 2)] {
            let coarse = borders.coarse(far);
            let [west, east] = [0, 1].map(|at| borders.rings(&coarse, at)[0].clone());
            let shared = west.iter().filter(|at| east.contains(at)).count();
            assert_eq!(shared, points);
            assert_eq!(borders.rings(&coarse, 0)[1].len(), 4);
            assert_eq!(borders.rings(&coarse, 2)[0].len(), 4);
        }
        // What is too small to be seen is neither filled nor drawn.
        let coarse = borders.coarse(5.0);
        assert!(borders.rings(&coarse, 2).is_empty());
        assert_eq!(
            borders
                .lines(&coarse)
                .iter()
                .filter(|l| l.is_empty())
                .count(),
            1
        );
    }

    #[test]
    fn map042_a_spike_to_the_border_of_a_neighbor_keeps_both_areas() {
        let area = |ring: &[Point]| -> f32 {
            let next = ring.iter().cycle().skip(1);
            let twice = ring.iter().zip(next);
            twice.map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f32>() / 2.0
        };
        let (corner, tip) = ([0.0, 10.0], [5.0, 12.0]);
        let plain = vec![[6.0, 0.0], corner, tip, [10.0, 10.0], [10.0, 0.0]];
        let spiked = vec![corner, tip, corner, [-5.0, 20.0], [-9.0, 10.0]];
        for rings in [[&plain, &spiked], [&spiked, &plain]] {
            let borders = Borders::of(&rings.map(|ring| region(vec![ring.clone()])));
            let coarse = borders.coarse(0.0);
            for (at, ring) in rings.into_iter().enumerate() {
                let got = area(&borders.rings(&coarse, at)[0]);
                assert!((got - area(ring)).abs() < 0.01, "{got} {ring:?}");
            }
        }
    }

    #[test]
    fn map042_a_line_keeps_what_is_further_away_and_is_cut_without_a_gap() {
        let line: Vec<Point> = (0..1000_u16)
            .map(|i| [f32::from(i), f32::from(i % 7) * 0.1])
            .collect();
        for far in [0.05, 0.3, 1.0] {
            let less = fewer(&line, far);
            assert!(less.len() <= line.len());
            for &at in &line {
                let near = less.windows(2).any(|p| away(at, p[0], p[1]) < far);
                assert!(near, "{at:?} {far}");
            }
            let parts = stretches(&less);
            assert!(
                parts
                    .windows(2)
                    .all(|p| p[0].points.last() == p[1].points.first())
            );
        }
        assert!(fewer(&line, 1.0).len() < 12);
    }
}
