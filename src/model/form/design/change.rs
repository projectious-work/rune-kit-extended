//! What a user changes in a design, and what that means for answers that are there already.

use std::collections::BTreeMap;

use super::{
    DesignField, DesignGroup, DesignKind, DesignPage, DesignPart, DesignSection, FormDesign,
};
use crate::model::base::{Id, ModelError};
use crate::model::form::{Conditions, Number, TestGroup, TestPart};

/// A page, section, group or field with all that it holds.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DesignNode {
    /// A page.
    Page(DesignPage),
    /// A section.
    Section(DesignSection),
    /// A group.
    Group(DesignGroup),
    /// A field.
    Field(DesignField),
}

impl DesignNode {
    /// The identity.
    pub fn id(&self) -> &Id {
        match self {
            DesignNode::Page(page) => &page.id,
            DesignNode::Section(section) => &section.id,
            DesignNode::Group(group) => &group.id,
            DesignNode::Field(field) => &field.id,
        }
    }

    /// The name or heading.
    pub fn label(&self) -> &str {
        match self {
            DesignNode::Page(page) => &page.title,
            DesignNode::Section(section) => &section.title,
            DesignNode::Group(group) => &group.label,
            DesignNode::Field(field) => &field.label,
        }
    }

    /// The field, or all that it holds.
    fn fields(&self) -> Vec<&DesignField> {
        match self {
            DesignNode::Field(field) => vec![field],
            DesignNode::Group(group) => group.fields.iter().collect(),
            DesignNode::Section(section) => section.parts.iter().flat_map(|p| p.fields()).collect(),
            DesignNode::Page(page) => {
                let parts = page.sections.iter().flat_map(|section| &section.parts);
                parts.flat_map(|part| part.fields()).collect()
            }
        }
    }

    /// The same under new identities, each of which is free in the design. Conditions inside go on to
    /// name the fields that were copied with them.
    pub(crate) fn copied(mut self, design: &FormDesign) -> DesignNode {
        let mut next = design.next;
        let mut fresh = |id: &mut Id, stem: &str| {
            *id = Id::new(format!("{stem}-{next}"));
            next += 1;
        };
        match &mut self {
            DesignNode::Field(field) => fresh(&mut field.id, "field"),
            DesignNode::Group(group) => {
                fresh(&mut group.id, "group");
                let old: Vec<Id> = group.fields.iter().map(|field| field.id.clone()).collect();
                group
                    .fields
                    .iter_mut()
                    .for_each(|f| fresh(&mut f.id, "field"));
                let new: Vec<Id> = group.fields.iter().map(|field| field.id.clone()).collect();
                let names: Vec<(Id, Id)> = old.into_iter().zip(new).collect();
                for field in &mut group.fields {
                    let mut root = std::mem::take(&mut field.shown_if).into_root();
                    rename(&mut root, &names);
                    // Only names changed, so the conditions are as good as before.
                    field.shown_if = Conditions::new(root).unwrap_or_default();
                }
            }
            // Only fields and groups are copied.
            DesignNode::Page(_) | DesignNode::Section(_) => {}
        }
        self
    }
}

/// Gives the fields that conditions name their new identities.
fn rename(group: &mut TestGroup, names: &[(Id, Id)]) {
    for part in &mut group.parts {
        match part {
            TestPart::Group(group) => rename(group, names),
            TestPart::Test(test) => {
                if let Some((_, new)) = names.iter().find(|(old, _)| *old == test.field) {
                    test.field = new.clone();
                }
            }
        }
    }
}

impl From<DesignPart> for DesignNode {
    fn from(part: DesignPart) -> DesignNode {
        match part {
            DesignPart::Field(field) => DesignNode::Field(field),
            DesignPart::Group(group) => DesignNode::Group(group),
        }
    }
}

/// A place in a design.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DesignPlace {
    /// The page, section or group that it is in; `None` is the design itself, which holds pages.
    pub inside: Option<Id>,
    /// How many stand before it. What moves within one list is not counted.
    pub at: usize,
}

impl DesignPlace {
    /// A place among the sections of a page, the parts of a section or the fields of a group.
    pub fn inside(id: Id, at: usize) -> DesignPlace {
        DesignPlace {
            inside: Some(id),
            at,
        }
    }

    /// A place among the pages.
    pub fn page(at: usize) -> DesignPlace {
        DesignPlace { inside: None, at }
    }
}

/// One step of the user.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DesignChange {
    /// Gave the form another name.
    Titled(String),
    /// Put something new into the design.
    Inserted {
        /// What.
        node: DesignNode,
        /// Where.
        to: DesignPlace,
    },
    /// Took something out, with all that it holds.
    Removed(Id),
    /// Moved something.
    Moved {
        /// What.
        id: Id,
        /// Where to.
        to: DesignPlace,
    },
    /// Changed the settings of a page, section, group or field. The node takes the place of the one
    /// with its identity, with all that it holds.
    Edited(DesignNode),
}

