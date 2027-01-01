//! Where the objects of a commutative diagram stand, how its arrows run, and where their labels find
//! room.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::super::grip::Lane;
use super::super::lines::{arc, bow, middle, part_way};
use super::super::links::{Form, Link, Node, Ways, dense, over};
use super::super::sketch::{
    Anchor, Area, Dash, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight,
};
use super::super::texts::Texts;
use super::{
    CommutativeDiagram, DiagramArrow, Head, LabelSide, Look, MOST_COLUMNS, Start, Universal,
};

/// The part of the way between two columns or rows in which an object moves.
const STEP: f32 = 0.5;
/// How far apart two arrows between the same objects are.
const PAIR: f32 = 10.0;
/// Half the distance between the two lines of an equality.
const TWIN: f32 = 1.75;
/// How far the second head of an arrow is behind the first one, and how much of the line it takes.
const SECOND: [f32; 2] = [8.0, 12.0];
/// The radius of a hook, and how long and half as wide the tail of an arrow is.
const HOOK: f32 = 3.5;
const TAIL: [f32; 2] = [5.0, 4.0];
/// The same for the head of a double arrow, which is wider than both of its lines.
const WIDE_HEAD: [f32; 2] = [6.0, 5.5];
/// The room between an arrow and one that begins or ends at its middle.
const BETWEEN: f32 = 9.0;
/// Half as wide as the gap in a line that another one crosses.
const GAP: f32 = 5.0;
/// How long the sides of the mark of a pullback are, and how far to the side of its object it is.
const CORNER: [f32; 2] = [8.0, 19.0];
/// The angles in which an arrow without a bend of its own goes around an object in its way.
const AROUND: [f32; 6] = [25.0, -25.0, 40.0, -40.0, 55.0, -55.0];
/// How far a label is from its arrow: more beside it, and at least so far; and from a double arrow.
const BESIDE: [f32; 2] = [2.0, 4.0];
const DOUBLE: f32 = 6.0;
/// How near such an arrow may come to an object.
const CLEAR: f32 = 3.0;
/// Where along its line a label may stand, the best place first.
const ALONG: [f32; 7] = [0.5, 0.42, 0.58, 0.32, 0.68, 0.22, 0.78];
/// Up to so many arrows each label looks for a free place.
const MOST_LOOKS: usize = 200;
/// The sign of an isomorphism.
const SAME: &str = "≅";

type Point = [f32; 2];
type Rect = [f32; 4];

/// The unit vector from one point to another.
fn toward(from: Point, to: Point) -> Point {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let long = dx.hypot(dy).max(f32::EPSILON);
    [dx / long, dy / long]
}

/// To the left of a direction as one walks along it; y grows downwards.
fn left([dx, dy]: Point) -> Point {
    [dy, -dx]
}

fn plus(at: Point, way: Point, by: f32) -> Point {
    [at[0] + way[0] * by, at[1] + way[1] * by]
}

fn turned([dx, dy]: Point, degrees: f32) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    // To the left for a positive angle.
    [dx * cos + dy * sin, dy * cos - dx * sin]
}

/// Where a way that begins within a box leaves it.
fn leave(node: &Node, from: Point, way: Point) -> Point {
    let half = node.form.half();
    let far = [0, 1].map(|i| {
        let edge = node.at[i] + half[i].copysign(way[i]);
        if way[i].abs() <= 1.0e-4 {
            f32::INFINITY
        } else {
            ((edge - from[i]) / way[i]).max(0.0)
        }
    });
    plus(from, way, far[0].min(far[1]).min(1.0e5))
}

