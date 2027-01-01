//! How a Feynman diagram is drawn: lines, vertices, names in free places and words for a voice.

use std::collections::BTreeMap;

use super::super::sketch::{Anchor, Area, Dash, Paint, Sketch, Stroke, Tip, Tone, Type, Weight};
use super::strokes::{COIL_HIGH, WAVE_HIGH, Way};
use super::{FeynmanDiagram, FeynmanLine, Particle, Role, VertexLook};
use crate::model::base::Id;

/// The part of a column or a row in which a point moves.
const MOVES: f32 = 0.1;
/// The length of an arrow on a line, its width and how deep its back is notched.
const ARROW: [f32; 3] = [11.0, 8.0, 3.5];
/// Half the distance of the two waves of a graviton.
const TWIN: f32 = 2.5;
/// Up to so many lines each name looks for a free place.
const MOST_NAMES: usize = 150;
/// The most points of one line that names keep clear of.
const MOST_LOOKS: f32 = 500.0;
/// Where along its line a name may stand, the best place first.
const ALONG: [f32; 7] = [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74];
/// The part of a line beside which the arrow of a momentum runs.
const MOMENTUM: [f32; 2] = [0.28, 0.72];

type At = [f32; 2];

/// A line with where it runs.
struct Lead {
    way: Way,
    /// Half its height, with its arrow.
    high: f32,
}

/// Points along the lines, each with the room around it, in squares, so that a name looks only at
/// those near to it.
#[derive(Default)]
struct Points {
    /// By the row and the column of a square.
    squares: BTreeMap<[i32; 2], Vec<(At, f32)>>,
    /// The widest room around a point.
    most: f32,
}

impl Points {
    /// The side of a square.
    const SIDE: f32 = 32.0;

    fn square(v: f32) -> i32 {
        (v / Points::SIDE).floor() as i32
    }

    fn extend(&mut self, points: impl IntoIterator<Item = (At, f32)>) {
        for (at, room) in points {
            self.most = self.most.max(room);
            let square = [at[1], at[0]].map(Points::square);
            self.squares.entry(square).or_default().push((at, room));
        }
    }

    /// How many points have less than their room to a box.
    fn near(&self, [x, y, w, h]: [f32; 4]) -> usize {
        let on = |(at, room): &&(At, f32)| {
            let far = |v: f32, low: f32, long: f32| (low - v).max(v - low - long).max(0.0);
            far(at[0], x, w).hypot(far(at[1], y, h)) < *room
        };
        let ends =
            |low: f32, long: f32| [low - self.most, low + long + self.most].map(Points::square);
        let ([left, right], [top, bottom]) = (ends(x, w), ends(y, h));
        let (first, last) = (
            self.squares.first_key_value(),
            self.squares.last_key_value(),
        );
        let (Some(([first, _], _)), Some(([last, _], _))) = (first, last) else {
            return 0;
        };
        let rows = top.max(*first)..=bottom.min(*last);
        let squares = rows.flat_map(|row| self.squares.range([row, left]..=[row, right.max(left)]));
        squares.flat_map(|(_, points)| points).filter(on).count()
    }
}

/// What texts keep clear of.
struct Taken {
    points: Points,
    rects: Vec<[f32; 4]>,
    look: bool,
}

impl Taken {
    /// How much a box lies on what is there.
    fn faults(&self, rect: [f32; 4]) -> f32 {
        if !self.look {
            return 0.0;
        }
        let [x, y, w, h] = rect;
        let over =
            |r: &&[f32; 4]| x < r[0] + r[2] && r[0] < x + w && y < r[1] + r[3] && r[1] < y + h;
        self.points.near(rect) as f32 + 20.0 * self.rects.iter().filter(over).count() as f32
    }

