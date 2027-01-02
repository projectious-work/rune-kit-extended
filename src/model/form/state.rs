//! The state of a form and what happens to it.

use super::group::{FormPart, GroupState, validate};
use super::spec::{FieldError, FieldSpec, FieldValue, Values};
use crate::model::base::{Applied, Id, ModelError, RequestId};

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormEvent {
    /// Typed or chose a value.
    Changed(Id, FieldValue),
    /// Left a text field.
    Left(Id),
    /// Asked to submit.
    Submit,
    /// Asked for a new row at the end of this group.
    RowAdded(Id),
    /// Asked to remove a row of a group.
    RowRemoved {
        /// The group.
        group: Id,
        /// The number of the row.
        row: u64,
    },
    /// Asked to move a row of a group.
    RowMoved {
        /// The group.
        group: Id,
        /// The number of the row.
        row: u64,
        /// How many places toward the end; negative toward the start.
        by: isize,
    },
}

/// What the host has to do after a call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormOutput {
    /// Check this value and call [`FormState::answer`].
    CheckNeeded {
        /// The identity of the request.
        request_id: RequestId,
        /// The field.
        field: Id,
        /// The value to check.
        value: FieldValue,
    },
    /// The answer to this request is not needed any more.
    Cancelled {
        /// The identity of the request.
        request_id: RequestId,
    },
    /// The form is valid: these are the values of the visible fields.
    Submitted(Vec<(Id, FieldValue)>),
    /// Nothing was submitted: this is the first invalid field.
    Invalid {
        /// The field.
        field: Id,
    },
    /// Nothing was submitted: a check of this field is open. Submit again after its answer.
    Waiting {
        /// The first field with an open check.
        field: Id,
    },
}

/// The host's answer to a check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckResult {
    /// The value is accepted.
    Valid,
    /// The value is refused; the text is for the user.
    Invalid(String),
    /// The check could not be made. It is asked again later.
    Failed(String),
}

/// What is known about the value of a checked field.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Check {
    Unknown,
    Open(RequestId),
    Answered(CheckResult),
}

/// The row that a field belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) group: Id,
    pub(super) number: u64,
}

/// One field with its value.
#[derive(Clone, Debug)]
pub struct FieldState {
    spec: FieldSpec,
    value: FieldValue,
    initial: FieldValue,
    touched: bool,
    /// Whether a submit was tried since the field is there.
    tried: bool,
    visible: bool,
    check: Check,
    rejected: Option<String>,
    row: Option<Row>,
    /// The identity in the group; for a field of the form itself, its identity.
    short: Id,
}

impl FieldState {
    /// The description.
    pub fn spec(&self) -> &FieldSpec {
        &self.spec
    }

    /// The value.
    pub fn value(&self) -> &FieldValue {
        &self.value
    }

    /// Whether the user left the field or made a choice.
    pub fn touched(&self) -> bool {
        self.touched
    }

    /// Whether the value differs from the initial one.
    pub fn changed(&self) -> bool {
        self.value != self.initial
    }

    /// Whether the condition of the field holds.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Whether a check is open.
    pub fn is_checking(&self) -> bool {
        matches!(self.check, Check::Open(_))
    }

    /// The group and the number of the row that the field belongs to.
    pub fn group_row(&self) -> Option<(&Id, u64)> {
        self.row.as_ref().map(|row| (&row.group, row.number))
    }

    /// The identity that the field has in its group, or in the form if it is in none.
    pub fn short_id(&self) -> &Id {
        &self.short
    }

    pub(super) fn row(&self) -> Option<&Row> {
        self.row.as_ref()
    }

    fn in_row(mut self, group: &Id, number: u64, short: &Id) -> FieldState {
        self.row = Some(Row {
            group: group.clone(),
            number,
        });
        self.short = short.clone();
        self
    }

    fn cancel(&mut self, out: &mut Vec<FormOutput>) {
        if let Check::Open(request_id) = self.check {
            out.push(FormOutput::Cancelled { request_id });
        }
        self.check = Check::Unknown;
    }
}

