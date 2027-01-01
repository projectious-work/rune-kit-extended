//! Points in any order and rules over two axes of numbers: the chart of a measurement and the plot
//! of a function.

use std::f64::consts::PI;
use std::fmt;
use std::sync::Arc;

use super::{Formula, PARTS, VALUES, extent, limit, range, unique};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{Axis, Scale, Window};

/// Where a function is shown if nothing else says where.
const HOME: [f64; 2] = [-10.0, 10.0];
/// About how many places of a function the table lists.
const LISTED: u32 = 100;
/// At how many places a function is asked how high it goes.
const ASKED: usize = 600;
/// How much room there is around the data, as a share of their range.
const MARGIN: f64 = 0.05;
/// How much higher than its middle values a function may go before its ends are cut.
const WILD: f64 = 6.0;
/// How high a function is shown at most.
const FAR: f64 = 1e300;

/// The point of a number.
pub(crate) type PointOf = dyn Fn(f64) -> [f64; 2];

/// The points of a series as the table has them.
type Listed = Arc<[(f64, Option<f64>)]>;

/// How a series of points is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum XyMark {
    /// A sign for each point.
    #[default]
    Points,
    /// From point to point in the order of the points, which may go back and cross itself.
    Line,
    /// The line with its signs.
    Both,
    /// The line without corners: it bends at the points.
    Smooth,
    /// The line without corners, with its signs.
    SmoothBoth,
    /// Each value holds until the next point.
    Steps,
    /// A line from zero to each point.
    Stems,
}

/// A rule of the host that gives a place for a number. It is asked often and from the thread that
/// draws, so it should be quick and always give the same answer.
#[derive(Clone)]
struct Rule(Arc<dyn Fn(f64) -> [f64; 2] + Send + Sync>);

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rule")
    }
}

/// What a series is made of.
#[derive(Clone, Debug)]
enum Source {
    Points(Arc<[(f64, Option<f64>)]>),
    /// A height for each `x`.
    Function(Rule),
    /// A place for each number between two ends.
    Course(Rule, [f64; 2]),
}

/// What the color along a line stands for.
#[derive(Clone, Debug)]
enum Meaning {
    /// The height.
    Height,
    /// A value of each point.
    Values(Arc<[Option<f64>]>),
    /// A value of each place.
    Rule(PlaceValue),
}

/// A value for each place.
#[derive(Clone)]
struct PlaceValue(Arc<dyn Fn([f64; 2]) -> f64 + Send + Sync>);

impl fmt::Debug for PlaceValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Field")
    }
}

/// What the color along a line stands for, such as the speed along a way.
#[derive(Clone, Debug)]
pub struct Shade {
    title: String,
    unit: String,
    source: Meaning,
}

impl Shade {
    fn of(title: impl Into<String>, unit: impl Into<String>, source: Meaning) -> Shade {
        Shade {
            title: title.into(),
            unit: unit.into(),
            source,
        }
    }

    /// The height of the line itself.
    pub fn height() -> Shade {
        Shade::of("", "", Meaning::Height)
    }

    /// One value for each point, in the order of the points. Between two points the color goes from
    /// one to the other; beside a missing value the line has the color of a line without one.
    pub fn values(
        title: impl Into<String>,
        unit: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> Shade {
        Shade::of(title, unit, Meaning::Values(values.into()))
    }

    /// A value for each place `[x, y]`, such as the slope of a function there.
    pub fn rule(
        title: impl Into<String>,
        unit: impl Into<String>,
        f: impl Fn([f64; 2]) -> f64 + Send + Sync + 'static,
    ) -> Shade {
        Shade::of(title, unit, Meaning::Rule(PlaceValue(Arc::new(f))))
    }

    /// The name of the value; empty for the height.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// What stands after the value.
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// Whether the color says the same as the height.
    pub fn is_height(&self) -> bool {
        matches!(self.source, Meaning::Height)
    }

    /// The value of the point `at` or, without a list of values, of this place.
    pub fn at(&self, at: usize, place: [f64; 2]) -> Option<f64> {
        let value = match &self.source {
            Meaning::Height => place[1],
            Meaning::Values(values) => values.get(at).copied().flatten()?,
            Meaning::Rule(rule) => (rule.0)(place),
        };
        Some(value).filter(|v| v.is_finite())
    }
}

/// Points, a function or a course under one name.
#[derive(Clone, Debug)]
pub struct XySeries {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    mark: XyMark,
    source: Source,
    within: Option<[f64; 2]>,
    filled: Option<[f64; 2]>,
    shade: Option<Shade>,
}

impl XySeries {
    fn of(id: impl Into<String>, title: impl Into<String>, source: Source) -> XySeries {
        XySeries {
            id: Id::new(id),
            title: title.into(),
            mark: XyMark::default(),
            source,
            within: None,
            filled: None,
            shade: None,
        }
    }

