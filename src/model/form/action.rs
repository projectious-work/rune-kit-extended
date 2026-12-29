//! What an agent wants to do, checked before a user sees it (`action-approval`).
//!
//! The host declares the kinds of action in an [`ActionCatalog`]. Its check turns the proposal of an
//! agent into an [`ActionList`], or refuses all of it. Only the check makes a [`CheckedAction`], so what
//! the user reads and what the host runs are the same values.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use super::spec::ChoiceOption;
use crate::model::base::{Id, ModelError};

mod refusal;
#[cfg(test)]
mod tests;

pub use refusal::{ActionFault, ActionRefusal};

/// What a field of an action takes. There is no secret kind: a user cannot approve what they cannot
/// read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionFieldKind {
    /// Text of at most `max` characters.
    Text {
        /// The largest number of characters.
        max: usize,
    },
    /// A whole number within both ends.
    Whole {
        /// The smallest number.
        min: i64,
        /// The largest number.
        max: i64,
    },
    /// Yes or no.
    Flag,
    /// One of these options. The agent names its identity; the user reads its label.
    Choice(Vec<ChoiceOption>),
}

/// A declared field of an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionField {
    /// The name that the agent uses.
    pub id: Id,
    /// What the user reads.
    pub label: String,
    /// What it takes.
    pub kind: ActionFieldKind,
    /// Whether the agent has to give it.
    pub required: bool,
}

impl ActionField {
    /// A field that the agent has to give.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        kind: ActionFieldKind,
    ) -> ActionField {
        ActionField {
            id: Id::new(id),
            label: label.into(),
            kind,
            required: true,
        }
    }

    /// Lets the agent leave it out. The user then reads that it is not given.
    pub fn optional(mut self) -> ActionField {
        self.required = false;
        self
    }

    fn validate(&self, index: usize) -> Result<(), ModelError> {
        match &self.kind {
            ActionFieldKind::Whole { min, max } if min > max => {
                Err(ModelError::InvalidInterval { index })
            }
            ActionFieldKind::Choice(options) => {
                distinct(options.iter().map(|o| (&o.id, o.label.as_str())))
            }
            _ => Ok(()),
        }
    }

    fn check(&self, value: &ProposedValue) -> Result<ActionValue, ActionFault> {
        match (&self.kind, value) {
            (ActionFieldKind::Text { max }, ProposedValue::Text(text)) => {
                if text.chars().count() > *max {
                    return Err(ActionFault::TooLong { max: *max });
                }
                Ok(ActionValue::Text(text.clone()))
            }
            (ActionFieldKind::Whole { min, max }, ProposedValue::Whole(number)) => {
                if number < min || number > max {
                    return Err(ActionFault::OutOfRange);
                }
                Ok(ActionValue::Whole(*number))
            }
            (ActionFieldKind::Flag, ProposedValue::Flag(set)) => Ok(ActionValue::Flag(*set)),
            (ActionFieldKind::Choice(options), ProposedValue::Text(id)) => {
                let option = options.iter().find(|o| o.id.as_str() == id);
                let option = option.ok_or(ActionFault::UnknownOption)?;
                Ok(ActionValue::Choice(option.clone()))
            }
            _ => Err(ActionFault::WrongKind),
        }
    }
}

/// A rule of the host over a whole action; `Some` is the reason to refuse it.
type Test = Arc<dyn Fn(&CheckedAction) -> Option<String> + Send + Sync>;

/// A declared kind of action. Every text that explains it to the user comes from here, never from the
/// agent.
#[derive(Clone)]
pub struct ActionSpec {
    id: Id,
    title: String,
    warning: Option<String>,
    fields: Vec<ActionField>,
    at_most: Option<usize>,
    test: Option<Test>,
}

impl fmt::Debug for ActionSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionSpec")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("warning", &self.warning)
            .field("fields", &self.fields)
            .field("at_most", &self.at_most)
            .field("test", &self.test.is_some())
            .finish()
    }
}

