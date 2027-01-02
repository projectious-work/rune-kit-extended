//! A form as data that a user puts together without code (`form-designer`).
//!
//! The host owns a [`FormDesign`], applies each [`DesignChange`] that the designer proposes with
//! [`FormDesign::apply`], which gives the change that undoes it, and stores the design as JSON.
//! [`FormDesign::form_state`] and [`FormDesign::layout`] make the real form of it.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;

use super::{ChoiceOption, Conditions, FieldValue};
use crate::model::base::{Id, ModelError};

mod change;
mod check;
mod replaced;
mod stored;
#[cfg(test)]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests;

pub use change::{AnswerHarm, AnsweredField, DesignChange, DesignNode, DesignPlace};
pub use check::{DesignFault, DesignProblem};

/// The most fields of a design, those of its groups included, and the groups themselves.
pub const DESIGN_PARTS: usize = 500;
/// The most sections of a design.
pub const DESIGN_SECTIONS: usize = 200;
/// The most pages of a design.
pub const DESIGN_PAGES: usize = 50;
/// The most options of a field.
pub const DESIGN_OPTIONS: usize = 200;
/// The most letters of one text of a design.
pub const DESIGN_TEXT: usize = 2_000;

/// The most bytes of a whole design, as [`FormDesign::to_json`] writes it.
pub const DESIGN_BYTES: usize = 2_000_000;

/// More than one change adds at once.
const NEW: u64 = 10_000;

/// The layout of stored designs that this release writes.
const SCHEMA_VERSION: u32 = 1;

/// What a stored design holds that this release does not know. It is kept and written again, so that
/// a newer release finds it.
#[derive(Clone, Default, PartialEq)]
struct Rest(BTreeMap<String, Value>);

impl fmt::Debug for Rest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

/// What a field of a design takes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DesignKind {
    /// One line of text.
    Text,
    /// Several lines of text.
    Lines,
    /// An email address.
    Email,
    /// A number.
    Number,
    /// A day.
    Date,
    /// Yes or no.
    Flag,
    /// One of a few options, all in view.
    Choice,
    /// One of several options, in a list that opens.
    List,
    /// A kind of a newer release, with its name in the stored design. The form leaves it out.
    Other(String),
}

impl DesignKind {
    /// The kinds that a user can add, in the order of the palette.
    pub const ALL: [DesignKind; 8] = [
        DesignKind::Text,
        DesignKind::Lines,
        DesignKind::Email,
        DesignKind::Number,
        DesignKind::Date,
        DesignKind::Flag,
        DesignKind::Choice,
        DesignKind::List,
    ];

    /// The name in a stored design.
    pub fn name(&self) -> &str {
        match self {
            DesignKind::Text => "text",
            DesignKind::Lines => "lines",
            DesignKind::Email => "email",
            DesignKind::Number => "number",
            DesignKind::Date => "date",
            DesignKind::Flag => "flag",
            DesignKind::Choice => "choice",
            DesignKind::List => "list",
            DesignKind::Other(name) => name,
        }
    }

    fn named(name: &str) -> DesignKind {
        let known = DesignKind::ALL.into_iter().find(|kind| kind.name() == name);
        known.unwrap_or_else(|| DesignKind::Other(name.to_owned()))
    }

    /// Whether the user chooses one of the options of the field.
    pub fn has_options(&self) -> bool {
        matches!(self, DesignKind::Choice | DesignKind::List)
    }

    /// Whether the field takes a least and a greatest value or length.
    pub fn has_limits(&self) -> bool {
        matches!(
            self,
            DesignKind::Text | DesignKind::Lines | DesignKind::Number | DesignKind::Date
        )
    }

