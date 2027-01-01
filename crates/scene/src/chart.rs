//! 3D charts: surfaces and clouds of points between three axes.
//!
//! x grows to the right, y is the height and z grows to the viewer. Color follows the height, or the
//! series of a cloud, so that a value is never told by the place in space alone. Exact values stand
//! in the list of the view.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plot;

use crate::error::SceneError;
use crate::solid::{Line3, Mesh, Object3, Points, Scene3};
use crate::tone::Tone;
use crate::tools::Axis;

/// The most values of one chart.
pub const MAX_VALUES: usize = 1_000_000;

/// How long the axes x, y and z are in the scene.
const BOX: [f32; 3] = [1.6, 1.0, 1.6];
/// How many numbers stand at an axis, about.
const TICKS: u32 = 5;
/// Between the numbers of a value.
const SEPARATOR: &str = " · ";

/// One of the three axes.
#[derive(Clone, Debug, Default)]
pub struct ChartAxis {
    /// What it measures, with its unit.
    pub name: String,
    /// The lowest and the highest value; nothing takes them from the data.
    pub range: Option<[f64; 2]>,
    /// Writes a value for people; nothing writes it with a point and as many decimals as it needs.
    pub format: Option<fn(f64) -> String>,
}

impl ChartAxis {
    /// An axis whose range comes from the data.
    pub fn new(name: impl Into<String>) -> ChartAxis {
        ChartAxis {
            name: name.into(),
            range: None,
            format: None,
        }
    }

    /// Shows this range. Values outside it do not show, but stand in the list.
    pub fn range(mut self, low: f64, high: f64) -> ChartAxis {
        self.range = Some([low, high]);
        self
    }

    /// Writes the values in the host's way, for example with a decimal comma.
    pub fn format(mut self, format: fn(f64) -> String) -> ChartAxis {
        self.format = Some(format);
        self
    }

    fn write(&self, value: f64, step: f64) -> String {
        self.format
            .map_or_else(|| number(value, step), |f| f(value))
    }
}

/// Points that belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    /// Its name.
    pub name: String,
    /// x, y and z of each point.
    pub values: Vec<[f64; 3]>,
}

/// Which value a reading is.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// The place of the value in the data: first by series, then in the order of the values. A
    /// surface counts row by row.
    pub index: usize,
    /// The series, for a cloud with several.
    pub series: Option<usize>,
    /// x, y and z.
    pub values: [f64; 3],
}

/// How a value goes to a place along its axis.
#[derive(Clone, Copy, Debug)]
struct Span {
    low: f64,
    high: f64,
    length: f32,
}

impl Span {
    fn part(self, value: f64) -> f32 {
        ((value - self.low) / (self.high - self.low)) as f32
    }

    /// Where the value stands; not a number for one that does not show.
    fn place(self, value: f64) -> f32 {
        let part = self.part(value);
        if (-1e-4..=1.0001).contains(&part) {
            part * self.length
        } else {
            f32::NAN
        }
    }
}

/// A 3D chart, whose scene stays the same until its data changes.
#[derive(Clone, Debug)]
pub struct Chart3 {
    axes: [ChartAxis; 3],
    spans: [Span; 3],
    /// All values in the order of their indexes.
    values: Vec<[f64; 3]>,
    /// Names of the series and where their values start.
    series: Vec<(String, usize)>,
    scene: Scene3,
    marks: Vec<Mark>,
}

/// A number or the name of an axis.
#[derive(Clone, Debug)]
pub(crate) struct Mark {
    /// The ends of the axis.
    pub(crate) axis: [[f32; 3]; 2],
    pub(crate) at: [f32; 3],
    /// Away from the chart.
    pub(crate) out: [f32; 3],
    /// How far beside its place it stands, in lines of text.
    pub(crate) lines: f32,
    pub(crate) text: String,
}

/// Before the number of a series in the id of its object.
const SERIES: &str = "series-";

fn place(spans: &[Span; 3], values: &[f64; 3]) -> Option<[f32; 3]> {
    let place: [f32; 3] = std::array::from_fn(|i| spans[i].place(values[i]));
    place.iter().all(|n| n.is_finite()).then_some(place)
}

fn bad<T>(reason: &'static str) -> Result<T, SceneError> {
    Err(SceneError::BadShape { reason })
}