impl ActionSpec {
    /// A kind of action. `id` is the name that the agent uses, `title` what the user reads.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> ActionSpec {
        ActionSpec {
            id: Id::new(id),
            title: title.into(),
            warning: None,
            fields: Vec::new(),
            at_most: None,
            test: None,
        }
    }

    /// Says what is dangerous about it. The user then has to choose such an action by hand.
    pub fn warning(mut self, text: impl Into<String>) -> ActionSpec {
        self.warning = Some(text.into());
        self
    }

    /// Adds a field. The user reads the fields in this order.
    pub fn field(mut self, field: ActionField) -> ActionSpec {
        self.fields.push(field);
        self
    }

    /// Allows at most so many of this kind in one proposal.
    pub fn at_most(mut self, count: usize) -> ActionSpec {
        self.at_most = Some(count);
        self
    }

    /// Adds a rule of the host over the checked values, such as that a path is inside a folder. The
    /// reason should not repeat the values: a refusal may end in a log.
    pub fn test(
        mut self,
        test: impl Fn(&CheckedAction) -> Option<String> + Send + Sync + 'static,
    ) -> ActionSpec {
        self.test = Some(Arc::new(test));
        self
    }

    fn validate(&self) -> Result<(), ModelError> {
        distinct(self.fields.iter().map(|f| (&f.id, f.label.as_str())))?;
        let mut fields = self.fields.iter().enumerate();
        fields.try_for_each(|(index, field)| field.validate(index))
    }

    /// The checked action, or the declared field and what is wrong.
    fn check(&self, action: &ProposedAction) -> Result<CheckedAction, (Option<Id>, ActionFault)> {
        let mut values: Vec<Option<ActionValue>> = vec![None; self.fields.len()];
        // Each round fills another field or ends the check, so a long proposal costs no more.
        for (name, value) in &action.arguments {
            let known = self.fields.iter().zip(&mut values);
            let Some((field, slot)) = { known }.find(|(f, _)| f.id.as_str() == name) else {
                return Err((None, ActionFault::UnknownField));
            };
            let at = || Some(field.id.clone());
            if slot.is_some() {
                return Err((at(), ActionFault::RepeatedField));
            }
            *slot = Some(field.check(value).map_err(|fault| (at(), fault))?);
        }
        let fields: Vec<_> = self
            .fields
            .iter()
            .zip(values)
            .map(|(field, value)| {
                if field.required && value.is_none() {
                    return Err((Some(field.id.clone()), ActionFault::MissingField));
                }
                Ok(CheckedField {
                    id: field.id.clone(),
                    label: field.label.clone(),
                    value,
                })
            })
            .collect::<Result<_, _>>()?;
        let checked = CheckedAction {
            id: action.id.clone(),
            kind: self.id.clone(),
            title: self.title.clone(),
            warning: self.warning.clone(),
            fields,
        };
        match self.test.as_ref().and_then(|test| test(&checked)) {
            Some(reason) => Err((None, ActionFault::Refused(reason))),
            None => Ok(checked),
        }
    }
}

/// How much one proposal may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionLimits {
    /// The largest number of actions.
    pub actions: usize,
    /// The largest size of all names and texts together, in bytes.
    pub bytes: usize,
}

impl Default for ActionLimits {
    /// 20 actions and 65,536 bytes: more than a user can read with care.
    fn default() -> ActionLimits {
        ActionLimits {
            actions: 20,
            bytes: 65_536,
        }
    }
}

/// The kinds of action that the host knows.
///
/// ```
/// # use rune_kit_extended::model::form::{
/// #     ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ProposedAction, ProposedValue,
/// # };
/// let name = ActionField::new("name", "File", ActionFieldKind::Text { max: 200 });
/// let delete = ActionSpec::new("delete_file", "Delete a file")
///     .warning("The file cannot be brought back.")
///     .field(name);
/// let catalog = ActionCatalog::new(vec![delete])?;
///
/// let wanted = ProposedAction::new("call-1", "delete_file")
///     .argument("name", ProposedValue::Text("notes.md".into()));
/// assert!(catalog.check(&[wanted]).is_ok());
///
/// let unknown = ProposedAction::new("call-2", "format_disk");
/// assert!(catalog.check(&[unknown]).is_err());
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct ActionCatalog {
    specs: Vec<ActionSpec>,
    limits: ActionLimits,
}

impl ActionCatalog {
    /// A catalog with the supplied limits.
    ///
    /// # Errors
    ///
    /// `duplicate_id` if two kinds, two fields of a kind or two options of a field have the same
    /// identity or the same text for the user, who could not tell them apart. `invalid_interval` if a
    /// number has its smallest value above its largest; its index is the place of the field.
    pub fn new(specs: Vec<ActionSpec>) -> Result<ActionCatalog, ModelError> {
        distinct(specs.iter().map(|s| (&s.id, s.title.as_str())))?;
        specs.iter().try_for_each(ActionSpec::validate)?;
        Ok(ActionCatalog {
            specs,
            limits: ActionLimits::default(),
        })
    }

