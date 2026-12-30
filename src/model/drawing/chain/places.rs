//! Where the steps of a chain stand and how the arrows between them run.

use super::{Chain, ChainStep, Course, Side, StepShape, StepState};
use crate::model::drawing::lines::arc;
use crate::model::drawing::sketch::{Sketch, Type};
use crate::model::graph::Direction;

/// The least size of a step, and the room between its text and its edge on both sides.
const STEP: [f32; 2] = [88.0, 40.0];
const PAD: [f32; 2] = [28.0, 16.0];
/// Between two steps that an arrow joins, and between the arrow's text and both of them.
const GAP: f32 = 40.0;
const AROUND: f32 = 28.0;
/// Between a wide arrow and what is before and after it.
const NEAR: f32 = 8.0;
/// Between two bands, and how deep the point of one goes into the next.
const SEAM: f32 = 6.0;
pub(super) const POINT: f32 = 14.0;
/// Between a chain and its branches, and between rows.
const LANE: f32 = 32.0;
/// How far the head of a wide arrow stands out on each side.
pub(super) const BARB: f32 = 8.0;
/// The room for a check mark before a name.
pub(super) const CHECK: f32 = 18.0;
/// The height of the lid of a cylinder and of the wave of a sheet.
pub(super) const LID: f32 = 7.0;
/// Names are broken into lines of about so many letters, and into so many lines at most.
const LETTERS: usize = 18;
const LINES: usize = 3;

/// Where a step points to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heading {
    Right,
    Left,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    /// Left, top, width and height.
    pub(super) rect: [f32; 4],
    pub(super) heading: Heading,
    pub(super) shape: StepShape,
    /// A band whose start is flat, because none stands before it.
    pub(super) flat: bool,
    pub(super) words: Words,
}

/// The text of a step.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Words {
    pub(super) lines: Vec<String>,
    pub(super) detail: Option<String>,
    /// Without the check mark.
    pub(super) size: [f32; 2],
    pub(super) line: f32,
}

/// An arrow between two steps.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lead {
    pub(super) points: Vec<[f32; 2]>,
    /// The step that it leads to.
    pub(super) to: usize,
    /// Whether it carries the text of that step, and which straight part of it.
    pub(super) words: Option<[[f32; 2]; 2]>,
    pub(super) round: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Places {
    pub(super) steps: Vec<Placed>,
    pub(super) leads: Vec<Lead>,
}

/// How much room the design leaves, compared to its neutral distances.
fn loose(pen: &Sketch<'_>) -> f32 {
    pen.spacing().group / 16.0
}

/// Breaks a name at its spaces.
fn broken(name: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in name.split_whitespace() {
        let word = short(word, 2 * LETTERS);
        let full = lines.len() == LINES;
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= LETTERS => {
                line.push(' ');
                line.push_str(&word);
            }
            Some(line) if full => {
                line.push('…');
                break;
            }
            _ => lines.push(word),
        }
    }
    lines
}

/// A text that is cut off after so many letters; the whole one is read out.
pub(super) fn short(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.to_owned(),
    }
}

/// The style of the name of a step.
pub(super) fn style(step: &ChainStep) -> Type {
    if step.state == Some(StepState::Current) {
        Type::Strong
    } else {
        Type::Label
    }
}

fn words(step: &ChainStep, pen: &Sketch<'_>) -> Words {
    let lines = broken(&step.name);
    let detail = step.detail.as_ref().map(|d| short(d, 2 * LETTERS));
    let line = pen.measure("Ag", style(step))[1];
    let mut size = [0.0_f32, line * lines.len() as f32];
    for text in &lines {
        size[0] = size[0].max(pen.measure(text, style(step))[0]);
    }
    if let Some(detail) = &detail {
        let [w, h] = pen.measure(detail, Type::Small);
        size = [size[0].max(w), size[1] + h];
    }
    Words {
        lines,
        detail,
        size,
        line,
    }
}

