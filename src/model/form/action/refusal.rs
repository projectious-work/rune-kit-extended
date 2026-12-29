//! Why the proposal of an agent was refused.

use std::fmt;

use crate::model::base::Id;

/// What is wrong with a proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionFault {
    /// The proposal is empty.
    NoAction,
    /// A kind of action that the host did not declare.
    UnknownAction,
    /// An identity that another action of the proposal has.
    RepeatedAction,
    /// A field that the kind of action does not have.
    UnknownField,
    /// A field that is given twice.
    RepeatedField,
    /// A required field that is not given.
    MissingField,
    /// A value of another kind than the field takes.
    WrongKind,
    /// A number outside its range.
    OutOfRange,
    /// An option that the field does not have.
    UnknownOption,
    /// Too many characters.
    TooLong {
        /// The largest number of characters.
        max: usize,
    },
    /// The proposal is larger than the limit of this name: `actions`, `action_bytes` or
    /// `actions_of_kind`.
    Limit(&'static str),
    /// A rule of the host refused it, with this reason.
    Refused(String),
}

/// A refused proposal: which action, which declared field and why. It holds no text of the agent,
/// unless the host's own reason repeats one. Its
/// message is English and meant for the agent or a log, not for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionRefusal {
    /// The place of the action in the proposal, from 0.
    pub index: usize,
    /// The declared field, where the fault is in one.
    pub field: Option<Id>,
    /// The reason.
    pub fault: ActionFault,
}

impl ActionRefusal {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self.fault {
            ActionFault::UnknownAction | ActionFault::UnknownField | ActionFault::UnknownOption => {
                "unknown_id"
            }
            ActionFault::RepeatedAction | ActionFault::RepeatedField => "duplicate_id",
            ActionFault::TooLong { .. } | ActionFault::Limit(_) => "limit_exceeded",
            ActionFault::NoAction
            | ActionFault::MissingField
            | ActionFault::WrongKind
            | ActionFault::OutOfRange
            | ActionFault::Refused(_) => "invalid_action",
        }
    }
}

impl fmt::Display for ActionRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: action {}", self.code(), self.index)?;
        if let Some(field) = &self.field {
            write!(f, ", field {field}")?;
        }
        f.write_str(": ")?;
        match &self.fault {
            ActionFault::NoAction => f.write_str("the proposal is empty"),
            ActionFault::UnknownAction => f.write_str("this kind of action is unknown"),
            ActionFault::RepeatedAction => f.write_str("the identity occurs twice"),
            ActionFault::UnknownField => f.write_str("a field is unknown"),
            ActionFault::RepeatedField => f.write_str("the field is given twice"),
            ActionFault::MissingField => f.write_str("the field is missing"),
            ActionFault::WrongKind => f.write_str("the value is of the wrong kind"),
            ActionFault::OutOfRange => f.write_str("the number is out of range"),
            ActionFault::UnknownOption => f.write_str("the option is unknown"),
            ActionFault::TooLong { max } => write!(f, "the text exceeds {max} characters"),
            ActionFault::Limit(name) => write!(f, "the proposal exceeds the limit {name}"),
            ActionFault::Refused(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for ActionRefusal {}