/// The range of an axis, from the host or from the finite values.
fn span(
    axis: &ChartAxis,
    values: impl Iterator<Item = f64>,
    length: f32,
) -> Result<Span, SceneError> {
    let what = "the range of an axis";
    let [low, high] = match axis.range {
        Some(range) => range,
        None => values
            .filter(|v| v.is_finite())
            .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], v| {
                [low.min(v), high.max(v)]
            }),
    };
    if !(low.is_finite() && high.is_finite() && (high - low).is_finite()) || low > high {
        return Err(SceneError::BadNumber { what });
    }
    if low < high {
        return Ok(Span { low, high, length });
    }
    // One value only: it stands in the middle.
    let around = (low.abs() * 0.5).max(1.0);
    Ok(Span {
        low: low - around,
        high: high + around,
        length,
    })
}

impl Chart3 {
    /// A surface: `heights` in rows along z, each with one value for every place in `xs`. Both `xs`
    /// and `zs` must grow. A height that is not finite leaves a hole.
    pub fn surface(
        name: impl Into<String>,
        axes: [ChartAxis; 3],
        xs: &[f64],
        zs: &[f64],
        heights: &[f64],
    ) -> Result<Chart3, SceneError> {
        if heights.len() > MAX_VALUES {
            let (what, limit) = ("values of a chart", MAX_VALUES);
            return Err(SceneError::TooMany { what, limit });
        }
        let grows = |places: &[f64]| {
            places.iter().all(|p| p.is_finite()) && places.windows(2).all(|pair| pair[0] < pair[1])
        };
        if !grows(xs) || !grows(zs) {
            return bad("the places of a surface have to grow");
        }
        if xs.len().checked_mul(zs.len()) != Some(heights.len()) || xs.len().min(zs.len()) < 2 {
            return bad("a surface needs two rows of two values or more, all of one length");
        }
        let spans = [
            span(&axes[0], xs.iter().copied(), BOX[0])?,
            span(&axes[1], heights.iter().copied(), BOX[1])?,
            span(&axes[2], zs.iter().copied(), BOX[2])?,
        ];
        let rows = zs.iter().zip(heights.chunks(xs.len()));
        let values: Vec<[f64; 3]> = rows
            .flat_map(|(z, row)| xs.iter().zip(row).map(|(x, height)| [*x, *height, *z]))
            .collect();
        let mut chart = Chart3 {
            axes,
            spans,
            values,
            series: Vec::new(),
            scene: Scene3::default(),
            marks: Vec::new(),
        };
        // A place outside the range is part of a hole, but its corner has to lie somewhere.
        let places = |span: Span, all: &[f64]| -> Vec<f32> {
            let within = all.iter().map(|v| span.part(*v).clamp(0.0, 1.0));
            within.map(|part| part * span.length).collect()
        };
        let tops: Vec<f32> = (0..heights.len())
            .map(|at| chart.place(at).map_or(f32::NAN, |[_, y, _]| y))
            .collect();
        let parts: Vec<f32> = tops.iter().map(|y| y.max(0.0) / BOX[1]).collect();
        let mesh = Mesh::surface(&places(spans[0], xs), &places(spans[2], zs), &tops, &parts)?;
        let surface = Object3::new(Id::new("surface"), name, mesh).tone(Tone::Ramp);
        chart.scene.set(vec![surface])?;
        chart.with_axes()
    }

    /// A cloud of points in one or several series. A point with a number that is not finite does not
    /// show, but counts.
    pub fn points(axes: [ChartAxis; 3], series: Vec<Series>) -> Result<Chart3, SceneError> {
        let count: usize = series.iter().map(|s| s.values.len()).sum();
        if count > MAX_VALUES {
            let (what, limit) = ("values of a chart", MAX_VALUES);
            return Err(SceneError::TooMany { what, limit });
        }
        let all = |axis: usize| {
            let values = series.iter().flat_map(|s| &s.values);
            values.map(move |v| v[axis])
        };
        let spans = [
            span(&axes[0], all(0), BOX[0])?,
            span(&axes[1], all(1), BOX[1])?,
            span(&axes[2], all(2), BOX[2])?,
        ];
        // Larger where there are few, so that they can be hit, and smaller where they would cover
        // each other.
        let radius = (0.08 / (count.max(1) as f32).powf(0.25)).clamp(0.005, 0.03);
        let single = series.len() == 1;
        let mut objects = Vec::with_capacity(series.len());
        let (mut starts, mut values) = (Vec::with_capacity(series.len()), Vec::new());
        for (at, own) in series.into_iter().enumerate() {
            let shown: Vec<[f32; 3]> = own.values.iter().filter_map(|v| place(&spans, v)).collect();
            starts.push((own.name.clone(), values.len()));
            values.extend(own.values);
            if shown.is_empty() {
                continue;
            }
            let parts = shown.iter().map(|[_, y, _]| y / BOX[1]).collect();
            let cloud = Points::new(shown, Some(parts), radius)?;
            let tone = if single {
                Tone::Ramp
            } else {
                Tone::Series((at % 5) as u8)
            };
            objects
                .push(Object3::new(Id::new(format!("{SERIES}{at}")), own.name, cloud).tone(tone));
        }
        Chart3 {
            axes,
            spans,
            values,
            series: starts,
            scene: Scene3::new(objects)?,
            marks: Vec::new(),
        }
        .with_axes()
    }

