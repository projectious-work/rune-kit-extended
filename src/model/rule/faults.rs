//! What is not in order in a rule, and where (RUL-035).

use std::collections::BTreeMap;

use super::{Rule, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField, Setting};
use crate::model::base::Id;
use crate::model::form::{FactField, TestFault};

/// A place in a rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RulePlace {
    /// The choice of the trigger.
    Trigger,
    /// A field of the trigger.
    TriggerField(Id),
    /// A test of a branch.
    Test {
        /// The number of the branch.
        branch: u32,
        /// The number of the test.
        test: u32,
    },
    /// The steps of a branch.
    Branch(u32),
    /// A step.
    Step(u32),
    /// A field of the action of a step.
    StepField(u32, Id),
}

/// What is wrong.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleFault {
    /// No trigger is chosen.
    NoTrigger,
    /// The host has no such trigger any more.
    UnknownTrigger,
    /// The host has no such action any more.
    UnknownAction,
    /// Nothing is done when the conditions hold, nor otherwise.
    NoSteps,
    /// There are steps for otherwise, but without a condition they are never reached.
    NeverReached,
    /// The field has to be filled in.
    Required,
    /// The trigger or action has no such field any more.
    UnknownField,
    /// The trigger no longer brings this value.
    UnknownValue(Id),
    /// The value is not one of the field.
    UnfitValue,
    /// A test is not in order.
    Test(TestFault),
    /// What the host found, in words for the user.
    Host(String),
}

/// What is wrong and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleProblem {
    /// The place.
    pub place: RulePlace,
    /// What is wrong there.
    pub fault: RuleFault,
}

impl RuleFault {
    /// Whether the host found it.
    pub(crate) fn is_host(&self) -> bool {
        matches!(self, RuleFault::Host(_))
    }
}

impl RuleProblem {
    /// A problem that the host found, with words for the user.
    pub fn host(place: RulePlace, words: impl Into<String>) -> RuleProblem {
        RuleProblem {
            place,
            fault: RuleFault::Host(words.into()),
        }
    }
}

struct Search<'a> {
    catalog: &'a RuleCatalog,
    values: BTreeMap<&'a Id, &'a FactField>,
    fields: &'a [FactField],
    found: Vec<RuleProblem>,
}

impl Search<'_> {
    fn add(&mut self, place: RulePlace, fault: RuleFault) {
        self.found.push(RuleProblem { place, fault });
    }

    fn setting(&self, field: &RuleField, value: Option<&Setting>) -> Option<RuleFault> {
        let Some(value) = value.filter(|value| !value.is_empty()) else {
            return field.required.then_some(RuleFault::Required);
        };
        for id in value.values() {
            match self.values.get(id) {
                None => return Some(RuleFault::UnknownValue(id.clone())),
                Some(from) if !field.takes_from(&from.kind) => return Some(RuleFault::UnfitValue),
                Some(_) => {}
            }
        }
        let fits = match value {
            Setting::Fixed(fact) => field.kind.takes(fact),
            Setting::From(_) => true,
            Setting::Mixed(_) => field.is_text(),
        };
        (!fits).then_some(RuleFault::UnfitValue)
    }

    fn call(&mut self, call: &RuleCall, fields: &[RuleField], place: impl Fn(Id) -> RulePlace) {
        for field in fields {
            if let Some(fault) = self.setting(field, call.values.get(&field.id)) {
                self.add(place(field.id.clone()), fault);
            }
        }
        for id in call.values.keys() {
            if !fields.iter().any(|f| f.id == *id) {
                self.add(place(id.clone()), RuleFault::UnknownField);
            }
        }
    }

    fn branch(&mut self, number: u32, branch: &RuleBranch) {
        for problem in branch.conditions.problems(self.fields) {
            let test = problem.number;
            let place = RulePlace::Test {
                branch: number,
                test,
            };
            self.add(place, RuleFault::Test(problem.fault));
        }
        if branch.then.is_empty() && branch.otherwise.is_empty() {
            self.add(RulePlace::Branch(number), RuleFault::NoSteps);
        } else if branch.conditions.is_empty() && !branch.otherwise.is_empty() {
            self.add(RulePlace::Branch(number), RuleFault::NeverReached);
        }
        for step in branch.then.iter().chain(&branch.otherwise) {
            match &step.deed {
                RuleDeed::Branch(inner) => self.branch(step.number, inner),
                RuleDeed::Act(call) => match self.catalog.action(&call.kind) {
                    None => self.add(RulePlace::Step(step.number), RuleFault::UnknownAction),
                    Some(action) => {
                        self.call(call, &action.fields, |id| {
                            RulePlace::StepField(step.number, id)
                        });
                    }
                },
            }
        }
    }
}

impl RuleField {
    /// Whether a value that is always the same can stand in it.
    pub(crate) fn fits(&self, value: &Setting) -> bool {
        matches!(value, Setting::Fixed(fact) if self.kind.takes(fact))
    }

    /// Whether words and values can stand beside each other in it.
    pub(crate) fn is_text(&self) -> bool {
        use crate::model::form::FactKind;
        matches!(self.kind, FactKind::Text | FactKind::Lines)
    }
}

impl Rule {
    /// What is not in order for this catalog, from the top to the bottom. A host runs only a rule
    /// without problems.
    pub fn problems(&self, catalog: &RuleCatalog) -> Vec<RuleProblem> {
        let fields = catalog.values_for(self);
        let mut search = Search {
            catalog,
            values: fields.iter().map(|f| (&f.id, f)).collect(),
            fields: &fields,
            found: Vec::new(),
        };
        match self.trigger() {
            None if catalog.triggers().is_empty() => {}
            None => search.add(RulePlace::Trigger, RuleFault::NoTrigger),
            Some(call) => match catalog.trigger(&call.kind) {
                None => search.add(RulePlace::Trigger, RuleFault::UnknownTrigger),
                Some(trigger) => {
                    // What the trigger brings is not there yet while it waits.
                    let brought = std::mem::take(&mut search.values);
                    search.call(call, &trigger.fields, RulePlace::TriggerField);
                    search.values = brought;
                }
            },
        }
        search.branch(0, self.body());
        search.found
    }
}