/// The size that a step needs around its text, pointing to the right or, if `down`, downwards.
fn size(step: &ChainStep, shape: StepShape, words: &Words, down: bool) -> [f32; 2] {
    let [mut w, h] = words.size;
    if step.state == Some(StepState::Done) {
        w += CHECK;
    }
    let [mut wide, mut high] = [(w + PAD[0]).max(STEP[0]), (h + PAD[1]).max(STEP[1])];
    let along = if down { &mut high } else { &mut wide };
    match shape {
        StepShape::Signal => *along += 2.0 * POINT - 8.0,
        StepShape::Arrow => {
            *along += 2.0 * POINT - 8.0;
            let across = if down { &mut wide } else { &mut high };
            *across += 2.0 * BARB;
        }
        // The corners of the text touch the edge at w / width + h / height = 1.
        StepShape::Diamond => {
            high = (w / 1.9 + h + 10.0).max(52.0);
            wide = high * 1.9;
        }
        StepShape::Hexagon => wide += 12.0,
        StepShape::Cylinder => high += 1.5 * LID,
        StepShape::Document => high += LID,
        _ => {}
    }
    [wide.min(9_999.0).ceil(), high.min(9_999.0).ceil()]
}

/// How two steps in a line follow each other: the room between them and whether an arrow joins them.
fn between(
    a: StepShape,
    b: &ChainStep,
    shape: StepShape,
    down: bool,
    pen: &Sketch<'_>,
) -> (f32, bool) {
    match (a, shape) {
        (StepShape::Arrow, _) | (_, StepShape::Arrow) => (NEAR, false),
        (StepShape::Signal, StepShape::Signal) => (SEAM - POINT, false),
        _ => {
            let text = b
                .via
                .as_ref()
                .map(|via| pen.measure(&short(via, 24), Type::Small));
            let text = text.map_or(0.0, |size| if down { size[1] } else { size[0] });
            (
                (GAP * loose(pen)).max(text + if text > 0.0 { AROUND } else { 0.0 }),
                true,
            )
        }
    }
}

fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// Steps from left to right with both axes swapped where the chain goes down.
struct Line {
    down: bool,
    /// `[along, across]`.
    sizes: Vec<[f32; 2]>,
    starts: Vec<f32>,
    lanes: Vec<f32>,
}

impl Line {
    fn end(&self, at: usize) -> f32 {
        self.starts[at] + self.sizes[at][0]
    }

    fn middle(&self, at: usize) -> f32 {
        self.starts[at] + self.sizes[at][0] / 2.0
    }

    /// Where a branch leaves a step of the chain or comes back to it: in the middle, or beside it where
    /// both happen on the same side. The place along the chain, and how far the edge is from the middle.
    fn dock(&self, chain: &Chain, at: usize, before: bool, back: bool) -> [f32; 2] {
        let mut same = chain.sides.iter().filter(|s| s.before == before);
        let other = same.any(|s| {
            if back {
                s.from == at
            } else {
                s.into == Some(at)
            }
        });
        let [long, wide] = self.sizes[at];
        let share = match (other, back) {
            (false, _) => 0.0,
            (true, true) => -0.25,
            (true, false) => 0.25,
        };
        let edge = match chain.steps[at].shape {
            StepShape::Diamond => wide / 2.0 * (1.0 - 2.0 * f32::abs(share)),
            _ => wide / 2.0,
        };
        [self.middle(at) + share * long, edge]
    }

    fn turned(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        if self.down { [y, x] } else { [x, y] }
    }

    fn rect(&self, at: usize) -> [f32; 4] {
        let [long, wide] = self.sizes[at];
        let [x, y] = self.turned([self.starts[at], self.lanes[at] - wide / 2.0]);
        let [w, h] = self.turned([long, wide]);
        [x, y, w, h]
    }

    fn lead(&self, points: &[[f32; 2]], to: usize, words: Option<usize>) -> Lead {
        let points: Vec<_> = points.iter().map(|p| self.turned(*p)).collect();
        Lead {
            words: words.map(|at| [points[at], points[at + 1]]),
            points,
            to,
            round: false,
        }
    }
}

impl Places {
    pub(super) fn of(chain: &Chain, pen: &Sketch<'_>) -> Places {
        if chain.steps.is_empty() {
            return Places::default();
        }
        match chain.course {
            Course::Line(direction) => line(chain, direction == Direction::Down, pen),
            Course::Rows(count) => rows(chain, count.max(1), pen),
            Course::Circle => circle(chain, pen),
        }
    }
}

