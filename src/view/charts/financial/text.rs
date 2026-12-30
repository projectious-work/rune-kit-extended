//! The words of a chart of prices: times, numbers, the readout of a mark and the summary
//! (`FIN-030`, `FIN-033`).

use std::rc::Rc;

use crate::model::chart::{FinancialSpec, FinancialSummary, PeriodMark};
use crate::model::plot::{Axis, Candle};
use crate::view::messages::{Messages, fill};
use crate::view::render::Numbers;

type FormatTime = Rc<dyn Fn(i64) -> String>;
type FormatNumber = Rc<dyn Fn(f64) -> String>;

/// The host's formats, or the library's.
#[derive(Clone, Default)]
pub(super) struct Formats {
    pub(super) time: Option<FormatTime>,
    pub(super) price: Option<FormatNumber>,
    pub(super) volume: Option<FormatNumber>,
    /// How the library writes numbers and times.
    pub(super) numbers: Numbers,
}

impl Formats {
    pub(super) fn time(&self, t_ms: i64) -> String {
        match &self.time {
            Some(f) => f(t_ms),
            None => self
                .numbers
                .instant(t_ms as f64)
                .unwrap_or_else(|| t_ms.to_string()),
        }
    }

    /// A time at the axis, whose ticks are `step` apart and whose label before says `before`.
    pub(super) fn tick(&self, t_ms: i64, step: f64, before: Option<i64>) -> String {
        match &self.time {
            Some(f) => f(t_ms),
            None => {
                let before = before.map(|t| t as f64);
                self.numbers.axis(t_ms as f64, step, Axis::Time, before)
            }
        }
    }

    pub(super) fn price(&self, value: f64) -> String {
        self.price
            .as_ref()
            .map_or_else(|| self.numbers.number(value), |f| f(value))
    }

    pub(super) fn volume(&self, value: f64) -> String {
        self.volume
            .as_ref()
            .map_or_else(|| self.numbers.number(value), |f| f(value))
    }

    /// An average, which the library rounds to the places of the prices it comes from.
    pub(super) fn average(&self, value: f64, places: usize) -> String {
        match &self.price {
            Some(f) => f(value),
            None => {
                let rounded = format!("{value:.places$}").parse().unwrap_or(value);
                self.numbers.number(rounded)
            }
        }
    }

    /// A volume, or that it is missing (`FIN-002`).
    pub(super) fn known_volume(&self, messages: &Messages, value: Option<f64>) -> String {
        value.map_or_else(|| messages.chart_missing.clone(), |v| self.volume(v))
    }

    /// A sum of volumes, or that there is none.
    fn summed_volume(&self, messages: &Messages, value: Option<f64>) -> String {
        match (&self.volume, value) {
            (None, Some(sum)) => self.numbers.computed(sum),
            _ => self.known_volume(messages, value),
        }
    }

    /// The direction of a period or mark in words.
    pub(super) fn direction(messages: &Messages, open: f64, close: f64) -> String {
        if close > open {
            messages.financial_rising.clone()
        } else if close < open {
            messages.financial_falling.clone()
        } else {
            messages.financial_unchanged.clone()
        }
    }

    /// The time of a mark: of its period, or from its first to its last.
    pub(super) fn span(
        &self,
        messages: &Messages,
        spec: &FinancialSpec,
        mark: &PeriodMark,
    ) -> String {
        let at = |i: usize| {
            let period = spec.periods().get(i);
            period.map_or_else(String::new, |p| self.time(p.candle.t_ms))
        };
        if mark.first == mark.last {
            return at(mark.first);
        }
        fill(
            &messages.financial_span,
            &[
                ("from", &at(mark.first)),
                ("to", &at(mark.last)),
                ("count", &self.numbers.count(mark.last - mark.first + 1)),
            ],
        )
    }

    fn named(messages: &Messages, name: &str, value: &str) -> String {
        fill(&messages.chart_value, &[("series", name), ("value", value)])
    }

