//! Conditions on values that the host names, without a table (`rule-editor`, RUL-001 to RUL-009).
//!
//! The host says which fields there are and what each holds. [`Conditions`] are data: they can be
//! stored and compared, and [`Conditions::holds`] says whether they hold for the values of one case.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::number::Number;
use super::spec::{ChoiceOption, is_day};
use crate::model::base::{Id, Join, ModelError};

#[cfg(feature = "serde")]
mod stored;
#[cfg(test)]
mod tests;

#[cfg(all(feature = "rule-editor", feature = "serde"))]
pub(crate) use stored::{Part as StoredPart, Value as StoredValue};

/// The most tests and groups of one [`Conditions`].
pub const TEST_LIMIT: usize = 100;
/// The most groups inside each other, the outermost included.
pub const TEST_DEPTH: usize = 5;
/// The most bytes of one identity or value.
pub const FACT_LENGTH: usize = 10_000;

/// What a field of the host holds.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactKind {
    /// One line of text.
    Text,
    /// Several lines of text.
    Lines,
    /// An exact number.
    Number,
    /// Yes or no.
    Flag,
    /// One of these options.
    Choice(Vec<ChoiceOption>),
    /// A day.
    Day,
}

/// A value of a field.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    /// Text.
    Text(String),
    /// An exact number.
    Number(Number),
    /// Yes or no.
    Flag(bool),
    /// The identity of an option.
    Choice(Id),
    /// A day as `YYYY-MM-DD`. Any other text is no day, and nothing holds for it.
    Day(String),
}

impl Fact {
    /// Whether nothing is entered.
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Fact::Text(text) | Fact::Day(text) => text.is_empty(),
            Fact::Number(_) | Fact::Flag(_) | Fact::Choice(_) => false,
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Fact::Text(text) | Fact::Day(text) => Some(text),
            Fact::Choice(id) => Some(id.as_str()),
            Fact::Number(_) | Fact::Flag(_) => None,
        }
    }

    /// The order of two values of the same kind that have one.
    fn order(&self, other: &Fact) -> Option<Ordering> {
        match (self, other) {
            (Fact::Number(a), Fact::Number(b)) => Some(a.cmp(b)),
            (Fact::Day(a), Fact::Day(b)) => (is_day(a) && is_day(b)).then(|| a.cmp(b)),
            _ => None,
        }
    }

    /// How many bytes of text it has.
    pub(crate) fn length(&self) -> usize {
        self.text().map_or(0, str::len)
    }
}

impl FactKind {
    /// Whether a value is one of this kind. An option has to be one of the offered ones.
    pub fn takes(&self, fact: &Fact) -> bool {
        match (self, fact) {
            (FactKind::Text | FactKind::Lines, Fact::Text(_))
            | (FactKind::Number, Fact::Number(_))
            | (FactKind::Flag, Fact::Flag(_)) => true,
            (FactKind::Choice(options), Fact::Choice(id)) => options.iter().any(|o| o.id == *id),
            (FactKind::Day, Fact::Day(day)) => is_day(day),
            _ => false,
        }
    }
}

/// A field that conditions can name.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactField {
    /// Its identity.
    pub id: Id,
    /// What the user reads.
    pub label: String,
    /// What it holds.
    pub kind: FactKind,
}

impl FactField {
    /// A field.
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: FactKind) -> FactField {
        FactField {
            id: Id::new(id),
            label: label.into(),
            kind,
        }
    }
}

/// How a value is compared.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestOp {
    /// The same value.
    Is,
    /// The opposite of [`TestOp::Is`]; an empty field passes.
    IsNot,
    /// The text contains this text, without regard to case.
    Contains,
    /// The opposite of [`TestOp::Contains`]; an empty field passes.
    ContainsNot,
    /// This value or a larger or later one.
    AtLeast,
    /// This value or a smaller or earlier one.
    AtMost,
    /// Nothing is there.
    Missing,
    /// Anything is there.
    Present,
}

