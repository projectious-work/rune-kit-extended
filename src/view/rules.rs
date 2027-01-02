//! Rules of the form "when something happens, if conditions hold, then do this, otherwise that", to
//! build, to try and to read (`rule-editor`).
//!
//! The host owns the [`Rule`] and says in a [`RuleCatalog`] what can happen and what can be done. Each
//! change is a proposal of a whole rule. The host runs rules, and computes the trial run that the
//! editor shows; nothing here does.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use rune::{El, TextStyle, Tx, col, row, text};
use rune_kit::{Kit, Select, SelectAppearance, SelectOption};

mod call;
mod link;
mod steps;
mod trial;
mod words;

use link::{Aim, Link};
pub use words::{RuleLine, rule_words};

use crate::model::base::effort::{self, Room};
use crate::model::base::{Id, Loadable};
use crate::model::form::{FactField, TEST_LIMIT};
use crate::model::rule::{
    Arm, Names, Rule, RuleBranch, RuleCall, RuleCatalog, RuleDeed, RuleFault, RulePlace,
    RuleProblem, STEP_LIMIT, Trial, TrialExample,
};
use crate::view::messages::RuleMessages;
use crate::view::patterns::conditions::{ConditionEditor, Drafts, mistake};
use crate::view::patterns::joined::inset;
use crate::view::tokens::{Readable, caption, measures, text_roles};

/// What the user is typing, which list is open, which step is carried, and which example is chosen.
/// The host keeps it beside its [`Rule`]; it is not to be stored. Its debug output does not contain
/// the typed texts.
#[derive(Default)]
pub struct RuleEditorState {
    drafts: Drafts,
    /// The step that the pointer carries.
    held: Option<u32>,
    aim: Option<Aim>,
    example: Option<Id>,
}

impl RuleEditorState {
    /// The example that the user chose for a trial run.
    pub fn example(&self) -> Option<&Id> {
        self.example.as_ref()
    }

    /// Chooses an example for a trial run.
    pub fn choose_example(&mut self, example: Option<Id>) {
        self.example = example;
    }
}

impl fmt::Debug for RuleEditorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuleEditorState")
            .field("drafts", &self.drafts)
            .field("held", &self.held)
            .finish_non_exhaustive()
    }
}

/// What the user wants.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum RuleEvent {
    /// Another rule. It shows once the host gives it back to the editor.
    Changed {
        /// All of the new rule.
        rule: Rule,
        /// Whether the change goes on with the one before, because the user types on in the same
        /// field. One step of undo then takes back both.
        joins: bool,
    },
    /// A trial run of the present rule for this example.
    TrialRequested {
        /// One of the examples that the host offered.
        example: Id,
    },
}

/// What the host offers for trial runs, and what the last one said.
struct Trying {
    examples: Vec<TrialExample>,
    result: Option<Loadable<Trial>>,
}

/// An editor for one rule. It reads from top to bottom like a sentence: when, if, then, otherwise.
///
/// ```
/// # use rune_kit_extended::model::form::{FactField, FactKind};
/// # use rune_kit_extended::model::rule::{Rule, RuleAction, RuleCatalog, RuleField, RuleTrigger};
/// # use rune_kit_extended::view::rules::{RuleEditor, RuleEditorState, RuleEvent};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     catalog: RuleCatalog,
///     rule: Rule,
///     editor: RuleEditorState,
/// }
/// let order = RuleTrigger::new("order", "an order arrives")
///     .value(FactField::new("total", "Total", FactKind::Number));
/// let mail = RuleAction::new("mail", "send an email")
///     .field(RuleField::new("to", "To", FactKind::Text));
/// let app = App {
///     catalog: RuleCatalog::new(vec![order], vec![mail])?,
///     rule: Rule::default(),
///     editor: RuleEditorState::default(),
/// };
/// let mut layer = Vec::new();
/// let element = RuleEditor::new(
///     "rule",
///     |app: &App| &app.rule,
///     |app: &App| &app.catalog,
///     |app: &App| &app.editor,
///     |app: &mut App| &mut app.editor,
/// )
/// .on_event(|app, event, _| {
///     if let RuleEvent::Changed { rule, .. } = event {
///         app.rule = rule;
///     }
/// })
/// .build(&app, &Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct RuleEditor<S> {
    link: Link<S>,
    label: Option<String>,
    problems: Vec<RuleProblem>,
    trying: Option<Trying>,
}

