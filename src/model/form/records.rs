//! Records with several values, and the search over all of them (`record-picker`).

use std::collections::BTreeSet;

use crate::model::base::{Id, ModelError};

/// The most columns of a list.
pub const RECORD_COLUMNS: usize = 12;
/// The most records of a list.
pub const RECORD_LIMIT: usize = 100_000;
/// The most letters of a search. The rest is ignored.
const QUERY_LIMIT: usize = 200;

/// A column of a list of records.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordColumn {
    /// Its heading.
    pub label: String,
    /// Its share of the width beside the others.
    pub share: f32,
    /// Whether its values stand at the end, as numbers do.
    pub at_end: bool,
}

impl RecordColumn {
    /// A column as wide as each other.
    pub fn new(label: impl Into<String>) -> RecordColumn {
        RecordColumn {
            label: label.into(),
            share: 1.0,
            at_end: false,
        }
    }

    /// Sets the share of the width; 2 is twice as wide as 1.
    pub fn share(mut self, share: f32) -> RecordColumn {
        self.share = share;
        self
    }

    /// Puts the values at the end of the column, as numbers need it.
    pub fn at_end(mut self) -> RecordColumn {
        self.at_end = true;
        self
    }
}

/// A record to choose, with one value for each column. The first one names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Its identity.
    pub id: Id,
    /// Its values in the order of the columns.
    pub values: Vec<String>,
    /// Whether it can only be seen.
    pub disabled: bool,
}

impl Record {
    /// A record that can be chosen.
    pub fn new<T: Into<String>>(
        id: impl Into<String>,
        values: impl IntoIterator<Item = T>,
    ) -> Record {
        Record {
            id: Id::new(id),
            values: values.into_iter().map(Into::into).collect(),
            disabled: false,
        }
    }

    /// Its first value.
    pub fn name(&self) -> &str {
        self.values.first().map_or("", String::as_str)
    }
}

/// The records to choose from.
#[derive(Clone, Debug)]
pub struct RecordList {
    columns: Vec<RecordColumn>,
    records: Vec<Record>,
    /// The values of each record in small letters, one per line.
    texts: Vec<String>,
    /// How many there are at the host, if it searches itself.
    total: Option<usize>,
}

impl RecordList {
    /// All records, which the list searches itself.
    ///
    /// # Errors
    ///
    /// `limit_exceeded` without a column, with more than [`RECORD_COLUMNS`], with more than
    /// [`RECORD_LIMIT`] records, or if a record has not one value for each column; `duplicate_id` if two records share an identity;
    /// `non_finite` if the share of a column is no number above zero.
    pub fn new(columns: Vec<RecordColumn>, records: Vec<Record>) -> Result<RecordList, ModelError> {
        if columns.is_empty() || columns.len() > RECORD_COLUMNS {
            return Err(ModelError::LimitExceeded {
                limit: "record_columns",
            });
        }
        if records.len() > RECORD_LIMIT {
            return Err(ModelError::LimitExceeded { limit: "records" });
        }
        if let Some(index) = columns
            .iter()
            .position(|c| !(c.share.is_finite() && c.share > 0.0))
        {
            return Err(ModelError::NonFinite { index });
        }
        let mut seen = BTreeSet::new();
        for record in &records {
            if !seen.insert(&record.id) {
                let id = record.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            if record.values.len() != columns.len() {
                return Err(ModelError::LimitExceeded {
                    limit: "record_values",
                });
            }
        }
        let texts = records.iter().map(|r| r.values.join("\n").to_lowercase());
        Ok(RecordList {
            texts: texts.collect(),
            columns,
            records,
            total: None,
        })
    }

    /// Marks the records as the ones that the host found for the search, out of `total`. They are
    /// all shown.
    pub fn found_by_host(mut self, total: usize) -> RecordList {
        self.total = Some(total);
        self
    }

    /// The columns.
    pub fn columns(&self) -> &[RecordColumn] {
        &self.columns
    }

    /// The records.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// The record with this identity.
    pub fn record(&self, id: &Id) -> Option<&Record> {
        self.records.iter().find(|r| r.id == *id)
    }

    /// How many records there are without a search.
    pub fn total(&self) -> usize {
        self.total
            .unwrap_or(self.records.len())
            .max(self.records.len())
    }

    /// The places of the records that hold every word of the search in any of their values, in
    /// order. Those with a value that is exactly the search come first.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let query: String = query.trim().chars().take(QUERY_LIMIT).collect();
        let query = query.to_lowercase();
        if query.is_empty() || self.total.is_some() {
            return (0..self.records.len()).collect();
        }
        let words: Vec<&str> = query.split_whitespace().collect();
        let holds = |text: &str| words.iter().all(|word| text.contains(word));
        let found = self.texts.iter().enumerate().filter(|(_, t)| holds(t));
        let exact = |text: &str| text.lines().any(|value| value == query);
        let (mut first, rest): (Vec<_>, Vec<_>) = found.partition(|(_, text)| exact(text));
        first.extend(rest);
        first.into_iter().map(|(at, _)| at).collect()
    }
}