    /// Points in the host's order. A `y` of `None` is missing and interrupts a line.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        points: impl Into<Arc<[(f64, Option<f64>)]>>,
    ) -> XySeries {
        XySeries::of(id, title, Source::Points(points.into()))
    }

    /// A function of `x`. Where its value is not finite it has a gap.
    pub fn function(
        id: impl Into<String>,
        title: impl Into<String>,
        f: impl Fn(f64) -> f64 + Send + Sync + 'static,
    ) -> XySeries {
        let rule = Rule(Arc::new(move |x| [x, f(x)]));
        XySeries::of(id, title, Source::Function(rule))
    }

    /// A formula of one variable, under its own text.
    pub fn formula(id: impl Into<String>, formula: Formula) -> XySeries {
        let title = formula.text().to_owned();
        XySeries::function(id, title, move |x| formula.at(x))
    }

    /// A course: `f` gives a place for each number from `from` to `to`, such as an angle or a time.
    pub fn course(
        id: impl Into<String>,
        title: impl Into<String>,
        [from, to]: [f64; 2],
        f: impl Fn(f64) -> [f64; 2] + Send + Sync + 'static,
    ) -> XySeries {
        XySeries::of(id, title, Source::Course(Rule(Arc::new(f)), [from, to]))
    }

    /// How many of the values are at most as large as each, from 0 to 1, as steps. Values that are
    /// missing or not finite are left out.
    pub fn cumulative(
        id: impl Into<String>,
        title: impl Into<String>,
        values: &[Option<f64>],
    ) -> XySeries {
        let mut values: Vec<f64> = values.iter().filter_map(|&v| super::finite(v)).collect();
        values.sort_by(f64::total_cmp);
        let all = values.len() as f64;
        let mut points: Vec<(f64, Option<f64>)> = Vec::new();
        points.extend(values.first().map(|&first| (first, Some(0.0))));
        for (i, &value) in values.iter().enumerate() {
            let share = Some((i + 1) as f64 / all);
            match points.last_mut() {
                // Equal values are one step.
                Some(last) if i > 0 && last.0.total_cmp(&value).is_eq() => last.1 = share,
                _ => points.push((value, share)),
            }
        }
        XySeries::new(id, title, points).mark(XyMark::Steps)
    }

    /// How points are drawn. A function and a course are lines either way.
    #[must_use]
    pub fn mark(mut self, mark: XyMark) -> XySeries {
        self.mark = mark;
        self
    }

    /// Draws a function only from one place to another.
    #[must_use]
    pub fn within(mut self, from: f64, to: f64) -> XySeries {
        self.within = Some([from, to]);
        self
    }

    /// Fills the area between zero and a function from one place to another, such as an integral.
    #[must_use]
    pub fn filled(mut self, from: f64, to: f64) -> XySeries {
        self.filled = Some([from, to]);
        self
    }

    /// Gives the line, or the signs of single points, a color that stands for a value.
    #[must_use]
    pub fn shaded(mut self, shade: Shade) -> XySeries {
        self.shade = Some(shade);
        self
    }

