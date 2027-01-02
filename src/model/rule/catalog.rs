//! What can happen and what can be done: the host's part of a rule.

use std::collections::BTreeSet;

use super::{Rule, over};
use crate::model::base::{Id, ModelError};
use crate::model::form::{FactField, FactKind};

/// The most triggers, actions, fields or values of one list.
const CATALOG_LIMIT: usize = 1_000;

/// A field of a trigger or an action, for the user to fill in.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleField {
    /// Its identity.
    pub id: Id,
    /// What the user reads.
    pub label: String,
    /// What it takes.
    pub kind: FactKind,
    /// Whether it has to be filled in.
    pub required: bool,
    /// A line of help.
    pub help: Option<String>,
}

impl RuleField {
    /// A field that has to be filled in.
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: FactKind) -> RuleField {
        RuleField {
            id: Id::new(id),
            label: label.into(),
            kind,
            required: true,
            help: None,
        }
    }

    /// Lets the user leave it empty.
    #[must_use]
    pub fn optional(mut self) -> RuleField {
        self.required = false;
        self
    }

    /// Adds a line of help.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> RuleField {
        self.help = Some(help.into());
        self
    }

    /// Whether a value of this kind can stand in the field. In a text, every value can.
    pub(crate) fn takes_from(&self, from: &FactKind) -> bool {
        match (&self.kind, from) {
            (FactKind::Text | FactKind::Lines, _)
            | (FactKind::Number, FactKind::Number)
            | (FactKind::Flag, FactKind::Flag)
            | (FactKind::Day, FactKind::Day) => true,
            (FactKind::Choice(own), FactKind::Choice(other)) => {
                other.iter().all(|o| own.iter().any(|own| own.id == o.id))
            }
            _ => false,
        }
    }
}

/// Something that can start a rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleTrigger {
    /// Its identity.
    pub id: Id,
    /// How it goes on after "When", such as "an order arrives".
    pub label: String,
    /// What the user can fill in, such as the shop.
    pub fields: Vec<RuleField>,
    /// What it brings: conditions can test it, and actions can use it.
    pub values: Vec<FactField>,
}

impl RuleTrigger {
    /// A trigger without fields and values.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> RuleTrigger {
        RuleTrigger {
            id: Id::new(id),
            label: label.into(),
            fields: Vec::new(),
            values: Vec::new(),
        }
    }

    /// Adds a field.
    #[must_use]
    pub fn field(mut self, field: RuleField) -> RuleTrigger {
        self.fields.push(field);
        self
    }

    /// Adds a value that the trigger brings.
    #[must_use]
    pub fn value(mut self, value: FactField) -> RuleTrigger {
        self.values.push(value);
        self
    }
}

/// Something that a rule can do.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleAction {
    /// Its identity.
    pub id: Id,
    /// How it goes on after "Then", such as "send an email".
    pub label: String,
    /// What the user fills in.
    pub fields: Vec<RuleField>,
}

impl RuleAction {
    /// An action without fields.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> RuleAction {
        RuleAction {
            id: Id::new(id),
            label: label.into(),
            fields: Vec::new(),
        }
    }

    /// Adds a field.
    #[must_use]
    pub fn field(mut self, field: RuleField) -> RuleAction {
        self.fields.push(field);
        self
    }
}

/// Everything that rules of a host can name. Without a trigger, as for prices or groups of customers,
/// a rule starts with its conditions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleCatalog {
    triggers: Vec<RuleTrigger>,
    actions: Vec<RuleAction>,
    values: Vec<FactField>,
}

fn distinct<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<(), ModelError> {
    let mut seen = BTreeSet::new();
    for (at, id) in ids.enumerate() {
        if at >= CATALOG_LIMIT {
            return Err(over("rule_catalog"));
        }
        if !seen.insert(id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(())
}

impl RuleCatalog {
    /// A catalog of these triggers and actions. Each identity may occur once in its list, and each
    /// list may have 1,000 entries.
    pub fn new(
        triggers: Vec<RuleTrigger>,
        actions: Vec<RuleAction>,
    ) -> Result<RuleCatalog, ModelError> {
        let catalog = RuleCatalog {
            triggers,
            actions,
            values: Vec::new(),
        };
        catalog.checked()
    }

    /// Adds values that are there whatever the trigger is, such as the time of day.
    pub fn with_values(mut self, values: Vec<FactField>) -> Result<RuleCatalog, ModelError> {
        self.values = values;
        self.checked()
    }

    fn checked(self) -> Result<RuleCatalog, ModelError> {
        distinct(self.triggers.iter().map(|t| &t.id))?;
        distinct(self.actions.iter().map(|a| &a.id))?;
        distinct(self.values.iter().map(|v| &v.id))?;
        for action in &self.actions {
            distinct(action.fields.iter().map(|f| &f.id))?;
        }
        for trigger in &self.triggers {
            distinct(trigger.fields.iter().map(|f| &f.id))?;
            distinct(trigger.values.iter().chain(&self.values).map(|v| &v.id))?;
        }
        Ok(self)
    }

    /// The triggers.
    pub fn triggers(&self) -> &[RuleTrigger] {
        &self.triggers
    }

    /// The actions.
    pub fn actions(&self) -> &[RuleAction] {
        &self.actions
    }

    /// The trigger with this identity.
    pub fn trigger(&self, id: &Id) -> Option<&RuleTrigger> {
        self.triggers.iter().find(|t| t.id == *id)
    }

    /// The action with this identity.
    pub fn action(&self, id: &Id) -> Option<&RuleAction> {
        self.actions.iter().find(|a| a.id == *id)
    }

    /// What the conditions and actions of this rule can name: what its trigger brings, then what is
    /// always there.
    pub fn values_for(&self, rule: &Rule) -> Vec<FactField> {
        let trigger = rule.trigger().and_then(|call| self.trigger(&call.kind));
        let own = trigger.map_or(&[][..], |t| &t.values);
        own.iter().chain(&self.values).cloned().collect()
    }
}
