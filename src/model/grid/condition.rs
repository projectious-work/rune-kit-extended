//! `ConditionGroup`: tests of columns joined by and and or (`filter-groups`).

use super::config::Prepared;
use super::{CellValue, FilterSpec};
use crate::model::base::{Id, ModelError};

/// The most tests that a condition may hold, so that a stored one cannot stall the plan.
pub const CONDITION_TESTS: usize = 100;
/// The most groups inside each other, the outermost included.
pub const CONDITION_DEPTH: usize = 5;

/// How the parts of a group come together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    /// Every part has to hold.
    #[default]
    All,
    /// One part is enough.
    Any,
}

/// A test of one column, or a group of conditions.
#[derive(Clone, Debug, PartialEq)]
pub enum Condition {
    /// The value of a column passes a filter.
    Test(FilterSpec),
    /// The parts of a group hold as its [`Join`] says.
    Group(ConditionGroup),
}

/// Conditions joined by and or by or. A group without parts keeps every row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConditionGroup {
    /// How the parts come together.
    pub join: Join,
    /// The tests and inner groups.
    pub parts: Vec<Condition>,
}

impl ConditionGroup {
    /// A group whose parts all have to hold.
    pub fn all(parts: impl IntoIterator<Item = Condition>) -> ConditionGroup {
        ConditionGroup {
            join: Join::All,
            parts: parts.into_iter().collect(),
        }
    }

    /// A group of which one part is enough.
    pub fn any(parts: impl IntoIterator<Item = Condition>) -> ConditionGroup {
        ConditionGroup {
            join: Join::Any,
            parts: parts.into_iter().collect(),
        }
    }

    /// Whether the group holds no test at all, also not in an inner group.
    pub fn is_empty(&self) -> bool {
        self.parts.iter().all(|part| match part {
            Condition::Test(_) => false,
            Condition::Group(group) => group.is_empty(),
        })
    }

    /// Whether a row passes whose values `value` gives. An empty inner group has no say.
    pub fn accepts(&self, value: &impl Fn(&Id) -> CellValue) -> bool {
        self.prepared().accepts(value)
    }

    /// The condition for many rows, without its empty groups.
    pub(super) fn prepared(&self) -> Ready<'_> {
        let parts = self.parts.iter().filter_map(|part| match part {
            Condition::Test(test) => Some(Part::Test(&test.column, Prepared::new(&test.filter))),
            Condition::Group(group) if group.is_empty() => None,
            Condition::Group(group) => Some(Part::Group(group.prepared())),
        });
        Ready {
            join: self.join,
            parts: parts.collect(),
        }
    }

    /// Every test, from the first to the last, also those of inner groups.
    pub fn tests(&self) -> Vec<&FilterSpec> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    fn collect<'a>(&'a self, out: &mut Vec<&'a FilterSpec>) {
        for part in &self.parts {
            match part {
                Condition::Test(test) => out.push(test),
                Condition::Group(group) => group.collect(out),
            }
        }
    }

    /// Whether the condition is within [`CONDITION_TESTS`] and [`CONDITION_DEPTH`]. Empty groups
    /// count as tests, so that they cannot pile up either.
    pub fn check(&self) -> Result<(), ModelError> {
        let mut room = CONDITION_TESTS;
        self.fits(1, &mut room)
    }

    fn fits(&self, depth: usize, room: &mut usize) -> Result<(), ModelError> {
        if depth > CONDITION_DEPTH {
            return Err(ModelError::LimitExceeded {
                limit: "condition_depth",
            });
        }
        for part in &self.parts {
            *room = room.checked_sub(1).ok_or(ModelError::LimitExceeded {
                limit: "condition_tests",
            })?;
            if let Condition::Group(group) = part {
                group.fits(depth + 1, room)?;
            }
        }
        Ok(())
    }

    /// The condition without the tests of columns that `known` does not have, and without the
    /// groups that are empty then.
    pub(super) fn fitted(self, known: &impl Fn(&Id) -> bool) -> ConditionGroup {
        let parts = self.parts.into_iter().filter_map(|part| match part {
            Condition::Test(test) => known(&test.column).then_some(Condition::Test(test)),
            Condition::Group(group) => {
                let group = group.fitted(known);
                (!group.parts.is_empty()).then_some(Condition::Group(group))
            }
        });
        ConditionGroup {
            join: self.join,
            parts: parts.collect(),
        }
    }
}