/// What the parts of the editor draw with.
struct Draw<'a> {
    kit: &'a Kit,
    words: RuleMessages,
    rule: &'a Rule,
    catalog: &'a RuleCatalog,
    state: &'a RuleEditorState,
    /// What conditions and actions can name.
    values: Rc<[FactField]>,
    names: Rc<Names>,
    problems: BTreeMap<RulePlace, Vec<RuleFault>>,
    trial: Option<&'a Trial>,
    room: Room,
    /// Whether there are as many steps, and as many tests, as fit.
    full: (bool, bool),
    layer: &'a mut Vec<El>,
}

impl<S: 'static> RuleEditor<S> {
    /// The editor of the rule that `rule` gives, with what the host's `catalog` offers. `key` starts
    /// the keys of its elements.
    pub fn new(
        key: impl Into<String>,
        rule: impl Fn(&S) -> &Rule + 'static,
        catalog: impl Fn(&S) -> &RuleCatalog + 'static,
        state: impl Fn(&S) -> &RuleEditorState + 'static,
        state_mut: impl Fn(&mut S) -> &mut RuleEditorState + 'static,
    ) -> RuleEditor<S> {
        let key: String = key.into();
        RuleEditor {
            link: Link {
                key: key.into(),
                rule: Rc::new(rule),
                catalog: Rc::new(catalog),
                state: Rc::new(state),
                state_mut: Rc::new(state_mut),
                emit: None,
            },
            label: None,
            problems: Vec::new(),
            trying: None,
        }
    }

    /// The name for screen readers, instead of the supplied one.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What the host found beside what the editor finds itself. It stands at its place.
    pub fn problems(mut self, problems: impl IntoIterator<Item = RuleProblem>) -> Self {
        self.problems = problems.into_iter().collect();
        self
    }

    /// Lets the user try the rule with one of these examples. `result` is what the host computed for
    /// the last [`RuleEvent::TrialRequested`].
    pub fn trial(
        mut self,
        examples: impl IntoIterator<Item = TrialExample>,
        result: Option<Loadable<Trial>>,
    ) -> Self {
        let examples = examples.into_iter().collect();
        self.trying = Some(Trying { examples, result });
        self
    }

    /// Reports each change. Without it every control is disabled.
    pub fn on_event(mut self, handler: impl Fn(&mut S, RuleEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(handler));
        self
    }

    /// The element. The open lists go to `layer`, which the host draws above everything else.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let rule = (self.link.rule)(s);
        let catalog = (self.link.catalog)(s);
        let state = (self.link.state)(s);
        let mut problems = BTreeMap::<_, Vec<_>>::new();
        for problem in rule.problems(catalog).into_iter().chain(self.problems) {
            problems
                .entry(problem.place)
                .or_default()
                .push(problem.fault);
        }
        let trial = self.trying.as_ref().and_then(|t| match &t.result {
            Some(Loadable::Ready(trial)) => Some(trial),
            _ => None,
        });
        let count = Count::of(rule.body());
        let mut draw = Draw {
            kit,
            words: kit.ext::<RuleMessages>().into_owned(),
            rule,
            catalog,
            state,
            values: catalog.values_for(rule).into(),
            names: link::names(rule, catalog).into(),
            problems,
            // An old result says nothing about the present rule.
            trial: trial.filter(|t| t.rule() == rule && Some(t.example()) == state.example()),
            room: Room::new(),
            full: (count.steps >= STEP_LIMIT, count.tests >= 2 * TEST_LIMIT),
            layer,
        };
        let link = &self.link;
        let label = self.label.unwrap_or_else(|| draw.words.rule.clone());
        let mut all = col()
            .key(link.key.to_string())
            .role("group")
            .label(label)
            .w_full()
            .gap(measures(kit).space.section);
        if !catalog.triggers().is_empty() || rule.trigger().is_some() {
            all = all.child(link.trigger(&mut draw));
        }
        all = all.child(link.branch(s, &mut draw, 0, rule.body(), 1));
        if let Some(trying) = &self.trying {
            all = all.child(link.trying(&mut draw, trying));
        }
        all
    }
}

/// How many steps and tests a rule has.
#[derive(Default)]
struct Count {
    steps: usize,
    tests: usize,
}