    /// Adds the lines and numbers of the axes.
    fn with_axes(mut self) -> Result<Chart3, SceneError> {
        let [x, y, z] = BOX;
        let mut lines = Vec::new();
        let mut line = |from, to, strong| {
            let (tone, width) = if strong {
                (Tone::Neutral, 1.25)
            } else {
                (Tone::Quiet, 1.0)
            };
            lines.push(Line3 {
                from,
                to,
                tone,
                width,
            });
        };
        for (axis, span) in Axis::ALL.into_iter().zip(self.spans) {
            let own = &self.axes[axis.index()];
            // Where the axis stands and which way its numbers lie.
            let (ends, out) = match axis {
                Axis::X => ([[0.0, 0.0, z], [x, 0.0, z]], [0.0, -1.2, 1.0]),
                Axis::Y => ([[0.0, 0.0, z], [0.0, y, z]], [-1.0, 0.4, 1.0]),
                Axis::Z => ([[x, 0.0, 0.0], [x, 0.0, z]], [1.0, -0.5, 0.0]),
            };
            line(ends[0], ends[1], true);
            let mut mark = |at, out, lines, text| {
                self.marks.push(Mark {
                    axis: ends,
                    at,
                    out,
                    lines,
                    text,
                });
            };
            for (value, text) in ticks(own, span) {
                let place = span.place(value);
                let mut at = ends[0];
                at[axis.index()] = place;
                mark(at, out, 0.7, text);
                let (floor, wall) = match axis {
                    Axis::X => ([place, 0.0, 0.0], [[place, 0.0, z], [place, y, 0.0]]),
                    Axis::Y => ([0.0, place, 0.0], [[x, place, 0.0], [0.0, place, z]]),
                    Axis::Z => ([0.0, 0.0, place], [[x, 0.0, place], [0.0, y, place]]),
                };
                line(floor, wall[0], false);
                line(floor, wall[1], false);
            }
            match axis {
                Axis::Y => mark([0.0, y, z], [0.0, 1.0, 0.0], 0.9, own.name.clone()),
                Axis::X => mark([x / 2.0, 0.0, z], out, 2.1, own.name.clone()),
                Axis::Z => mark([x, 0.0, z / 2.0], out, 2.1, own.name.clone()),
            }
        }
        self.scene.set_lines(lines, Vec::new())?;
        Ok(self)
    }

    /// The scene that shows the chart.
    pub fn scene(&self) -> &Scene3 {
        &self.scene
    }

    /// The box around the axes.
    pub(crate) fn frame(&self) -> [[f32; 3]; 2] {
        [[0.0; 3], BOX]
    }

    /// The numbers and names of the axes.
    pub(crate) fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// What stands above the short lines of the values.
    pub(crate) fn head(&self) -> String {
        self.axes
            .each_ref()
            .map(|axis| axis.name.as_str())
            .join(SEPARATOR)
    }

    /// The numbers of a value alone.
    pub(crate) fn short(&self, index: usize) -> Option<String> {
        Some(self.numbers(self.values.get(index)?).join(SEPARATOR))
    }

    fn numbers(&self, values: &[f64; 3]) -> [String; 3] {
        std::array::from_fn(|i| {
            let step = (self.spans[i].high - self.spans[i].low) / 1000.0;
            self.axes[i].write(values[i], step)
        })
    }

    /// The axes x, y and z.
    pub fn axes(&self) -> &[ChartAxis; 3] {
        &self.axes
    }

    /// The lowest and highest value of the axes x, y and z.
    pub fn ranges(&self) -> [[f64; 2]; 3] {
        self.spans.map(|span| [span.low, span.high])
    }

    /// The names of the series of a cloud.
    pub fn series(&self) -> impl Iterator<Item = &str> {
        self.series.iter().map(|(name, _)| name.as_str())
    }

