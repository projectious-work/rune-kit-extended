//! A design as JSON. It may come from anyone, and from a newer release.

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{
    DESIGN_BYTES, DesignField, DesignGroup, DesignKind, DesignOption, DesignPage, DesignPart,
    DesignSection, FormDesign, Rest, SCHEMA_VERSION,
};
use crate::model::base::{Id, ModelError};
use crate::model::form::{Conditions, FieldValue};

/// The kind of a part that is a group.
const GROUP: &str = "group";
pub(super) const SHOWN_IF: &str = "shown_if";
/// The other settings of a field or group that a newer release may write in another way.
const SETTINGS: [&str; 9] = [
    "help", "required", "least", "most", "start", "wide", "item", "min", "max",
];
/// The rows of a group that does not say how many it has.
const FEWEST: usize = 0;
const MOST: usize = 20;
/// The greatest number that new identities go on from. More would come from no user.
pub(super) const LAST: u64 = 1_000_000_000_000_000;

/// An object that is read entry by entry; what is left at the end is unknown.
struct Object(Map<String, Value>);

/// The error of text that is no design.
const WRONG: ModelError = ModelError::InvalidDomain;

impl Object {
    fn of(value: Value) -> Result<Object, ModelError> {
        match value {
            Value::Object(map) => Ok(Object(map)),
            _ => Err(WRONG),
        }
    }

    fn take<T>(
        &mut self,
        name: &str,
        read: impl FnOnce(Value) -> Option<T>,
    ) -> Result<Option<T>, ModelError> {
        match self.0.remove(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => read(value).map(Some).ok_or(WRONG),
        }
    }

    fn text(&mut self, name: &str) -> Result<String, ModelError> {
        let text = self.take(name, |value| match value {
            Value::String(text) => Some(text),
            _ => None,
        })?;
        Ok(text.unwrap_or_default())
    }

    /// A setting. One that cannot be read, such as one of a newer release, stays with what is unknown,
    /// and [`FormDesign::problems`] names it.
    fn setting<T>(&mut self, name: &str, read: impl FnOnce(&Value) -> Option<T>) -> Option<T> {
        let value = read(self.0.get(name)?)?;
        self.0.remove(name);
        Some(value)
    }

    /// A setting that is a text.
    fn words(&mut self, name: &str) -> String {
        let text = self.setting(name, |value| value.as_str().map(str::to_owned));
        text.unwrap_or_default()
    }

    /// An identity, which has to be there.
    fn id(&mut self) -> Result<Id, ModelError> {
        let id = self.text("id")?;
        if id.is_empty() {
            return Err(WRONG);
        }
        Ok(Id::new(id))
    }

    fn flag(&mut self, name: &str) -> bool {
        self.setting(name, Value::as_bool).unwrap_or(false)
    }

    fn count(&mut self, name: &str, usual: usize) -> usize {
        let count = |value: &Value| usize::try_from(value.as_u64()?).ok();
        self.setting(name, count).unwrap_or(usual)
    }

    fn list<T>(
        &mut self,
        name: &str,
        read: impl FnMut(Value) -> Result<T, ModelError>,
    ) -> Result<Vec<T>, ModelError> {
        let all = self.take(name, |value| match value {
            Value::Array(all) => Some(all),
            _ => None,
        })?;
        all.unwrap_or_default().into_iter().map(read).collect()
    }

    /// The condition. One that cannot be read, such as one of a newer release, stays with what is
    /// unknown, and [`FormDesign::problems`] names it.
    fn conditions(&mut self) -> Conditions {
        let read = self.0.get(SHOWN_IF).map(Conditions::deserialize);
        let Some(Ok(read)) = read else {
            return Conditions::default();
        };
        self.0.remove(SHOWN_IF);
        read
    }

    fn rest(self) -> Rest {
        Rest(self.0.into_iter().collect())
    }
}

fn page(value: Value) -> Result<DesignPage, ModelError> {
    let mut from = Object::of(value)?;
    Ok(DesignPage {
        id: from.id()?,
        title: from.text("title")?,
        sections: from.list("sections", section)?,
        rest: from.rest(),
    })
}

