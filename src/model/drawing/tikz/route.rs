//! Paths: how lines and curves run from place to place, and the nodes that stand on them.

use super::bit::{Bit, Walk};
use super::calc::CM;
use super::draw::{Item, NodeItem, PathItem};
use super::place::{
    COORDINATE, Form, Frame, Point, Spot, angle, compass, minus, plus, polar, times,
};
use super::run::Machine;
use super::style::{Style, direction};
use super::words::Words;
use super::{Fault, SIZE, Work};
use crate::model::drawing::lines::{bezier, corners};
use crate::model::drawing::{Tip, Tone};

const PATH: &str = "This part of a path is not known here; the whole path was left out.";
const CORNERS: &str = "All corners of a path are alike here.";
const TURNED: &str = "Nodes are not turned here.";
const TEXT: &str = "Write the text of the node in braces, such as: {A}";
/// How far the leads of a curve reach, as a share of the way, as in TikZ.
const PULL: f64 = 0.3915;
/// How long the arrow to the first state is.
const INITIAL: f64 = 18.0 * SIZE;
/// Below this part of a direction, three degrees, a name beside a line or a node counts as straight above or beside it.
const STRAIGHT: f64 = 0.052;

/// A line without a gap.
#[derive(Clone, Debug)]
struct Sub {
    points: Vec<Point>,
    closed: bool,
    /// Whether it only has straight parts, whose corners can be rounded.
    straight: bool,
}

/// A path while it is read.
struct Route {
    style: Style,
    subs: Vec<Sub>,
    at: Spot,
    /// The node that was written last here, where edges begin.
    from: Option<Spot>,
    /// From where `+` counts.
    base: Point,
    start: Spot,
    /// The last part, on which nodes stand.
    part: Vec<Point>,
    first: Option<String>,
    last: Option<String>,
}

/// A node as it is written.
struct Raw {
    options: Vec<Bit>,
    name: Option<Bit>,
    at: Option<Point>,
    text: Option<Bit>,
    point: bool,
    /// Whether it is the label of another node.
    label: bool,
    /// The side that touches its place, for what the library puts beside a node.
    side: Option<Point>,
}

fn to_f32(at: Point) -> [f32; 2] {
    at.map(|v| v as f32)
}

fn to_f64(points: Vec<[f32; 2]>) -> Vec<Point> {
    points.into_iter().map(|p| p.map(f64::from)).collect()
}

fn near(a: Point, b: Point) -> bool {
    let [x, y] = minus(a, b);
    x.hypot(y) < 1e-3
}

/// A curve that two places pull.
fn curve(from: Point, lead: Point, trail: Point, to: Point) -> Vec<Point> {
    let [a, b, c, d] = [from, lead, trail, to].map(to_f32);
    to_f64(bezier(a, b, c, d))
}

/// The line from one place to another as the style leads it.
fn led(from: &Spot, to: &Spot, style: &Style) -> Vec<Point> {
    let lead = style.lead;
    let way = minus(to.at, from.at);
    let same = lead.ends == [None; 2];
    if same {
        return vec![from.border(way), to.border(times(way, -1.0))];
    }
    let base = if lead.relative { angle(way) } else { 0.0 };
    let out = polar(base + lead.ends[0].unwrap_or(45.0), 1.0);
    let back = polar(base + lead.ends[1].unwrap_or(135.0), 1.0);
    let (a, b) = (from.border(out), to.border(back));
    let far = minus(b, a);
    let far = far[0].hypot(far[1]);
    let pull = lead.looseness.map(|loose| {
        let pull = PULL * far * loose;
        if lead.looped {
            let loose = if loose == 1.0 { 8.0 } else { loose };
            (PULL * far * loose).max(0.5 * CM)
        } else {
            pull
        }
    });
    curve(
        a,
        plus(a, times(out, pull[0])),
        plus(b, times(back, pull[1])),
        b,
    )
}

/// The place after a share of a line, and the direction there.
fn along(points: &[Point], share: f64) -> (Point, Point) {
    let Some(last) = points.len().checked_sub(2) else {
        return (points.first().copied().unwrap_or_default(), [1.0, 0.0]);
    };
    let far = share * (last + 1) as f64;
    let at = (far as usize).min(last);
    let way = minus(points[at + 1], points[at]);
    let place = plus(points[at], times(way, far - at as f64));
    (place, way)
}

/// Part of an ellipse around `middle`, with where its two radii lead.
fn arc(middle: Point, [x, y]: [Point; 2], [from, to]: [f64; 2]) -> Vec<Point> {
    let count = ((to - from).abs() / 4.0).ceil().clamp(4.0, 360.0);
    let point = |step: usize| {
        let turn = from + (to - from) * step as f64 / count;
        let [a, b] = polar(turn, 1.0);
        plus(middle, plus(times(x, a), times(y, b)))
    };
    (0..=count as usize).map(point).collect()
}

