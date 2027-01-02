//! Changes of a JSON document, each as one replaced part of its text (`json-tree`).

use std::borrow::Cow;
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use super::json::{JsonDocument, JsonError, JsonFault, JsonKind, JsonLimits, Node};

/// What JSON calls white space.
const SPACE: [char; 4] = [' ', '\t', '\n', '\r'];
/// The name under which an object holds what was a single value.
const ONLY: &str = "value";

/// A change of a [`JsonDocument`]. Values are numbers as in all its functions, and places count from 0
/// among the entries of a list or an object. Its debug output holds no name and no text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JsonChange {
    /// Puts another value in place of one.
    Value {
        /// The value that goes.
        value: usize,
        /// The new one as JSON, such as a text with its quotes.
        text: String,
    },
    /// Gives another name to an entry of an object.
    Name {
        /// The value of the entry.
        value: usize,
        /// The name without quotes and escapes.
        name: String,
    },
    /// Turns a value into one of another kind.
    Kind {
        /// The value.
        value: usize,
        /// What it becomes.
        kind: JsonKind,
    },
    /// Puts a new entry into a list or an object.
    Add {
        /// The list or object.
        holder: usize,
        /// The place that the entry has then.
        place: usize,
        /// Its name without quotes and escapes; a list does not use it.
        name: String,
        /// Its value as JSON.
        text: String,
    },
    /// Takes an entry away.
    Remove {
        /// The value of the entry.
        value: usize,
    },
    /// Takes an entry with all it holds to another place.
    Move {
        /// The value of the entry.
        value: usize,
        /// The list or object that gets it.
        holder: usize,
        /// The entry of that one before which it will stand, as they stand before the change.
        place: usize,
        /// The name that it gets if it comes into another object.
        name: String,
    },
}

impl fmt::Debug for JsonChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, numbers): (_, &[(&str, usize)]) = match self {
            JsonChange::Value { value, .. } => ("Value", &[("value", *value)]),
            JsonChange::Name { value, .. } => ("Name", &[("value", *value)]),
            JsonChange::Kind { value, kind } => {
                let mut out = f.debug_struct("Kind");
                return out.field("value", value).field("kind", kind).finish();
            }
            JsonChange::Add { holder, place, .. } => {
                ("Add", &[("holder", *holder), ("place", *place)])
            }
            JsonChange::Remove { value } => ("Remove", &[("value", *value)]),
            JsonChange::Move {
                value,
                holder,
                place,
                ..
            } => (
                "Move",
                &[("value", *value), ("holder", *holder), ("place", *place)],
            ),
        };
        let mut out = f.debug_struct(name);
        for (field, number) in numbers {
            out.field(field, number);
        }
        out.finish_non_exhaustive()
    }
}

/// Why a change is not possible. It holds nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum JsonRefusal {
    /// There is no such value or place, or what should hold the entry is no list and no object.
    #[error("no such value or place")]
    Unknown,
    /// The whole document cannot go, move or have a name, and an item of a list has no name.
    #[error("this value cannot be changed like that")]
    Fixed,
    /// The new text is not exactly one JSON value.
    #[error("not one JSON value")]
    Syntax,
    /// Another entry of the object has the name.
    #[error("the name is taken")]
    Taken,
    /// The value holds others, which would be lost.
    #[error("the value holds others")]
    Holds,
    /// An entry cannot go into itself.
    #[error("an entry cannot go into itself")]
    Inside,
    /// Nothing would change.
    #[error("nothing would change")]
    Same,
    /// The result would be larger than the limit with this name.
    #[error("{0}")]
    Limit(&'static str),
}

/// What happens to the numbers of the values.
#[derive(Clone)]
pub(super) struct Shift {
    /// The values that leave their place, as numbered before.
    pub(super) cut: Range<usize>,
    /// Where others come in, as numbered after.
    pub(super) at: usize,
    /// How many come in.
    pub(super) count: usize,
    /// Whether they are those that left.
    pub(super) same: bool,
    /// Whether the value stays the one that it was, such as a list with other content.
    pub(super) stays: bool,
}

/// A change of a [`JsonDocument`] that is possible: a part of its text and what stands there instead,
/// with the document that results. Its debug output holds nothing of the text.
#[derive(Clone)]
#[non_exhaustive]
pub struct JsonEdit {
    range: Range<usize>,
    by: String,
    value: usize,
    document: Arc<JsonDocument>,
    about: usize,
    pub(super) shift: Shift,
}

impl fmt::Debug for JsonEdit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonEdit")
            .field("range", &self.range)
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

impl JsonEdit {
    /// The bytes of the text that go.
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// What stands there instead.
    pub fn by(&self) -> &str {
        &self.by
    }

    /// The value to go to after the change, as the new document numbers it.
    pub fn value(&self) -> usize {
        self.value
    }

