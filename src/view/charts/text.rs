//! How a chart writes x values, values and its summary (`CHT-040`, `CHT-044`).

use std::rc::Rc;

use crate::model::base::Id;
use crate::model::chart::{
    AxisKind, ChartSpec, ChartSummary, Mark, Places, Reference, Series, SeriesSummary, Stacking,
};
use crate::model::plot::{Along, Sample};
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::render::Numbers;

type FormatX = Rc<dyn Fn(f64) -> String>;
type FormatValue = Rc<dyn Fn(&Id, f64) -> String>;

/// The texts of the values: the host's formats, or the library's.
#[derive(Clone, Default)]
pub(super) struct Formats {
    pub(super) x: Option<FormatX>,
    pub(super) value: Option<FormatValue>,
    /// How the library writes numbers and times.
    pub(super) numbers: Numbers,
}

impl Formats {
    /// An x value of the data: the name of its category, an instant in UTC or a number.
    pub(super) fn x(&self, spec: &ChartSpec, value: f64) -> String {
        if let Some(format) = &self.x {
            return format(value);
        }
        match &spec.x().kind {
            AxisKind::Categories(names) => {
                // Positions are whole and not negative; anything else has no name.
                let name = (value >= 0.0).then(|| names.get(value as usize)).flatten();
                name.cloned().unwrap_or_default()
            }
            AxisKind::Time => self
                .numbers
                .instant(value)
                .unwrap_or_else(|| self.numbers.number(value)),
            AxisKind::Linear | AxisKind::Log => self.numbers.places().number(value),
        }
    }

    pub(super) fn value(&self, series: &Id, value: f64) -> String {
        match &self.value {
            Some(format) => format(series, value),
            None => self.numbers.number(value),
        }
    }

    /// The value of a sample, or that it is missing.
    pub(super) fn sample(&self, messages: &Messages, series: &Id, value: Option<f64>) -> String {
        value.map_or_else(
            || messages.chart_missing.clone(),
            |value| self.value(series, value),
        )
    }

    /// The value of a series of the chart; one that the library computed is written shorter.
    fn of(&self, series: &Series, value: f64) -> String {
        if series.computed && self.value.is_none() {
            return short_text(&self.numbers, value);
        }
        self.value(&series.id, value)
    }

    /// All that is known of a sample: its value, its share of the whole, the range around it and
    /// the third value of a bubble.
    pub(super) fn full(
        &self,
        (messages, more): (&Messages, &ChartMessages),
        spec: &ChartSpec,
        places: &Places,
        [number, index]: [usize; 2],
    ) -> String {
        let Some(series) = spec.all_series().get(number) else {
            return String::new();
        };
        let Some(sample) = series.samples.get(index) else {
            return String::new();
        };
        let Some(value) = sample.y else {
            return messages.chart_missing.clone();
        };
        let written = self.of(series, value);
        if let Some((low, high)) = series.range(index) {
            let (low, high) = (self.of(series, low), self.of(series, high));
            let ends = [("value", &*written), ("low", &*low), ("high", &*high)];
            let template = match series.mark {
                Mark::Band => &more.range,
                _ => &more.with_range,
            };
            return fill(template, &ends);
        }
        if let Some(size) = series.size(index) {
            let size = self.of(series, size);
            let size = match spec.sizes_mean() {
                "" => size,
                title => fill(&more.size_named, &[("title", title), ("value", &size)]),
            };
            return fill(&more.with_size, &[("value", &written), ("size", &size)]);
        }
        if spec.stacking() == Stacking::Shares
            && let Some(total) = places.total(spec, series, sample.x)
        {
            let share = percent_text(
                &self.numbers,
                more,
                crate::model::chart::share(value, Some(total)),
            );
            return fill(&more.with_share, &[("value", &written), ("share", &share)]);
        }
        written
    }

    /// The lines of a tooltip about several series together: the sum of a stack and the
    /// difference of two lines.
    pub(super) fn together(
        &self,
        more: &ChartMessages,
        spec: &ChartSpec,
        places: &Places,
        x: f64,
    ) -> Vec<String> {
        let mut out = Vec::new();
        if spec.stacking() != Stacking::None {
            let totals = places.all_totals(x);
            out.extend(totals.map(|t| fill(&more.total, &[("value", &self.numbers.computed(t))])));
        }
        if let Some((of, to)) = spec.compared_lines() {
            let at = of.samples.partition_point(|s| s.x < x);
            let value = |s: &Series| s.samples.get(at).filter(|s| s.x == x).and_then(|s| s.y);
            if let Some((a, b)) = value(of).zip(value(to)) {
                let by = a - b;
                let value = signed_text(&self.numbers, by);
                out.push(fill(&more.difference, &[("value", &value)]));
            }
        }
        out
    }

    /// What a chart says of its series together.
    fn arrangement(&self, more: &ChartMessages, spec: &ChartSpec) -> Option<String> {
        match spec.stacking() {
            Stacking::Values => return Some(more.stacked.clone()),
            Stacking::Shares => return Some(more.shares.clone()),
            Stacking::None => {}
        }
        let (of, to) = spec.compared_lines()?;
        let pairs = of.samples.iter().zip(to.samples.iter());
        let pairs = pairs.filter_map(|(a, b)| a.y.zip(b.y));
        let (mut above, mut below, mut count) = (0_usize, 0_usize, 0_usize);
        for (a, b) in pairs {
            count += 1;
            above += usize::from(a > b);
            below += usize::from(a < b);
        }
        let values = [above, below, count].map(|n| self.numbers.count(n));
        Some(fill(
            &more.difference_summary,
            &[
                ("of", &of.title),
                ("to", &to.title),
                ("above", &values[0]),
                ("below", &values[1]),
                ("count", &values[2]),
            ],
        ))
    }