    /// Whether answers of one kind stay readable as the other one.
    fn reads(&self, answers_of: &DesignKind) -> bool {
        let text = |kind: &DesignKind| {
            matches!(
                kind,
                DesignKind::Text | DesignKind::Lines | DesignKind::Email
            )
        };
        self == answers_of
            || (self.has_options() && answers_of.has_options())
            || (matches!(self, DesignKind::Text | DesignKind::Lines)
                && (text(answers_of)
                    || matches!(answers_of, DesignKind::Number | DesignKind::Date)))
    }
}

/// An option of a field.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DesignOption {
    /// What an answer holds. It stays when the label changes.
    pub id: Id,
    /// What the user reads.
    pub label: String,
    rest: Rest,
}

impl DesignOption {
    /// An option.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> DesignOption {
        DesignOption {
            id: Id::new(id),
            label: label.into(),
            rest: Rest::default(),
        }
    }
}

/// A field of a design.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DesignField {
    /// Its identity, under which answers are stored.
    pub id: Id,
    /// Its visible and accessible name.
    pub label: String,
    /// What it takes.
    pub kind: DesignKind,
    /// The line of help; an empty one is left out.
    pub help: String,
    /// Whether an answer is needed.
    pub required: bool,
    /// The least number, the first day as `YYYY-MM-DD`, or the fewest characters; empty is no limit.
    pub least: String,
    /// The greatest number, the last day, or the most characters; empty is no limit.
    pub most: String,
    /// The options in order.
    pub options: Vec<DesignOption>,
    /// The value that the field starts with; `None` is empty.
    pub start: Option<FieldValue>,
    /// When the field is shown; without a condition always.
    pub shown_if: Conditions,
    /// Whether it takes the whole width of a section with two columns.
    pub wide: bool,
    rest: Rest,
}

impl DesignField {
    /// A field that is not required and has no limits.
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: DesignKind) -> DesignField {
        DesignField {
            id: Id::new(id),
            label: label.into(),
            kind,
            help: String::new(),
            required: false,
            least: String::new(),
            most: String::new(),
            options: Vec::new(),
            start: None,
            shown_if: Conditions::default(),
            wide: false,
            rest: Rest::default(),
        }
    }

    /// Asks for an answer.
    pub fn required(mut self) -> DesignField {
        self.required = true;
        self
    }

    /// Sets the line of help.
    pub fn help(mut self, help: impl Into<String>) -> DesignField {
        self.help = help.into();
        self
    }

    /// Sets the limits; an empty text is none.
    pub fn limits(mut self, least: impl Into<String>, most: impl Into<String>) -> DesignField {
        self.least = least.into();
        self.most = most.into();
        self
    }

    /// Sets the options by identity and label.
    pub fn options(mut self, options: &[(&str, &str)]) -> DesignField {
        let options = options.iter();
        self.options = options
            .map(|(id, label)| DesignOption::new(*id, *label))
            .collect();
        self
    }

    /// Shows the field only while the condition holds.
    pub fn shown_if(mut self, condition: Conditions) -> DesignField {
        self.shown_if = condition;
        self
    }

    fn choices(&self) -> Vec<ChoiceOption> {
        let options = self.options.iter().map(|option| ChoiceOption {
            id: option.id.clone(),
            label: option.label.clone(),
        });
        options.collect()
    }
}

/// Fields of a design that the user of the form repeats.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DesignGroup {
    /// Its identity.
    pub id: Id,
    /// Its visible and accessible name, such as "Children".
    pub label: String,
    /// What one row is called, such as "Child".
    pub item: String,
    /// The fewest rows.
    pub min: usize,
    /// The most rows.
    pub max: usize,
    /// The fields of each row.
    pub fields: Vec<DesignField>,
    /// When the group is shown; without a condition always.
    pub shown_if: Conditions,
    rest: Rest,
}

impl DesignGroup {
    /// A group with up to 20 rows.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        item: impl Into<String>,
        fields: Vec<DesignField>,
    ) -> DesignGroup {
        DesignGroup {
            id: Id::new(id),
            label: label.into(),
            item: item.into(),
            min: 0,
            max: 20,
            fields,
            shown_if: Conditions::default(),
            rest: Rest::default(),
        }
    }
}