fn line(chain: &Chain, down: bool, pen: &Sketch<'_>) -> Places {
    let words: Vec<_> = chain.steps.iter().map(|s| words(s, pen)).collect();
    let mut sizes: Vec<_> = chain
        .steps
        .iter()
        .zip(&words)
        .map(|(step, words)| size(step, step.shape, words, down))
        .collect();
    even(chain, &mut sizes, usize::from(!down));
    let mut line = Line {
        down,
        sizes: Vec::new(),
        starts: vec![0.0; chain.steps.len()],
        lanes: vec![0.0; chain.steps.len()],
    };
    line.sizes = sizes.into_iter().map(|s| line.turned(s)).collect();
    let after = |line: &Line, before: usize, at: usize| {
        let step = &chain.steps[at];
        let (room, _) = between(chain.steps[before].shape, step, step.shape, down, pen);
        line.end(before) + room
    };
    for at in 0..chain.trunk {
        if at > 0 {
            line.starts[at] = after(&line, at - 1, at);
        }
        // Wait for the branches that come back here, whose arrows bend towards the middle.
        for side in chain.sides.iter().filter(|s| s.into == Some(at)) {
            let own = line.starts[at];
            let dock = line.dock(chain, at, side.before, true)[0] - own;
            let least = line.end(side.steps.end - 1) + GAP / 2.0 - dock;
            line.starts[at] = own.max(least);
        }
        for side in chain.sides.iter().filter(|s| s.from == at) {
            for step in side.steps.clone() {
                line.starts[step] = if step == side.steps.start {
                    let via = chain.steps[step].via.as_ref();
                    let text = via.map(|via| pen.measure(&short(via, 24), Type::Small));
                    let text = text.map_or(0.0, |s| line.turned(s)[0] + AROUND);
                    // Not before the end of the step that it leaves.
                    let dock = line.dock(chain, at, side.before, false)[0];
                    (dock + (GAP * loose(pen)).max(text)).max(line.end(at))
                } else {
                    after(&line, step - 1, step)
                };
            }
        }
    }
    lanes(chain, &mut line, LANE * loose(pen));
    let mut leads = Vec::new();
    let mut follow = |line: &Line, before: usize, at: usize| {
        let step = &chain.steps[at];
        let (_, arrow) = between(chain.steps[before].shape, step, step.shape, down, pen);
        if arrow {
            let y = line.lanes[at];
            let points = [[line.end(before), y], [line.starts[at], y]];
            leads.push(line.lead(&points, at, Some(0)));
        }
    };
    for at in 1..chain.trunk {
        follow(&line, at - 1, at);
    }
    for side in &chain.sides {
        for at in side.steps.start + 1..side.steps.end {
            follow(&line, at - 1, at);
        }
    }
    for side in &chain.sides {
        let sign = if side.before { -1.0 } else { 1.0 };
        let (first, last) = (side.steps.start, side.steps.end - 1);
        let ([x, edge], y) = (
            line.dock(chain, side.from, side.before, false),
            line.lanes[first],
        );
        let points = [[x, sign * edge], [x, y], [line.starts[first], y]];
        leads.push(line.lead(&points, first, Some(1)));
        if let Some(into) = side.into {
            let [x, edge] = line.dock(chain, into, side.before, true);
            let points = [[line.end(last), y], [x, y], [x, sign * edge]];
            leads.push(line.lead(&points, into, None));
        }
    }
    let heading = if down { Heading::Down } else { Heading::Right };
    let firsts: Vec<usize> = chain.sides.iter().map(|s| s.steps.start).collect();
    let steps = words.into_iter().enumerate().map(|(at, words)| Placed {
        rect: line.rect(at),
        heading,
        shape: chain.steps[at].shape,
        flat: at == 0 || firsts.contains(&at) || chain.steps[at - 1].shape != StepShape::Signal,
        words,
    });
    Places {
        steps: steps.collect(),
        leads,
    }
}

/// Gives all steps the same size on one axis, so that they stand on one line. Diamonds and wide arrows
/// may stand out, and do not make the others larger.
fn even(chain: &Chain, sizes: &mut [[f32; 2]], axis: usize) {
    let free = |at: usize| matches!(chain.steps[at].shape, StepShape::Diamond | StepShape::Arrow);
    let plain = (0..sizes.len()).filter(|at| !free(*at));
    let most = plain.map(|at| sizes[at][axis]).fold(0.0, f32::max);
    for (at, size) in sizes.iter_mut().enumerate() {
        if !free(at) {
            size[axis] = most;
        }
    }
}