    /// How many values it has.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether it has no values.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The value with this index.
    pub fn reading(&self, index: usize) -> Option<Reading> {
        let values = *self.values.get(index)?;
        let after = self.series.iter().rposition(|(_, start)| *start <= index);
        Some(Reading {
            index,
            series: after.filter(|_| self.series.len() > 1),
            values,
        })
    }

    /// A value for people: each axis with its number.
    pub fn describe(&self, index: usize) -> Option<String> {
        let numbers = self.numbers(self.values.get(index)?);
        let parts = self.axes.iter().zip(numbers);
        let words = parts.map(|(axis, number)| format!("{} {number}", axis.name));
        Some(words.collect::<Vec<_>>().join(", "))
    }

    /// The color of a value.
    pub(crate) fn tone(&self, index: usize) -> Tone {
        match self.reading(index) {
            Some(Reading {
                series: Some(at), ..
            }) => Tone::Series((at % 5) as u8),
            Some(reading) => Tone::Value(self.spans[1].part(reading.values[1])),
            None => Tone::Neutral,
        }
    }

    /// The lowest and the highest value of the ramp for people, if it counts.
    pub(crate) fn ramp(&self) -> Option<[String; 2]> {
        let Span { low, high, .. } = self.spans[1];
        let write = |value| self.axes[1].write(value, (high - low) / 100.0);
        (self.series.len() < 2).then(|| [write(low), write(high)])
    }

    /// Where a value is in the scene; nothing for one that does not show.
    pub(crate) fn place(&self, index: usize) -> Option<[f32; 3]> {
        place(&self.spans, self.values.get(index)?)
    }

    /// Which value is nearest to a place on an object of the scene. `part` is the triangle or the
    /// point that a ray met.
    pub(crate) fn nearest(&self, object: &Object3, part: usize, at: [f32; 3]) -> Option<usize> {
        match &object.shape {
            crate::solid::Shape::Mesh(mesh) => {
                let far = |corner: &u32| {
                    let place = self.place(*corner as usize).unwrap_or([f32::INFINITY; 3]);
                    let square = |i: usize| (place[i] - at[i]).powi(2);
                    square(0) + square(1) + square(2)
                };
                let corners = mesh.triangles.get(part)?;
                let nearest = corners.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
                Some(*nearest as usize)
            }
            crate::solid::Shape::Points(_) => {
                let series: usize = object.id.as_str().strip_prefix(SERIES)?.parse().ok()?;
                let (_, start) = self.series.get(series)?;
                let own = self.values.get(*start..)?;
                let shown = own
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| place(&self.spans, v).is_some());
                shown.map(|(at, _)| start + at).nth(part)
            }
        }
    }
}

/// The numbers of an axis with their texts.
fn ticks(axis: &ChartAxis, span: Span) -> Vec<(f64, String)> {
    let Ok(window) = plot::Window::new(span.low, span.high) else {
        return Vec::new();
    };
    let ticks = plot::Scale::new(plot::Axis::Linear, window).ticks(TICKS);
    let texts = |value: f64| (value, axis.write(value, ticks.step));
    ticks.values.iter().copied().map(texts).collect()
}

/// A number with as many decimals as a step of this size needs.
pub(crate) fn number(value: f64, step: f64) -> String {
    let size = step.abs().log10().floor();
    if !size.is_finite() || !(-6.0..=9.0).contains(&size) || value.abs() >= 1e12 {
        return format!("{value:e}");
    }
    let decimals = (-size).max(0.0) as usize;
    format!("{value:.decimals$}")
}

#[cfg(test)]
mod tests {
    use super::{Chart3, ChartAxis, Series, number};

    fn axes() -> [ChartAxis; 3] {
        ["Time", "Heat", "Depth"].map(ChartAxis::new)
    }

    #[test]
    fn ctd001_a_surface_reads_the_value_under_a_place() {
        let (xs, zs) = ([0.0, 1.0, 4.0], [10.0, 20.0]);
        let heights = [1.0, 2.0, 3.0, 4.0, 5.0, f64::NAN];
        let chart = Chart3::surface("Heat", axes(), &xs, &zs, &heights).unwrap();
        assert_eq!(chart.ranges(), [[0.0, 4.0], [1.0, 5.0], [10.0, 20.0]]);
        assert_eq!(chart.reading(4).unwrap().values, [1.0, 5.0, 20.0]);
        assert_eq!(chart.place(5), None);
        let surface = &chart.scene().objects()[0];
        let near = chart.place(3).unwrap().map(|n| n + 0.01);
        // The hole takes one of the four triangles.
        let parts = (0..3).filter_map(|part| chart.nearest(surface, part, near));
        assert!(parts.into_iter().any(|index| index == 3));
    }

