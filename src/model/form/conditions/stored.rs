//! How [`Conditions`] are stored. The layout has types of its own, so that a renamed field or variant
//! in the model cannot change what hosts already have. An unknown comparison or value is an error: to
//! leave a test out would let conditions hold that do not.

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Conditions, Fact, FieldTest, TestGroup, TestOp, TestPart};
use crate::model::base::{Id, Join, ModelError};
use crate::model::form::Number;

/// The version of the layout that this release writes.
const VERSION: u32 = 1;

/// A value; numbers are text, because JSON would round them.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Value {
    Text(String),
    Number(String),
    Flag(bool),
    Choice(String),
    Day(String),
}

/// A test or a group.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Part {
    Test {
        number: u32,
        field: String,
        op: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value: Option<Value>,
    },
    All {
        number: u32,
        parts: Vec<Part>,
    },
    Any {
        number: u32,
        parts: Vec<Part>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    schema_version: u32,
    conditions: Part,
}

impl From<&Fact> for Value {
    fn from(fact: &Fact) -> Value {
        match fact {
            Fact::Text(text) => Value::Text(text.clone()),
            Fact::Number(number) => Value::Number(number.to_string()),
            Fact::Flag(set) => Value::Flag(*set),
            Fact::Choice(id) => Value::Choice(id.to_string()),
            Fact::Day(day) => Value::Day(day.clone()),
        }
    }
}

impl Value {
    pub(crate) fn read(self) -> Result<Fact, ModelError> {
        Ok(match self {
            Value::Text(text) => Fact::Text(text),
            Value::Number(text) => {
                let number = Number::parse(&text);
                Fact::Number(number.ok_or(ModelError::InvalidNumber { index: 0 })?)
            }
            Value::Flag(set) => Fact::Flag(set),
            Value::Choice(id) => Fact::Choice(Id::new(id)),
            Value::Day(day) => Fact::Day(day),
        })
    }
}

impl From<&TestGroup> for Part {
    fn from(group: &TestGroup) -> Part {
        let parts = group.parts.iter().map(|part| match part {
            TestPart::Group(group) => Part::from(group),
            TestPart::Test(test) => Part::Test {
                number: test.number,
                field: test.field.to_string(),
                op: test.op.id().to_owned(),
                value: test.value.as_ref().map(Value::from),
            },
        });
        let (number, parts) = (group.number, parts.collect());
        match group.join {
            Join::All => Part::All { number, parts },
            Join::Any => Part::Any { number, parts },
        }
    }
}

impl Part {
    /// The checked conditions.
    pub(crate) fn conditions(self) -> Result<Conditions, ModelError> {
        match self.read()? {
            TestPart::Group(group) => Conditions::new(group),
            TestPart::Test(test) => Err(ModelError::UnknownId { id: test.field }),
        }
    }

    fn read(self) -> Result<TestPart, ModelError> {
        let group = |number, join, parts: Vec<Part>| {
            let parts: Result<Vec<TestPart>, _> = parts.into_iter().map(Part::read).collect();
            let parts = parts?;
            Ok(TestPart::Group(TestGroup {
                number,
                join,
                parts,
            }))
        };
        match self {
            Part::All { number, parts } => group(number, Join::All, parts),
            Part::Any { number, parts } => group(number, Join::Any, parts),
            Part::Test {
                number,
                field,
                op,
                value,
            } => Ok(TestPart::Test(FieldTest {
                number,
                field: Id::new(field),
                op: TestOp::from_id(&op).ok_or(ModelError::UnknownId { id: Id::new(op) })?,
                value: value.map(Value::read).transpose()?,
            })),
        }
    }
}

impl Serialize for Conditions {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let layout = Layout {
            schema_version: VERSION,
            conditions: Part::from(self.root()),
        };
        layout.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Conditions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Conditions, D::Error> {
        let layout = Layout::deserialize(deserializer)?;
        if layout.schema_version != VERSION {
            let version = layout.schema_version;
            return Err(D::Error::custom(ModelError::UnsupportedVersion { version }));
        }
        layout.conditions.conditions().map_err(D::Error::custom)
    }
}
