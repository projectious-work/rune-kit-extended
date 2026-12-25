//! How a [`PivotLayout`] is stored (`PVT-034`), with types of its own as for `ViewConfig`.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Measure, PivotAggregate, PivotField, PivotLayout, PivotOrder, VERSION};
use crate::model::base::Id;
use crate::model::grid::FilterSpec;
use crate::model::grid::stored::Test;

#[derive(Serialize, Deserialize)]
struct Field {
    column: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by_measure: Option<usize>,
    descending: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Summary {
    Count,
    Sum,
    Min,
    Max,
    Mean,
    Distinct,
}

#[derive(Serialize, Deserialize)]
struct Value {
    column: String,
    aggregate: Summary,
}

#[derive(Serialize, Deserialize)]
struct Layout {
    schema_version: u32,
    rows: Vec<Field>,
    columns: Vec<Field>,
    measures: Vec<Value>,
    filters: Vec<(String, Test)>,
}

/// Any version. Another version may have other fields, so only its number is read.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Known(Layout),
    Other { schema_version: u32 },
}

impl From<PivotAggregate> for Summary {
    fn from(a: PivotAggregate) -> Summary {
        match a {
            PivotAggregate::Count => Summary::Count,
            PivotAggregate::Sum => Summary::Sum,
            PivotAggregate::Min => Summary::Min,
            PivotAggregate::Max => Summary::Max,
            PivotAggregate::Mean => Summary::Mean,
            PivotAggregate::Distinct => Summary::Distinct,
        }
    }
}

impl From<Summary> for PivotAggregate {
    fn from(a: Summary) -> PivotAggregate {
        match a {
            Summary::Count => PivotAggregate::Count,
            Summary::Sum => PivotAggregate::Sum,
            Summary::Min => PivotAggregate::Min,
            Summary::Max => PivotAggregate::Max,
            Summary::Mean => PivotAggregate::Mean,
            Summary::Distinct => PivotAggregate::Distinct,
        }
    }
}

fn written(f: &PivotField) -> Field {
    Field {
        column: f.column.as_str().to_owned(),
        by_measure: f.order.measure,
        descending: f.order.descending,
    }
}

fn read(f: Field) -> PivotField {
    PivotField {
        column: Id::new(f.column),
        order: PivotOrder {
            measure: f.by_measure,
            descending: f.descending,
        },
    }
}

impl Layout {
    fn read(self) -> Option<PivotLayout> {
        let filter = |(column, test): (String, Test)| {
            Some(FilterSpec {
                column: Id::new(column),
                filter: test.read()?,
            })
        };
        let measure = |v: Value| Measure {
            column: Id::new(v.column),
            aggregate: v.aggregate.into(),
        };
        Some(PivotLayout {
            schema_version: self.schema_version,
            rows: self.rows.into_iter().map(read).collect(),
            columns: self.columns.into_iter().map(read).collect(),
            measures: self.measures.into_iter().map(measure).collect(),
            filters: self
                .filters
                .into_iter()
                .map(filter)
                .collect::<Option<_>>()?,
        })
    }
}

/// `Custom` filters are left out.
impl Serialize for PivotLayout {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let measure = |m: &Measure| Value {
            column: m.column.as_str().to_owned(),
            aggregate: m.aggregate.into(),
        };
        let filter = |f: &FilterSpec| Some((f.column.as_str().to_owned(), Test::of(&f.filter)?));
        Layout {
            schema_version: self.schema_version,
            rows: self.rows.iter().map(written).collect(),
            columns: self.columns.iter().map(written).collect(),
            measures: self.measures.iter().map(measure).collect(),
            filters: self.filters.iter().filter_map(filter).collect(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PivotLayout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<PivotLayout, D::Error> {
        use serde::de::Error;
        let unsupported = |version: u32| {
            D::Error::custom(format_args!(
                "unsupported_version {version} of a stored pivot layout"
            ))
        };
        match Stored::deserialize(deserializer)? {
            Stored::Known(layout) if layout.schema_version == VERSION => layout
                .read()
                .ok_or_else(|| D::Error::custom("a filter has a value that cannot be read")),
            Stored::Known(layout) => Err(unsupported(layout.schema_version)),
            Stored::Other { schema_version } => Err(unsupported(schema_version)),
        }
    }
}