    /// Other limits.
    pub fn limits(mut self, limits: ActionLimits) -> ActionCatalog {
        self.limits = limits;
        self
    }

    /// The checked list of a proposal, in its order.
    ///
    /// # Errors
    ///
    /// The first thing that is wrong. One wrong action refuses the whole proposal, because the
    /// others may rest on it.
    pub fn check(&self, proposal: &[ProposedAction]) -> Result<ActionList, ActionRefusal> {
        self.check_size(proposal)?;
        let mut seen = BTreeSet::new();
        let mut counts = vec![0_usize; self.specs.len()];
        let mut actions = Vec::with_capacity(proposal.len());
        for (index, action) in proposal.iter().enumerate() {
            let refuse = |field, fault| ActionRefusal {
                index,
                field,
                fault,
            };
            if !seen.insert(&action.id) {
                return Err(refuse(None, ActionFault::RepeatedAction));
            }
            let mut known = self.specs.iter().zip(&mut counts);
            let Some((spec, count)) = known.find(|(s, _)| s.id.as_str() == action.kind) else {
                return Err(refuse(None, ActionFault::UnknownAction));
            };
            *count += 1;
            if spec.at_most.is_some_and(|most| *count > most) {
                return Err(refuse(None, ActionFault::Limit("actions_of_kind")));
            }
            let checked = spec.check(action);
            actions.push(checked.map_err(|(field, fault)| refuse(field, fault))?);
        }
        Ok(ActionList { actions })
    }

    /// Refuses what is too large before anything else is read.
    fn check_size(&self, proposal: &[ProposedAction]) -> Result<(), ActionRefusal> {
        let refuse = |index, fault| ActionRefusal {
            index,
            field: None,
            fault,
        };
        if proposal.is_empty() {
            return Err(refuse(0, ActionFault::NoAction));
        }
        if proposal.len() > self.limits.actions {
            return Err(refuse(self.limits.actions, ActionFault::Limit("actions")));
        }
        let mut bytes = 0_usize;
        for (index, action) in proposal.iter().enumerate() {
            bytes = bytes.saturating_add(action.bytes());
            if bytes > self.limits.bytes {
                return Err(refuse(index, ActionFault::Limit("action_bytes")));
            }
        }
        Ok(())
    }
}

/// A value as the agent gave it. Its debug output leaves the text out.
#[derive(Clone, PartialEq, Eq)]
pub enum ProposedValue {
    /// Text, or the identity of an option.
    Text(String),
    /// A whole number.
    Whole(i64),
    /// Yes or no.
    Flag(bool),
    /// Anything else, such as a list or a fraction. No field takes it.
    Other,
}

impl fmt::Debug for ProposedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ProposedValue::Text(_) => "Text(hidden)",
            ProposedValue::Whole(_) => "Whole(hidden)",
            ProposedValue::Flag(_) => "Flag(hidden)",
            ProposedValue::Other => "Other",
        })
    }
}

/// An action as the agent proposed it. The host fills it from the protocol of its agent. Nothing in
/// it is trusted, and its debug output leaves all of it out.
#[derive(Clone, PartialEq, Eq)]
pub struct ProposedAction {
    /// Unique in the proposal, such as the identity of a tool call.
    pub id: Id,
    /// The kind that the agent names.
    pub kind: String,
    /// The names and values that it gives.
    pub arguments: Vec<(String, ProposedValue)>,
}

impl fmt::Debug for ProposedAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("ProposedAction");
        out.field("arguments", &self.arguments.len());
        out.finish_non_exhaustive()
    }
}

impl ProposedAction {
    /// An action without values.
    pub fn new(id: impl Into<String>, kind: impl Into<String>) -> ProposedAction {
        ProposedAction {
            id: Id::new(id),
            kind: kind.into(),
            arguments: Vec::new(),
        }
    }

    /// Adds a value.
    pub fn argument(mut self, name: impl Into<String>, value: ProposedValue) -> ProposedAction {
        self.arguments.push((name.into(), value));
        self
    }

    fn bytes(&self) -> usize {
        let of = |(name, value): &(String, ProposedValue)| {
            name.len()
                + match value {
                    ProposedValue::Text(text) => text.len(),
                    _ => 0,
                }
        };
        let arguments: usize = self.arguments.iter().map(of).sum();
        self.id.as_str().len() + self.kind.len() + arguments
    }
}