/// Puts each branch on the nearest free lane of its side, the short ones first, so that a long one
/// runs around them.
fn lanes(chain: &Chain, line: &mut Line, gap: f32) {
    let reach = |line: &Line, side: &Side| {
        let last = line.end(side.steps.end - 1);
        let end = side.into.map_or(last, |into| line.middle(into).max(last));
        [line.middle(side.from), end]
    };
    let wide = |line: &Line, steps: std::ops::Range<usize>| {
        steps.map(|at| line.sizes[at][1]).fold(0.0, f32::max)
    };
    let trunk = wide(line, 0..chain.trunk) / 2.0;
    for before in [false, true] {
        let mut sides: Vec<_> = chain.sides.iter().filter(|s| s.before == before).collect();
        let long = |side: &Side| {
            let [from, to] = reach(line, side);
            to - from
        };
        sides.sort_by(|a, b| long(a).total_cmp(&long(b)));
        // What each lane holds, and how wide it is.
        let mut used: Vec<(Vec<[f32; 2]>, f32)> = Vec::new();
        let mut lane_of = Vec::new();
        for side in &sides {
            let own = reach(line, side);
            let high = wide(line, side.steps.clone());
            let free = |lane: &(Vec<[f32; 2]>, f32)| {
                let apart = |o: &[f32; 2]| o[1] + SEAM <= own[0] || own[1] + SEAM <= o[0];
                lane.0.iter().all(apart)
            };
            // Never within another branch that is shorter and on its way.
            let lane = used
                .iter()
                .rposition(|lane| !free(lane))
                .map_or(0, |at| at + 1);
            if lane == used.len() {
                used.push((Vec::new(), 0.0));
            }
            used[lane].0.push(own);
            used[lane].1 = used[lane].1.max(high);
            lane_of.push(lane);
        }
        let sign = if before { -1.0 } else { 1.0 };
        for (side, lane) in sides.iter().zip(lane_of) {
            let inner: f32 = used[..lane].iter().map(|l| l.1 + gap).sum();
            let at = trunk + gap + inner + used[lane].1 / 2.0;
            for step in side.steps.clone() {
                line.lanes[step] = sign * at;
            }
        }
    }
}

fn rows(chain: &Chain, count: usize, pen: &Sketch<'_>) -> Places {
    let words: Vec<_> = chain.steps.iter().map(|s| words(s, pen)).collect();
    let sized = chain.steps.iter().zip(&words);
    let mut sizes: Vec<_> = sized.map(|(s, w)| size(s, s.shape, w, false)).collect();
    even(chain, &mut sizes, 0);
    even(chain, &mut sizes, 1);
    let most = |axis: usize| sizes.iter().map(|s| s[axis]).fold(0.0, f32::max);
    let cell = [most(0), most(1)];
    let row = |at: usize| at / count;
    // The same room between all columns, as much as the widest pair needs.
    let pairs = (1..chain.steps.len()).filter(|at| at % count > 0);
    let pairs = pairs.map(|at| {
        let step = &chain.steps[at];
        between(chain.steps[at - 1].shape, step, step.shape, false, pen).0
    });
    let room = pairs.fold(f32::NEG_INFINITY, f32::max);
    let room = if room.is_finite() { room } else { GAP };
    let columns = count.min(chain.steps.len());
    let place = |at: usize| {
        let column = if row(at).is_multiple_of(2) {
            at % count
        } else {
            columns - 1 - at % count
        };
        let [w, h] = sizes[at];
        [
            column as f32 * (cell[0] + room) + (cell[0] - w) / 2.0,
            row(at) as f32 * (cell[1] + GAP * loose(pen)) + (cell[1] - h) / 2.0,
            w,
            h,
        ]
    };
    let mut leads = Vec::new();
    for at in 1..chain.steps.len() {
        let (a, b) = (place(at - 1), place(at));
        let points = if row(at) != row(at - 1) {
            vec![[middle(a)[0], a[1] + a[3]], [middle(b)[0], b[1]]]
        } else {
            let step = &chain.steps[at];
            if !between(chain.steps[at - 1].shape, step, step.shape, false, pen).1 {
                continue;
            }
            let y = middle(a)[1];
            if row(at).is_multiple_of(2) {
                vec![[a[0] + a[2], y], [b[0], y]]
            } else {
                vec![[a[0], y], [b[0] + b[2], y]]
            }
        };
        leads.push(Lead {
            words: Some([points[0], points[1]]),
            points,
            to: at,
            round: false,
        });
    }
    let steps = words.into_iter().enumerate().map(|(at, words)| Placed {
        rect: place(at),
        heading: if row(at).is_multiple_of(2) {
            Heading::Right
        } else {
            Heading::Left
        },
        shape: chain.steps[at].shape,
        flat: at % count == 0 || chain.steps[at - 1].shape != StepShape::Signal,
        words,
    });
    Places {
        steps: steps.collect(),
        leads,
    }
}

