//! The state of a form and what happens to it.

use super::spec::{FieldError, FieldSpec, FieldValue, Rule, Values};
use crate::model::base::{Applied, Id, ModelError, RequestId};

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormEvent {
    /// Typed or chose a value.
    Changed(Id, FieldValue),
    /// Left a text field.
    Left(Id),
    /// Asked to submit.
    Submit,
}

/// What the host has to do after a call.
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// One field with its value.
#[derive(Clone, Debug)]
pub struct FieldState {
    spec: FieldSpec,
    value: FieldValue,
    initial: FieldValue,
    touched: bool,
    visible: bool,
    check: Check,
    rejected: Option<String>,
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
            spec,
            touched: false,
            visible: true,
            check: Check::Unknown,
            rejected: None,
        }
    }

    pub(super) fn hold(&mut self, value: FieldValue) {
        self.value = value;
    }
}

/// The fields of a form, their values and what is known about them.
#[derive(Clone, Debug)]
pub struct FormState {
    fields: Vec<FieldState>,
    tried: bool,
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
        validate(&specs)?;
        let fields = specs.into_iter().map(|spec| FieldState {
            value: spec.kind.empty(),
            initial: spec.kind.empty(),
            spec,
            touched: false,
            visible: true,
            check: Check::Unknown,
            rejected: None,
        });
        let mut form = FormState {
            fields: fields.collect(),
            tried: false,
            requests: 0,
        };
        form.settle(&mut Vec::new());
        Ok(form)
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
    /// `unknown_id` if the field is missing or does not take such a value.
    pub fn set_initial(
        &mut self,
        id: &str,
        value: FieldValue,
    ) -> Result<Vec<FormOutput>, ModelError> {
        let index = self.index(id);
        let field = index
            .map(|i| &mut self.fields[i])
            .filter(|f| f.spec.kind.takes(&value));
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
        for index in 0..self.fields.len() {
            let (earlier, rest) = self.fields.split_at_mut(index);
            let field = &mut rest[0];
            let condition = field.spec.condition.as_ref();
            field.visible = condition.is_none_or(|c| c.holds(&Values(earlier)));
            if !field.visible && field.is_checking() {
                field.cancel(out);
            }
        }
    }

    fn rule_error(&self, field: &FieldState) -> Option<FieldError> {
        rule_error(&field.spec, &field.value, &Values(&self.fields))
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
            Some(error) => (field.touched || self.tried).then_some(error),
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
        self.tried = true;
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
        for field in &mut self.fields {
            field.cancel(&mut out);
            field.value = field.initial.clone();
            field.touched = false;
            field.rejected = None;
        }
        self.tried = false;
        self.settle(&mut out);
        out
    }
}

fn validate(specs: &[FieldSpec]) -> Result<(), ModelError> {
    let position = |id: &Id| {
        let found = specs.iter().position(|s| s.id == *id);
        found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
    };
    for (index, spec) in specs.iter().enumerate() {
        if position(&spec.id)? != index {
            return Err(ModelError::DuplicateId {
                id: spec.id.clone(),
            });
        }
        for other in spec.rules.iter().filter_map(Rule::other) {
            position(other)?;
        }
        if let Some(other) = spec.condition.as_ref().and_then(|c| c.other())
            && position(other)? >= index
        {
            return Err(ModelError::OutOfOrder { index });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
