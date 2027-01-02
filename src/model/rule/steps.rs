//! Finding, adding, moving and copying the steps of a rule (RUL-032, RUL-033).

use std::collections::BTreeSet;

use super::{Rule, RuleBranch, RuleCall, RuleDeed, RuleStep};
use crate::model::base::ModelError;
use crate::model::form::free;

/// One of the two lists of steps of a branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Arm {
    /// What is done when the conditions hold.
    Then,
    /// What is done when they do not hold.
    Otherwise,
}

/// A place between steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepPlace {
    /// The number of the branch: that of its step, or 0 for the whole rule.
    pub branch: u32,
    /// Which list.
    pub arm: Arm,
    /// How many steps stand before the place.
    pub at: usize,
}

impl RuleBranch {
    /// The steps of one list.
    pub fn arm(&self, arm: Arm) -> &[RuleStep] {
        match arm {
            Arm::Then => &self.then,
            Arm::Otherwise => &self.otherwise,
        }
    }

    fn arm_mut(&mut self, arm: Arm) -> &mut Vec<RuleStep> {
        match arm {
            Arm::Then => &mut self.then,
            Arm::Otherwise => &mut self.otherwise,
        }
    }

    fn steps(&self) -> impl Iterator<Item = &RuleStep> {
        self.then.iter().chain(&self.otherwise)
    }

    /// The branch with this number, where this one has the number `own`.
    pub(super) fn branch(&self, number: u32, own: u32) -> Option<&RuleBranch> {
        if number == own {
            return Some(self);
        }
        self.steps().find_map(|step| match &step.deed {
            RuleDeed::Branch(branch) => branch.branch(number, step.number),
            RuleDeed::Act(_) => None,
        })
    }

    fn branch_mut(&mut self, number: u32, own: u32) -> Option<&mut RuleBranch> {
        if number == own {
            return Some(self);
        }
        let mut steps = self.then.iter_mut().chain(&mut self.otherwise);
        steps.find_map(|step| match &mut step.deed {
            RuleDeed::Branch(branch) => branch.branch_mut(number, step.number),
            RuleDeed::Act(_) => None,
        })
    }

    pub(super) fn step(&self, number: u32) -> Option<&RuleStep> {
        self.steps().find_map(|step| match &step.deed {
            _ if step.number == number => Some(step),
            RuleDeed::Branch(branch) => branch.step(number),
            RuleDeed::Act(_) => None,
        })
    }

    fn step_mut(&mut self, number: u32) -> Option<&mut RuleStep> {
        let mut steps = self.then.iter_mut().chain(&mut self.otherwise);
        steps.find_map(|step| {
            if step.number == number {
                return Some(step);
            }
            match &mut step.deed {
                RuleDeed::Branch(branch) => branch.step_mut(number),
                RuleDeed::Act(_) => None,
            }
        })
    }

    fn place_of(&self, number: u32, own: u32) -> Option<StepPlace> {
        for arm in [Arm::Then, Arm::Otherwise] {
            for (at, step) in self.arm(arm).iter().enumerate() {
                if step.number == number {
                    return Some(StepPlace {
                        branch: own,
                        arm,
                        at,
                    });
                }
                if let RuleDeed::Branch(branch) = &step.deed
                    && let Some(found) = branch.place_of(number, step.number)
                {
                    return Some(found);
                }
            }
        }
        None
    }

    fn numbers(&self, all: &mut BTreeSet<u32>) {
        for step in self.steps() {
            all.insert(step.number);
            if let RuleDeed::Branch(branch) = &step.deed {
                branch.numbers(all);
            }
        }
    }

    /// Whether the list for otherwise can be reached or has steps, so that it is shown.
    pub(crate) fn has_otherwise(&self) -> bool {
        !self.conditions.is_empty() || !self.otherwise.is_empty()
    }
}

impl Rule {
    fn changed(&self, change: impl FnOnce(&mut RuleBranch)) -> Result<Rule, ModelError> {
        let (trigger, mut body) = self.clone().into_parts();
        change(&mut body);
        Rule::new(trigger, body)
    }

    /// The rule with another trigger.
    pub(crate) fn triggered(&self, trigger: Option<RuleCall>) -> Result<Rule, ModelError> {
        Rule::new(trigger, self.body().clone())
    }

    /// A number that no step has.
    pub(crate) fn free_number(&self) -> u32 {
        let mut all = BTreeSet::from([0]);
        self.body().numbers(&mut all);
        free(&all)
    }

    /// Where a step stands.
    pub fn place_of(&self, number: u32) -> Option<StepPlace> {
        self.body().place_of(number, 0)
    }

    /// The rule with another branch under this number.
    pub(crate) fn with_branch(
        &self,
        number: u32,
        change: impl FnOnce(&mut RuleBranch),
    ) -> Result<Rule, ModelError> {
        self.changed(|body| {
            if let Some(branch) = body.branch_mut(number, 0) {
                change(branch);
            }
        })
    }

