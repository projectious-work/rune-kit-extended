//! How a figure is drawn: what lies where, in points, with the y axis pointing down.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2, TAU};

use super::{Figure, FigureMark, FigureTone, SchoolAxes, Shape, free_direction, wedge_distance};
use crate::model::base::Id;
use crate::model::drawing::{Area, Paint, Picture, Sketch, Stroke, Tip, Tone, Type};

type At = [f32; 2];

/// The room between a text and what it belongs to.
const GAP: f32 = 4.0;
/// The radius of a dot.
const DOT: f32 = 3.0;
/// The radius of the arc of an angle, and how much farther out the next one in the same place is.
const ARC: f32 = 26.0;
const NEXT_ARC: f32 = 8.0;
/// The side of the square of a right angle.
const SQUARE: f32 = 11.0;
/// How far a length and a brace stand from what they measure.
const BESIDE: f32 = 22.0;
const BRACE: f32 = 6.0;
/// How far the tip of a brace reaches out.
const BRACE_TIP: f32 = 10.0;
/// How far a line goes on beyond its points, and an axis beyond its numbers.
const BEYOND: f32 = 24.0;
const AXIS_BEYOND: f32 = 16.0;
/// The longest straight piece of an arc, in radians.
const BEND: f32 = PI / 60.0;

fn add(a: At, way: At, part: f32) -> At {
    [a[0] + way[0] * part, a[1] + way[1] * part]
}

fn way(angle: f32) -> At {
    [angle.cos(), angle.sin()]
}

fn angle(from: At, to: At) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

fn apart(a: At, b: At) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn halfway(a: At, b: At) -> At {
    [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])]
}

/// The angle from one direction to another, from 0 to a whole turn.
fn turn(from: f32, to: f32) -> f32 {
    (to - from).rem_euclid(TAU)
}

fn arc(center: At, radius: f32, from: f32, by: f32) -> Vec<At> {
    let steps = (by.abs() / BEND).ceil().max(1.0) as u16;
    let step = |n: u16| from + by * f32::from(n) / f32::from(steps);
    (0..=steps).map(|n| add(center, way(step(n)), radius)).collect()
}

/// The middle of a text that stands beside `at` in a direction, so that its box begins after `gap`.
fn beside(at: At, direction: f32, gap: f32, size: At) -> At {
    let d = way(direction);
    let out = d.map(|v| (v * SQRT_2).clamp(-1.0, 1.0));
    [
        at[0] + d[0] * gap + out[0] * size[0] / 2.0,
        at[1] + d[1] * gap + out[1] * size[1] / 2.0,
    ]
}

/// How far a text reaches from its middle in a direction.
fn reach(direction: f32, [w, h]: At) -> f32 {
    let [x, y] = way(direction).map(f32::abs);
    (w / 2.0 / x.max(1e-3)).min(h / 2.0 / y.max(1e-3))
}

fn tone(tone: FigureTone) -> Tone {
    match tone {
        FigureTone::Plain => Tone::Ink,
        FigureTone::Help => Tone::Quiet,
        FigureTone::Series(n) => Tone::Series(usize::from(n)),
    }
}

/// The line of a mark: quiet ones thin, outlines stronger.
fn stroke(mark: &FigureMark) -> Stroke {
    let color = tone(mark.drawn_tone());
    let stroke = match mark.drawn_tone() {
        FigureTone::Help => Stroke::thin(color),
        _ => Stroke::outline(color),
    };
    if mark.is_dashed() {
        stroke.dashed()
    } else {
        stroke
    }
}

/// An angle as it is drawn: its corner, where it begins, how far it goes and the length of its
/// shorter side.
struct Corner {
    at: At,
    from: f32,
    by: f32,
    side: f32,
}

impl Corner {
    fn middle(&self) -> f32 {
        self.from + self.by / 2.0
    }

    fn is_right(&self) -> bool {
        (self.by - FRAC_PI_2).abs() < 1e-4
    }

    /// Whether two angles cover each other.
    fn meets(&self, other: &Corner) -> bool {
        let inside = |a: f32, c: &Corner| {
            let t = turn(c.from, a);
            t > 0.01 && t < c.by - 0.01
        };
        apart(self.at, other.at) < 0.5
            && (inside(self.middle(), other) || inside(other.middle(), self))
    }
}

/// A figure on its way to the pen.
struct Drawer<'a, 'p, 's> {
    figure: &'a Figure,
    pen: &'p mut Sketch<'s>,
}

