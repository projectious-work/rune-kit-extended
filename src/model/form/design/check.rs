//! What is wrong with a design, and the form that it describes.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    DESIGN_BYTES, DESIGN_OPTIONS, DESIGN_PAGES, DESIGN_PARTS, DESIGN_SECTIONS, DESIGN_TEXT,
    DesignField, DesignGroup, DesignKind, DesignPart, FormDesign, Rest,
};
use crate::model::base::{Id, ModelError};
use crate::model::form::spec::is_day;
use crate::model::form::{
    ChoiceOption, Condition, Conditions, Fact, FactAnswer, FactField, FactKind, FieldKind,
    FieldSpec, FieldValue, FormLayout, FormPage, FormPart, FormSection, FormState, GroupSpec,
    Number, ROW_LIMIT, Rule, Values,
};

/// Why a part of a design does not work as the user meant it. The form still works without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DesignFault {
    /// It has no name.
    NoLabel,
    /// There is nothing to choose.
    NoOptions,
    /// An option has no name.
    EmptyOption,
    /// Two options have one name.
    SameOption,
    /// A limit is no number or day. It has no effect.
    LimitUnread,
    /// The least is above the greatest, so no answer is right.
    LimitsCrossed,
    /// The field starts with a value that it does not accept.
    StartRefused,
    /// A condition is not complete, names a field that is not before this one, or is of a newer
    /// release.
    Condition,
    /// A setting is of a newer release and has no effect here. It is kept until the user sets another.
    NewerSetting,
    /// This release does not know the kind. The form leaves the field out.
    OtherKind,
    /// A group has no fields.
    EmptyGroup,
}

/// A fault at a part of a design.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DesignProblem {
    /// The field or group.
    pub at: Id,
    /// What is wrong.
    pub fault: DesignFault,
}

/// The number of characters that a limit says.
fn length(limit: &str) -> Option<usize> {
    limit.trim().parse().ok()
}

fn number(limit: &str) -> Option<Number> {
    Number::parse(limit)
}

fn day(limit: &str) -> Option<&str> {
    is_day(limit).then_some(limit)
}

impl DesignKind {
    /// Whether a day can be read as a limit of a date, and a number as that of any other kind.
    pub(crate) fn can_read(&self, limit: &str) -> bool {
        match self {
            DesignKind::Date => is_day(limit),
            _ => number(limit).is_some(),
        }
    }
}

impl DesignField {
    /// Whether the limits are empty or can be read, and whether they leave any value.
    fn limit_fault(&self) -> Option<DesignFault> {
        if !self.kind.has_limits() {
            return None;
        }
        let [least, most] = [&self.least, &self.most];
        let (read, crossed): (fn(&str) -> bool, bool) = match self.kind {
            DesignKind::Number => (
                |limit| number(limit).is_some(),
                matches!((number(least), number(most)), (Some(a), Some(b)) if a > b),
            ),
            DesignKind::Date => (
                |limit| is_day(limit),
                matches!((day(least), day(most)), (Some(a), Some(b)) if a > b),
            ),
            _ => (
                |limit| length(limit).is_some(),
                matches!((length(least), length(most)), (Some(a), Some(b)) if a > b),
            ),
        };
        if [least, most].into_iter().any(|l| !l.is_empty() && !read(l)) {
            return Some(DesignFault::LimitUnread);
        }
        crossed.then_some(DesignFault::LimitsCrossed)
    }