impl Count {
    fn of(branch: &RuleBranch) -> Count {
        let mut count = Count {
            steps: 0,
            tests: branch.conditions.root().tests().len(),
        };
        for step in branch.then.iter().chain(&branch.otherwise) {
            count.steps += 1;
            if let RuleDeed::Branch(inner) = &step.deed {
                let inner = Count::of(inner);
                count.steps += inner.steps;
                count.tests += inner.tests;
            }
        }
        count
    }
}

impl Draw<'_> {
    /// A word of the sentence, such as "If", above its part.
    fn heading(&self, key: String, words: &str, nested: bool) -> El {
        let roles = text_roles(self.kit);
        let style = if nested {
            self.kit.ty.ui_medium
        } else {
            roles.style(roles.h5)
        };
        text(words)
            .readable(self.kit)
            .key(key)
            .role("heading")
            .font(style)
            .color(self.kit.c.text_base)
    }

    /// A quiet line, such as one of help.
    fn note(&self, key: String, words: String) -> El {
        text(words)
            .readable(self.kit)
            .key(key)
            .w_full()
            .font(caption(self.kit))
            .color(self.kit.c.text_muted)
            .wrap()
    }

    fn first_fault(&self, place: &RulePlace) -> Option<&RuleFault> {
        self.problems.get(place).and_then(|faults| faults.first())
    }

    /// What is wrong at a place, a line for each.
    fn faults(&self, key: &str, place: &RulePlace) -> Option<El> {
        let faults = self.problems.get(place)?;
        let lines = faults.iter().enumerate().map(|(at, fault)| {
            let key = format!("{key}/says/{at}");
            let line = mistake(self.kit, key, self.fault(place, fault));
            if open(fault) {
                line.color(self.kit.c.text_muted)
            } else {
                line
            }
        });
        let gap = measures(self.kit).space.hairline;
        Some(col().w_full().gap(gap).children(lines))
    }
}

/// Whether something is not done yet, rather than wrong.
fn open(fault: &RuleFault) -> bool {
    matches!(
        fault,
        RuleFault::NoTrigger | RuleFault::NoSteps | RuleFault::Required
    )
}

/// A part of the rule on a surface of its own.
fn card(kit: &Kit, depth: usize, part: El) -> El {
    let layout = measures(kit);
    part.w_full()
        .padding(inset(kit, depth))
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_muted)
}

