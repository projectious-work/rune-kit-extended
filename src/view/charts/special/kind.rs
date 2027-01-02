//! What each kind of special chart says and draws, behind one interface.

use std::collections::BTreeSet;

use super::rail::MovedPart;
use super::sheet::{Axes, Paint, Sheet};
use super::state::SpecialItem;
use super::words::{Left, Words};
use crate::model::base::Id;
use crate::model::chart::{Quality, SpecialData};
use crate::model::plot::{Axis, MarkerShape, PaintRole, StrokePattern, series_look};
use crate::view::messages::SpecialMessages;

/// Where the keyboard goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Left,
    Right,
    Up,
    Down,
    First,
    Last,
}

/// What the user has set on a chart.
pub(super) struct Look<'a> {
    /// Which of its pictures.
    pub(super) shape: usize,
    /// The series that are not drawn.
    pub(super) hidden: &'a BTreeSet<usize>,
    /// The range of each variable.
    pub(super) ranges: &'a [Option<[f64; 2]>],
    /// The ends of both axes that the user zoomed to.
    pub(super) view: Option<[[f64; 2]; 2]>,
    pub(super) words: Words<'a>,
}

impl Look<'_> {
    pub(super) fn shows(&self, series: usize) -> bool {
        !self.hidden.contains(&series)
    }
}

/// The sign of an entry of the legend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sign {
    /// A line of the series with its marker.
    Line(usize),
    /// A line of the series alone.
    Course(usize),
    /// The marker of the series alone.
    Marker(usize),
    /// An area.
    Area(Paint),
    /// A mark across.
    Tick,
    /// A line in the colors of a scale.
    Heat,
    /// The ring of a median.
    Ring,
}

/// An entry of the legend.
pub(super) struct Entry {
    pub(super) sign: Sign,
    pub(super) words: String,
    /// The series that it turns on and off.
    pub(super) series: Option<(usize, Id)>,
}

impl Entry {
    pub(super) fn plain(sign: Sign, words: impl Into<String>) -> Entry {
        Entry {
            sign,
            words: words.into(),
            series: None,
        }
    }

    pub(super) fn of(series: usize, id: Id, sign: Sign, words: impl Into<String>) -> Entry {
        Entry {
            sign,
            words: words.into(),
            series: Some((series, id)),
        }
    }
}

/// What a chart says about a place that is no item, such as the values of functions there.
pub(super) struct Probe {
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    /// The places on the lines, each with its series.
    pub(super) places: Vec<([f32; 2], usize)>,
    /// Where the place is from left to right.
    pub(super) across: f32,
}

/// One kind of chart. An item is what the readout, the keyboard and a row of the table are about.
pub(super) trait Kind {
    /// The number of items.
    fn count(&self) -> usize;

    /// The item as the host knows it.
    fn item(&self, at: usize) -> SpecialItem;

    /// Draws the chart.
    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>);

    /// The headers of the table; the first `named` ones name the item.
    fn headers(&self, words: &Words<'_>) -> Vec<String>;

    /// The texts of an item, one for each header.
    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String>;

    /// How many of the cells name the item.
    fn named(&self) -> usize {
        1
    }

    /// A value on its way, in words.
    fn moved(&self, _: MovedPart, value: f64, words: &Words<'_>) -> String {
        words.pair(&words.texts.value, &words.value(value))
    }

    /// The names of the pictures that the chart can show.
    fn shapes<'a>(&self, _: &'a SpecialMessages) -> Vec<&'a str> {
        Vec::new()
    }

    /// Where a step leads.
    fn step(&self, at: usize, step: Step) -> usize {
        along(at, self.count(), step)
    }

    /// The series that an item belongs to, if series can be hidden.
    fn series_of(&self, _: usize) -> Option<usize> {
        None
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        Vec::new()
    }

    /// The ends of the scale of colors.
    fn ramp(&self, _: &Words<'_>) -> Option<[String; 2]> {
        None
    }

    /// The color at a share of that scale.
    fn ramp_paint(&self, share: f32, _: &Look<'_>) -> Paint {
        Paint::Ramp(share)
    }

    /// What the chart shows, in facts.
    fn summary(&self, words: &Words<'_>) -> String;

    /// What it cannot show as given.
    fn left(&self) -> Left {
        Left::default()
    }

    /// The ends of both axes that show all data, for a chart that zooms.
    fn home(&self) -> Option<[[f64; 2]; 2]> {
        None
    }

    /// The kinds of both axes of a chart that zooms.
    fn axes(&self) -> [Axis; 2] {
        [Axis::Linear; 2]
    }

    /// Where an item is on the axes of a chart that zooms.
    fn place(&self, _: usize) -> Option<[f64; 2]> {
        None
    }

    /// What there is to say at a place of the plot that is not near an item.
    fn probe(&self, _: &Look<'_>, _: &Axes, _: [f32; 2]) -> Option<Probe> {
        None
    }
}

