//! Records that come from notes, cards and other lists, and records that become a card.

use super::field::write_tasks;
use super::{FieldKind, Record, RecordField, RecordValue, Records};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::card::CardTask;
use crate::model::canvas::{CanvasColor, Card, Hue, Note, Progress, TAGS, Tag};
use crate::model::time::Date;

/// What a list can make of a note or a card.
#[derive(Default)]
struct Taken<'a> {
    name: &'a str,
    text: &'a str,
    person: Option<&'a str>,
    /// Whether the person stays in the text without a field: who wrote a note does not.
    keeps: bool,
    tags: &'a [Tag],
    due: Option<i64>,
    progress: Option<Progress>,
    tasks: &'a [CardTask],
}

/// The identity of the usual state for how far a card is.
fn state_of(progress: Progress) -> &'static str {
    match progress {
        Progress::Open => "open",
        Progress::Doing => "doing",
        Progress::Blocked => "blocked",
        Progress::Done => "done",
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl Records {
    /// The first field of a kind behind the name.
    fn later(&self, kind: &FieldKind) -> Option<&RecordField> {
        self.fields.iter().skip(1).find(|field| field.kind == *kind)
    }

    /// The field for the day on which a record is due: the end, the start, or the first date.
    fn due_field(&self) -> Option<&RecordField> {
        let [start, end] = self.span_fields();
        let known = end.or(start).and_then(|id| self.field(id));
        known.or_else(|| self.later(&FieldKind::Date))
    }

    /// Takes a note in as a record: its first line is the name, the rest goes to the next field with a
    /// text, its author to the first field for a person and its tags to choices with their names. A tag
    /// that is a number goes to the field for estimates. What no field can hold stays in the text, but
    /// for the author of a note.
    ///
    /// # Errors
    ///
    /// As [`Records::add`].
    pub fn take_note(&mut self, note: &Note) -> Result<Id, ModelError> {
        let text = note.text.trim();
        let (name, rest) = text.split_once('\n').unwrap_or((text, ""));
        self.take(&Taken {
            name: name.trim(),
            text: rest.trim(),
            person: note.author.as_deref(),
            tags: &note.tags,
            ..Taken::default()
        })
    }

    /// Takes a card in as a record, as [`Records::take_note`] does with a note. The day on which it is
    /// due goes to the end of the time line or to the first field with a day, and its steps to the
    /// first field for steps.
    ///
    /// # Errors
    ///
    /// As [`Records::add`].
    pub fn take_card(&mut self, card: &Card) -> Result<Id, ModelError> {
        self.take(&Taken {
            name: card.title.trim(),
            text: card.text.trim(),
            person: card.person.as_deref(),
            keeps: true,
            tags: &card.tags,
            due: card.due.map(Date::day_number),
            progress: card.progress,
            tasks: &card.tasks,
        })
    }

    fn take(&mut self, own: &Taken<'_>) -> Result<Id, ModelError> {
        self.change(|list| {
            let kept = |kind: FieldKind| list.later(&kind).map(|field| field.id.clone());
            let [texts, persons, steps] =
                [FieldKind::Text, FieldKind::Person, FieldKind::Tasks].map(kept);
            let due = list.due_field().map(|field| field.id.clone());
            let mut text = vec![own.text.to_owned()];
            if steps.is_none() {
                text.push(write_tasks(own.tasks));
            }
            if persons.is_none() && own.keeps {
                text.extend(own.person.map(|name| name.trim().to_owned()));
            }
            if due.is_none() {
                text.extend(
                    own.due
                        .and_then(Date::from_day_number)
                        .map(|day| day.to_string()),
                );
            }
            let homeless = own
                .tags
                .iter()
                .filter(|tag| list.tagged(&tag.name).is_none());
            let homeless: Vec<&str> = homeless.map(|tag| tag.name.as_str()).collect();
            text.push(homeless.join(", "));
            text.retain(|part| !part.is_empty());
            let text = text.join("\n");
            // Without a field for the rest, nothing of the text is lost.
            let name = match texts {
                None if !text.is_empty() => format!("{}\n{text}", own.name),
                _ => own.name.to_owned(),
            };
            let id = list.add(name.trim(), None)?;
            let mut put = |field: Option<Id>, value: Option<RecordValue>| match field {
                Some(field) if value.is_some() => list.set(&id, &field, value),
                _ => Ok(()),
            };
            let person = own.person.map(|name| name.trim().to_owned());
            put(texts, Some(RecordValue::Text(text)))?;
            put(persons, person.map(RecordValue::Person))?;
            put(due, own.due.map(RecordValue::Date))?;
            put(steps, Some(RecordValue::Tasks(own.tasks.to_vec())))?;
            list.set_state(&id, own.progress)?;
            for tag in own.tags {
                if let Some((field, value)) = list.tagged(&tag.name) {
                    list.set(&id, &field, Some(value))?;
                }
            }
            Ok(id)
        })
    }

    /// Gives a record the usual state for how far a card was, where the columns have it.
    fn set_state(&mut self, record: &Id, progress: Option<Progress>) -> Result<(), ModelError> {
        let state = progress.map(|progress| Id::new(state_of(progress)));
        let field = self.column_field().map(|field| field.id.clone());
        let known = field.zip(state).filter(|(field, state)| {
            let field = self.field(field);
            field.is_some_and(|field| field.choice(state).is_some())
        });
        match known {
            Some((field, state)) => self.set(record, &field, Some(RecordValue::Choice(state))),
            None => Ok(()),
        }
    }

    /// The field and the value for a tag: the choice or the check with its name, or the estimate that it
    /// says.
    fn tagged(&self, tag: &str) -> Option<(Id, RecordValue)> {
        let choice = self.fields.iter().find_map(|field| {
            let choice = field.choices().iter().find(|c| same(&c.name, tag))?;
            Some((field.id.clone(), RecordValue::Choice(choice.id.clone())))
        });
        let ticked = || {
            let mut checks = self.fields.iter().filter(|f| f.kind == FieldKind::Check);
            let field = checks.find(|field| same(&field.name, tag))?;
            Some((field.id.clone(), RecordValue::Check(true)))
        };
        choice.or_else(ticked).or_else(|| {
            let field = self.estimate_field()?;
            Some((field.id.clone(), field.read(tag, '.').ok()??))
        })
    }

    /// Takes a record of another list in, at the end: each value goes to the field of the same kind and
    /// name, a choice to the one of the same name. The rest goes the way of a card, as
    /// [`Records::card_of`] and [`Records::take_card`] have it.
    ///
    /// # Errors
    ///
    /// As [`Records::add`].
    pub fn take_record(&mut self, from: &Records, record: &Record) -> Result<Id, ModelError> {
        let mut left = record.clone();
        // The columns of the other list say nothing here, but for how far it is.
        if let Some(column) = from.column_field()
            && let Some(RecordValue::Choice(id)) = record.values.get(&column.id)
            && !Progress::ALL.iter().any(|p| state_of(*p) == id.as_str())
        {
            left.values.remove(&column.id);
        }
        let mut known = Vec::new();
        for field in from.fields.iter().skip(1) {
            let Some(value) = record.values.get(&field.id) else {
                continue;
            };
            let estimate = from.estimate_field().is_some_and(|f| f.id == field.id);
            let kin = |own: &&RecordField| {
                let alike =
                    std::mem::discriminant(&own.kind) == std::mem::discriminant(&field.kind);
                alike && (own.id == field.id || same(&own.name, &field.name))
            };
            let own = (self.estimate_field().filter(|_| estimate))
                .or_else(|| self.fields.iter().skip(1).find(kin));
            let value = own.and_then(|own| match value {
                RecordValue::Choice(id) => {
                    let name = &field.choice(id)?.name;
                    let choice = own.choices().iter().find(|c| same(&c.name, name))?;
                    Some(RecordValue::Choice(choice.id.clone()))
                }
                value => Some(value.clone()),
            });
            if let Some((own, value)) = own.zip(value) {
                known.push((own.id.clone(), value));
                left.values.remove(&field.id);
            }
        }
        let card = from.card_of(&left);
        self.change(|list| {
            let id = list.take_card(&card)?;
            for (field, value) in known {
                list.set(&id, &field, Some(value))?;
            }
            Ok(id)
        })
    }

    /// The card that a record is outside of the list. What a card has no place for stands in its text,
    /// with the names of the fields; an estimate and a check become tags.
    pub fn card_of(&self, record: &Record) -> Card {
        let mut card = Card {
            title: self.name_of(record).to_owned(),
            ..Card::default()
        };
        let due = self.due_field().map(|field| &field.id);
        let columns = self.column_field().map(|field| &field.id);
        let estimate = self.estimate_field().map(|field| &field.id);
        let mut rest = Vec::new();
        let gray = CanvasColor::Named(Hue::Gray);
        for field in self.fields.iter().skip(1) {
            let Some(value) = record.values.get(&field.id) else {
                continue;
            };
            let words = field.write(value, '.');
            // A card has room for some tags only.
            let room = card.tags.len() < TAGS;
            match value {
                RecordValue::Choice(id) if room => {
                    let progress = Progress::ALL.into_iter();
                    let state = |p: &Progress| state_of(*p) == id.as_str();
                    let state = progress.filter(|_| columns == Some(&field.id)).find(state);
                    if state.is_some() {
                        card.progress = state;
                    } else if let Some(choice) = field.choice(id) {
                        let color = CanvasColor::Named(choice.color);
                        card.tags.push(Tag::new(choice.name.clone(), color));
                    }
                }
                RecordValue::Number(_) if room && estimate == Some(&field.id) => {
                    card.tags.push(Tag::new(words, gray));
                }
                RecordValue::Check(true) if room => {
                    card.tags.push(Tag::new(field.name.clone(), gray));
                }
                RecordValue::Text(text) if card.text.is_empty() => card.text.clone_from(text),
                RecordValue::Person(name) if card.person.is_none() => {
                    card.person = Some(name.clone());
                }
                RecordValue::Date(day) if due == Some(&field.id) => {
                    card.due = Date::from_day_number(*day);
                }
                RecordValue::Tasks(tasks) if card.tasks.is_empty() => {
                    card.tasks.clone_from(tasks);
                }
                RecordValue::Tasks(_) => rest.push(words),
                _ => rest.push(format!("{}: {words}", field.name)),
            }
        }
        let text = std::mem::take(&mut card.text);
        rest.insert(0, text);
        rest.retain(|part| !part.is_empty());
        card.text = rest.join("\n");
        card
    }
}
