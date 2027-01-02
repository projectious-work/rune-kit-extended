//! A [`PivotLayout`] that several people change at the same time (`co-editing`).

use super::{Measure, PivotAxis, PivotField, PivotLayout, PivotOrder};
use crate::model::base::{Id, Joint};
use crate::model::grid::FilterSpec;

/// One change of a layout. It names what it changes and what that stands behind, so that it still
/// fits after others have moved something else.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PivotChange {
    /// A field comes to a place on an axis, gets another order, or goes.
    Field {
        /// Its column.
        column: Id,
        /// The axis and the field that it stands behind; `None` if it goes.
        to: Option<(PivotAxis, Option<Id>)>,
        /// The measure whose totals order its members.
        by: Option<Measure>,
        /// Whether the largest comes first.
        descending: bool,
    },
    /// A measure comes to a place, or goes.
    Measure {
        /// The measure.
        measure: Measure,
        /// The measure that it stands behind, first without one; `None` if it goes.
        to: Option<Option<Measure>>,
    },
    /// The filters of a column.
    Filters {
        /// The column.
        column: Id,
        /// All of them.
        all: Vec<FilterSpec>,
    },
}

/// The place behind an entry; at the start without one, and at the end if it is gone.
fn behind<T>(list: &[T], after: Option<impl Fn(&T) -> bool>) -> usize {
    after.map_or(0, |is| {
        list.iter().position(is).map_or(list.len(), |at| at + 1)
    })
}

impl PivotLayout {
    /// The changes that make another layout of this one.
    pub fn changes_to(&self, to: &PivotLayout) -> Vec<PivotChange> {
        let (mut now, mut out) = (self.clone(), Vec::new());
        let mut make = |now: &mut PivotLayout, change: PivotChange| {
            if now.apply(&change) {
                out.push(change);
            }
        };
        for measure in self.measures.iter().filter(|m| !to.measures.contains(m)) {
            let measure = measure.clone();
            make(&mut now, PivotChange::Measure { measure, to: None });
        }
        for (at, measure) in to.measures.iter().enumerate() {
            if now.measures.get(at) != Some(measure) {
                let after = at.checked_sub(1).map(|at| to.measures[at].clone());
                let (measure, to) = (measure.clone(), Some(after));
                make(&mut now, PivotChange::Measure { measure, to });
            }
        }
        let named = |layout: &PivotLayout, column: &Id| {
            let mut all = layout.rows.iter().chain(&layout.columns);
            all.any(|field| field.column == *column)
        };
        for field in self.rows.iter().chain(&self.columns) {
            if !named(to, &field.column) {
                let change = PivotChange::Field {
                    column: field.column.clone(),
                    to: None,
                    by: None,
                    descending: false,
                };
                make(&mut now, change);
            }
        }
        for axis in [PivotAxis::Rows, PivotAxis::Columns] {
            let fields = to.fields(axis);
            for (at, field) in fields.iter().enumerate() {
                if now.fields(axis).get(at) != Some(field) {
                    let after = at.checked_sub(1).map(|at| fields[at].column.clone());
                    let by = field.order.measure;
                    let change = PivotChange::Field {
                        column: field.column.clone(),
                        to: Some((axis, after)),
                        by: by.and_then(|by| to.measures.get(by).cloned()),
                        descending: field.order.descending,
                    };
                    make(&mut now, change);
                }
            }
        }
        let mut seen: Vec<&Id> = Vec::new();
        for filter in self.filters.iter().chain(&to.filters) {
            if !seen.contains(&&filter.column) {
                seen.push(&filter.column);
                let column = filter.column.clone();
                let all = to.filters_of(&column);
                if now.filters_of(&column) != all {
                    make(&mut now, PivotChange::Filters { column, all });
                }
            }
        }
        out
    }

    fn filters_of(&self, column: &Id) -> Vec<FilterSpec> {
        let own = self.filters.iter().filter(|f| f.column == *column);
        own.cloned().collect()
    }

    /// Puts a measure behind another one, or takes it away.
    fn put_measure(&mut self, measure: &Measure, to: Option<&Option<Measure>>) -> bool {
        let at = self.measures.iter().position(|m| m == measure);
        let Some(after) = to else {
            return at.is_some_and(|at| self.take_measure(at, super::PivotPlace::Unused, None));
        };
        let place = |list: &[Measure]| {
            behind(
                list,
                after.as_ref().map(|after| move |m: &Measure| m == after),
            )
        };
        if let Some(at) = at {
            let mut others = self.measures.clone();
            others.remove(at);
            self.move_measure(at, place(&others));
        } else {
            let at = place(&self.measures);
            self.renumber(|m| Some(if m >= at { m + 1 } else { m }));
            self.measures.insert(at, measure.clone());
        }
        true
    }
}

/// Changes of different fields, measures and filters all count. Where two people move the same one,
/// the last one counts.
impl Joint for PivotLayout {
    type Change = PivotChange;