/// A condition prepared for many rows, so that the work does not grow with rows times values.
pub(super) struct Ready<'a> {
    join: Join,
    parts: Vec<Part<'a>>,
}

enum Part<'a> {
    Test(&'a Id, Prepared<'a>),
    Group(Ready<'a>),
}

impl Ready<'_> {
    /// The same as [`ConditionGroup::accepts`].
    pub(super) fn accepts(&self, value: &impl Fn(&Id) -> CellValue) -> bool {
        let mut parts = self.parts.iter().map(|part| match part {
            Part::Test(column, filter) => filter.accepts(&value(column)),
            Part::Group(group) => group.accepts(value),
        });
        match self.join {
            Join::All => parts.all(|holds| holds),
            Join::Any => self.parts.is_empty() || parts.any(|holds| holds),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::Filter;

    fn test(column: &str, filter: Filter) -> Condition {
        Condition::Test(FilterSpec {
            column: Id::new(column),
            filter,
        })
    }

    fn text(value: &str) -> CellValue {
        CellValue::Text(value.into())
    }

    fn row(city: &'static str, amount: i64) -> impl Fn(&Id) -> CellValue {
        move |id: &Id| match id.as_str() {
            "city" if !city.is_empty() => text(city),
            "amount" => CellValue::Integer(amount),
            _ => CellValue::Missing,
        }
    }

    #[test]
    fn flg001_and_and_or_come_together_as_written() {
        let large = || test("amount", Filter::AtLeast(CellValue::Integer(100)));
        let berlin = || test("city", Filter::Is(vec![text("Berlin")]));
        let bonn = || test("city", Filter::Is(vec![text("Bonn")]));
        let cities = Condition::Group(ConditionGroup::any([berlin(), bonn()]));
        let both = ConditionGroup::all([cities, large()]);
        assert!(both.accepts(&row("Bonn", 100)));
        assert!(!both.accepts(&row("Bonn", 99)));
        assert!(!both.accepts(&row("Ulm", 500)));
        let inner = Condition::Group(ConditionGroup::all([bonn(), large()]));
        let either = ConditionGroup::any([berlin(), inner]);
        assert!(either.accepts(&row("Berlin", 1)));
        assert!(either.accepts(&row("Bonn", 100)));
        assert!(!either.accepts(&row("Bonn", 1)));
    }

    #[test]
    fn flg002_an_empty_group_has_no_say() {
        let empty = || Condition::Group(ConditionGroup::default());
        let none = test("city", Filter::Is(vec![text("Ulm")]));
        for group in [
            ConditionGroup::default(),
            ConditionGroup::any([]),
            ConditionGroup::any([empty()]),
        ] {
            assert!(group.is_empty() && group.accepts(&row("Bonn", 1)));
        }
        let group = ConditionGroup::any([empty(), none]);
        assert!(!group.accepts(&row("Bonn", 1)), "the empty group is no yes");
    }

    #[test]
    fn flg003_opposites_are_exact() {
        let values = [text("Bonn"), text("Ulm"), CellValue::Missing];
        for value in &values {
            let list = vec![text("bonn"), text("Bonn")];
            let is = Filter::Is(list.clone()).accepts(value);
            assert_ne!(is, Filter::IsNot(list).accepts(value));
            let has = Filter::Contains("ON".into()).accepts(value);
            assert_ne!(has, Filter::NotContains("ON".into()).accepts(value));
        }
    }

    #[test]
    fn flg004_a_condition_has_limits() {
        let one = || test("city", Filter::Present);
        let many = |n| ConditionGroup::all((0..n).map(|_| one()));
        assert!(many(CONDITION_TESTS).check().is_ok());
        let error = many(CONDITION_TESTS + 1).check().unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
        let nested = |depth: usize| {
            (1..depth).fold(ConditionGroup::all([one()]), |inner, _| {
                ConditionGroup::all([Condition::Group(inner)])
            })
        };
        assert!(nested(CONDITION_DEPTH).check().is_ok());
        assert!(nested(CONDITION_DEPTH + 1).check().is_err());
    }

    #[test]
    fn flg005_what_names_a_lost_column_is_left_out() {
        let lost = Condition::Group(ConditionGroup::any([test("lost", Filter::Present)]));
        let group = ConditionGroup::all([lost, test("city", Filter::Present)]);
        let fitted = group.fitted(&|id: &Id| id.as_str() != "lost");
        assert_eq!(fitted, ConditionGroup::all([test("city", Filter::Present)]));
    }
}