    /// The first of some places with the fewest faults.
    fn best(
        &self,
        places: impl IntoIterator<Item = (At, Anchor)>,
        size: At,
        gap: f32,
    ) -> Option<(At, Anchor)> {
        let mut best: Option<(f32, (At, Anchor))> = None;
        for (at, anchor) in places {
            let bad = self.faults(anchor.rect(at, size, gap));
            if best.is_none_or(|(least, _)| bad < least) {
                best = Some((bad, (at, anchor)));
            }
            if bad <= 0.0 {
                break;
            }
        }
        best.map(|(_, place)| place)
    }
}

/// Writes names, as formulas where the host wants them.
fn write(
    d: &FeynmanDiagram,
    pen: &mut Sketch<'_>,
    at: At,
    anchor: Anchor,
    words: &str,
) -> [f32; 4] {
    if d.formulas {
        pen.formula(at, anchor, words, Type::Label, Tone::Ink)
    } else {
        pen.text(at, anchor, words, Type::Label, Tone::Ink)
    }
}

fn size(d: &FeynmanDiagram, pen: &Sketch<'_>, words: &str) -> At {
    if d.formulas {
        let [wide, over, under] = pen.measure_formula(words, Type::Label);
        [wide, over + under]
    } else {
        pen.measure(words, Type::Label)
    }
}

/// How much of a line a vertex covers.
fn radius(d: &FeynmanDiagram, at: usize, pen: &Sketch<'_>) -> f32 {
    let space = pen.spacing();
    match (d.vertices[at].role, d.vertices[at].look) {
        (Role::Inner, VertexLook::Crossed) => space.related * 0.8,
        (Role::Inner, VertexLook::Blob) => space.node / 2.0,
        _ => 0.0,
    }
}

/// By how much each line bends: as the host says, and several between the same two points apart from
/// each other.
fn bends(d: &FeynmanDiagram, at: &[At]) -> Vec<f32> {
    let mut bends: Vec<_> = d.lines.iter().map(|l| l.bend.unwrap_or(0.0)).collect();
    let mut groups = BTreeMap::<[usize; 2], Vec<usize>>::new();
    for (n, [a, b]) in d.ends.iter().enumerate() {
        if d.lines[n].bend.is_none() && a != b {
            groups.entry([*a.min(b), *a.max(b)]).or_default().push(n);
        }
    }
    for group in groups.values().filter(|group| group.len() > 1) {
        let count = group.len();
        let matter: Vec<_> = group
            .iter()
            .copied()
            .filter(|n| d.lines[*n].particle.is_directed())
            .collect();
        let mut free: Vec<f32> = if count == 2 && matter.len() == 1 {
            vec![90.0, 0.0]
        } else {
            let step = 180.0 / (count as f32 - 1.0);
            (0..count).map(|n| 90.0 - step * n as f32).collect()
        };
        // Matter goes straight on, and what it gives off and takes back bends around it.
        let straight = free.iter().position(|b| b.abs() < 0.1);
        let mut own = Vec::new();
        if let (Some(middle), [one]) = (straight, matter.as_slice()) {
            own.push((*one, free.remove(middle)));
        }
        let rest = group.iter().filter(|n| own.is_empty() || matter != [**n]);
        let rest: Vec<_> = rest.copied().zip(free).collect();
        own.extend(rest);
        for (n, bend) in own {
            let [a, b] = d.ends[n].map(|n| at[n]);
            let right = (a[0], a[1]) < (b[0], b[1]);
            bends[n] = if right { bend } else { -bend };
        }
    }
    bends
}

/// The direction from a point that is farthest from its lines, in radians.
fn free_side(d: &FeynmanDiagram, at: &[At], own: usize) -> f32 {
    let others = d
        .ends
        .iter()
        .filter_map(|[a, b]| match (*a == own, *b == own) {
            (true, false) => Some(at[*b]),
            (false, true) => Some(at[*a]),
            _ => None,
        });
    let taken: Vec<_> = others
        .map(|p| (p[1] - at[own][1]).atan2(p[0] - at[own][0]))
        .collect();
    let apart = |a: f32, b: f32| (a - b).sin().atan2((a - b).cos()).abs();
    let room = |way: f32| taken.iter().map(|t| apart(way, *t)).fold(4.0, f32::min);
    // Up comes first, then the others in turn.
    let ways = (0..24).map(|n| (n as f32 * 15.0 - 90.0).to_radians());
    let mut best = (-1.0, 0.0);
    for way in ways {
        if room(way) > best.0 + 0.01 {
            best = (room(way), way);
        }
    }
    best.1
}