    fn apply(&mut self, change: &PivotChange) -> bool {
        match change {
            PivotChange::Field {
                column,
                to,
                by,
                descending,
            } => {
                let there = self.rows.len() + self.columns.len();
                for list in [&mut self.rows, &mut self.columns] {
                    list.retain(|field| field.column != *column);
                }
                let Some((axis, after)) = to else {
                    return self.rows.len() + self.columns.len() < there;
                };
                let by = by.as_ref();
                let measure = by.and_then(|by| self.measures.iter().position(|m| m == by));
                let list = match axis {
                    PivotAxis::Rows => &mut self.rows,
                    PivotAxis::Columns => &mut self.columns,
                };
                let after = after.as_ref();
                let is = after.map(|after| move |field: &PivotField| field.column == *after);
                let at = behind(list, is);
                let field = PivotField {
                    column: column.clone(),
                    order: PivotOrder {
                        measure,
                        descending: *descending,
                    },
                };
                list.insert(at, field);
                true
            }
            PivotChange::Measure { measure, to } => self.put_measure(measure, to.as_ref()),
            PivotChange::Filters { column, all } => {
                let at = self.filters.iter().position(|f| f.column == *column);
                self.filters.retain(|f| f.column != *column);
                let at = at.unwrap_or(self.filters.len()).min(self.filters.len());
                let all = all.iter().filter(|f| f.column == *column).cloned();
                self.filters.splice(at..at, all);
                true
            }
        }
    }

    fn inverse(&self, change: &PivotChange) -> Option<PivotChange> {
        Some(match change {
            PivotChange::Field { column, .. } => {
                let found = [PivotAxis::Rows, PivotAxis::Columns].map(|axis| {
                    let list = self.fields(axis);
                    let at = list.iter().position(|field| field.column == *column)?;
                    let after = at.checked_sub(1).map(|at| list[at].column.clone());
                    Some((axis, after, list[at].order))
                });
                let order = found.iter().flatten().next().map(|found| found.2);
                let order = order.unwrap_or_default();
                let by = order.measure.and_then(|by| self.measures.get(by).cloned());
                let to = found.into_iter().flatten().next();
                PivotChange::Field {
                    column: column.clone(),
                    to: to.map(|(axis, after, _)| (axis, after)),
                    by,
                    descending: order.descending,
                }
            }
            PivotChange::Measure { measure, .. } => {
                let at = self.measures.iter().position(|m| m == measure);
                let after = |at: usize| at.checked_sub(1).map(|at| self.measures[at].clone());
                PivotChange::Measure {
                    measure: measure.clone(),
                    to: at.map(after),
                }
            }
            PivotChange::Filters { column, .. } => PivotChange::Filters {
                column: column.clone(),
                all: self.filters_of(column),
            },
        })
    }

    fn same(change: &PivotChange, other: &PivotChange) -> bool {
        match (change, other) {
            (PivotChange::Field { column: a, .. }, PivotChange::Field { column: b, .. })
            | (PivotChange::Filters { column: a, .. }, PivotChange::Filters { column: b, .. }) => {
                a == b
            }
            (PivotChange::Measure { measure: a, .. }, PivotChange::Measure { measure: b, .. }) => {
                a == b
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PivotAggregate, PivotPlace};
    use super::*;
    use crate::model::base::Shared;

    fn id(text: &str) -> Id {
        Id::new(text)
    }

    fn start() -> PivotLayout {
        let mut layout = PivotLayout::default();
        for (column, place) in [
            ("region", PivotPlace::Rows),
            ("city", PivotPlace::Rows),
            ("year", PivotPlace::Columns),
            ("amount", PivotPlace::Values),
            ("count", PivotPlace::Values),
        ] {
            layout.place(&id(column), place, None, PivotAggregate::ALL[0]);
        }
        layout.rows[0].order.measure = Some(1);
        layout
    }

    #[test]
    fn coe029_the_changes_make_the_other_layout_and_have_a_way_back() {
        let mut other = start();
        other.move_measure(1, 0);
        other.place(
            &id("city"),
            PivotPlace::Columns,
            Some(0),
            PivotAggregate::ALL[0],
        );
        other.place(
            &id("month"),
            PivotPlace::Rows,
            Some(0),
            PivotAggregate::ALL[0],
        );
        other.place(
            &id("amount"),
            PivotPlace::Values,
            None,
            PivotAggregate::ALL[0],
        );
        other.columns[0].order.descending = true;
        for (from, to) in [(start(), other.clone()), (other, start())] {
            let mut now = from.clone();
            let mut back = Vec::new();
            for change in from.changes_to(&to) {
                back.push(now.inverse(&change).unwrap());
                assert!(now.apply(&change));
            }
            assert_eq!(now, to);
            for change in back.iter().rev() {
                now.apply(change);
            }
            assert_eq!(now, from);
        }
        assert!(start().changes_to(&start()).is_empty());
    }

    #[test]
    fn coe029_two_windows_agree_on_a_layout() {
        let mut windows = ["a", "b"].map(|site| Shared::new(id(site), start()));
        let mut first = start();
        first.place(
            &id("city"),
            PivotPlace::Columns,
            None,
            PivotAggregate::ALL[0],
        );
        let mut second = start();
        second.take_measure(1, PivotPlace::Unused, None);
        second.place(
            &id("month"),
            PivotPlace::Columns,
            None,
            PivotAggregate::ALL[0],
        );
        for (window, layout) in windows.iter_mut().zip([&first, &second]) {
            for change in window.data().changes_to(layout) {
                assert!(window.change(change, true));
            }
        }
        let messages = [0, 1].map(|at: usize| windows[at].outgoing().unwrap());
        for message in messages {
            for window in &mut windows {
                window.receive(message.clone());
            }
        }
        assert_eq!(windows[0].data(), windows[1].data());
        let layout = windows[0].data();
        let columns: Vec<&str> = layout.columns.iter().map(|f| f.column.as_str()).collect();
        assert_eq!(columns, ["year", "month", "city"]);
        assert_eq!((layout.rows.len(), layout.measures.len()), (1, 1));
        // The order by a measure that is gone is by value again.
        assert_eq!(layout.rows[0].order.measure, None);
    }
}