/// A smooth line through points, with the usual tension of TikZ.
fn smooth(points: &[Point]) -> Vec<Point> {
    const TENSION: f64 = 0.152;
    let last = points.len().saturating_sub(1);
    let pull = |at: usize| {
        let way = minus(points[(at + 1).min(last)], points[at.saturating_sub(1)]);
        let inner = at > 0 && at < last;
        times(way, if inner { TENSION } else { 0.0 })
    };
    let mut out: Vec<Point> = points.first().copied().into_iter().collect();
    for at in 0..last {
        let (a, b) = (points[at], points[at + 1]);
        let part = curve(a, plus(a, pull(at)), minus(b, pull(at + 1)), b);
        out.extend(part.into_iter().skip(1));
    }
    out
}

impl Route {
    /// Goes on with a line; one that begins where the last one ended joins it.
    fn add(&mut self, points: Vec<Point>, straight: bool) {
        let joins = self.subs.last_mut().filter(|sub| {
            let end = sub.points.last().zip(points.first());
            !sub.closed && end.is_some_and(|(a, b)| near(*a, *b))
        });
        if let Some(sub) = joins {
            sub.points.extend(points.iter().copied().skip(1));
            sub.straight &= straight;
        } else {
            self.subs.push(Sub {
                points: points.clone(),
                closed: false,
                straight,
            });
        }
        self.part = points;
    }

    fn closed(&mut self, points: Vec<Point>, straight: bool) {
        self.part.clone_from(&points);
        self.subs.push(Sub {
            points,
            closed: true,
            straight,
        });
    }

    /// Goes to a place without a line.
    fn jump(&mut self, to: Spot) {
        self.part.clear();
        self.start = to.clone();
        self.arrive(to);
    }

    /// Lets the edges behind a node begin at its outline.
    fn begins_at(&mut self, (name, frame): (String, Frame)) {
        if frame.shape != Form::Point {
            let at = frame.at;
            self.from = Some(Spot {
                at,
                node: Some((name, frame)),
            });
        }
    }

    fn arrive(&mut self, to: Spot) {
        self.from = None;
        let name = to.node.as_ref().map(|(name, _)| name.clone());
        if self.subs.is_empty() {
            self.first.clone_from(&name);
        }
        self.last = name;
        self.at = to;
    }
}