fn leads(d: &FeynmanDiagram, at: &[At], pen: &Sketch<'_>) -> Vec<Lead> {
    let bends = bends(d, at);
    let space = pen.spacing();
    let mut loops = vec![0_usize; at.len()];
    let ways = d.lines.iter().zip(&d.ends).zip(bends);
    ways.map(|((line, [a, b]), bend)| {
        let way = if a == b {
            // Several loops at one point lie around it.
            let turn = loops[*a] as f32 * 2.1;
            loops[*a] += 1;
            Way::around(at[*a], free_side(d, at, *a) + turn, space.section * 0.6)
        } else {
            Way::between(at[*a], at[*b], bend)
        };
        let (a, b) = (radius(d, *a, pen), radius(d, *b, pen));
        let high = match line.particle {
            Particle::Photon | Particle::Boson | Particle::Gaugino => WAVE_HIGH + 1.0,
            Particle::Graviton => WAVE_HIGH + TWIN + 1.0,
            Particle::Gluon | Particle::Gluino => COIL_HIGH + 2.5,
            Particle::Scalar | Particle::Plain => 1.0,
            _ => ARROW[1] / 2.0,
        };
        Lead {
            way: way.cut(a, b),
            high,
        }
    })
    .collect()
}

/// An arrow whose middle is after a length of the way.
fn arrow(way: &Way, far: f32, forward: bool, tone: Tone, pen: &mut Sketch<'_>) {
    let ([x, y], [dx, dy]) = way.at(far);
    let [dx, dy] = if forward { [dx, dy] } else { [-dx, -dy] };
    let [long, wide, notch] = ARROW;
    let at = |along: f32, side: f32| {
        let along = along - long / 2.0;
        [x + dx * along - dy * side, y + dy * along + dx * side]
    };
    let head = [
        at(long, 0.0),
        at(0.0, wide / 2.0),
        at(notch, 0.0),
        at(0.0, -wide / 2.0),
    ];
    pen.shape(head, Paint::full(tone));
}

fn draw_line(line: &FeynmanLine, way: &Way, pen: &mut Sketch<'_>) {
    let weight = if line.strong {
        Weight::Data
    } else {
        Weight::Outline
    };
    let stroke = Stroke::new(line.tone, weight);
    match line.particle {
        Particle::Fermion | Particle::Majorana | Particle::Plain => pen.line(way.points(), stroke),
        Particle::Scalar | Particle::ChargedScalar => {
            pen.line(way.points(), stroke.dash(Dash::Dashed));
        }
        Particle::Ghost => pen.line(way.points(), stroke.dash(Dash::Dotted)),
        Particle::Photon | Particle::Boson => pen.line(way.wave(0.0, 0.0), stroke),
        Particle::ChargedBoson => pen.line(way.wave(0.0, ARROW[0]), stroke),
        Particle::Graviton => {
            pen.line(way.wave(TWIN, 0.0), stroke);
            pen.line(way.wave(-TWIN, 0.0), stroke);
        }
        Particle::Gluon => pen.line(way.coil(), stroke),
        Particle::Gaugino => {
            pen.line(way.points(), stroke);
            pen.line(way.wave(0.0, 0.0), stroke);
        }
        Particle::Gluino => {
            pen.line(way.points(), stroke);
            pen.line(way.coil(), stroke);
        }
    }
    let half = way.long() / 2.0;
    if line.particle.is_directed() {
        arrow(way, half, true, line.tone, pen);
    } else if line.particle == Particle::Majorana {
        let apart = ARROW[0] * 0.75;
        arrow(way, half - apart, true, line.tone, pen);
        arrow(way, half + apart, false, line.tone, pen);
    }
}

