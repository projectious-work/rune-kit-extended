//! How the parts of the rule editor reach the host, and the changes that they propose.

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Tx, TxHandler};
use rune_kit::{Kit, Menu, MenuItem, Placement};

use super::{RuleEditorState, RuleEvent};
use crate::model::rule::{
    Arm, Names, Rule, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleStep, StepPlace,
};

pub(super) type Emit<S> = Rc<dyn Fn(&mut S, RuleEvent, &mut Tx)>;
type Find<S, T> = Rc<dyn Fn(&S) -> &T>;

/// Where a carried step would go, and the line that said so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Aim {
    pub(super) by: String,
    pub(super) to: StepPlace,
}

pub(super) struct Link<S> {
    pub(super) key: Rc<str>,
    pub(super) rule: Find<S, Rule>,
    pub(super) catalog: Find<S, RuleCatalog>,
    pub(super) state: Find<S, RuleEditorState>,
    pub(super) state_mut: Rc<dyn Fn(&mut S) -> &mut RuleEditorState>,
    pub(super) emit: Option<Emit<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            rule: Rc::clone(&self.rule),
            catalog: Rc::clone(&self.catalog),
            state: Rc::clone(&self.state),
            state_mut: Rc::clone(&self.state_mut),
            emit: self.emit.clone(),
        }
    }
}

/// The name of each value in a text, for the values that the rule can use and those it still names.
pub(super) fn names(rule: &Rule, catalog: &RuleCatalog) -> Names {
    fn calls<'a>(branch: &'a RuleBranch, all: &mut Vec<&'a RuleCall>) {
        for step in branch.then.iter().chain(&branch.otherwise) {
            match &step.deed {
                RuleDeed::Act(call) => all.push(call),
                RuleDeed::Branch(inner) => calls(inner, all),
            }
        }
    }
    let mut all = Vec::from_iter(rule.trigger());
    calls(rule.body(), &mut all);
    let named = all.iter().flat_map(|call| call.values.values());
    Names::new(
        &catalog.values_for(rule),
        named.flat_map(|value| value.values()),
    )
}

fn numbers(branch: &RuleBranch, all: &mut BTreeSet<u32>) {
    for step in branch.then.iter().chain(&branch.otherwise) {
        all.insert(step.number);
        if let RuleDeed::Branch(inner) = &step.deed {
            numbers(inner, all);
        }
    }
}

/// What an entry of a menu does.
pub(super) type Act<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// An entry of a menu.
pub(super) struct Entry<S> {
    pub(super) key: String,
    pub(super) words: String,
    pub(super) sign: Option<&'static rune::Icon>,
    /// None where it is not possible now.
    pub(super) act: Option<Act<S>>,
}

