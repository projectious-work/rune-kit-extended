//! The fields for several lines, a list that opens and a date (`forms-and-validation@v2`), on Rune
//! Kit's `TextArea`, `Select` and `DateField`.

use std::rc::Rc;

use rune::{El, TextEdit, Tx, col};
use rune_kit::{
    DateField, DateFieldState, DateOrder, DateSegment, DateValue, Kit, Select, SelectAppearance,
    SelectOption, SelectState, TextArea, TextInput, Weekday,
};

use super::pages::Done;
use super::{Edits, Form, Handler, Host};
use crate::model::base::{Id, effort};
use crate::model::form::{
    ChoiceOption, FieldState, FieldValue, FormEvent, Number, NumberFormat, NumberRules,
    format_number, read_number,
};
use crate::view::messages::{DateStyle, InputMessages, Locale};
use crate::view::patterns::number_format;

/// The least and most lines of a field for several lines before it scrolls.
pub(in crate::view::patterns) const LINES: (usize, usize) = (3, 8);
/// The identity of the entry without a choice in the list of Rune Kit. No option can have it: the
/// identities of options are escaped.
const NONE: &str = "none/";

/// What a control of these kinds says about itself.
pub(super) struct Said {
    /// The key of the field.
    pub(super) key: String,
    /// The label, marked if the field is required.
    pub(super) label: String,
    pub(super) invalid: bool,
}

/// The text of a date field: the day, or what is there of it, or nothing.
pub(in crate::view::patterns) fn text_of(state: &DateFieldState) -> String {
    if let Some(day) = state.value() {
        return format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day());
    }
    if !state.has_draft() {
        return String::new();
    }
    let part = |segment| {
        let draft = state.draft(segment);
        draft.map_or_else(|| "?".to_owned(), |n| n.to_string())
    };
    let parts = [DateSegment::Year, DateSegment::Month, DateSegment::Day].map(part);
    parts.join("-")
}

/// Shows `value` in the date field. A text that the field gave itself keeps what the user is
/// typing.
pub(in crate::view::patterns) fn show_date(state: &mut DateFieldState, value: &str) {
    if text_of(state) == value {
        return;
    }
    let mut parts = value.splitn(3, '-');
    let mut part = || parts.next().unwrap_or_default();
    let (year, month, day) = (part().parse(), part().parse(), part().parse());
    let day = match (year, month, day) {
        (Ok(year), Ok(month), Ok(day)) => DateValue::new(year, month, day),
        _ => None,
    };
    *state = DateFieldState::new(day);
}

/// A day as the user's calendar writes it; any other text stays as it is.
pub(super) fn written_day(kit: &Kit, day: &str) -> String {
    let mut parts = day.splitn(3, '-');
    let (Some(year), Some(month), Some(of_month)) = (parts.next(), parts.next(), parts.next())
    else {
        return day.to_owned();
    };
    let style = kit.ext::<DateStyle>();
    let parts = match style.order {
        DateOrder::Dmy => [of_month, month, year],
        DateOrder::Mdy => [month, of_month, year],
        _ => [year, month, of_month],
    };
    parts.join(&style.separator.to_string())
}

/// A number with the separators of the user; a text that is none stays as it is.
pub(super) fn written_number(value: &str, format: &NumberFormat) -> String {
    Number::parse(value).map_or_else(|| value.to_owned(), |n| format_number(n, format))
}

/// The value of what was typed for a number. A text that is none gets a sign before it, so that it
/// never reads as another number: `1.5` is none where the comma separates.
pub(super) fn number_value(typed: &str, format: &NumberFormat) -> String {
    match read_number(typed, format, &NumberRules::default()) {
        Ok(number) => number.map_or_else(String::new, |n| n.to_string()),
        Err(_) => format!("?{typed}"),
    }
}

/// The first day of the week in the calendar.
pub(in crate::view::patterns) fn first_day(locale: &Locale) -> Weekday {
    #[cfg(feature = "planning")]
    {
        use crate::model::time::Weekday as Day;
        match locale.first_day_of_week {
            Day::Monday => Weekday::Monday,
            Day::Tuesday => Weekday::Tuesday,
            Day::Wednesday => Weekday::Wednesday,
            Day::Thursday => Weekday::Thursday,
            Day::Friday => Weekday::Friday,
            Day::Saturday => Weekday::Saturday,
            Day::Sunday => Weekday::Sunday,
        }
    }
    // `Locale` knows the first day only where the planning views need it.
    #[cfg(not(feature = "planning"))]
    {
        let _ = locale;
        Weekday::Monday
    }
}

