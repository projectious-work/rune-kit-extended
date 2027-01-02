//! Module `model.rule`: rules of the form "when something happens, if conditions hold, then do this,
//! otherwise that" (`rule-editor`).
//!
//! A [`Rule`] is data of the host: it can be stored and compared. What can happen and what can be done
//! stands in the host's [`RuleCatalog`]. Nothing here runs a rule.

mod catalog;
mod faults;
mod steps;
#[cfg(feature = "serde")]
mod stored;
mod template;
#[cfg(test)]
mod tests;
mod trial;

use std::collections::{BTreeMap, BTreeSet};

pub use catalog::{RuleAction, RuleCatalog, RuleField, RuleTrigger};
pub use faults::{RuleFault, RulePlace, RuleProblem};
pub use steps::{Arm, StepPlace};
pub(crate) use template::{Names, pieces_of};
pub use trial::{StepOutcome, TestOutcome, Trial, TrialExample};

use crate::model::base::{Id, ModelError};
use crate::model::form::{Conditions, FACT_LENGTH, Fact, TEST_LIMIT};

/// The most steps of a rule, those of all branches together.
pub const STEP_LIMIT: usize = 100;
/// The most branches inside each other, the rule itself included.
pub const BRANCH_DEPTH: usize = 5;
/// The most values of one trigger or action.
pub const SETTING_LIMIT: usize = 100;
/// The most bytes of all texts and identities of a rule together.
pub const RULE_LENGTH: usize = 200_000;

/// A part of a text with values in it.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextPiece {
    /// Words as they are.
    Words(String),
    /// A value of the trigger, or one that is always there.
    Value(Id),
}

/// What the user entered for a field of a trigger or an action.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    /// A value that is always the same.
    Fixed(Fact),
    /// The value that the trigger brings.
    From(Id),
    /// A text with values in it. A text without them is [`Setting::Fixed`].
    Mixed(Vec<TextPiece>),
}

impl Setting {
    /// Whether nothing is entered.
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Setting::Fixed(fact) => fact.is_empty(),
            Setting::From(_) => false,
            Setting::Mixed(pieces) => pieces.is_empty(),
        }
    }

    /// The values that it names.
    pub fn values(&self) -> Vec<&Id> {
        match self {
            Setting::Fixed(_) => Vec::new(),
            Setting::From(id) => vec![id],
            Setting::Mixed(pieces) => {
                let values = pieces.iter().filter_map(|piece| match piece {
                    TextPiece::Value(id) => Some(id),
                    TextPiece::Words(_) => None,
                });
                values.collect()
            }
        }
    }

    fn length(&self) -> usize {
        match self {
            Setting::Fixed(Fact::Text(text) | Fact::Day(text)) => text.len(),
            Setting::Fixed(Fact::Choice(id)) | Setting::From(id) => id.as_str().len(),
            Setting::Fixed(_) => 1,
            Setting::Mixed(pieces) => {
                let lengths = pieces.iter().map(|piece| match piece {
                    TextPiece::Words(words) => 1 + words.len(),
                    TextPiece::Value(id) => 1 + id.as_str().len(),
                });
                lengths.sum()
            }
        }
    }
}

/// A trigger or an action of the host, with what the user entered for its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleCall {
    /// Which trigger or action of the [`RuleCatalog`].
    pub kind: Id,
    /// What is entered, by the identity of the field.
    pub values: BTreeMap<Id, Setting>,
}

impl RuleCall {
    /// A trigger or an action without values.
    pub fn new(kind: impl Into<String>) -> RuleCall {
        RuleCall {
            kind: Id::new(kind),
            values: BTreeMap::new(),
        }
    }

    /// With a value of a field.
    #[must_use]
    pub fn with(mut self, field: impl Into<String>, value: Setting) -> RuleCall {
        self.values.insert(Id::new(field), value);
        self
    }

    fn check(&self, room: &mut usize) -> Result<(), ModelError> {
        if self.values.len() > SETTING_LIMIT {
            return Err(over("rule_settings"));
        }
        let mut length = self.kind.as_str().len();
        for (field, value) in &self.values {
            if value.length() > FACT_LENGTH {
                return Err(over("rule_value"));
            }
            length += field.as_str().len() + value.length();
        }
        *room = room.checked_sub(length).ok_or(over("rule_length"))?;
        Ok(())
    }
}