impl<S: 'static> Link<S> {
    /// The key of a part of the whole rule.
    pub(super) fn part(&self, part: &str) -> String {
        format!("{}/{part}", self.key)
    }

    /// The key of a part of a step, or of the whole rule as the branch 0.
    pub(super) fn of(&self, number: u32, part: &str) -> String {
        format!("{}/{number}/{part}", self.key)
    }

    /// Proposes a rule. One that is over a limit, or that is the present one, is no proposal. Says
    /// whether there was one.
    pub(super) fn offer(&self, s: &mut S, after: Option<Rule>, joins: bool, tx: &mut Tx) -> bool {
        let Some(emit) = self.emit.clone() else {
            return false;
        };
        let now = (self.rule)(s);
        let Some(after) = after.filter(|after| after != now) else {
            return false;
        };
        // A number that was used before must not bring its old drafts back.
        let (mut old, mut new) = (BTreeSet::new(), BTreeSet::new());
        numbers(now.body(), &mut old);
        numbers(after.body(), &mut new);
        for number in new.difference(&old) {
            let prefix = self.of(*number, "");
            (self.state_mut)(s).drafts.forget(&prefix);
        }
        emit(s, RuleEvent::Changed { rule: after, joins }, tx);
        true
    }

    /// The same for a change that is not one of conditions; `typed` is the key of the field that was
    /// typed in.
    pub(super) fn change(
        &self,
        s: &mut S,
        after: Option<Rule>,
        typed: Option<&str>,
        tx: &mut Tx,
    ) -> bool {
        let same = after.as_ref().is_none_or(|after| after == (self.rule)(s));
        if same {
            return false;
        }
        let joins = (self.state_mut)(s).drafts.goes_on(typed);
        self.offer(s, after, joins, tx)
    }

    /// Adds a step at the end of a list and gives it the focus.
    pub(super) fn add(&self, s: &mut S, (branch, arm): (u32, Arm), deed: RuleDeed, tx: &mut Tx) {
        let rule = (self.rule)(s);
        let number = rule.free_number();
        let after = rule.with_added(branch, arm, RuleStep { number, deed });
        if self.change(s, after.ok(), None, tx) {
            tx.focus_when_shown(self.of(number, "more"), true);
        }
    }

    pub(super) fn remove(&self, s: &mut S, number: u32, tx: &mut Tx) {
        let rule = (self.rule)(s);
        let Some(place) = rule.place_of(number) else {
            return;
        };
        let after = rule.without(number).ok();
        if self.change(s, after, None, tx) {
            // The step is gone, and the focus must not be.
            tx.focus_when_shown(self.of(place.branch, arm_key(place.arm, "add")), true);
        }
    }

    pub(super) fn copy(&self, s: &mut S, number: u32, tx: &mut Tx) {
        let Ok((after, copy)) = (self.rule)(s).with_copy(number) else {
            return;
        };
        if self.change(s, Some(after), None, tx) {
            tx.focus_when_shown(self.of(copy, "more"), true);
        }
    }

    pub(super) fn step_beside(&self, s: &mut S, number: u32, up: bool, tx: &mut Tx) {
        let rule = (self.rule)(s);
        let to = rule.beside(number, up);
        let after = to.and_then(|to| rule.with_moved(number, to));
        if self.change(s, after, None, tx) {
            tx.focus_when_shown(self.of(number, "more"), true);
        }
    }

    /// A button with a menu. The entries are made only while it is open.
    pub(super) fn menu(
        &self,
        state: &RuleEditorState,
        kit: &Kit,
        layer: &mut Vec<El>,
        (key, name): (String, &str),
        button: impl FnOnce(Option<TxHandler>) -> El,
        entries: impl FnOnce() -> Vec<Entry<S>>,
    ) -> El {
        let open = state.drafts.menu.as_deref() == Some(&key) && self.emit.is_some();
        let (toggle, own) = (Rc::clone(&self.state_mut), key.clone());
        let press = self.emit.is_some().then(|| {
            TxHandler::new(move |s: &mut S, _: &mut Tx| {
                let menu = &mut toggle(s).drafts.menu;
                let open = menu.as_ref() == Some(&own);
                *menu = (!open).then(|| own.clone());
            })
        });
        let button = button(press).key(key.clone()).label(name.to_owned());
        let close = Rc::clone(&self.state_mut);
        let mut menu = Menu::new(format!("{key}-menu"))
            .label(name.to_owned())
            .trigger(button)
            .placement(Placement::BottomStart)
            .focus_return(key.clone())
            .open(open)
            .on_close_tx(move |s: &mut S, _| close(s).drafts.menu = None);
        if open {
            for entry in entries() {
                menu = menu.item(self.entry(&key, entry));
            }
        }
        menu.build(kit, layer)
    }

    fn entry(&self, menu: &str, entry: Entry<S>) -> MenuItem {
        let mut item = MenuItem::new(entry.words)
            .key(format!("{menu}/{}", entry.key))
            .aria_disabled(entry.act.is_none());
        if let Some(sign) = entry.sign {
            item = item.icon(sign);
        }
        let Some(act) = entry.act else {
            return item;
        };
        let state = Rc::clone(&self.state_mut);
        item.on_select_tx(move |s: &mut S, tx: &mut Tx| {
            state(s).drafts.menu = None;
            act(s, tx);
        })
    }
}

/// The end of a key of a list of steps.
pub(super) fn arm_key(arm: Arm, part: &str) -> &'static str {
    match (arm, part) {
        (Arm::Then, "add") => "then/add",
        (Arm::Otherwise, "add") => "otherwise/add",
        (Arm::Then, _) => "then",
        (Arm::Otherwise, _) => "otherwise",
    }
}
