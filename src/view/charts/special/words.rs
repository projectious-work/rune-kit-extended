//! How the special charts write values.

use crate::model::base::effort;
use crate::view::charts::texts::Texts;
use crate::view::messages::{SpecialMessages, fill};
use crate::view::render::Numbers;

/// The writer of the texts of one chart.
#[derive(Clone, Copy)]
pub(super) struct Words<'a> {
    pub(super) texts: &'a Texts<SpecialMessages>,
    pub(super) unit: &'a str,
    /// The titles of the horizontal and the vertical axis; empty where there is none.
    pub(super) axes: (&'a str, &'a str),
}

/// How many values cannot be drawn as they are, by the reason.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Left {
    pub(super) missing: usize,
    pub(super) not_finite: usize,
    pub(super) negative: usize,
    pub(super) beyond: usize,
    pub(super) outside: usize,
    pub(super) no_place: usize,
}

impl Left {
    /// Counts a value that is missing or not finite.
    pub(super) fn count(&mut self, value: Option<f64>) {
        match value {
            None => self.missing += 1,
            Some(v) if !v.is_finite() => self.not_finite += 1,
            Some(_) => {}
        }
    }
}

impl Words<'_> {
    pub(super) fn with(&self, value: String, unit: &str) -> String {
        if unit.is_empty() {
            return value;
        }
        fill(
            &self.texts.with_unit,
            &[("value", &value), ("unit", &effort::name(unit))],
        )
    }

    /// A value of the host, with all its digits.
    pub(super) fn value(&self, value: f64) -> String {
        self.with(self.texts.numbers.number(value), self.unit)
    }

    /// A value that the library computed.
    pub(super) fn computed(&self, value: f64) -> String {
        self.with(self.texts.numbers.computed(value), self.unit)
    }

    /// A value that the library computed only roughly, with four digits that count.
    pub(super) fn rough(&self, value: f64) -> String {
        if value == 0.0 || !value.is_finite() {
            return self.computed(value);
        }
        let digits = 3 - value.abs().log10().floor() as i32;
        // Beyond these the power of ten has no finite value.
        let by = 10_f64.powi(digits.clamp(-300, 300));
        self.computed((value * by).round() / by)
    }

    /// A value with this unit, with four digits that count, or what is there instead.
    pub(super) fn rough_in(&self, value: Option<f64>, unit: &str) -> String {
        value.map_or_else(
            || self.texts.missing.clone(),
            |v| Words { unit, ..*self }.rough(v),
        )
    }

    /// A value of a tick.
    pub(super) fn tick(&self, value: f64) -> String {
        self.with(self.texts.numbers.tick(value), self.unit)
    }

    /// A value, or what is there instead.
    pub(super) fn reading(&self, value: Option<f64>) -> String {
        self.reading_in(value, self.unit)
    }

    pub(super) fn reading_in(&self, value: Option<f64>, unit: &str) -> String {
        self.reading_by(&self.texts.numbers, value, unit)
    }

    /// The same for a variable that can be a year.
    pub(super) fn place_in(&self, value: Option<f64>, unit: &str) -> String {
        self.reading_by(&self.texts.numbers.places(), value, unit)
    }

    fn reading_by(&self, numbers: &Numbers, value: Option<f64>, unit: &str) -> String {
        match value {
            None => self.texts.missing.clone(),
            Some(v) if !v.is_finite() => self.texts.not_finite.clone(),
            Some(v) => self.with(numbers.number(v), unit),
        }
    }

    /// A share from 0 to 1 in percent with at most one decimal.
    pub(super) fn percent(&self, share: f64) -> String {
        let value = self.texts.numbers.computed((share * 1000.0).round() / 10.0);
        fill(&self.texts.percent, &[("value", &value)])
    }

    pub(super) fn percent_or_none(&self, share: Option<f64>) -> String {
        share.map_or_else(|| self.texts.missing.clone(), |s| self.percent(s))
    }

    pub(super) fn span(&self, from: f64, to: f64) -> String {
        let (from, to) = (self.computed(from), self.computed(to));
        fill(&self.texts.span, &[("from", &from), ("to", &to)])
    }

    pub(super) fn pair(&self, name: &str, value: &str) -> String {
        if name.trim().is_empty() {
            return value.to_owned();
        }
        fill(
            &self.texts.pair,
            &[("name", &effort::name(name)), ("value", value)],
        )
    }

    pub(super) fn both(&self, first: &str, second: &str) -> String {
        fill(&self.texts.both, &[("first", first), ("second", second)])
    }

    /// One sentence for each count that is not zero.
    pub(super) fn left(&self, left: Left) -> Vec<String> {
        let t = self.texts;
        [
            (&t.count_missing, left.missing),
            (&t.count_not_finite, left.not_finite),
            (&t.count_negative, left.negative),
            (&t.count_beyond, left.beyond),
            (&t.count_outside, left.outside),
            (&t.count_no_place, left.no_place),
        ]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(text, count)| fill(text, &[("count", &t.numbers.count(count))]))
        .collect()
    }
}