/// Conditions with what is done when they hold, and what otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleBranch {
    /// The conditions. Without a test they always hold.
    pub conditions: Conditions,
    /// What is done when they hold, in this order.
    pub then: Vec<RuleStep>,
    /// What is done when they do not hold, in this order.
    pub otherwise: Vec<RuleStep>,
}

/// One step of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleStep {
    /// Its number, which no other step of the rule has and which is not 0. It stays when the step
    /// moves.
    pub number: u32,
    /// What is done.
    pub deed: RuleDeed,
}

/// What a step does.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleDeed {
    /// An action of the host.
    Act(RuleCall),
    /// Other steps, by conditions of their own.
    Branch(RuleBranch),
}

/// A checked rule: within the limits, and with numbers of their own for the steps. It can still have
/// [problems](Rule::problems), because a user has to be able to keep an unfinished one.
///
/// ```
/// # use rune_kit_extended::model::form::Fact;
/// # use rune_kit_extended::model::rule::{Rule, RuleBranch, RuleCall, RuleDeed, RuleStep, Setting};
/// let mail = RuleCall::new("mail").with("to", Setting::Fixed(Fact::Text("ada@example.org".into())));
/// let body = RuleBranch {
///     then: vec![RuleStep { number: 1, deed: RuleDeed::Act(mail) }],
///     ..RuleBranch::default()
/// };
/// let rule = Rule::new(Some(RuleCall::new("order")), body)?;
/// assert_eq!(rule.body().then.len(), 1);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    trigger: Option<RuleCall>,
    body: RuleBranch,
}

fn over(limit: &'static str) -> ModelError {
    ModelError::LimitExceeded { limit }
}

/// What is left of the limits while a rule is checked.
struct Left {
    steps: usize,
    tests: usize,
    length: usize,
    seen: BTreeSet<u32>,
}

impl RuleBranch {
    fn check(&self, depth: usize, left: &mut Left) -> Result<(), ModelError> {
        if depth > BRANCH_DEPTH {
            return Err(over("rule_depth"));
        }
        for test in self.conditions.root().tests() {
            left.tests = left.tests.checked_sub(1).ok_or(over("rule_tests"))?;
            let value = test.value.as_ref().map_or(0, Fact::length);
            let length = test.field.as_str().len() + value;
            left.length = left.length.checked_sub(length).ok_or(over("rule_length"))?;
        }
        for step in self.then.iter().chain(&self.otherwise) {
            left.steps = left.steps.checked_sub(1).ok_or(over("rule_steps"))?;
            if !left.seen.insert(step.number) {
                let id = Id::new(step.number.to_string());
                return Err(ModelError::DuplicateId { id });
            }
            match &step.deed {
                RuleDeed::Act(call) => call.check(&mut left.length)?,
                RuleDeed::Branch(branch) => branch.check(depth + 1, left)?,
            }
        }
        Ok(())
    }
}

impl Rule {
    /// Checks the limits and that no number occurs twice. The whole rule has the number 0.
    pub fn new(trigger: Option<RuleCall>, body: RuleBranch) -> Result<Rule, ModelError> {
        let mut left = Left {
            steps: STEP_LIMIT,
            tests: 2 * TEST_LIMIT,
            length: RULE_LENGTH,
            seen: BTreeSet::from([0]),
        };
        if let Some(trigger) = &trigger {
            trigger.check(&mut left.length)?;
        }
        body.check(1, &mut left)?;
        Ok(Rule { trigger, body })
    }

    /// What starts the rule, or `None` while the user has not chosen it.
    pub fn trigger(&self) -> Option<&RuleCall> {
        self.trigger.as_ref()
    }

    /// The conditions and steps.
    pub fn body(&self) -> &RuleBranch {
        &self.body
    }

    /// The trigger and the body, to change them and check them again.
    pub fn into_parts(self) -> (Option<RuleCall>, RuleBranch) {
        (self.trigger, self.body)
    }

    /// The branch with this number: the number of its step, or 0 for the whole rule.
    pub fn branch(&self, number: u32) -> Option<&RuleBranch> {
        self.body.branch(number, 0)
    }

    /// The step with this number.
    pub fn step(&self, number: u32) -> Option<&RuleStep> {
        self.body.step(number)
    }
}
