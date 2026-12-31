//! What buttons, keys and the pointer do with a list. Each act changes the list, what the user does in
//! it, or both, and needs no window.

use super::plan::START;
use rune::TextEdit;

use crate::model::base::Id;
use crate::model::canvas::{
    CardTask, FieldKind, FilterTest, Hue, Layout, RecordChoice, RecordFilter, RecordSort,
    RecordValue, Records, TimeScale,
};
use crate::view::messages::CanvasRecordsMessages;

/// A field of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub(super) record: Id,
    pub(super) field: Id,
}

/// What a text field writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// The title of the list.
    Title,
    /// A field of a record.
    Cell(Spot),
    /// The name of a field.
    Field(Id),
    /// The name of a choice.
    Choice(Id, Id),
    /// The most records of the column of a choice.
    Limit(Id, Id),
    /// The rule of the column of a choice.
    Rule(Id, Id),
    /// A step of a record, by its place; behind the last one a new one.
    Step(Spot, usize),
    /// A new choice, which a record gets at once where it is for one.
    NewChoice(Id, Option<Id>),
    /// The text that a field has to hold to be seen, or its least value.
    Low(Id),
    /// The greatest value.
    High(Id),
}

/// A text that is being written.
#[derive(Debug)]
pub(super) struct Draft {
    pub(super) what: What,
    pub(super) edit: TextEdit,
    /// Whether it cannot be what it is for, such as letters in a number.
    pub(super) wrong: bool,
}

/// What stands open over the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Open {
    /// Columns, sections, order and filters.
    View,
    /// A field with its kind and its choices.
    Field(Id),
    /// A choice as a column: its name, its color, its limit and its rule.
    Column(Id, Id),
    /// All fields of a record.
    Sheet(Id),
}

/// The state of a list that the user has gone into.
#[derive(Debug, Default)]
pub(in crate::view) struct RecordsState {
    pub(super) at: Option<Spot>,
    pub(super) draft: Option<Draft>,
    pub(super) open: Option<Open>,
    /// The field of a record whose choices or days stand open.
    pub(super) pick: Option<Spot>,
    /// A day in the month that shows there.
    pub(super) month: i64,
    /// The field whose filter shows.
    pub(super) test: Option<Id>,
    pub(super) grab: Option<super::pointer::Grab>,
    /// How far the list has been scrolled, and the size of what shows.
    pub(super) scroll: [f32; 4],
    /// Whether the list has taken the keys.
    pub(super) here: bool,
    /// How numbers are written, for a text that is finished when the user leaves.
    pub(super) decimal: Option<char>,
}

impl RecordsState {
    /// The entry that the user is at.
    pub(in crate::view) fn chosen(&self) -> Option<&Id> {
        self.at.as_ref().map(|at| &at.record)
    }
}

/// What can be done.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Act {
    /// Fills an empty list.
    Start,
    /// Adds a field with the usual states and takes it for the columns.
    AddState,
    /// Adds a start and an end and takes them for the time line.
    AddDays,
    Layout(Layout),
    Open(Option<Open>),
    Select(Spot),
    /// Writes a text, beginning with this one or with what is there.
    Write(What, Option<String>),
    Finish,
    /// Forgets what is being written, or closes what is open.
    Escape,
    /// Does with a field of a record what its kind asks for: writes, chooses or ticks.
    Use(Spot),
    Set(Spot, Option<RecordValue>),
    /// Ticks a step of a record, or takes that back.
    Tick(Spot, usize),
    RemoveStep(Spot, usize),
    Month(i64),
    /// Adds a record with these values, behind another one or at the end, and writes its name.
    Add(Vec<(Id, RecordValue)>, Option<Id>),
    Duplicate(Id),
    Remove(Id),
    AddField,
    Kind(Id, FieldKind),
    MoveField(Id, i32),
    RemoveField(Id),
    Color(Id, Id),
    MoveChoice(Id, Id, i32),
    RemoveChoice(Id, Id),
    Columns(Id),
    Sections(Option<Id>),
    Estimate(Option<Id>),
    Span(usize, Option<Id>),
    Scale(TimeScale),
    /// Orders by a field: rising, then falling, then not at all.
    Sort(Id),
    /// Shows or hides the filter of a field.
    Test(Id),
    /// Lets records with this value be seen, or takes that back.
    Allow(Id, Option<RecordValue>),
    ClearFilters,
    /// Moves the days of a record: its start and its end by these days.
    Shift(Id, [i64; 2]),
    /// Moves a record to another place with the values that it has there.
    Move(Id, Vec<(Id, Option<RecordValue>)>, Option<Id>),
}

