//! Points and how they are constructed from others.

use super::{cross, distance, dot, is_same, minus};
use crate::model::base::{Id, ModelError};

/// How a point gets its place.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Place {
    At([f64; 2]),
    Between([Id; 2], f64),
    Turned([Id; 2], f64),
    Foot(Id, [Id; 2]),
    Crossing([Id; 2], [Id; 2]),
    OnCircle([Id; 2], [Id; 2]),
    Circles([Id; 2], [Id; 2]),
}

/// A point of a [`Figure`](super::Figure). It shows its identity as its name unless it gets another
/// one.
#[derive(Clone, Debug, PartialEq)]
pub struct FigurePoint {
    id: Id,
    name: String,
    dot: bool,
    place: Place,
}

fn ids(pair: [&str; 2]) -> [Id; 2] {
    pair.map(Id::new)
}

impl FigurePoint {
    fn new(id: impl Into<String>, place: Place) -> FigurePoint {
        let id = id.into();
        FigurePoint {
            name: id.clone(),
            id: Id::new(id),
            dot: false,
            place,
        }
    }

    /// A point at x and y.
    pub fn at(id: impl Into<String>, place: [f64; 2]) -> FigurePoint {
        FigurePoint::new(id, Place::At(place))
    }

    /// A point on the line through two others: at the first for `part` 0, at the second for 1, in
    /// the middle for 0.5, and beyond them for less than 0 or more than 1.
    pub fn between(id: impl Into<String>, ends: [&str; 2], part: f64) -> FigurePoint {
        FigurePoint::new(id, Place::Between(ids(ends), part))
    }

    /// The point `from`, turned about another one by an angle in degrees, against the clock.
    pub fn turned(id: impl Into<String>, from: &str, about: &str, degrees: f64) -> FigurePoint {
        FigurePoint::new(id, Place::Turned(ids([from, about]), degrees))
    }

    /// Where the line through `line` is nearest to the point `of`.
    pub fn foot(id: impl Into<String>, of: &str, line: [&str; 2]) -> FigurePoint {
        FigurePoint::new(id, Place::Foot(Id::new(of), ids(line)))
    }

    /// Where two lines cross, each through two points.
    pub fn crossing(id: impl Into<String>, a: [&str; 2], b: [&str; 2]) -> FigurePoint {
        FigurePoint::new(id, Place::Crossing(ids(a), ids(b)))
    }

    /// Where the line from `line[0]` to `line[1]` leaves a circle. The circle is given by its center
    /// and a point on it.
    pub fn on_circle(id: impl Into<String>, circle: [&str; 2], line: [&str; 2]) -> FigurePoint {
        FigurePoint::new(id, Place::OnCircle(ids(circle), ids(line)))
    }

    /// Where two circles cross, each given by its center and a point on it: on the left on the way
    /// from the first center to the second.
    pub fn circles(id: impl Into<String>, a: [&str; 2], b: [&str; 2]) -> FigurePoint {
        FigurePoint::new(id, Place::Circles(ids(a), ids(b)))
    }

    /// The name that it shows; an empty one shows nothing.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> FigurePoint {
        self.name = name.into();
        self
    }

    /// Draws a dot, for a point that stands on its own or that the figure is about.
    #[must_use]
    pub fn dot(mut self) -> FigurePoint {
        self.dot = true;
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The name that it shows.
    pub fn shown_name(&self) -> &str {
        &self.name
    }

    pub(crate) fn has_dot(&self) -> bool {
        self.dot
    }

    /// Whether its place is given and not constructed from others, so that the user can drag it.
    pub fn is_free(&self) -> bool {
        matches!(self.place, Place::At(_))
    }

    pub(super) fn way(&self) -> &Place {
        &self.place
    }

    /// Computes its place from the points before it.
    pub(super) fn place(
        &self,
        found: &dyn Fn(&Id) -> Result<[f64; 2], ModelError>,
    ) -> Result<[f64; 2], ModelError> {
        let two = |pair: &[Id; 2]| Ok::<_, ModelError>([found(&pair[0])?, found(&pair[1])?]);
        match &self.place {
            Place::At(at) => Ok(*at),
            Place::Between(ends, part) => {
                let [a, b] = two(ends)?;
                Ok(along(a, minus(b, a), *part))
            }
            Place::Turned(ends, degrees) => {
                let [from, about] = two(ends)?;
                let arm = minus(from, about);
                let (sin, cos) = degrees.to_radians().sin_cos();
                let turned = [arm[0] * cos - arm[1] * sin, arm[0] * sin + arm[1] * cos];
                Ok(along(about, turned, 1.0))
            }
            Place::Foot(of, line) => {
                let (of, [a, b]) = (found(of)?, two(line)?);
                let way = direction(a, b)?;
                Ok(along(a, way, dot(minus(of, a), way)))
            }
            Place::Crossing(first, second) => crossing(two(first)?, two(second)?),
            Place::OnCircle(circle, line) => on_circle(two(circle)?, two(line)?),
            Place::Circles(first, second) => circles(two(first)?, two(second)?),
        }
    }
}

fn along(from: [f64; 2], way: [f64; 2], part: f64) -> [f64; 2] {
    [from[0] + way[0] * part, from[1] + way[1] * part]
}

/// The direction from one place to another, of length 1.
fn direction(a: [f64; 2], b: [f64; 2]) -> Result<[f64; 2], ModelError> {
    if is_same(a, b) {
        return Err(ModelError::InvalidDomain);
    }
    let long = distance(a, b);
    Ok(minus(b, a).map(|v| v / long))
}

fn crossing([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> Result<[f64; 2], ModelError> {
    let (first, second) = (direction(a, b)?, direction(c, d)?);
    let turn = cross(first, second);
    if turn.abs() < 1e-9 {
        return Err(ModelError::InvalidDomain);
    }
    Ok(along(a, first, cross(minus(c, a), second) / turn))
}

fn on_circle(
    [center, through]: [[f64; 2]; 2],
    [a, b]: [[f64; 2]; 2],
) -> Result<[f64; 2], ModelError> {
    let way = direction(a, b)?;
    let middle = dot(minus(center, a), way);
    let radius = distance(center, through);
    let off = distance(along(a, way, middle), center);
    let half = half_chord(radius, off)?;
    Ok(along(a, way, middle + half))
}

fn circles([a, on_a]: [[f64; 2]; 2], [b, on_b]: [[f64; 2]; 2]) -> Result<[f64; 2], ModelError> {
    let way = direction(a, b)?;
    let (ra, rb, apart) = (distance(a, on_a), distance(b, on_b), distance(a, b));
    let middle = (apart * apart + ra * ra - rb * rb) / (2.0 * apart);
    let half = half_chord(ra, middle)?;
    Ok(along(along(a, way, middle), [-way[1], way[0]], half))
}

/// Half of the line inside a circle at a distance from its center. A line that touches the circle
/// may miss it by rounding.
fn half_chord(radius: f64, off: f64) -> Result<f64, ModelError> {
    let left = (radius - off.abs()) * (radius + off.abs());
    if left < -1e-9 * radius * radius || radius == 0.0 {
        return Err(ModelError::InvalidDomain);
    }
    Ok(left.max(0.0).sqrt())
}