/// Reports the text of the date field if it differs from the one that was reported last.
fn date_changed<S>(s: &mut S, edits: &Edits<S>, id: &Id, handler: &Handler<S>, tx: &mut Tx) {
    let edits = edits(s);
    let text = text_of(edits.dates.entry(id.clone()).or_default());
    if edits.told.get(id).is_some_and(|told| *told == text) {
        return;
    }
    edits.told.insert(id.clone(), text.clone());
    let event = FormEvent::Changed(id.clone(), FieldValue::Text(text));
    handler(s, event, tx);
}

impl<S: 'static> Host<S> {
    pub(super) fn wire_lines(&self, area: TextArea, id: &Id, done: Done) -> TextArea {
        let (edits, values, ends) = (
            Rc::clone(&self.edits),
            Rc::clone(&self.edits),
            Rc::clone(&self.edits),
        );
        let (edit_id, change_id, left_id) = (id.clone(), id.clone(), id.clone());
        let (change, left) = (Rc::clone(&self.handler), Rc::clone(&self.handler));
        let submit = Rc::clone(&self.handler);
        area.on_edit(move |s: &mut S| edits(s).edit_mut(&edit_id))
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let value = FieldValue::Text(values(s).edit_mut(&change_id).text.clone());
                change(s, FormEvent::Changed(change_id.clone(), value), tx);
            })
            // Enter breaks the line; with Ctrl or Cmd it submits.
            .on_submit(move |s: &mut S, tx: &mut Tx| {
                done.carry_out(s, &submit, &ends, tx);
            })
            .on_focus_change(move |s: &mut S, focused, tx| {
                if !focused {
                    left(s, FormEvent::Left(left_id.clone()), tx);
                }
            })
    }

    pub(super) fn wire_list(
        &self,
        list: Select,
        id: &Id,
        options: &[ChoiceOption],
        state: &SelectState,
    ) -> Select {
        let handler = Rc::clone(&self.handler);
        let (edits, open_id, id) = (Rc::clone(&self.edits), id.clone(), id.clone());
        let options: Rc<[Id]> = options.iter().map(|o| o.id.clone()).collect();
        list.on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
            let option = options.iter().find(|o| o.key_part() == chosen);
            let value = FieldValue::Choice(option.cloned());
            handler(s, FormEvent::Changed(id.clone(), value), tx);
        })
        .open_state(state, move |s: &mut S| {
            edits(s).lists.entry(open_id.clone()).or_default()
        })
    }

    pub(super) fn wire_date(&self, field: DateField, id: &Id) -> DateField {
        let edits = || Rc::clone(&self.edits);
        let (shows, changes, commits, leaves) = (edits(), edits(), edits(), edits());
        let (edit_id, change_id, commit_id, left_id) =
            (id.clone(), id.clone(), id.clone(), id.clone());
        let change = Rc::clone(&self.handler);
        let commit = Rc::clone(&self.handler);
        let left = Rc::clone(&self.handler);
        field
            .on_edit(move |s: &mut S| shows(s).dates.entry(edit_id.clone()).or_default())
            .on_change_tx(move |s: &mut S, _, tx| {
                date_changed(s, &changes, &change_id, &change, tx);
            })
            .on_commit_tx(move |s: &mut S, _, tx| {
                date_changed(s, &commits, &commit_id, &commit, tx);
            })
            .on_focus_change(move |s: &mut S, focused, tx| {
                let open = |s: &mut S| {
                    let field = leaves(s).dates.get(&left_id);
                    field.is_some_and(DateFieldState::is_picker_open)
                };
                // The calendar belongs to the field: who opens it has not left the field.
                if !focused && !open(s) {
                    date_changed(s, &leaves, &left_id, &left, tx);
                    left(s, FormEvent::Left(left_id.clone()), tx);
                }
            })
    }
}

impl<S: 'static> Host<S> {
    pub(super) fn wire_number(
        &self,
        input: TextInput,
        id: &Id,
        format: NumberFormat,
        done: Done,
    ) -> TextInput {
        let edits = || Rc::clone(&self.edits);
        let (shows, values, ends) = (edits(), edits(), edits());
        let (edit_id, change_id, left_id) = (id.clone(), id.clone(), id.clone());
        let handler = || Rc::clone(&self.handler);
        let (change, submit, left) = (handler(), handler(), handler());
        input
            .on_edit(move |s: &mut S| {
                let edits = shows(s);
                let unwritten = edits.unwritten.remove(&edit_id);
                let edit = edits.edit_mut(&edit_id);
                if unwritten {
                    edit.replace_text(written_number(&edit.text, &format));
                }
                edit
            })
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let edits = values(s);
                let value = number_value(&edits.edit_mut(&change_id).text, &format);
                edits.told.insert(change_id.clone(), value.clone());
                let value = FieldValue::Text(value);
                change(s, FormEvent::Changed(change_id.clone(), value), tx);
            })
            .on_submit(move |s: &mut S, tx: &mut Tx| done.carry_out(s, &submit, &ends, tx))
            .on_focus_change(move |s: &mut S, focused, tx| {
                if !focused {
                    left(s, FormEvent::Left(left_id.clone()), tx);
                }
            })
    }
}