/// What stands in a section.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DesignPart {
    /// One field.
    Field(DesignField),
    /// Fields that repeat.
    Group(DesignGroup),
}

impl DesignPart {
    /// The identity of the field or group.
    pub fn id(&self) -> &Id {
        match self {
            DesignPart::Field(field) => &field.id,
            DesignPart::Group(group) => &group.id,
        }
    }

    /// The name of the field or group.
    pub fn label(&self) -> &str {
        match self {
            DesignPart::Field(field) => &field.label,
            DesignPart::Group(group) => &group.label,
        }
    }

    /// The field, or those of the group.
    fn fields(&self) -> &[DesignField] {
        match self {
            DesignPart::Field(field) => std::slice::from_ref(field),
            DesignPart::Group(group) => &group.fields,
        }
    }
}

impl From<DesignField> for DesignPart {
    fn from(field: DesignField) -> DesignPart {
        DesignPart::Field(field)
    }
}

impl From<DesignGroup> for DesignPart {
    fn from(group: DesignGroup) -> DesignPart {
        DesignPart::Group(group)
    }
}

/// Parts of a page under a heading.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DesignSection {
    /// Its identity.
    pub id: Id,
    /// Its heading; an empty one is left out.
    pub title: String,
    /// Whether its fields stand in two columns where there is room.
    pub two_columns: bool,
    /// Its fields and groups in order.
    pub parts: Vec<DesignPart>,
    rest: Rest,
}

impl DesignSection {
    /// A section in one column.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        parts: Vec<DesignPart>,
    ) -> DesignSection {
        DesignSection {
            id: Id::new(id),
            title: title.into(),
            two_columns: false,
            parts,
            rest: Rest::default(),
        }
    }
}

/// A page of a design.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DesignPage {
    /// Its identity.
    pub id: Id,
    /// Its heading; an empty one is left out.
    pub title: String,
    /// Its sections in order.
    pub sections: Vec<DesignSection>,
    rest: Rest,
}

impl DesignPage {
    /// A page with these sections.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        sections: Vec<DesignSection>,
    ) -> DesignPage {
        DesignPage {
            id: Id::new(id),
            title: title.into(),
            sections,
            rest: Rest::default(),
        }
    }
}

/// A form as data. Its identities are unique over pages, sections, groups and fields. Two designs
/// are equal if they describe the same form.
///
/// ```
/// # use rune_kit_extended::model::form::{
/// #     DesignField, DesignKind, DesignPage, DesignSection, FormDesign,
/// # };
/// let name = DesignField::new("name", "Your name", DesignKind::Text).required();
/// let section = DesignSection::new("who", "About you", vec![name.into()]);
/// let design = FormDesign::new("Survey", vec![DesignPage::new("first", "", vec![section])])?;
/// assert_eq!(FormDesign::from_json(&design.to_json())?, design);
/// assert_eq!(design.form_state()?.fields().len(), 1);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct FormDesign {
    title: String,
    pages: Vec<DesignPage>,
    /// The number of the next new identity. It never goes back, so that a new field never gets the
    /// answers of one that was removed.
    next: u64,
    /// The layout that it was read in, if that is newer.
    version: u32,
    rest: Rest,
    /// How often it was changed.
    changes: u64,
}

impl PartialEq for FormDesign {
    fn eq(&self, other: &FormDesign) -> bool {
        (&self.title, &self.pages, &self.rest) == (&other.title, &other.pages, &other.rest)
    }
}

impl FormDesign {
    /// Whether the other one is this one and was not changed since, not even there and back.
    #[cfg(feature = "form-designer")]
    pub(crate) fn is_unchanged(&self, since: &FormDesign) -> bool {
        self.changes == since.changes && self == since
    }

