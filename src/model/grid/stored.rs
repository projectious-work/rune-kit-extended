//! How a [`ViewConfig`] is stored. The layout has types of its own, so that a renamed field or variant
//! in the model cannot change files that users already have.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    CellValue, ColumnView, Condition, ConditionGroup, Decimal, Filter, FilterSpec, Finite, Join,
    SCHEMA_VERSION, SortSpec, ViewConfig,
};
use crate::model::base::Id;
use crate::model::time::{Date, Instant};

/// A value; numbers and times that JSON would round or not know are text.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Value {
    Missing,
    Text(String),
    Boolean(bool),
    Integer(i64),
    Decimal(String),
    /// Text, because not every JSON reader gives back the float that was written.
    Float(String),
    Date(String),
    Instant(String),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Test {
    Is(Vec<Value>),
    IsNot(Vec<Value>),
    Contains(String),
    NotContains(String),
    AtLeast(Value),
    AtMost(Value),
    Missing,
    Present,
}

#[derive(Serialize, Deserialize)]
struct Sort {
    column: String,
    descending: bool,
}

#[derive(Serialize, Deserialize)]
struct Column {
    id: String,
    visible: bool,
    width: f32,
    frozen: bool,
}

/// One part of a condition: a test of a column, or a group of parts.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Part {
    Test(String, Test),
    All(Vec<Part>),
    Any(Vec<Part>),
}

#[derive(Serialize, Deserialize)]
struct Layout {
    schema_version: u32,
    sort: Vec<Sort>,
    filters: Vec<(String, Test)>,
    /// Since version 2; version 1 has none.
    #[serde(default)]
    condition: Option<Part>,
    search: String,
    group: Vec<String>,
    columns: Vec<Column>,
}

/// Any version. Another version may have other fields, so only its number is read.
#[derive(Deserialize)]
#[serde(untagged)]
enum Stored {
    Known(Layout),
    Other { schema_version: u32 },
}

impl From<&CellValue> for Value {
    fn from(value: &CellValue) -> Value {
        match value {
            CellValue::Missing => Value::Missing,
            CellValue::Text(v) => Value::Text(v.clone()),
            CellValue::Boolean(v) => Value::Boolean(*v),
            CellValue::Integer(v) => Value::Integer(*v),
            CellValue::Decimal(v) => Value::Decimal(v.to_string()),
            CellValue::Float(v) => Value::Float(format!("{:?}", v.get())),
            CellValue::Date(v) => Value::Date(v.to_string()),
            CellValue::Instant(v) => Value::Instant(v.to_string()),
        }
    }
}

/// Reads what a [`Date`] writes. A year before 0 has a sign and six digits, which [`Date::parse`]
/// does not take.
fn date(text: &str) -> Option<Date> {
    let Some(rest) = text.strip_prefix("-00") else {
        return Date::parse(text);
    };
    let year: i16 = rest.get(..4)?.parse().ok()?;
    let mut parts = rest.get(4..)?.strip_prefix('-')?.split('-');
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    match parts.next() {
        Some(_) => None,
        None => Date::new(year.checked_neg()?, month, day),
    }
}

impl Value {
    fn read(self) -> Option<CellValue> {
        Some(match self {
            Value::Missing => CellValue::Missing,
            Value::Text(v) => CellValue::Text(v),
            Value::Boolean(v) => CellValue::Boolean(v),
            Value::Integer(v) => CellValue::Integer(v),
            Value::Decimal(v) => CellValue::Decimal(Decimal::parse(&v)?),
            Value::Float(v) => CellValue::Float(Finite::new(v.parse().ok()?).ok()?),
            Value::Date(v) => CellValue::Date(date(&v)?),
            Value::Instant(v) => CellValue::Instant(Instant::parse(&v)?),
        })
    }
}

impl Test {
    /// `None` for a test of the host, which is a function and cannot be stored.
    pub(super) fn of(filter: &Filter) -> Option<Test> {
        Some(match filter {
            Filter::Is(all) => Test::Is(all.iter().map(Value::from).collect()),
            Filter::IsNot(all) => Test::IsNot(all.iter().map(Value::from).collect()),
            Filter::Contains(text) => Test::Contains(text.clone()),
            Filter::NotContains(text) => Test::NotContains(text.clone()),
            Filter::AtLeast(limit) => Test::AtLeast(limit.into()),
            Filter::AtMost(limit) => Test::AtMost(limit.into()),
            Filter::Missing => Test::Missing,
            Filter::Present => Test::Present,
            Filter::Custom(..) => return None,
        })
    }

