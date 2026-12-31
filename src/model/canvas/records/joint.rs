//! Two changes of one list, brought together: entry for entry, and in each of them field for field.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::{FieldKind, Record, RecordChoice, RecordField, Records};
use crate::model::base::Id;
use crate::model::canvas::merge::{Slot, Wins, slots, value};

/// Brings rows with names together. `both` does so with one that is in all three.
fn named<T: Clone + PartialEq>(
    [was, new, now]: [&[T]; 3],
    id: impl Fn(&T) -> &Id,
    wins: Wins,
    both: impl Fn([&T; 3]) -> T,
) -> Vec<T> {
    let places = |rows: &[T]| -> Vec<Option<usize>> {
        let at: HashMap<&Id, usize> = rows.iter().map(&id).zip(0..).collect();
        was.iter().map(|row| at.get(id(row)).copied()).collect()
    };
    let back = |a: usize, b: usize| wins == Wins::Back && was[a] != new[b];
    let slots = slots((&places(new), new.len()), (&places(now), now.len()), back);
    let mut known: HashSet<&Id> = now.iter().map(&id).collect();
    let mut out = Vec::with_capacity(slots.len());
    for slot in slots {
        match slot {
            Slot {
                was: Some(a),
                new: Some(b),
                now: Some(c),
            } => out.push(both([&was[a], &new[b], &now[c]])),
            Slot { now: Some(c), .. } => out.push(now[c].clone()),
            Slot { new: Some(b), .. } => {
                // It may be there already, such as when two people bring it back.
                if known.insert(id(&new[b])) {
                    out.push(new[b].clone());
                }
            }
            Slot { .. } => {}
        }
    }
    out
}

fn field([was, new, now]: [&RecordField; 3], wins: Wins) -> RecordField {
    let kind = match (&was.kind, &new.kind, &now.kind) {
        (FieldKind::Choice(a), FieldKind::Choice(b), FieldKind::Choice(c)) => {
            let one = |rows: [&RecordChoice; 3]| value(rows, wins);
            FieldKind::Choice(named([a, b, c], |choice| &choice.id, wins, one))
        }
        (a, b, c) => value([a, b, c], wins),
    };
    RecordField {
        id: now.id.clone(),
        name: value([&was.name, &new.name, &now.name], wins),
        kind,
        width: value([&was.width, &new.width, &now.width], wins),
    }
}

fn record([was, new, now]: [&Record; 3], wins: Wins) -> Record {
    let mut values = BTreeMap::new();
    let fields = [was, new, now].into_iter().flat_map(|r| r.values.keys());
    for field in fields.collect::<HashSet<_>>() {
        let [a, b, c] = [was, new, now].map(|record| record.values.get(field).cloned());
        if let Some(one) = value([&a, &b, &c], wins) {
            values.insert(field.clone(), one);
        }
    }
    Record {
        id: now.id.clone(),
        values,
    }
}

impl Records {
    /// `now` with what makes `new` of this list. `None` where that is beyond a limit.
    pub(in crate::model::canvas) fn merged(
        &self,
        new: &Records,
        now: &Records,
        wins: Wins,
    ) -> Option<Records> {
        let fields = named(
            [&self.fields, &new.fields, &now.fields],
            |field| &field.id,
            wins,
            |rows| field(rows, wins),
        );
        let mut records = named(
            [&self.records, &new.records, &now.records],
            |record| &record.id,
            wins,
            |rows| record(rows, wins),
        );
        // What one person wrote for a field that another one has made something else of.
        let known: HashMap<&Id, &RecordField> = fields.iter().map(|f| (&f.id, f)).collect();
        for record in &mut records {
            let fits = |id: &Id, value: &_| known.get(id).is_some_and(|f| f.takes(value).is_ok());
            record.values.retain(|id, value| fits(id, value));
        }
        // Without `..`, so that a new field is not forgotten.
        let out = Records {
            title: value([&self.title, &new.title, &now.title], wins),
            layout: value([&self.layout, &new.layout, &now.layout], wins),
            columns: value([&self.columns, &new.columns, &now.columns], wins),
            sections: value([&self.sections, &new.sections, &now.sections], wins),
            sorts: value([&self.sorts, &new.sorts, &now.sorts], wins),
            filters: value([&self.filters, &new.filters, &now.filters], wins),
            span: value([&self.span, &new.span, &now.span], wins),
            estimate: value([&self.estimate, &new.estimate, &now.estimate], wins),
            scale: value([&self.scale, &new.scale, &now.scale], wins),
            fields,
            records,
            mark: now.mark.clone(),
        };
        out.check().ok()?;
        Some(out)
    }
}
