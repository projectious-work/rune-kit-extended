//! How a figure is drawn: what lies where, in points, with the y axis pointing down.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2, TAU};

use super::room::Room;
use super::{
    Figure, FigureMark, FigureTone, Kind, SchoolAxes, decimals, free_direction, wedge_distance,
};
use crate::model::base::Id;
use crate::model::drawing::{
    Anchor, Area, Dash, Paint, Picture, Sketch, Stroke, Tip, Tone, Type, Weight, bezier,
};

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
/// Where along a line or an arc its text may stand.
const SLIDES: [f32; 5] = [0.5, 0.36, 0.64, 0.24, 0.76];
/// How much of its color an area has.
const SOFT: f32 = 0.18;
/// The most values of a curve that the name of a point keeps clear of.
const LOOKED_AT: usize = 2_000;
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
    (0..=steps)
        .map(|n| add(center, way(step(n)), radius))
        .collect()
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

/// The line of a mark in its pattern.
fn dashes(mark: &FigureMark, stroke: Stroke) -> Stroke {
    if mark.is_dashed() {
        stroke.dash(Dash::Dashed)
    } else {
        stroke
    }
}

/// A line as strong as the stems of the letters.
fn thin(tone: Tone) -> Stroke {
    Stroke::new(tone, Weight::Line)
}

fn help() -> Stroke {
    Stroke::new(Tone::Faint, Weight::Help)
}

/// The line of a mark: quiet ones thin, outlines stronger.
fn stroke(mark: &FigureMark) -> Stroke {
    let color = tone(mark.drawn_tone());
    let stroke = match mark.drawn_tone() {
        FigureTone::Help => Stroke::new(color, Weight::Line),
        _ => Stroke::new(color, Weight::Outline),
    };
    dashes(mark, stroke)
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
    room: Room,
    /// The texts of the marks, which come last, when all lines are known.
    texts: Vec<Text>,
    /// The numbers of the axes, which come once the lines of the marks are known.
    numbers: Vec<Text>,
    /// The straight lines of the marks and the axes, which the names of points keep clear of.
    sides: Vec<Side>,
}

/// A straight line in the figure.
struct Side {
    from: At,
    forward: At,
    long: f32,
    /// Whether it goes on beyond both ends.
    endless: bool,
    /// The directions towards its end and its start.
    ways: [f32; 2],
}

impl Side {
    /// `None` if both ends stand in one place.
    fn new(from: At, to: At, endless: bool) -> Option<Side> {
        let long = apart(from, to);
        (long >= 0.5).then(|| Side {
            from,
            forward: [(to[0] - from[0]) / long, (to[1] - from[1]) / long],
            long,
            endless,
            ways: [angle(from, to), angle(to, from)],
        })
    }

    /// Adds the directions in which it leaves `place`.
    fn leaves(&self, place: At, taken: &mut Vec<f32>) {
        let to = [place[0] - self.from[0], place[1] - self.from[1]];
        let off = (to[0] * self.forward[1] - to[1] * self.forward[0]).abs();
        let along = to[0] * self.forward[0] + to[1] * self.forward[1];
        let beyond = !self.endless && (along < -1.0 || along > self.long + 1.0);
        if off > 1.0 || beyond {
            return;
        }
        if self.endless || along > 1.0 {
            taken.push(self.ways[1]);
        }
        if self.endless || along < self.long - 1.0 {
            taken.push(self.ways[0]);
        }
    }
}

/// A text with the places that it may take, the best one first, each as its middle.
struct Text {
    places: Vec<At>,
    words: String,
    tone: Tone,
}

/// How far a point goes at least in a drag, in points.
const LEAST: f64 = 4.0;