impl Machine<'_> {
    fn points(&mut self, count: usize, at: &Bit) -> Result<(), Fault> {
        Work::take(&mut self.work.points, count, || at.place())
    }

    fn item(&mut self, item: Item, at: &Bit) -> Result<(), Fault> {
        Work::take(&mut self.work.items, 1, || at.place())?;
        self.items.push(item);
        Ok(())
    }

    /// Reads a path behind its command, without its `;`. `first` is `node` or `coordinate` for the
    /// commands of these names.
    pub(super) fn path(
        &mut self,
        bit: &Bit,
        mut style: Style,
        first: Option<&str>,
    ) -> Result<(), Fault> {
        self.apply_named(&mut style, "every path", 0)?;
        let origin = Spot::free(style.matrix.apply([0.0; 2]));
        let mut route = Route {
            base: origin.at,
            start: origin.clone(),
            at: origin,
            from: None,
            style,
            subs: Vec::new(),
            part: Vec::new(),
            first: None,
            last: None,
        };
        let mut walk = Walk::new(bit.clone());
        // Nodes stand above their path, so it comes before them when it is done.
        let place = self.items.len();
        if let Some(first) = first {
            let raw = self.raw(&mut walk, first == "coordinate", &route)?;
            let node = self.node(&raw, &route, bit, false)?;
            route.begins_at(node);
        }
        while let Some(next) = walk.peek() {
            self.work.spend(1, || bit.place())?;
            self.step(next, &mut walk, &mut route)?;
        }
        if let Some(item) = finished(route) {
            self.item(Item::Path(item), bit)?;
            self.items[place..].rotate_right(1);
        }
        Ok(())
    }

    fn step(&mut self, next: char, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        match next {
            '[' => {
                if let Some(options) = walk.group('[')? {
                    let rounded = route.style.rounded;
                    self.apply(&mut route.style, &options, 0)?;
                    if route.style.rounded != rounded && !route.subs.is_empty() {
                        route.style.rounded = rounded;
                        self.leave_out(Fault::new(options.place(), CORNERS))?;
                    }
                }
                return Ok(());
            }
            '(' | '+' => {
                let to = self.spot(walk, &mut route.base, &route.style)?;
                route.jump(to);
                return Ok(());
            }
            _ => {}
        }
        if walk.takes("--") {
            if walk.takes_word("plot") {
                return self.plot(walk, route, true);
            }
            return self.lead(walk, route, |from, to, _| {
                let way = minus(to.at, from.at);
                vec![from.border(way), to.border(times(way, -1.0))]
            });
        }
        for (sign, upright) in [("-|", false), ("|-", true)] {
            if walk.takes(sign) {
                return self.lead(walk, route, move |from, to, style| {
                    let (a, b) = (style.matrix.back(from.at), style.matrix.back(to.at));
                    let corner = if upright { [a[0], b[1]] } else { [b[0], a[1]] };
                    let corner = style.matrix.apply(corner);
                    let (out, back) = (minus(corner, from.at), minus(corner, to.at));
                    vec![from.border(out), corner, to.border(back)]
                });
            }
        }
        if walk.takes("..") {
            return self.controls(walk, route);
        }
        let word = walk.word().to_owned();
        let here = walk.here();
        walk.at += word.len();
        match word.as_str() {
            "node" | "coordinate" => {
                let raw = self.raw(walk, word == "coordinate", route)?;
                let bit = walk.bit.clone();
                let node = self.node(&raw, route, &bit, false)?;
                route.begins_at(node);
                Ok(())
            }
            "cycle" => {
                route.jump(route.start.clone());
                Ok(())
            }
            "to" => {
                let mut own = route.style.clone();
                if let Some(options) = walk.group('[')? {
                    self.apply(&mut own, &options, 0)?;
                }
                route.style.tips = own.tips;
                let outer = std::mem::replace(&mut route.style, own);
                self.lead(walk, route, led)?;
                self.quoted(route, walk)?;
                route.style = Style {
                    tips: route.style.tips,
                    ..outer
                };
                Ok(())
            }
            "edge" => self.edge(walk, route),
            "rectangle" => self.rectangle(walk, route),
            "circle" | "ellipse" => self.circle(walk, route),
            "arc" => self.arc(walk, route),
            "grid" => self.grid(walk, route),
            "plot" => self.plot(walk, route, false),
            _ => Err(Fault::new(here, PATH)),
        }
    }

    /// Reads nodes and then the place to which a line leads, and draws it.
    fn lead(
        &mut self,
        walk: &mut Walk,
        route: &mut Route,
        line: impl Fn(&Spot, &Spot, &Style) -> Vec<Point>,
    ) -> Result<(), Fault> {
        let nodes = self.raws(walk, route)?;
        let closes = walk.takes_word("cycle");
        let to = if closes {
            route.start.clone()
        } else if walk.takes("()") {
            // The same node again, as in a loop.
            route.at.clone()
        } else {
            self.spot(walk, &mut route.base, &route.style)?
        };
        let points = line(&route.at, &to, &route.style);
        self.points(points.len(), &walk.bit)?;
        let straight = points.len() <= 3;
        route.add(points, straight);
        if let Some(sub) = route.subs.last_mut().filter(|_| closes) {
            let ends = sub.points.first().zip(sub.points.last());
            if ends.is_some_and(|(a, b)| near(*a, *b)) && sub.points.len() > 2 {
                sub.closed = true;
                sub.points.pop();
            }
        }
        route.arrive(to);
        let bit = walk.bit.clone();
        for raw in &nodes {
            self.node(raw, route, &bit, true)?;
        }
        Ok(())
    }

    fn controls(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        if !walk.takes_word("controls") {
            return Err(walk.wrong("Write it as: .. controls (1,1) and (2,1) .. (3,0)"));
        }
        let from = route.at.at;
        // `+` counts from where the curve begins, and for the second place from where it ends.
        let a = self.spot(walk, &mut { from }, &route.style)?.at;
        let mut second = None;
        if walk.takes_word("and") {
            let beside = walk.peek() == Some('+');
            let b = self.spot(walk, &mut [0.0; 2], &route.style)?.at;
            second = Some((b, beside));
        }
        if !walk.takes("..") {
            return Err(walk.wrong("Write two dots and the place where the curve ends."));
        }
        self.lead(walk, route, |from, to, _| {
            let b = match second {
                Some((b, true)) => plus(to.at, b),
                Some((b, false)) => b,
                None => a,
            };
            let start = from.border(minus(a, from.at));
            let end = to.border(minus(b, to.at));
            curve(start, a, b, end)
        })
    }

    /// The names in quotes at a line, such as `"f"'`.
    fn quoted(&mut self, route: &mut Route, walk: &Walk) -> Result<(), Fault> {
        for quote in std::mem::take(&mut route.style.quotes) {
            let (text, rest) = quote_of(&quote)?;
            let mut options = vec![];
            let mut swap = false;
            if let Some(bit) = rest {
                let after = bit.text().trim_start();
                swap = after.starts_with('\'');
                let from = bit.text().len() - after.len() + usize::from(swap);
                options.push(bit.part(from..bit.text().len()).bare());
            }
            let raw = Raw {
                options,
                name: None,
                at: None,
                text: Some(text),
                point: false,
                label: false,
                side: None,
            };
            let outer = route.style.clone();
            let placed = raw.options.iter().any(|o| direction(o.text()).is_some());
            route.style.beside = !placed;
            route.style.swap ^= swap;
            (route.style.anchor, route.style.placing) = (None, None);
            self.node(&raw, route, &walk.bit, true)?;
            route.style = outer;
        }
        Ok(())
    }

    /// A line of its own from here to another place; the path stays where it is.
    fn edge(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        let mut style = route.style.for_edge();
        self.apply_named(&mut style, "every edge", 0)?;
        if let Some(options) = walk.group('[')? {
            self.apply(&mut style, &options, 0)?;
        }
        let at = route.from.clone().unwrap_or_else(|| route.at.clone());
        let mut own = Route {
            style,
            subs: Vec::new(),
            at: at.clone(),
            from: None,
            base: route.base,
            start: at.clone(),
            part: Vec::new(),
            first: at.node.as_ref().map(|(name, _)| name.clone()),
            last: None,
        };
        let place = self.items.len();
        self.lead(walk, &mut own, led)?;
        self.quoted(&mut own, walk)?;
        if let Some(item) = finished(own) {
            let bit = walk.bit.clone();
            self.item(Item::Path(item), &bit)?;
            self.items[place..].rotate_right(1);
        }
        Ok(())
    }

    fn rectangle(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        let nodes = self.raws(walk, route)?;
        let from = route.at.at;
        let to = self.spot(walk, &mut route.base, &route.style)?;
        let matrix = route.style.matrix;
        let (a, b) = (matrix.back(from), matrix.back(to.at));
        let corners = [a, [b[0], a[1]], b, [a[0], b[1]]].map(|p| matrix.apply(p));
        self.points(4, &walk.bit)?;
        route.closed(corners.to_vec(), true);
        // A node at a rectangle stands on the way between its two corners.
        route.part = vec![from, to.at];
        let bit = walk.bit.clone();
        for raw in &nodes {
            self.node(raw, route, &bit, true)?;
        }
        let part = std::mem::take(&mut route.part);
        route.jump(Spot::free(to.at));
        route.part = part;
        Ok(())
    }

    /// Two radii, from `(1cm)`, `(1 and 2)` or options.
    fn radii(&mut self, walk: &mut Walk, style: &mut Style) -> Result<(), Fault> {
        if let Some(options) = walk.group('[')? {
            self.apply(style, &options, 0)?;
        } else if let Some(size) = walk.group('(')? {
            style.radius = self.pair_along(&size, style, [0, 1])?;
        }
        Ok(())
    }

    /// The point that an option such as `at={(1,0)}` names.
    fn at_option(&mut self, own: &Bit, outer: &Style) -> Result<[f64; 2], Fault> {
        let text = own.text().trim();
        let inner = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
        let inner = inner.ok_or_else(|| Fault::new(own.place(), COORDINATE))?;
        let local = self.local(&own.trim().part(1..1 + inner.len()), outer)?;
        Ok(outer.matrix.apply(local))
    }

    fn circle(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        let mut style = route.style.clone();
        style.at = None;
        self.radii(walk, &mut style)?;
        let matrix = style.matrix;
        let mut points = arc([0.0; 2], style.radius, [0.0, 360.0]);
        points.pop();
        self.points(points.len(), &walk.bit)?;
        let middle = match style.at.take() {
            Some(own) => self.at_option(&own, &style)?,
            None => route.at.at,
        };
        let points = points.into_iter().map(|p| plus(middle, matrix.turn(p)));
        route.closed(points.collect(), false);
        route.part = vec![middle];
        Ok(())
    }

    fn arc(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        let mut style = route.style.clone();
        if walk.peek() == Some('(') {
            let inside = walk.group('(')?.ok_or_else(|| walk.wrong(PATH))?;
            let parts = inside.split(':');
            let [start, end, radius] = parts.as_slice() else {
                let words = "Write it as: arc (0:90:1)";
                return Err(Fault::new(inside.place(), words));
            };
            style.arc = [
                Some(self.number(&start.bare())?),
                Some(self.number(&end.bare())?),
                None,
            ];
            style.radius = self.pair_along(&radius.bare(), &style, [0, 1])?;
        } else {
            self.radii(walk, &mut style)?;
        }
        let [start, end, by] = style.arc;
        let start = start.or(end.zip(by).map(|(end, by)| end - by));
        let start = start.unwrap_or(0.0);
        let end = end.or(by.map(|by| start + by)).unwrap_or(start);
        let [x, y] = polar(start, 1.0);
        let [a, b] = style.radius;
        let middle = plus(times(a, -x), times(b, -y));
        let points = arc(middle, style.radius, [start, end]);
        self.points(points.len(), &walk.bit)?;
        let from = route.at.at;
        let points = points.into_iter();
        let points: Vec<_> = points.map(|p| plus(from, style.matrix.turn(p))).collect();
        let to = points.last().copied().unwrap_or(from);
        route.add(points, false);
        route.base = to;
        route.arrive(Spot::free(to));
        Ok(())
    }

    fn grid(&mut self, walk: &mut Walk, route: &mut Route) -> Result<(), Fault> {
        let mut style = route.style.clone();
        if let Some(options) = walk.group('[')? {
            self.apply(&mut style, &options, 0)?;
        }
        let from = route.at.at;
        let to = self.spot(walk, &mut route.base, &route.style)?;
        let (a, b) = (style.matrix.back(from), style.matrix.back(to.at));
        for axis in [0, 1] {
            let step = style.step[axis];
            let (low, high) = (a[axis].min(b[axis]), a[axis].max(b[axis]));
            // A line that lies on the edge still counts.
            let first = (low / step - 1e-6).ceil();
            let count = (high / step + 1e-6).floor() - first + 1.0;
            if step <= 0.0 || !count.is_finite() {
                return Err(Fault::new(walk.bit.place(), "The step has to be above 0."));
            }
            self.points((2.0 * count.max(0.0)) as usize, &walk.bit)?;
            for line in 0..count.max(0.0) as usize {
                let (mut start, mut end) = (a, b);
                start[axis] = (first + line as f64) * step;
                end[axis] = start[axis];
                let points = [start, end].map(|p| style.matrix.apply(p));
                route.subs.push(Sub {
                    points: points.to_vec(),
                    closed: false,
                    straight: true,
                });
            }
        }
        route.jump(Spot::free(to.at));
        Ok(())
    }

    fn plot(&mut self, walk: &mut Walk, route: &mut Route, joins: bool) -> Result<(), Fault> {
        let mut style = route.style.clone();
        if let Some(options) = walk.group('[')? {
            self.apply(&mut style, &options, 0)?;
        }
        let mut lines = vec![Vec::new()];
        if walk.takes_word("coordinates") {
            let all = walk.group('{')?.ok_or_else(|| walk.wrong(COORDINATE))?;
            let mut all = Walk::new(all);
            while all.peek().is_some() {
                let at = self.spot(&mut all, &mut [0.0; 2], &style)?.at;
                lines[0].push(at);
            }
        } else {
            let place = walk.group('(')?.ok_or_else(|| walk.wrong(PATH))?;
            let count = style.samples;
            for at in 0..count {
                let share = at as f64 / (count.max(2) - 1) as f64;
                let x = style.domain[0] + (style.domain[1] - style.domain[0]) * share;
                let value = (style.variable.clone(), format!("({x:.9})"));
                let values = [value].into_iter().collect();
                let own = place.filled(&values, &mut self.work)?;
                match self.local(&own, &style) {
                    Ok(at) => lines
                        .last_mut()
                        .into_iter()
                        .for_each(|line| line.push(style.matrix.apply(at))),
                    Err(fault) if fault.ends => return Err(fault),
                    // Where a function has no value, its line has a gap.
                    Err(_) if at > 0 => lines.push(Vec::new()),
                    Err(fault) if count == 1 => return Err(fault),
                    Err(_) => {}
                }
            }
            if lines.iter().all(Vec::is_empty) {
                let words = "This function has no value here.";
                return Err(Fault::new(place.place(), words));
            }
        }
        for (at, mut line) in lines.into_iter().enumerate() {
            if line.len() > 1 && style.smooth {
                // About as many points as the curves between them get.
                self.points(8 * line.len(), &walk.bit)?;
                line = smooth(&line);
            }
            self.points(line.len(), &walk.bit)?;
            let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
                continue;
            };
            if joins && at == 0 {
                let from = route.at.at;
                route.add(vec![from, first], true);
            }
            if !joins && at == 0 {
                route.start = Spot::free(first);
            }
            if line.len() > 1 {
                route.add(line, !style.smooth);
            }
            route.base = last;
            route.arrive(Spot::free(last));
        }
        Ok(())
    }

    fn raws(&mut self, walk: &mut Walk, route: &Route) -> Result<Vec<Raw>, Fault> {
        let mut out = Vec::new();
        loop {
            if walk.takes_word("node") {
                out.push(self.raw(walk, false, route)?);
            } else if walk.takes_word("coordinate") {
                out.push(self.raw(walk, true, route)?);
            } else {
                return Ok(out);
            }
        }
    }

    /// Reads a node behind its word.
    fn raw(&mut self, walk: &mut Walk, point: bool, route: &Route) -> Result<Raw, Fault> {
        let mut raw = Raw {
            options: Vec::new(),
            name: None,
            at: None,
            text: None,
            point,
            label: false,
            side: None,
        };
        loop {
            if let Some(options) = walk.group('[')? {
                raw.options.push(options);
            } else if walk.takes_word("at") {
                let at = self.spot(walk, &mut { route.base }, &route.style)?;
                raw.at = Some(at.at);
            } else if let Some(name) = name_of(walk, raw.name.is_some())? {
                raw.name = Some(name);
            } else if point {
                return Ok(raw);
            } else if let Some(text) = walk.group('{')? {
                raw.text = Some(text);
                return Ok(raw);
            } else {
                return Err(walk.wrong(TEXT));
            }
        }
    }

    /// Places a node and everything around it. `between` says that it stands on the last part of the
    /// path and not at its end.
    fn node(
        &mut self,
        raw: &Raw,
        route: &Route,
        bit: &Bit,
        between: bool,
    ) -> Result<(String, Frame), Fault> {
        self.deeper(bit, |own| own.placed_node(raw, route, bit, between))
    }

    fn placed_node(
        &mut self,
        raw: &Raw,
        route: &Route,
        bit: &Bit,
        between: bool,
    ) -> Result<(String, Frame), Fault> {
        let outer = &route.style;
        let mut style = outer.for_node();
        if raw.point {
            style.shape = Form::Point;
        } else {
            self.apply_named(&mut style, "every node", 0)?;
        }
        if raw.label {
            (style.draw, style.fill) = (None, None);
            self.apply_named(&mut style, "every label", 0)?;
        }
        for options in &raw.options {
            self.apply(&mut style, options, 0)?;
        }
        if style.shape != Form::Point {
            self.scaled(&mut style, raw, bit)?;
        }
        let text = raw.text.as_ref().filter(|_| style.shape != Form::Point);
        let mut lines = match text {
            Some(text) => self.lines(text, &mut style.font)?,
            None => Vec::new(),
        };
        if let Some(wide) = style.wide {
            lines = self.wrapped(&lines, wide, &style)?;
        }
        // Each line of a text is laid out on its own.
        let more = lines.len().saturating_sub(1);
        Work::take(&mut self.work.items, more, || bit.place())?;
        let half = self.size(&lines, &style);
        let mut frame = Frame {
            at: [0.0; 2],
            half,
            shape: style.shape,
        };
        let on = (!route.part.is_empty() && (between || style.share.is_some()))
            .then(|| along(&route.part, style.share.unwrap_or(0.5)));
        let mut way = style.anchor.or(raw.side);
        let mut at = on.map_or(route.at.at, |(at, _)| at);
        if let Some(own) = raw.at {
            at = own;
        } else if let Some(own) = &style.at {
            at = self.at_option(own, outer)?;
        }
        if let Some(placing) = &style.placing {
            let [up, side] = placing.far.unwrap_or(style.distance);
            let slant = placing.way[0] != 0.0 && placing.way[1] != 0.0;
            let mut by = [placing.way[0] * side, placing.way[1] * up];
            if style.turns {
                // The distance grows with its path too.
                by = outer.matrix.turn(by);
            }
            if let Some(of) = &placing.of {
                let beside = self.frame_of(of, outer)?;
                let middles = placing.middles || style.on_grid;
                if middles && slant && placing.far.is_none() && (placing.middles || !style.both) {
                    by = times(by, std::f64::consts::FRAC_1_SQRT_2);
                }
                at = if middles {
                    beside.at
                } else {
                    way = way.or(Some(times(placing.way, -1.0)));
                    beside.side(placing.way)
                };
            } else {
                way = way.or(Some(times(placing.way, -1.0)));
            }
            at = plus(at, by);
        } else if let (Some((_, run)), None, true) = (on, way, style.beside) {
            let long = run[0].hypot(run[1]).max(f64::MIN_POSITIVE);
            let turn = if style.swap { -1.0 } else { 1.0 };
            // The side of the node that touches the line is opposite to where it stands.
            let to = [run[1] / long * turn, -run[0] / long * turn];
            way = Some(to.map(|v| if v.abs() < STRAIGHT { 0.0 } else { v.signum() }));
        }
        let corner = frame.side(way.unwrap_or([0.0; 2]));
        frame.at = minus(plus(at, style.matrix.shift), corner);
        let name = raw.name.as_ref().or(style.name.as_ref());
        let name = name.map(|name| name.text().trim().to_owned());
        let name = name.unwrap_or_default();
        if !name.is_empty() {
            self.work.spend(name.len(), || bit.place())?;
            self.nodes.insert(name.clone(), frame);
        }
        let here = (name.clone(), frame);
        if style.shape == Form::Point {
            self.around(&style, outer, frame, bit)?;
            return Ok(here);
        }
        let drawn = shown(&style, frame, name, lines);
        self.item(Item::Node(drawn), bit)?;
        self.around(&style, outer, frame, bit)?;
        Ok(here)
    }

    /// Makes a node and its letters larger or smaller. Turned ones are only named.
    fn scaled(&mut self, style: &mut Style, raw: &Raw, bit: &Bit) -> Result<(), Fault> {
        let [[a, b], [c, d]] = style.matrix.axes;
        if b.abs() > 1e-6 || c.abs() > 1e-6 || a < 0.0 || d < 0.0 {
            let place = raw.options.first().unwrap_or(bit).place();
            self.leave_out(Fault::new(place, TURNED))?;
        }
        let by = [a.hypot(b), c.hypot(d)];
        if by[0] < 0.85 {
            style.font.shrink();
        } else if by[0] > 1.2 {
            style.font.grow();
        }
        for axis in [0, 1] {
            style.inner[axis] *= by[axis];
            style.least[axis] *= by[axis];
        }
        style.wide = style.wide.map(|wide| wide * by[0]);
        style.rounded *= by[0];
        Ok(())
    }

    /// The node or place beside which another one stands.
    fn frame_of(&mut self, of: &Bit, style: &Style) -> Result<Frame, Fault> {
        let of = of.bare();
        if let Some(frame) = self.nodes.get(of.text()) {
            return Ok(*frame);
        }
        let text = of.text();
        let inner = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
        let own = match inner {
            Some(inner) => of.part(1..1 + inner.len()),
            None => of.clone(),
        };
        let at = self.local(&own, style)?;
        Ok(Frame {
            at: style.matrix.apply(at),
            half: [0.0; 2],
            shape: Form::Point,
        })
    }

    /// The labels of a node, and the arrow to a first state.
    fn around(
        &mut self,
        style: &Style,
        outer: &Style,
        frame: Frame,
        bit: &Bit,
    ) -> Result<(), Fault> {
        if style.labels.is_empty() && style.quotes.is_empty() && style.initial.is_none() {
            return Ok(());
        }
        // What belongs to a node has the style of its path, not that of the node.
        let mut beside = outer.for_node();
        (beside.anchor, beside.placing) = (None, None);
        let mut labels = Vec::new();
        for label in &style.labels {
            let mut walk = Walk::new(label.clone());
            let options = walk.group('[')?;
            let rest = label.part(walk.at..label.text().len());
            let (way, text) = match rest.cut(":") {
                Some((way, text)) => (Some(way.trim()), text.bare()),
                None => (None, rest.bare()),
            };
            labels.push((options, way, text));
        }
        for quote in &style.quotes {
            let (text, rest) = quote_of(quote)?;
            labels.push((None, rest, text));
        }
        for (options, way, text) in labels {
            let place = way.as_ref().map(|way| way.text().trim());
            let named = place.and_then(|p| direction(p).or_else(|| compass(p)));
            let (at, side) = match (named, &way) {
                (Some(named), _) => (frame.side(named), named),
                (None, Some(way)) => {
                    let to = polar(self.number(way)?, 1.0);
                    let side = to.map(|v| if v.abs() < STRAIGHT { 0.0 } else { v.signum() });
                    (frame.border(to), side)
                }
                (None, None) => (frame.side([0.0, 1.0]), [0.0, 1.0]),
            };
            let own = beside.clone();
            let raw = Raw {
                options: options.into_iter().collect(),
                name: None,
                at: Some(at),
                text: Some(text),
                point: false,
                label: true,
                side: Some(times(side, -1.0)),
            };
            self.node(&raw, &still(own), bit, false)?;
        }
        if let Some(way) = style.initial {
            let end = frame.side(way);
            let mut far = times(way, INITIAL);
            if outer.turns {
                far = outer.matrix.turn(far);
            }
            let start = plus(end, far);
            let mut own = beside;
            own.draw = Some(None);
            own.tips = [Tip::None, Tip::Arrow];
            own.shorten = [0.0, SIZE];
            let mut route = still(own.clone());
            route.add(vec![start, end], true);
            if let Some(mut item) = finished(route) {
                item.help = true;
                self.item(Item::Path(item), bit)?;
            }
            let text = style.initial_text.clone();
            let raw = Raw {
                options: Vec::new(),
                name: None,
                at: Some(start),
                text: Some(text.unwrap_or_else(|| Bit::new("start".into()))),
                point: false,
                label: false,
                side: Some(times(way, -1.0)),
            };
            self.node(&raw, &still(own), bit, false)?;
        }
        Ok(())
    }

    /// The width of a line of text, and how far it reaches above and below its baseline.
    fn measured(&self, line: &Words, style: &Style) -> [f64; 3] {
        let size = (self.measure)(&line.text, style.font.style(), line.formula);
        size.map(f64::from)
    }

    /// Half the size of a node around its text.
    fn size(&self, lines: &[Words], style: &Style) -> Point {
        /// How much of the height of its line a text really takes, as TeX counts.
        const LETTERS: f64 = 0.75;
        if style.shape == Form::Point {
            return [0.0; 2];
        }
        let (mut w, mut h) = (0.0_f64, 0.0_f64);
        for (at, line) in lines.iter().enumerate() {
            let [wide, above, below] = self.measured(line, style);
            w = w.max(wide);
            let high = above + below;
            h += if at == 0 && !line.text.is_empty() {
                high * LETTERS
            } else if at == 0 {
                0.0
            } else {
                high
            };
        }
        let w = style.wide.unwrap_or(w);
        let half = [w / 2.0 + style.inner[0], h / 2.0 + style.inner[1]];
        let least = style.least.map(|v| v / 2.0);
        match style.shape {
            Form::Circle => {
                let radius = half[0].hypot(half[1]).max(least[0]).max(least[1]);
                [radius; 2]
            }
            Form::Ellipse => [0, 1].map(|i| (half[i] * std::f64::consts::SQRT_2).max(least[i])),
            Form::Diamond => [0, 1].map(|i| (half[0] + half[1]).max(least[i])),
            _ => [0, 1].map(|i| half[i].max(least[i])),
        }
    }

    /// The lines of a text within a width; a word that is longer stands alone.
    fn wrapped(&mut self, lines: &[Words], wide: f64, style: &Style) -> Result<Vec<Words>, Fault> {
        let mut out = Vec::new();
        for line in lines {
            let space = Words {
                text: "n n".into(),
                formula: false,
            };
            let pair = Words {
                text: "nn".into(),
                formula: false,
            };
            let gap = self.measured(&space, style)[0] - self.measured(&pair, style)[0];
            let mut own = Words {
                formula: line.formula,
                ..Words::default()
            };
            let mut long = 0.0;
            for word in line.words() {
                let next = self.measured(&word, style)[0];
                if !own.text.is_empty() && long + gap + next > wide {
                    let empty = Words {
                        formula: line.formula,
                        ..Words::default()
                    };
                    out.push(std::mem::replace(&mut own, empty));
                    long = 0.0;
                }
                if !own.text.is_empty() {
                    own.text.push(' ');
                    long += gap;
                }
                own.text.push_str(&word.text);
                long += next;
            }
            out.push(own);
        }
        Ok(out)
    }
}