    pub(super) fn read(self) -> Option<Filter> {
        let list = |all: Vec<Value>| all.into_iter().map(Value::read).collect::<Option<_>>();
        Some(match self {
            Test::Is(all) => Filter::Is(list(all)?),
            Test::IsNot(all) => Filter::IsNot(list(all)?),
            Test::Contains(text) => Filter::Contains(text),
            Test::NotContains(text) => Filter::NotContains(text),
            Test::AtLeast(limit) => Filter::AtLeast(limit.read()?),
            Test::AtMost(limit) => Filter::AtMost(limit.read()?),
            Test::Missing => Filter::Missing,
            Test::Present => Filter::Present,
        })
    }
}

impl Part {
    /// `None` for a test of the host. Such a test inside a group is left out.
    fn of(condition: &Condition) -> Option<Part> {
        Some(match condition {
            Condition::Test(spec) => {
                Part::Test(spec.column.as_str().to_owned(), Test::of(&spec.filter)?)
            }
            Condition::Group(group) => Part::group(group),
        })
    }

    fn group(group: &ConditionGroup) -> Part {
        let parts = group.parts.iter().filter_map(Part::of).collect();
        match group.join {
            Join::All => Part::All(parts),
            Join::Any => Part::Any(parts),
        }
    }

    fn read(self) -> Option<Condition> {
        let group = |join, parts: Vec<Part>| {
            let parts = parts.into_iter().map(Part::read).collect::<Option<_>>()?;
            Some(Condition::Group(ConditionGroup { join, parts }))
        };
        match self {
            Part::Test(column, test) => Some(Condition::Test(FilterSpec {
                column: Id::new(column),
                filter: test.read()?,
            })),
            Part::All(parts) => group(Join::All, parts),
            Part::Any(parts) => group(Join::Any, parts),
        }
    }
}

impl Layout {
    fn read(self) -> Option<ViewConfig> {
        let sort = |s: Sort| SortSpec {
            column: Id::new(s.column),
            descending: s.descending,
        };
        let filter = |(column, test): (String, Test)| {
            Some(FilterSpec {
                column: Id::new(column),
                filter: test.read()?,
            })
        };
        let column = |c: Column| ColumnView {
            id: Id::new(c.id),
            visible: c.visible,
            width: c.width,
            frozen: c.frozen,
        };
        let condition = match self.condition.map(Part::read) {
            None => ConditionGroup::default(),
            Some(part) => match part? {
                Condition::Group(group) => group,
                test @ Condition::Test(_) => ConditionGroup::all([test]),
            },
        };
        Some(ViewConfig {
            // An older arrangement is one of this version from here on.
            schema_version: SCHEMA_VERSION,
            sort: self.sort.into_iter().map(sort).collect(),
            filters: self
                .filters
                .into_iter()
                .map(filter)
                .collect::<Option<_>>()?,
            condition,
            search: self.search,
            group: self.group.into_iter().map(Id::new).collect(),
            columns: self.columns.into_iter().map(column).collect(),
        })
    }
}

/// `Custom` filters are left out.
impl Serialize for ViewConfig {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = |id: &Id| id.as_str().to_owned();
        let sort = |s: &SortSpec| Sort {
            column: text(&s.column),
            descending: s.descending,
        };
        let column = |c: &ColumnView| Column {
            id: text(&c.id),
            visible: c.visible,
            width: c.width,
            frozen: c.frozen,
        };
        let filters = self.filters.iter();
        Layout {
            schema_version: self.schema_version,
            sort: self.sort.iter().map(sort).collect(),
            filters: filters
                .filter_map(|f| Some((text(&f.column), Test::of(&f.filter)?)))
                .collect(),
            condition: (!self.condition.is_empty()).then(|| Part::group(&self.condition)),
            search: self.search.clone(),
            group: self.group.iter().map(text).collect(),
            columns: self.columns.iter().map(column).collect(),
        }
        .serialize(serializer)
    }
}

