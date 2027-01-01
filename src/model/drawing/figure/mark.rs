//! What joins, fills and measures the points of a figure.

use super::{Figure, distance};
use crate::model::base::Id;

/// How a mark is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FigureTone {
    /// In the color of the text.
    #[default]
    Plain,
    /// Quieter, for what only helps to construct the figure.
    Help,
    /// In one of the colors of a series, for what the figure is about.
    Series(u8),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Segment([Id; 2]),
    Line([Id; 2]),
    Arrow([Id; 2]),
    Polygon(Vec<Id>),
    /// The center and a point on it.
    Circle([Id; 2]),
    /// The center, the point where it begins, and a point in the direction of its end.
    Arc([Id; 3]),
    /// The second point is where the angle is.
    Angle([Id; 3]),
    Equal([Id; 2], u8),
    Length([Id; 2]),
    Brace([Id; 2]),
    Curve(Vec<[f64; 2]>),
}

/// One line, area, angle or measure of a [`Figure`].
#[derive(Clone, Debug, PartialEq)]
pub struct FigureMark {
    kind: Kind,
    text: Option<String>,
    tone: FigureTone,
    dashed: bool,
    filled: bool,
    other_side: bool,
    /// What a text says about a curve: its formula and where it begins and ends.
    formula: Option<(String, [f64; 2])>,
}

/// The steps of a curve that is drawn from a function.
const STEPS: u32 = 400;

fn ids<const N: usize>(points: [&str; N]) -> [Id; N] {
    points.map(Id::new)
}

impl FigureMark {
    fn new(kind: Kind) -> FigureMark {
        FigureMark {
            kind,
            text: None,
            tone: FigureTone::Plain,
            dashed: false,
            filled: false,
            other_side: false,
            formula: None,
        }
    }

    /// A line from one point to another.
    pub fn segment(ends: [&str; 2]) -> FigureMark {
        FigureMark::new(Kind::Segment(ids(ends)))
    }

    /// A line through two points that goes on a little beyond both.
    pub fn line(through: [&str; 2]) -> FigureMark {
        FigureMark::new(Kind::Line(ids(through)))
    }

    /// An arrow from one point to another, such as a vector.
    pub fn arrow(ends: [&str; 2]) -> FigureMark {
        FigureMark::new(Kind::Arrow(ids(ends)))
    }

    /// A closed line through points.
    pub fn polygon(corners: &[&str]) -> FigureMark {
        FigureMark::new(Kind::Polygon(
            corners.iter().copied().map(Id::new).collect(),
        ))
    }

    /// A circle about `center` through another point.
    pub fn circle(center: &str, through: &str) -> FigureMark {
        FigureMark::new(Kind::Circle(ids([center, through])))
    }

    /// The part of a circle about `center` from the point `from` against the clock to the direction
    /// of `to`.
    pub fn arc(center: &str, from: &str, to: &str) -> FigureMark {
        FigureMark::new(Kind::Arc(ids([center, from, to])))
    }

    /// The smaller angle at `sides[1]`, with its size in degrees unless it gets a text. A right
    /// angle is drawn as a square.
    pub fn angle(sides: [&str; 3]) -> FigureMark {
        FigureMark::new(Kind::Angle(ids(sides)))
    }

    /// Short strokes across a line, which say that lines with as many of them are equally long:
    /// from one to four.
    pub fn equal(ends: [&str; 2], strokes: u8) -> FigureMark {
        FigureMark::new(Kind::Equal(ids(ends), strokes.clamp(1, 4)))
    }

    /// The length between two points beside them, with its number unless it gets a text.
    pub fn length(ends: [&str; 2]) -> FigureMark {
        FigureMark::new(Kind::Length(ids(ends)))
    }

    /// A brace beside two points with a text at its tip.
    pub fn brace(ends: [&str; 2], text: impl Into<String>) -> FigureMark {
        FigureMark::new(Kind::Brace(ids(ends))).text(text)
    }

    /// A line through values. It has a gap at each that is not finite, and ends at the axes if the
    /// figure has some.
    pub fn curve(values: Vec<[f64; 2]>) -> FigureMark {
        FigureMark::new(Kind::Curve(values))
    }

    /// The curve of a function between two values of x. It has a gap where the function jumps, for
    /// example at a pole.
    pub fn function(range: [f64; 2], f: impl Fn(f64) -> f64) -> FigureMark {
        let [from, to] = range;
        let x = |step: u32| from + (to - from) * f64::from(step) / f64::from(STEPS);
        let mut values: Vec<[f64; 2]> = Vec::with_capacity(STEPS as usize + 1);
        for at in (0..=STEPS).map(|s| [x(s), f(x(s))]) {
            if values.last().is_some_and(|last| jumps(&f, *last, at)) {
                values.push([at[0], f64::NAN]);
            }
            values.push(at);
        }
        FigureMark::curve(values)
    }

