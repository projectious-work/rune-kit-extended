//! A rule as one sentence, and the line that shows it (`rule-editor`, RUL-053).

use rune::{El, text};
use rune_kit::Kit;

use super::link;
use super::steps::capital;
use crate::model::base::effort::{brief, name};
use crate::model::form::FactField;
use crate::model::rule::{
    Names, Rule, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleField, RuleStep, Setting,
};
use crate::view::messages::{RuleMessages, fill};
use crate::view::patterns::conditions::Speech;
use crate::view::tokens::{Readable, measures};

/// What is needed to write a rule.
struct Writer<'a> {
    words: &'a RuleMessages,
    speech: Speech,
    catalog: &'a RuleCatalog,
    values: Vec<FactField>,
    names: Names,
}

impl Writer<'_> {
    /// A trigger or an action with what is entered for it, such as "send an email (To: {Name})".
    fn call(&self, call: &RuleCall, label: Option<&str>, fields: &[RuleField]) -> String {
        let label = name(label.unwrap_or(call.kind.as_str()));
        let entered = fields.iter().filter_map(|field| {
            let value = call.values.get(&field.id).filter(|v| !v.is_empty())?;
            let value = match value {
                Setting::Fixed(fact) => self.speech.fact(fact, Some(&field.kind)),
                Setting::From(id) => format!("{{{}}}", name(self.names.name(id))),
                Setting::Mixed(pieces) => brief(self.names.write(pieces)),
            };
            Some(format!("{}: {value}", name(&field.label)))
        });
        let entered: Vec<_> = entered.collect();
        if entered.is_empty() {
            label.into_owned()
        } else {
            format!("{label} ({})", entered.join(", "))
        }
    }

    fn step(&self, step: &RuleStep) -> String {
        match &step.deed {
            RuleDeed::Branch(branch) => format!("({})", self.branch(branch, true).join(", ")),
            RuleDeed::Act(call) => {
                let action = self.catalog.action(&call.kind);
                let fields = action.map_or(&[][..], |a| &a.fields);
                self.call(call, action.map(|a| a.label.as_str()), fields)
            }
        }
    }

    fn steps(&self, steps: &[RuleStep], template: &str) -> String {
        let words: Vec<_> = steps.iter().map(|step| self.step(step)).collect();
        let words = if words.is_empty() {
            self.words.say_nothing.clone()
        } else {
            words.join(&self.words.say_next)
        };
        fill(template, &[("steps", &words)])
    }

    /// The parts of the sentence. `starts` says whether something stands before the steps anyway.
    fn branch(&self, branch: &RuleBranch, starts: bool) -> Vec<String> {
        let conditions = self.speech.conditions(&branch.conditions, &self.values);
        let bare = conditions.is_none() && !starts;
        let ifs =
            conditions.map(|conditions| fill(&self.words.say_if, &[("conditions", &conditions)]));
        let then = if bare {
            &self.words.say_always
        } else {
            &self.words.say_then
        };
        let mut all: Vec<String> = ifs.into_iter().collect();
        all.push(self.steps(&branch.then, then));
        if !branch.otherwise.is_empty() {
            all.push(self.steps(&branch.otherwise, &self.words.say_otherwise));
        }
        all
    }

    fn rule(&self, rule: &Rule) -> String {
        let call = rule.trigger();
        let trigger = call.map(|call| {
            let trigger = self.catalog.trigger(&call.kind);
            let fields = trigger.map_or(&[][..], |t| &t.fields);
            self.call(call, trigger.map(|t| t.label.as_str()), fields)
        });
        let open = (!self.catalog.triggers().is_empty()).then(|| self.words.say_open.clone());
        let trigger = trigger.or(open);
        let mut all = Vec::new();
        if let Some(trigger) = &trigger {
            all.push(fill(&self.words.say_when, &[("trigger", trigger)]));
        }
        all.extend(self.branch(rule.body(), trigger.is_some()));
        brief(capital(&all.join(", ")))
    }
}

/// The rule as one sentence in the language of the kit, such as "When an order arrives, if Total is at
/// least 100, then send an email (To: {Customer}), otherwise do nothing". A very long one ends early.
pub fn rule_words(rule: &Rule, catalog: &RuleCatalog, kit: &Kit) -> String {
    let words = kit.ext::<RuleMessages>();
    let writer = Writer {
        words: &words,
        speech: Speech::of(kit),
        catalog,
        values: catalog.values_for(rule),
        names: link::names(rule, catalog),
    };
    writer.rule(rule)
}

/// A rule on one line, only to read, such as in a list of rules. What has no room is cut off; the
/// pointer and screen readers get the whole sentence.
///
/// ```
/// # use rune_kit_extended::model::rule::{Rule, RuleCatalog};
/// # use rune_kit_extended::view::rules::RuleLine;
/// # use rune_kit_extended::rune_kit::Kit;
/// let (rule, catalog) = (Rule::default(), RuleCatalog::default());
/// let element = RuleLine::new(&rule, &catalog).build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct RuleLine<'a> {
    rule: &'a Rule,
    catalog: &'a RuleCatalog,
}

impl<'a> RuleLine<'a> {
    /// The line of this rule.
    pub fn new(rule: &'a Rule, catalog: &'a RuleCatalog) -> RuleLine<'a> {
        RuleLine { rule, catalog }
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let words = rule_words(self.rule, self.catalog, kit);
        text(words.clone())
            .readable(kit)
            .font(kit.ty.ui)
            .color(kit.c.text_base)
            .single_line()
            .truncate()
            .min_w(0.0)
            .min_h(measures(kit).space.group)
            .help(words)
    }
}
