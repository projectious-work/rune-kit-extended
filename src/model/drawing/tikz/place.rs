//! Places: coordinates in their ways of writing, and where the lines meet the outlines of nodes. Here y
//! grows upwards, as in TikZ.

use super::Fault;
use super::bit::{Bit, Walk, close, letters};
use super::calc::{self, NUMBER, Value};
use super::run::Machine;
use super::style::{Style, direction};

pub(super) type Point = [f64; 2];

pub(super) const COORDINATE: &str = "Write a place, such as (1,2), (30:2) or the name of a node.";
const NO_NODE: &str = "There is no node with this name before this line.";
const NO_ANCHOR: &str = "A node has no place with this name.";
const DEEP: &str = "Places in three dimensions are not known here.";
const SYSTEM: &str = "This way to write a place is not known here.";

/// How places are moved, turned and scaled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Matrix {
    /// Where one point to the right and one upwards lead.
    pub(super) axes: [Point; 2],
    pub(super) shift: Point,
}

impl Matrix {
    pub(super) const SAME: Matrix = Matrix {
        axes: [[1.0, 0.0], [0.0, 1.0]],
        shift: [0.0, 0.0],
    };

    /// A direction without the shift.
    pub(super) fn turn(&self, [x, y]: Point) -> Point {
        [0, 1].map(|i| self.axes[0][i] * x + self.axes[1][i] * y)
    }

    pub(super) fn apply(&self, at: Point) -> Point {
        plus(self.turn(at), self.shift)
    }

    /// The place that leads here.
    pub(super) fn back(&self, at: Point) -> Point {
        let [[a, b], [c, d]] = self.axes;
        let [x, y] = minus(at, self.shift);
        let size = a * d - b * c;
        if size == 0.0 {
            return [x, y];
        }
        [(d * x - c * y) / size, (a * y - b * x) / size]
    }

    /// The same with other axes within it.
    pub(super) fn within(&mut self, axes: [Point; 2]) {
        self.axes = axes.map(|axis| self.turn(axis));
    }

    pub(super) fn moved(&mut self, by: Point) {
        self.shift = self.apply(by);
    }
}

pub(super) fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn times(a: Point, by: f64) -> Point {
    a.map(|v| v * by)
}

pub(super) fn polar(degrees: f64, long: f64) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [long * cos, long * sin]
}

/// The angle of a direction in degrees.
pub(super) fn angle([x, y]: Point) -> f64 {
    y.atan2(x).to_degrees()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Form {
    #[default]
    Rectangle,
    Circle,
    Ellipse,
    Diamond,
    /// Only a place.
    Point,
}

/// The outline of a node.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub(super) at: Point,
    /// Half its width and height.
    pub(super) half: Point,
    pub(super) shape: Form,
}

impl Frame {
    /// Where a line from its middle in this direction leaves it.
    pub(super) fn border(&self, way: Point) -> Point {
        let [w, h] = self.half;
        let [x, y] = way;
        let long = x.hypot(y);
        if long == 0.0 || w == 0.0 || h == 0.0 {
            return self.at;
        }
        let share = match self.shape {
            Form::Point => 0.0,
            Form::Rectangle => 1.0 / (x.abs() / w).max(y.abs() / h),
            Form::Circle | Form::Ellipse => 1.0 / (x / w).hypot(y / h),
            Form::Diamond => 1.0 / (x.abs() / w + y.abs() / h),
        };
        plus(self.at, times(way, share))
    }

    /// The place on its edge in one of eight directions, each part of which is -1, 0 or 1.
    pub(super) fn side(&self, [x, y]: Point) -> Point {
        let corner = x != 0.0 && y != 0.0;
        let share = match self.shape {
            Form::Point => 0.0,
            Form::Circle | Form::Ellipse if corner => std::f64::consts::FRAC_1_SQRT_2,
            Form::Diamond if corner => 0.5,
            _ => 1.0,
        };
        let [w, h] = self.half;
        plus(self.at, [x * w * share, y * h * share])
    }