fn section(value: Value) -> Result<DesignSection, ModelError> {
    let mut from = Object::of(value)?;
    Ok(DesignSection {
        id: from.id()?,
        title: from.text("title")?,
        two_columns: from.setting("columns", two_columns).unwrap_or(false),
        parts: from.list("parts", part)?,
        rest: from.rest(),
    })
}

/// Whether fields stand in two columns; another number is one of a newer release.
fn two_columns(value: &Value) -> Option<bool> {
    match value.as_u64()? {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

fn part(value: Value) -> Result<DesignPart, ModelError> {
    let is_group = value.get("kind").and_then(Value::as_str) == Some(GROUP);
    if !is_group {
        return field(value).map(DesignPart::Field);
    }
    let mut from = Object::of(value)?;
    from.0.remove("kind");
    Ok(DesignPart::Group(DesignGroup {
        id: from.id()?,
        label: from.text("label")?,
        item: from.words("item"),
        min: from.count("min", FEWEST),
        max: from.count("max", MOST),
        fields: from.list("fields", field)?,
        shown_if: from.conditions(),
        rest: from.rest(),
    }))
}

fn field(value: Value) -> Result<DesignField, ModelError> {
    let mut from = Object::of(value)?;
    let (id, kind) = (from.id()?, DesignKind::named(&from.text("kind")?));
    let label = from.text("label")?;
    let mut out = DesignField::new(id.as_str(), label, kind);
    // The settings of an unknown kind can mean anything, so they are kept as they are.
    if !matches!(out.kind, DesignKind::Other(_)) {
        out.help = from.words("help");
        out.required = from.flag("required");
        out.least = from.words("least");
        out.most = from.words("most");
        out.options = from.list("options", option)?;
        let kind = out.kind.clone();
        out.start = from.setting("start", |value| match value {
            Value::String(text) if kind.has_options() => {
                Some(FieldValue::Choice(Some(Id::new(text.as_str()))))
            }
            Value::String(text) => Some(FieldValue::Text(text.clone())),
            Value::Bool(set) => Some(FieldValue::Flag(*set)),
            _ => None,
        });
        out.shown_if = from.conditions();
        out.wide = from.flag("wide");
    }
    out.rest = from.rest();
    Ok(out)
}

fn option(value: Value) -> Result<DesignOption, ModelError> {
    let mut from = Object::of(value)?;
    Ok(DesignOption {
        id: from.id()?,
        label: from.text("label")?,
        rest: from.rest(),
    })
}

/// An object from what is unknown and what is known. Entries that say nothing are left out.
fn object(rest: &Rest, known: Vec<(&str, Value)>) -> Value {
    let mut out: Map<String, Value> = rest.0.clone().into_iter().collect();
    for (name, value) in known {
        let says = match &value {
            Value::Null | Value::Bool(false) => false,
            Value::String(text) => !text.is_empty(),
            Value::Array(all) => !all.is_empty(),
            _ => true,
        };
        if says {
            out.insert(name.to_owned(), value);
        }
    }
    Value::Object(out)
}

fn all<T>(entries: &[T], write: impl Fn(&T) -> Value) -> Value {
    Value::Array(entries.iter().map(write).collect())
}

fn write_conditions(conditions: &Conditions) -> Value {
    if conditions.is_empty() {
        return Value::Null;
    }
    serde_json::to_value(conditions).unwrap_or(Value::Null)
}

fn write_field(field: &DesignField) -> Value {
    let start = match &field.start {
        Some(FieldValue::Text(text)) => json!(text),
        // A box that is not set starts as one without a value does.
        Some(FieldValue::Flag(set)) => json!(set),
        Some(FieldValue::Choice(Some(id))) => json!(id.as_str()),
        Some(FieldValue::Choice(None)) | None => Value::Null,
    };
    let option = |option: &DesignOption| {
        let known = vec![
            ("id", json!(option.id.as_str())),
            ("label", json!(option.label)),
        ];
        object(&option.rest, known)
    };
    let known = vec![
        ("id", json!(field.id.as_str())),
        ("kind", json!(field.kind.name())),
        ("label", json!(field.label)),
        ("help", json!(field.help)),
        ("required", json!(field.required)),
        ("least", json!(field.least)),
        ("most", json!(field.most)),
        ("options", all(&field.options, option)),
        ("start", start),
        (SHOWN_IF, write_conditions(&field.shown_if)),
        ("wide", json!(field.wide)),
    ];
    object(&field.rest, known)
}

fn write_part(part: &DesignPart) -> Value {
    let group = match part {
        DesignPart::Field(field) => return write_field(field),
        DesignPart::Group(group) => group,
    };
    // A number that could not be read stays until the user sets another one.
    let rows = |name: &str, count: usize, usual: usize| {
        if count == usual && group.rest.0.contains_key(name) {
            return Value::Null;
        }
        json!(count)
    };
    let known = vec![
        ("id", json!(group.id.as_str())),
        ("kind", json!(GROUP)),
        ("label", json!(group.label)),
        ("item", json!(group.item)),
        ("min", rows("min", group.min, FEWEST)),
        ("max", rows("max", group.max, MOST)),
        ("fields", all(&group.fields, write_field)),
        (SHOWN_IF, write_conditions(&group.shown_if)),
    ];
    object(&group.rest, known)
}

fn write_section(section: &DesignSection) -> Value {
    let columns = if section.two_columns {
        json!(2)
    } else {
        Value::Null
    };
    let known = vec![
        ("id", json!(section.id.as_str())),
        ("title", json!(section.title)),
        ("columns", columns),
        ("parts", all(&section.parts, write_part)),
    ];
    object(&section.rest, known)
}

fn write_page(page: &DesignPage) -> Value {
    let known = vec![
        ("id", json!(page.id.as_str())),
        ("title", json!(page.title)),
        ("sections", all(&page.sections, write_section)),
    ];
    object(&page.rest, known)
}

impl Rest {
    /// Whether a condition was stored that this release cannot read.
    pub(super) fn has_condition(&self) -> bool {
        self.0.contains_key(SHOWN_IF)
    }

    /// Whether another setting was stored that this release cannot read.
    pub(super) fn has_setting(&self) -> bool {
        SETTINGS.iter().any(|name| self.0.contains_key(*name))
    }
}

impl FormDesign {
    /// The design as JSON, with all that a newer release stored in it.
    pub fn to_json(&self) -> String {
        let known = vec![
            ("schema_version", json!(self.version)),
            ("title", json!(self.title)),
            ("next", json!(self.next)),
            ("pages", all(&self.pages, write_page)),
        ];
        object(&self.rest, known).to_string()
    }

    /// Reads a stored design. What this release does not know, such as a setting or a kind of field
    /// of a newer one, is kept and written again.
    ///
    /// # Errors
    ///
    /// `invalid_domain` if the text is no design, `duplicate_id` and `limit_exceeded` as for
    /// [`FormDesign::new`].
    pub fn from_json(text: &str) -> Result<FormDesign, ModelError> {
        if text.len() > DESIGN_BYTES {
            return Err(ModelError::LimitExceeded {
                limit: "design_bytes",
            });
        }
        let value = serde_json::from_str(text).map_err(|_| WRONG)?;
        let mut from = Object::of(value)?;
        let version = from.take("schema_version", |value| {
            u32::try_from(value.as_u64()?).ok().filter(|v| *v > 0)
        })?;
        let mut design = FormDesign {
            version: version.ok_or(WRONG)?.max(SCHEMA_VERSION),
            title: from.text("title")?,
            next: from
                .take("next", |value| value.as_u64())?
                .unwrap_or(1)
                .min(LAST),
            pages: from.list("pages", page)?,
            rest: from.rest(),
            changes: 0,
        };
        design.validate()?;
        design.count_on();
        Ok(design)
    }
}
