//! Where the topics of a mind map stand, and what is at a point of it.

use super::{Mind, MindFlow, Topic};
use crate::model::canvas::CanvasColor;

/// How much more room is around the middle than between the other levels.
const WIDER: f32 = 1.5;
/// How far beside a topic another one can be dropped, in points of the map.
const REACH: f32 = 60.0;
/// The straight parts of a line between two topics.
const PARTS: u8 = 16;

/// A topic that shows, with its place.
#[derive(Clone, Debug, PartialEq)]
pub struct MindSpot {
    /// The way to it from the middle.
    pub way: Vec<usize>,
    /// Its box: left, top, width and height.
    pub area: [f32; 4],
    /// Whether it stands on the left of the middle.
    pub left: bool,
    /// The place in the list of the topic before it.
    pub before: Option<usize>,
    /// Its color. That in the middle may have none.
    pub color: Option<CanvasColor>,
    /// How many topics follow from it that are hidden.
    pub hidden: usize,
}

/// The way from one topic to another on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MindStep {
    /// To the left.
    Left,
    /// To the right.
    Right,
    /// Upwards.
    Up,
    /// Downwards.
    Down,
}

/// Where a topic that is dragged would go.
#[derive(Clone, Debug, PartialEq)]
pub struct MindDrop {
    /// The topic below which it goes.
    pub below: Vec<usize>,
    /// Before which of those that are there now.
    pub at: usize,
    /// Its side next to the middle, in a map with two sides.
    pub left: Option<bool>,
    /// The line between two topics where it goes, or `None` where it goes to the end below one.
    pub mark: Option<[[f32; 2]; 2]>,
}

/// The places of all topics that show. The left top corner of the whole is the origin.
#[derive(Clone, Debug, PartialEq)]
pub struct MindPlaces {
    /// The topics, each after the one before it. The first is that in the middle.
    pub spots: Vec<MindSpot>,
    /// The size of the whole.
    pub size: [f32; 2],
    flow: MindFlow,
}

/// What a branch needs across the direction in which it grows, from the middle of its first topic.
#[derive(Clone, Copy, Default)]
struct Band {
    before: f32,
    after: f32,
}

/// The size of a topic, and those below it.
struct Node {
    size: [f32; 2],
    band: Band,
    below: Vec<Node>,
    /// The middle of each of those from the middle of this one.
    middles: Vec<f32>,
}

/// Puts bands beside each other. Their middles are counted from the one between the first and the last.
fn stacked(bands: &[Band], gap: f32) -> (Vec<f32>, Band) {
    let mut middles = Vec::with_capacity(bands.len());
    let mut at = 0.0;
    for (i, band) in bands.iter().enumerate() {
        if i > 0 {
            at += bands[i - 1].after + gap + band.before;
        }
        middles.push(at);
    }
    let half = at / 2.0;
    for middle in &mut middles {
        *middle -= half;
    }
    let whole = Band {
        before: half + bands.first().map_or(0.0, |b| b.before),
        after: half + bands.last().map_or(0.0, |b| b.after),
    };
    (middles, whole)
}

struct Layout<'a> {
    measure: &'a mut dyn FnMut(&Topic, usize) -> [f32; 2],
    /// The index of the axis along which the map grows.
    along: usize,
    gap: [f32; 2],
    spots: Vec<MindSpot>,
}

impl Layout<'_> {
    fn node(&mut self, topic: &Topic, level: usize) -> Node {
        let size = (self.measure)(topic, level);
        let open: &[Topic] = if topic.folded { &[] } else { &topic.topics };
        let below: Vec<Node> = open.iter().map(|t| self.node(t, level + 1)).collect();
        let half = size[1 - self.along] / 2.0;
        let bands: Vec<Band> = below.iter().map(|n| n.band).collect();
        let (middles, whole) = stacked(&bands, self.gap[1]);
        let band = Band {
            before: whole.before.max(half),
            after: whole.after.max(half),
        };
        Node {
            size,
            band,
            below,
            middles,
        }
    }

    /// Places a branch whose first topic begins at `near` and has its middle at `middle`.
    fn place(&mut self, mind: &Mind, node: &Node, mut spot: MindSpot, near: f32, middle: f32) {
        let (long, high) = (node.size[self.along], node.size[1 - self.along]);
        let start = if spot.left { near - long } else { near };
        spot.area = if self.along == 0 {
            [start, middle - high / 2.0, long, high]
        } else {
            [middle - high / 2.0, start, high, long]
        };
        let (way, left) = (spot.way.clone(), spot.left);
        let own = self.spots.len();
        self.spots.push(spot);
        let next = if left {
            start - self.gap[0]
        } else {
            start + long + self.gap[0]
        };
        for (at, (below, by)) in node.below.iter().zip(&node.middles).enumerate() {
            let spot = spot_of(mind, [&way[..], &[at]].concat(), left, Some(own));
            self.place(mind, below, spot, next, middle + by);
        }
    }
}