    fn anchor(&self, name: &str) -> Option<Point> {
        if matches!(name, "center" | "base" | "mid" | "text") {
            return Some(self.at);
        }
        if let Some(way) = compass(name) {
            return Some(self.side(way));
        }
        let degrees = calc::plain(name).ok()?;
        Some(self.border(polar(degrees, 1.0)))
    }
}

/// The direction of a side by its name on a map.
pub(super) fn compass(name: &str) -> Option<Point> {
    let mut words = name.split_whitespace();
    let (mut way, mut some) = ([0.0, 0.0], false);
    let first = words.next()?;
    let words = [Some(first), words.next(), words.next()];
    if words[2].is_some() {
        return None;
    }
    for word in words.into_iter().flatten() {
        match word {
            "north" if !some => way[1] = 1.0,
            "south" if !some => way[1] = -1.0,
            "east" if way[0] == 0.0 => way[0] = 1.0,
            "west" if way[0] == 0.0 => way[0] = -1.0,
            // What lies on the line of the letters is at half the height here.
            "base" | "mid" if !some => {}
            _ => return None,
        }
        some = true;
    }
    Some(way)
}

/// A place of a path, with the node whose middle it is.
#[derive(Clone, Debug)]
pub(super) struct Spot {
    pub(super) at: Point,
    pub(super) node: Option<(String, Frame)>,
}

impl Spot {
    pub(super) fn free(at: Point) -> Spot {
        Spot { at, node: None }
    }

    /// Where a line in this direction begins or ends.
    pub(super) fn border(&self, way: Point) -> Point {
        let node = self.node.as_ref();
        node.map_or(self.at, |(_, frame)| frame.border(way))
    }
}

/// Numbers without a unit count along the axes of the style, and lengths on the sheet.
fn along(value: Value, style: &Style, axis: usize) -> Point {
    if value.unit {
        let mut way = [0.0, 0.0];
        way[axis] = value.long(1.0);
        way
    } else {
        times(style.units[axis], value.number)
    }
}