    /// What the color along the line stands for.
    pub fn shade(&self) -> Option<&Shade> {
        self.shade.as_ref()
    }

    /// How points are drawn.
    pub fn drawn_as(&self) -> XyMark {
        self.mark
    }

    /// Whether the picture of the series grows out of zero.
    fn grows(&self) -> bool {
        self.filled.is_some() || matches!(self.mark, XyMark::Stems | XyMark::Steps)
    }

    /// Whether the series is a rule and not a list of points.
    pub fn is_rule(&self) -> bool {
        !matches!(self.source, Source::Points(_))
    }

    /// Whether the series is a function of `x`, with one height for each place.
    pub fn is_function(&self) -> bool {
        matches!(self.source, Source::Function(_))
    }

    /// The ends of the filled area.
    pub fn area(&self) -> Option<[f64; 2]> {
        self.filled
    }

    /// The value of a function there, if the series is one that is drawn there and has one.
    pub fn at(&self, x: f64) -> Option<f64> {
        let Source::Function(rule) = &self.source else {
            return None;
        };
        let inside = self.within.is_none_or(|[from, to]| x >= from && x <= to);
        inside
            .then(|| (rule.0)(x)[1])
            .filter(|_| x.is_finite())
            .filter(|y| y.is_finite())
    }

    /// The rule and the numbers it is drawn for while the axis shows `x`.
    pub(crate) fn rule(&self, x: [f64; 2]) -> Option<(&PointOf, [f64; 2])> {
        match &self.source {
            Source::Points(_) => None,
            Source::Function(rule) => {
                let [from, to] = self.within.unwrap_or(x);
                let ends = [from.max(x[0]), to.min(x[1])];
                (ends[0] < ends[1]).then_some((&*rule.0, ends))
            }
            Source::Course(rule, ends) => Some((&*rule.0, *ends)),
        }
    }

    fn check(&self) -> Result<(), ModelError> {
        if let Source::Points(points) = &self.source
            && let Some(index) = points.iter().position(|p| !p.0.is_finite())
        {
            return Err(ModelError::NonFinite { index });
        }
        if let Source::Course(_, [from, to]) = &self.source {
            range(*from, *to)?;
        }
        if let Some(Meaning::Values(values)) = self.shade.as_ref().map(|s| &s.source) {
            let fits = matches!(&self.source, Source::Points(p) if p.len() == values.len());
            if !fits {
                return Err(ModelError::InvalidDomain);
            }
        }
        for [from, to] in [self.within, self.filled].into_iter().flatten() {
            range(from, to)?;
            if !self.is_function() {
                return Err(ModelError::InvalidDomain);
            }
        }
        Ok(())
    }
}

/// One axis of an [`Xy`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XyAxis {
    ends: Option<[f64; 2]>,
    log: bool,
    pi: bool,
}

impl XyAxis {
    /// An axis from one value to another; without this the data say.
    #[must_use]
    pub fn ends(mut self, from: f64, to: f64) -> XyAxis {
        self.ends = Some([from, to]);
        self
    }

    /// Positive numbers by their logarithm. A value of zero or below has no place there.
    #[must_use]
    pub fn log(mut self) -> XyAxis {
        self.log = true;
        self
    }

    /// Ticks at parts and multiples of π.
    #[must_use]
    pub fn in_pi(mut self) -> XyAxis {
        self.pi = true;
        self
    }

    /// Whether its ticks are parts and multiples of π.
    pub fn is_in_pi(&self) -> bool {
        self.pi && !self.log
    }

    /// The kind of the axis.
    pub fn kind(&self) -> Axis {
        if self.log { Axis::Log } else { Axis::Linear }
    }

    /// The ends that the host set.
    pub(crate) fn given(&self) -> Option<[f64; 2]> {
        self.ends
    }

    fn check(&self) -> Result<(), ModelError> {
        let Some([from, to]) = self.ends else {
            return Ok(());
        };
        range(from, to)?;
        if self.log && from <= 0.0 {
            return Err(ModelError::InvalidDomain);
        }
        Window::new(from, to).map(|_| ())
    }