/// What an act needs to know of the theme.
pub(super) struct Words<'a> {
    pub(super) messages: &'a CanvasRecordsMessages,
    /// The sign before the places of a number.
    pub(super) decimal: char,
    /// The day that it is, if the canvas says it.
    pub(super) today: Option<i64>,
}

impl RecordsState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(
        &mut self,
        list: &Records,
    ) -> Option<(Records, Option<[f32; 2]>)> {
        let mut new = list.clone();
        let decimal = self.decimal.unwrap_or('.');
        self.take_draft(&mut new, decimal);
        self.draft = None;
        (new != *list).then_some((new, None))
    }

    /// Puts what was written where it belongs. A text that cannot be there stays open and says so.
    fn take_draft(&mut self, list: &mut Records, decimal: char) -> bool {
        let Some(mut draft) = self.draft.take() else {
            return true;
        };
        let text = draft.edit.text.to_string();
        let done = match &draft.what {
            What::Title => {
                let old = std::mem::replace(&mut list.title, text.trim().to_owned());
                // A list has a limit for all its texts.
                if list.title.len() > crate::model::canvas::TEXT {
                    list.title = old;
                }
                true
            }
            What::Cell(spot) => match list.field(&spot.field) {
                Some(field) => match field.read(&text, decimal) {
                    Ok(value) => list.set(&spot.record, &spot.field, value).is_ok(),
                    Err(_) => false,
                },
                None => true,
            },
            What::Field(field) => {
                let name = text.trim();
                name.is_empty() || list.rename_field(field, name).is_ok()
            }
            What::Choice(field, choice) => {
                let old = list.field(field).and_then(|f| f.choice(choice)).cloned();
                match old {
                    Some(mut choice) if !text.trim().is_empty() => {
                        text.trim().clone_into(&mut choice.name);
                        list.set_choice(field, choice).is_ok()
                    }
                    _ => true,
                }
            }
            What::Limit(field, choice) => {
                let short = text.trim();
                let limit = short.parse::<u32>().ok();
                (short.is_empty() || limit.is_some())
                    && change_choice(list, field, choice, |choice| choice.limit = limit)
            }
            What::Rule(field, choice) => change_choice(list, field, choice, |choice| {
                text.trim().clone_into(&mut choice.rule);
            }),
            What::Step(spot, at) => change_steps(list, spot, |steps| {
                let text = text.trim().to_owned();
                match steps.get_mut(*at) {
                    Some(step) if !text.is_empty() => step.text = text,
                    None if !text.is_empty() => steps.push(CardTask { text, done: false }),
                    _ => {}
                }
            }),
            What::NewChoice(field, record) => match list.add_choice(field, &text) {
                Ok(choice) => record.as_ref().is_none_or(|record| {
                    let value = Some(RecordValue::Choice(choice));
                    self.pick = None;
                    list.set(record, field, value).is_ok()
                }),
                Err(_) => true,
            },
            What::Low(field) | What::High(field) => {
                let high = matches!(draft.what, What::High(_));
                test_text(list, field, high, &text, decimal)
            }
        };
        if !done {
            draft.wrong = true;
            self.draft = Some(draft);
        }
        done
    }

    /// Begins to write.
    fn write(&mut self, list: &Records, what: What, text: Option<String>, decimal: char) {
        let there = match &what {
            What::Title => list.title.clone(),
            What::Cell(spot) => {
                let value = list.record(&spot.record);
                let value = value.and_then(|record| record.values.get(&spot.field));
                match (list.field(&spot.field), value) {
                    (Some(field), Some(value)) => field.write(value, decimal),
                    _ => String::new(),
                }
            }
            What::Field(field) => list.field(field).map_or("", |f| f.name.as_str()).to_owned(),
            What::Choice(field, choice) => {
                let choice = list.field(field).and_then(|f| f.choice(choice));
                choice.map_or("", |c| c.name.as_str()).to_owned()
            }
            What::Limit(field, choice) => {
                let choice = list.field(field).and_then(|f| f.choice(choice));
                let limit = choice.and_then(|choice| choice.limit);
                limit.map_or_else(String::new, |limit| limit.to_string())
            }
            What::Rule(field, choice) => {
                let choice = list.field(field).and_then(|f| f.choice(choice));
                choice.map_or_else(String::new, |choice| choice.rule.clone())
            }
            What::Step(spot, at) => {
                let step = steps_of(list, spot).get(*at);
                step.map_or_else(String::new, |step| step.text.clone())
            }
            What::NewChoice(..) => String::new(),
            What::Low(field) | What::High(field) => {
                test_of(list, field, matches!(what, What::High(_)), decimal)
            }
        };
        let whole = text.is_none();
        let mut edit = TextEdit::new(text.unwrap_or(there));
        let end = edit.text.len();
        edit.set_selection(if whole { 0 } else { end }, end);
        self.draft = Some(Draft {
            what,
            edit,
            wrong: false,
        });
    }

    /// Forgets what is gone from the list.
    fn tidy(&mut self, list: &Records) {
        let gone =
            |spot: &Spot| list.record(&spot.record).is_none() || list.field(&spot.field).is_none();
        if self.at.as_ref().is_some_and(gone) {
            self.at = None;
        }
        if self.pick.as_ref().is_some_and(gone) {
            self.pick = None;
        }
        let closed = match &self.open {
            Some(Open::Field(field)) => list.field(field).is_none(),
            Some(Open::Column(field, choice)) => {
                let field = list.field(field);
                field.is_none_or(|field| field.choice(choice).is_none())
            }
            Some(Open::Sheet(record)) => list.record(record).is_none(),
            _ => false,
        };
        if closed {
            self.open = None;
        }
    }

    /// Does something. What was being written is taken first.
    pub(super) fn act(&mut self, list: &mut Records, act: Act, words: &Words<'_>) {
        self.decimal = Some(words.decimal);
        if act == Act::Escape {
            // One thing after the other: the text, what it stands in, and what was opened before.
            if self.draft.take().is_none() && self.pick.take().is_none() {
                self.open = None;
            }
            return;
        }
        if !self.take_draft(list, words.decimal) {
            if act == Act::Finish {
                return;
            }
            // Something else was asked for; a text that cannot be there does not hold it up.
            self.draft = None;
        }
        self.do_now(list, act, words);
        self.tidy(list);
    }

    fn do_now(&mut self, list: &mut Records, act: Act, words: &Words<'_>) {
        match act {
            Act::Start => *list = words.messages.starter(&list.title, list.layout),
            Act::Layout(layout) => {
                list.layout = layout;
                self.pick = None;
                self.scroll = [0.0, 0.0, self.scroll[2], self.scroll[3]];
            }
            Act::Open(open) => {
                self.pick = None;
                self.test = None;
                self.open = open;
            }
            Act::Select(spot) => {
                if self.pick.as_ref() != Some(&spot) {
                    self.pick = None;
                }
                self.at = Some(spot);
            }
            Act::Write(what, text) => {
                if let What::Cell(spot) = &what {
                    self.at = Some(spot.clone());
                }
                self.write(list, what, text, words.decimal);
            }
            Act::Use(spot) => self.use_field(list, spot, words),
            Act::Set(spot, value) => {
                // The buttons offer only what the field can hold.
                let _ = list.set(&spot.record, &spot.field, value);
                self.pick = None;
                self.at = Some(spot);
            }
            Act::Month(day) => self.month = day,
            Act::Tick(spot, at) => {
                change_steps(list, &spot, |steps| {
                    if let Some(step) = steps.get_mut(at) {
                        step.done = !step.done;
                    }
                });
            }
            Act::RemoveStep(spot, at) => {
                change_steps(list, &spot, |steps| {
                    if at < steps.len() {
                        steps.remove(at);
                    }
                });
            }
            Act::Add(values, after) => self.add(list, &values, after.as_ref(), words),
            Act::Duplicate(record) => {
                if let Ok(copy) = list.duplicate(&record) {
                    self.select(list, copy);
                }
            }
            Act::Remove(record) => self.remove(list, &record),
            Act::Shift(record, by) => {
                if let Some([from, to]) = list.record(&record).and_then(|r| list.days_of(r)) {
                    let from = from.saturating_add(by[0]);
                    let to = to.saturating_add(by[1]).max(from);
                    let _ = list.set_days(&record, [from, to]);
                }
            }
            Act::Move(record, values, before) => {
                let _ = list.move_to(&record, &values, before.as_ref());
                self.select(list, record);
            }
            Act::Finish | Act::Escape => {}
            act => self.arrange(list, act, words),
        }
    }

    /// The acts on the fields and on what shows.
    fn arrange(&mut self, list: &mut Records, act: Act, words: &Words<'_>) {
        match act {
            Act::AddField => {
                let name = words.messages.new_field.as_str();
                if let Ok(field) = list.add_field(name, FieldKind::Text) {
                    self.open = Some(Open::Field(field.clone()));
                    self.pick = None;
                    self.write(list, What::Field(field), None, words.decimal);
                }
            }
            Act::Kind(field, kind) => {
                let _ = list.set_kind(&field, kind);
            }
            Act::MoveField(field, by) => {
                list.move_field(&field, by);
            }
            Act::RemoveField(field) => {
                list.remove_field(&field);
            }
            Act::Color(field, choice) => {
                let found = list.field(&field).and_then(|f| f.choice(&choice)).cloned();
                if let Some(mut choice) = found {
                    let at = Hue::ALL.iter().position(|hue| *hue == choice.color);
                    choice.color = Hue::ALL[at.map_or(0, |at| (at + 1) % Hue::ALL.len())];
                    let _ = list.set_choice(&field, choice);
                }
            }
            Act::MoveChoice(field, choice, by) => {
                list.move_choice(&field, &choice, by);
            }
            Act::RemoveChoice(field, choice) => {
                list.remove_choice(&field, &choice);
            }
            Act::AddState => {
                let kind = words.messages.states();
                if let Ok(field) = list.add_field(words.messages.status.as_str(), kind) {
                    list.columns = Some(field);
                }
            }
            Act::AddDays => {
                for (at, name) in [&words.messages.start_field, &words.messages.end_field]
                    .into_iter()
                    .enumerate()
                {
                    if let Ok(field) = list.add_field(name.as_str(), FieldKind::Date) {
                        list.span[at] = Some(field);
                    }
                }
            }
            Act::Columns(field) => list.columns = Some(field),
            Act::Sections(field) => list.sections = field,
            Act::Estimate(field) => list.estimate = field,
            Act::Span(at, field) => {
                if let Some(edge) = list.span.get_mut(at) {
                    *edge = field;
                }
            }
            Act::Scale(scale) => list.scale = scale,
            Act::Sort(field) => match list.sorts.iter().position(|s| s.field == field) {
                Some(at) if list.sorts[at].falling => {
                    list.sorts.remove(at);
                }
                Some(at) => list.sorts[at].falling = true,
                None => list.sorts.push(RecordSort {
                    field,
                    falling: false,
                }),
            },
            Act::Test(field) => {
                self.test = (self.test.as_ref() != Some(&field)).then_some(field);
            }
            Act::Allow(field, value) => allow(list, field, value),
            Act::ClearFilters => list.filters.clear(),
            _ => {}
        }
    }

    pub(super) fn select(&mut self, list: &Records, record: Id) {
        let field = match &self.at {
            Some(at) if list.layout == Layout::Table => Some(at.field.clone()),
            _ => None,
        };
        let field = field.or_else(|| list.fields().first().map(|f| f.id.clone()));
        self.at = field.map(|field| Spot { record, field });
    }

    /// Writes, chooses or ticks, as the kind of the field asks for.
    fn use_field(&mut self, list: &mut Records, spot: Spot, words: &Words<'_>) {
        let Some(field) = list.field(&spot.field) else {
            return;
        };
        let value = (list.record(&spot.record)).and_then(|record| record.values.get(&spot.field));
        match (&field.kind, value) {
            (FieldKind::Check, value) => {
                let yes = value != Some(&RecordValue::Check(true));
                let value = Some(RecordValue::Check(yes));
                let _ = list.set(&spot.record, &spot.field, value);
            }
            (FieldKind::Choice(_) | FieldKind::Tasks, _) => self.toggle_pick(&spot),
            (FieldKind::Date, value) => {
                self.month = match value {
                    Some(RecordValue::Date(day)) => *day,
                    // Near the other days of the list.
                    _ => list
                        .time_range()
                        .map_or_else(|| words.today.unwrap_or(START), |[from, _]| from + 14),
                };
                self.toggle_pick(&spot);
            }
            _ => {
                let what = What::Cell(spot.clone());
                self.write(list, what, None, words.decimal);
            }
        }
        self.at = Some(spot);
    }

    fn toggle_pick(&mut self, spot: &Spot) {
        self.pick = (self.pick.as_ref() != Some(spot)).then(|| spot.clone());
    }

    fn add(
        &mut self,
        list: &mut Records,
        values: &[(Id, RecordValue)],
        after: Option<&Id>,
        words: &Words<'_>,
    ) {
        let Ok(record) = list.add("", after) else {
            return;
        };
        for (field, value) in values {
            let _ = list.set(&record, field, Some(value.clone()));
        }
        self.pick = None;
        self.open = None;
        let Some(field) = list.fields().first().map(|f| f.id.clone()) else {
            return;
        };
        let spot = Spot { record, field };
        self.at = Some(spot.clone());
        self.write(list, What::Cell(spot), None, words.decimal);
    }

    /// Takes a record away and goes to the next one.
    fn remove(&mut self, list: &mut Records, record: &Id) {
        let shown: Vec<Id> = list.shown().map(|r| r.id.clone()).collect();
        let at = shown.iter().position(|id| id == record);
        if !list.remove(record) {
            return;
        }
        let next = at.and_then(|at| shown.get(at + 1).or_else(|| shown.get(at.checked_sub(1)?)));
        match next {
            Some(next) => self.select(list, next.clone()),
            None => self.at = None,
        }
    }
}