    #[test]
    fn ctd002_points_that_do_not_show_still_count() {
        let series = |name: &str, values: Vec<[f64; 3]>| Series {
            name: name.into(),
            values,
        };
        let chart = Chart3::points(
            axes(),
            vec![
                series("a", vec![[0.0; 3], [f64::NAN, 1.0, 1.0], [1.0; 3]]),
                series("b", vec![[2.0; 3]]),
            ],
        )
        .unwrap();
        let first = &chart.scene().objects()[0];
        assert_eq!(chart.nearest(first, 1, [0.0; 3]), Some(2));
        let last = &chart.scene().objects()[1];
        assert_eq!(chart.nearest(last, 0, [0.0; 3]), Some(3));
        assert_eq!(chart.reading(3).unwrap().series, Some(1));
        assert_eq!(chart.reading(4), None);
        assert_eq!(
            chart.describe(2).unwrap(),
            "Time 1.000, Heat 1.000, Depth 1.000"
        );
        // Outside a range nothing shows.
        let axes = axes().map(|axis| axis.range(0.0, 0.5));
        let one = series("a", vec![[1e300, 0.2, 0.2], [0.25; 3]]);
        let chart = Chart3::points(axes, vec![one]).unwrap();
        assert_eq!((chart.place(0), chart.len()), (None, 2));
        let cloud = &chart.scene().objects()[0];
        assert_eq!(chart.nearest(cloud, 0, [0.0; 3]), Some(1));
    }

    #[test]
    fn ctd003_impossible_data_is_refused() {
        let code = |xs: &[f64], heights: &[f64]| {
            let chart = Chart3::surface("x", axes(), xs, &[0.0, 1.0], heights);
            chart.map(|_| ()).map_err(|e| e.code())
        };
        assert_eq!(code(&[0.0, 1.0], &[0.0; 4]), Ok(()));
        assert_eq!(code(&[1.0, 0.0], &[0.0; 4]), Err("bad_shape"));
        assert_eq!(code(&[0.0, f64::NAN], &[0.0; 4]), Err("bad_shape"));
        assert_eq!(code(&[0.0, 1.0], &[0.0; 5]), Err("bad_shape"));
        assert_eq!(code(&[0.0, 1.0], &[f64::NAN; 4]), Err("bad_number"));
        let wide = [f64::MAX, -f64::MAX, 0.0, 0.0];
        assert_eq!(code(&[0.0, 1.0], &wide), Err("bad_number"));
        let within = |low, high| {
            let axes = axes().map(|axis| axis.range(low, high));
            let values = vec![[low; 3]];
            let one = Series {
                name: "a".into(),
                values,
            };
            Chart3::points(axes, vec![one]).map_err(|e| e.code())
        };
        assert_eq!(within(1.0, 0.0).err(), Some("bad_number"));
        assert_eq!(within(0.0, f64::INFINITY).err(), Some("bad_number"));
        assert_eq!(within(f64::NAN, 1.0).err(), Some("bad_number"));
        // One value only stands in the middle.
        let middle = within(5.0, 5.0).unwrap();
        assert_eq!(middle.ranges(), [[2.5, 7.5]; 3]);
        assert_eq!(middle.place(0), Some([0.8, 0.5, 0.8]));
        assert_eq!(
            Chart3::points(axes(), Vec::new())
                .map_err(|e| e.code())
                .err(),
            Some("bad_number")
        );
    }

    #[test]
    fn ctd010_the_legend_follows_the_number_of_series() {
        let cloud = |names: &[&str]| {
            let series = names.iter().map(|name| Series {
                name: (*name).into(),
                values: vec![[0.0; 3], [1.0; 3]],
            });
            Chart3::points(axes(), series.collect()).unwrap()
        };
        assert!(cloud(&["a"]).ramp().is_some());
        assert!(cloud(&["a", "b"]).ramp().is_none());
    }

    #[test]
    fn ctd004_numbers_have_the_decimals_of_their_step() {
        assert_eq!(number(0.30000000000000004, 0.1), "0.3");
        assert_eq!(number(20.0, 10.0), "20");
        assert_eq!(number(0.25, 0.05), "0.25");
        assert_eq!(number(1e20, 1e19), "1e20");
    }
}