impl Form<'_> {
    /// The control of a number, in the separators of the user.
    pub(super) fn number(&self, kit: &Kit, field: &FieldState, said: Said, done: Done) -> El {
        let id = &field.spec().id;
        let format = number_format(kit);
        let empty = TextEdit::default();
        let mut edit = self.edits.texts.get(id).unwrap_or(&empty);
        let written;
        if self.edits.unwritten.contains(id) {
            let mut shown = edit.clone();
            shown.replace_text(written_number(&edit.text, &format));
            written = shown;
            edit = &written;
        }
        let input = TextInput::new(edit)
            .label(said.label)
            .width(None)
            .invalid(said.invalid)
            .required(field.spec().is_required());
        match &self.wire {
            Some(wire) => wire.number(input, id, format, done).build(kit),
            None => input.disabled(true).build(kit),
        }
    }

    /// The control of a field for several lines.
    pub(super) fn lines(&self, kit: &Kit, field: &FieldState, said: Said, done: Done) -> El {
        let id = &field.spec().id;
        let empty = TextEdit::default();
        let area = TextArea::new(self.edits.texts.get(id).unwrap_or(&empty))
            .label(said.label)
            .width(None)
            .auto_grow(LINES.0, LINES.1)
            .return_inserts_newline(true)
            .invalid(said.invalid)
            .required(field.spec().is_required());
        match &self.wire {
            Some(wire) => wire.lines(area, id, done).build(kit),
            None => area.disabled(true).build(kit),
        }
    }

    /// The control of a list that opens; the list itself goes into `layer`.
    pub(super) fn list(
        &self,
        kit: &Kit,
        field: &FieldState,
        options: &[ChoiceOption],
        said: Said,
        layer: &mut Vec<El>,
    ) -> El {
        let id = &field.spec().id;
        let messages = kit.ext::<InputMessages>();
        let mut shown = Vec::with_capacity(options.len() + 1);
        if !field.spec().is_required() {
            shown.push(SelectOption::new(NONE, messages.list_none.clone()));
        }
        let named = options.iter();
        shown.extend(named.map(|o| SelectOption::new(o.id.key_part(), effort::name(&o.label))));
        let chosen = match field.value() {
            FieldValue::Choice(Some(option)) => Some(option.key_part()),
            _ => None,
        };
        let list = Select::options(format!("{}/list", said.key), &shown)
            .appearance(SelectAppearance::Field)
            .fill()
            .label(said.label)
            .placeholder(messages.list_placeholder.clone())
            .press_on_return(true)
            .current(chosen.as_deref())
            .invalid(said.invalid);
        let list = match &self.wire {
            Some(wire) => {
                let closed = SelectState::default();
                let state = self.edits.lists.get(id).unwrap_or(&closed);
                wire.list(list, id, options, state)
            }
            None => list.disabled(true),
        };
        // The list finds its place by the key of the control, so the key of the field is around it.
        col().w_full().child(list.build(kit, layer))
    }

    /// The control of a date; the calendar goes into `layer`.
    pub(super) fn date(
        &self,
        kit: &Kit,
        field: &FieldState,
        said: Said,
        layer: &mut Vec<El>,
    ) -> El {
        let id = &field.spec().id;
        let style = kit.ext::<DateStyle>();
        let empty = DateFieldState::empty();
        let date = DateField::new(self.edits.dates.get(id).unwrap_or(&empty))
            .key(format!("{}/date", said.key))
            .label(said.label)
            .labels(kit.ext::<InputMessages>().date_labels())
            .date_order(style.order)
            .separator(style.separator.encode_utf8(&mut [0; 4]))
            .first_day_of_week(first_day(&kit.ext::<Locale>()))
            .width(None)
            .invalid(said.invalid);
        let date = match &self.wire {
            Some(wire) => wire.date(date, id),
            None => date.disabled(true),
        };
        col().w_full().child(date.build(kit, layer))
    }
}