impl TestOp {
    /// The comparisons that a field of this kind has, the usual one first.
    pub fn of(kind: &FactKind) -> &'static [TestOp] {
        use TestOp::{AtLeast, AtMost, Contains, ContainsNot, Is, IsNot, Missing, Present};
        match kind {
            FactKind::Text | FactKind::Lines => {
                &[Is, IsNot, Contains, ContainsNot, Missing, Present]
            }
            FactKind::Number | FactKind::Day => &[AtLeast, AtMost, Is, IsNot, Missing, Present],
            FactKind::Flag => &[Is, Missing, Present],
            FactKind::Choice(_) => &[Is, IsNot, Missing, Present],
        }
    }

    /// Whether the comparison needs a value.
    pub fn takes_value(self) -> bool {
        !matches!(self, TestOp::Missing | TestOp::Present)
    }

    /// The name that is stored and that stands in keys.
    pub(crate) fn id(self) -> &'static str {
        match self {
            TestOp::Is => "is",
            TestOp::IsNot => "is_not",
            TestOp::Contains => "contains",
            TestOp::ContainsNot => "contains_not",
            TestOp::AtLeast => "at_least",
            TestOp::AtMost => "at_most",
            TestOp::Missing => "missing",
            TestOp::Present => "present",
        }
    }

    const ALL: [TestOp; 8] = [
        TestOp::Is,
        TestOp::IsNot,
        TestOp::Contains,
        TestOp::ContainsNot,
        TestOp::AtLeast,
        TestOp::AtMost,
        TestOp::Missing,
        TestOp::Present,
    ];

    pub(crate) fn from_id(id: &str) -> Option<TestOp> {
        TestOp::ALL.into_iter().find(|op| op.id() == id)
    }

    fn passes(self, want: Option<&Fact>, is: Option<&Fact>) -> bool {
        // A day that is none is no answer, whatever is asked.
        let broken = |fact: &Fact| matches!(fact, Fact::Day(day) if !is_day(day));
        if is.is_some_and(broken) || want.is_some_and(broken) {
            return false;
        }
        // The field changed its kind since the test was written: not even the opposite holds.
        let kind = std::mem::discriminant::<Fact>;
        if let (Some(is), Some(want), true) = (is, want, self.takes_value())
            && kind(is) != kind(want)
        {
            return false;
        }
        match (self, want) {
            (TestOp::Missing, _) => is.is_none(),
            (TestOp::Present, _) => is.is_some(),
            // A test that is not complete holds for nothing (RUL-006).
            (_, None) => false,
            (TestOp::Is, Some(want)) => is == Some(want),
            (TestOp::IsNot, Some(want)) => is != Some(want),
            (TestOp::Contains, Some(want)) => contains(is, want),
            (TestOp::ContainsNot, Some(want)) => !contains(is, want),
            (TestOp::AtLeast, Some(want)) => {
                let order = is.and_then(|is| is.order(want));
                order.is_some_and(|order| order != Ordering::Less)
            }
            (TestOp::AtMost, Some(want)) => {
                let order = is.and_then(|is| is.order(want));
                order.is_some_and(|order| order != Ordering::Greater)
            }
        }
    }
}

fn contains(is: Option<&Fact>, want: &Fact) -> bool {
    match (is, want) {
        (Some(Fact::Text(is)), Fact::Text(want)) => {
            is.to_lowercase().contains(&want.to_lowercase())
        }
        _ => false,
    }
}

/// A test of one field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTest {
    /// Its number, which no other test or group has. It stays when the test moves.
    pub number: u32,
    /// The field.
    pub field: Id,
    /// The comparison.
    pub op: TestOp,
    /// What the field is compared with; `None` while the test is not complete, and for a comparison
    /// that needs none.
    pub value: Option<Fact>,
}

/// A test or a group of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestPart {
    /// A test of one field.
    Test(FieldTest),
    /// A group within the group.
    Group(TestGroup),
}

impl TestPart {
    /// The number of the test or group.
    pub fn number(&self) -> u32 {
        match self {
            TestPart::Test(test) => test.number,
            TestPart::Group(group) => group.number,
        }
    }
}

/// Tests joined by and or by or.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestGroup {
    /// Its number; 0 for the outermost group.
    pub number: u32,
    /// How the parts come together.
    pub join: Join,
    /// The tests and inner groups.
    pub parts: Vec<TestPart>,
}

impl TestGroup {
    /// Whether no test is in the group, also not in an inner one.
    pub fn is_empty(&self) -> bool {
        self.parts.iter().all(|part| match part {
            TestPart::Test(_) => false,
            TestPart::Group(group) => group.is_empty(),
        })
    }