impl<S: 'static> Link<S> {
    fn trigger(&self, draw: &mut Draw<'_>) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let key = self.part("trigger");
        let call = draw.rule.trigger();
        let known = call.and_then(|call| draw.catalog.trigger(&call.kind));
        let open = draw.state.drafts.is_open(&key);
        let chosen = |id: &Id| call.is_some_and(|call| call.kind == *id);
        // Only an open list needs all of them.
        let shown = draw.catalog.triggers().iter();
        let shown = shown.filter(|trigger| open || chosen(&trigger.id));
        let mut options: Vec<SelectOption> = shown
            .map(|t| SelectOption::new(t.id.key_part(), effort::name(&t.label)))
            .collect();
        if let Some(call) = call.filter(|_| known.is_none()) {
            options.push(SelectOption::new(
                call.kind.key_part(),
                draw.gone(&call.kind),
            ));
        }
        let (link, state, own) = (self.clone(), Rc::clone(&self.state_mut), key.clone());
        let select = Select::options(key.clone(), options)
            .label(draw.words.trigger.clone())
            .placeholder(draw.words.choose_trigger.clone())
            .appearance(SelectAppearance::Field)
            .fill()
            .press_on_return(true)
            .current(call.map(|call| call.kind.key_part()).as_deref())
            .invalid(call.is_some() && known.is_none())
            .disabled(self.emit.is_none())
            .open_state(&draw.state.drafts.list(&key), move |s: &mut S| {
                state(s).drafts.list_mut(&own)
            })
            .on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
                link.choose_trigger(s, chosen, tx);
            })
            .build(kit, draw.layer)
            .min_h(layout.target);
        let mut inner = col().w_full().gap(layout.space.group).child(
            col()
                .w_full()
                .gap(layout.space.control)
                .child(select)
                .children(draw.faults(&key, &RulePlace::Trigger)),
        );
        if let (Some(call), Some(trigger)) = (call, known) {
            inner = inner.children(self.fields(draw, None, call, &trigger.fields));
        }
        col()
            .key(self.part("when-part"))
            .w_full()
            .gap(layout.space.related)
            .child(draw.heading(self.part("when"), &draw.words.when, false))
            .child(card(kit, 1, inner))
    }

    /// The conditions and the steps of a branch.
    fn branch(
        &self,
        s: &S,
        draw: &mut Draw<'_>,
        number: u32,
        branch: &RuleBranch,
        depth: usize,
    ) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let nested = depth > 1;
        let (rule, state, state_mut) = (
            Rc::clone(&self.rule),
            Rc::clone(&self.state),
            Rc::clone(&self.state_mut),
        );
        let link = self.clone();
        let propose = self.emit.is_some().then(|| {
            let propose = move |s: &mut S, conditions, joins, tx: &mut Tx| {
                let after = (link.rule)(s).with_branch(number, |b| b.conditions = conditions);
                link.offer(s, after.ok(), joins, tx);
            };
            Rc::new(propose) as Rc<dyn Fn(&mut S, _, bool, &mut Tx)>
        });
        let conditions = ConditionEditor::within(
            self.of(number, "if"),
            Rc::new(move |s| {
                let branch = rule(s).branch(number);
                branch.map(|b| b.conditions.clone()).unwrap_or_default()
            }),
            Rc::new(move |s| &state(s).drafts),
            Rc::new(move |s| &mut state_mut(s).drafts),
        );
        let conditions = conditions
            .fields(Rc::clone(&draw.values))
            .around(depth.saturating_sub(1).max(1))
            .full(draw.full.1)
            .marks(draw.test_marks(&self.of(number, "if"), number, branch))
            .proposing(propose);
        let conditions = conditions.build(s, kit, draw.layer);
        let mut ifs = col().w_full().gap(layout.space.related).child(conditions);
        if branch.conditions.is_empty() {
            let note = draw.words.always.clone();
            ifs = ifs.child(draw.note(self.of(number, "always"), note));
        }
        ifs = ifs.children(draw.branch_mark(self.of(number, "held"), number));
        let section = |name: &str, heading: El, part: El| {
            // A list of steps has room for a dropped one above its first step.
            let gap = if name == "if-part" {
                layout.space.related
            } else {
                layout.space.hairline
            };
            col()
                .key(self.of(number, name))
                .w_full()
                .gap(gap)
                .child(heading)
                .child(part)
        };
        let head = draw.heading(self.of(number, "if-heading"), &draw.words.only_if, nested);
        let ifs = if nested { ifs } else { card(kit, 1, ifs) };
        let mut all = col()
            .key(self.of(number, "branch"))
            .w_full()
            .gap(if nested {
                layout.space.group
            } else {
                layout.space.section
            })
            .child(section("if-part", head, ifs));
        let head = draw.heading(self.of(number, "then-heading"), &draw.words.then, nested);
        all = all.child(section(
            "then-part",
            head,
            self.list(s, draw, (number, branch), Arm::Then, depth),
        ));
        if branch.has_otherwise() {
            let words = &draw.words.otherwise;
            let head = draw.heading(self.of(number, "otherwise-heading"), words, nested);
            let list = self.list(s, draw, (number, branch), Arm::Otherwise, depth);
            all = all.child(section("otherwise-part", head, list));
        }
        all
    }

    fn choose_trigger(&self, s: &mut S, chosen: &str, tx: &mut Tx) {
        let catalog = (self.catalog)(s);
        let found = catalog.triggers().iter();
        let Some(trigger) = found.clone().find(|t| t.id.key_part() == chosen) else {
            return;
        };
        let rule = (self.rule)(s);
        if rule.trigger().is_some_and(|call| call.kind == trigger.id) {
            return;
        }
        let mut call = RuleCall::new(trigger.id.as_str());
        // What was entered stays where the other trigger has the same field.
        for (field, value) in rule.trigger().iter().flat_map(|call| &call.values) {
            if trigger
                .fields
                .iter()
                .any(|f| f.id == *field && f.fits(value))
            {
                call.values.insert(field.clone(), value.clone());
            }
        }
        let after = rule.triggered(Some(call)).ok();
        (self.state_mut)(s).drafts.forget(&self.part("trigger/"));
        self.change(s, after, None, tx);
    }
}

/// The style of a name in a card.
fn strong(kit: &Kit) -> TextStyle {
    kit.ty.ui_medium
}

/// A line of controls that wraps.
fn line(kit: &Kit) -> El {
    row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(measures(kit).space.related)
}
