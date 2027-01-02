//! What the parts of the designer do with the host: propose a change, and choose something.

use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{LiveRegion, Tx};

use super::words;
use super::{FormDesignerEvent, FormDesignerState, Held, Notice, Pending, Step};
use crate::model::base::{Id, ModelError};
use crate::model::form::{
    DesignChange, DesignField, DesignGroup, DesignKind, DesignNode, DesignOption, DesignPage,
    DesignPlace, DesignSection, FormDesign,
};
use crate::view::messages::{FormDesignerMessages, fill};

pub(super) type Answers<S> = Rc<dyn Fn(&S) -> &BTreeMap<Id, usize>>;
pub(super) type Emit<S> = Rc<dyn Fn(&mut S, FormDesignerEvent, &mut Tx)>;

/// Finds the parts of the designer in the host.
pub(super) struct Link<S> {
    pub(super) get: Rc<dyn Fn(&S) -> &FormDesignerState>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut FormDesignerState>,
    pub(super) design: Rc<dyn Fn(&S) -> &FormDesign>,
    pub(super) answers: Option<Answers<S>>,
    pub(super) emit: Option<Emit<S>>,
    pub(super) texts: Rc<FormDesignerMessages>,
    /// Whether a finger does it, for which a focused text field opens a keyboard.
    pub(super) touch: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            design: Rc::clone(&self.design),
            answers: self.answers.clone(),
            emit: self.emit.clone(),
            texts: Rc::clone(&self.texts),
            touch: self.touch,
        }
    }
}

/// What follows once a change was proposed.
#[derive(Clone, Debug, Default)]
pub(super) struct After {
    /// What is chosen then, if that changes.
    pub(super) choose: Option<Option<Id>>,
    /// The element that gets the focus.
    pub(super) focus: Option<String>,
    /// What a screen reader says.
    pub(super) said: Option<String>,
}

/// What became of a proposal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Proposed {
    /// The host has it.
    Sent,
    /// The user is asked first.
    Asked,
    /// It is not possible.
    Refused,
}

/// The key of the element that stands for a page, section, group or field.
pub(super) fn handle(key: &str, id: &Id) -> String {
    format!("{key}/part/{}", id.key_part())
}

/// Every page, section, group and field in order.
fn reading_order(design: &FormDesign) -> Vec<Id> {
    let mut all = Vec::new();
    for page in design.pages() {
        all.push(page.id.clone());
        for section in &page.sections {
            all.push(section.id.clone());
            for part in &section.parts {
                all.push(part.id().clone());
                if let crate::model::form::DesignPart::Group(group) = part {
                    all.extend(group.fields.iter().map(|field| field.id.clone()));
                }
            }
        }
    }
    all
}

