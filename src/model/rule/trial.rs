//! What a trial run of a rule says. The host computes it; nothing is done (RUL-040).

use std::collections::BTreeMap;

use super::Rule;
use crate::model::base::Id;

/// An example that the host offers for a trial run, such as an order of yesterday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialExample {
    /// Its identity.
    pub id: Id,
    /// What the user reads.
    pub label: String,
}

impl TrialExample {
    /// An example.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> TrialExample {
        TrialExample {
            id: Id::new(id),
            label: label.into(),
        }
    }
}

/// What a test said for the example.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestOutcome {
    /// Whether it held.
    pub held: bool,
    /// The value that the example has, in words.
    pub was: Option<String>,
}

/// What a step would do for the example.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// It would do this. The words say what, with the values of the example in place.
    Would(String),
    /// It could not be done; the words say why.
    Fails(String),
}

/// The result of a trial run. It knows the rule and the example that it was computed for, so the editor
/// never shows it beside others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    rule: Rule,
    example: Id,
    note: Option<String>,
    branches: BTreeMap<u32, bool>,
    tests: BTreeMap<(u32, u32), TestOutcome>,
    steps: BTreeMap<u32, StepOutcome>,
}

impl Trial {
    /// A trial of this rule with one of the examples, in which nothing was reached yet.
    pub fn new(rule: Rule, example: Id) -> Trial {
        Trial {
            rule,
            example,
            note: None,
            branches: BTreeMap::new(),
            tests: BTreeMap::new(),
            steps: BTreeMap::new(),
        }
    }

    /// Says something about the whole run, such as that the trigger does not fit the example.
    #[must_use]
    pub fn with_note(mut self, words: impl Into<String>) -> Trial {
        self.note = Some(words.into());
        self
    }

    /// Notes whether the conditions of a branch held. A branch without a note was not reached.
    pub fn branch(&mut self, number: u32, held: bool) {
        self.branches.insert(number, held);
    }

    /// Notes what a test of a branch said. A group is noted by its number in the same way.
    pub fn test(&mut self, branch: u32, test: u32, outcome: TestOutcome) {
        self.tests.insert((branch, test), outcome);
    }

    /// Notes what a step would do. A step without a note was not reached.
    pub fn step(&mut self, number: u32, outcome: StepOutcome) {
        self.steps.insert(number, outcome);
    }

    /// The rule that was tried.
    pub fn rule(&self) -> &Rule {
        &self.rule
    }

    /// The example that it was tried with.
    pub fn example(&self) -> &Id {
        &self.example
    }

    /// What was said about the whole run.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Whether the conditions of a branch held, if it was reached.
    pub fn branch_held(&self, number: u32) -> Option<bool> {
        self.branches.get(&number).copied()
    }

    /// What a test of a branch said.
    pub fn test_outcome(&self, branch: u32, test: u32) -> Option<&TestOutcome> {
        self.tests.get(&(branch, test))
    }

    /// What a step would do.
    pub fn step_outcome(&self, number: u32) -> Option<&StepOutcome> {
        self.steps.get(&number)
    }

    /// How many steps would be done, and how many could not.
    pub fn counts(&self) -> (usize, usize) {
        let fails = self.steps.values();
        let fails = fails
            .filter(|outcome| matches!(outcome, StepOutcome::Fails(_)))
            .count();
        (self.steps.len() - fails, fails)
    }
}
