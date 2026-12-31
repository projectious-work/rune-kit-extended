//! How the grid and the pivot write values that people read: words for yes and no, numbers in groups
//! and days with the name of their month. Editing, copying, export and stored arrangements keep the
//! exact text of [`CellValue`].

use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::grid::{Aggregate, CellValue};
use crate::view::messages::{GridTexts, Written};

/// Writes a value of a column in the host's way.
pub(super) type Format = std::rc::Rc<dyn Fn(&Id, &CellValue) -> String>;

/// The way of the `Kit`, to keep in the closures of a view.
#[derive(Clone, Debug)]
pub(super) struct Words {
    written: Written,
    yes: String,
    no: String,
}

impl Words {
    pub(super) fn of(kit: &Kit) -> Words {
        let texts = kit.ext::<GridTexts>();
        Words {
            written: Written::of(kit),
            yes: texts.yes.clone(),
            no: texts.no.clone(),
        }
    }

    /// The text of a value; nothing for a missing one.
    pub(super) fn value(&self, value: &CellValue) -> String {
        match value {
            CellValue::Boolean(true) => self.yes.clone(),
            CellValue::Boolean(false) => self.no.clone(),
            CellValue::Integer(_) | CellValue::Decimal(_) | CellValue::Float(_) => {
                self.number(&value.to_string())
            }
            CellValue::Date(day) => {
                let part = |part: i8| u8::try_from(part).unwrap_or_default();
                let (month, date) = (part(day.month()), part(day.day()));
                self.written.day(i32::from(day.year()), month, date)
            }
            CellValue::Missing | CellValue::Text(_) | CellValue::Instant(_) => {
                brief(value.to_string())
            }
        }
    }

    /// As [`Words::of_column`], but all of a text that is much work.
    pub(super) fn whole(&self, host: Option<&Format>, column: &Id, value: &CellValue) -> String {
        match (host, value) {
            (Some(host), _) => host(column, value),
            (None, CellValue::Text(_)) => value.to_string(),
            (None, _) => self.value(value),
        }
    }

    /// The text of a value of a column, in the way of the host where it has one.
    pub(super) fn of_column(
        &self,
        host: Option<&Format>,
        column: &Id,
        value: &CellValue,
    ) -> String {
        match host {
            Some(host) => brief(host(column, value)),
            None => self.value(value),
        }
    }

    /// The text of a sum, a mean or a count of a column. It is no year, so it gets groups from four
    /// digits on; the smallest and the largest value of a column can be one and stay a value.
    pub(super) fn total(
        &self,
        host: Option<&Format>,
        column: &Id,
        aggregate: Option<Aggregate>,
        value: &CellValue,
    ) -> String {
        match (host, aggregate) {
            (Some(_), _) | (None, Some(Aggregate::Min | Aggregate::Max)) => {
                self.of_column(host, column, value)
            }
            (None, _) => self.sum(value),
        }
    }

    /// As [`Words::value`], for a number that is surely no year.
    pub(super) fn sum(&self, value: &CellValue) -> String {
        match value {
            CellValue::Integer(_) | CellValue::Decimal(_) | CellValue::Float(_) => {
                self.amount(&value.to_string())
            }
            value => self.value(value),
        }
    }

    /// A number that is surely no year, written with a point and without groups.
    pub(super) fn amount(&self, plain: &str) -> String {
        self.written.amount(plain)
    }

    /// A number that was written with a point and without groups.
    fn number(&self, plain: &str) -> String {
        self.written.number(plain)
    }

    /// How many there are of something.
    pub(super) fn count(&self, count: usize) -> String {
        self.amount(&count.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::{Decimal, Finite};
    use crate::model::time::Date;
    use crate::view::messages::german;

    /// `DGR-046`: what people read, in both languages.
    #[test]
    fn dgr046_values_are_written_for_people() {
        let values = [
            (CellValue::Missing, "", ""),
            (CellValue::Boolean(true), "Yes", "Ja"),
            (CellValue::Boolean(false), "No", "Nein"),
            (CellValue::Integer(2026), "2026", "2026"),
            (CellValue::Integer(-1_234_567), "-1,234,567", "-1.234.567"),
            (
                CellValue::Decimal(Decimal::parse("50019322.08").unwrap()),
                "50,019,322.08",
                "50.019.322,08",
            ),
            (CellValue::Float(Finite::new(0.5).unwrap()), "0.5", "0,5"),
            (
                CellValue::Date(Date::parse("2026-03-02").unwrap()),
                "2 Mar 2026",
                "2. Mär 2026",
            ),
            (CellValue::Text("13777".into()), "13777", "13777"),
        ];
        let kit = Kit::neutral(false);
        let (en, de) = (Words::of(&kit), Words::of(&german(kit)));
        for (value, english, other) in values {
            assert_eq!(en.value(&value), english);
            assert_eq!(de.value(&value), other);
        }
        let (id, year) = (Id::new("a"), CellValue::Integer(2026));
        let total = |kind| en.total(None, &id, Some(kind), &year);
        assert_eq!(total(Aggregate::Sum), "2,026");
        assert_eq!(total(Aggregate::Max), "2026", "can be a year");
        assert_eq!(de.count(1672), "1.672");
        let host: Format = std::rc::Rc::new(|id, value| format!("{id}={value}"));
        let own = en.of_column(Some(&host), &id, &CellValue::Integer(13777));
        assert_eq!(own, "a=13777", "the host decides");
    }
}