#[cfg(test)]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{RECORD_COLUMNS, RECORD_LIMIT, Record, RecordColumn, RecordList};
    use crate::model::base::ModelError;

    fn columns() -> Vec<RecordColumn> {
        ["Name", "City", "Number"].map(RecordColumn::new).into()
    }

    fn list() -> RecordList {
        let records = vec![
            Record::new("a", ["Müller GmbH", "Köln", "4711"]),
            Record::new("b", ["Müller AG", "Bern", "14711"]),
            Record::new("c", ["Kölner Rad", "Bonn", "11"]),
            Record::new("d", ["Bern", "", "12"]),
        ];
        RecordList::new(columns(), records).unwrap()
    }

    /// `RPK-001`: every word is found in any value.
    #[test]
    fn rpk001_words_are_searched_in_all_values() {
        let list = list();
        assert_eq!(list.search(""), [0, 1, 2, 3]);
        assert_eq!(list.search("  MÜLLER  köln "), [0]);
        assert_eq!(list.search("köln"), [0, 2]);
        assert_eq!(list.search("müller 11"), [0, 1]);
        assert!(list.search("nobody").is_empty());
        assert_eq!(list.search(&"x".repeat(9_000)).len(), 0);
    }

    /// `RPK-002`: a value that is the search itself comes first.
    #[test]
    fn rpk002_an_exact_value_comes_first() {
        assert_eq!(list().search("bern"), [1, 3]);
        assert_eq!(list().search("11"), [2, 0, 1]);
        assert_eq!(list().search("Kölner Rad"), [2]);
    }

    /// `RPK-003`: what the host found is shown whole.
    #[test]
    fn rpk003_the_host_searches_itself() {
        let list = list().found_by_host(9_000);
        assert_eq!(list.search("anything").len(), 4);
        assert_eq!(list.total(), 9_000);
        assert_eq!(list.found_by_host(1).total(), 4);
    }

    /// `RPK-004`: what cannot be shown is refused.
    #[test]
    fn rpk004_refused_lists() {
        let new = |columns, records| RecordList::new(columns, records).map(|_| ());
        let one = || Record::new("a", ["1", "2", "3"]);
        assert!(new(Vec::new(), Vec::new()).is_err());
        assert!(new(vec![RecordColumn::new("x"); RECORD_COLUMNS + 1], Vec::new()).is_err());
        assert!(matches!(
            new(columns(), vec![one(), one()]),
            Err(ModelError::DuplicateId { .. })
        ));
        assert!(new(columns(), vec![Record::new("a", ["1"])]).is_err());
        for share in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(new(vec![RecordColumn::new("x").share(share)], Vec::new()).is_err());
        }
        let many = (0..=RECORD_LIMIT).map(|i| Record::new(i.to_string(), ["x"]));
        assert!(new(vec![RecordColumn::new("x")], many.collect()).is_err());
    }
}