    /// The rule with another step under this number.
    pub(crate) fn with_step(
        &self,
        number: u32,
        change: impl FnOnce(&mut RuleDeed),
    ) -> Result<Rule, ModelError> {
        self.changed(|body| {
            if let Some(step) = body.step_mut(number) {
                change(&mut step.deed);
            }
        })
    }

    /// The rule with a new step at the end of a list.
    pub(crate) fn with_added(
        &self,
        branch: u32,
        arm: Arm,
        step: RuleStep,
    ) -> Result<Rule, ModelError> {
        self.with_branch(branch, |branch| branch.arm_mut(arm).push(step))
    }

    /// The rule without a step.
    pub(crate) fn without(&self, number: u32) -> Result<Rule, ModelError> {
        let Some(place) = self.place_of(number) else {
            return Ok(self.clone());
        };
        self.with_branch(place.branch, |branch| {
            branch.arm_mut(place.arm).remove(place.at);
        })
    }

    /// The rule with a copy of a step behind it. Every step of the copy gets a number of its own. Gives
    /// the number of the copy too.
    pub(crate) fn with_copy(&self, number: u32) -> Result<(Rule, u32), ModelError> {
        let (Some(place), Some(step)) = (self.place_of(number), self.step(number)) else {
            return Ok((self.clone(), number));
        };
        let mut used = BTreeSet::from([0]);
        self.body().numbers(&mut used);
        let mut copy = step.clone();
        renumber(&mut copy, &mut used);
        let new = copy.number;
        let rule = self.with_branch(place.branch, |branch| {
            branch.arm_mut(place.arm).insert(place.at + 1, copy);
        })?;
        Ok((rule, new))
    }

    /// The rule with a step at another place, counted in the rule as it is now. `None` where the
    /// step cannot go: into itself, or where it stands already.
    pub fn with_moved(&self, number: u32, to: StepPlace) -> Option<Rule> {
        let from = self.place_of(number)?;
        let step = self.step(number)?;
        if let RuleDeed::Branch(own) = &step.deed
            && own.branch(to.branch, number).is_some()
        {
            return None;
        }
        let step = step.clone();
        let mut at = to.at;
        if (from.branch, from.arm) == (to.branch, to.arm) && from.at < at {
            at -= 1;
        }
        let without = self.without(number).ok()?;
        let moved = without.with_branch(to.branch, |branch| {
            let list = branch.arm_mut(to.arm);
            list.insert(at.min(list.len()), step);
        });
        moved.ok().filter(|moved| moved != self)
    }

    /// The place one step up or down in reading order: past the step beside it, into a branch there,
    /// from one list of a branch to the other, or out of the branch. `None` at both ends.
    pub(crate) fn beside(&self, number: u32, up: bool) -> Option<StepPlace> {
        let from = self.place_of(number)?;
        let branch = self.branch(from.branch)?;
        let list = branch.arm(from.arm);
        let end = |branch: u32, arm, at| StepPlace { branch, arm, at };
        let next = if up {
            from.at.checked_sub(1).and_then(|at| list.get(at))
        } else {
            list.get(from.at + 1)
        };
        if let Some(next) = next {
            let past = end(
                from.branch,
                from.arm,
                if up { from.at - 1 } else { from.at + 2 },
            );
            if let RuleDeed::Branch(inner) = &next.deed {
                let into = match (up, inner.has_otherwise()) {
                    (false, _) => end(next.number, Arm::Then, 0),
                    (true, true) => end(next.number, Arm::Otherwise, inner.otherwise.len()),
                    (true, false) => end(next.number, Arm::Then, inner.then.len()),
                };
                // A branch that would lie too deep in there goes past it.
                let fits = self.with_moved(number, into).is_some();
                return Some(if fits { into } else { past });
            }
            return Some(past);
        }
        match (up, from.arm) {
            (true, Arm::Otherwise) => {
                return Some(end(from.branch, Arm::Then, branch.then.len()));
            }
            (false, Arm::Then) if branch.has_otherwise() => {
                return Some(end(from.branch, Arm::Otherwise, 0));
            }
            _ => {}
        }
        // Out of the branch, before or behind it.
        let outer = self.place_of(from.branch)?;
        let at = outer.at + usize::from(!up);
        Some(end(outer.branch, outer.arm, at))
    }
}

fn renumber(step: &mut RuleStep, used: &mut BTreeSet<u32>) {
    step.number = free(used);
    used.insert(step.number);
    if let RuleDeed::Branch(branch) = &mut step.deed {
        for inner in branch.then.iter_mut().chain(&mut branch.otherwise) {
            renumber(inner, used);
        }
    }
}
