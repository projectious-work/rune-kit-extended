//! What a user does to an appointment besides moving it, and what stands over the calendar while
//! they do: the menu, the question which dates are meant, the form and the day to go to
//! (`appointment-editing`).

use std::collections::HashSet;

use rune::{LiveRegion, PointerPress, Tx};
use rune_kit::{DateFieldState, DateValue};

use super::input::Ties;
use super::sheet::{Fault, Sheet};
use super::state::{ScheduleEvent, ScheduleState};
use super::words::MINUTE_MS;
use crate::model::base::Id;
use crate::model::schedule::{
    Answer, Appointment, Busy, Occurrence, OccurrenceId, Repeat, Repeats, Rule, ScheduleEdit,
    Scope, When,
};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;

/// How long a new appointment is that has no other length, in minutes.
const NEW_MINUTES: i64 = 30;

/// What the menu is for.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Target {
    /// An appointment.
    Item(OccurrenceId),
    /// A free time.
    Free(When),
}

/// The parts of the menu that open beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Submenu {
    Busy,
    Category,
    Reminder,
    Answer,
    Mode,
    Scale,
    Remove,
}

/// One thing changed without the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Quick {
    Busy(Busy),
    Color(usize),
    Reminder(Option<u32>),
    Private(bool),
    Answer(Answer),
}

impl Quick {
    fn on(self, item: Appointment) -> Appointment {
        match self {
            Quick::Busy(busy) => item.busy(busy),
            Quick::Color(number) => item.color(number),
            Quick::Reminder(minutes) => item.reminder(minutes),
            Quick::Private(on) => item.private(on),
            Quick::Answer(answer) => item.answer(Some(answer)),
        }
    }
}

/// What is done once the dates are clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Then {
    Open,
    Change(Quick),
    Delete,
}

/// What stands over the calendar, and what was copied.
#[derive(Clone, Debug, Default)]
pub(super) struct Over {
    pub(super) menu: Option<(Target, PointerPress)>,
    pub(super) submenu: Option<Submenu>,
    /// The appointment that repeats, and what to do with some of its dates.
    pub(super) ask: Option<(OccurrenceId, Then)>,
    pub(super) sheet: Option<Box<Sheet>>,
    /// The form as it was sent, in case the host refuses it.
    pub(super) sent: Option<Box<Sheet>>,
    /// Takes what a field of a closed form still reports.
    pub(super) spare: Option<Box<Sheet>>,
    pub(super) jump: Option<DateFieldState>,
    pub(super) clip: Option<Appointment>,
    /// Where the button for the menu stands.
    pub(super) more: [f32; 4],
    /// How many identities were made.
    made: u64,
}

/// A date of the model as one of Rune Kit.
pub(super) fn to_field(day: i64) -> Option<DateValue> {
    let date = Date::from_day_number(day)?;
    let part = |part: i8| part.unsigned_abs();
    DateValue::new(date.year().into(), part(date.month()), part(date.day()))
}

/// A date of Rune Kit as the number of its day.
pub(super) fn from_field(date: DateValue) -> Option<i64> {
    let year = i16::try_from(date.year()).ok()?;
    let part = |part: u8| i8::try_from(part).ok();
    Date::new(year, part(date.month())?, part(date.day())?).map(Date::day_number)
}

impl ScheduleState {
    /// Says why the host did not take the last edit over. An edit of the form opens it again with
    /// what the user typed; otherwise the reason stands above the calendar until the user closes it.
    pub fn refuse(&mut self, reason: impl Into<String>) {
        let schedule = &self.desk.schedule;
        // A form for something that is gone would lead nowhere.
        let sent = self.over.sent.take().filter(|sheet| {
            let of = sheet.of.as_ref();
            of.is_none_or(|(id, _)| schedule.occurrence(id).is_some())
        });
        if let (Some(mut sheet), None) = (sent, &self.over.sheet) {
            sheet.refused = Some(reason.into());
            self.over.sheet = Some(sheet);
            return;
        }
        self.desk.notice = Some(super::desk::Notice::Refused(reason.into()));
    }

    /// Begins the identities of new appointments with this text instead of the key of the state. In a
    /// schedule that several people change it has to differ from window to window.
    pub fn set_new_ids(&mut self, start: impl Into<String>) {
        self.ids = start.into();
    }

    /// Whether the form of an appointment is open.
    pub fn is_editing(&self) -> bool {
        self.over.sheet.is_some()
    }

    /// Opens the form for a new appointment, filled with what `start` says. Its identity is not
    /// looked at. The host needs [`ScheduleView::build_in`](super::ScheduleView::build_in).
    pub fn begin_new(&mut self, start: &Appointment) {
        self.over.sheet = Some(Box::new(Sheet::new(start.clone(), None, &self.desk.zone)));
    }