fn draw_vertex(d: &FeynmanDiagram, n: usize, [x, y]: At, pen: &mut Sketch<'_>) {
    let vertex = &d.vertices[n];
    if vertex.role != Role::Inner {
        return;
    }
    let outline = Stroke::new(Tone::Ink, Weight::Outline);
    let dot = pen.spacing().control * 0.75;
    let r = radius(d, n, pen);
    match vertex.look {
        VertexLook::Bare => {}
        VertexLook::Dot => pen.circle([x, y], dot, Paint::full(Tone::Ink)),
        VertexLook::Square => {
            let rect = [x - dot, y - dot, 2.0 * dot, 2.0 * dot];
            pen.rect(rect, 0.0, Paint::full(Tone::Ink));
        }
        VertexLook::Crossed => {
            pen.circle([x, y], r, Paint::plain(outline));
            let arm = r * std::f32::consts::FRAC_1_SQRT_2;
            for [dx, dy] in [[arm, arm], [arm, -arm]] {
                pen.line([[x - dx, y - dy], [x + dx, y + dy]], outline);
            }
        }
        VertexLook::Blob => pen.circle([x, y], r, Paint::node(Tone::Ink).with(outline)),
    }
}

/// Where the name of an end stands: away from its line where the host gave the places, else beside
/// the diagram, so that the names of a side begin or end in one line.
fn outside(d: &FeynmanDiagram, n: usize, at: &[At]) -> (At, Anchor) {
    let given = d.vertices.iter().all(|v| v.place.is_some());
    let line = d.ends.iter().position(|ends| ends.contains(&n));
    // A slanted wave or coil reaches beyond its end.
    let more = line.map_or(0.0, |l| match d.lines[l].particle {
        Particle::Gluon | Particle::Gluino => COIL_HIGH,
        Particle::Graviton => WAVE_HIGH + TWIN,
        Particle::Photon | Particle::Boson | Particle::ChargedBoson | Particle::Gaugino => {
            WAVE_HIGH
        }
        _ => 0.0,
    });
    let line = line.map(|l| d.ends[l]);
    if let (true, Some([a, b])) = (given, line) {
        let other = at[if a == n { b } else { a }];
        let [dx, dy] = [at[n][0] - other[0], at[n][1] - other[1]];
        let share = more / dx.hypot(dy).max(1.0);
        let point = [at[n][0] + dx * share, at[n][1] + dy * share];
        return (point, Anchor::toward([dx, dy]));
    }
    if d.vertices[n].role == Role::Incoming {
        ([at[n][0] - more, at[n][1]], Anchor::Left)
    } else {
        ([at[n][0] + more, at[n][1]], Anchor::Right)
    }
}