/// The error of the first rule that `value` fails.
pub(super) fn rule_error(
    spec: &FieldSpec,
    value: &FieldValue,
    values: &Values<'_>,
) -> Option<FieldError> {
    if value.is_empty() {
        return spec.is_required().then_some(FieldError::Required);
    }
    let mut rules = spec.rules.iter();
    let kind = spec.kind.check(value);
    kind.or_else(|| rules.find_map(|rule| rule.check(value, values)))
}

impl FieldState {
    /// A visible field that only holds a value, for rules that read the settings of an object.
    pub(super) fn holding(spec: FieldSpec, value: FieldValue) -> FieldState {
        FieldState {
            initial: value.clone(),
            value,
            short: spec.id.clone(),
            spec,
            row: None,
            touched: false,
            tried: false,
            visible: true,
            check: Check::Unknown,
            rejected: None,
        }
    }

    pub(super) fn hold(&mut self, value: FieldValue) {
        self.value = value;
    }
}

/// What stands at a place of the form.
#[derive(Clone, Debug)]
enum Part {
    /// The field with this identity.
    Field(Id),
    /// The group at this place among the groups.
    Group(usize),
}

/// What a view draws at a place of the form.
#[derive(Clone)]
pub(crate) enum Shown<'a> {
    Field(&'a FieldState),
    Group(&'a GroupState),
}

/// The fields of a form, their values and what is known about them.
#[derive(Clone, Debug)]
pub struct FormState {
    fields: Vec<FieldState>,
    groups: Vec<GroupState>,
    parts: Vec<Part>,
    requests: u64,
}

impl FormState {
    /// A form with empty fields.
    ///
    /// # Errors
    ///
    /// `duplicate_id` if an identity occurs twice, `unknown_id` if a rule or condition names a
    /// field that the form lacks, `out_of_order` if a condition names its own or a later field.
    pub fn new(specs: Vec<FieldSpec>) -> Result<FormState, ModelError> {
        FormState::with_parts(specs.into_iter().map(FormPart::Field).collect())
    }

    /// A form with empty fields and groups that repeat (`form-groups`).
    ///
    /// # Errors
    ///
    /// Those of [`FormState::new`], also for the fields of a group; `duplicate_id` if the identity
    /// of a part starts with that of a group and `/`; `limit_exceeded` if a group allows more than
    /// [`ROW_LIMIT`](super::ROW_LIMIT) rows, or fewer than it needs.
    pub fn with_parts(parts: Vec<FormPart>) -> Result<FormState, ModelError> {
        validate(&parts)?;
        let mut form = FormState {
            fields: Vec::new(),
            groups: Vec::new(),
            parts: Vec::new(),
            requests: 0,
        };
        for part in parts {
            match part {
                FormPart::Field(spec) => {
                    form.parts.push(Part::Field(spec.id.clone()));
                    let first = spec.first_value();
                    form.fields.push(FieldState::holding(spec, first));
                }
                FormPart::Group(spec) => {
                    form.parts.push(Part::Group(form.groups.len()));
                    form.groups.push(GroupState::new(spec));
                }
            }
        }
        for group in 0..form.groups.len() {
            form.start(group);
        }
        form.settle(&mut Vec::new());
        Ok(form)
    }

    /// The parts of the form in order.
    pub(crate) fn layout(&self) -> impl Iterator<Item = Shown<'_>> {
        self.parts.iter().filter_map(|part| match part {
            Part::Field(id) => self.field(id.as_str()).map(Shown::Field),
            Part::Group(at) => self.groups.get(*at).map(Shown::Group),
        })
    }

    /// The groups in order.
    pub fn groups(&self) -> &[GroupState] {
        &self.groups
    }

    /// One group.
    pub fn group(&self, id: &str) -> Option<&GroupState> {
        self.groups.iter().find(|g| g.spec.id.as_str() == id)
    }

    /// The fields of a row in order; none if there is no such row.
    pub fn row_fields(&self, group: &str, row: u64) -> &[FieldState] {
        let is = |f: &FieldState| {
            let own = f.row.as_ref();
            own.is_some_and(|r| r.number == row && r.group.as_str() == group)
        };
        let from = self.fields.iter().position(is).unwrap_or(0);
        let count = self.fields[from..].iter().take_while(|f| is(f)).count();
        &self.fields[from..from + count]
    }

    /// Where the fields of a group begin among all fields.
    fn first_of(&self, group: usize) -> usize {
        let mut at = 0;
        for part in &self.parts {
            match part {
                Part::Field(_) => at += 1,
                Part::Group(g) if *g == group => break,
                Part::Group(g) => {
                    let earlier = &self.groups[*g];
                    at += earlier.rows.len() * earlier.spec.fields.len();
                }
            }
        }
        at
    }

    /// Puts a row with these values at the end of a group.
    fn append(&mut self, group: usize, values: &[FieldValue]) {
        let width = self.groups[group].spec.fields.len();
        let at = self.first_of(group) + self.groups[group].rows.len() * width;
        let own = &mut self.groups[group];
        let row = own.next;
        own.next += 1;
        own.rows.push(row);
        let spec = &own.spec;
        let fields = spec.fields.iter().zip(values).map(|(field, value)| {
            let state = FieldState::holding(spec.field(field, row), value.clone());
            state.in_row(&spec.id, row, &field.id)
        });
        let fields: Vec<FieldState> = fields.collect();
        self.fields.splice(at..at, fields);
    }

    /// Gives a group without rows those that it starts with.
    fn start(&mut self, group: usize) {
        for values in self.groups[group].start.clone() {
            self.append(group, &values);
        }
    }

    /// Takes the fields of `rows` rows from the place `from` on out of the form.
    fn cut(&mut self, group: usize, from: usize, rows: usize) -> Vec<FieldState> {
        let width = self.groups[group].spec.fields.len();
        let first = self.first_of(group) + from * width;
        self.fields.drain(first..first + rows * width).collect()
    }

    /// Removes every row of a group and gives it those that it starts with.
    fn restart(&mut self, group: usize, out: &mut Vec<FormOutput>) {
        for mut field in self.cut(group, 0, self.groups[group].rows.len()) {
            field.cancel(out);
        }
        self.groups[group].rows.clear();
        self.start(group);
    }

    /// Sets the rows that a group starts with and returns to on [`FormState::reset`]. Each row
    /// names its values by the short identities of the fields; the others are empty. Rows get new
    /// numbers.
    ///
    /// # Errors
    ///
    /// `unknown_id` if the group or a field is missing, or a field does not take such a value;
    /// `limit_exceeded` if the group does not allow so many or so few rows. Nothing changes then.
    pub fn set_rows(
        &mut self,
        group: &str,
        rows: Vec<Vec<(Id, FieldValue)>>,
    ) -> Result<Vec<FormOutput>, ModelError> {
        let found = self.groups.iter().position(|g| g.spec.id.as_str() == group);
        let Some(at) = found else {
            return Err(ModelError::UnknownId { id: Id::new(group) });
        };
        let spec = &self.groups[at].spec;
        if rows.len() < spec.min || rows.len() > spec.max {
            return Err(ModelError::LimitExceeded { limit: "form_rows" });
        }
        let mut start = Vec::with_capacity(rows.len());
        for given in rows {
            let empty = spec.fields.iter().map(|f| f.kind.empty());
            let mut values: Vec<FieldValue> = empty.collect();
            for (id, value) in given {
                let place = spec.fields.iter().position(|f| f.id == id);
                match place.filter(|&p| spec.fields[p].kind.takes(&value)) {
                    Some(place) => values[place] = value,
                    None => return Err(ModelError::UnknownId { id }),
                }
            }
            start.push(values);
        }
        self.groups[at].start = start;
        let mut out = Vec::new();
        self.restart(at, &mut out);
        self.settle(&mut out);
        Ok(out)
    }

    /// The values of the visible fields of a group, row by row, by their short identities. None if
    /// the group is not visible.
    pub fn row_values(&self, group: &str) -> Vec<Vec<(Id, FieldValue)>> {
        let shown = self.group(group).filter(|g| g.visible);
        let rows = shown.map_or(&[][..], |g| &g.rows);
        let values = rows.iter().map(|row| {
            let fields = self.row_fields(group, *row).iter().filter(|f| f.visible);
            let values = fields.map(|f| (f.short.clone(), f.value.clone()));
            values.collect()
        });
        values.collect()
    }

    fn add_row(&mut self, id: &Id, out: &mut Vec<FormOutput>) {
        let Some(at) = self.groups.iter().position(|g| g.spec.id == *id) else {
            return;
        };
        if self.groups[at].can_add() {
            let first = self.groups[at]
                .spec
                .fields
                .iter()
                .map(FieldSpec::first_value);
            let first: Vec<FieldValue> = first.collect();
            self.append(at, &first);
            self.settle(out);
        }
    }

    fn remove_row(&mut self, id: &Id, row: u64, out: &mut Vec<FormOutput>) {
        let Some(at) = self.groups.iter().position(|g| g.spec.id == *id) else {
            return;
        };
        let group = &self.groups[at];
        let Some(place) = group.place(row).filter(|_| group.can_remove()) else {
            return;
        };
        for mut field in self.cut(at, place, 1) {
            field.cancel(out);
        }
        self.groups[at].rows.remove(place);
        self.settle(out);
    }

    fn move_row(&mut self, id: &Id, row: u64, by: isize, out: &mut Vec<FormOutput>) {
        let Some(at) = self.groups.iter().position(|g| g.spec.id == *id) else {
            return;
        };
        let group = &self.groups[at];
        let Some(place) = group.place(row).filter(|_| group.visible) else {
            return;
        };
        let to = place.saturating_add_signed(by).min(group.rows.len() - 1);
        if to == place {
            return;
        }
        let width = group.spec.fields.len();
        let fields = self.cut(at, place, 1);
        let row = self.groups[at].rows.remove(place);
        self.groups[at].rows.insert(to, row);
        // The rows before the new place are complete again, so its fields begin after them.
        let first = self.first_of(at) + to * width;
        self.fields.splice(first..first, fields);
        self.settle(out);
    }

    /// The fields in order.
    pub fn fields(&self) -> &[FieldState] {
        &self.fields
    }

    /// One field.
    pub fn field(&self, id: &str) -> Option<&FieldState> {
        self.fields.iter().find(|f| f.spec.id.as_str() == id)
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.spec.id.as_str() == id)
    }

    /// Sets the value that the form starts with and returns to on [`FormState::reset`].
    ///
    /// Gives what the host has to do, such as to forget a check that is open (`RKA-066`).
    ///
    /// # Errors
    ///
    /// `unknown_id` if the field is missing, does not take such a value or belongs to a group, whose
    /// rows [`FormState::set_rows`] sets.
    pub fn set_initial(
        &mut self,
        id: &str,
        value: FieldValue,
    ) -> Result<Vec<FormOutput>, ModelError> {
        let index = self.index(id);
        let field = index
            .map(|i| &mut self.fields[i])
            .filter(|f| f.row.is_none() && f.spec.kind.takes(&value));
        let Some(field) = field else {
            return Err(ModelError::UnknownId { id: Id::new(id) });
        };
        let mut out = Vec::new();
        field.cancel(&mut out);
        field.initial = value.clone();
        field.value = value;
        field.rejected = None;
        self.settle(&mut out);
        Ok(out)
    }

    /// Sets a value for the host, without marking the field as touched. A field or value that the
    /// form lacks changes nothing.
    pub fn set(&mut self, id: &str, value: FieldValue) -> Vec<FormOutput> {
        let mut out = Vec::new();
        if let Some(index) = self.index(id) {
            self.write(index, value, &mut out);
        }
        out
    }

    /// Applies what the user did.
    pub fn apply(&mut self, event: FormEvent) -> Vec<FormOutput> {
        let mut out = Vec::new();
        match event {
            FormEvent::Changed(id, value) => {
                if let Some(index) = self.index(id.as_str()) {
                    self.change(index, value, &mut out);
                }
            }
            FormEvent::Left(id) => {
                if let Some(index) = self.index(id.as_str()) {
                    self.fields[index].touched = true;
                    self.request(index, &mut out);
                }
            }
            FormEvent::Submit => self.submit(&mut out),
            FormEvent::RowAdded(group) => self.add_row(&group, &mut out),
            FormEvent::RowRemoved { group, row } => self.remove_row(&group, row, &mut out),
            FormEvent::RowMoved { group, row, by } => self.move_row(&group, row, by, &mut out),
        }
        out
    }

    fn change(&mut self, index: usize, value: FieldValue, out: &mut Vec<FormOutput>) {
        let kind = &self.fields[index].spec.kind;
        if !kind.takes(&value) {
            return;
        }
        // A choice is complete at once; typed text only when the user leaves it.
        let chosen = !kind.is_typed();
        self.write(index, value, out);
        if chosen {
            self.fields[index].touched = true;
            self.request(index, out);
        }
    }

    fn write(&mut self, index: usize, value: FieldValue, out: &mut Vec<FormOutput>) {
        let field = &mut self.fields[index];
        if !field.spec.kind.takes(&value) || field.value == value {
            return;
        }
        field.value = value;
        field.rejected = None;
        field.cancel(out);
        self.settle(out);
    }

    /// Finds what is visible, in order, and drops the requests of hidden fields.
    fn settle(&mut self, out: &mut Vec<FormOutput>) {
        for at in 0..self.groups.len() {
            let first = self.first_of(at);
            let width = self.groups[at].spec.fields.len();
            let rows = self.groups[at].rows.len();
            self.settle_fields(self.settled(at)..first, out);
            let condition = self.groups[at].spec.condition.as_ref();
            let earlier = Values::of(&self.fields[..first]);
            self.groups[at].visible = condition.is_none_or(|c| c.holds(&earlier));
            self.settle_fields(first..first + rows * width, out);
        }
        self.settle_fields(self.settled(self.groups.len())..self.fields.len(), out);
    }

    /// Where the fields after the group before the group `at` begin.
    fn settled(&self, at: usize) -> usize {
        at.checked_sub(1).map_or(0, |before| {
            let group = &self.groups[before];
            self.first_of(before) + group.rows.len() * group.spec.fields.len()
        })
    }

    fn settle_fields(&mut self, range: std::ops::Range<usize>, out: &mut Vec<FormOutput>) {
        for index in range {
            let (earlier, rest) = self.fields.split_at(index);
            let field = &rest[0];
            let row = field.row.as_ref();
            let group = row.and_then(|r| self.group(r.group.as_str()));
            let condition = field.spec.condition.as_ref();
            let visible = group.is_none_or(|g| g.visible)
                && condition.is_none_or(|c| c.holds(&Values::seen_by(earlier, field)));
            let field = &mut self.fields[index];
            field.visible = visible;
            if !field.visible && field.is_checking() {
                field.cancel(out);
            }
        }
    }

    fn rule_error(&self, field: &FieldState) -> Option<FieldError> {
        rule_error(
            &field.spec,
            &field.value,
            &Values::seen_by(&self.fields, field),
        )
    }

    fn remote_error(field: &FieldState) -> Option<FieldError> {
        if let Some(text) = &field.rejected {
            return Some(FieldError::Rejected(text.clone()));
        }
        match &field.check {
            Check::Answered(CheckResult::Invalid(text)) => Some(FieldError::Rejected(text.clone())),
            Check::Answered(CheckResult::Failed(text)) => {
                Some(FieldError::CheckFailed(text.clone()))
            }
            _ => None,
        }
    }

    /// Why a visible field is not accepted now, whether or not that is shown yet.
    pub fn error(&self, id: &str) -> Option<FieldError> {
        let field = self.field(id).filter(|f| f.visible)?;
        self.rule_error(field)
            .or_else(|| FormState::remote_error(field))
    }

    /// The error to show: that of a rule once the field is touched or a submit was tried, an
    /// answer or rejection at once.
    pub fn shown_error(&self, id: &str) -> Option<FieldError> {
        let field = self.field(id).filter(|f| f.visible)?;
        match self.rule_error(field) {
            Some(error) => (field.touched || field.tried).then_some(error),
            None => FormState::remote_error(field),
        }
    }

    /// The first visible field whose value is refused. A failed check does not count: it is asked
    /// again.
    pub fn first_invalid(&self) -> Option<&Id> {
        let refused = |field: &&FieldState| {
            field.visible
                && (self.rule_error(field).is_some()
                    || matches!(
                        FormState::remote_error(field),
                        Some(FieldError::Rejected(_))
                    ))
        };
        self.fields.iter().find(refused).map(|f| &f.spec.id)
    }

    /// The first of these visible fields whose value is refused.
    pub(crate) fn first_invalid_of(&self, among: &[Id]) -> Option<&Id> {
        let fields = self.fields.iter().filter(|f| f.visible);
        let mut fields = fields.filter(|f| among.contains(&f.spec.id));
        let refused = |field: &&FieldState| {
            self.rule_error(field).is_some()
                || matches!(
                    FormState::remote_error(field),
                    Some(FieldError::Rejected(_))
                )
        };
        fields.find(refused).map(|f| &f.spec.id)
    }

    /// Asks for a check if the field needs one and its rules pass.
    fn request(&mut self, index: usize, out: &mut Vec<FormOutput>) {
        let field = &self.fields[index];
        let unchecked = matches!(
            field.check,
            Check::Unknown | Check::Answered(CheckResult::Failed(_))
        );
        let ready = field.spec.checked
            && field.visible
            && unchecked
            && field.rejected.is_none()
            && !field.value.is_empty()
            && self.rule_error(field).is_none();
        if !ready {
            return;
        }
        self.requests += 1;
        let request_id = RequestId(self.requests);
        let field = &mut self.fields[index];
        field.check = Check::Open(request_id);
        out.push(FormOutput::CheckNeeded {
            request_id,
            field: field.spec.id.clone(),
            value: field.value.clone(),
        });
    }

    fn submit(&mut self, out: &mut Vec<FormOutput>) {
        for field in &mut self.fields {
            field.tried = true;
        }
        if let Some(field) = self.first_invalid() {
            out.push(FormOutput::Invalid {
                field: field.clone(),
            });
            return;
        }
        for index in 0..self.fields.len() {
            self.request(index, out);
        }
        if let Some(open) = self.fields.iter().find(|f| f.is_checking()) {
            out.push(FormOutput::Waiting {
                field: open.spec.id.clone(),
            });
            return;
        }
        let visible = self.fields.iter().filter(|f| f.visible);
        let values = visible.map(|f| (f.spec.id.clone(), f.value.clone()));
        out.push(FormOutput::Submitted(values.collect()));
    }

    /// Takes the host's answer to a check.
    pub fn answer(&mut self, request: RequestId, result: CheckResult) -> Applied {
        let open = Check::Open(request);
        match self.fields.iter_mut().find(|f| f.check == open) {
            Some(field) => {
                field.check = Check::Answered(result);
                Applied::Accepted
            }
            None => Applied::Stale,
        }
    }

    /// Shows the host's reason for refusing a submitted value until the value changes.
    ///
    /// # Errors
    ///
    /// `unknown_id` if the form has no such field.
    pub fn reject(&mut self, id: &str, text: impl Into<String>) -> Result<(), ModelError> {
        let Some(index) = self.index(id) else {
            return Err(ModelError::UnknownId { id: Id::new(id) });
        };
        self.fields[index].rejected = Some(text.into());
        Ok(())
    }

    /// Returns to the initial values and forgets what was touched, tried and answered.
    pub fn reset(&mut self) -> Vec<FormOutput> {
        let mut out = Vec::new();
        for group in 0..self.groups.len() {
            self.restart(group, &mut out);
        }
        for field in &mut self.fields {
            field.cancel(&mut out);
            field.value = field.initial.clone();
            field.touched = false;
            field.tried = false;
            field.rejected = None;
        }
        self.settle(&mut out);
        out
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