    fn check(
        &self,
        depth: usize,
        room: &mut usize,
        seen: &mut BTreeSet<u32>,
    ) -> Result<(), ModelError> {
        let over = |limit| ModelError::LimitExceeded { limit };
        if depth > TEST_DEPTH {
            return Err(over("condition_depth"));
        }
        for part in &self.parts {
            *room = room.checked_sub(1).ok_or(over("condition_tests"))?;
            if !seen.insert(part.number()) {
                let id = Id::new(part.number().to_string());
                return Err(ModelError::DuplicateId { id });
            }
            match part {
                TestPart::Group(group) => group.check(depth + 1, room, seen)?,
                TestPart::Test(test) => {
                    let value = test
                        .value
                        .as_ref()
                        .is_none_or(|v| v.length() <= FACT_LENGTH);
                    if test.field.as_str().len() > FACT_LENGTH || !value {
                        return Err(over("condition_value"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether the group holds. An empty inner group has no say, and an empty outermost one holds.
    fn holds(
        &self,
        fields: &[FactField],
        answer: &impl Fn(&Id) -> FactAnswer,
        told: &mut Vec<(u32, bool)>,
    ) -> bool {
        let mut any = false;
        let mut all = true;
        let mut asked = false;
        for part in &self.parts {
            let holds = match part {
                TestPart::Group(group) if group.is_empty() => continue,
                TestPart::Group(group) => group.holds(fields, answer, told),
                TestPart::Test(test) => test.holds(fields, answer),
            };
            told.push((part.number(), holds));
            (any, all, asked) = (any || holds, all && holds, true);
        }
        match self.join {
            Join::All => all,
            Join::Any => any || !asked,
        }
    }

    pub(crate) fn group_mut(&mut self, number: u32) -> Option<&mut TestGroup> {
        if self.number == number {
            return Some(self);
        }
        self.parts.iter_mut().find_map(|part| match part {
            TestPart::Group(group) => group.group_mut(number),
            TestPart::Test(_) => None,
        })
    }

    /// The test with this number.
    pub fn test(&self, number: u32) -> Option<&FieldTest> {
        self.tests().into_iter().find(|test| test.number == number)
    }

    pub(crate) fn test_mut(&mut self, number: u32) -> Option<&mut FieldTest> {
        self.parts.iter_mut().find_map(|part| match part {
            TestPart::Group(group) => group.test_mut(number),
            TestPart::Test(test) => (test.number == number).then_some(test),
        })
    }

    pub(crate) fn remove(&mut self, number: u32) {
        self.parts.retain(|part| part.number() != number);
        for part in &mut self.parts {
            if let TestPart::Group(group) = part {
                group.remove(number);
            }
        }
    }

    /// Every test, in the order in which the user reads them.
    pub fn tests(&self) -> Vec<&FieldTest> {
        let mut all = Vec::new();
        self.collect(&mut all);
        all
    }

    fn collect<'a>(&'a self, all: &mut Vec<&'a FieldTest>) {
        for part in &self.parts {
            match part {
                TestPart::Test(test) => all.push(test),
                TestPart::Group(group) => group.collect(all),
            }
        }
    }

    fn numbers(&self, all: &mut BTreeSet<u32>) {
        for part in &self.parts {
            all.insert(part.number());
            if let TestPart::Group(group) = part {
                group.numbers(all);
            }
        }
    }
}

/// What the host knows about a field of one case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactAnswer {
    /// There is no such field, or it is not visible. No test of it holds.
    Unknown,
    /// The field is there without a value.
    Empty,
    /// The value.
    Value(Fact),
}

impl FieldTest {
    fn holds(&self, fields: &[FactField], answer: &impl Fn(&Id) -> FactAnswer) -> bool {
        // Not even the opposite holds for what the field does not take, such as an option that is gone.
        if self
            .fault(fields.iter().find(|f| f.id == self.field))
            .is_some()
        {
            return false;
        }
        let want = self.value.as_ref().filter(|want| !want.is_empty());
        match answer(&self.field) {
            FactAnswer::Unknown => false,
            FactAnswer::Empty => self.op.passes(want, None),
            FactAnswer::Value(is) if is.is_empty() => self.op.passes(want, None),
            FactAnswer::Value(is) => self.op.passes(want, Some(&is)),
        }
    }
}

/// What is wrong with a test.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestFault {
    /// The host has no such field any more.
    UnknownField,
    /// The field has no such comparison.
    UnfitOp,
    /// The value is missing.
    NoValue,
    /// The value is not one of the field, such as an option that no longer exists.
    UnfitValue,
}

/// A test that is not in order, with the number of its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestProblem {
    /// The number of the test.
    pub number: u32,
    /// What is wrong.
    pub fault: TestFault,
}

/// Checked conditions: within the limits and with numbers of their own.
///
/// ```
/// # use rune_kit_extended::model::base::Id;
/// # use rune_kit_extended::model::form::{
/// #     Conditions, Fact, FactAnswer, FactField, FactKind, FieldTest, Number, TestGroup, TestOp,
/// #     TestPart,
/// # };
/// let large = FieldTest {
///     number: 1,
///     field: Id::new("total"),
///     op: TestOp::AtLeast,
///     value: Some(Fact::Number(Number::whole(100))),
/// };
/// let group = TestGroup { parts: vec![TestPart::Test(large)], ..TestGroup::default() };
/// let conditions = Conditions::new(group)?;
/// let fields = [FactField::new("total", "Total", FactKind::Number)];
/// assert!(conditions.holds(&fields, |_| FactAnswer::Value(Fact::Number(Number::whole(120)))));
/// assert!(!conditions.holds(&fields, |_| FactAnswer::Empty));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conditions(TestGroup);

impl Conditions {
    /// Checks the limits [`TEST_LIMIT`], [`TEST_DEPTH`] and [`FACT_LENGTH`], and that no number
    /// occurs twice. The outermost group has the number 0.
    pub fn new(root: TestGroup) -> Result<Conditions, ModelError> {
        if root.number != 0 {
            let id = Id::new(root.number.to_string());
            return Err(ModelError::UnknownId { id });
        }
        root.check(1, &mut TEST_LIMIT.clone(), &mut BTreeSet::from([0]))?;
        Ok(Conditions(root))
    }

    /// The outermost group.
    pub fn root(&self) -> &TestGroup {
        &self.0
    }

    /// The outermost group, to change it and check it again.
    pub fn into_root(self) -> TestGroup {
        self.0
    }

    /// Whether there is no test. Empty conditions always hold.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether the conditions hold for the values that `answer` gives. `fields` are those that the
    /// editor offers. A test that is not in order for them holds for nothing, so a rule that is not
    /// finished, or that names what is gone, never does too much.
    pub fn holds(&self, fields: &[FactField], answer: impl Fn(&Id) -> FactAnswer) -> bool {
        self.0.holds(fields, &answer, &mut Vec::new())
    }

    /// Like [`Conditions::holds`], with the result of every test and inner group by its number, for
    /// a trial run.
    pub fn outcomes(
        &self,
        fields: &[FactField],
        answer: impl Fn(&Id) -> FactAnswer,
    ) -> (bool, Vec<(u32, bool)>) {
        let mut told = Vec::new();
        let holds = self.0.holds(fields, &answer, &mut told);
        (holds, told)
    }

    /// What is not in order for these fields, in the order of the tests.
    pub fn problems(&self, fields: &[FactField]) -> Vec<TestProblem> {
        let tests = self.0.tests().into_iter();
        let found = tests.filter_map(|test| {
            let fault = test.fault(fields.iter().find(|f| f.id == test.field))?;
            let number = test.number;
            Some(TestProblem { number, fault })
        });
        found.collect()
    }

    /// A number that no test and no group has.
    pub(crate) fn free_number(&self) -> u32 {
        let mut all = BTreeSet::from([0]);
        self.0.numbers(&mut all);
        free(&all)
    }
}

/// The number after the largest, or the first gap where there is none after it.
pub(crate) fn free(all: &BTreeSet<u32>) -> u32 {
    let next = all.last().map_or(Some(1), |last| last.checked_add(1));
    next.unwrap_or_else(|| (1..).find(|n| !all.contains(n)).unwrap_or(0))
}

impl FieldTest {
    /// What is wrong, if the test is for this field; `None` where the host has none.
    pub(crate) fn fault(&self, field: Option<&FactField>) -> Option<TestFault> {
        let Some(field) = field else {
            return Some(TestFault::UnknownField);
        };
        if !TestOp::of(&field.kind).contains(&self.op) {
            return Some(TestFault::UnfitOp);
        }
        if !self.op.takes_value() {
            return None;
        }
        match &self.value {
            None => Some(TestFault::NoValue),
            Some(value) if value.is_empty() => Some(TestFault::NoValue),
            Some(value) => (!field.kind.takes(value)).then_some(TestFault::UnfitValue),
        }
    }

    /// Chooses another field. The comparison and the value stay where that field has them.
    pub(crate) fn choose(&mut self, field: &FactField) {
        self.field = field.id.clone();
        let ops = TestOp::of(&field.kind);
        if !ops.contains(&self.op) {
            self.op = ops[0];
        }
        if !self.value.as_ref().is_some_and(|v| field.kind.takes(v)) {
            self.value = first_value(&field.kind);
        }
    }
}

/// What a new test of this kind is compared with: yes for yes and no, nothing for the others.
pub(crate) fn first_value(kind: &FactKind) -> Option<Fact> {
    matches!(kind, FactKind::Flag).then_some(Fact::Flag(true))
}