/// What a change does to answers that are there already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnswerHarm {
    /// The field goes, and its answers belong to nothing any more.
    Removed,
    /// The field takes another kind of value, which the answers are not.
    OtherKind,
    /// Answers may name these options, which go.
    OptionsGone(Vec<String>),
    /// The field goes into a group or out of one, where its answers are stored in another way.
    Regrouped,
    /// Answers may break the new limits, or be missing where one is needed now.
    Stricter,
}

impl AnswerHarm {
    /// Whether answers lose their meaning, not only break a new rule.
    pub fn loses_answers(&self) -> bool {
        !matches!(self, AnswerHarm::Stricter)
    }
}

/// A field with answers that a change touches.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnsweredField {
    /// The field.
    pub field: Id,
    /// Its name before the change.
    pub label: String,
    /// How many answers it has.
    pub answers: usize,
    /// What happens to them.
    pub harm: AnswerHarm,
}

/// The places after this one, or those before it from the nearest on.
fn step(
    all: &[DesignPlace],
    at: usize,
    forward: bool,
) -> Box<dyn Iterator<Item = &DesignPlace> + '_> {
    if forward {
        Box::new(all.iter().skip(at + 1))
    } else {
        Box::new(all.iter().take(at).rev())
    }
}

fn unknown(id: &Id) -> ModelError {
    ModelError::UnknownId { id: id.clone() }
}

/// Puts an entry into a list, or refuses a place beyond its end.
fn put<T>(list: &mut Vec<T>, at: usize, entry: T) -> Result<(), ModelError> {
    if at > list.len() {
        return Err(ModelError::OutOfOrder { index: at });
    }
    list.insert(at, entry);
    Ok(())
}

impl FormDesign {
    /// Makes a change and gives the one that undoes it. The host keeps that for its undo, and does
    /// the same with it for redo.
    ///
    /// # Errors
    ///
    /// `unknown_id` if something is not there or cannot hold what it is given, `out_of_order` if a
    /// place is beyond the end of its list, `duplicate_id` and `limit_exceeded` as for
    /// [`FormDesign::new`]. Nothing changes then.
    pub fn apply(&mut self, change: DesignChange) -> Result<DesignChange, ModelError> {
        let mut next = self.clone();
        let undo = next.carry_out(change)?;
        next.validate()?;
        next.count_on();
        next.changes = next.changes.wrapping_add(1);
        *self = next;
        Ok(undo)
    }

    fn carry_out(&mut self, change: DesignChange) -> Result<DesignChange, ModelError> {
        Ok(match change {
            DesignChange::Titled(title) => {
                DesignChange::Titled(std::mem::replace(&mut self.title, title))
            }
            DesignChange::Inserted { node, to } => {
                let id = node.id().clone();
                self.insert(node, &to)?;
                DesignChange::Removed(id)
            }
            DesignChange::Removed(id) => {
                let (node, to) = self.take(&id).ok_or_else(|| unknown(&id))?;
                DesignChange::Inserted { node, to }
            }
            DesignChange::Moved { id, to } => {
                let (node, from) = self.take(&id).ok_or_else(|| unknown(&id))?;
                self.insert(node, &to)?;
                DesignChange::Moved { id, to: from }
            }
            DesignChange::Edited(mut node) => {
                let id = node.id().clone();
                let (before, at) = self.take(&id).ok_or_else(|| unknown(&id))?;
                let same = std::mem::discriminant(&before) == std::mem::discriminant(&node);
                if !same {
                    return Err(unknown(&id));
                }
                node.replace_from(&before);
                self.insert(node, &at)?;
                DesignChange::Edited(before)
            }
        })
    }

    fn insert(&mut self, node: DesignNode, to: &DesignPlace) -> Result<(), ModelError> {
        let Some(inside) = &to.inside else {
            return match node {
                DesignNode::Page(page) => put(&mut self.pages, to.at, page),
                other => Err(unknown(other.id())),
            };
        };
        if let Some(page) = self.pages.iter_mut().find(|page| page.id == *inside) {
            return match node {
                DesignNode::Section(section) => put(&mut page.sections, to.at, section),
                _ => Err(unknown(inside)),
            };
        }
        for section in self.pages.iter_mut().flat_map(|page| &mut page.sections) {
            if section.id == *inside {
                return match node {
                    DesignNode::Field(field) => put(&mut section.parts, to.at, field.into()),
                    DesignNode::Group(group) => put(&mut section.parts, to.at, group.into()),
                    _ => Err(unknown(inside)),
                };
            }
            for part in &mut section.parts {
                if let DesignPart::Group(group) = part
                    && group.id == *inside
                {
                    return match node {
                        DesignNode::Field(field) => put(&mut group.fields, to.at, field),
                        // A row has fields, not further groups.
                        _ => Err(unknown(inside)),
                    };
                }
            }
        }
        Err(unknown(inside))
    }