    /// The document that results.
    pub fn document(&self) -> &JsonDocument {
        &self.document
    }

    /// The value that the change was about, as the document before numbers it: the one to go to after
    /// undo.
    pub(crate) fn about(&self) -> usize {
        self.about
    }

    pub(super) fn shared(&self) -> Arc<JsonDocument> {
        Arc::clone(&self.document)
    }

    /// Whether the change leads from this text to its document.
    pub(crate) fn fits(&self, text: &str) -> bool {
        let parts = (
            text.get(..self.range.start),
            text.get(self.range.end..),
            self.document.source(),
        );
        let (Some(before), Some(after), new) = parts else {
            return false;
        };
        new.strip_prefix(before)
            .and_then(|new| new.strip_prefix(self.by.as_str()))
            == Some(after)
    }
}

/// A text in quotes, with escapes only where JSON demands them.
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The JSON value that is the whole of a text, without the white space around it, and how many values
/// it has.
fn single(text: &str) -> Option<(&str, JsonDocument)> {
    let all = JsonLimits {
        bytes: usize::MAX,
        values: usize::MAX,
        depth: usize::MAX,
    };
    let text = text.trim_matches(SPACE);
    // The reader passes over a mark of the order of bytes, which stands only before a whole text.
    let read = JsonDocument::parse(text, &all).ok()?;
    (!text.starts_with('\u{feff}')).then_some((text, read))
}

/// Whether a text is a JSON number and nothing else.
pub(crate) fn is_number(text: &str) -> bool {
    text.starts_with(|c: char| c == '-' || c.is_ascii_digit())
        && single(text).is_some_and(|(whole, _)| whole.len() == text.len())
}

/// Parts of a text with what stands there instead, in the order of the text.
type Parts<'a> = Vec<(Range<usize>, Cow<'a, str>)>;

/// A change before its result is read.
struct Plan<'a> {
    parts: Parts<'a>,
    value: usize,
    about: usize,
    shift: Shift,
}

impl JsonDocument {
    fn node(&self, value: usize) -> Result<&Node, JsonRefusal> {
        self.nodes.get(value).ok_or(JsonRefusal::Unknown)
    }

    /// A list or an object.
    fn branch(&self, holder: usize) -> Result<&Node, JsonRefusal> {
        let node = self.node(holder)?;
        node.kind
            .is_branch()
            .then_some(node)
            .ok_or(JsonRefusal::Unknown)
    }