impl<S: 'static> Link<S> {
    pub(super) fn send(&self, s: &mut S, event: FormDesignerEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Forgets a question about a design that is no longer there.
    fn forget_void(&self, s: &mut S) {
        let asked = (self.get)(s).pending.as_ref();
        if asked.is_some_and(|pending| !(self.design)(s).is_unchanged(&pending.of)) {
            (self.get_mut)(s).pending = None;
        }
    }

    /// Proposes a change, or asks the user first where it costs answers.
    pub(super) fn propose(
        &self,
        s: &mut S,
        change: DesignChange,
        joins: bool,
        after: After,
        tx: &mut Tx,
    ) -> Proposed {
        self.forget_void(s);
        let design = (self.design)(s);
        let mut next = design.clone();
        if let Err(error) = next.apply(change.clone()) {
            let notice = match error {
                ModelError::LimitExceeded { limit: "form_rows" } => Notice::Rows,
                ModelError::LimitExceeded { .. } => Notice::Full,
                // The host has another design by now.
                _ => return Proposed::Refused,
            };
            let state = (self.get_mut)(s);
            (state.notice, state.menu) = (Some(notice), None);
            return Proposed::Refused;
        }
        let affected = match &self.answers {
            Some(answers) => design.answered(&change, answers(s)),
            None => Vec::new(),
        };
        // After a step of someone else the next letter is a step of its own.
        let joins = joins && (self.get)(s).left.as_ref() == Some(design);
        let asks = affected.iter().any(|field| field.harm.loses_answers());
        let of = asks.then(|| design.clone());
        let state = (self.get_mut)(s);
        state.menu = None;
        if let Some(of) = of {
            state.pending = Some(Pending {
                of,
                step: Step {
                    change,
                    affected,
                    after,
                },
            });
            return Proposed::Asked;
        }
        state.left = Some(next);
        let step = Step {
            change,
            affected,
            after,
        };
        self.carry_out(s, step, joins, tx);
        Proposed::Sent
    }

    /// Hands a change to the host.
    pub(super) fn carry_out(&self, s: &mut S, step: Step, joins: bool, tx: &mut Tx) {
        let Step {
            change,
            affected,
            after,
        } = step;
        let state = (self.get_mut)(s);
        if let Some(chosen) = after.choose.clone() {
            state.choose(chosen);
        }
        let stricter = affected.iter().find(|field| !field.harm.loses_answers());
        state.notice = stricter.cloned().map(Notice::Stricter);
        if let Some(focus) = after.focus {
            tx.scroll_into_view(focus.clone());
            tx.focus_when_shown(focus, tx.by_keys());
        }
        if let Some(said) = after.said {
            tx.announce(said, LiveRegion::Polite);
        }
        let event = FormDesignerEvent::Changed {
            change,
            joins,
            affected,
        };
        self.send(s, event, tx);
        if let Some(chosen) = after.choose {
            self.send(s, FormDesignerEvent::Chosen(chosen), tx);
        }
    }

    /// Shows the settings of something.
    pub(super) fn choose(&self, s: &mut S, chosen: Option<Id>, tx: &mut Tx) {
        self.forget_void(s);
        let state = (self.get_mut)(s);
        state.menu = None;
        if state.chosen == chosen {
            return;
        }
        state.choose(chosen.clone());
        self.send(s, FormDesignerEvent::Chosen(chosen), tx);
    }

    /// Moves the focus to the one before or after it, as the arrow keys do.
    pub(super) fn walk(&self, s: &mut S, id: &Id, forward: bool, tx: &mut Tx) {
        let all = reading_order((self.design)(s));
        let at = all.iter().position(|other| other == id);
        let to = at.and_then(|at| {
            if forward {
                at.checked_add(1)
            } else {
                at.checked_sub(1)
            }
        });
        if let Some(to) = to.and_then(|to| all.get(to)) {
            let key = handle(&(self.get)(s).key, to);
            tx.scroll_into_view(key.clone());
            tx.focus(key, true);
        }
    }

    /// Moves something one place on, or back.
    pub(super) fn shift(&self, s: &mut S, id: &Id, forward: bool, tx: &mut Tx) {
        if let Some(to) = self.next(s, id, forward) {
            self.place(s, id.clone(), to, tx);
        }
    }

    /// The next place for something. A field with answers goes past groups, where it would lose them.
    pub(super) fn next(&self, s: &S, id: &Id, forward: bool) -> Option<DesignPlace> {
        let design = (self.design)(s);
        if self.is_answered(s, id) {
            return design.next_place_beside(id, forward);
        }
        design.next_place(id, forward)
    }

    /// Whether it is a field with answers.
    pub(super) fn is_answered(&self, s: &S, id: &Id) -> bool {
        let answers = self.answers.as_ref().and_then(|all| all(s).get(id));
        answers.is_some_and(|count| *count > 0) && (self.design)(s).field(id).is_some()
    }

    /// Moves a field into the nearest group, or out of its own.
    pub(super) fn cross(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        if let Some((to, _)) = (self.design)(s).across(id) {
            self.place(s, id.clone(), to, tx);
        }
    }

    /// Moves something to a place, in which it is not counted itself.
    fn place(&self, s: &mut S, id: Id, to: DesignPlace, tx: &mut Tx) {
        let design = (self.design)(s);
        let label = |id: &Id| words::title(design, id, &self.texts);
        let inside = to.inside.as_ref().map(label);
        let inside = inside.unwrap_or_else(|| design.title().to_owned());
        let said = fill(
            &self.texts.moved,
            &[
                ("label", &label(&id)),
                ("place", &(to.at + 1).to_string()),
                ("inside", &inside),
            ],
        );
        let after = After {
            choose: None,
            focus: Some(handle(&(self.get)(s).key, &id)),
            said: Some(said),
        };
        self.propose(s, DesignChange::Moved { id, to }, false, after, tx);
    }

    /// Takes something out. The focus goes to what stands before it.
    pub(super) fn remove(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let (design, state) = ((self.design)(s), (self.get)(s));
        let all = reading_order(design);
        let at = all.iter().position(|other| other == id).unwrap_or(0);
        let before = at.checked_sub(1).and_then(|at| all.get(at));
        let focus = before.map_or_else(|| state.key("add-page"), |id| handle(&state.key, id));
        let label = words::title(design, id, &self.texts);
        let mut without = design.clone();
        let _ = without.apply(DesignChange::Removed(id.clone()));
        let gone = |chosen: &Id| without.place_of(chosen).is_none();
        let after = After {
            choose: state.chosen.as_ref().filter(|id| gone(id)).map(|_| None),
            focus: Some(focus),
            said: Some(fill(&self.texts.removed, &[("label", &label)])),
        };
        self.propose(s, DesignChange::Removed(id.clone()), false, after, tx);
    }

    /// Puts a copy of a field or group behind it.
    pub(super) fn duplicate(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let design = (self.design)(s);
        let (Some(node), Some(mut to)) = (design.node(id), design.place_of(id)) else {
            return;
        };
        let node = node.copied(design);
        to.at += 1;
        self.add(s, node, to, tx);
    }

    /// Puts something new into the design, shows its settings and lets the user name it.
    fn add(&self, s: &mut S, node: DesignNode, to: DesignPlace, tx: &mut Tx) {
        // A field can come with the section or page that it needs.
        let id = match &node {
            DesignNode::Page(page) => {
                let sections = page.sections.first();
                let part = sections.and_then(|section| section.parts.first());
                part.map_or(&page.id, |part| part.id())
            }
            DesignNode::Section(section) => {
                let part = section.parts.first();
                part.map_or(&section.id, |part| part.id())
            }
            _ => node.id(),
        };
        let id = id.clone();
        let named = match &node {
            DesignNode::Page(_) => &self.texts.add_page,
            DesignNode::Section(_) => &self.texts.add_section_short,
            other => &other.label().to_owned(),
        };
        let key = &(self.get)(s).key;
        let focus = if self.touch {
            handle(key, &id)
        } else {
            format!("{key}/settings/field/label")
        };
        let after = After {
            choose: Some(Some(id)),
            focus: Some(focus),
            said: Some(fill(&self.texts.added, &[("label", named)])),
        };
        self.propose(s, DesignChange::Inserted { node, to }, false, after, tx);
    }

    /// Adds an empty page at the end.
    pub(super) fn add_page(&self, s: &mut S, tx: &mut Tx) {
        let design = (self.design)(s);
        let section = DesignSection::new(design.later_id("section", 1).to_string(), "", Vec::new());
        let page = DesignPage::new(design.new_id("page").to_string(), "", vec![section]);
        let to = DesignPlace::page(design.pages().len());
        self.add(s, DesignNode::Page(page), to, tx);
    }

    /// Adds an empty section at the end of a page.
    pub(super) fn add_section(&self, s: &mut S, page: &Id, tx: &mut Tx) {
        let design = (self.design)(s);
        let Some(page) = design.pages().iter().find(|other| other.id == *page) else {
            return;
        };
        let to = DesignPlace::inside(page.id.clone(), page.sections.len());
        let section = DesignSection::new(design.new_id("section").to_string(), "", Vec::new());
        self.add(s, DesignNode::Section(section), to, tx);
    }

    /// A new field of this kind, or a new group.
    fn new_part(&self, design: &FormDesign, kind: Option<&DesignKind>) -> DesignNode {
        let name = words::kind(&self.texts, kind);
        let Some(kind) = kind else {
            let id = design.new_id("group").to_string();
            let item = self.texts.item.clone();
            return DesignNode::Group(DesignGroup::new(id, name, item, Vec::new()));
        };
        let id = design.new_id("field").to_string();
        let mut field = DesignField::new(id, name, kind.clone());
        if kind.has_options() {
            field.options = first_options(&self.texts, design);
        }
        DesignNode::Field(field)
    }

    /// Adds a field or group after what is chosen, or at the end of the form.
    pub(super) fn append(&self, s: &mut S, kind: Option<&DesignKind>, tx: &mut Tx) {
        let design = (self.design)(s);
        let chosen = (self.get)(s).chosen.as_ref();
        let node = self.new_part(design, kind);
        let (node, to) = end_for(design, chosen, node);
        self.add(s, node, to, tx);
    }

    /// Puts down what the pointer carried, into a gap that is counted with it.
    pub(super) fn drop(&self, s: &mut S, held: &Held, mut to: DesignPlace, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        (state.held, state.aim) = (None, None);
        let design = (self.design)(s);
        match held {
            Held::New(kind) => {
                let node = self.new_part(design, kind.as_ref());
                self.add(s, node, to, tx);
            }
            Held::There(id) => {
                let Some(from) = design.place_of(id) else {
                    return;
                };
                if from.inside == to.inside && from.at < to.at {
                    to.at -= 1;
                }
                if from != to {
                    self.place(s, id.clone(), to, tx);
                }
            }
        }
    }
}