fn spot_of(mind: &Mind, way: Vec<usize>, left: bool, before: Option<usize>) -> MindSpot {
    let topic = mind.get(&way);
    MindSpot {
        area: [0.0; 4],
        left,
        before,
        color: mind.color(&way),
        hidden: topic.filter(|t| t.folded).map_or(0, |t| t.count() - 1),
        way,
    }
}

impl Mind {
    /// Finds a place for each topic that shows, so that no two overlap: each stands in the middle of
    /// those below it. `measure` tells the size of a topic at its level, which is 0 in the middle; `gap`
    /// is the room between two levels, and between two neighbors.
    pub fn places(
        &self,
        measure: &mut dyn FnMut(&Topic, usize) -> [f32; 2],
        gap: [f32; 2],
    ) -> MindPlaces {
        let along = usize::from(self.flow == MindFlow::Down);
        let mut layout = Layout {
            measure,
            along,
            gap,
            spots: Vec::new(),
        };
        let size = (layout.measure)(&self.root, 0);
        let (long, high) = (size[along], size[1 - along]);
        let mut root = spot_of(self, Vec::new(), false, None);
        root.area = if along == 0 {
            [-long / 2.0, -high / 2.0, long, high]
        } else {
            [-high / 2.0, -long / 2.0, high, long]
        };
        layout.spots.push(root);
        let sides = self.sides();
        for left in [false, true] {
            if self.root.folded {
                break;
            }
            let mine: Vec<usize> = (0..sides.len()).filter(|at| sides[*at] == left).collect();
            let nodes: Vec<Node> = mine
                .iter()
                .map(|at| layout.node(&self.root.topics[*at], 1))
                .collect();
            let bands: Vec<Band> = nodes.iter().map(|n| n.band).collect();
            let (middles, _) = stacked(&bands, gap[1]);
            let near = (long / 2.0 + WIDER * gap[0]) * if left { -1.0 } else { 1.0 };
            for ((at, node), middle) in mine.iter().zip(&nodes).zip(middles) {
                let spot = spot_of(self, vec![*at], left, Some(0));
                layout.place(self, node, spot, near, middle);
            }
        }
        let mut spots = layout.spots;
        let (mut low, mut end) = ([f32::MAX; 2], [f32::MIN; 2]);
        for spot in &spots {
            for i in 0..2 {
                low[i] = low[i].min(spot.area[i]);
                end[i] = end[i].max(spot.area[i] + spot.area[i + 2]);
            }
        }
        for spot in &mut spots {
            spot.area[0] -= low[0];
            spot.area[1] -= low[1];
        }
        MindPlaces {
            spots,
            size: [end[0] - low[0], end[1] - low[1]],
            flow: self.flow,
        }
    }
}

/// The curve between two topics, from the edge of the first one to that of the second one.
pub fn mind_link(from: &MindSpot, to: &MindSpot, flow: MindFlow) -> Vec<[f32; 2]> {
    let along = usize::from(flow == MindFlow::Down);
    let edge = |[x, y, w, h]: [f32; 4], far: bool| {
        let mut at = [x + w / 2.0, y + h / 2.0];
        at[along] = [x, y][along] + if far { [w, h][along] } else { 0.0 };
        at
    };
    let (a, b) = (edge(from.area, !to.left), edge(to.area, to.left));
    if (a[1 - along] - b[1 - along]).abs() < 0.5 {
        return vec![a, b];
    }
    let half = f32::midpoint(a[along], b[along]);
    (0..=PARTS)
        .map(|i| {
            let t = f32::from(i) / f32::from(PARTS);
            let u = 1.0 - t;
            let parts = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let mut at = [0.0; 2];
            let across = 1 - along;
            at[along] = parts[0] * a[along] + (parts[1] + parts[2]) * half + parts[3] * b[along];
            at[across] = (parts[0] + parts[1]) * a[across] + (parts[2] + parts[3]) * b[across];
            at
        })
        .collect()
}

fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// How far a point is from a box.
fn away([px, py]: [f32; 2], [x, y, w, h]: [f32; 4]) -> f32 {
    let dx = (x - px).max(px - x - w).max(0.0);
    let dy = (y - py).max(py - y - h).max(0.0);
    dx.hypot(dy)
}

impl MindPlaces {
    /// Where a topic stands, if it shows.
    pub fn spot(&self, way: &[usize]) -> Option<&MindSpot> {
        self.spots.iter().find(|spot| spot.way == way)
    }

    /// The topic at a point, or as near to it as `reach`.
    pub fn at(&self, point: [f32; 2], reach: f32) -> Option<&MindSpot> {
        let far = |spot: &&MindSpot| away(point, spot.area);
        let near = self.spots.iter().filter(|spot| far(spot) <= reach);
        near.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// The next topic in a direction: towards the middle the one before it, away from it the nearest one
    /// below it, and across the next one of the same level.
    pub fn next(&self, way: &[usize], step: MindStep) -> Option<&MindSpot> {
        let own = self.spot(way)?;
        let along = usize::from(self.flow == MindFlow::Down);
        let (axis, on) = match step {
            MindStep::Left => (0, false),
            MindStep::Right => (0, true),
            MindStep::Up => (1, false),
            MindStep::Down => (1, true),
        };
        let place = |spot: &MindSpot| middle(spot.area)[1 - along];
        let here = place(own);
        let far = |spot: &&MindSpot| (place(spot) - here).abs();
        let near = |a: &&MindSpot, b: &&MindSpot| far(a).total_cmp(&far(b));
        if axis != along {
            let same = self.spots.iter().filter(|spot| {
                let level = spot.way.len() == way.len() && spot.left == own.left;
                level && spot.way != way && (place(spot) > here) == on
            });
            return same.min_by(near);
        }
        // On the left the way outwards is to the left.
        if !way.is_empty() && on == own.left {
            return self.spots.get(own.before?);
        }
        let below = self.spots.iter().filter(|spot| {
            let child = spot.way.len() == way.len() + 1 && spot.way.starts_with(way);
            child && spot.left != on
        });
        below.min_by(near)
    }

    /// Where the topic at `moved` goes if it is dropped at a point: beside the nearest topic when the
    /// point is towards one of its long edges, otherwise below it. There is nothing far from all topics.
    pub fn drop_at(&self, point: [f32; 2], moved: &[usize]) -> Option<MindDrop> {
        let far = |spot: &&MindSpot| away(point, spot.area);
        let free = self.spots.iter().filter(|s| !s.way.starts_with(moved));
        let near = free.min_by(|a, b| far(a).total_cmp(&far(b)))?;
        if far(&near) > REACH {
            return None;
        }
        let along = usize::from(self.flow == MindFlow::Down);
        let center = middle(near.area);
        let both = self.flow == MindFlow::Both;
        let end = MindDrop {
            below: near.way.clone(),
            at: usize::MAX,
            left: (both && near.way.is_empty()).then_some(point[0] < center[0]),
            mark: None,
        };
        let Some((last, before)) = near.way.split_last() else {
            return Some(end);
        };
        let across = 1 - along;
        let half = [near.area[2], near.area[3]].map(|v| v / 2.0);
        let out = (point[along] - center[along]) * if near.left { -1.0 } else { 1.0 };
        let by = point[across] - center[across];
        if out > half[along] || by.abs() <= half[across] / 2.0 {
            return Some(end);
        }
        let after = by > 0.0;
        let mut mark = [center; 2];
        let edge = (half[across] + 4.0) * by.signum();
        mark[0][across] += edge;
        mark[1][across] += edge;
        mark[0][along] -= half[along];
        mark[1][along] += half[along];
        Some(MindDrop {
            below: before.to_vec(),
            at: last + usize::from(after),
            left: (both && before.is_empty()).then_some(near.left),
            mark: Some(mark),
        })
    }
}