    /// The values that a list or an object holds itself.
    pub(super) fn inside(&self, holder: usize) -> impl Iterator<Item = usize> + '_ {
        let end = self.nodes.get(holder).map_or(0, |node| node.end);
        let mut at = holder + 1;
        std::iter::from_fn(move || {
            let here = at;
            at = self.nodes.get(here).filter(|_| here < end)?.end;
            Some(here)
        })
    }

    /// The list or object that holds a value; `None` for the whole document.
    pub fn holder(&self, value: usize) -> Option<usize> {
        let node = self.nodes.get(value).filter(|_| value > 0)?;
        Some(node.parent)
    }

    /// The place of a value in what holds it, from 0, also in an object; `None` for the whole document.
    pub fn place(&self, value: usize) -> Option<usize> {
        let node = self.nodes.get(value).filter(|_| value > 0)?;
        Some(node.place)
    }

    /// The value at a place of a list or an object.
    pub fn entry(&self, holder: usize, place: usize) -> Option<usize> {
        self.inside(holder).nth(place)
    }

    /// A name that no entry of an object has: the wanted one, or this with the first number from 2 on
    /// that makes it free.
    pub fn free_name(&self, holder: usize, wanted: &str) -> String {
        let object = self.kind(holder) == Some(JsonKind::Object);
        let taken: std::collections::HashSet<Cow<'_, str>> = self
            .inside(holder)
            .filter(|_| object)
            .filter_map(|at| self.name(at))
            .collect();
        if !taken.contains(wanted) {
            return wanted.to_owned();
        }
        let named = (2_usize..).map(|number| format!("{wanted} {number}"));
        let mut free = named.filter(|name| !taken.contains(name.as_str()));
        free.next().unwrap_or_default()
    }

    /// The change as one replaced part of the text, with the document that results. This document stays
    /// as it is, and so does every part of the text that the change is not about.
    ///
    /// ```
    /// # use rune_kit_extended::model::viewers::{JsonChange, JsonDocument, JsonLimits};
    /// let limits = JsonLimits::default();
    /// let order = JsonDocument::parse(r#"{"price": 62.00,  "amount": 9}"#, &limits)?;
    /// let change = JsonChange::Value { value: 1, text: "62.50".into() };
    /// let edit = order.change(&change, &limits)?;
    /// assert_eq!(edit.document().source(), r#"{"price": 62.50,  "amount": 9}"#);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn change(
        &self,
        change: &JsonChange,
        limits: &JsonLimits,
    ) -> Result<JsonEdit, JsonRefusal> {
        let plan = match change {
            JsonChange::Value { value, text } => self.put_value(*value, text)?,
            JsonChange::Name { value, name } => self.put_name(*value, name)?,
            JsonChange::Kind { value, kind } => self.put_kind(*value, *kind)?,
            JsonChange::Add {
                holder,
                place,
                name,
                text,
            } => self.add(*holder, *place, name, text)?,
            JsonChange::Remove { value } => self.remove(*value)?,
            JsonChange::Move {
                value,
                holder,
                place,
                name,
            } => self.take_to(*value, *holder, *place, name)?,
        };
        self.edit(plan, limits)
    }

    /// Whether an entry can move like [`JsonChange::Move`], without reading the text that results.
    pub(crate) fn can_move(
        &self,
        value: usize,
        (holder, place): (usize, usize),
        name: &str,
        limits: &JsonLimits,
    ) -> bool {
        let Ok(plan) = self.take_to(value, holder, place, name) else {
            return false;
        };
        let (gone, new) = plan.parts.iter().fold((0, 0), |(gone, new), (range, by)| {
            (gone + range.len(), new + by.len())
        });
        let bytes = self.source().len() - gone + new;
        let (from, to) = (self.nodes[value].depth, self.nodes[holder].depth + 1);
        let end = self.nodes[value].end;
        let fits =
            |at: usize, depth: usize| !self.nodes[at].kind.is_branch() || depth < limits.depth;
        let moved = (value..end).all(|at| fits(at, self.nodes[at].depth - from + to));
        // The rest can be beyond the limits for changes already.
        let mut rest = (0..value).chain(end..self.nodes.len());
        bytes <= limits.bytes
            && self.nodes.len() <= limits.values
            && moved
            && rest.all(|at| fits(at, self.nodes[at].depth))
    }

    fn edit(&self, plan: Plan<'_>, limits: &JsonLimits) -> Result<JsonEdit, JsonRefusal> {
        let text = self.source();
        let (Some(first), Some(last)) = (plan.parts.first(), plan.parts.last()) else {
            return Err(JsonRefusal::Same);
        };
        let range = first.0.start..last.0.end;
        let (mut by, mut at) = (String::new(), range.start);
        for (part, new) in &plan.parts {
            by.push_str(&text[at..part.start]);
            by.push_str(new);
            at = part.end;
        }
        if by == text[range.clone()] {
            return Err(JsonRefusal::Same);
        }
        let new = [&text[..range.start], &by, &text[range.end..]].concat();
        let document = JsonDocument::parse(new, limits).map_err(|error| match error {
            JsonError {
                fault: JsonFault::Limit(name),
                ..
            } => JsonRefusal::Limit(name),
            // No change leads here; a text that is no JSON is never given.
            _ => JsonRefusal::Syntax,
        })?;
        Ok(JsonEdit {
            range,
            by,
            value: plan.value,
            document: Arc::new(document),
            about: plan.about,
            shift: plan.shift,
        })
    }

    /// A change that leaves all values where they are.
    fn in_place<'a>(&self, value: usize, parts: Parts<'a>) -> Plan<'a> {
        Plan {
            parts,
            value,
            about: value,
            shift: Shift {
                cut: 0..0,
                at: 0,
                count: 0,
                same: false,
                stays: false,
            },
        }
    }

    fn put_value<'a>(&self, value: usize, text: &'a str) -> Result<Plan<'a>, JsonRefusal> {
        let node = self.node(value)?;
        let (text, read) = single(text).ok_or(JsonRefusal::Syntax)?;
        let parts = vec![(node.value.clone(), text.into())];
        Ok(self.other(value, parts, read.len()))
    }

    /// Another value in place of one, which has so many values with what it holds.
    fn other<'a>(&self, value: usize, parts: Parts<'a>, count: usize) -> Plan<'a> {
        let end = self.nodes[value].end;
        Plan {
            shift: Shift {
                cut: value..end,
                at: value,
                count,
                same: false,
                stays: true,
            },
            ..self.in_place(value, parts)
        }
    }

    /// Refuses a name that an entry of an object has, other than `but`.
    fn is_free(&self, holder: usize, name: &str, but: Option<usize>) -> Result<(), JsonRefusal> {
        let mut others = self.inside(holder).filter(|at| Some(*at) != but);
        if others.any(|at| self.name(at).is_some_and(|own| own == name)) {
            return Err(JsonRefusal::Taken);
        }
        Ok(())
    }

    fn put_name<'a>(&self, value: usize, name: &str) -> Result<Plan<'a>, JsonRefusal> {
        let node = self.node(value)?;
        if node.name.is_empty() {
            return Err(JsonRefusal::Fixed);
        }
        self.is_free(node.parent, name, Some(value))?;
        let parts = vec![(node.name.clone(), quote(name).into())];
        Ok(self.in_place(value, parts))
    }

    fn put_kind<'a>(&self, value: usize, kind: JsonKind) -> Result<Plan<'a>, JsonRefusal> {
        let node = self.node(value)?;
        if node.count > 0 && !kind.is_branch() {
            return Err(JsonRefusal::Holds);
        }
        if node.kind == kind {
            return Err(JsonRefusal::Same);
        }
        if node.kind.is_branch() && kind.is_branch() {
            return Ok(self.in_place(value, self.other_brackets(value, kind)));
        }
        let (text, count) = self.turned(value, kind);
        let parts = vec![(node.value.clone(), text.into())];
        let mut plan = self.other(value, parts, count);
        plan.shift.stays = false;
        Ok(plan)
    }

    /// A list as an object, or an object as a list.
    fn other_brackets<'a>(&self, value: usize, kind: JsonKind) -> Parts<'a> {
        let all = self.nodes[value].value.clone();
        let object = kind == JsonKind::Object;
        let [open, close] = if object { ["{", "}"] } else { ["[", "]"] };
        let mut parts: Parts<'a> = vec![(all.start..all.start + 1, open.into())];
        parts.extend(self.inside(value).zip(1_usize..).map(|(at, number)| {
            let node = &self.nodes[at];
            if object {
                let start = node.value.start;
                (start..start, format!("\"{number}\": ").into())
            } else {
                (node.name.start..node.value.start, "".into())
            }
        }));
        parts.push((all.end - 1..all.end, close.into()));
        parts
    }

    /// A value that holds nothing as one of another kind, with the number of values that this has.
    fn turned(&self, value: usize, kind: JsonKind) -> (String, usize) {
        let from = self.nodes[value].kind;
        let raw = self.raw(value);
        let content = self.shown(value);
        let content = content.trim_matches(SPACE);
        let word = |yes: bool| yes.to_string();
        let text = match (from, kind) {
            (_, JsonKind::Null) => "null".into(),
            (JsonKind::Null, JsonKind::List) => "[]".into(),
            (JsonKind::Null, JsonKind::Object) => "{}".into(),
            (_, JsonKind::List) => return (format!("[{raw}]"), 2),
            (_, JsonKind::Object) => return (format!("{{\"{ONLY}\": {raw}}}"), 2),
            (JsonKind::Text, JsonKind::Number) if is_number(content) => content.into(),
            (JsonKind::Bool, JsonKind::Number) => if raw == "true" { "1" } else { "0" }.into(),
            (_, JsonKind::Number) => "0".into(),
            (JsonKind::Text, JsonKind::Bool) => word(content == "true"),
            (JsonKind::Number, JsonKind::Bool) => {
                let digits = raw.split(['e', 'E']).next().unwrap_or_default();
                word(digits.contains(|c: char| ('1'..='9').contains(&c)))
            }
            (_, JsonKind::Bool) => word(false),
            (JsonKind::Number | JsonKind::Bool, JsonKind::Text) => format!("\"{raw}\""),
            (_, JsonKind::Text) => "\"\"".into(),
        };
        (text, 1)
    }

    /// Where an entry begins, with its name.
    fn start(&self, value: usize) -> usize {
        let node = &self.nodes[value];
        if node.name.is_empty() {
            node.value.start
        } else {
            node.name.start
        }
    }

    /// What sets the entries of a list or an object apart, after the comma.
    fn gap(&self, holder: usize) -> &str {
        let text = self.source();
        let mut entries = self.inside(holder);
        match (entries.next(), entries.next()) {
            (Some(first), Some(second)) => {
                let between = &text[self.nodes[first].value.end..self.start(second)];
                between.split_once(',').map_or(" ", |(_, gap)| gap)
            }
            (Some(only), None) => {
                let space = &text[self.nodes[holder].value.start + 1..self.start(only)];
                if space.contains(['\n', '\r']) {
                    space
                } else {
                    " "
                }
            }
            _ => "",
        }
    }

    /// An entry as it is written in a list or an object.
    fn written(&self, holder: usize, name: &str, text: &str) -> String {
        if self.nodes[holder].kind != JsonKind::Object {
            return text.to_owned();
        }
        let first = self.inside(holder).next().map(|first| &self.nodes[first]);
        let colon = first.map_or(": ", |n| &self.source()[n.name.end..n.value.start]);
        [&quote(name), colon, text].concat()
    }

    /// The part of the text that puts an entry to a place.
    fn insertion(
        &self,
        holder: usize,
        place: usize,
        entry: &str,
    ) -> (Range<usize>, Cow<'static, str>) {
        let (all, gap) = (self.nodes[holder].value.clone(), self.gap(holder));
        if let Some(next) = self.entry(holder, place) {
            let at = self.start(next);
            return (at..at, format!("{entry},{gap}").into());
        }
        match self.inside(holder).last() {
            Some(last) => {
                let at = self.nodes[last].value.end;
                (at..at, format!(",{gap}{entry}").into())
            }
            None => (all.start + 1..all.end - 1, entry.to_owned().into()),
        }
    }

    /// The part of the text that goes with an entry.
    fn removal(&self, value: usize) -> Range<usize> {
        let node = &self.nodes[value];
        let holder = &self.nodes[node.parent];
        if node.place + 1 < holder.count {
            self.start(value)..self.start(node.end)
        } else if let Some(before) = self.before(value) {
            self.nodes[before].value.end..node.value.end
        } else {
            holder.value.start + 1..holder.value.end - 1
        }
    }

    /// The entry before one in the same list or object.
    pub(crate) fn before(&self, value: usize) -> Option<usize> {
        let place = self.place(value)?.checked_sub(1)?;
        self.entry(self.holder(value)?, place)
    }

    fn add<'a>(
        &self,
        holder: usize,
        place: usize,
        name: &str,
        text: &str,
    ) -> Result<Plan<'a>, JsonRefusal> {
        let node = self.branch(holder)?;
        if place > node.count {
            return Err(JsonRefusal::Unknown);
        }
        let (text, read) = single(text).ok_or(JsonRefusal::Syntax)?;
        if node.kind == JsonKind::Object {
            self.is_free(holder, name, None)?;
        }
        let at = self.entry(holder, place).unwrap_or(node.end);
        let entry = self.written(holder, name, text);
        Ok(Plan {
            parts: vec![self.insertion(holder, place, &entry)],
            value: at,
            about: holder,
            shift: Shift {
                cut: 0..0,
                at,
                count: read.len(),
                same: false,
                stays: false,
            },
        })
    }

    fn remove<'a>(&self, value: usize) -> Result<Plan<'a>, JsonRefusal> {
        let node = self.node(value)?;
        if value == 0 {
            return Err(JsonRefusal::Fixed);
        }
        let next = node.place + 1 < self.nodes[node.parent].count;
        let to = if next {
            value
        } else {
            self.before(value).unwrap_or(node.parent)
        };
        Ok(Plan {
            parts: vec![(self.removal(value), "".into())],
            value: to,
            about: value,
            shift: Shift {
                cut: value..node.end,
                at: 0,
                count: 0,
                same: false,
                stays: false,
            },
        })
    }

    fn take_to<'a>(
        &self,
        value: usize,
        holder: usize,
        place: usize,
        name: &str,
    ) -> Result<Plan<'a>, JsonRefusal> {
        let (node, to) = (self.node(value)?, self.branch(holder)?);
        if place > to.count {
            return Err(JsonRefusal::Unknown);
        }
        if value == 0 {
            return Err(JsonRefusal::Fixed);
        }
        if (value..node.end).contains(&holder) {
            return Err(JsonRefusal::Inside);
        }
        let entry = if node.parent == holder {
            if place == node.place || place == node.place + 1 {
                return Err(JsonRefusal::Same);
            }
            self.source()[self.start(value)..node.value.end].to_owned()
        } else {
            if to.kind == JsonKind::Object {
                self.is_free(holder, name, None)?;
            }
            self.written(holder, name, self.raw(value))
        };
        let mut parts = vec![
            self.insertion(holder, place, &entry),
            (self.removal(value), "".into()),
        ];
        parts.sort_by_key(|(range, _)| range.start);
        let (count, at) = (
            node.end - value,
            self.entry(holder, place).unwrap_or(to.end),
        );
        let at = if at > value { at - count } else { at };
        Ok(Plan {
            parts,
            value: at,
            about: value,
            shift: Shift {
                cut: value..node.end,
                at,
                count,
                same: true,
                stays: false,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::viewers::JsonTree;

    const LIMITS: JsonLimits = JsonLimits {
        bytes: 10_000,
        values: 1_000,
        depth: 64,
    };

    fn read(text: &str) -> JsonDocument {
        JsonDocument::parse(text, &LIMITS).unwrap()
    }

    /// The text after a change, and the value to go to.
    fn after(text: &str, change: JsonChange) -> Result<(String, usize), JsonRefusal> {
        let document = read(text);
        let edit = document.change(&change, &LIMITS)?;
        let mut new = text.to_owned();
        new.replace_range(edit.range(), edit.by());
        assert_eq!(new, edit.document().source());
        assert!(edit.fits(text));
        assert_eq!(document.source(), text);
        Ok((new, edit.value()))
    }

    fn value(value: usize, text: &str) -> JsonChange {
        let text = text.into();
        JsonChange::Value { value, text }
    }

    fn named(value: usize, name: &str) -> JsonChange {
        let name = name.into();
        JsonChange::Name { value, name }
    }

    fn kind(value: usize, kind: JsonKind) -> JsonChange {
        JsonChange::Kind { value, kind }
    }

    fn add(holder: usize, place: usize, name: &str, text: &str) -> JsonChange {
        JsonChange::Add {
            holder,
            place,
            name: name.into(),
            text: text.into(),
        }
    }

    fn to(value: usize, holder: usize, place: usize, name: &str) -> JsonChange {
        JsonChange::Move {
            value,
            holder,
            place,
            name: name.into(),
        }
    }

    fn gives(text: &str, change: JsonChange, new: &str, value: usize) {
        let found = after(text, change.clone());
        assert_eq!(found, Ok((new.to_owned(), value)), "{text} {change:?}");
    }

    #[test]
    fn jst041_a_value_and_a_name_change_alone() {
        let text = "{ \"a\" : 1.50,\n\t\"b\":[1 ,2] }";
        gives(
            text,
            value(1, " \n2e0\t"),
            "{ \"a\" : 2e0,\n\t\"b\":[1 ,2] }",
            1,
        );
        gives(
            text,
            named(2, "x\"\u{1f}\n/é"),
            "{ \"a\" : 1.50,\n\t\"x\\\"\\u001f\\n/é\":[1 ,2] }",
            2,
        );
        for bad in ["", "1 2", "\u{feff}1", "01", "[1,]", "nul"] {
            assert_eq!(
                after(text, value(1, bad)),
                Err(JsonRefusal::Syntax),
                "{bad}"
            );
        }
        assert_eq!(after(text, value(1, "1.50")), Err(JsonRefusal::Same));
        assert_eq!(after(text, named(1, "b")), Err(JsonRefusal::Taken));
        assert_eq!(after(text, named(1, "a")), Err(JsonRefusal::Same));
        assert_eq!(after(text, named(3, "a")), Err(JsonRefusal::Fixed));
        assert_eq!(after(text, named(0, "a")), Err(JsonRefusal::Fixed));
        assert_eq!(after(text, value(9, "1")), Err(JsonRefusal::Unknown));
    }

    #[test]
    fn jst043_a_value_becomes_one_of_another_kind() {
        use JsonKind::{Bool, List, Null, Number, Object, Text};
        let cases = [
            ("\" 1e2\\n\"", Number, "1e2"),
            ("\"1 2\"", Number, "0"),
            ("\" true\\t\"", Bool, "true"),
            ("\"True\"", Bool, "false"),
            ("-0.00e5", Bool, "false"),
            ("0.01", Bool, "true"),
            ("true", Number, "1"),
            ("false", Number, "0"),
            ("null", Number, "0"),
            ("null", Bool, "false"),
            ("null", Text, "\"\""),
            ("1.50", Text, "\"1.50\""),
            ("true", Text, "\"true\""),
            ("1.50", List, "[1.50]"),
            ("\"a\\u0041\"", Object, "{\"value\": \"a\\u0041\"}"),
            ("null", List, "[]"),
            ("null", Object, "{}"),
            ("[ ]", Null, "null"),
            ("{}", Text, "\"\""),
            ("[]", Number, "0"),
            ("{ }", Bool, "false"),
            ("{ \"a\" : 1,\n \"b\": [2] }", List, "[ 1,\n [2] ]"),
            (
                "[ 1,\n {\"b\":2} ]",
                Object,
                "{ \"1\": 1,\n \"2\": {\"b\":2} }",
            ),
        ];
        for (from, kind_of, new) in cases {
            gives(from, kind(0, kind_of), new, 0);
        }
        assert_eq!(after("[1]", kind(0, Null)), Err(JsonRefusal::Holds));
        assert_eq!(after("[1]", kind(0, List)), Err(JsonRefusal::Same));
    }

    #[test]
    fn jst044_an_entry_comes_and_goes_as_its_neighbors_stand() {
        gives(
            "{\"a\" :1,  \"b\" :2}",
            add(0, 1, "c", "[3]"),
            "{\"a\" :1,  \"c\" :[3],  \"b\" :2}",
            2,
        );
        gives(
            "{\"a\" :1,  \"b\" :2 }",
            add(0, 2, "c", "3"),
            "{\"a\" :1,  \"b\" :2,  \"c\" :3 }",
            3,
        );
        gives("[\n  1\n]", add(0, 1, "", "2"), "[\n  1,\n  2\n]", 2);
        gives("[ 1 ]", add(0, 0, "", "2"), "[ 2, 1 ]", 1);
        gives("{ \n }", add(0, 0, "a", "2"), "{\"a\": 2}", 1);
        let remove = |value| JsonChange::Remove { value };
        gives("[1 , 2, 3]", remove(1), "[2, 3]", 1);
        gives("[1 , 2, 3 ]", remove(3), "[1 , 2 ]", 2);
        gives("[ [7] ]", remove(1), "[]", 0);
        assert_eq!(after("[1]", remove(0)), Err(JsonRefusal::Fixed));
        assert_eq!(after("[1]", add(1, 0, "", "1")), Err(JsonRefusal::Unknown));
        assert_eq!(after("[1]", add(0, 2, "", "1")), Err(JsonRefusal::Unknown));
        assert_eq!(
            after("{\"a\":1}", add(0, 0, "a", "x")),
            Err(JsonRefusal::Syntax)
        );
        assert_eq!(
            after("{\"a\":1}", add(0, 0, "a", "1")),
            Err(JsonRefusal::Taken)
        );
    }

    #[test]
    fn jst046_an_entry_moves_with_all_it_holds() {
        let text = "{\"a\" : 1, \"b\": {\"c\":2}, \"d\": [3]}";
        gives(
            text,
            to(1, 0, 3, "x"),
            "{\"b\": {\"c\":2}, \"d\": [3], \"a\" : 1}",
            5,
        );
        gives(
            text,
            to(4, 0, 0, ""),
            "{\"d\": [3], \"a\" : 1, \"b\": {\"c\":2}}",
            1,
        );
        gives(
            text,
            to(1, 2, 1, "e"),
            "{\"b\": {\"c\":2, \"e\":1}, \"d\": [3]}",
            3,
        );
        gives(
            text,
            to(2, 4, 0, ""),
            "{\"a\" : 1, \"d\": [{\"c\":2}, 3]}",
            3,
        );
        gives(
            text,
            to(3, 0, 2, "c"),
            "{\"a\" : 1, \"b\": {}, \"c\" : 2, \"d\": [3]}",
            3,
        );
        assert_eq!(after(text, to(2, 2, 0, "")), Err(JsonRefusal::Inside));
        assert_eq!(after(text, to(1, 2, 0, "c")), Err(JsonRefusal::Taken));
        assert_eq!(after(text, to(2, 0, 1, "")), Err(JsonRefusal::Same));
        assert_eq!(after(text, to(2, 0, 2, "")), Err(JsonRefusal::Same));
        assert_eq!(after(text, to(0, 2, 0, "")), Err(JsonRefusal::Fixed));
        assert_eq!(after(text, to(2, 1, 0, "")), Err(JsonRefusal::Unknown));
    }

    #[test]
    fn jst048_a_result_above_the_limits_is_refused() {
        let limits = JsonLimits {
            bytes: 9,
            values: 3,
            depth: 64,
        };
        let document = JsonDocument::parse("[1, 2]", &limits).unwrap();
        let refused = |text: &str| document.change(&add(0, 2, "", text), &limits).unwrap_err();
        assert_eq!(refused("3"), JsonRefusal::Limit("values"));
        assert_eq!(refused("3000"), JsonRefusal::Limit("bytes"));
    }

    #[test]
    fn jst051_a_free_name_counts_from_two() {
        let document = read("{\"name\": 1, \"n\\u0061me 2\": [], \"name 4\": 0}");
        assert_eq!(document.free_name(0, "name"), "name 3");
        assert_eq!(document.free_name(0, "x"), "x");
        assert_eq!(document.free_name(2, "name"), "name");
        let place = |value| (document.holder(value), document.place(value));
        assert_eq!(place(0), (None, None));
        assert_eq!(place(3), (Some(0), Some(2)));
        assert_eq!(
            (document.entry(0, 2), document.entry(0, 3)),
            (Some(3), None)
        );
        assert_eq!(document.entry(1, 0), None);
    }

    #[test]
    fn jst040_nothing_of_the_text_is_in_a_debug_output() {
        let secret = add(0, 0, "secret", "\"secret\"");
        let edit = read("{}").change(&secret, &LIMITS).unwrap();
        for out in [format!("{secret:?}"), format!("{edit:?}")] {
            assert!(!out.contains("secret"), "{out}");
        }
    }

    /// A value without the writing of its text: its name, its own text and what it holds.
    #[derive(Clone, Debug, PartialEq)]
    struct Plain {
        name: Option<String>,
        own: String,
        open: bool,
        inside: Vec<Plain>,
    }

    fn plain(tree: &JsonTree, open: &[bool], at: usize) -> Plain {
        let document = tree.document();
        let own = match document.kind(at).unwrap() {
            JsonKind::Object => "{}".into(),
            JsonKind::List => "[]".into(),
            _ => document.raw(at).to_owned(),
        };
        let name = document.name(at).map(Cow::into_owned);
        let inside: Vec<_> = document
            .inside(at)
            .map(|at| plain(tree, open, at))
            .collect();
        let open = open[at] && !inside.is_empty();
        Plain {
            name,
            own,
            open,
            inside,
        }
    }

    /// Numbers that are the same in each run.
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, below: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (self.0 >> 33) as usize % below
        }

        fn text(&mut self, depth: usize) -> String {
            let space = [" ", "", "\n  ", "\t"];
            let gap = space[self.roll(4)];
            let count = self.roll(4);
            match self.roll(if depth == 0 { 3 } else { 6 }) {
                0 => self.roll(99).to_string(),
                1 => "\"t\\u0041\"".into(),
                2 => "null".into(),
                3 | 4 => {
                    let all: Vec<_> = (0..count)
                        .map(|at| format!("{gap}\"n{at}\"{gap}:{}", self.text(depth - 1)))
                        .collect();
                    format!("{{{}{gap}}}", all.join(","))
                }
                _ => {
                    let all: Vec<_> = (0..count)
                        .map(|_| format!("{gap}{}", self.text(depth - 1)))
                        .collect();
                    format!("[{}{gap}]", all.join(","))
                }
            }
        }
    }

    /// The entry at a path of places.
    fn at<'a>(root: &'a mut Plain, path: &[usize]) -> &'a mut Plain {
        path.iter()
            .fold(root, |plain, &place| &mut plain.inside[place])
    }

    fn places(document: &JsonDocument, value: usize) -> Vec<usize> {
        let (mut out, mut value) = (Vec::new(), value);
        while let (Some(holder), Some(place)) = (document.holder(value), document.place(value)) {
            out.insert(0, place);
            value = holder;
        }
        out
    }

    /// Random moves, removals and additions do to the text what they do to the data, and what is open
    /// stays open.
    #[test]
    fn jst055_the_text_and_the_open_rows_follow_each_change() {
        let mut dice = Dice(7);
        let mut done = 0;
        for _ in 0..12_000 {
            let text = dice.text(3);
            let mut tree = JsonTree::new(read(&text));
            tree.open_levels(dice.roll(4));
            let count = tree.document().len();
            let (one, holder) = (dice.roll(count), dice.roll(count));
            let place = dice.roll(4);
            let change = match dice.roll(3) {
                0 => JsonChange::Remove { value: one },
                1 => add(holder, place, "new", "[5]"),
                _ => to(one, holder, place, "new"),
            };
            let Ok(edit) = tree.document().change(&change, &LIMITS) else {
                continue;
            };
            done += 1;
            let document = tree.document();
            let mut wanted = plain(&tree, tree.opened(), 0);
            let (from, mut target) = (places(document, one), places(document, holder));
            let own_holder = document.holder(one) == Some(holder);
            let mut place = place;
            let mut entry = None;
            if !matches!(change, JsonChange::Add { .. }) {
                let (last, before) = from.split_last().unwrap();
                let taken = at(&mut wanted, before).inside.remove(*last);
                entry = Some(taken);
                // The places behind the one that left count one less.
                if own_holder && place > *last {
                    place -= 1;
                }
                if target.len() > before.len()
                    && target.starts_with(before)
                    && target[before.len()] > *last
                {
                    target[before.len()] -= 1;
                }
            } else {
                entry.replace(Plain {
                    name: Some("new".into()),
                    own: "[]".into(),
                    open: false,
                    inside: vec![Plain {
                        name: None,
                        own: "5".into(),
                        open: false,
                        inside: Vec::new(),
                    }],
                });
            }
            let mut path = target.clone();
            if !matches!(change, JsonChange::Remove { .. }) {
                let mut entry = entry.unwrap();
                let to = at(&mut wanted, &target);
                if to.own == "[]" {
                    entry.name = None;
                } else if !own_holder || matches!(change, JsonChange::Add { .. }) {
                    entry.name = Some("new".into());
                }
                to.inside.insert(place, entry);
                path.push(place);
                assert_eq!(
                    places(edit.document(), edit.value()),
                    path,
                    "{text} {change:?}"
                );
            }
            tree.take(&edit);
            // What holds the value to go to is open, and so is what was open before.
            let mut up = places(edit.document(), edit.value());
            while up.pop().is_some() {
                at(&mut wanted, &up).open = true;
            }
            fn close_empty(plain: &mut Plain) {
                plain.open &= !plain.inside.is_empty();
                plain.inside.iter_mut().for_each(close_empty);
            }
            close_empty(&mut wanted);
            assert_eq!(plain(&tree, tree.opened(), 0), wanted, "{text} {change:?}");
            assert_eq!(tree.row(tree.cursor()).unwrap().value, edit.value());
        }
        assert!(done > 1_000, "{done}");
    }
}