/// A line without its first and its last part, which are so long.
fn cut(line: &[Point], first: f32, last: f32) -> Vec<Point> {
    let long: f32 = line
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum();
    if first + last >= long {
        return Vec::new();
    }
    let mut out = vec![part_way(line, first / long).0];
    let mut gone = 0.0;
    for pair in line.windows(2) {
        gone += (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
        if gone > first && gone < long - last {
            out.push(pair[1]);
        }
    }
    out.push(part_way(line, 1.0 - last / long).0);
    out
}

/// A line beside another one, to its left.
fn beside(line: &[Point], by: f32) -> Vec<Point> {
    let last = line.len().saturating_sub(1);
    let at = |n: usize| {
        let way = toward(line[n.saturating_sub(1)], line[(n + 1).min(last)]);
        plus(line[n], left(way), by)
    };
    (0..line.len()).map(at).collect()
}

/// The first and the last direction of a line.
fn ends_of(line: &[Point]) -> [Point; 2] {
    match line {
        [first, second, .., before, last] => [toward(*first, *second), toward(*before, *last)],
        [first, last] => [toward(*first, *last); 2],
        _ => [[1.0, 0.0]; 2],
    }
}

/// An arrow of either kind with its line.
struct Track<'d> {
    line: Vec<Point>,
    label: &'d str,
    side: LabelSide,
    look: Look,
    followed: bool,
    /// On which side its label stands if nothing else says so: 1 for the left one, -1 for the right
    /// one, 0 for the outer one.
    outer: f32,
}

impl Track<'_> {
    fn tone(&self) -> Tone {
        if self.followed {
            Tone::Series(0)
        } else {
            Tone::Ink
        }
    }

    fn stroke(&self) -> Stroke {
        let weight = if self.followed {
            Weight::Data
        } else {
            Weight::Line
        };
        Stroke::new(self.tone(), weight)
    }

    fn draw(&self, pen: &mut Sketch<'_>) {
        let Track { line, look, .. } = self;
        let (Some(&start), Some(&end)) = (line.first(), line.last()) else {
            return;
        };
        let [out, back] = ends_of(line);
        let stroke = self.stroke();
        if look.over {
            let inner = cut(line, 2.0 * GAP, 2.0 * GAP);
            let mut band = beside(&inner, GAP);
            band.extend(beside(&inner, -GAP).into_iter().rev());
            pen.shape(band, Paint::full(Tone::Ground));
        }
        if look.double {
            let headed = look.head != Head::None;
            // The lines end within the head, where they meet its sides.
            let inner = if headed {
                cut(line, 0.0, WIDE_HEAD[0] * TWIN / WIDE_HEAD[1] + 0.5)
            } else {
                line.clone()
            };
            for by in [TWIN, -TWIN] {
                pen.line(beside(&inner, by), stroke.dash(look.dash));
            }
            if headed {
                pen.line(chevron(end, back, WIDE_HEAD), stroke);
            }
            return;
        }
        let mut own = line.clone();
        let mut drawn = stroke.dash(look.dash);
        match look.start {
            Start::Plain => {}
            Start::Bar => drawn = drawn.tail(Tip::Bar),
            Start::Tail => {
                own = cut(line, TAIL[0], 0.0);
                pen.line(chevron(plus(start, out, TAIL[0]), out, TAIL), stroke);
            }
            Start::Hook => {
                own = cut(line, HOOK, 0.0);
                // The hook opens upwards, or to the left on a way straight up or down.
                let mut side = left(out);
                if side[1] > 0.01 || (side[1].abs() <= 0.01 && side[0] > 0.0) {
                    side = [-side[0], -side[1]];
                }
                let middle = plus(plus(start, out, HOOK), side, HOOK);
                let half = arc([0.0, 0.0], [HOOK; 2], 90.0, 270.0);
                let place = |[x, y]: Point| plus(plus(middle, out, x), side, -y);
                pen.line(half.into_iter().map(place).collect::<Vec<_>>(), stroke);
            }
        }
        if look.head == Head::Two {
            let long = SECOND[0] + SECOND[1];
            let whole = cut(&own, 0.0, long);
            let tail = &own[own.len().saturating_sub(2)..];
            // On a very short line both heads would lie over its beginning.
            if !whole.is_empty() && tail.len() == 2 {
                let from = whole[whole.len() - 1];
                let mut stub = vec![from];
                stub.extend(cut(&own, 0.0, SECOND[0]).last());
                pen.line(stub, stroke.tip(Tip::Arrow));
            }
        }
        if look.head != Head::None {
            drawn = drawn.tip(Tip::Arrow);
        }
        pen.line(own, drawn);
    }
}

/// Two short lines that meet in a point, as `>` on a way to the right.
fn chevron(tip: Point, way: Point, [long, half]: [f32; 2]) -> Vec<Point> {
    let back = plus(tip, way, -long);
    vec![
        plus(back, left(way), half),
        tip,
        plus(back, left(way), -half),
    ]
}

/// What stands in the way of a label.
struct Room {
    boxes: Vec<Rect>,
    lines: Vec<(Rect, f32, Vec<Point>)>,
}