/// Changes a choice. `false` where the list does not allow it.
fn change_choice(
    list: &mut Records,
    field: &Id,
    choice: &Id,
    f: impl FnOnce(&mut RecordChoice),
) -> bool {
    let found = list.field(field).and_then(|f| f.choice(choice)).cloned();
    found.is_none_or(|mut choice| {
        f(&mut choice);
        list.set_choice(field, choice).is_ok()
    })
}

/// The steps in a field of a record.
pub(super) fn steps_of<'a>(list: &'a Records, spot: &Spot) -> &'a [CardTask] {
    let record = list.record(&spot.record);
    match record.and_then(|record| record.values.get(&spot.field)) {
        Some(RecordValue::Tasks(steps)) => steps,
        _ => &[],
    }
}

/// Changes the steps in a field of a record. `false` where the list does not allow it.
fn change_steps(list: &mut Records, spot: &Spot, f: impl FnOnce(&mut Vec<CardTask>)) -> bool {
    let mut steps = steps_of(list, spot).to_vec();
    f(&mut steps);
    let value = Some(RecordValue::Tasks(steps));
    list.set(&spot.record, &spot.field, value).is_ok()
}

/// Lets a value be seen or not. Without any value, all records show.
fn allow(list: &mut Records, field: Id, value: Option<RecordValue>) {
    let found = list.filters.iter().position(|f| f.field == field);
    let Some(at) = found else {
        list.filters.push(RecordFilter {
            field,
            test: FilterTest::OneOf(vec![value]),
        });
        return;
    };
    match &mut list.filters[at].test {
        FilterTest::OneOf(all) => {
            match all.iter().position(|v| *v == value) {
                Some(there) => {
                    all.remove(there);
                }
                None => all.push(value),
            }
            if all.is_empty() {
                list.filters.remove(at);
            }
        }
        test => *test = FilterTest::OneOf(vec![value]),
    }
}