/// A checked value. Its debug output leaves it out.
#[derive(Clone, PartialEq, Eq)]
pub enum ActionValue {
    /// Text.
    Text(String),
    /// A whole number.
    Whole(i64),
    /// Yes or no.
    Flag(bool),
    /// The chosen option, as the host declared it.
    Choice(ChoiceOption),
}

impl fmt::Debug for ActionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ActionValue::Text(_) => "Text(hidden)",
            ActionValue::Whole(_) => "Whole(hidden)",
            ActionValue::Flag(_) => "Flag(hidden)",
            ActionValue::Choice(_) => "Choice(hidden)",
        })
    }
}

/// A field of a checked action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedField {
    id: Id,
    label: String,
    value: Option<ActionValue>,
}

impl CheckedField {
    /// The declared field.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its declared label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The value; `None` if the agent left an optional field out.
    pub fn value(&self) -> Option<&ActionValue> {
        self.value.as_ref()
    }
}

/// An action that passed the check. Only [`ActionCatalog::check`] makes one, and nothing changes it.
/// Its debug output leaves out what the agent gave.
#[derive(Clone, PartialEq, Eq)]
pub struct CheckedAction {
    id: Id,
    kind: Id,
    title: String,
    warning: Option<String>,
    fields: Vec<CheckedField>,
}

impl fmt::Debug for CheckedAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("CheckedAction");
        out.field("kind", &self.kind).field("fields", &self.fields);
        out.finish_non_exhaustive()
    }
}

impl CheckedAction {
    /// The identity from the proposal.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The declared kind.
    pub fn kind(&self) -> &Id {
        &self.kind
    }

    /// The declared title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The declared warning.
    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    /// Every declared field in its order, also those without a value.
    pub fn fields(&self) -> &[CheckedField] {
        &self.fields
    }

    /// The value of a field; `None` if it is not declared or not given.
    pub fn value(&self, field: &str) -> Option<&ActionValue> {
        let field = self.fields.iter().find(|f| f.id.as_str() == field);
        field.and_then(CheckedField::value)
    }

    /// The text of a field; `None` if it is no text or not given.
    pub fn text(&self, field: &str) -> Option<&str> {
        match self.value(field) {
            Some(ActionValue::Text(text)) => Some(text),
            _ => None,
        }
    }
}

/// The checked actions of one proposal; never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionList {
    actions: Vec<CheckedAction>,
}

impl ActionList {
    /// The actions in the order of the proposal.
    pub fn actions(&self) -> &[CheckedAction] {
        &self.actions
    }

    /// The actions themselves.
    pub fn into_actions(self) -> Vec<CheckedAction> {
        self.actions
    }
}

/// The text with a visible sign, such as `‹U+202E›`, for each character that a reader could miss or
/// mistake: one without a shape, one that turns the direction of others, a space that is not the usual
/// one, and white space at the start and the end. Line breaks and tabs between other characters stay.
/// What looks like such a sign in the text itself is marked too, so that no text can pretend one.
pub fn revealed(text: &str) -> Cow<'_, str> {
    let inner = text.trim_start();
    let start = text.len() - inner.len();
    let end = start + inner.trim_end().len();
    let hidden = |(at, c): (usize, char)| {
        is_unseen(c)
            || (c.is_whitespace() && (at < start || at >= end))
            || text.get(at..).is_some_and(|rest| rest.starts_with("‹U+"))
    };
    if !text.char_indices().any(hidden) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        if hidden((at, c)) {
            out.push_str(&format!("‹U+{:04X}›", u32::from(c)));
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Control and format characters, variation selectors, tags, letters that draw nothing, and every
/// space but the usual one.
fn is_unseen(c: char) -> bool {
    if c.is_control() {
        return c != '\n' && c != '\t';
    }
    if c.is_whitespace() {
        return c != ' ';
    }
    matches!(
        c,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{13430}'..='\u{13440}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

/// Refuses two entries with one identity, or with one text for the user.
fn distinct<'a>(entries: impl Iterator<Item = (&'a Id, &'a str)>) -> Result<(), ModelError> {
    let (mut ids, mut texts) = (BTreeSet::new(), BTreeSet::new());
    for (id, text) in entries {
        if !ids.insert(id) || !texts.insert(text) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(())
}