impl Picture for Figure {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let mut drawer = Drawer { figure: self, pen };
        if let Some(axes) = self.school_axes() {
            drawer.grid(axes);
        }
        for mark in self.marks() {
            drawer.fill(mark);
        }
        if let Some(axes) = self.school_axes() {
            drawer.axes(axes);
        }
        for (at, mark) in self.marks().iter().enumerate() {
            drawer.mark(at, mark);
        }
        for at in 0..self.points().len() {
            drawer.point(at);
        }
    }
}

impl Drawer<'_, '_, '_> {
    fn text(&mut self, at: At, text: &str, kind: Type, tone: Tone) {
        self.pen.text_at(at, text, kind, tone);
    }

    /// A text beside a place in a direction.
    fn label(&mut self, at: At, direction: f32, gap: f32, text: &str, tone: Tone) {
        let size = self.pen.measure(text, Type::Label);
        self.text(beside(at, direction, gap, size), text, Type::Label, tone);
    }

    fn grid(&mut self, axes: &SchoolAxes) {
        if !axes.has_grid() {
            return;
        }
        let [x, y] = axes.ranges();
        let unit = self.figure.unit();
        for value in axes.numbers(0, unit[0]).0 {
            let line = [[value, y[0]], [value, y[1]]].map(|p| self.figure.screen(p));
            self.pen.line(&line, Stroke::help());
        }
        for value in axes.numbers(1, unit[1]).0 {
            let line = [[x[0], value], [x[1], value]].map(|p| self.figure.screen(p));
            self.pen.line(&line, Stroke::help());
        }
    }

    fn axes(&mut self, axes: &SchoolAxes) {
        let origin = axes.origin();
        let ranges = axes.ranges();
        let unit = self.figure.unit();
        let both = ranges.iter().all(|r| r[0] < 0.0 && r[1] > 0.0);
        let zero = self.figure.screen(origin);
        for side in 0..2 {
            let end = |at: usize| {
                let mut place = origin;
                place[side] = ranges[side][at];
                self.figure.screen(place)
            };
            let forward = if side == 0 { 0.0 } else { -FRAC_PI_2 };
            // Names and numbers of x stand below, those of y on the left.
            let outward = if side == 0 { FRAC_PI_2 } else { PI };
            // An axis that begins at zero begins there.
            let begins = ranges[side][0] >= 0.0;
            let start = add(end(0), way(forward), if begins { 0.0 } else { -AXIS_BEYOND });
            let tip = add(end(1), way(forward), AXIS_BEYOND);
            self.pen.line(&[start, tip], Stroke::thin(Tone::Ink).tip(Tip::Arrow));
            let name = axes.shown_names()[side];
            self.label(tip, forward, GAP, name, Tone::Ink);
            let (numbers, digits) = axes.numbers(side, unit[side]);
            for value in numbers {
                let is_zero = value.abs() < 1e-9 * (ranges[side][1] - ranges[side][0]);
                if is_zero && origin == [0.0; 2] && (both || side == 1) {
                    continue;
                }
                let mut place = origin;
                place[side] = value;
                let at = self.figure.screen(place);
                let stroke = [add(at, way(outward), -3.0), add(at, way(outward), 3.0)];
                self.pen.line(&stroke, Stroke::thin(Tone::Ink));
                let text = self.pen.number(value, digits);
                self.label(at, outward, 3.0 + GAP, &text, Tone::Quiet);
            }
        }
        if both {
            let text = self.pen.number(0.0, 0);
            self.label(zero, FRAC_PI_2 + FRAC_PI_4, GAP + 1.0, &text, Tone::Quiet);
        }
    }

    fn drawn<const N: usize>(&self, points: &[Id; N]) -> [At; N] {
        points.each_ref().map(|id| self.figure.drawn(id))
    }

    fn corner(&self, points: &[Id; 3]) -> Corner {
        let [a, at, b] = self.drawn(points);
        let (first, second) = (angle(at, a), angle(at, b));
        let by = turn(first, second);
        let (from, by) = if by <= PI { (first, by) } else { (second, TAU - by) };
        Corner {
            at,
            from,
            by,
            side: apart(at, a).min(apart(at, b)),
        }
    }

    /// The radius of the arc of an angle: beyond those before it that it covers.
    fn corner_radius(&self, mark: &FigureMark, corner: &Corner) -> f32 {
        let marks = self.figure.marks().iter();
        let before = marks.take_while(|other| !std::ptr::eq(*other, mark));
        let covered = before.filter(|other| match other.shape() {
            Shape::Angle(points) => self.corner(points).meets(corner),
            _ => false,
        });
        let radius = ARC + NEXT_ARC * covered.count() as f32;
        radius.min(corner.side * 0.6)
    }

    /// The areas come first, so that no area covers a line.
    fn fill(&mut self, mark: &FigureMark) {
        if !mark.is_filled() {
            return;
        }
        let area = match mark.shape() {
            Shape::Polygon(corners) => corners.iter().map(|id| self.figure.drawn(id)).collect(),
            Shape::Circle(ends) => {
                let [center, on] = self.drawn(ends);
                arc(center, apart(center, on), 0.0, TAU)
            }
            Shape::Angle(points) => {
                let corner = self.corner(points);
                if corner.is_right() {
                    square(&corner).to_vec()
                } else {
                    let radius = self.corner_radius(mark, &corner);
                    let mut area = arc(corner.at, radius, corner.from, corner.by);
                    area.push(corner.at);
                    area
                }
            }
            _ => return,
        };
        self.pen.region(&[area], Paint::soft(tone(mark.drawn_tone())));
    }

    /// The side of a line that points away from the middle of the figure.
    fn away(&self, mark: &FigureMark, a: At, b: At) -> f32 {
        let normal = angle(a, b) - FRAC_PI_2;
        let (middle, half) = (self.figure.middle(), halfway(a, b));
        let to = [half[0] - middle[0], half[1] - middle[1]];
        let out = way(normal);
        let along = to[0] * out[0] + to[1] * out[1];
        // Above a line through the middle, or on its right.
        let good = if along.abs() < 1.0 {
            out[1] < -0.01 || (out[1].abs() <= 0.01 && out[0] > 0.0)
        } else {
            along > 0.0
        };
        if good == mark.is_turned() {
            normal + PI
        } else {
            normal
        }
    }

    fn mark(&mut self, at: usize, mark: &FigureMark) {
        let line = stroke(mark);
        let color = tone(mark.drawn_tone());
        match mark.shape() {
            Shape::Segment(ends) | Shape::Arrow(ends) | Shape::Line(ends) => {
                let [mut a, mut b] = self.drawn(ends);
                let line = match mark.shape() {
                    Shape::Arrow(_) => line.tip(Tip::Arrow),
                    _ => line,
                };
                let beyond = if matches!(mark.shape(), Shape::Line(_)) { BEYOND } else { 0.0 };
                let forward = way(angle(a, b));
                (a, b) = (add(a, forward, -beyond), add(b, forward, beyond));
                self.pen.line(&[a, b], line);
                if let Some(text) = mark.own_text() {
                    let side = self.away(mark, a, b);
                    self.label(halfway(a, b), side, GAP + 1.0, text, color);
                }
                self.part(at, mark, vec![a, b], false);
            }
            Shape::Polygon(corners) => {
                let corners: Vec<At> = corners.iter().map(|id| self.figure.drawn(id)).collect();
                self.pen.polygon(&corners, line);
                if let Some(text) = mark.own_text() {
                    let count = corners.len().max(1) as f32;
                    let sum = |side: usize| corners.iter().map(|p| p[side]).sum::<f32>() / count;
                    self.text([sum(0), sum(1)], text, Type::Label, color);
                }
                self.part(at, mark, corners, true);
            }
            Shape::Circle(ends) => {
                let [center, on] = self.drawn(ends);
                let radius = apart(center, on);
                let round = arc(center, radius, 0.0, TAU);
                self.pen.polygon(&round, line);
                if let Some(text) = mark.own_text() {
                    let direction = -FRAC_PI_2 - FRAC_PI_4;
                    let place = add(center, way(direction), radius);
                    self.label(place, direction, GAP, text, color);
                }
                self.part(at, mark, round, true);
            }
            Shape::Arc(points) => {
                let [center, from, to] = self.drawn(points);
                let (from_way, to_way) = (angle(center, from), angle(center, to));
                // Against the clock on paper is against the direction of angles on the screen.
                let by = -turn(to_way, from_way);
                let round = arc(center, apart(center, from), from_way, by);
                self.pen.line(&round, line);
                if let Some(text) = mark.own_text() {
                    let middle = from_way + by / 2.0;
                    let place = add(center, way(middle), apart(center, from));
                    self.label(place, middle, GAP, text, color);
                }
                self.part(at, mark, round, false);
            }
            Shape::Angle(points) => self.angle(at, mark, &self.corner(points)),
            Shape::Equal(ends, strokes) => {
                let [a, b] = self.drawn(ends);
                let (middle, forward) = (halfway(a, b), angle(a, b));
                let across = way(forward + FRAC_PI_2);
                for n in 0..*strokes {
                    let off = (f32::from(n) - f32::from(strokes - 1) / 2.0) * 4.0;
                    let place = add(middle, way(forward), off);
                    let stroke = [add(place, across, -5.0), add(place, across, 5.0)];
                    self.pen.line(&stroke, line);
                }
            }
            Shape::Length(ends) => self.length(at, mark, ends),
            Shape::Brace(ends) => {
                let [a, b] = self.drawn(ends);
                let side = self.away(mark, a, b);
                let shape = brace(a, b, side);
                self.pen.curve(&shape, line);
                if let Some(text) = mark.own_text() {
                    let tip = add(halfway(a, b), way(side), BRACE + BRACE_TIP);
                    self.label(tip, side, GAP, text, color);
                }
                self.part(at, mark, shape, false);
            }
            Shape::Curve(values) => self.curve(at, mark, values),
        }
    }

    fn curve(&mut self, at: usize, mark: &FigureMark, values: &[[f64; 2]]) {
        let parts = match self.figure.school_axes() {
            Some(axes) => axes.clip(values),
            None => values
                .split(|v| !v.iter().all(|v| v.is_finite()))
                .map(<[_]>::to_vec)
                .collect(),
        };
        let color = tone(mark.drawn_tone());
        let line = Stroke::data(color);
        let line = if mark.is_dashed() { line.dashed() } else { line };
        let mut last = None;
        let mut all = Vec::new();
        for part in parts.iter().filter(|p| p.len() > 1) {
            let part: Vec<At> = part.iter().map(|p| self.figure.screen(*p)).collect();
            self.pen.line(&part, line);
            last = part.last().copied();
            all.extend(part);
        }
        if let (Some(end), Some(text)) = (last, mark.own_text()) {
            let side = if mark.is_turned() { PI } else { 0.0 };
            self.label(end, side, GAP + 2.0, text, color);
        }
        if !all.is_empty() {
            self.part(at, mark, all, false);
        }
    }

    fn angle(&mut self, at: usize, mark: &FigureMark, corner: &Corner) {
        let color = tone(mark.drawn_tone());
        let line = match mark.is_dashed() {
            true => Stroke::thin(color).dashed(),
            false => Stroke::thin(color),
        };
        let radius = self.corner_radius(mark, corner);
        if corner.is_right() {
            let [first, tip, last, at] = square(corner);
            self.pen.line(&[first, tip, last], line);
            if mark.own_text().is_none() {
                self.part_of_angle(mark, corner, vec![first, tip, last, at]);
                return;
            }
        } else {
            let round = arc(corner.at, radius, corner.from, corner.by);
            self.pen.line(&round, line);
        }
        let text = match mark.own_text() {
            Some(text) => text.to_owned(),
            None => self.degrees(f64::from(corner.by.to_degrees())),
        };
        let middle = corner.middle();
        let size = self.pen.measure(&text, Type::Label);
        let half = reach(middle, size);
        let clear = wedge_distance(corner.by / 2.0, middle, size, 2.0, corner.side * 0.9);
        let far = match clear {
            Some(far) if far.max(radius * 0.55) + half <= radius - 2.0 => far.max(radius * 0.55),
            Some(far) => far.max(radius + GAP + half),
            // No room between the sides: beyond the shorter one.
            None => corner.side + GAP + half,
        };
        let place = add(corner.at, way(middle), far);
        self.text(place, &text, Type::Label, color);
        let mut area = arc(corner.at, radius.max(20.0), corner.from, corner.by);
        area.push(corner.at);
        let _ = at;
        self.part_of_angle(mark, corner, area);
    }

    fn degrees(&mut self, size: f64) -> String {
        let digits = usize::from((size - size.round()).abs() > 0.05);
        format!("{}°", self.pen.number(size, digits))
    }

    /// The length of a line with as many digits as it needs, at most two.
    fn measured(&mut self, ends: &[Id; 2]) -> String {
        let length = self.figure.length(&ends[0], &ends[1]).unwrap_or_default();
        let exact = |digits: i32| {
            let power = 10f64.powi(digits);
            ((length * power).round() / power - length).abs() < 1e-9 * length.max(1.0)
        };
        let digits = (0..2).find(|d| exact(*d)).unwrap_or(2);
        let number = self.pen.number(length, digits as usize);
        match self.figure.length_unit() {
            "" => number,
            unit => format!("{number}\u{a0}{unit}"),
        }
    }

    fn length(&mut self, at: usize, mark: &FigureMark, ends: &[Id; 2]) {
        let [a, b] = self.drawn(ends);
        let side = self.away(mark, a, b);
        // Beyond a text that stands beside the same line.
        let same = |other: &&FigureMark| match other.shape() {
            Shape::Segment([c, d]) => other.own_text().is_some() && (ends == &[c.clone(), d.clone()] || ends == &[d.clone(), c.clone()]),
            _ => false,
        };
        let named = self.figure.marks().iter().any(|other| same(&other));
        let off = if named { BESIDE + 14.0 } else { BESIDE };
        let color = match mark.drawn_tone() {
            FigureTone::Plain => Tone::Quiet,
            other => tone(other),
        };
        let out = way(side);
        for end in [a, b] {
            let help = [add(end, out, GAP + 1.0), add(end, out, off + GAP)];
            self.pen.line(&help, Stroke::help());
        }
        let line = [add(a, out, off), add(b, out, off)];
        self.pen.line(&line, Stroke::thin(color).tips(Tip::Arrow));
        let text = match mark.own_text() {
            Some(text) => text.to_owned(),
            None => self.measured(ends),
        };
        self.label(halfway(line[0], line[1]), side, GAP, &text, Tone::Ink);
        self.part(at, mark, line.to_vec(), false);
    }

    fn point(&mut self, at: usize) {
        let Some(point) = self.figure.points().get(at) else {
            return;
        };
        let place = self.figure.drawn(point.id());
        if point.has_dot() {
            self.pen.dot(place, DOT, Tone::Ink);
        }
        let name = point.shown_name().to_owned();
        if !name.is_empty() {
            let direction = free_direction(&self.taken(place));
            let gap = if point.has_dot() { DOT + GAP - 1.0 } else { GAP };
            self.label(place, direction, gap, &name, Tone::Ink);
        }
        if !name.is_empty() || point.has_dot() {
            let id = format!("point/{at}");
            let area = arc(place, 10.0, 0.0, TAU);
            let detail = self.where_it_is(point.id());
            self.pen.part(&id, &name, &detail, Area::Inside(area));
        }
    }

    fn where_it_is(&mut self, id: &Id) -> String {
        let [x, y] = self.figure.place(id).unwrap_or_default();
        let mut number = |v: f64| {
            let whole = (v - v.round()).abs() < 5e-3;
            self.pen.number(v, if whole { 0 } else { 2 })
        };
        let (x, y) = (number(x), number(y));
        format!("({x} | {y})")
    }

    /// The directions in which lines leave a place.
    fn taken(&self, place: At) -> Vec<f32> {
        let mut taken = Vec::new();
        let mut line = |a: At, b: At, endless: bool| {
            let long = apart(a, b);
            if long < 0.5 {
                return;
            }
            let forward = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            let to = [place[0] - a[0], place[1] - a[1]];
            let along = to[0] * forward[0] + to[1] * forward[1];
            let off = (to[0] * forward[1] - to[1] * forward[0]).abs();
            if off > 1.0 || (!endless && (along < -1.0 || along > long + 1.0)) {
                return;
            }
            if endless || along > 1.0 {
                taken.push(angle(b, a));
            }
            if endless || along < long - 1.0 {
                taken.push(angle(a, b));
            }
        };
        for mark in self.figure.marks() {
            match mark.shape() {
                Shape::Segment(ends) | Shape::Arrow(ends) => {
                    let [a, b] = self.drawn(ends);
                    line(a, b, false);
                }
                Shape::Line(ends) => {
                    let [a, b] = self.drawn(ends);
                    line(a, b, true);
                }
                Shape::Polygon(corners) => {
                    let next = corners.iter().cycle().skip(1);
                    for (a, b) in corners.iter().zip(next) {
                        line(self.figure.drawn(a), self.figure.drawn(b), false);
                    }
                }
                Shape::Curve(values) => {
                    for pair in values.windows(2) {
                        let [a, b] = [pair[0], pair[1]].map(|p| self.figure.screen(p));
                        line(a, b, false);
                    }
                }
                _ => {}
            }
        }
        if let Some(axes) = self.figure.school_axes() {
            let zero = self.figure.screen(axes.origin());
            line(zero, add(zero, [1.0, 0.0], 100.0), true);
            line(zero, add(zero, [0.0, 1.0], 100.0), true);
        }
        for mark in self.figure.marks() {
            match mark.shape() {
                Shape::Circle([center, on]) | Shape::Arc([center, on, _]) => {
                    let [center, on] = [center, on].map(|id| self.figure.drawn(id));
                    if (apart(center, place) - apart(center, on)).abs() < 1.0 {
                        let inward = angle(place, center);
                        taken.extend([inward, inward + FRAC_PI_2, inward - FRAC_PI_2]);
                    }
                }
                Shape::Angle(points) => {
                    let corner = self.corner(points);
                    if apart(corner.at, place) < 1.0 {
                        taken.push(corner.middle());
                    }
                }
                Shape::Length(ends) | Shape::Brace(ends) => {
                    let [a, b] = self.drawn(ends);
                    if apart(a, place) < 1.0 || apart(b, place) < 1.0 {
                        taken.push(self.away(mark, a, b));
                    }
                }
                _ => {}
            }
        }
        taken
    }

    /// Something that can be selected and read aloud: its points and its text.
    fn part(&mut self, at: usize, mark: &FigureMark, shape: Vec<At>, closed: bool) {
        let points: Vec<&str> = mark.ends().iter().map(|id| self.name_of(id)).collect();
        let points = points.concat();
        let text = mark.own_text().unwrap_or_default();
        let (name, detail) = match mark.shape() {
            Shape::Length(ends) => {
                let ends = ends.clone();
                (format!("|{points}|"), self.measured(&ends))
            }
            _ if points.is_empty() => (text.to_owned(), String::new()),
            _ => (points, text.to_owned()),
        };
        let area = if closed && mark.is_filled() {
            Area::Inside(shape)
        } else if closed {
            Area::Around(shape)
        } else {
            Area::Along(shape)
        };
        self.pen.part(&format!("mark/{at}"), &name, &detail, area);
    }

    fn part_of_angle(&mut self, mark: &FigureMark, corner: &Corner, area: Vec<At>) {
        let at = self.figure.marks().iter().position(|m| std::ptr::eq(m, mark));
        let points: Vec<&str> = mark.ends().iter().map(|id| self.name_of(id)).collect();
        let name = format!("∠{}", points.concat());
        let size = self.degrees(f64::from(corner.by.to_degrees()));
        let detail = match mark.own_text() {
            Some(text) => format!("{text} = {size}"),
            None => size,
        };
        let id = format!("mark/{}", at.unwrap_or_default());
        self.pen.part(&id, &name, &detail, Area::Inside(area));
    }

    fn name_of(&self, id: &Id) -> &str {
        let point = self.figure.points().iter().find(|p| p.id() == id);
        point.map_or("", |p| p.shown_name())
    }
}