fn circle(chain: &Chain, pen: &Sketch<'_>) -> Places {
    let count = chain.steps.len();
    let shape = |step: &ChainStep| match step.shape {
        StepShape::Signal | StepShape::Arrow => StepShape::Box,
        shape => shape,
    };
    let words: Vec<_> = chain.steps.iter().map(|s| words(s, pen)).collect();
    let sized = chain.steps.iter().zip(&words);
    let mut sizes: Vec<_> = sized.map(|(s, w)| size(s, shape(s), w, false)).collect();
    even(chain, &mut sizes, 0);
    even(chain, &mut sizes, 1);
    let angle = |at: usize| 90.0 - 360.0 * at as f32 / count as f32;
    let spot = |radius: f32, degrees: f32| {
        let turn = degrees.to_radians();
        [radius * turn.cos(), -radius * turn.sin()]
    };
    let rect = |radius: f32, at: usize| {
        let ([x, y], [w, h]) = (spot(radius, angle(at)), sizes[at]);
        [x - w / 2.0, y - h / 2.0, w, h]
    };
    // As small as leaves an arrow between each two neighbours, and some room between all others.
    let mut radius = 40.0;
    let far = |radius: f32, at: usize, step: usize| {
        let (a, b) = (rect(radius, at), rect(radius, (at + step) % count));
        let gap = |i: usize| (a[i].max(b[i]) - (a[i] + a[i + 2]).min(b[i] + b[i + 2])).max(0.0);
        gap(0).hypot(gap(1))
    };
    let apart = |radius: f32| {
        (0..count).all(|at| {
            let next = count < 2 || far(radius, at, 1) >= GAP * 0.8;
            next && (2..=count / 2).all(|step| far(radius, at, step) >= GAP * 0.8)
        })
    };
    while !apart(radius) && radius < 100_000.0 {
        radius *= 1.04;
    }
    let mut leads = Vec::new();
    for at in 0..if count > 1 { count } else { 0 } {
        let next = (at + 1) % count;
        let (from, to) = (angle(at), angle(at) - 360.0 / count as f32);
        let way = arc([0.0, 0.0], [radius; 2], from, to);
        let out = |rect: [f32; 4], [x, y]: [f32; 2]| {
            x < rect[0] || y < rect[1] || x > rect[0] + rect[2] || y > rect[1] + rect[3]
        };
        let (a, b) = (rect(radius, at), rect(radius, next));
        // From where the circle leaves the one to where it meets the other, to a hair's breadth.
        let find = |rect: [f32; 4], mut inside: f32, mut outside: f32| {
            for _ in 0..20 {
                let half = f32::midpoint(inside, outside);
                if out(rect, spot(radius, half)) {
                    outside = half;
                } else {
                    inside = half;
                }
            }
            outside
        };
        let half = f32::midpoint(from, to);
        let points = if way.len() > 2 {
            arc(
                [0.0, 0.0],
                [radius; 2],
                find(a, from, half),
                find(b, to, half),
            )
        } else {
            way
        };
        let middle = points.len() / 2;
        leads.push(Lead {
            words: Some([points[middle.saturating_sub(1)], points[middle]]),
            points,
            to: next,
            round: true,
        });
    }
    let steps = words.into_iter().enumerate().map(|(at, words)| Placed {
        rect: rect(radius, at),
        heading: Heading::Right,
        shape: shape(&chain.steps[at]),
        flat: true,
        words,
    });
    Places {
        steps: steps.collect(),
        leads,
    }
}