/// The names of points and lines, and the momenta.
fn names(
    d: &FeynmanDiagram,
    at: &[At],
    leads: &[Lead],
    pen: &mut Sketch<'_>,
) -> Vec<Option<[f32; 4]>> {
    let gap = pen.spacing().control;
    let mut taken = Taken {
        points: Points::default(),
        rects: Vec::new(),
        look: d.lines.len() <= MOST_NAMES,
    };
    // Where no name looks for a place, nobody asks for the points.
    for lead in leads.iter().filter(|_| taken.look) {
        let count = (lead.way.long() / 4.0).ceil().clamp(1.0, MOST_LOOKS);
        let along = (0..=count as usize).map(|n| lead.way.long() * n as f32 / count);
        let points = along.map(|far| (lead.way.at(far).0, lead.high));
        taken.points.extend(points);
    }
    for (n, place) in at.iter().enumerate() {
        let room = radius(d, n, pen).max(gap);
        taken.points.extend([(*place, room)]);
    }
    let middle = center(at);
    let mut boxes = vec![None; at.len()];
    for (n, vertex) in d.vertices.iter().enumerate() {
        if vertex.role != Role::Inner && !vertex.name.is_empty() {
            let (point, anchor) = outside(d, n, at);
            let rect = write(d, pen, point, anchor, &vertex.name);
            taken.rects.push(rect);
            boxes[n] = Some(rect);
        }
    }
    for (line, lead) in d.lines.iter().zip(leads) {
        momentum(d, line, lead, middle, &mut taken, pen);
        if line.name.is_empty() {
            continue;
        }
        let places = beside(lead, lead.high, middle);
        if let Some((point, anchor)) = taken.best(places, size(d, pen, &line.name), gap) {
            let rect = write(d, pen, point, anchor, &line.name);
            taken.rects.push(rect);
        }
    }
    for (n, vertex) in d.vertices.iter().enumerate() {
        if vertex.role != Role::Inner || vertex.name.is_empty() {
            continue;
        }
        let first = free_side(d, at, n);
        let r = radius(d, n, pen).max(gap / 2.0);
        let ways = (0..8).map(|turn| first + turn as f32 * std::f32::consts::FRAC_PI_4);
        let places = ways.map(|way| {
            let (sin, cos) = way.sin_cos();
            (
                [at[n][0] + r * cos, at[n][1] + r * sin],
                Anchor::toward([cos, sin]),
            )
        });
        if let Some((point, anchor)) = taken.best(places, size(d, pen, &vertex.name), gap) {
            let rect = write(d, pen, point, anchor, &vertex.name);
            taken.rects.push(rect);
        }
    }
    boxes
}

/// The middle of the box around some points.
fn center(at: &[At]) -> At {
    [0, 1].map(|i| {
        let low = at.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min);
        let high = at.iter().map(|p| p[i]).fold(f32::NEG_INFINITY, f32::max);
        if low <= high { (low + high) / 2.0 } else { 0.0 }
    })
}