    fn shows(&self, value: f64) -> bool {
        value.is_finite() && (!self.log || value > 0.0)
    }

    /// The ends with some room, so that no point lies on the frame.
    fn roomy(&self, [low, high]: [f64; 2]) -> Option<[f64; 2]> {
        let window = if self.log {
            let more = (high / low).powf(MARGIN).max(1.0);
            Window::readable(Axis::Log, low / more, high * more)
        } else {
            let more = (high - low) * MARGIN;
            Window::readable(Axis::Linear, low - more, high + more)
        };
        window.map(|w| [w.start(), w.end()])
    }
}

/// Series over two axes of numbers.
///
/// ```
/// use rune_kit_extended::model::chart::{SpecialSpec, Xy, XyAxis, XySeries};
///
/// let wave = XySeries::function("wave", "sin x / x", |x| x.sin() / x);
/// let plot = Xy::new(vec![wave])?.axes(XyAxis::default().ends(-20.0, 20.0), XyAxis::default())?;
/// let spec = SpecialSpec::new("A wave that fades", plot).axes("x", "y");
/// # let _ = spec;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct Xy {
    series: Vec<XySeries>,
    x: XyAxis,
    y: XyAxis,
    through_zero: bool,
    equal: bool,
    home: [[f64; 2]; 2],
    /// What the table lists of each series.
    listed: Vec<Listed>,
    /// The ends of the scale of colors, where a series has one.
    scale: Option<[f64; 2]>,
}