    /// The values of a mark, without its time: prices, direction and volume.
    pub(super) fn values(
        &self,
        messages: &Messages,
        spec: &FinancialSpec,
        mark: &PeriodMark,
    ) -> Vec<String> {
        let price = |name: &str, value: f64| Self::named(messages, name, &self.price(value));
        // The volume of one period is the host's; that of several is their sum.
        let volume = if mark.first == mark.last {
            self.known_volume(messages, mark.volume)
        } else {
            self.summed_volume(messages, mark.volume)
        };
        let openings = spec.shows_openings();
        let mut lines = Vec::new();
        lines.extend(openings.then(|| price(&messages.financial_open, mark.open)));
        lines.extend([
            price(&messages.financial_high, mark.high),
            price(&messages.financial_low, mark.low),
            price(&messages.financial_close, mark.close),
        ]);
        lines.extend(openings.then(|| Self::direction(messages, mark.open, mark.close)));
        if !spec.shows_volumes() {
            return lines;
        }
        lines.push(Self::named(messages, &messages.financial_volume, &volume));
        if mark.volume.is_some() && mark.without_volume > 0 {
            let count = self.numbers.count(mark.without_volume);
            lines.push(fill(
                &messages.financial_without_volume,
                &[("count", &count)],
            ));
        }
        lines
    }

    /// The value of an overlay, or that it has none yet.
    pub(super) fn overlay(
        &self,
        messages: &Messages,
        title: &str,
        value: Option<f64>,
        places: usize,
    ) -> String {
        let value = value.map_or_else(
            || messages.chart_missing.clone(),
            |v| self.average(v, places),
        );
        Self::named(messages, title, &value)
    }

    /// The description of the chart.
    pub(super) fn summary(
        &self,
        messages: &Messages,
        spec: &FinancialSpec,
        facts: &FinancialSummary,
        places: usize,
    ) -> String {
        let (Some(first), Some(last), Some(highest), Some(lowest)) =
            (facts.first, facts.last, facts.highest, facts.lowest)
        else {
            return messages.financial_no_periods.clone();
        };
        let time = |c: Candle| self.time(c.t_ms);
        let words = match spec.shows_openings() {
            true => &messages.financial_summary,
            false => &messages.financial_summary_closes,
        };
        let mut sentences = vec![fill(
            words,
            &[
                ("count", &self.numbers.count(facts.periods)),
                ("from", &time(first)),
                ("to", &time(last)),
                ("first", &self.price(first.close)),
                ("open", &self.price(first.open)),
                ("close", &self.price(last.close)),
                ("high", &self.price(highest.high)),
                ("high_time", &time(highest)),
                ("low", &self.price(lowest.low)),
                ("low_time", &time(lowest)),
                ("rising", &self.numbers.count(facts.rising)),
                ("falling", &self.numbers.count(facts.falling)),
                ("unchanged", &self.numbers.count(facts.unchanged)),
            ],
        )];
        if spec.shows_volumes() {
            sentences.push(fill(
                &messages.financial_summary_volume,
                &[
                    ("total", &self.summed_volume(messages, facts.volume)),
                    ("missing", &self.numbers.count(facts.without_volume)),
                ],
            ));
        }
        sentences.extend(facts.overlays.iter().map(|o| {
            let value = o.last.map_or_else(
                || messages.chart_missing.clone(),
                |v| self.average(v, places),
            );
            fill(
                &messages.financial_summary_overlay,
                &[
                    ("title", &o.title),
                    ("value", &value),
                    ("without", &self.numbers.count(o.without)),
                ],
            )
        }));
        sentences.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cht008_prices_and_volumes_are_those_the_host_gave() {
        let formats = Formats::default();
        assert_eq!(formats.volume(12_345_678_901.0), "12345678901");
        assert_eq!(formats.price(1_234_567.890_12), "1234567.89012");
    }
}