/// A step among items in one row.
pub(super) fn along(at: usize, count: usize, step: Step) -> usize {
    let last = count.saturating_sub(1);
    match step {
        Step::Left | Step::Up => at.saturating_sub(1),
        Step::Right | Step::Down => (at + 1).min(last),
        Step::First => 0,
        Step::Last => last,
    }
}

/// A step among items in rows of `columns`, one row below the other.
pub(super) fn grid(at: usize, [columns, rows]: [usize; 2], step: Step) -> usize {
    let (row, column) = (at / columns.max(1), at % columns.max(1));
    let place = |row: usize, column: usize| row * columns + column;
    match step {
        Step::Left => place(row, column.saturating_sub(1)),
        Step::Right => place(row, (column + 1).min(columns.saturating_sub(1))),
        Step::Up => place(row.saturating_sub(1), column),
        Step::Down => place((row + 1).min(rows.saturating_sub(1)), column),
        Step::First => 0,
        Step::Last => (columns * rows).saturating_sub(1),
    }
}

/// The same with up and down changed, for rows that count from the bottom.
pub(super) fn turned(step: Step) -> Step {
    match step {
        Step::Up => Step::Down,
        Step::Down => Step::Up,
        other => other,
    }
}

/// The items of series with different numbers of points, one after the other.
pub(super) struct Runs {
    /// Where each series begins, and the end of the last.
    starts: Vec<usize>,
}

impl Runs {
    pub(super) fn new(counts: impl Iterator<Item = usize>) -> Runs {
        let mut starts = vec![0];
        let mut end = 0;
        starts.extend(counts.map(|count| {
            end += count;
            end
        }));
        Runs { starts }
    }

    pub(super) fn count(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    pub(super) fn start(&self, series: usize) -> usize {
        self.starts.get(series).copied().unwrap_or(0)
    }

    /// The series and the point in it.
    pub(super) fn find(&self, at: usize) -> [usize; 2] {
        let series = self.starts.partition_point(|&s| s <= at).saturating_sub(1);
        [series, at - self.start(series)]
    }

    /// Left and right go along a series; up and down to the same place of another.
    pub(super) fn step(&self, at: usize, step: Step) -> usize {
        let [series, point] = self.find(at);
        let holds = |s: usize| self.start(s + 1).saturating_sub(self.start(s));
        let to = |s: usize| self.start(s) + point.min(holds(s).saturating_sub(1));
        let all = self.starts.len().saturating_sub(1);
        match step {
            Step::Up => (0..series).rev().find(|&s| holds(s) > 0).map_or(at, to),
            Step::Down => (series + 1..all).find(|&s| holds(s) > 0).map_or(at, to),
            _ => along(at, self.count(), step),
        }
    }
}

/// The pattern and marker by which a series differs from the others besides its color.
pub(super) fn looks(series: usize) -> (StrokePattern, MarkerShape) {
    let (_, pattern, shape): (PaintRole, _, _) = series_look(series);
    (pattern, shape)
}

/// All bands of a scale, from poor to good.
pub(super) const QUALITIES: [Quality; 3] = [Quality::Poor, Quality::Fair, Quality::Good];

/// The kind of these data.
pub(super) fn of(data: &SpecialData) -> &dyn Kind {
    match *data {
        #[cfg(feature = "gauge-chart")]
        SpecialData::Gauge(ref d) => d,
        #[cfg(feature = "gauge-chart")]
        SpecialData::Goals(ref d) => d,
        #[cfg(feature = "funnel-chart")]
        SpecialData::Funnel(ref d) => d,
        #[cfg(feature = "radar-chart")]
        SpecialData::Radar(ref d) => d,
        #[cfg(feature = "distribution-chart")]
        SpecialData::Distribution(ref d) => d,
        #[cfg(feature = "marimekko-chart")]
        SpecialData::Marimekko(ref d) => d,
        #[cfg(feature = "horizon-chart")]
        SpecialData::Horizon(ref d) => d,
        #[cfg(feature = "multivariate-chart")]
        SpecialData::Records(ref d) => d,
        #[cfg(feature = "field-chart")]
        SpecialData::Field(ref d) => d,
        #[cfg(feature = "hexbin-chart")]
        SpecialData::Hexbin(ref d) => d,
        #[cfg(feature = "polar-chart")]
        SpecialData::Polar(ref d) => d,
        #[cfg(feature = "ternary-chart")]
        SpecialData::Ternary(ref d) => d,
        #[cfg(feature = "smith-chart")]
        SpecialData::Smith(ref d) => d,
        #[cfg(feature = "dumbbell-chart")]
        SpecialData::Dumbbells(ref d) => d,
        #[cfg(feature = "event-chart")]
        SpecialData::Events(ref d) => d,
        #[cfg(feature = "xy-chart")]
        SpecialData::Xy(ref d) => d,
        #[cfg(feature = "vector-chart")]
        SpecialData::Flow(ref d) => d,
        #[cfg(feature = "tally-chart")]
        SpecialData::Tally(ref d) => d,
        #[cfg(feature = "pie-chart")]
        SpecialData::Pie(ref d) => d,
    }
}