/// Reads self-describing formats such as JSON. Of another version only the number is read, and
/// reading fails with an error that says `unsupported_version` and the number (`RKA-018`). Version 1 is
/// read as one without a condition.
impl<'de> Deserialize<'de> for ViewConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<ViewConfig, D::Error> {
        let wrong = || serde::de::Error::custom("this is no stored table arrangement");
        match Stored::deserialize(deserializer).map_err(|_| wrong())? {
            Stored::Known(layout) if (1..=SCHEMA_VERSION).contains(&layout.schema_version) => {
                layout.read().ok_or_else(wrong)
            }
            Stored::Known(Layout { schema_version, .. }) | Stored::Other { schema_version }
                if !(1..=SCHEMA_VERSION).contains(&schema_version) =>
            {
                // An empty value in its place could be stored again over the newer file.
                Err(serde::de::Error::custom(format_args!(
                    "unsupported_version {schema_version} of a stored table arrangement"
                )))
            }
            _ => Err(wrong()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::model::base::Id;
    use crate::model::grid::{
        CellValue, ColumnView, Decimal, Filter, FilterSpec, Finite, SortSpec, ViewConfig,
    };
    use crate::model::time::Date;

    fn config() -> ViewConfig {
        let id = |id: &str| Id::new(id);
        let filter = |filter| FilterSpec {
            column: id("a"),
            filter,
        };
        let date = CellValue::Date(Date::new(2026, 2, 28).unwrap());
        ViewConfig {
            sort: vec![SortSpec {
                column: id("a"),
                descending: true,
            }],
            filters: vec![
                filter(Filter::Is(vec![
                    CellValue::Missing,
                    date,
                    CellValue::Boolean(true),
                ])),
                filter(Filter::AtLeast(CellValue::Decimal(
                    Decimal::parse("12.50").unwrap(),
                ))),
                filter(Filter::AtMost(CellValue::Integer(i64::MAX))),
                filter(Filter::Present),
            ],
            search: "ber".into(),
            group: vec![id("b")],
            columns: vec![ColumnView {
                id: id("b"),
                visible: false,
                width: 80.5,
                frozen: true,
            }],
            ..ViewConfig::default()
        }
    }

    #[test]
    fn dgr009_an_arrangement_survives_storing() {
        let mut stored = config();
        let custom = Filter::Custom("even".into(), Arc::new(|_| true));
        stored.filters.push(FilterSpec {
            column: Id::new("a"),
            filter: custom,
        });
        let text = serde_json::to_string(&stored).unwrap();
        assert!(text.contains(r#"{"decimal":"12.50"}"#), "{text}");
        let read: ViewConfig = serde_json::from_str(&text).unwrap();
        assert_eq!(read, config(), "all but the custom filter");
        assert!(read.check().is_ok());
    }

    #[test]
    fn dgr009_a_float_keeps_every_digit_with_any_reader() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut values = vec![0.952_244_455_291_193_7, -0.0, 1e300, f64::MIN_POSITIVE];
        values.extend((0..2_000).map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1_u64 << 53) as f64
        }));
        let float = |v: &f64| CellValue::Float(Finite::new(*v).unwrap());
        let mut stored = config();
        stored.filters = vec![FilterSpec {
            column: Id::new("a"),
            filter: Filter::Is(values.iter().map(float).collect()),
        }];
        let text = serde_json::to_string(&stored).unwrap();
        let read: ViewConfig = serde_json::from_str(&text).unwrap();
        let Filter::Is(read) = &read.filters[0].filter else {
            panic!("{read:?}");
        };
        let wrong = read.iter().zip(&values).filter(|(r, v)| **r != float(v));
        assert_eq!(wrong.count(), 0);
    }

    #[test]
    fn dgr009_a_date_before_the_year_zero_survives_storing() {
        let mut stored = config();
        stored.filters = vec![FilterSpec {
            column: Id::new("a"),
            filter: Filter::AtLeast(CellValue::Date(Date::new(-44, 3, 15).unwrap())),
        }];
        let text = serde_json::to_string(&stored).unwrap();
        assert_eq!(serde_json::from_str::<ViewConfig>(&text).unwrap(), stored);
        let wrong = text.replace("-000044-03-15", "-000044-02-30");
        assert!(serde_json::from_str::<ViewConfig>(&wrong).is_err());
    }

    #[test]
    fn dgr009_hostile_input_is_an_error() {
        let text = serde_json::to_string(&config()).unwrap();
        let twice = text.replacen('{', r#"{"schema_version":99,"#, 1);
        let large = text.replace(&i64::MAX.to_string(), "9223372036854775808");
        let long = text.replace("12.50", &"9".repeat(10_000));
        let deep = format!(r#"{{"schema_version":99,"x":{}"#, "[".repeat(100_000));
        let negative = text.replace("\"schema_version\":2", "\"schema_version\":-1");
        for wrong in [&twice, &large, &long, &deep, &negative] {
            assert!(serde_json::from_str::<ViewConfig>(wrong).is_err());
        }
        // A width beyond f32 becomes infinite, which the check refuses.
        let wide = text.replace("80.5", "1e39");
        let read: ViewConfig = serde_json::from_str(&wide).unwrap();
        assert_eq!(read.check().unwrap_err().code(), "non_finite");
    }

    #[test]
    fn dgr009_other_versions_are_refused_whatever_their_fields() {
        let text = serde_json::to_string(&config()).unwrap();
        let newer = text.replace("\"schema_version\":2", "\"schema_version\":99");
        for newer in [
            newer.as_str(),
            r#"{"columns":{"new":1},"schema_version":99}"#,
        ] {
            let error = serde_json::from_str::<ViewConfig>(newer).unwrap_err();
            let error = error.to_string();
            assert!(error.contains("unsupported_version 99"), "{error}");
        }
        for wrong in [
            r#"{"schema_version":1}"#,
            "{}",
            "[]",
            &text.replace("12.50", "12,50"),
        ] {
            assert!(
                serde_json::from_str::<ViewConfig>(wrong).is_err(),
                "{wrong}"
            );
        }
    }
}