    /// The same, drawn from this formula.
    pub(super) fn drawn_by(mut self, formula: &str, range: [f64; 2]) -> FigureMark {
        self.formula = Some((formula.to_owned(), range));
        self
    }

    pub(super) fn formula(&self) -> Option<(&str, [f64; 2])> {
        let (formula, range) = self.formula.as_ref()?;
        Some((formula, *range))
    }

    /// The text of the mark.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> FigureMark {
        self.text = Some(text.into());
        self
    }

    /// How it is drawn.
    #[must_use]
    pub fn tone(mut self, tone: FigureTone) -> FigureMark {
        self.tone = tone;
        self
    }

    /// Dashes instead of a whole line.
    #[must_use]
    pub fn dashed(mut self) -> FigureMark {
        self.dashed = true;
        self
    }

    /// Fills a polygon, a circle or an angle lightly in its color.
    #[must_use]
    pub fn filled(mut self) -> FigureMark {
        self.filled = true;
        self
    }

    /// Puts a text, a length or a brace on the other side of its line. By itself it stands away
    /// from the middle of the figure.
    #[must_use]
    pub fn other_side(mut self) -> FigureMark {
        self.other_side = true;
        self
    }

    pub(crate) fn kind(&self) -> &Kind {
        &self.kind
    }

    pub(crate) fn own_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    pub(crate) fn drawn_tone(&self) -> FigureTone {
        self.tone
    }

    pub(crate) fn is_dashed(&self) -> bool {
        self.dashed
    }

    pub(crate) fn is_filled(&self) -> bool {
        self.filled
    }

    pub(crate) fn is_turned(&self) -> bool {
        self.other_side
    }

    /// The points that it needs.
    pub(crate) fn ends(&self) -> &[Id] {
        match &self.kind {
            Kind::Segment(ends)
            | Kind::Line(ends)
            | Kind::Arrow(ends)
            | Kind::Circle(ends)
            | Kind::Equal(ends, _)
            | Kind::Length(ends)
            | Kind::Brace(ends) => ends,
            Kind::Arc(points) | Kind::Angle(points) => points,
            Kind::Polygon(corners) => corners,
            Kind::Curve(_) => &[],
        }
    }

    /// Two points each that must not stand in one place.
    pub(super) fn pairs(&self) -> Vec<[&Id; 2]> {
        match &self.kind {
            Kind::Arc([center, a, b]) | Kind::Angle([a, center, b]) => {
                vec![[center, a], [center, b]]
            }
            Kind::Polygon(_) | Kind::Curve(_) => Vec::new(),
            _ => match self.ends() {
                [a, b] => vec![[a, b]],
                _ => Vec::new(),
            },
        }
    }

    pub(super) fn curve_values(&self) -> &[[f64; 2]] {
        match &self.kind {
            Kind::Curve(values) => values,
            _ => &[],
        }
    }

    pub(super) fn values(&self) -> usize {
        match &self.kind {
            Kind::Polygon(corners) => corners.len(),
            _ => self.curve_values().len(),
        }
    }

    /// Whether a curve has a place at all.
    pub(super) fn is_finite(&self) -> bool {
        let values = self.curve_values();
        values.is_empty() || values.iter().any(|v| v.iter().all(|v| v.is_finite()))
    }

    /// Whether two different units would distort it.
    pub(super) fn needs_equal(&self) -> bool {
        let kind = &self.kind;
        matches!(
            kind,
            Kind::Circle(_) | Kind::Arc(_) | Kind::Angle(_) | Kind::Length(_)
        )
    }

    /// How far a circle reaches from the origin.
    pub(super) fn radius(&self, figure: &Figure) -> Option<f64> {
        let (Kind::Circle([center, on]) | Kind::Arc([center, on, _])) = &self.kind else {
            return None;
        };
        let center = figure.place(center)?;
        Some(distance(center, figure.place(on)?) + distance(center, [0.0; 2]))
    }
}

/// Whether a function jumps between two places. Halving the way again and again makes the difference
/// of a steep line small, but not that of a jump.
fn jumps(f: impl Fn(f64) -> f64, mut a: [f64; 2], mut b: [f64; 2]) -> bool {
    let difference = (b[1] - a[1]).abs();
    // Less than that may be rounding.
    let least = a[1].abs().max(b[1].abs()).max(1.0) * 1e-9;
    if !difference.is_finite() || difference <= least {
        return false;
    }
    for _ in 0..40 {
        let x = f64::midpoint(a[0], b[0]);
        let middle = [x, f(x)];
        if !middle[1].is_finite() {
            return true;
        }
        if (middle[1] - a[1]).abs() > (b[1] - middle[1]).abs() {
            b = middle;
        } else {
            a = middle;
        }
        if (b[1] - a[1]).abs() < difference * 0.7 {
            return false;
        }
    }
    true
}