impl Room {
    /// A line that reaches `half` to both of its sides.
    fn add_line(&mut self, line: &[Point], half: f32) {
        let [x, y, w, h] = Area::Along(line.to_vec()).bounds();
        let around = [x - half, y - half, w + 2.0 * half, h + 2.0 * half];
        self.lines.push((around, half, dense(line).collect()));
    }

    /// How much a label would cover: lying on a text is worse than touching a line.
    fn trouble(&self, rect: Rect, own: usize) -> usize {
        let covers = self.boxes.iter().filter(|other| over(rect, **other));
        let [x, y, w, h] = rect;
        let meets = |points: &[Point], half: f32| {
            let within = |p: &Point| {
                (x - half..x + w + half).contains(&p[0]) && (y - half..y + h + half).contains(&p[1])
            };
            points.iter().any(within)
        };
        let lines = self.lines.iter().enumerate();
        let crosses = lines.filter(|(at, (around, half, points))| {
            *at != own && over(rect, *around) && meets(points, *half)
        });
        10 * covers.count() + crosses.count()
    }
}

/// Whether two boxes share a place.
fn touch(a: Rect, b: Rect) -> bool {
    [0, 1]
        .iter()
        .all(|i| a[*i] <= b[*i] + b[i + 2] && b[*i] <= a[*i] + a[i + 2])
}

/// Whether the straight way between two points comes into a box.
pub(super) fn runs_into(from: Point, to: Point, rect: Rect) -> bool {
    // The part of the way that is within both strips whose common part is the box.
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for i in [0, 1] {
        let (low, high) = (rect[i] - from[i], rect[i] + rect[i + 2] - from[i]);
        let way = to[i] - from[i];
        if way.abs() < 1e-6 {
            if low > 0.0 || high < 0.0 {
                return false;
            }
        } else {
            let (a, b) = (low / way, high / way);
            first = first.max(a.min(b));
            last = last.min(a.max(b));
        }
    }
    first <= last
}

impl CommutativeDiagram {
    /// The objects with their places, as boxes with room around their names.
    fn nodes(&self, texts: Texts, baseline: f32, pen: &mut Sketch<'_>) -> Vec<Node> {
        let space = pen.spacing();
        let forms = self.objects.iter().map(|object| {
            let [w, above, below] = texts.measure(&object.name, Type::Label, pen);
            let high = (above - baseline).max(below + baseline);
            [w / 2.0 + space.related, high + space.control / 2.0]
        });
        let forms: Vec<[f32; 2]> = forms.collect();
        let last = |i: usize| {
            self.objects
                .iter()
                .map(|o| o.place[i].ceil() as usize)
                .max()
        };
        let lines = [0, 1].map(|i| {
            let count = last(i).map_or(0, |n| n + 1);
            let mut half = vec![0.0_f32; count];
            for (object, form) in self.objects.iter().zip(&forms) {
                if object.place[i].fract() == 0.0 {
                    let at = object.place[i] as usize;
                    half[at] = half[at].max(form[i]);
                }
            }
            let mut gap = vec![space.section; count];
            if i == 0 {
                self.widen(&mut gap, texts, pen);
            }
            let mut at = 0.0;
            let mut out = Vec::with_capacity(count);
            for n in 0..count {
                if n > 0 {
                    at += half[n - 1] + gap[n - 1] + half[n];
                }
                out.push(at);
            }
            // The next one would stand so far away as long as nothing stands on it.
            (out, half.last().unwrap_or(&0.0) + space.section)
        });
        let place = |object: &super::DiagramObject| {
            [0, 1].map(|i| {
                let (low, high) = (object.place[i].floor(), object.place[i].ceil());
                let (a, b) = (lines[i].0[low as usize], lines[i].0[high as usize]);
                a + (b - a) * object.place[i].fract()
            })
        };
        let lanes = lines.clone().map(|(at, gap)| Lane {
            at,
            first: 0.0,
            gap,
            step: STEP,
            range: [0.0, MOST_COLUMNS],
        });
        let lanes = Arc::new(lanes);
        for object in &self.objects {
            pen.movable_between(&object.id, object.place, &lanes);
        }
        let nodes = self.objects.iter().zip(&forms);
        nodes
            .map(|(object, form)| Node {
                at: place(object),
                form: Form::Rect(*form),
            })
            .collect()
    }

