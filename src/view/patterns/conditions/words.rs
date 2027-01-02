//! Conditions and values as words, for the sentence of a rule and for screen readers (RUL-013).

use rune_kit::Kit;

use crate::model::base::effort::{brief, name};
use crate::model::base::{Id, Join};
use crate::model::form::{
    Conditions, Fact, FactField, FactKind, FieldTest, TestGroup, TestOp, TestPart,
};
use crate::view::messages::{ConditionMessages, Written};
use crate::view::patterns::joined::sentence;

/// What is needed to write values.
pub(in crate::view) struct Speech {
    written: Written,
    pub(in crate::view) words: ConditionMessages,
}

impl Speech {
    pub(in crate::view) fn of(kit: &Kit) -> Speech {
        Speech {
            written: Written::of(kit),
            words: kit.ext::<ConditionMessages>().into_owned(),
        }
    }

    /// The words of a comparison with a field of this kind.
    pub(in crate::view) fn op(&self, op: TestOp, kind: Option<&FactKind>) -> &str {
        let words = &self.words;
        let day = matches!(kind, Some(FactKind::Day));
        match op {
            TestOp::Is => &words.op_is,
            TestOp::IsNot => &words.op_is_not,
            TestOp::Contains => &words.op_contains,
            TestOp::ContainsNot => &words.op_contains_not,
            TestOp::AtLeast if day => &words.op_from,
            TestOp::AtMost if day => &words.op_until,
            TestOp::AtLeast => &words.op_at_least,
            TestOp::AtMost => &words.op_at_most,
            TestOp::Missing => &words.op_missing,
            TestOp::Present => &words.op_present,
        }
    }

    /// A value as people read it; an option by its label.
    pub(in crate::view) fn fact(&self, fact: &Fact, kind: Option<&FactKind>) -> String {
        match fact {
            Fact::Text(text) => brief(text.clone()),
            Fact::Number(number) => self.written.number(&number.to_string()),
            Fact::Flag(true) => self.words.yes.clone(),
            Fact::Flag(false) => self.words.no.clone(),
            Fact::Choice(id) => name(option(kind, id).unwrap_or(id.as_str())).into_owned(),
            Fact::Day(day) => self.day(day),
        }
    }

    /// A day with the name of its month. What is no day stays as it is.
    fn day(&self, text: &str) -> String {
        let mut parts = text.splitn(3, '-');
        let mut part = || parts.next().unwrap_or_default();
        let (year, month, day) = (part().parse(), part().parse(), part().parse());
        match (year, month, day) {
            (Ok(year), Ok(month @ 1..=12), Ok(day)) => self.written.day(year, month, day),
            _ => brief(text.to_owned()),
        }
    }

    pub(in crate::view) fn test(&self, test: &FieldTest, field: Option<&FactField>) -> String {
        let kind = field.map(|f| &f.kind);
        let label = name(field.map_or(test.field.as_str(), |f| &f.label));
        let op = self.op(test.op, kind);
        if !test.op.takes_value() {
            return format!("{label} {op}");
        }
        let value = test.value.as_ref().map(|v| self.fact(v, kind));
        let value = value.filter(|v| !v.is_empty());
        format!(
            "{label} {op} {}",
            value.as_deref().unwrap_or(&self.words.open)
        )
    }

    fn group(&self, group: &TestGroup, fields: &[FactField]) -> String {
        let word = match group.join {
            Join::All => &self.words.word_and,
            Join::Any => &self.words.word_or,
        };
        let parts = group.parts.iter().filter_map(|part| match part {
            TestPart::Test(test) => {
                let field = fields.iter().find(|f| f.id == test.field);
                Some((self.test(test, field), false))
            }
            TestPart::Group(inner) if inner.is_empty() => None,
            TestPart::Group(inner) => Some((self.group(inner, fields), inner.parts.len() > 1)),
        });
        let parts: Vec<_> = parts.collect();
        let alone = parts.len() == 1;
        sentence(parts, alone, word)
    }

    /// The conditions as one sentence, or `None` without a test.
    pub(in crate::view) fn conditions(
        &self,
        conditions: &Conditions,
        fields: &[FactField],
    ) -> Option<String> {
        (!conditions.is_empty()).then(|| brief(self.group(conditions.root(), fields)))
    }
}

fn option<'a>(kind: Option<&'a FactKind>, id: &Id) -> Option<&'a str> {
    let Some(FactKind::Choice(options)) = kind else {
        return None;
    };
    let option = options.iter().find(|o| o.id == *id)?;
    Some(&option.label)
}

/// The conditions as one sentence, such as "Total is at least 100 and (City is Bonn or City is Ulm)",
/// in the language of the kit. A very long one ends early. Empty conditions have words of their own.
pub fn condition_words(conditions: &Conditions, fields: &[FactField], kit: &Kit) -> String {
    let speech = Speech::of(kit);
    let words = speech.conditions(conditions, fields);
    words.unwrap_or(speech.words.none)
}
