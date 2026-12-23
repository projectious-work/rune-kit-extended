//! How a chart writes x values, values and its summary (`CHT-040`, `CHT-044`).

use std::rc::Rc;

use crate::model::base::Id;
use crate::model::chart::{AxisKind, ChartSpec, ChartSummary, SeriesSummary};
use crate::model::plot::Sample;
use crate::view::messages::{Messages, fill};
use crate::view::render::{instant_text, number_text};

type FormatX = Rc<dyn Fn(f64) -> String>;
type FormatValue = Rc<dyn Fn(&Id, f64) -> String>;

/// The texts of the values: the host's formats, or the library's.
#[derive(Clone, Default)]
pub(super) struct Formats {
    pub(super) x: Option<FormatX>,
    pub(super) value: Option<FormatValue>,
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
            AxisKind::Time => instant_text(value).unwrap_or_else(|| number_text(value)),
            AxisKind::Linear | AxisKind::Log => number_text(value),
        }
    }

    pub(super) fn value(&self, series: &Id, value: f64) -> String {
        match &self.value {
            Some(format) => format(series, value),
            None => number_text(value),
        }
    }

    /// The value of a sample, or that it is missing.
    pub(super) fn sample(&self, messages: &Messages, series: &Id, value: Option<f64>) -> String {
        value.map_or_else(
            || messages.chart_missing.clone(),
            |value| self.value(series, value),
        )
    }

    /// What one series holds, without its name.
    pub(super) fn facts(
        &self,
        messages: &Messages,
        spec: &ChartSpec,
        facts: &SeriesSummary,
    ) -> String {
        let missing = facts.missing.to_string();
        if facts.count == 0 {
            return fill(&messages.chart_no_values, &[("missing", &missing)]);
        }
        let value =
            |sample: Option<Sample>| self.sample(messages, &facts.id, sample.and_then(|s| s.y));
        let at = |sample: Option<Sample>| {
            let x = sample.map_or_else(String::new, |s| self.x(spec, s.x));
            format!("{} ({x})", value(sample))
        };
        fill(
            &messages.chart_facts,
            &[
                ("count", &facts.count.to_string()),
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
        spec: &ChartSpec,
        summary: &ChartSummary,
    ) -> String {
        let range = summary.x.map(|(from, to)| {
            let (from, to) = (self.x(spec, from), self.x(spec, to));
            fill(&messages.chart_range, &[("from", &from), ("to", &to)])
        });
        let series = summary.series.iter().map(|s| {
            let facts = self.facts(messages, spec, s);
            fill(
                &messages.chart_series,
                &[("series", &s.title), ("facts", &facts)],
            )
        });
        range
            .into_iter()
            .chain(series)
            .collect::<Vec<_>>()
            .join(" ")
    }
}