    /// A design with these pages.
    ///
    /// # Errors
    ///
    /// `duplicate_id` if an identity occurs twice or holds `/`, `limit_exceeded` if the design is
    /// larger than the limits of this module allow.
    pub fn new(title: impl Into<String>, pages: Vec<DesignPage>) -> Result<FormDesign, ModelError> {
        let mut design = FormDesign {
            title: title.into(),
            pages,
            next: 1,
            version: SCHEMA_VERSION,
            rest: Rest::default(),
            changes: 0,
        };
        design.validate()?;
        design.count_on();
        Ok(design)
    }

    /// A design to begin with: one page with one empty section.
    pub fn empty(title: impl Into<String>) -> FormDesign {
        let section = DesignSection::new("section-2", "", Vec::new());
        FormDesign {
            title: title.into(),
            pages: vec![DesignPage::new("page-1", "", vec![section])],
            next: 3,
            version: SCHEMA_VERSION,
            rest: Rest::default(),
            changes: 0,
        }
    }

    /// The name of the form.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The pages in order.
    pub fn pages(&self) -> &[DesignPage] {
        &self.pages
    }

    /// The sections of all pages in order.
    pub fn sections(&self) -> impl Iterator<Item = &DesignSection> {
        self.pages.iter().flat_map(|page| &page.sections)
    }

    /// The fields and groups of all sections in order.
    pub fn parts(&self) -> impl Iterator<Item = &DesignPart> {
        self.sections().flat_map(|section| &section.parts)
    }

    /// The fields in order, those of groups included.
    pub fn fields(&self) -> impl Iterator<Item = &DesignField> {
        self.parts().flat_map(DesignPart::fields)
    }

    /// One field, also of a group.
    pub fn field(&self, id: &Id) -> Option<&DesignField> {
        self.fields().find(|field| field.id == *id)
    }

    /// One page, section, group or field with all that it holds.
    pub fn node(&self, id: &Id) -> Option<DesignNode> {
        let page = self.pages.iter().find(|page| page.id == *id);
        let section = || self.sections().find(|section| section.id == *id);
        let part = || self.parts().find(|part| part.id() == id);
        page.cloned()
            .map(DesignNode::Page)
            .or_else(|| section().cloned().map(DesignNode::Section))
            .or_else(|| part().cloned().map(DesignNode::from))
            .or_else(|| self.field(id).cloned().map(DesignNode::Field))
    }

    /// An identity for something new, also an option, that this design never had. It begins with
    /// `stem`.
    pub fn new_id(&self, stem: &str) -> Id {
        self.later_id(stem, 0)
    }

    /// The same for the next one but `after`, where one change adds several things.
    pub(crate) fn later_id(&self, stem: &str, after: u64) -> Id {
        Id::new(format!("{stem}-{}", self.next.saturating_add(after)))
    }

    /// Every identity in order.
    fn ids(&self) -> Vec<&Id> {
        let mut out = Vec::new();
        for page in &self.pages {
            out.push(&page.id);
            for section in &page.sections {
                out.push(&section.id);
                for part in &section.parts {
                    out.push(part.id());
                    if let DesignPart::Group(group) = part {
                        out.extend(group.fields.iter().map(|field| &field.id));
                    }
                }
            }
        }
        out
    }

    /// Keeps the number of new identities above those of all that are there.
    fn count_on(&mut self) {
        let number = |id: &Id| {
            let (_, number) = id.as_str().rsplit_once('-')?;
            let number = number.parse::<u64>().ok()?;
            // A greater one that someone wrote by hand would leave no room for more.
            (number <= stored::LAST.max(self.next.saturating_add(NEW))).then_some(number)
        };
        let options = self.fields().flat_map(|field| &field.options);
        let ids = self
            .ids()
            .into_iter()
            .chain(options.map(|option| &option.id));
        let most = ids.filter_map(number).max();
        self.next = self.next.max(most.map_or(1, |most| most.saturating_add(1)));
    }
}