    /// The field of the form; `None` for a kind that this release does not know.
    pub fn spec(&self) -> Option<FieldSpec> {
        let kind = match &self.kind {
            DesignKind::Text | DesignKind::Email => FieldKind::Text,
            DesignKind::Lines => FieldKind::Lines,
            DesignKind::Number => FieldKind::Number,
            DesignKind::Date => FieldKind::Date,
            DesignKind::Flag => FieldKind::Flag,
            DesignKind::Choice => FieldKind::Choice(self.choices()),
            DesignKind::List => FieldKind::List(self.choices()),
            DesignKind::Other(_) => return None,
        };
        let mut spec = FieldSpec::new(self.id.as_str(), self.label.clone(), kind);
        if self.required {
            spec = spec.rule(Rule::Required);
        }
        match self.kind {
            DesignKind::Text | DesignKind::Lines => {
                spec.rules.extend(length(&self.least).map(Rule::MinLength));
                spec.rules.extend(length(&self.most).map(Rule::MaxLength));
            }
            DesignKind::Email => spec.rules.push(Rule::Email),
            DesignKind::Number => {
                let (least, most) = (number(&self.least), number(&self.most));
                if least.is_some() || most.is_some() {
                    spec.rules.push(Rule::Range(least, most));
                }
            }
            DesignKind::Date => {
                let limit = |limit| day(limit).map(str::to_owned);
                let (first, last) = (limit(&self.least), limit(&self.most));
                if first.is_some() || last.is_some() {
                    spec.rules.push(Rule::Days(first, last));
                }
            }
            _ => {}
        }
        if !self.help.is_empty() {
            spec = spec.help(self.help.clone());
        }
        spec.start = self.start.clone();
        Some(spec)
    }

    /// Whether the value that the field starts with is one that it accepts.
    fn starts_well(&self) -> bool {
        let (Some(start), Some(spec)) = (&self.start, self.spec()) else {
            return true;
        };
        let values = Values::of(&[]);
        spec.kind.takes(start)
            && (start.is_empty()
                || (spec.kind.check(start).is_none()
                    && spec.rules.iter().all(|r| r.check(start, &values).is_none())))
    }

    /// The field as conditions see it.
    fn fact(&self) -> Option<FactField> {
        let kind = match self.kind {
            DesignKind::Text | DesignKind::Email => FactKind::Text,
            DesignKind::Lines => FactKind::Lines,
            DesignKind::Number => FactKind::Number,
            DesignKind::Date => FactKind::Day,
            DesignKind::Flag => FactKind::Flag,
            DesignKind::Choice | DesignKind::List => FactKind::Choice(self.choices()),
            DesignKind::Other(_) => return None,
        };
        Some(FactField::new(self.id.as_str(), self.label.clone(), kind))
    }

    /// The field as the tests of one condition see it, with no more than the options that they name.
    fn fact_of(&self, named: &BTreeSet<&Id>) -> Option<FactField> {
        if !self.kind.has_options() {
            return self.fact();
        }
        let options = self.options.iter().filter(|o| named.contains(&o.id));
        let options = options.map(|o| ChoiceOption {
            id: o.id.clone(),
            label: String::new(),
        });
        let kind = FactKind::Choice(options.collect());
        Some(FactField::new(self.id.as_str(), "", kind))
    }

    fn faults(&self) -> Vec<DesignFault> {
        let mut out = Vec::new();
        if let DesignKind::Other(_) = self.kind {
            return vec![DesignFault::OtherKind];
        }
        if self.label.trim().is_empty() {
            out.push(DesignFault::NoLabel);
        }
        if self.kind.has_options() {
            let names = || self.options.iter().map(|option| option.label.trim());
            if self.options.is_empty() {
                out.push(DesignFault::NoOptions);
            }
            if names().any(str::is_empty) {
                out.push(DesignFault::EmptyOption);
            }
            let mut seen = BTreeSet::new();
            if names().any(|name| !name.is_empty() && !seen.insert(name)) {
                out.push(DesignFault::SameOption);
            }
        }
        if self.rest.has_setting() {
            out.push(DesignFault::NewerSetting);
        }
        let limit = self.limit_fault();
        out.extend(limit);
        if limit.is_none() && !self.starts_well() {
            out.push(DesignFault::StartRefused);
        }
        out
    }
}

/// Turns a condition of the design into one of the form. `all` are the fields of the design.
fn condition(conditions: &Conditions, all: &BTreeMap<&Id, &DesignField>) -> Option<Condition> {
    if conditions.is_empty() {
        return None;
    }
    let mut named: BTreeMap<&Id, BTreeSet<&Id>> = BTreeMap::new();
    for test in conditions.root().tests() {
        let options = named.entry(&test.field).or_default();
        if let Some(Fact::Choice(option)) = &test.value {
            options.insert(option);
        }
    }
    let facts = named.into_iter();
    let facts: Vec<FactField> = facts
        .filter_map(|(id, options)| all.get(id)?.fact_of(&options))
        .collect();
    let conditions = conditions.clone();
    Some(Condition::custom("design", move |values| {
        conditions.holds(&facts, |id| answer(id, &facts, values))
    }))
}