impl Machine<'_> {
    pub(super) fn value(&mut self, bit: &Bit) -> Result<Value, Fault> {
        self.work.spend(bit.text().len() + 1, || bit.place())?;
        calc::value(bit.text()).map_err(|words| Fault::new(bit.trim().place(), words))
    }

    /// A number without a unit.
    pub(super) fn number(&mut self, bit: &Bit) -> Result<f64, Fault> {
        self.value(bit).map(|value| value.number)
    }

    /// A length; without a unit it counts in `one`.
    pub(super) fn long(&mut self, bit: &Bit, one: f64) -> Result<f64, Fault> {
        self.value(bit).map(|value| value.long(one))
    }

    /// What a length is to the right (0) or upwards (1).
    pub(super) fn along(&mut self, bit: &Bit, style: &Style, axis: usize) -> Result<Point, Fault> {
        self.value(bit).map(|value| along(value, style, axis))
    }

    /// The same for one length, which counts for both axes, or for two with `and` between them.
    pub(super) fn pair_along(
        &mut self,
        bit: &Bit,
        style: &Style,
        axes: [usize; 2],
    ) -> Result<[Point; 2], Fault> {
        let (a, b) = match bit.cut(" and ") {
            Some((a, b)) => (self.value(&a)?, self.value(&b)?),
            None => self.value(bit).map(|both| (both, both))?,
        };
        Ok([along(a, style, axes[0]), along(b, style, axes[1])])
    }

    /// The place at which a path goes on: `(..)`, `+(..)` or `++(..)`.
    pub(super) fn spot(
        &mut self,
        walk: &mut Walk,
        from: &mut Point,
        style: &Style,
    ) -> Result<Spot, Fault> {
        let moves = walk.takes("++");
        let beside = moves || walk.takes("+");
        let inside = walk.group('(')?;
        let inside = inside.ok_or_else(|| walk.wrong(COORDINATE))?;
        if beside {
            let way = self.local(&inside, style)?;
            let at = plus(*from, style.matrix.turn(way));
            if moves {
                *from = at;
            }
            return Ok(Spot::free(at));
        }
        let spot = self.named_or_local(&inside, style)?;
        *from = spot.at;
        Ok(spot)
    }

    fn named_or_local(&mut self, inside: &Bit, style: &Style) -> Result<Spot, Fault> {
        let name = inside.trim();
        if let Some(frame) = self.nodes.get(name.text()).copied() {
            self.work.spend(name.text().len(), || name.place())?;
            let node = (frame.shape != Form::Point).then(|| (name.text().to_owned(), frame));
            return Ok(Spot { at: frame.at, node });
        }
        let at = self.local(inside, style)?;
        Ok(Spot::free(style.matrix.apply(at)))
    }

    /// A place before the shift and scale of the path.
    pub(super) fn local(&mut self, inside: &Bit, style: &Style) -> Result<Point, Fault> {
        self.deeper(inside, |own| own.local_place(inside, style))
    }

    fn local_place(&mut self, inside: &Bit, style: &Style) -> Result<Point, Fault> {
        self.work
            .spend(inside.text().len() + 1, || inside.place())?;
        let inside = inside.trim();
        let text = inside.text();
        if text.starts_with('[') {
            let end = close(text, 0).ok_or_else(|| Fault::new(inside.place(), COORDINATE))?;
            let mut own = style.clone();
            self.apply(&mut own, &inside.part(1..end), 0)?;
            let rest = inside.part(end + 1..text.len());
            let at = self.local(&rest, style)?;
            // A node is moved on the sheet, and any other place within the path.
            let moved = own.matrix.apply(at);
            return Ok(style.matrix.back(moved));
        }
        if let Some(sum) = text.strip_prefix('$').and_then(|t| t.strip_suffix('$')) {
            return self.sum(&inside.part(1..1 + sum.len()), style);
        }
        for (sign, upright) in [("|-", true), ("-|", false)] {
            if let Some((a, b)) = inside.cut(sign) {
                let a = self.local(&a.bare_place(), style)?;
                let b = self.local(&b.bare_place(), style)?;
                return Ok(if upright { [a[0], b[1]] } else { [b[0], a[1]] });
            }
        }
        let name = self.nodes.get(text).copied();
        if let Some(frame) = name {
            return Ok(style.matrix.back(frame.at));
        }
        if text.contains(" cs:") {
            return Err(Fault::new(inside.place(), SYSTEM));
        }
        let parts = inside.split(',');
        if let [x, y] = parts.as_slice() {
            let (x, y) = (self.value(&x.bare())?, self.value(&y.bare())?);
            return Ok(plus(along(x, style, 0), along(y, style, 1)));
        }
        if parts.len() > 2 {
            return Err(Fault::new(inside.place(), DEEP));
        }
        if let Some((turn, far)) = inside.cut(":") {
            let named = direction(turn.trim().text()).map(angle);
            let degrees = match named {
                Some(degrees) => degrees,
                None => self.number(&turn.bare())?,
            };
            let [x, y] = self.pair_along(&far, style, [0, 1])?;
            let way = polar(degrees, 1.0);
            return Ok(plus(times(x, way[0]), times(y, way[1])));
        }
        if let Some(dot) = text.rfind('.') {
            let frame = self.nodes.get(text[..dot].trim()).copied();
            if let Some(frame) = frame {
                let at = frame.anchor(text[dot + 1..].trim());
                let at =
                    at.ok_or_else(|| Fault::new(inside.place_of(dot + 1..text.len()), NO_ANCHOR))?;
                return Ok(style.matrix.back(at));
            }
        }
        let words = if letters(text).is_empty() {
            COORDINATE
        } else {
            NO_NODE
        };
        Err(Fault::new(inside.place(), words))
    }

    /// A calculation with places: `(a)!0.5!(b) + 2*(1,0)`.
    fn sum(&mut self, inside: &Bit, style: &Style) -> Result<Point, Fault> {
        let mut walk = Walk::new(inside.clone());
        let mut sum = [0.0, 0.0];
        let mut first = true;
        while walk.peek().is_some() {
            let minus = walk.takes("-");
            if !minus && !walk.takes("+") && !first {
                return Err(walk.wrong(COORDINATE));
            }
            first = false;
            walk.skip();
            let mut by = if minus { -1.0 } else { 1.0 };
            if !walk.rest().starts_with('(') || factor(walk.rest()) {
                // A factor ends with a star before the bracket of the place.
                let rest = walk.rest();
                let long = rest.match_indices('*').map(|(at, _)| at);
                let mut long = long.filter(|at| rest[at + 1..].trim_start().starts_with('('));
                let long = long.next().ok_or_else(|| walk.wrong(COORDINATE))?;
                let own = walk.bit.part(walk.at..walk.at + long);
                by *= self.number(&own)?;
                walk.at += long + 1;
            }
            let mut at = self.bracket(&mut walk, style)?;
            while walk.takes("!") {
                at = self.between(at, &mut walk, style)?;
            }
            sum = plus(sum, times(at, by));
        }
        Ok(sum)
    }

    fn bracket(&mut self, walk: &mut Walk, style: &Style) -> Result<Point, Fault> {
        let inside = walk.group('(')?;
        let inside = inside.ok_or_else(|| walk.wrong(COORDINATE))?;
        self.local(&inside, style)
    }

    /// What follows `!`: a share of the way to another place, a length on it, or the nearest place.
    fn between(&mut self, a: Point, walk: &mut Walk, style: &Style) -> Result<Point, Fault> {
        walk.skip();
        let long = walk.rest().find('!');
        let long = long.ok_or_else(|| walk.wrong("Write it as: (a)!0.5!(b)"))?;
        let share = walk.bit.part(walk.at..walk.at + long);
        walk.at += long + 1;
        walk.skip();
        let turn = if walk.rest().starts_with('(') {
            0.0
        } else {
            let long = walk.rest().find(':');
            let long = long.ok_or_else(|| walk.wrong(COORDINATE))?;
            let own = walk.bit.part(walk.at..walk.at + long);
            walk.at += long + 1;
            self.number(&own)?
        };
        let b = self.bracket(walk, style)?;
        let way = minus(b, a);
        let far = way[0].hypot(way[1]);
        let share = share.trim();
        let by = if share.text().starts_with('(') && share.text().ends_with(')') {
            let inner = share.part(1..share.text().len() - 1);
            match self.local(&inner, style) {
                Ok(c) => {
                    let to = minus(c, a);
                    (to[0] * way[0] + to[1] * way[1]) / (far * far).max(f64::MIN_POSITIVE)
                }
                Err(fault) if fault.ends => return Err(fault),
                Err(_) => self.number(&share)?,
            }
        } else {
            let value = self.value(&share)?;
            if value.unit {
                value.long(1.0) / far.max(f64::MIN_POSITIVE)
            } else {
                value.number
            }
        };
        let degrees = angle(way) + turn;
        Ok(plus(a, polar(degrees, far * by)))
    }

    pub(super) fn check_number(&self, bit: &Bit, good: bool) -> Result<(), Fault> {
        good.then_some(())
            .ok_or_else(|| Fault::new(bit.place(), NUMBER))
    }
}

/// Whether the bracket at the beginning belongs to a factor, as in `(1+2)*(a)`.
fn factor(text: &str) -> bool {
    close(text, 0).is_some_and(|end| text[end + 1..].trim_start().starts_with('*'))
}

impl Bit {
    /// A part of `a |- b`, which may stand in brackets of its own.
    fn bare_place(&self) -> Bit {
        let own = self.trim();
        let text = own.text();
        if text.starts_with('(') && close(text, 0) == Some(text.len() - 1) {
            own.part(1..text.len() - 1)
        } else {
            own
        }
    }
}