/// The smallest of 1, 2 and 5, and of their tenths and so on, that is seen with this unit.
fn step(unit: f32) -> f32 {
    let least = LEAST / f64::from(unit);
    let ten = 10f64.powf(least.log10().floor());
    // What is a little less from counting is as good.
    let found = [1.0, 2.0, 5.0].map(|n| n * ten);
    let found = found.into_iter().find(|step| *step >= least * 0.999);
    found.unwrap_or(10.0 * ten) as f32
}

impl Picture for Figure {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let mut drawer = Drawer {
            figure: self,
            pen,
            room: Room::default(),
            texts: Vec::new(),
            numbers: Vec::new(),
            sides: sides(self),
        };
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
        drawer.write_numbers();
        for at in 0..self.points().len() {
            drawer.point(at);
        }
        drawer.write();
        let count = |n: usize| pen.number(n as f64, 0);
        let (points, marks) = (count(self.points().len()), count(self.marks().len()));
        let values = [("points", points.as_str()), ("marks", marks.as_str())];
        pen.summarize(pen.words("Points: {points}, lines and measures: {marks}", &values));
    }
}

impl Drawer<'_, '_, '_> {
    /// Draws a line that texts keep clear of.
    fn line(&mut self, points: Vec<At>, stroke: Stroke) {
        self.room.line(&points);
        self.pen.line(points, stroke);
    }

    fn closed(&mut self, points: Vec<At>, stroke: Stroke) {
        self.room.line(&points);
        if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
            self.room.line(&[last, first]);
        }
        self.pen.shape(points, Paint::outline(stroke));
    }

    /// Notes a text for later that stands beside one of these places, each in its direction.
    fn beside(&mut self, places: &[(At, f32)], gap: f32, words: &str, tone: Tone) {
        let size = self.pen.measure(words, Type::Small);
        let middle = |&(at, direction): &(At, f32)| beside(at, direction, gap, size);
        let places = places.iter().map(middle).collect();
        self.note(places, words, tone);
    }

    /// Notes a text for later whose middle is one of these places.
    fn note(&mut self, places: Vec<At>, words: &str, tone: Tone) {
        let words = words.to_owned();
        self.texts.push(Text {
            places,
            words,
            tone,
        });
    }

    fn write(&mut self) {
        for text in std::mem::take(&mut self.texts) {
            let size = self.pen.measure(&text.words, Type::Small);
            let at = self.room.find(&text.places, size);
            self.room.text(at, size);
            self.pen
                .text(at, Anchor::Middle, &text.words, Type::Small, text.tone);
        }
    }

    /// Notes a number of an axis at a place in one of these directions, the best one first.
    fn number(&mut self, at: At, directions: &[f32], gap: f32, words: String) {
        let size = self.pen.measure(&words, Type::Small);
        let places = directions.iter().map(|&d| beside(at, d, gap, size));
        self.numbers.push(Text {
            places: places.collect(),
            words,
            tone: Tone::Quiet,
        });
    }

    /// Writes the numbers of the axes where no line of a mark goes through them. They cover the
    /// grid behind them, but never a mark.
    fn write_numbers(&mut self) {
        for text in std::mem::take(&mut self.numbers) {
            let size = self.pen.measure(&text.words, Type::Small);
            let ([x, y], [w, h]) = (self.room.find(&text.places, size), size);
            if self.room.is_free([x, y], size) {
                let rect = [x - w / 2.0 - 1.0, y - h / 2.0, w + 2.0, h];
                self.pen.rect(rect, 0.0, Paint::full(Tone::Ground));
            }
            self.room.text([x, y], size);
            self.pen
                .text([x, y], Anchor::Middle, &text.words, Type::Small, text.tone);
        }
    }

    fn grid(&mut self, axes: &SchoolAxes) {
        if !axes.has_grid() {
            return;
        }
        let [x, y] = axes.ranges();
        let unit = self.figure.unit();
        for value in axes.numbers(0, unit[0]).0 {
            let line = [[value, y[0]], [value, y[1]]].map(|p| self.figure.screen(p));
            self.pen.line(line, help());
        }
        for value in axes.numbers(1, unit[1]).0 {
            let line = [[x[0], value], [x[1], value]].map(|p| self.figure.screen(p));
            self.pen.line(line, help());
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
            // A little beside its stroke or across the axis, if a line goes through that place.
            let across = [
                0.0,
                -FRAC_PI_4,
                FRAC_PI_4,
                PI,
                PI - FRAC_PI_4,
                PI + FRAC_PI_4,
            ];
            let places = across.map(|by| outward + by);
            // An axis that begins at zero begins there.
            let begins = ranges[side][0] >= 0.0;
            let start = add(
                end(0),
                way(forward),
                if begins { 0.0 } else { -AXIS_BEYOND },
            );
            let tip = add(end(1), way(forward), AXIS_BEYOND);
            self.line(vec![start, tip], thin(Tone::Ink).tip(Tip::Arrow));
            let name = axes.shown_names()[side];
            self.beside(&[(tip, forward)], GAP, name, Tone::Ink);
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
                self.pen.line(stroke, thin(Tone::Ink));
                let text = self.pen.number(value, digits);
                self.number(at, &places, 3.0 + GAP, text);
            }
        }
        if both {
            let text = self.pen.number(0.0, 0);
            let corners = [3.0, 1.0, -3.0, -1.0].map(|n| n * FRAC_PI_4);
            self.number(zero, &corners, GAP + 1.0, text);
        }
    }

    fn drawn<const N: usize>(&self, points: &[Id; N]) -> [At; N] {
        points.each_ref().map(|id| self.figure.drawn(id))
    }

    fn corner(&self, points: &[Id; 3]) -> Corner {
        let [a, at, b] = self.drawn(points);
        let (first, second) = (angle(at, a), angle(at, b));
        let by = turn(first, second);
        let (from, by) = if by <= PI {
            (first, by)
        } else {
            (second, TAU - by)
        };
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
        let covered = before.filter(|other| match other.kind() {
            Kind::Angle(points) => self.corner(points).meets(corner),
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
        let area = match mark.kind() {
            Kind::Polygon(corners) => corners.iter().map(|id| self.figure.drawn(id)).collect(),
            Kind::Circle(ends) => {
                let [center, on] = self.drawn(ends);
                arc(center, apart(center, on), 0.0, TAU)
            }
            Kind::Angle(points) => {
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
        self.pen
            .region(vec![area], Paint::clear(tone(mark.drawn_tone()), SOFT));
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
        match mark.kind() {
            Kind::Segment(ends) | Kind::Arrow(ends) | Kind::Line(ends) => {
                let [mut a, mut b] = self.drawn(ends);
                let line = match mark.kind() {
                    Kind::Arrow(_) => line.tip(Tip::Arrow),
                    _ => line,
                };
                let beyond = if matches!(mark.kind(), Kind::Line(_)) {
                    BEYOND
                } else {
                    0.0
                };
                let forward = way(angle(a, b));
                (a, b) = (add(a, forward, -beyond), add(b, forward, beyond));
                self.line(vec![a, b], line);
                if let Some(text) = mark.own_text() {
                    let side = self.away(mark, a, b);
                    self.beside(&along(a, b, side), GAP + 1.0, text, color);
                }
                self.part(at, mark, vec![a, b], false);
            }
            Kind::Polygon(corners) => {
                let corners: Vec<At> = corners.iter().map(|id| self.figure.drawn(id)).collect();
                self.closed(corners.clone(), line);
                if let Some(text) = mark.own_text() {
                    let count = corners.len().max(1) as f32;
                    let sum = |side: usize| corners.iter().map(|p| p[side]).sum::<f32>() / count;
                    self.note(vec![[sum(0), sum(1)]], text, color);
                }
                self.part(at, mark, corners, true);
            }
            Kind::Circle(ends) => {
                let [center, on] = self.drawn(ends);
                let radius = apart(center, on);
                let round = arc(center, radius, 0.0, TAU);
                self.room.line(&round);
                self.pen.circle(center, radius, Paint::outline(line));
                if let Some(text) = mark.own_text() {
                    // At the upper left, or at another corner.
                    let places = [-3.0, -1.0, 3.0, 1.0].map(|n| {
                        let direction = n * FRAC_PI_4;
                        (add(center, way(direction), radius), direction)
                    });
                    self.beside(&places, GAP, text, color);
                }
                self.part(at, mark, round, true);
            }
            Kind::Arc(points) => {
                let [center, from, to] = self.drawn(points);
                let (from_way, to_way) = (angle(center, from), angle(center, to));
                // Against the clock on paper is against the direction of angles on the screen.
                let by = -turn(to_way, from_way);
                let round = arc(center, apart(center, from), from_way, by);
                self.line(round.clone(), line);
                if let Some(text) = mark.own_text() {
                    let radius = apart(center, from);
                    let places = SLIDES.map(|share| {
                        let direction = from_way + by * share;
                        (add(center, way(direction), radius), direction)
                    });
                    self.beside(&places, GAP, text, color);
                }
                self.part(at, mark, round, false);
            }
            Kind::Angle(points) => self.angle(mark, &self.corner(points)),
            Kind::Equal(ends, strokes) => {
                let [a, b] = self.drawn(ends);
                let (middle, forward) = (halfway(a, b), angle(a, b));
                let across = way(forward + FRAC_PI_2);
                for n in 0..*strokes {
                    let off = (f32::from(n) - f32::from(strokes - 1) / 2.0) * 4.0;
                    let place = add(middle, way(forward), off);
                    let stroke = [add(place, across, -5.0), add(place, across, 5.0)];
                    self.line(stroke.to_vec(), line);
                }
            }
            Kind::Length(ends) => self.length(at, mark, ends),
            Kind::Brace(ends) => {
                let [a, b] = self.drawn(ends);
                let side = self.away(mark, a, b);
                let off = if self.names_between(ends) {
                    BESIDE
                } else {
                    BRACE
                };
                let shape = brace(a, b, side, off);
                self.line(shape.clone(), line);
                if let Some(text) = mark.own_text() {
                    let tip = add(halfway(a, b), way(side), off + BRACE_TIP);
                    self.beside(&[(tip, side)], GAP, text, color);
                }
                self.part(at, mark, shape, false);
            }
            Kind::Curve(values) => self.curve(at, mark, values),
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
        let line = dashes(mark, Stroke::new(color, Weight::Data));
        let mut last = None;
        let mut all = Vec::new();
        for part in parts.iter().filter(|p| p.len() > 1) {
            let part: Vec<At> = part.iter().map(|p| self.figure.screen(*p)).collect();
            last = part.last().copied();
            all.extend_from_slice(&part);
            self.line(part, line);
        }
        if let (Some(end), Some(text)) = (last, mark.own_text()) {
            let side = if mark.is_turned() { PI } else { 0.0 };
            let other = [-FRAC_PI_4, -3.0 * FRAC_PI_4, side + PI];
            let places: Vec<_> = [side].into_iter().chain(other).map(|d| (end, d)).collect();
            self.beside(&places, GAP + 4.0, text, color);
        }
        if !all.is_empty() {
            self.part(at, mark, all, false);
        }
    }

    fn angle(&mut self, mark: &FigureMark, corner: &Corner) {
        let color = tone(mark.drawn_tone());
        let line = dashes(mark, thin(color));
        let radius = self.corner_radius(mark, corner);
        if corner.is_right() {
            let [first, tip, last, at] = square(corner);
            self.line(vec![first, tip, last], line);
            if mark.own_text().is_none() {
                self.part_of_angle(mark, corner, vec![first, tip, last, at]);
                return;
            }
        } else {
            let round = arc(corner.at, radius, corner.from, corner.by);
            self.line(round, line);
        }
        let text = match mark.own_text() {
            Some(text) => text.to_owned(),
            None => self.degrees(f64::from(corner.by.to_degrees())),
        };
        let middle = corner.middle();
        let size = self.pen.measure(&text, Type::Small);
        let half = reach(middle, size);
        let clear = wedge_distance(corner.by / 2.0, middle, size, 3.0, corner.side * 0.9);
        let far = match clear {
            Some(far) if far.max(radius * 0.55) + half <= radius - 2.0 => far.max(radius * 0.55),
            Some(far) => far.max(radius + GAP + half),
            // No room between the sides: beyond the shorter one.
            None => corner.side + GAP + half,
        };
        // Else farther out, or nearer to one of the sides.
        let mut places = vec![add(corner.at, way(middle), far)];
        for step in 0..14u8 {
            let out = far.max(radius + GAP + half) + f32::from(step) * 6.0;
            if out > corner.side * 0.9 {
                break;
            }
            for share in [0.0, -0.5, 0.5] {
                let direction = middle + share * corner.by / 2.0;
                places.push(add(corner.at, way(direction), out));
            }
        }
        self.note(places, &text, color);
        let mut area = arc(corner.at, radius.max(20.0), corner.from, corner.by);
        area.push(corner.at);

        self.part_of_angle(mark, corner, area);
    }

    fn degrees(&self, size: f64) -> String {
        let digits = usize::from((size - size.round()).abs() > 0.05);
        format!("{}°", self.pen.number(size, digits))
    }

    /// The length of a line with as many digits as it needs, at most two.
    fn measured(&self, ends: &[Id; 2]) -> String {
        let length = self.figure.length(&ends[0], &ends[1]).unwrap_or_default();
        let number = self.pen.number(length, decimals(length));
        match self.figure.length_unit() {
            "" => number,
            unit => format!("{number}\u{a0}{unit}"),
        }
    }

    fn length(&mut self, at: usize, mark: &FigureMark, ends: &[Id; 2]) {
        let [a, b] = self.drawn(ends);
        let side = self.away(mark, a, b);
        // Beyond a text that stands beside the same line.
        let same = |other: &&FigureMark| match other.kind() {
            Kind::Segment([c, d]) => {
                other.own_text().is_some()
                    && (ends == &[c.clone(), d.clone()] || ends == &[d.clone(), c.clone()])
            }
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
            let reach = [add(end, out, GAP + 1.0), add(end, out, off + GAP)];
            self.pen.line(reach, help());
        }
        let line = [add(a, out, off), add(b, out, off)];
        self.line(line.to_vec(), thin(color).tail(Tip::Arrow).tip(Tip::Arrow));
        let text = match mark.own_text() {
            Some(text) => text.to_owned(),
            None => self.measured(ends),
        };
        self.beside(&along(line[0], line[1], side)[..3], GAP, &text, Tone::Ink);
        self.part(at, mark, line.to_vec(), false);
    }

    fn point(&mut self, at: usize) {
        let Some(point) = self.figure.points().get(at) else {
            return;
        };
        let place = self.figure.drawn(point.id());
        if point.has_dot() {
            self.pen.circle(place, DOT, Paint::full(Tone::Ink));
        }
        let name = point.shown_name().to_owned();
        if !name.is_empty() {
            let direction = free_direction(&self.taken(place));
            let gap = if point.has_dot() {
                DOT + GAP - 1.0
            } else {
                GAP
            };
            let size = self.pen.measure(&name, Type::Label);
            // There, or as near to it as something is free, first close and then farther away.
            let turned = |n: u8| {
                let off = f32::from(n.div_ceil(2)) * PI / 8.0;
                direction + if n.is_multiple_of(2) { off } else { -off }
            };
            let around = |gap: f32| (0..16).map(move |n| (gap, turned(n)));
            let places = around(gap).chain(around(gap + 8.0));
            let places: Vec<At> = places.map(|(g, d)| beside(place, d, g, size)).collect();
            let at = self.room.find(&places, size);
            self.room.text(at, size);
            self.pen
                .text(at, Anchor::Middle, &name, Type::Label, Tone::Ink);
        }
        if !name.is_empty() || point.has_dot() {
            let id = Id::new(format!("point/{at}"));
            let detail = self.where_it_is(point.id());
            self.pen.part(&id, name, detail, Area::Disc(place, 10.0));
            if point.is_free() {
                let unit = self.figure.unit();
                self.pen.movable_by(&id, unit, unit.map(step));
            }
        }
    }

    fn where_it_is(&self, id: &Id) -> String {
        let [x, y] = self.figure.place(id).unwrap_or_default();
        let number = |v: f64| self.pen.number(v, decimals(v));
        let (x, y) = (number(x), number(y));
        format!("({x} | {y})")
    }

    /// The directions in which lines leave a place.
    fn taken(&self, place: At) -> Vec<f32> {
        let mut taken = Vec::new();
        for side in &self.sides {
            side.leaves(place, &mut taken);
        }
        for mark in self.figure.marks() {
            match mark.kind() {
                Kind::Circle([center, on]) | Kind::Arc([center, on, _]) => {
                    let [center, on] = [center, on].map(|id| self.figure.drawn(id));
                    if (apart(center, place) - apart(center, on)).abs() < 1.0 {
                        let inward = angle(place, center);
                        taken.extend([inward, inward + FRAC_PI_2, inward - FRAC_PI_2]);
                    }
                }
                Kind::Angle(points) => {
                    let corner = self.corner(points);
                    if apart(corner.at, place) < 1.0 {
                        taken.push(corner.middle());
                    }
                }
                Kind::Length(ends) | Kind::Brace(ends) => {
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
        let text = mark.own_text().unwrap_or_default();
        // What a text stands for, such as "r = 2 cm".
        let equals = |text: &str, size: String| match text {
            "" => size,
            text => format!("{text} = {size}"),
        };
        let (name, detail) = match mark.kind() {
            Kind::Length(ends) => (format!("|{}|", points.concat()), self.measured(ends)),
            Kind::Segment(ends) => (points.concat(), equals(text, self.measured(ends))),
            Kind::Circle(ends) => {
                let center = points.first().copied().unwrap_or_default();
                let name = if text.is_empty() { center } else { text };
                (format!("⊙{name}"), equals("r", self.measured(ends)))
            }
            Kind::Curve(_) => {
                let curve = self.pen.words("curve", &[]);
                match text {
                    "" => (curve, String::new()),
                    text => (text.to_owned(), curve),
                }
            }
            _ => (points.concat(), text.to_owned()),
        };
        let area = if closed && mark.is_filled() {
            Area::Region(vec![shape])
        } else {
            let start = shape.first().copied().filter(|_| closed);
            Area::Along(shape.into_iter().chain(start).collect())
        };
        self.pen
            .part(&Id::new(format!("mark/{at}")), name, detail, area);
    }

    fn part_of_angle(&mut self, mark: &FigureMark, corner: &Corner, area: Vec<At>) {
        let at = self
            .figure
            .marks()
            .iter()
            .position(|m| std::ptr::eq(m, mark));
        let points: Vec<&str> = mark.ends().iter().map(|id| self.name_of(id)).collect();
        let name = format!("∠{}", points.concat());
        let size = self.degrees(f64::from(corner.by.to_degrees()));
        let detail = match mark.own_text() {
            Some(text) => format!("{text} = {size}"),
            None => size,
        };
        let id = format!("mark/{}", at.unwrap_or_default());
        self.pen
            .part(&Id::new(id), name, detail, Area::Region(vec![area]));
    }

    /// Whether a point with a name stands on a line between its ends.
    fn names_between(&self, ends: &[Id; 2]) -> bool {
        let [a, b] = self.drawn(ends);
        let points = self.figure.points().iter();
        let mut named = points.filter(|p| !p.shown_name().is_empty() && !ends.contains(p.id()));
        named.any(|p| {
            let at = self.figure.drawn(p.id());
            apart(a, at) + apart(at, b) < apart(a, b) + 0.1
        })
    }

    fn name_of<'n>(&'n self, id: &'n Id) -> &'n str {
        match self.figure.point(id).map(super::FigurePoint::shown_name) {
            Some("") | None => id.as_str(),
            Some(name) => name,
        }
    }
}

/// The straight lines of a figure that names of points keep clear of.
fn sides(figure: &Figure) -> Vec<Side> {
    let mut sides = Vec::new();
    for mark in figure.marks() {
        let endless = matches!(mark.kind(), Kind::Line(_));
        let mut points: Vec<At> = match mark.kind() {
            Kind::Segment(ends) | Kind::Arrow(ends) | Kind::Line(ends) => {
                ends.iter().map(|id| figure.drawn(id)).collect()
            }
            Kind::Polygon(corners) => corners.iter().map(|id| figure.drawn(id)).collect(),
            Kind::Curve(values) if values.len() <= LOOKED_AT => {
                values.iter().map(|at| figure.screen(*at)).collect()
            }
            _ => continue,
        };
        if matches!(mark.kind(), Kind::Polygon(_)) {
            points.extend(points.first().copied());
        }
        let pairs = points.windows(2);
        sides.extend(pairs.filter_map(|pair| Side::new(pair[0], pair[1], endless)));
    }
    if let Some(axes) = figure.school_axes() {
        let zero = figure.screen(axes.origin());
        let ends = [[1.0, 0.0], [0.0, 1.0]].map(|way| add(zero, way, 100.0));
        sides.extend(
            ends.into_iter()
                .filter_map(|end| Side::new(zero, end, true)),
        );
    }
    sides
}

/// Where a text stands beside a line: at its middle or a little off it, else on the other side.
fn along(a: At, b: At, side: f32) -> [(At, f32); 6] {
    let at = |share: f32| [0, 1].map(|n| a[n] + (b[n] - a[n]) * share);
    let [middle, less, more, ..] = SLIDES;
    [
        (at(middle), side),
        (at(less), side),
        (at(more), side),
        (at(middle), side + PI),
        (at(less), side + PI),
        (at(more), side + PI),
    ]
}

/// The square of a right angle, from one side over its outer corner to the other, and the corner.
fn square(corner: &Corner) -> [At; 4] {
    let long = SQUARE.min(corner.side * 0.4);
    let (a, b) = (way(corner.from), way(corner.from + corner.by));
    let first = add(corner.at, a, long);
    [
        first,
        add(first, b, long),
        add(corner.at, b, long),
        corner.at,
    ]
}

/// A curly brace beside a line.
fn brace(a: At, b: At, side: f32, distance: f32) -> Vec<At> {
    let (long, half) = (apart(a, b), BRACE_TIP / 2.0);
    let (forward, out) = (way(angle(a, b)), way(side));
    let bend = BRACE_TIP.min(long / 4.0);
    let at = |along: f32, off: f32| add(add(a, forward, along), out, distance + off);
    // Quarters of a circle, each pulled by the corner around which it goes.
    let bow = |from: At, corner: f32, to: At| {
        let corner = at(corner, half);
        bezier(from, corner, corner, to)
    };
    let middle = long / 2.0;
    [
        bow(at(0.0, 0.0), 0.0, at(bend, half)),
        bow(at(middle - bend, half), middle, at(middle, BRACE_TIP)),
        bow(at(middle, BRACE_TIP), middle, at(middle + bend, half)),
        bow(at(long - bend, half), long, at(long, 0.0)),
    ]
    .concat()
}