fn answer(id: &Id, facts: &[FactField], values: &Values<'_>) -> FactAnswer {
    let kind = facts.iter().find(|fact| fact.id == *id).map(|f| &f.kind);
    let Some(value) = values.get(id.as_str()) else {
        return FactAnswer::Unknown;
    };
    let fact = match (value, kind) {
        (FieldValue::Flag(set), _) => return FactAnswer::Value(Fact::Flag(*set)),
        (value, _) if value.is_empty() => None,
        (FieldValue::Choice(choice), _) => choice.clone().map(Fact::Choice),
        (FieldValue::Text(text), Some(FactKind::Number)) => Number::parse(text).map(Fact::Number),
        (FieldValue::Text(text), Some(FactKind::Day)) => {
            is_day(text).then(|| Fact::Day(text.clone()))
        }
        (FieldValue::Text(text), _) => Some(Fact::Text(text.clone())),
    };
    // Half a date or number is no answer yet.
    fact.map_or(FactAnswer::Empty, FactAnswer::Value)
}

impl FormDesign {
    /// Checks the identities and the size.
    pub(super) fn validate(&self) -> Result<(), ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if self.pages.len() > DESIGN_PAGES {
            return limit("design_pages");
        }
        if self.sections().count() > DESIGN_SECTIONS {
            return limit("design_sections");
        }
        let groups = self.parts().filter(|p| matches!(p, DesignPart::Group(_)));
        if self.fields().count() + groups.count() > DESIGN_PARTS {
            return limit("design_parts");
        }
        let mut seen = BTreeSet::new();
        for id in self.ids() {
            if !seen.insert(id) || id.as_str().contains('/') {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
        }
        let long = |text: &str| text.chars().nth(DESIGN_TEXT).is_some();
        let titles = self.pages.iter().map(|page| &page.title);
        let titles = titles.chain(self.sections().map(|section| &section.title));
        let mut names = titles.chain(std::iter::once(&self.title));
        if names.any(|name| long(name)) || seen.iter().any(|id| long(id.as_str())) {
            return limit("design_text");
        }
        for part in self.parts() {
            if let DesignPart::Group(group) = part {
                if group.max > ROW_LIMIT || group.min > group.max {
                    return limit("form_rows");
                }
                if long(&group.label) || long(&group.item) {
                    return limit("design_text");
                }
            }
        }
        self.fields().try_for_each(|field| {
            if field.options.len() > DESIGN_OPTIONS {
                return limit("design_options");
            }
            let mut options = BTreeSet::new();
            if let Some(twice) = field.options.iter().find(|o| !options.insert(&o.id)) {
                return Err(ModelError::DuplicateId {
                    id: twice.id.clone(),
                });
            }
            let start = match &field.start {
                Some(FieldValue::Text(text)) => text.as_str(),
                _ => "",
            };
            let own = [&field.label, &field.help, &field.least, &field.most];
            let mut own = own.into_iter().map(String::as_str).chain([start]);
            let mut names = field.options.iter();
            if own.any(long) || names.any(|o| long(&o.label) || long(o.id.as_str())) {
                return limit("design_text");
            }
            Ok(())
        })?;
        // What is made here has to be readable again.
        if self.to_json().len() > DESIGN_BYTES {
            return limit("design_bytes");
        }
        Ok(())
    }

    /// The fields that the condition of this field or group may name: those before it, and in a row
    /// those before it in that row too. A field of another group has no single value.
    pub fn facts_for(&self, id: &Id) -> Vec<FactField> {
        let mut out = Vec::new();
        for part in self.parts() {
            if part.id() == id {
                break;
            }
            match part {
                DesignPart::Field(field) => out.extend(field.fact()),
                DesignPart::Group(group) => {
                    if let Some(at) = group.fields.iter().position(|f| f.id == *id) {
                        out.extend(group.fields[..at].iter().filter_map(DesignField::fact));
                        break;
                    }
                }
            }
        }
        out
    }