/// Where a name may stand beside a line, `high` from its middle: outside of a bend first, then away
/// from the middle of the diagram, else above a level line and to the right of a steep one.
fn beside(lead: &Lead, high: f32, center: At) -> Vec<(At, Anchor)> {
    /// Below this distance a side does not count as the outer one.
    const CLEARLY: f32 = 8.0;
    let way = &lead.way;
    let (middle, [dx, dy]) = way.at(way.long() / 2.0);
    let (a, b) = (way.at(0.0).0, way.at(way.long()).0);
    let left = [dy, -dx];
    let toward_left = |from: At| (middle[0] - from[0]) * left[0] + (middle[1] - from[1]) * left[1];
    let bulge = toward_left([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    let outward = [0, 1].map(|i| middle[i] - center[i])[usize::from(dx.abs() > dy.abs())];
    let first = if bulge.abs() > 2.0 {
        bulge > 0.0
    } else if outward.abs() > CLEARLY {
        // The side is told by the larger part of its direction.
        (left[usize::from(dx.abs() > dy.abs())] > 0.0) == (outward > 0.0)
    } else if dx.abs() < 0.3 {
        left[0] > 0.0
    } else {
        left[1] < 0.0
    };
    let sides = [first, !first];
    let place = |share: f32, on_left: bool| {
        let far = share * way.long();
        let sign = if on_left { 1.0 } else { -1.0 };
        let (_, [dx, dy]) = way.at(far);
        let toward = [dy * sign, -dx * sign];
        (way.beside(far, sign * high), Anchor::toward(toward))
    };
    let near = ALONG.iter().take(3);
    let near = near.flat_map(|s| sides.map(|side| place(*s, side)));
    let rest = ALONG.iter().skip(3);
    near.chain(rest.flat_map(|s| sides.map(|side| place(*s, side))))
        .collect()
}

/// The arrow of a momentum and its name, on the side of its line where more is free.
fn momentum(
    d: &FeynmanDiagram,
    line: &FeynmanLine,
    lead: &Lead,
    middle: At,
    taken: &mut Taken,
    pen: &mut Sketch<'_>,
) {
    let Some((name, forward)) = &line.momentum else {
        return;
    };
    let gap = pen.spacing().control;
    let away = lead.high + 1.5 * gap;
    let size = size(d, pen, name);
    // The best place of the name is taken last, so that the name of the line itself gets it.
    let mut sides = beside(lead, away, middle);
    sides.truncate(2);
    sides.reverse();
    let Some((at, anchor)) = taken.best(sides, size, gap) else {
        return;
    };
    let half = lead.way.long() / 2.0;
    let left = lead.way.beside(half, away);
    let side = if (left[0] - at[0]).hypot(left[1] - at[1]) < 1.0 {
        away
    } else {
        -away
    };
    let mut points = lead.way.along(MOMENTUM, side);
    if !forward {
        points.reverse();
    }
    taken.points.extend(points.iter().map(|p| (*p, gap)));
    pen.line(points, Stroke::new(line.tone, Weight::Line).tip(Tip::Arrow));
    taken.rects.push(write(d, pen, at, anchor, name));
}

/// What a voice says for the kind of a line.
fn kind(particle: Particle) -> &'static str {
    match particle {
        Particle::Fermion => "fermion from {from} to {to}",
        Particle::Majorana => "Majorana fermion between {from} and {to}",
        Particle::Photon => "photon between {from} and {to}",
        Particle::Boson => "boson between {from} and {to}",
        Particle::ChargedBoson => "charged boson from {from} to {to}",
        Particle::Gluon => "gluon between {from} and {to}",
        Particle::Scalar => "scalar between {from} and {to}",
        Particle::ChargedScalar => "charged scalar from {from} to {to}",
        Particle::Ghost => "ghost from {from} to {to}",
        Particle::Graviton => "graviton between {from} and {to}",
        Particle::Gaugino => "gaugino between {from} and {to}",
        Particle::Gluino => "gluino between {from} and {to}",
        Particle::Plain => "line between {from} and {to}",
    }
}

/// How the points are called: by their names, else by their number of their sort.
fn called(d: &FeynmanDiagram, pen: &Sketch<'_>) -> Vec<String> {
    let mut counts = [0_usize; 3];
    let one = |vertex: &super::FeynmanVertex| {
        let (sort, words) = match vertex.role {
            Role::Incoming => (0, "Incoming particle {number}"),
            Role::Inner => (1, "Vertex {number}"),
            Role::Outgoing => (2, "Outgoing particle {number}"),
        };
        counts[sort] += 1;
        if vertex.name.is_empty() {
            pen.words(words, &[("number", &counts[sort].to_string())])
        } else {
            vertex.name.clone()
        }
    };
    d.vertices.iter().map(one).collect()
}

fn parts(
    d: &FeynmanDiagram,
    at: &[At],
    leads: &[Lead],
    boxes: &[Option<[f32; 4]>],
    pen: &mut Sketch<'_>,
) {
    let names = called(d, pen);
    let reach = pen.spacing().related;
    // A line without a name is called as the particle at its end.
    let line_name = |n: usize, from: usize| {
        let line = &d.lines[n];
        if !line.name.is_empty() {
            return line.name.clone();
        }
        let [a, b] = d.ends[n];
        names[if a == from { b } else { a }].clone()
    };
    let mut told: Vec<(Id, String, String, Area)> = Vec::new();
    for role in [Role::Incoming, Role::Inner, Role::Outgoing] {
        for (n, vertex) in d.vertices.iter().enumerate() {
            if vertex.role != role {
                continue;
            }
            let own = d.ends.iter().enumerate();
            let own: Vec<_> = own
                .filter(|(_, e)| e.contains(&n))
                .map(|(l, _)| l)
                .collect();
            let detail = if role == Role::Inner {
                let lines: Vec<_> = own.iter().map(|l| line_name(*l, n)).collect();
                pen.words("joins {names}", &[("names", &lines.join(", "))])
            } else {
                let to = own.first().map(|l| {
                    let [a, b] = d.ends[*l];
                    names[if a == n { b } else { a }].as_str()
                });
                let words = if role == Role::Incoming {
                    "comes in, to {name}"
                } else {
                    "goes out, from {name}"
                };
                pen.words(words, &[("name", to.unwrap_or_default())])
            };
            let area = match boxes[n] {
                Some(rect) => Area::Rect(rect),
                None => Area::Disc(at[n], radius(d, n, pen).max(reach)),
            };
            told.push((vertex.id.clone(), names[n].clone(), detail, area));
        }
    }
    for (n, (line, lead)) in d.lines.iter().zip(leads).enumerate() {
        let [from, to] = d.ends[n].map(|at| names[at].as_str());
        let mut detail = pen.words(kind(line.particle), &[("from", from), ("to", to)]);
        if let Some((name, forward)) = &line.momentum {
            let to = if *forward { to } else { from };
            let said = pen.words("momentum {name} toward {to}", &[("name", name), ("to", to)]);
            detail = format!("{detail}; {said}");
        }
        let name = if line.name.is_empty() {
            let [a, b] = d.ends[n];
            let end = [a, b]
                .into_iter()
                .find(|at| d.vertices[*at].role != Role::Inner && !d.vertices[*at].name.is_empty());
            end.map_or_else(
                || pen.words("Line {number}", &[("number", &(n + 1).to_string())]),
                |at| names[at].clone(),
            )
        } else {
            line.name.clone()
        };
        let area = Area::Along(lead.way.points().to_vec());
        told.push((line.id.clone(), name, detail, area));
    }
    for (id, name, detail, area) in told {
        pen.part(&id, name, detail, area);
    }
}

pub(super) fn draw(d: &FeynmanDiagram, pen: &mut Sketch<'_>) {
    if d.formulas {
        pen.formulas_in_names();
    }
    let unit = pen.spacing().section * 2.0;
    let at: Vec<At> = d.places.iter().map(|p| p.map(|v| v * unit)).collect();
    let leads = leads(d, &at, pen);
    for (line, lead) in d.lines.iter().zip(&leads) {
        draw_line(line, &lead.way, pen);
    }
    for (n, place) in at.iter().enumerate() {
        pen.movable(&d.vertices[n].id, [unit; 2], MOVES);
        draw_vertex(d, n, *place, pen);
    }
    let boxes = names(d, &at, &leads, pen);
    parts(d, &at, &leads, &boxes, pen);
    let count = |role: Role| d.vertices.iter().filter(|v| v.role == role).count();
    let values = [
        ("incoming", count(Role::Incoming)),
        ("outgoing", count(Role::Outgoing)),
        ("vertices", count(Role::Inner)),
        ("loops", d.loops()),
    ]
    .map(|(name, value)| (name, value.to_string()));
    let values = values
        .each_ref()
        .map(|(name, value)| (*name, value.as_str()));
    let summary =
        "Incoming: {incoming}, outgoing: {outgoing}, vertices: {vertices}, loops: {loops}";
    pen.summarize(pen.words(summary, &values));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_near_a_box_are_those_of_all() {
        let place = |n: usize| [(n * 37 % 401) as f32 - 200.0, (n * 91 % 307) as f32 - 150.0];
        let all: Vec<(At, f32)> = (0..900).map(|n| (place(n), (n % 23) as f32)).collect();
        let mut points = Points::default();
        points.extend(all.iter().copied());
        for n in 0..200 {
            let [x, y] = place(n * 7 + 3);
            let rect @ [_, _, w, h] = [x, y, (n * 13 % 300) as f32, (n % 40) as f32];
            let near = |(at, room): &&(At, f32)| {
                let off = [at[0] - at[0].clamp(x, x + w), at[1] - at[1].clamp(y, y + h)];
                off[0].hypot(off[1]) < *room
            };
            assert_eq!(points.near(rect), all.iter().filter(near).count());
        }
        assert_eq!(Points::default().near([0.0; 4]), 0);
    }
}