/// The options that a new field to choose from begins with.
pub(super) fn first_options(
    texts: &FormDesignerMessages,
    design: &FormDesign,
) -> Vec<DesignOption> {
    let option = |at: u64| {
        let label = fill(&texts.option, &[("place", &(at + 1).to_string())]);
        // The field itself has the next identity.
        DesignOption::new(design.later_id("option", at + 1).to_string(), label)
    };
    vec![option(0), option(1)]
}

/// Where a new field or group goes: behind what is chosen, into a chosen group, section or page, or
/// else to the end. It brings a section or page with it where there is none.
fn end_for(
    design: &FormDesign,
    chosen: Option<&Id>,
    node: DesignNode,
) -> (DesignNode, DesignPlace) {
    let is_field = matches!(node, DesignNode::Field(_));
    let behind = |id: &Id| {
        let mut place = design.place_of(id)?;
        place.at += 1;
        Some(place)
    };
    let in_page = |page: &DesignPage, node: DesignNode| match page.sections.last() {
        Some(section) => {
            let to = DesignPlace::inside(section.id.clone(), section.parts.len());
            (node, to)
        }
        None => {
            let to = DesignPlace::inside(page.id.clone(), 0);
            (DesignNode::Section(around(design, node)), to)
        }
    };
    let found = chosen.and_then(|id| Some((id, design.node(id)?)));
    match found {
        Some((id, DesignNode::Field(_))) => {
            let inside = design.place_of(id).and_then(|place| place.inside);
            let group = inside.filter(|id| matches!(design.node(id), Some(DesignNode::Group(_))));
            let after = match &group {
                // A group cannot stand in another one.
                Some(group) if !is_field => group,
                _ => id,
            };
            if let Some(to) = behind(after) {
                return (node, to);
            }
        }
        Some((id, DesignNode::Group(group))) => {
            if is_field {
                return (node, DesignPlace::inside(group.id, group.fields.len()));
            }
            if let Some(to) = behind(id) {
                return (node, to);
            }
        }
        Some((_, DesignNode::Section(section))) => {
            let to = DesignPlace::inside(section.id, section.parts.len());
            return (node, to);
        }
        Some((_, DesignNode::Page(page))) => return in_page(&page, node),
        None => {}
    }
    match design.pages().last() {
        Some(page) => in_page(page, node),
        None => {
            let section = around(design, node);
            let id = design.later_id("page", 8).to_string();
            let page = DesignPage::new(id, "", vec![section]);
            (DesignNode::Page(page), DesignPlace::page(0))
        }
    }
}

/// A section that holds only this.
fn around(design: &FormDesign, node: DesignNode) -> DesignSection {
    let part = match node {
        DesignNode::Field(field) => vec![field.into()],
        DesignNode::Group(group) => vec![group.into()],
        DesignNode::Page(_) | DesignNode::Section(_) => Vec::new(),
    };
    DesignSection::new(design.later_id("section", 9).to_string(), "", part)
}
