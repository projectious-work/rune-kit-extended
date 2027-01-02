//! `LinkContext`: the filter, selection and viewport that linked views share (`RKA-083`).

use std::collections::{BTreeMap, BTreeSet};

use super::{Id, ModelError};

/// A finite, increasing range of numbers, for a viewport or a filter. Its unit is the host's, such
/// as milliseconds for a shared time axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkRange {
    low: f64,
    high: f64,
}

impl LinkRange {
    /// The range from `low` to `high`. A number that is not finite gives `non_finite` (index 0 or
    /// 1); `high` not above `low` gives `invalid_domain`.
    pub fn new(low: f64, high: f64) -> Result<LinkRange, ModelError> {
        if let Some(index) = [low, high].iter().position(|n| !n.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if low >= high {
            return Err(ModelError::InvalidDomain);
        }
        Ok(LinkRange { low, high })
    }

    /// The lower end.
    pub fn low(self) -> f64 {
        self.low
    }

    /// The upper end.
    pub fn high(self) -> f64 {
        self.high
    }
}

/// What a filter on one field accepts. The host maps it to the filters of its views.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LinkFilter {
    /// One of these texts.
    OneOf(BTreeSet<String>),
    /// A number in this range.
    Within(LinkRange),
}

/// What a view changed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LinkChange {
    /// The filter of a field; `None` removes it.
    Filter {
        /// The field.
        field: Id,
        /// The new filter.
        filter: Option<LinkFilter>,
    },
    /// The selected items.
    Selection(BTreeSet<Id>),
    /// The shared range of the axis; `None` for all of it.
    Viewport(Option<LinkRange>),
}

/// One change of a [`LinkContext`], with the view that caused it.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkEvent {
    /// The view that caused the change.
    pub source: Id,
    /// What changed.
    pub change: LinkChange,
}

impl LinkEvent {
    /// Whether `view` caused the change, so that it does not apply its own change again.
    pub fn is_from(&self, view: &Id) -> bool {
        self.source == *view
    }
}

/// The filter, selection and viewport that linked views share. The host keeps it, tells it what a
/// view changed and passes the event that it returns to the other views.
///
/// A call that changes nothing returns `None`, so that views that write back what they received do
/// not loop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkContext {
    filters: BTreeMap<Id, LinkFilter>,
    selection: BTreeSet<Id>,
    viewport: Option<LinkRange>,
}

impl LinkContext {
    /// The filters by field.
    pub fn filters(&self) -> &BTreeMap<Id, LinkFilter> {
        &self.filters
    }

    /// The selected items.
    pub fn selection(&self) -> &BTreeSet<Id> {
        &self.selection
    }

    /// The shared range of the axis.
    pub fn viewport(&self) -> Option<LinkRange> {
        self.viewport
    }

    /// Sets or removes the filter of `field`.
    pub fn filter(
        &mut self,
        source: Id,
        field: Id,
        filter: Option<LinkFilter>,
    ) -> Option<LinkEvent> {
        if self.filters.get(&field) == filter.as_ref() {
            return None;
        }
        match &filter {
            Some(filter) => self.filters.insert(field.clone(), filter.clone()),
            None => self.filters.remove(&field),
        };
        let change = LinkChange::Filter { field, filter };
        Some(LinkEvent { source, change })
    }

    /// Replaces the selection.
    pub fn select(&mut self, source: Id, items: impl IntoIterator<Item = Id>) -> Option<LinkEvent> {
        let items: BTreeSet<Id> = items.into_iter().collect();
        if self.selection == items {
            return None;
        }
        self.selection.clone_from(&items);
        let change = LinkChange::Selection(items);
        Some(LinkEvent { source, change })
    }

    /// Sets the shared range of the axis.
    pub fn view(&mut self, source: Id, range: Option<LinkRange>) -> Option<LinkEvent> {
        if self.viewport == range {
            return None;
        }
        self.viewport = range;
        let change = LinkChange::Viewport(range);
        Some(LinkEvent { source, change })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsh021_a_change_is_reported_once_with_its_source() {
        let (a, b) = (Id::new("a"), Id::new("b"));
        let mut link = LinkContext::default();
        let event = link
            .select(a.clone(), [Id::new("2"), Id::new("1")])
            .unwrap();
        assert!(event.is_from(&a) && !event.is_from(&b));
        assert_eq!(link.select(b.clone(), [Id::new("1"), Id::new("2")]), None);
        let one = LinkFilter::OneOf(["x".to_owned()].into());
        let field = Id::new("city");
        assert!(
            link.filter(a.clone(), field.clone(), Some(one.clone()))
                .is_some()
        );
        assert_eq!(link.filter(b.clone(), field.clone(), Some(one)), None);
        assert!(link.filter(b.clone(), field.clone(), None).is_some());
        assert_eq!(link.filter(b.clone(), field, None), None);
        let range = LinkRange::new(1.0, 2.0).unwrap();
        assert!(link.view(a.clone(), Some(range)).is_some());
        assert_eq!(link.view(b, Some(range)), None);
        assert_eq!(
            link.viewport().map(|r| (r.low(), r.high())),
            Some((1.0, 2.0))
        );
    }

    #[test]
    fn dsh022_impossible_ranges_are_refused() {
        let code = |low, high| LinkRange::new(low, high).map_err(|e| e.code());
        assert_eq!(code(f64::NAN, 1.0), Err("non_finite"));
        assert_eq!(code(0.0, f64::INFINITY), Err("non_finite"));
        assert_eq!(code(1.0, 1.0), Err("invalid_domain"));
        assert_eq!(code(2.0, 1.0), Err("invalid_domain"));
    }
}