    /// Takes something out and says where it stood.
    fn take(&mut self, id: &Id) -> Option<(DesignNode, DesignPlace)> {
        if let Some(at) = self.pages.iter().position(|page| page.id == *id) {
            let page = self.pages.remove(at);
            return Some((DesignNode::Page(page), DesignPlace::page(at)));
        }
        for page in &mut self.pages {
            if let Some(at) = page.sections.iter().position(|s| s.id == *id) {
                let place = DesignPlace::inside(page.id.clone(), at);
                return Some((DesignNode::Section(page.sections.remove(at)), place));
            }
            for section in &mut page.sections {
                if let Some(at) = section.parts.iter().position(|part| part.id() == id) {
                    let place = DesignPlace::inside(section.id.clone(), at);
                    return Some((section.parts.remove(at).into(), place));
                }
                for part in &mut section.parts {
                    let DesignPart::Group(group) = part else {
                        continue;
                    };
                    if let Some(at) = group.fields.iter().position(|f| f.id == *id) {
                        let place = DesignPlace::inside(group.id.clone(), at);
                        return Some((DesignNode::Field(group.fields.remove(at)), place));
                    }
                }
            }
        }
        None
    }

    /// Where something stands.
    pub fn place_of(&self, id: &Id) -> Option<DesignPlace> {
        if let Some(at) = self.pages.iter().position(|page| page.id == *id) {
            return Some(DesignPlace::page(at));
        }
        for page in &self.pages {
            if let Some(at) = page.sections.iter().position(|s| s.id == *id) {
                return Some(DesignPlace::inside(page.id.clone(), at));
            }
        }
        for section in self.sections() {
            if let Some(at) = section.parts.iter().position(|part| part.id() == id) {
                return Some(DesignPlace::inside(section.id.clone(), at));
            }
        }
        self.parts().find_map(|part| match part {
            DesignPart::Group(group) => {
                let at = group.fields.iter().position(|field| field.id == *id)?;
                Some(DesignPlace::inside(group.id.clone(), at))
            }
            DesignPart::Field(_) => None,
        })
    }

    /// The next place for something in reading order, toward the end or the start, as the keys that
    /// move it go: a field also goes into a group, out of it, and to the next section or page. `None`
    /// at the end.
    pub fn next_place(&self, id: &Id, forward: bool) -> Option<DesignPlace> {
        let (all, at) = self.places(id)?;
        step(&all, at, forward).next().cloned()
    }

    /// The same without a way into a group or out of one, where a field would lose its answers.
    pub(crate) fn next_place_beside(&self, id: &Id, forward: bool) -> Option<DesignPlace> {
        let (all, at) = self.places(id)?;
        let home = self.in_group(all.get(at)?);
        let mut steps = step(&all, at, forward);
        steps
            .find(|place| match home {
                Some(group) => self.in_group(place) == Some(group),
                None => self.in_group(place).is_none(),
            })
            .cloned()
    }

    /// The nearest place in a group for a field outside, and the nearest outside for one in a group:
    /// first those after it. The group is the one that it goes into.
    pub(crate) fn across(&self, id: &Id) -> Option<(DesignPlace, Option<&DesignGroup>)> {
        let (all, at) = self.places(id)?;
        let inside = self.in_group(all.get(at)?).is_some();
        let mut steps = step(&all, at, true).chain(step(&all, at, false));
        let to = steps.find(|place| self.in_group(place).is_some() != inside)?;
        Some((to.clone(), self.in_group(to)))
    }

    /// The group that a place is in.
    fn in_group(&self, place: &DesignPlace) -> Option<&DesignGroup> {
        let inside = place.inside.as_ref()?;
        self.parts().find_map(|part| match part {
            DesignPart::Group(group) if group.id == *inside => Some(group),
            _ => None,
        })
    }