    /// Makes room between two columns for the labels of the arrows that lead from one to the other.
    fn widen(&self, gap: &mut [f32], texts: Texts, pen: &Sketch<'_>) {
        for (arrow, ends) in &self.arrows {
            let [a, b] = ends.map(|at| self.objects[at].place);
            let (low, high) = (a[0].min(b[0]), a[0].max(b[0]));
            let level = (a[1] - b[1]).abs() < 0.5;
            let at = low.floor() as usize;
            if level && high - low <= 1.0 && high > low && at < gap.len() {
                let [w, ..] = texts.measure(&arrow.label, Type::Small, pen);
                gap[at] = gap[at].max(w + pen.spacing().group * 1.5);
            }
        }
    }

    /// The lines of the arrows between objects, and the side on which their labels stand.
    fn tracks(&self, nodes: &[Node], texts: Texts, pen: &Sketch<'_>) -> Vec<Track<'_>> {
        let mut groups: BTreeMap<[usize; 2], Vec<usize>> = BTreeMap::new();
        for (at, (arrow, [from, to])) in self.arrows.iter().enumerate() {
            if arrow.bend.is_none() && from != to {
                let ends = [*from.min(to), *from.max(to)];
                groups.entry(ends).or_default().push(at);
            }
        }
        // How far an arrow is moved to the left of the way from the first object to the second.
        let mut shifts = vec![0.0; self.arrows.len()];
        for group in groups.values() {
            let labels = group.iter().map(|at| {
                let label = &self.arrows[*at].0.label;
                let [_, above, below] = texts.measure(label, Type::Small, pen);
                if label.is_empty() { 0.0 } else { above + below }
            });
            // The labels of those in the middle stand between the lines.
            let high = labels.fold(0.0, f32::max);
            let pitch = if group.len() > 2 {
                PAIR.max(high + 6.0)
            } else {
                PAIR
            };
            let half = (group.len() - 1) as f32 / 2.0;
            for (n, at) in group.iter().enumerate() {
                shifts[*at] = (half - n as f32) * pitch;
            }
        }
        let mut ways = Ways::new(nodes);
        let mut tracks = Vec::with_capacity(self.arrows.len());
        for (at, (arrow, [from, to])) in self.arrows.iter().enumerate() {
            let forward = if from < to { 1.0 } else { -1.0 };
            let shift = shifts[at] * forward;
            let line = if from == to {
                Vec::new()
            } else {
                self.line([*from, *to], arrow.bend, shift, nodes)
            };
            if line.len() > 1 {
                let [out, back] = ends_of(&line);
                let degrees = |[dx, dy]: Point| (-dy).atan2(dx).to_degrees();
                ways.take(*from, degrees(out));
                ways.take(*to, degrees(back) + 180.0);
            }
            let bend = bend_of(&line);
            tracks.push(Track {
                line,
                label: &arrow.label,
                side: arrow.side,
                look: arrow.look,
                followed: self.way.contains(&at),
                outer: if shift == 0.0 { bend } else { shift.signum() },
            });
        }
        // An arrow from an object to itself takes the free side.
        for (track, (_, ends)) in tracks.iter_mut().zip(&self.arrows) {
            if ends[0] == ends[1] {
                let link = Link {
                    ends: *ends,
                    words: String::new(),
                    stroke: Stroke::default(),
                    tone: Tone::Ink,
                };
                track.line = ways.lead(&[link]).pop().unwrap_or_default();
                track.outer = 1.0;
            }
        }
        tracks
    }

    /// The line of an arrow from outline to outline.
    fn line(&self, ends: [usize; 2], bend: Option<f32>, shift: f32, nodes: &[Node]) -> Vec<Point> {
        let [a, b] = ends.map(|at| &nodes[at]);
        let way = toward(a.at, b.at);
        let made = |bend: f32| {
            let side = left(way);
            let start = leave(a, plus(a.at, side, shift), turned(way, bend));
            let back = turned([-way[0], -way[1]], -bend);
            let end = leave(b, plus(b.at, side, shift), back);
            // Two boxes that lie over each other leave no room for an arrow.
            let ahead = (end[0] - start[0]) * way[0] + (end[1] - start[1]) * way[1];
            if ahead <= 1.0 {
                Vec::new()
            } else {
                bow(start, end, bend)
            }
        };
        if let Some(bend) = bend {
            return made(bend.clamp(-80.0, 80.0));
        }
        let free = |line: &[Point]| {
            let whole = Area::Along(line.to_vec()).bounds();
            nodes.iter().enumerate().all(|(at, node)| {
                let Form::Rect(half) = node.form else {
                    return true;
                };
                let [w, h] = half.map(|v| v + CLEAR);
                let around = [node.at[0] - w, node.at[1] - h, 2.0 * w, 2.0 * h];
                ends.contains(&at)
                    || !touch(whole, around)
                    || !line
                        .windows(2)
                        .any(|pair| runs_into(pair[0], pair[1], around))
            })
        };
        let straight = made(0.0);
        if shift != 0.0 || free(&straight) {
            return straight;
        }
        AROUND
            .iter()
            .map(|bend| made(*bend))
            .find(|line| free(line))
            .unwrap_or(straight)
    }

    /// The marks of pullbacks and pushouts, beside their objects and between two of their arrows.
    fn corners(&self, nodes: &[Node], room: &mut Room, pen: &mut Sketch<'_>) {
        for (at, (object, node)) in self.objects.iter().zip(nodes).enumerate() {
            let Some(universal) = object.universal else {
                continue;
            };
            let others = self
                .arrows
                .iter()
                .filter_map(|(_, [from, to])| match universal {
                    Universal::Pullback if *from == at && *to != at => Some(*to),
                    Universal::Pushout if *to == at && *from != at => Some(*from),
                    _ => None,
                });
            // The square lies where both of its sides from here lead.
            let sum = others.fold([0.0; 2], |sum: Point, other| {
                plus(sum, toward(node.at, nodes[other].at), 1.0)
            });
            let side = sum.map(|v| 1.0_f32.copysign(v));
            let [arm, aside] = CORNER;
            let high = node.form.half()[1] + arm;
            let [x, y] = [node.at[0] + side[0] * aside, node.at[1] + side[1] * high];
            let mark = [[x - side[0] * arm, y], [x, y], [x, y - side[1] * arm]];
            room.boxes.push(Area::Along(mark.to_vec()).bounds());
            pen.line(mark, Stroke::new(Tone::Ink, Weight::Line));
        }
    }

    fn say_object(&self, at: usize, pen: &Sketch<'_>) -> String {
        let mut said = Vec::new();
        match self.objects[at].universal {
            Some(Universal::Pullback) => said.push(pen.words("pullback", &[])),
            Some(Universal::Pushout) => said.push(pen.words("pushout", &[])),
            None => {}
        }
        let own = self.arrows.iter().filter(|(_, [from, _])| *from == at);
        let before = said.len();
        said.extend(own.map(|(arrow, [_, to])| {
            let name = &self.objects[*to].name;
            if arrow.label.is_empty() {
                return pen.words("an arrow to {name}", &[("name", name)]);
            }
            pen.words(
                "{label} to {name}",
                &[("label", &arrow.label), ("name", name)],
            )
        }));
        if said.len() == before {
            said.push(pen.words("no arrow leaves it", &[]));
        }
        said.join("; ")
    }

    fn say_arrow(&self, at: usize, pen: &Sketch<'_>) -> String {
        let (arrow, ends) = &self.arrows[at];
        let [from, to] = ends.map(|at| self.objects[at].name.as_str());
        let mut said = vec![pen.words("{from} to {to}", &[("from", from), ("to", to)])];
        let look = arrow.look;
        for (is, word) in [
            (look.double, "equal"),
            (look.start == Start::Tail, "monomorphism"),
            (look.start == Start::Hook, "inclusion"),
            (look.start == Start::Bar, "maps an element"),
            (look.head == Head::Two, "epimorphism"),
            (look.same, "isomorphism"),
            (look.dash != Dash::Solid, "follows from the others"),
            (self.way.contains(&at), "on the shown way"),
        ] {
            if is {
                said.push(pen.words(word, &[]));
            }
        }
        said.join("; ")
    }

    fn parts(&self, nodes: &[Node], tracks: &[Track<'_>], pen: &mut Sketch<'_>) {
        for (at, (object, node)) in self.objects.iter().zip(nodes).enumerate() {
            let detail = self.say_object(at, pen);
            let name = object.name.clone();
            pen.part(&object.id, name, detail, node.form.area(node.at));
        }
        let ids = self.arrows.iter().map(|(arrow, _)| &arrow.id);
        let ids = ids.chain(self.cells.iter().map(|(cell, _)| &cell.id));
        for (at, (id, track)) in ids.zip(tracks).enumerate() {
            // An arrow without room is not drawn.
            if track.line.len() < 2 {
                continue;
            }
            let detail = match at.checked_sub(self.arrows.len()) {
                None => self.say_arrow(at, pen),
                Some(at) => {
                    let [from, to] = self.cells[at].1.map(|at| self.arrows[at].0.called());
                    pen.words("{from} to {to}", &[("from", from), ("to", to)])
                }
            };
            let name = if track.label.is_empty() {
                pen.words("arrow", &[])
            } else {
                track.label.to_owned()
            };
            pen.part(id, name, detail, Area::Along(track.line.clone()));
        }
    }
}

/// The side to which a line bends: 1 for its left, -1 for its right, 0 for none.
fn bend_of(line: &[Point]) -> f32 {
    let (Some(first), Some(last)) = (line.first(), line.last()) else {
        return 0.0;
    };
    let (at, _) = middle(line);
    let out = left(toward(*first, *last));
    let off = (at[0] - first[0]) * out[0] + (at[1] - first[1]) * out[1];
    if off.abs() > 1.0 { off.signum() } else { 0.0 }
}

/// The best place of a label, as the box it takes. The sign of an isomorphism is on the `other` side
/// if it can.
fn place(
    track: &Track<'_>,
    own: usize,
    size: Point,
    center: Point,
    room: &Room,
    other: bool,
) -> Rect {
    let (at, along) = middle(&track.line);
    let side = match track.side {
        LabelSide::Left => 1.0,
        LabelSide::Right => -1.0,
        _ if track.outer != 0.0 => track.outer,
        _ => {
            let out = left(along);
            let away = (at[0] - center[0]) * out[0] + (at[1] - center[1]) * out[1];
            // Through the middle it stands above, or to the right of a line straight up or down.
            let upper = out[1] < -0.01 || (out[1].abs() <= 0.01 && out[0] > 0.0);
            match away {
                _ if away.abs() > 4.0 => away.signum(),
                _ if upper => 1.0,
                _ => -1.0,
            }
        }
    };
    let sides: &[f32] = match (track.side, other) {
        (LabelSide::Left | LabelSide::Right, false) => &[1.0],
        (_, false) => &[1.0, -1.0],
        (_, true) => &[-1.0, 1.0],
    };
    let shares = if room.lines.len() <= MOST_LOOKS {
        &ALONG[..]
    } else {
        &ALONG[..1]
    };
    let mut best = (usize::MAX, [at[0], at[1], 0.0, 0.0]);
    // Its own side is better at every place than the other one.
    for (turn, share) in sides
        .iter()
        .flat_map(|t| shares.iter().map(move |s| (t, s)))
    {
        let (at, along) = part_way(&track.line, *share);
        let out = left(along).map(|v| v * side * turn);
        // The box of a text has room above and below its letters, but none beside them.
        let gap = if track.look.double { DOUBLE } else { BESIDE[1] };
        let at = plus(at, out, gap + BESIDE[0] * out[0].abs());
        let rect = Anchor::toward(out).rect(at, size, 0.0);
        let trouble = room.trouble(rect, own);
        if trouble < best.0 {
            best = (trouble, rect);
        }
        if trouble == 0 {
            break;
        }
    }
    best.1
}

/// The text of an arrow and the sign that both its ends are the same.
fn label(
    track: &Track<'_>,
    own: usize,
    texts: Texts,
    center: [f32; 2],
    room: &mut Room,
    pen: &mut Sketch<'_>,
) {
    if !track.label.is_empty() {
        let [w, above, below] = texts.measure(track.label, Type::Small, pen);
        let size = [w, above + below];
        let rect = if track.side == LabelSide::On {
            let rect = Anchor::Middle.rect(middle(&track.line).0, size, 0.0);
            let [x, y, w, h] = rect;
            let ground = [x - BESIDE[1], y, w + 2.0 * BESIDE[1], h];
            pen.rect(ground, 0.0, Paint::full(Tone::Ground));
            rect
        } else {
            place(track, own, size, center, room, false)
        };
        let at = [rect[0], rect[1] + size[1] / 2.0];
        let (words, tone) = (track.label, track.tone());
        texts.put(at, Anchor::Start, words, Type::Small, tone, pen);
        room.boxes.push(rect);
    }
    if track.look.same {
        let size = pen.measure(SAME, Type::Small);
        let rect = place(track, own, size, center, room, true);
        let at = [rect[0], rect[1] + size[1] / 2.0];
        pen.text(at, Anchor::Start, SAME, Type::Small, track.tone());
        room.boxes.push(rect);
    }
}

impl CommutativeDiagram {
    /// The line below the diagram.
    fn said(&self, pen: &Sketch<'_>) -> String {
        let values = [self.objects.len(), self.arrows.len() + self.cells.len()];
        let [objects, arrows] = values.map(|n| pen.number(n as f64, 0));
        let mut said = pen.words(
            "Objects: {objects}, arrows: {arrows}",
            &[("objects", &objects), ("arrows", &arrows)],
        );
        if !self.way.is_empty() {
            let names = self.way.iter().map(|at| &self.arrows[*at].0);
            let names = names
                .map(DiagramArrow::called)
                .collect::<Vec<_>>()
                .join(", ");
            said.push_str("; ");
            said.push_str(&pen.words("shown way: {names}", &[("names", &names)]));
        }
        said
    }
}

impl Picture for CommutativeDiagram {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let texts = Texts {
            formulas: self.formulas,
        };
        if self.formulas {
            pen.formulas_in_names();
        }
        // Arrows run at half the height of the letters of a plain line.
        let [_, above, below] = pen.measure_line("x", Type::Label);
        let baseline = (above - below) / 2.0;
        let nodes = self.nodes(texts, baseline, pen);
        let mut tracks = self.tracks(&nodes, texts, pen);
        for (cell, ends) in &self.cells {
            let [from, to] = ends.map(|at| &tracks[at]);
            let line = if from.line.len() > 1 && to.line.len() > 1 {
                let away = [from, to].map(|track| match track.side {
                    // The label has the place in the middle.
                    LabelSide::On => {
                        let [_, above, below] = texts.measure(track.label, Type::Small, pen);
                        BETWEEN.max((above + below) / 2.0)
                    }
                    _ => BETWEEN,
                });
                let ends = [middle(&from.line).0, middle(&to.line).0];
                cut(&ends, away[0], away[1])
            } else {
                Vec::new()
            };
            tracks.push(Track {
                line,
                label: &cell.label,
                side: cell.side,
                look: Look {
                    double: true,
                    ..Look::default()
                },
                followed: false,
                outer: 0.0,
            });
        }
        let mut room = Room {
            boxes: Vec::new(),
            lines: Vec::new(),
        };
        // What lies above others comes after them.
        for over in [false, true] {
            for track in tracks.iter().filter(|track| track.look.over == over) {
                track.draw(pen);
            }
        }
        for track in &tracks {
            let half = if track.look.double { WIDE_HEAD[1] } else { 1.0 };
            room.add_line(&track.line, half);
        }
        let mut whole: Option<Rect> = None;
        for (object, node) in self.objects.iter().zip(&nodes) {
            let on_way = self.way.iter().any(|at| {
                let [from, to] = self.arrows[*at].1;
                [from, to]
                    .iter()
                    .any(|at| self.objects[*at].id == object.id)
            });
            let tone = if on_way { Tone::Series(0) } else { Tone::Ink };
            let at = [node.at[0], node.at[1] + baseline];
            let rect = texts.on_line(at, &object.name, Type::Label, tone, pen);
            room.boxes.push(rect);
            let [x, y] = node.at;
            whole = Some(whole.map_or([x, y, x, y], |[a, b, c, d]| {
                [a.min(x), b.min(y), c.max(x), d.max(y)]
            }));
        }
        self.corners(&nodes, &mut room, pen);
        let [a, b, c, d] = whole.unwrap_or_default();
        let center = [(a + c) / 2.0, (b + d) / 2.0];
        for (own, track) in tracks.iter().enumerate() {
            if track.line.len() < 2 {
                continue;
            }
            label(track, own, texts, center, &mut room, pen);
        }
        self.parts(&nodes, &tracks, pen);
        pen.summarize(self.said(pen));
    }
}