    /// The lines and ranges that the host marks.
    fn references(&self, more: &ChartMessages, spec: &ChartSpec) -> Vec<String> {
        let write = |along, value| match along {
            Along::X => self.x(spec, value),
            Along::Y => self.numbers.number(value),
        };
        let one = |r: &Reference| {
            let [from, to] = [r.from, r.to].map(|v| write(r.along, v));
            let label = ("label", &*r.label);
            if r.from == r.to {
                return fill(&more.reference, &[label, ("value", &from)]);
            }
            fill(
                &more.reference_range,
                &[label, ("from", &from), ("to", &to)],
            )
        };
        spec.references().iter().map(one).collect()
    }

    /// The facts of a band: how far its ranges reach.
    fn band_facts(&self, more: &ChartMessages, series: &Series) -> String {
        let ranges = || (0..series.samples.len()).filter_map(|i| series.range(i));
        let count = ranges().count();
        let missing = self.numbers.count(series.samples.len() - count);
        let lowest = ranges().map(|r| r.0).reduce(f64::min);
        let highest = ranges().map(|r| r.1).reduce(f64::max);
        let Some((lowest, highest)) = lowest.zip(highest) else {
            return fill(&more.band_empty, &[("missing", &missing)]);
        };
        fill(
            &more.band_facts,
            &[
                ("count", &self.numbers.count(count)),
                ("missing", &missing),
                ("lowest", &self.of(series, lowest)),
                ("highest", &self.of(series, highest)),
            ],
        )
    }

    /// What one series holds, without its name.
    pub(super) fn facts(
        &self,
        messages: &Messages,
        spec: &ChartSpec,
        facts: &SeriesSummary,
    ) -> String {
        let missing = self.numbers.count(facts.missing);
        if facts.count == 0 {
            return fill(&messages.chart_no_values, &[("missing", &missing)]);
        }
        let of = spec.all_series().iter().find(|s| s.id == facts.id);
        let value = |sample: Option<Sample>| match (sample.and_then(|s| s.y), of) {
            (Some(value), Some(series)) => self.of(series, value),
            (value, _) => self.sample(messages, &facts.id, value),
        };
        let at = |sample: Option<Sample>| {
            let x = sample.map_or_else(String::new, |s| self.x(spec, s.x));
            format!("{} ({x})", value(sample))
        };
        fill(
            &messages.chart_facts,
            &[
                ("count", &self.numbers.count(facts.count)),
                ("missing", &missing),
                ("smallest", &at(facts.smallest)),
                ("largest", &at(facts.largest)),
                ("first", &at(facts.first)),
                ("last", &at(facts.last)),
            ],
        )
    }

    /// The description of a chart.
    pub(super) fn summary(
        &self,
        messages: &Messages,
        more: &ChartMessages,
        spec: &ChartSpec,
        summary: &ChartSummary,
    ) -> String {
        let range = summary.x.map(|(from, to)| {
            let (from, to) = (self.x(spec, from), self.x(spec, to));
            fill(&messages.chart_range, &[("from", &from), ("to", &to)])
        });
        let series = summary.series.iter().map(|s| {
            let of = spec.all_series().iter().find(|of| of.id == s.id);
            let facts = match of.filter(|of| of.mark == Mark::Band) {
                Some(band) => self.band_facts(more, band),
                None => self.facts(messages, spec, s),
            };
            fill(
                &messages.chart_series,
                &[("series", &s.title), ("facts", &facts)],
            )
        });
        range
            .into_iter()
            .chain(self.arrangement(more, spec))
            .chain(second_series(more, spec))
            .chain(series)
            .chain(self.references(more, spec))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Which series are read at the second axis.
fn second_series(more: &ChartMessages, spec: &ChartSpec) -> Option<String> {
    let second = spec.all_series().iter().filter(|s| s.is_on_second_axis());
    let names = second.map(|s| s.title.as_str()).collect::<Vec<_>>();
    let series = names.join(", ");
    (!names.is_empty()).then(|| fill(&more.second_axis_said, &[("series", &series)]))
}

/// A computed value with at most as many decimals as six digits leave.
fn short_text(numbers: &Numbers, value: f64) -> String {
    let whole = value.abs().max(1.0).log10().floor().min(6.0) as i32 + 1;
    let step = 10f64.powi((6 - whole).max(0));
    let rounded = (value * step).round() / step;
    // Around zero the digits before the first other one do not count.
    if rounded.is_finite() && rounded.abs() >= 1.0 {
        numbers.number(rounded)
    } else {
        numbers.computed(value)
    }
}

/// A computed difference with its sign.
pub(super) fn signed_text(numbers: &Numbers, value: f64) -> String {
    let sign = if value > 0.0 { "+" } else { "" };
    format!("{sign}{}", numbers.computed(value))
}

/// A number of percent with at most one decimal.
pub(super) fn percent_text(numbers: &Numbers, more: &ChartMessages, value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    fill(&more.percent, &[("value", &numbers.number(rounded))])
}