    fn new_id(&mut self) -> String {
        self.over.made += 1;
        let wanted = format!("{}-{}", self.ids, self.over.made);
        self.desk.schedule.free_id(&wanted)
    }

    /// Whether an appointment has several dates to choose from.
    fn several(&self, id: &OccurrenceId) -> bool {
        let item = self.desk.schedule.appointment(&id.appointment);
        id.date.is_some() && item.is_some_and(|a| a.repeat().is_some())
    }

    /// The time of the slot of the cursor, or its day where there are no hours.
    pub(super) fn free_time(&self) -> Option<When> {
        if self.is_hours() {
            self.desk.time_of(self.slot())
        } else {
            When::day(self.date()?)
        }
    }
}

impl<S: 'static> Ties<S> {
    fn over<'a>(&self, s: &'a mut S) -> &'a mut Over {
        &mut (self.get_mut)(s).over
    }

    pub(super) fn close_menu(&self, s: &mut S) {
        let over = self.over(s);
        (over.menu, over.submenu) = (None, None);
    }

    /// Opens the menu of an appointment and chooses it.
    pub(super) fn item_menu(
        &self,
        s: &mut S,
        id: &OccurrenceId,
        at: Option<PointerPress>,
        tx: &mut Tx,
    ) {
        if (self.get)(s).desk.draft.is_some() {
            return;
        }
        self.keep_focus(s, tx);
        self.select(s, Some(id.clone()), tx);
        let over = self.over(s);
        // Beside the button, so that a second press on it meets no entry.
        let [x, y, width, _] = over.more;
        let at = at.unwrap_or(PointerPress { x: x + width, y });
        (over.menu, over.submenu) = (Some((Target::Item(id.clone()), at)), None);
    }

    /// Opens the menu of a free time and puts the cursor there.
    pub(super) fn free_menu(
        &self,
        s: &mut S,
        (day, minute): (i64, Option<u16>),
        at: PointerPress,
        tx: &mut Tx,
    ) {
        if (self.get)(s).desk.draft.is_some() {
            return;
        }
        self.keep_focus(s, tx);
        self.select(s, None, tx);
        let was = (self.get)(s).minute;
        self.go(s, day, minute.unwrap_or(was), tx);
        let state = (self.get)(s);
        let when = match minute {
            Some(_) => state.desk.time_of(state.slot()),
            None => Date::from_day_number(day).and_then(When::day),
        };
        let over = self.over(s);
        over.submenu = None;
        over.menu = when.map(|when| (Target::Free(when), at));
    }

    /// Does something to an appointment, after the question which dates are meant.
    pub(super) fn ask(&self, s: &mut S, id: &OccurrenceId, then: Then, tx: &mut Tx) {
        self.close_menu(s);
        if !self.edits((self.get)(s), id) {
            return;
        }
        if (self.get)(s).several(id) {
            self.over(s).ask = Some((id.clone(), then));
        } else {
            self.settle(s, (id, then), Scope::This, tx);
        }
    }

    /// Does it for these dates.
    pub(super) fn settle(
        &self,
        s: &mut S,
        (id, then): (&OccurrenceId, Then),
        scope: Scope,
        tx: &mut Tx,
    ) {
        self.over(s).ask = None;
        self.keep_focus(s, tx);
        let state = (self.get)(s);
        // The appointment may be gone or locked since the question was asked.
        let record = state.desk.schedule.record(id, scope);
        let Some(record) = record.filter(|_| self.edits(state, id)) else {
            return;
        };
        let occurrence = id.clone();
        match then {
            Then::Open => {
                let sheet = Sheet::new(record, Some((occurrence, scope)), &state.desk.zone);
                self.show_sheet(s, sheet, tx);
            }
            Then::Change(quick) => {
                self.over(s).sent = None;
                let changed = quick.on(record.clone());
                if changed != record {
                    let edit = ScheduleEdit::Replace {
                        occurrence,
                        scope,
                        record: changed,
                    };
                    self.edit(s, edit, tx);
                }
            }
            Then::Delete => {
                self.over(s).sent = None;
                self.edit(s, ScheduleEdit::Remove { occurrence, scope }, tx);
            }
        }
    }

    fn show_sheet(&self, s: &mut S, sheet: Sheet, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.over.sent = None;
        state.over.sheet = Some(Box::new(sheet));
        tx.focus(format!("{}/form/title", state.key), false);
    }

    /// Reports an edit. A message about an earlier one goes.
    fn edit(&self, s: &mut S, edit: ScheduleEdit, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.desk.notice = None;
        let replaced = matches!(edit, ScheduleEdit::Replace { .. });
        let ids = |s: &S| {
            let all = (self.get)(s).desk.schedule.appointments().iter();
            all.map(|a| a.id().clone()).collect::<HashSet<_>>()
        };
        let before = if replaced { ids(s) } else { HashSet::new() };
        self.send(s, ScheduleEvent::Edited(edit), tx);
        let state = (self.get)(s);
        if !replaced || state.selected().is_some() {
            return;
        }
        // A date that became an appointment of its own stays chosen.
        let all = state.desk.schedule.appointments().iter();
        let mut new = all.filter(|a| !before.contains(a.id()));
        if let Some(found) = new.next().and_then(|a| first_of(state, a)) {
            self.choose(s, &found, tx);
        }
    }

    /// Adds an appointment and chooses it once the host has taken it over.
    fn add(&self, s: &mut S, record: &Appointment, tx: &mut Tx) {
        let id = (self.get_mut)(s).new_id();
        let named = record.clone().named(id.clone());
        self.edit(s, ScheduleEdit::Add(named), tx);
        let state = (self.get)(s);
        let new = state.desk.schedule.appointment(&Id::new(id));
        if let Some(found) = new.and_then(|a| first_of(state, a)) {
            self.choose(s, &found, tx);
        }
    }

    /// Opens the form for a new appointment, or lets the host make it where there is no form.
    pub(super) fn begin_new(&self, s: &mut S, when: When, repeats: bool, tx: &mut Tx) {
        self.close_menu(s);
        if !self.editable {
            return;
        }
        if !self.layered {
            self.send(s, ScheduleEvent::Requested(when), tx);
            return;
        }
        let zone = (self.get)(s).desk.zone.clone();
        let mut record = Appointment::new("", "", when);
        let first = Date::from_day_number(when.days(&zone)[0]);
        if let Some(first) = first.filter(|_| repeats) {
            let rule = Rule::new(Repeats::Weekly(vec![first.weekday()]));
            record = record.repeating(Repeat::new(rule, zone.clone()));
        }
        self.show_sheet(s, Sheet::new(record, None, &zone), tx);
    }

    /// Takes the form over, or shows in it what is missing.
    pub(super) fn save(&self, s: &mut S, tx: &mut Tx) {
        let untitled = &self.words.own.untitled;
        let Some(sheet) = &mut self.over(s).sheet else {
            return;
        };
        let record = match sheet.record(untitled) {
            Ok(record) => record,
            Err(fault) => {
                sheet.fault = Some(fault);
                return;
            }
        };
        let (of, base) = (sheet.of.clone(), sheet.base.clone());
        let edit = match of {
            None => None,
            Some((occurrence, scope)) => {
                let state = (self.get)(s);
                let now = state.desk.schedule.record(&occurrence, scope);
                let Some(now) = now.filter(|_| self.edits(state, &occurrence)) else {
                    if let Some(sheet) = &mut self.over(s).sheet {
                        sheet.fault = Some(Fault::Locked);
                    }
                    return;
                };
                let merged = record.clone().merged(&base, &now);
                let edit = ScheduleEdit::Replace {
                    occurrence,
                    scope,
                    record: merged.clone(),
                };
                Some((merged != now).then_some(edit))
            }
        };
        let over = self.over(s);
        over.sent = over.sheet.take();
        self.keep_focus(s, tx);
        match edit {
            None => self.add(s, &record, tx),
            Some(Some(edit)) => self.edit(s, edit, tx),
            Some(None) => self.over(s).sent = None,
        }
        let state = (self.get)(s);
        if state.over.sheet.is_some() {
            // The host refused it.
            tx.focus(format!("{}/form/save", state.key), false);
        }
    }

    /// Copies the chosen appointment as it is on its date.
    pub(super) fn copy(&self, s: &mut S, id: &OccurrenceId, tx: &mut Tx) -> bool {
        self.close_menu(s);
        let state = (self.get_mut)(s);
        let Some(record) = state.desk.schedule.record(id, Scope::This) else {
            return false;
        };
        let said = fill(&self.words.own.copied, &[("title", record.title())]);
        state.over.clip = Some(record);
        tx.announce(said, LiveRegion::Polite);
        true
    }

    /// Copies an appointment and takes this date of it away.
    pub(super) fn cut_out(&self, s: &mut S, id: &OccurrenceId, tx: &mut Tx) {
        if self.edits((self.get)(s), id) && self.copy(s, id, tx) {
            self.settle(s, (id, Then::Delete), Scope::This, tx);
        }
    }

    /// Opens the form with the contents of an appointment for another one.
    pub(super) fn duplicate(&self, s: &mut S, id: &OccurrenceId, tx: &mut Tx) {
        self.close_menu(s);
        let state = (self.get)(s);
        let record = state.desk.schedule.record(id, Scope::This);
        if let Some(record) = record.filter(|_| self.editable && self.layered) {
            let zone = state.desk.zone.clone();
            self.show_sheet(s, Sheet::new(record, None, &zone), tx);
        }
    }

    /// Puts what was copied at a time. It keeps its length; on whole days it keeps its time of day
    /// or its days.
    pub(super) fn paste(&self, s: &mut S, at: When, tx: &mut Tx) {
        self.close_menu(s);
        let state = (self.get)(s);
        let Some(clip) = state.over.clip.clone().filter(|_| self.editable) else {
            return;
        };
        let zone = &state.desk.zone;
        let ([from, _], [to, _]) = (clip.when().wall(zone), at.wall(zone));
        let mut by = to - from;
        if at.is_days() || clip.when().is_days() {
            by = (to.div_euclid(DAY_MS) - from.div_euclid(DAY_MS)) * DAY_MS;
        }
        if let Some(when) = clip.when().moved(by, zone) {
            self.over(s).sent = None;
            self.add(s, &clip.at(when), tx);
        }
    }

    /// The keys that change appointments besides the drag.
    pub(super) fn command(&self, s: &mut S, letter: &str, tx: &mut Tx) -> bool {
        if !self.layered || (self.get)(s).desk.draft.is_some() {
            return false;
        }
        let state = (self.get)(s);
        let chosen = state.selected().cloned();
        let free = state.free_time();
        match (letter.to_lowercase().as_str(), chosen, free) {
            ("c", Some(id), _) => {
                self.copy(s, &id, tx);
            }
            ("x", Some(id), _) => self.cut_out(s, &id, tx),
            ("d", Some(id), _) => self.duplicate(s, &id, tx),
            ("v", _, Some(at)) => self.paste(s, at, tx),
            ("g", ..) => self.open_jump(s, tx),
            _ => return false,
        }
        true
    }

    /// Asks for a day to go to.
    pub(super) fn open_jump(&self, s: &mut S, tx: &mut Tx) {
        self.close_menu(s);
        let state = (self.get_mut)(s);
        state.over.jump = Some(DateFieldState::new(to_field(state.day)));
        tx.focus(format!("{}/jump/date", state.key), true);
    }

    /// Goes to the day that was given.
    pub(super) fn jump(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let minute = state.minute;
        let date = state.over.jump.as_ref().and_then(DateFieldState::value);
        let Some(day) = date.and_then(from_field) else {
            return;
        };
        self.over(s).jump = None;
        self.keep_focus(s, tx);
        self.go(s, day, minute, tx);
    }

    /// A press that began on a free slot goes over others: the time between them.
    pub(super) fn drawn(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let Some(span) = state.span.take() else {
            return;
        };
        if let Some(when) = state.desk.time_of(span.wall()) {
            self.begin_new(s, when, false, tx);
        }
    }

    /// The time for a new appointment at a free one: a slot of a finer scale is too short.
    pub(super) fn new_time(&self, s: &S, when: When) -> When {
        let zone = &(self.get)(s).desk.zone;
        let [start, end] = when.wall(zone);
        if when.is_days() || end - start >= NEW_MINUTES * MINUTE_MS {
            return when;
        }
        let by = NEW_MINUTES * MINUTE_MS - (end - start);
        when.stretched(by, 0, zone).unwrap_or(when)
    }
}