    /// All places for something of this kind, in order, and which of them it has.
    fn places(&self, id: &Id) -> Option<(Vec<DesignPlace>, usize)> {
        let mut without = self.clone();
        let (node, now) = without.take(id)?;
        let mut all = Vec::new();
        let places = |inside: Option<&Id>, count: usize, all: &mut Vec<DesignPlace>| {
            all.extend((0..=count).map(|at| DesignPlace {
                inside: inside.cloned(),
                at,
            }));
        };
        match node {
            DesignNode::Page(_) => places(None, without.pages.len(), &mut all),
            DesignNode::Section(_) => {
                for page in &without.pages {
                    places(Some(&page.id), page.sections.len(), &mut all);
                }
            }
            DesignNode::Group(_) => {
                for section in without.sections() {
                    places(Some(&section.id), section.parts.len(), &mut all);
                }
            }
            DesignNode::Field(_) => {
                for section in without.sections() {
                    for (at, part) in section.parts.iter().enumerate() {
                        all.push(DesignPlace::inside(section.id.clone(), at));
                        if let DesignPart::Group(group) = part {
                            places(Some(&group.id), group.fields.len(), &mut all);
                        }
                    }
                    let end = section.parts.len();
                    all.push(DesignPlace::inside(section.id.clone(), end));
                }
            }
        }
        let at = all.iter().position(|place| *place == now)?;
        Some((all, at))
    }

    /// The group that a field is in.
    fn group_of(&self, id: &Id) -> Option<&DesignGroup> {
        self.parts().find_map(|part| match part {
            DesignPart::Group(group) => group
                .fields
                .iter()
                .any(|field| field.id == *id)
                .then_some(group),
            DesignPart::Field(_) => None,
        })
    }

    /// What a change would do to answers that are there already. `answers` says how many each field
    /// has; fields without answers can be left out.
    pub fn answered(
        &self,
        change: &DesignChange,
        answers: &BTreeMap<Id, usize>,
    ) -> Vec<AnsweredField> {
        let count = |id: &Id| answers.get(id).copied().filter(|count| *count > 0);
        let touched = |field: &DesignField, harm: Option<AnswerHarm>| {
            Some(AnsweredField {
                field: field.id.clone(),
                label: field.label.clone(),
                answers: count(&field.id)?,
                harm: harm?,
            })
        };
        let all_of = |id: &Id| -> Vec<AnsweredField> {
            let node = self.node(id);
            let fields = node.iter().flat_map(DesignNode::fields);
            let gone = |field| touched(field, Some(AnswerHarm::Removed));
            fields.filter_map(gone).collect()
        };
        match change {
            DesignChange::Titled(_) | DesignChange::Inserted { .. } => Vec::new(),
            DesignChange::Removed(id) => all_of(id),
            DesignChange::Moved { id, to } => {
                let Some(field) = self.field(id) else {
                    return Vec::new();
                };
                let before = self.group_of(id).map(|group| &group.id);
                let is_group = |id: &&Id| matches!(self.node(id), Some(DesignNode::Group(_)));
                let after = to.inside.as_ref().filter(is_group);
                let harm = (before != after).then_some(AnswerHarm::Regrouped);
                touched(field, harm).into_iter().collect()
            }
            DesignChange::Edited(node) => {
                let now = node.fields();
                let before = self.node(node.id());
                let before = before.iter().flat_map(DesignNode::fields);
                let harmed = before.filter_map(|field| {
                    let now = now.iter().find(|other| other.id == field.id);
                    touched(
                        field,
                        now.map_or(Some(AnswerHarm::Removed), |now| harm(field, now)),
                    )
                });
                harmed.collect()
            }
        }
    }
}

/// What the new settings of a field do to its answers.
fn harm(before: &DesignField, now: &DesignField) -> Option<AnswerHarm> {
    if !now.kind.reads(&before.kind) {
        return Some(AnswerHarm::OtherKind);
    }
    if now.kind.has_options() {
        let gone = before.options.iter();
        let gone = gone.filter(|old| !now.options.iter().any(|new| new.id == old.id));
        let gone: Vec<String> = gone.map(|old| old.label.clone()).collect();
        if !gone.is_empty() {
            return Some(AnswerHarm::OptionsGone(gone));
        }
    }
    let other_rules = now.kind != before.kind
        && !matches!(now.kind, DesignKind::Text | DesignKind::Lines)
        && !now.kind.has_options();
    let stricter = (now.required && !before.required)
        || other_rules
        || narrower(now, &before.least, &now.least, false)
        || narrower(now, &before.most, &now.most, true);
    stricter.then_some(AnswerHarm::Stricter)
}

/// Whether the new limit refuses values that the old one allowed.
fn narrower(field: &DesignField, before: &str, now: &str, upper: bool) -> bool {
    if now.is_empty() || now == before {
        return false;
    }
    if before.is_empty() {
        return true;
    }
    match (
        field.kind.clone(),
        Number::parse(before),
        Number::parse(now),
    ) {
        // Days compare like their texts.
        (DesignKind::Date, ..) => (now < before) == upper,
        (_, Some(before), Some(now)) => before != now && (now < before) == upper,
        _ => true,
    }
}