impl Xy {
    /// These series over two plain axes, whose ends follow from the points. Functions alone are
    /// shown from -10 to 10.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] for an `x`, by its position in its series,
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], and
    /// [`ModelError::InvalidDomain`] for values too far apart, ends without room between them, an
    /// area or ends of a series that is no function, a second series with a [`Shade`], and a
    /// [`Shade`] with another number of values than its series has points.
    pub fn new(series: Vec<XySeries>) -> Result<Xy, ModelError> {
        limit(series.len(), PARTS, "special.parts")?;
        let count = series.iter().fold(0_usize, |sum, s| match &s.source {
            Source::Points(points) => sum.saturating_add(points.len()),
            _ => sum,
        });
        limit(count, VALUES, "special.values")?;
        unique(series.iter().map(|s| &s.id))?;
        series.iter().try_for_each(XySeries::check)?;
        // Two scales of colors in one picture would need two legends, and could not be told apart.
        if series.iter().filter(|s| s.shade.is_some()).count() > 1 {
            return Err(ModelError::InvalidDomain);
        }
        Xy {
            series,
            x: XyAxis::default(),
            y: XyAxis::default(),
            through_zero: false,
            equal: false,
            home: [HOME; 2],
            listed: Vec::new(),
            scale: None,
        }
        .settled()
    }

    /// The same with these axes.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for ends without room between them, a logarithmic axis that
    /// does not begin above zero, and one with [`Xy::equal`].
    pub fn axes(mut self, x: XyAxis, y: XyAxis) -> Result<Xy, ModelError> {
        x.check()?;
        y.check()?;
        (self.x, self.y) = (x, y);
        self.settled()
    }

    /// Draws both axes through zero where that is in view, as on a blackboard, and not along the
    /// edges.
    #[must_use]
    pub fn through_zero(mut self) -> Xy {
        self.through_zero = true;
        self
    }

    /// Makes one unit as long on both axes, so that a circle is round.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] where an axis is logarithmic.
    pub fn equal(mut self) -> Result<Xy, ModelError> {
        self.equal = true;
        self.settled()
    }

    fn settled(mut self) -> Result<Xy, ModelError> {
        if self.equal && (self.x.log || self.y.log) {
            return Err(ModelError::InvalidDomain);
        }
        self.home = self.found()?;
        let [home, _] = self.home;
        let places = self.places(home);
        self.listed = self.series.iter().map(|s| listed(s, &places)).collect();
        self.scale = self.colored();
        Ok(self)
    }

    /// The ends of the scale of colors: the least and the largest value of the line where it is
    /// shown at first.
    fn colored(&self) -> Option<[f64; 2]> {
        let at = self.series.iter().position(|s| s.shade.is_some())?;
        let series = &self.series[at];
        let shade = series.shade.as_ref()?;
        let [x, y] = self.home;
        let in_view = |v: f64, [from, to]: [f64; 2]| v >= from && v <= to;
        let value = |(i, (px, py)): (usize, (f64, Option<f64>))| {
            let py = py.filter(|&py| self.shows(px, py))?;
            (in_view(px, x) && in_view(py, y)).then(|| shade.at(i, [px, py]))?
        };
        let ends = if series.is_function() {
            let scale = Scale::new(self.x.kind(), Window::new(x[0], x[1]).ok()?);
            let places = (0..=ASKED).map(|i| scale.value_at(i as f32, ASKED as f32));
            extent(
                places
                    .map(|x| (x, series.at(x)))
                    .enumerate()
                    .filter_map(value),
            )
        } else {
            extent(
                self.listed[at]
                    .iter()
                    .copied()
                    .enumerate()
                    .filter_map(value),
            )
        };
        Some(ends.map_or([0.0, 1.0], super::widened))
    }

    /// The round places over an axis from `from` to `to` that the table lists.
    fn places(&self, [from, to]: [f64; 2]) -> Vec<f64> {
        let by = if self.x.is_in_pi() { PI } else { 1.0 };
        let window = Window::new(from / by, to / by);
        window.map_or_else(
            |_| Vec::new(),
            |w| {
                let ticks = Scale::new(self.x.kind(), w).ticks(LISTED);
                // The product of a step has noise in its last digits.
                let clean = |v: f64| format!("{v:.11e}").parse().unwrap_or(v);
                ticks.values.iter().map(|&v| clean(v) * by).collect()
            },
        )
    }

    /// The ends of both axes that show all data.
    fn found(&self) -> Result<[[f64; 2]; 2], ModelError> {
        // Points, courses and the ends of functions say how wide the chart is.
        let mut places: Vec<[f64; 2]> = Vec::new();
        for s in &self.series {
            match &s.source {
                Source::Points(points) => {
                    places.extend(points.iter().filter_map(|&(x, y)| Some([x, y?])));
                    if s.mark == XyMark::Stems && !self.y.log {
                        places.extend(points.first().map(|p| [p.0, 0.0]));
                    }
                }
                Source::Course(rule, [from, to]) => {
                    let at = |i: usize| {
                        let along = i as f64 / ASKED as f64;
                        (rule.0)(from * (1.0 - along) + to * along)
                    };
                    places.extend((0..=ASKED).map(at));
                }
                Source::Function(_) => {}
            }
        }
        places.retain(|&[x, y]| self.x.shows(x) && self.y.shows(y));
        let ends = self.series.iter().filter_map(|s| s.within).flatten();
        let ends = ends.filter(|&v| self.x.shows(v));
        let xs: Vec<f64> = places.iter().map(|p| p[0]).chain(ends).collect();
        let nothing = if self.x.log { [0.1, 100.0] } else { HOME };
        let x = match self.x.ends {
            Some(ends) => ends,
            None if xs.is_empty() => nothing,
            None => extent(xs.into_iter())
                .and_then(|ends| self.x.roomy(ends))
                .ok_or(ModelError::InvalidDomain)?,
        };
        if let Some(y) = self.y.ends {
            return Ok([x, y]);
        }
        let mut heights: Vec<f64> = places.iter().map(|p| p[1]).collect();
        for s in &self.series {
            // So far apart that no axis reaches from one to the other are only values of functions
            // that nobody can read anyway.
            let heights_of = self.heights(s, x).into_iter();
            heights.extend(heights_of.map(|v| v.clamp(-FAR, FAR)));
            heights.extend(s.filled.filter(|_| !self.y.log).map(|_| 0.0));
        }
        if heights.is_empty() {
            return Ok([x, if self.y.log { [0.1, 10.0] } else { [-1.0, 1.0] }]);
        }
        let data = extent(heights.into_iter()).ok_or(ModelError::InvalidDomain)?;
        let mut y = self.y.roomy(data).ok_or(ModelError::InvalidDomain)?;
        // What grows out of zero stands on the axis, without air below it.
        if !self.y.log && self.series.iter().any(XySeries::grows) {
            if data[0] == 0.0 {
                y[0] = 0.0;
            }
            if data[1] == 0.0 {
                y[1] = 0.0;
            }
        }
        Ok([x, y])
    }

    /// The lowest and the highest value of a function to be shown: without the ends near a pole,
    /// beside which nothing else could be read.
    fn heights(&self, series: &XySeries, x: [f64; 2]) -> Vec<f64> {
        let kind = self.x.kind();
        let Ok(window) = Window::new(x[0], x[1]) else {
            return Vec::new();
        };
        let scale = Scale::new(kind, window);
        let at = |i: usize| series.at(scale.value_at(i as f32, ASKED as f32));
        let mut values: Vec<f64> = (0..=ASKED).filter_map(at).collect();
        values.retain(|&v| self.y.shows(v));
        values.sort_by(f64::total_cmp);
        let (Some(&low), Some(&high)) = (values.first(), values.last()) else {
            return Vec::new();
        };
        if self.y.log {
            return vec![low, high];
        }
        let part = |share: f64| values[((values.len() - 1) as f64 * share).round() as usize];
        let (a, middle, b) = (part(0.1), part(0.5), part(0.9));
        let most = WILD * (b - a) / 2.0;
        // A function that is flat almost everywhere has its peaks to show.
        if most <= 0.0 || !most.is_finite() {
            return vec![low, high];
        }
        vec![low.max(middle - most), high.min(middle + most)]
    }

    /// The series.
    pub fn series(&self) -> &[XySeries] {
        &self.series
    }

    /// The horizontal axis.
    pub fn x(&self) -> &XyAxis {
        &self.x
    }

    /// The vertical axis.
    pub fn y(&self) -> &XyAxis {
        &self.y
    }

    /// Whether the axes go through zero.
    pub fn is_through_zero(&self) -> bool {
        self.through_zero
    }

    /// Whether a unit is as long on both axes.
    pub fn is_equal(&self) -> bool {
        self.equal
    }

    /// The ends of the scale of colors, where a series has a [`Shade`].
    pub fn scale(&self) -> Option<[f64; 2]> {
        self.scale
    }

    /// The ends of the horizontal and of the vertical axis that show all data.
    pub fn home(&self) -> [[f64; 2]; 2] {
        self.home
    }

    /// The points of a series as the table lists them: those of the host, or a function at round
    /// places and a course at even steps.
    pub fn listed(&self, series: usize) -> &[(f64, Option<f64>)] {
        self.listed.get(series).map_or(&[], |l| l)
    }

    /// Whether both axes have a place for a point.
    pub fn shows(&self, x: f64, y: f64) -> bool {
        self.x.shows(x) && self.y.shows(y)
    }
}

fn listed(series: &XySeries, places: &[f64]) -> Listed {
    match &series.source {
        Source::Points(points) => Arc::clone(points),
        Source::Function(_) => {
            let inside = |x: &&f64| series.within.is_none_or(|[a, b]| **x >= a && **x <= b);
            let places = places.iter().filter(inside);
            places.map(|&x| (x, series.at(x))).collect()
        }
        Source::Course(rule, [from, to]) => (0..=LISTED)
            .map(|i| {
                let along = f64::from(i) / f64::from(LISTED);
                let [x, y] = (rule.0)(from * (1.0 - along) + to * along);
                // A place without an `x` stands nowhere, so it has no value either.
                if x.is_finite() {
                    (x, Some(y).filter(|y| y.is_finite()))
                } else {
                    (0.0, None)
                }
            })
            .collect(),
    }
}