/// A node as it is drawn.
fn shown(style: &Style, frame: Frame, name: String, mut lines: Vec<Words>) -> NodeItem {
    let seen = style.opacity.map(|v| v > 0.0);
    if !seen[0] {
        lines.clear();
    }
    NodeItem {
        frame,
        name,
        lines,
        font: style.font.style(),
        tone: style.text.unwrap_or(style.color).strong(),
        fill: style.fill.filter(|_| seen[1]).map(|own| style.ground(own)),
        outline: (style.draw.filter(|_| seen[0])).map(|own| PathItem::stroke(style, own)),
        rounded: style.rounded,
        double: style.double,
        // A text with a width begins at the left, as in TeX.
        align: style.align.unwrap_or(-i8::from(style.wide.is_some())),
        wide: style.wide,
    }
}

/// A path that stands at the origin, for what belongs to a node.
fn still(style: Style) -> Route {
    let origin = Spot::free([0.0; 2]);
    Route {
        style,
        subs: Vec::new(),
        at: origin.clone(),
        from: None,
        base: [0.0; 2],
        start: origin,
        part: Vec::new(),
        first: None,
        last: None,
    }
}

/// The name of a node, unless it has one: then the bracket is the next place of the path.
fn name_of(walk: &mut Walk, named: bool) -> Result<Option<Bit>, Fault> {
    if named { Ok(None) } else { walk.group('(') }
}