    /// What is wrong, in the order of the parts.
    pub fn problems(&self) -> Vec<DesignProblem> {
        let mut out = Vec::new();
        let mut before: Vec<FactField> = Vec::new();
        for part in self.parts() {
            let mut add = |at: &Id, faults: Vec<DesignFault>| {
                out.extend(faults.into_iter().map(|fault| DesignProblem {
                    at: at.clone(),
                    fault,
                }));
            };
            let wrong = |conditions: &Conditions, rest: &Rest, facts: &[FactField]| {
                let wrong = if conditions.is_empty() {
                    rest.has_condition()
                } else {
                    !conditions.problems(facts).is_empty()
                };
                wrong.then_some(DesignFault::Condition)
            };
            match part {
                DesignPart::Field(field) => {
                    let mut faults = field.faults();
                    faults.extend(wrong(&field.shown_if, &field.rest, &before));
                    add(&field.id, faults);
                    before.extend(field.fact());
                }
                DesignPart::Group(group) => {
                    add(
                        &group.id,
                        group_faults(group, wrong(&group.shown_if, &group.rest, &before)),
                    );
                    let outside = before.len();
                    for field in &group.fields {
                        let mut faults = field.faults();
                        faults.extend(wrong(&field.shown_if, &field.rest, &before));
                        add(&field.id, faults);
                        before.extend(field.fact());
                    }
                    before.truncate(outside);
                }
            }
        }
        out
    }

    /// The parts of the form, without those of an unknown kind.
    pub fn form_parts(&self) -> Vec<FormPart> {
        let all: BTreeMap<&Id, &DesignField> = self.fields().map(|f| (&f.id, f)).collect();
        let spec = |field: &DesignField| {
            let mut spec = field.spec()?;
            spec.condition = condition(&field.shown_if, &all);
            Some(spec)
        };
        let parts = self.parts().filter_map(|part| match part {
            DesignPart::Field(field) => spec(field).map(FormPart::Field),
            DesignPart::Group(group) => {
                let fields = group.fields.iter().filter_map(spec).collect();
                let id = group.id.as_str();
                let item = if group.item.trim().is_empty() {
                    &group.label
                } else {
                    &group.item
                };
                let mut out = GroupSpec::new(id, group.label.clone(), item.clone(), fields)
                    .rows(group.min, group.max);
                out.condition = condition(&group.shown_if, &all);
                Some(FormPart::Group(out))
            }
        });
        parts.collect()
    }

    /// The form with the values that its fields start with.
    ///
    /// # Errors
    ///
    /// Those of [`FormState::with_parts`]; a design that could be made or read has none of them.
    pub fn form_state(&self) -> Result<FormState, ModelError> {
        FormState::with_parts(self.form_parts())
    }

    /// The pages and sections of the form.
    pub fn layout(&self) -> FormLayout {
        let pages = self.pages.iter().map(|page| {
            let sections = page.sections.iter().map(|section| {
                let parts = section.parts.iter().map(|part| part.id().clone()).collect();
                let out = FormSection::new(section.title.clone(), parts);
                if !section.two_columns {
                    return out;
                }
                let wide = section.parts.iter().filter_map(|part| match part {
                    DesignPart::Field(field) if field.wide => Some(field.id.clone()),
                    _ => None,
                });
                out.two_columns(wide.collect())
            });
            FormPage::new(page.title.clone(), sections.collect())
        });
        FormLayout::new(pages.collect())
    }
}

fn group_faults(group: &DesignGroup, condition: Option<DesignFault>) -> Vec<DesignFault> {
    let unnamed = group
        .label
        .trim()
        .is_empty()
        .then_some(DesignFault::NoLabel);
    let empty = group.fields.is_empty().then_some(DesignFault::EmptyGroup);
    let newer = group
        .rest
        .has_setting()
        .then_some(DesignFault::NewerSetting);
    unnamed
        .into_iter()
        .chain(empty)
        .chain(newer)
        .chain(condition)
        .collect()
}