/// The first time of an appointment that can be seen.
fn first_of(state: &ScheduleState, item: &Appointment) -> Option<Occurrence> {
    let date = item.repeat().and_then(|repeat| {
        let day = item.when().wall(repeat.zone())[0].div_euclid(DAY_MS);
        Date::from_day_number(day)
    });
    let id = OccurrenceId {
        appointment: item.id().clone(),
        date,
    };
    let found = state.desk.schedule.occurrence(&id);
    found.filter(|found| state.passes(found))
}

/// The next time that the search finds: after the chosen one, or from the day of the cursor on.
pub(super) fn next_match(state: &ScheduleState) -> Option<Occurrence> {
    /// How many days are looked through.
    const AHEAD: i64 = 400;
    let zone = &state.desk.zone;
    let chosen = state.selected();
    let chosen = chosen.and_then(|id| state.desk.schedule.occurrence(id));
    let chosen = chosen.filter(|o| state.passes(o));
    let start = |o: &Occurrence| o.when.wall(zone)[0];
    let from = chosen.as_ref().map_or(state.day * DAY_MS, start);
    let day = from.div_euclid(DAY_MS);
    let found = state.look_for([day, day + AHEAD]);
    let all = found.occurrences.into_iter();
    let mut all = all.filter(|o| start(o) >= from);
    if let Some(chosen) = chosen {
        // Others may begin at the same time.
        all.find(|o| o.id == chosen.id)?;
    }
    all.next()
}