/// The square of a right angle, from one side over its outer corner to the other, and the corner.
fn square(corner: &Corner) -> [At; 4] {
    let long = SQUARE.min(corner.side * 0.4);
    let (a, b) = (way(corner.from), way(corner.from + corner.by));
    let first = add(corner.at, a, long);
    [first, add(first, b, long), add(corner.at, b, long), corner.at]
}

/// A curly brace beside a line, as the places of curves with two points each that pull them.
fn brace(a: At, b: At, side: f32) -> Vec<At> {
    let long = apart(a, b);
    let (forward, out) = (way(angle(a, b)), way(side));
    let tip = BRACE_TIP;
    let bend = tip.min(long / 4.0);
    let at = |along: f32, off: f32| add(add(a, forward, along), out, BRACE + off);
    let (middle, half) = (long / 2.0, tip / 2.0);
    vec![
        at(0.0, 0.0),
        at(0.0, half),
        at(bend * 0.3, half),
        at(bend, half),
        at(bend, half),
        at(middle - bend, half),
        at(middle - bend, half),
        at(middle - bend * 0.3, half),
        at(middle, half),
        at(middle, tip),
        at(middle, half),
        at(middle + bend * 0.3, half),
        at(middle + bend, half),
        at(middle + bend, half),
        at(long - bend, half),
        at(long - bend, half),
        at(long - bend * 0.3, half),
        at(long, half),
        at(long, 0.0),
    ]
}