/// The text in quotes and what stands behind it.
fn quote_of(quote: &Bit) -> Result<(Bit, Option<Bit>), Fault> {
    let text = quote.text();
    let end = text[1..].find('"').map(|at| at + 1);
    let end = end.ok_or_else(|| Fault::new(quote.place(), "Nothing closes this quote."))?;
    let rest = quote.part(end + 1..text.len());
    Ok((
        quote.part(1..end).bare(),
        (!rest.is_empty()).then(|| rest.trim()),
    ))
}

/// A line that begins and ends a little later and earlier.
fn shortened(points: &mut Vec<Point>, [start, end]: [f64; 2]) {
    for by in [end, start] {
        let mut left = by;
        while left != 0.0 && points.len() > 1 {
            let (a, b) = (points[points.len() - 1], points[points.len() - 2]);
            let way = minus(b, a);
            let long = way[0].hypot(way[1]);
            points.pop();
            if long > left {
                points.push(plus(a, times(way, left / long.max(f64::MIN_POSITIVE))));
                break;
            }
            left -= long;
        }
        points.reverse();
    }
}

/// The path as it is drawn, if it is.
fn finished(route: Route) -> Option<PathItem> {
    let Route {
        style, mut subs, ..
    } = route;
    subs.retain(|sub| sub.points.len() > 1);
    let draws = style.draw.filter(|_| style.opacity[0] > 0.0);
    let fills = style.fill.filter(|_| style.opacity[1] > 0.0);
    if subs.is_empty() || (draws.is_none() && fills.is_none()) {
        return None;
    }
    let mut stroke = draws.map(|own| PathItem::stroke(&style, own));
    let open = subs.iter().all(|sub| !sub.closed);
    if open && let Some(last) = subs.last_mut() {
        shortened(&mut last.points, style.shorten);
    } else if let Some(stroke) = &mut stroke {
        // As in TikZ, a path with a closed part has no arrows.
        stroke.tips = [Tip::None; 2];
    }
    let lines = subs.into_iter().filter(|sub| sub.points.len() > 1);
    let lines = lines.map(|sub| {
        let mut points: Vec<[f32; 2]> = sub.points.into_iter().map(to_f32).collect();
        if style.rounded > 0.0 && sub.straight && points.len() > 2 {
            let radius = style.rounded.min(1e5) as f32;
            if sub.closed {
                // The round begins in the middle of a side, where no corner is.
                let last = points[points.len() - 1];
                let middle = [0, 1].map(|i| f32::midpoint(points[0][i], last[i]));
                points.insert(0, middle);
                points.push(middle);
                points = corners(&points, radius);
                points.pop();
            } else {
                points = corners(&points, radius);
            }
        }
        (points, sub.closed)
    });
    let lines: Vec<_> = lines.collect();
    if lines.is_empty() {
        return None;
    }
    Some(PathItem {
        lines,
        stroke,
        fill: fills.map(|own| style.ground(own)),
        even_odd: style.even_odd,
        double: style.double,
        help: style.help || stroke.is_some_and(|s| s.tone == Tone::Faint),
        ends: [route.first, route.last],
    })
}