/// Whether a field is searched by a text, not by a least and a greatest value.
pub(super) fn by_text(kind: &FieldKind) -> bool {
    !matches!(kind, FieldKind::Number | FieldKind::Date)
}

/// The text of a filter, or of its least or greatest value.
pub(super) fn test_of(list: &Records, field: &Id, high: bool, decimal: char) -> String {
    let filter = list.filters.iter().find(|f| f.field == *field);
    match filter.map(|filter| &filter.test) {
        Some(FilterTest::Contains(text)) => text.clone(),
        Some(FilterTest::Between(edges)) => {
            let edge = edges[usize::from(high)].as_ref();
            let of = list.field(field).zip(edge);
            of.map_or_else(String::new, |(field, edge)| field.write(edge, decimal))
        }
        _ => String::new(),
    }
}

/// Sets the text of a filter, or its least or greatest value. `false` where the text is none.
fn test_text(list: &mut Records, field: &Id, high: bool, text: &str, decimal: char) -> bool {
    let Some(of) = list.field(field) else {
        return true;
    };
    let test = if by_text(&of.kind) {
        (!text.trim().is_empty()).then(|| FilterTest::Contains(text.trim().to_owned()))
    } else {
        let Ok(edge) = of.read(text, decimal) else {
            return false;
        };
        let old = list.filters.iter().find(|f| f.field == *field);
        let mut edges = match old.map(|filter| &filter.test) {
            Some(FilterTest::Between(edges)) => edges.clone(),
            _ => [None, None],
        };
        edges[usize::from(high)] = edge;
        (edges != [None, None]).then_some(FilterTest::Between(edges))
    };
    list.filters.retain(|filter| filter.field != *field);
    if let Some(test) = test {
        list.filters.push(RecordFilter {
            field: field.clone(),
            test,
        });
    }
    true
}
