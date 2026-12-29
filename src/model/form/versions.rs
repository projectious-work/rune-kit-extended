//! Earlier versions of a record or document, and what differs between two records
//! (`version-history`).

use std::collections::{BTreeMap, BTreeSet};

use crate::model::base::{Id, ModelError};

/// A version that the host keeps. Its texts are shown as the host writes them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Version {
    /// Unique in the list.
    pub id: Id,
    /// When it was made, in the words of the host.
    pub time: String,
    /// Who made it.
    pub author: Option<String>,
    /// What the author said about it.
    pub note: Option<String>,
    /// Whether it is the one in use now.
    pub present: bool,
}

impl Version {
    /// An earlier version without author and note.
    pub fn new(id: impl Into<String>, time: impl Into<String>) -> Version {
        Version {
            id: Id::new(id),
            time: time.into(),
            author: None,
            note: None,
            present: false,
        }
    }

    /// Who made it.
    #[must_use]
    pub fn author(mut self, author: impl Into<String>) -> Version {
        self.author = Some(author.into());
        self
    }

    /// What the author said about it.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Version {
        self.note = Some(note.into());
        self
    }

    /// Marks it as the one in use now.
    #[must_use]
    pub fn present(mut self) -> Version {
        self.present = true;
        self
    }
}

/// One field of a record in one version. The value is what the user reads, so the host writes
/// numbers and dates in its locale and leaves out what the user may not see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordField {
    /// Unique in the record, and the same in every version.
    pub id: Id,
    /// The name of the field.
    pub label: String,
    /// Its value; empty for a field without one.
    pub value: String,
}

impl RecordField {
    /// A field with its value.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> RecordField {
        RecordField {
            id: Id::new(id),
            label: label.into(),
            value: value.into(),
        }
    }
}

/// What a field holds in the earlier and in the present version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldDifference {
    /// The same value in both.
    Same(String),
    /// Two values.
    Changed {
        /// The value of the earlier version.
        earlier: String,
        /// The value of the present one.
        present: String,
    },
    /// Only the earlier version has the field.
    OnlyEarlier(String),
    /// Only the present version has the field.
    OnlyPresent(String),
}

/// One field of two compared records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparedField {
    /// The field.
    pub id: Id,
    /// Its name, that of the present version where both have one.
    pub label: String,
    /// What it holds in each version.
    pub difference: FieldDifference,
}

impl ComparedField {
    /// Whether both versions hold the same value.
    pub fn is_same(&self) -> bool {
        matches!(self.difference, FieldDifference::Same(_))
    }
}

/// Fails on the first identity that occurs twice.
fn unique(fields: &[RecordField]) -> Result<(), ModelError> {
    let mut seen = BTreeSet::new();
    match fields.iter().find(|field| !seen.insert(&field.id)) {
        Some(field) => Err(ModelError::DuplicateId {
            id: field.id.clone(),
        }),
        None => Ok(()),
    }
}

/// The fields that only the earlier version has and that followed `after` there.
fn only_earlier<'a>(
    gone: &mut BTreeMap<Option<&'a Id>, Vec<&'a RecordField>>,
    after: Option<&'a Id>,
) -> Vec<ComparedField> {
    let fields = gone.remove(&after).unwrap_or_default().into_iter();
    fields
        .map(|field| ComparedField {
            id: field.id.clone(),
            label: field.label.clone(),
            difference: FieldDifference::OnlyEarlier(field.value.clone()),
        })
        .collect()
}

/// Compares two versions of a record by the identities of their fields. The result has the order
/// of the present version; a field that only the earlier one has stands behind the field that it
/// followed there. The order itself is no difference.
pub fn compare_records(
    earlier: &[RecordField],
    present: &[RecordField],
) -> Result<Vec<ComparedField>, ModelError> {
    unique(earlier)?;
    unique(present)?;
    let before: BTreeMap<&Id, &RecordField> = earlier.iter().map(|f| (&f.id, f)).collect();
    let now: BTreeSet<&Id> = present.iter().map(|f| &f.id).collect();
    // The gone fields, by the kept field that they followed; `None` for those at the start.
    let mut gone: BTreeMap<Option<&Id>, Vec<&RecordField>> = BTreeMap::new();
    let mut after = None;
    for field in earlier {
        if now.contains(&field.id) {
            after = Some(&field.id);
        } else {
            gone.entry(after).or_default().push(field);
        }
    }
    let mut out = Vec::with_capacity(present.len());
    out.extend(only_earlier(&mut gone, None));
    for field in present {
        let value = field.value.clone();
        let difference = match before.get(&field.id) {
            Some(old) if old.value == value => FieldDifference::Same(value),
            Some(old) => FieldDifference::Changed {
                earlier: old.value.clone(),
                present: value,
            },
            None => FieldDifference::OnlyPresent(value),
        };
        out.push(ComparedField {
            id: field.id.clone(),
            label: field.label.clone(),
            difference,
        });
        out.extend(only_earlier(&mut gone, Some(&field.id)));
    }
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn record(fields: &[(&str, &str)]) -> Vec<RecordField> {
        let field = |(id, value): &(&str, &str)| RecordField::new(*id, id.to_uppercase(), *value);
        fields.iter().map(field).collect()
    }

    fn ids(fields: &[ComparedField]) -> Vec<&str> {
        fields.iter().map(|f| f.id.as_str()).collect()
    }

    #[test]
    fn vhi010_each_field_has_one_of_four_differences() {
        let earlier = record(&[("a", "1"), ("b", "2"), ("c", "")]);
        let present = record(&[("a", "1"), ("b", "3"), ("d", "4")]);
        let found = compare_records(&earlier, &present).unwrap();
        let of = |id: &str| {
            &found
                .iter()
                .find(|f| f.id.as_str() == id)
                .unwrap()
                .difference
        };
        assert_eq!(of("a"), &FieldDifference::Same("1".into()));
        let changed = FieldDifference::Changed {
            earlier: "2".into(),
            present: "3".into(),
        };
        assert_eq!(of("b"), &changed);
        assert_eq!(of("c"), &FieldDifference::OnlyEarlier(String::new()));
        assert_eq!(of("d"), &FieldDifference::OnlyPresent("4".into()));
    }

    #[test]
    fn vhi011_gone_fields_stay_behind_the_field_they_followed() {
        let earlier = record(&[("x", ""), ("a", ""), ("y", ""), ("z", ""), ("b", "")]);
        let present = record(&[("b", ""), ("n", ""), ("a", "")]);
        let found = compare_records(&earlier, &present).unwrap();
        assert_eq!(ids(&found), ["x", "b", "n", "a", "y", "z"]);
        let moved = found.iter().find(|f| f.id.as_str() == "a").unwrap();
        assert!(moved.is_same(), "another place is no difference");
    }

    #[test]
    fn vhi011_the_name_is_that_of_the_present_version() {
        let earlier = [RecordField::new("a", "Old name", "1")];
        let present = [RecordField::new("a", "New name", "1")];
        let found = compare_records(&earlier, &present).unwrap();
        assert_eq!(found[0].label, "New name");
        assert!(found[0].is_same());
    }

    #[test]
    fn vhi012_a_repeated_identity_is_refused_on_either_side() {
        let twice = record(&[("a", "1"), ("a", "2")]);
        let once = record(&[("a", "1")]);
        for (earlier, present) in [(&twice, &once), (&once, &twice)] {
            let error = compare_records(earlier, present).unwrap_err();
            assert_eq!(error.code(), "duplicate_id");
        }
    }
}
