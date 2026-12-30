//! What the host keeps for a `ScheduleView`: the schedule, the time zone, what is shown and the
//! place of the cursor (`CHR-010` to `CHR-019`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::desk::{Desk, ScheduleProposal};
use super::link::{Act, Planner};
use super::words::MINUTE_MS;
use crate::model::base::{Applied, Spot};
use crate::model::plan::week_start;
use crate::model::schedule::{Found, Occurrence, OccurrenceId, Schedule, When};
use crate::model::time::{DAY_MS, Date, WorkCalendar, Zone};
use crate::view::patterns::people::with_presence;

/// The days of an agenda.
pub(super) const AGENDA_DAYS: i64 = 28;
/// The first hour shown where no hours of work are stated.
const MORNING: u16 = 8 * 60;
const DAY_MINUTES: u16 = 1_440;

/// What a [`ScheduleView`](super::ScheduleView) shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScheduleMode {
    /// One day by hours.
    Day,
    /// A week by hours, or as many of its days as have room.
    #[default]
    Week,
    /// A month by days.
    Month,
    /// The appointments of four weeks as a list.
    Agenda,
    /// The twelve months of a year.
    Year,
}

impl ScheduleMode {
    /// All of them, in the order of the buttons.
    pub const ALL: [ScheduleMode; 5] = [
        ScheduleMode::Day,
        ScheduleMode::Week,
        ScheduleMode::Month,
        ScheduleMode::Agenda,
        ScheduleMode::Year,
    ];
}

/// What the user did in a [`ScheduleView`](super::ScheduleView), once for each action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleEvent {
    /// The cursor is on another day or time.
    CursorMoved {
        /// The day in the zone of the view.
        date: Date,
        /// The minute after midnight.
        minute: u16,
    },
    /// Another mode is shown.
    ModeChanged(ScheduleMode),
    /// Another appointment is chosen, or none.
    Selected(Option<OccurrenceId>),
    /// The user asks for the chosen appointment, for example to open it.
    Activated(OccurrenceId),
    /// The user asks for a new appointment at this time.
    Requested(When),
    /// The user asks for a change.
    Proposed(ScheduleProposal),
}

/// What the last build found out about the room and the kit.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    /// The height of an hour and the width of a day, in points.
    pub(super) hour: f32,
    pub(super) day: f32,
    /// How many days a week shows.
    pub(super) days: i64,
    /// The first day of the week.
    pub(super) first: u8,
    /// The minutes of a slot.
    pub(super) slot: u16,
    /// The height of a row of the agenda.
    pub(super) line: f32,
}

/// The state of a [`ScheduleView`](super::ScheduleView).
#[derive(Clone, Debug)]
pub struct ScheduleState {
    pub(super) key: String,
    pub(super) desk: Desk,
    pub(super) label: Option<String>,
    pub(super) second: Option<(Zone, String)>,
    pub(super) calendar: Option<WorkCalendar>,
    pub(super) mode: ScheduleMode,
    pub(super) day: i64,
    pub(super) minute: u16,
    /// The first day shown, where not the whole week or month is.
    pub(super) left: i64,
    /// The size of the body, the offset of the scrolled part and its height.
    pub(super) size: [f32; 2],
    pub(super) offset: f32,
    pub(super) viewport: f32,
    /// Whether the hours were scrolled to the start of work.
    pub(super) settled: bool,
    /// Whether the view was built anew and still stands at its start, not where the user left it.
    pub(super) anew: bool,
    /// Whether the view is built with all it holds, not only with what is in view, for a picture.
    pub(super) whole: Cell<bool>,
    pub(super) look: Cell<Look>,
    found: RefCell<Option<([i64; 2], Rc<Found>)>>,
}

with_presence!(ScheduleState, desk);

impl ScheduleState {
    /// Where the user is, for the others: the appointment that they move, or the chosen one. One
    /// time of an appointment that repeats has its date as the part of the spot.
    pub fn spot(&self) -> Option<Spot> {
        self.desk.spot()
    }

    /// The state of the view with this key: a week in the time zone `zone` around the first
    /// appointment. The key names it; use another one for each view.
    pub fn new(key: impl Into<String>, schedule: Schedule, zone: Zone) -> ScheduleState {
        let days = schedule.appointments().iter();
        let day = days.map(|a| a.when().days(&zone)[0]).min().unwrap_or(0);
        ScheduleState {
            key: key.into(),
            desk: Desk::new(schedule, zone),
            label: None,
            second: None,
            calendar: None,
            mode: ScheduleMode::default(),
            day,
            minute: MORNING,
            left: day,
            size: [0.0; 2],
            offset: 0.0,
            viewport: 0.0,
            settled: false,
            anew: false,
            whole: Cell::new(false),
            look: Cell::new(Look {
                hour: 56.0,
                day: 0.0,
                days: 7,
                first: 0,
                slot: 30,
                line: 44.0,
            }),
            found: RefCell::default(),
        }
    }

    /// The schedule that is shown.
    pub fn schedule(&self) -> &Schedule {
        &self.desk.schedule
    }

    /// Shows another schedule, for example after a change. A change in progress goes on if its
    /// appointment is as it was; otherwise it ends with a message.
    pub fn set_schedule(&mut self, schedule: Schedule) {
        self.desk.set_schedule(schedule);
        self.found.replace(None);
    }

    /// The time zone in which the days and times are shown.
    pub fn zone(&self) -> &Zone {
        &self.desk.zone
    }

    /// Shows the days and times of another time zone. The appointments stay when they are.
    pub fn set_zone(&mut self, zone: Zone) {
        self.desk.draft = None;
        self.desk.zone = zone;
        self.found.replace(None);
    }

    /// Names the zone above the hours, such as "CET". Without a label nothing stands there.
    pub fn set_zone_label(&mut self, label: Option<String>) {
        self.label = label;
    }

    /// Shows the hours of a second zone beside those of the first, with its label.
    pub fn set_second_zone(&mut self, second: Option<(Zone, String)>) {
        self.second = second;
    }

    /// The days and hours of work, which stand out from the others. Without them all are alike.
    pub fn set_calendar(&mut self, calendar: Option<WorkCalendar>) {
        self.calendar = calendar;
        self.settled = false;
    }

    /// What is shown.
    pub fn mode(&self) -> ScheduleMode {
        self.mode
    }

    /// Shows a day, a week, a month, the agenda or a year.
    pub fn set_mode(&mut self, mode: ScheduleMode) {
        self.desk.draft = None;
        self.mode = mode;
        self.left = self.day;
        self.settled = false;
        self.offset = 0.0;
    }

    /// The day of the cursor.
    pub fn date(&self) -> Option<Date> {
        Date::from_day_number(self.day)
    }

    /// The minute of the cursor after midnight.
    pub fn minute(&self) -> u16 {
        self.minute
    }

    /// Goes to a day and shows it.
    pub fn show(&mut self, date: Date) {
        self.leave_for(date.day_number());
    }

    /// The first day shown and the day after the last one, for a host that loads appointments by
    /// their time.
    pub fn shown(&self) -> Option<[Date; 2]> {
        let [from, to] = self.range();
        Some([Date::from_day_number(from)?, Date::from_day_number(to)?])
    }

    /// The chosen appointment.
    pub fn selected(&self) -> Option<&OccurrenceId> {
        self.desk.selected.as_ref()
    }

    /// Chooses an appointment and shows its day. `false` if the schedule does not have it.
    pub fn go_to(&mut self, id: &OccurrenceId) -> bool {
        let Some(found) = self.desk.schedule.occurrence(id) else {
            return false;
        };
        self.desk.selected = Some(id.clone());
        self.cursor_to(&found);
        true
    }

    /// Chooses nothing.
    pub fn clear_selection(&mut self) {
        self.desk.selected = None;
    }

    /// The proposals without an answer.
    pub fn proposals(&self) -> &[ScheduleProposal] {
        &self.desk.proposals
    }

    /// The host has taken over the change. It gives the changed schedule with
    /// [`ScheduleState::set_schedule`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// The host has refused the change, for this reason.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, reason.into())
    }

    /// Whether the user is changing an appointment right now.
    pub fn is_changing(&self) -> bool {
        self.desk.draft.is_some()
    }

    /// The first day of the hours, which show `days` days.
    pub(super) fn first_day(&self) -> i64 {
        let look = self.look.get();
        match self.mode {
            ScheduleMode::Week if look.days == 7 => week_start(self.day, look.first),
            ScheduleMode::Week if self.day < self.left => self.day,
            ScheduleMode::Week if self.day >= self.left + look.days => self.day - look.days + 1,
            ScheduleMode::Week => self.left,
            _ => self.day,
        }
    }

    /// The day numbers shown, the end excluded.
    pub(super) fn range(&self) -> [i64; 2] {
        let look = self.look.get();
        match self.mode {
            ScheduleMode::Day => [self.day, self.day + 1],
            ScheduleMode::Week => [self.first_day(), self.first_day() + look.days],
            ScheduleMode::Agenda => [self.left, self.left + AGENDA_DAYS],
            ScheduleMode::Month => {
                let [from, to] = self.month_days();
                [
                    week_start(from, look.first),
                    week_start(to - 1, look.first) + 7,
                ]
            }
            ScheduleMode::Year => {
                let year = self.date().map_or(1970, Date::year);
                let day = |year| Date::new(year, 1, 1).map_or(self.day, Date::day_number);
                [day(year), day(year.saturating_add(1))]
            }
        }
    }

    /// The first day of the month of the cursor and that of the next one.
    pub(super) fn month_days(&self) -> [i64; 2] {
        month_of(self.day)
    }

    /// What takes place in the days shown, searched again only when these or the schedule change.
    pub(super) fn found(&self) -> Rc<Found> {
        let range = self.range();
        let mut kept = self.found.borrow_mut();
        if let Some((of, found)) = kept.as_ref()
            && *of == range
        {
            return Rc::clone(found);
        }
        let found = Rc::new(self.desk.schedule.within(range, &self.desk.zone));
        *kept = Some((range, Rc::clone(&found)));
        found
    }

    pub(super) fn leave_for(&mut self, day: i64) {
        if Date::from_day_number(day).is_none() {
            return;
        }
        // A day later or earlier stays in the days shown, if it can.
        let days = self.look.get().days;
        if self.mode == ScheduleMode::Agenda {
            if day < self.left || day >= self.left + AGENDA_DAYS {
                self.left = day;
                self.offset = 0.0;
            }
        } else if day < self.left {
            self.left = day;
        } else if day >= self.left + days {
            self.left = day - days + 1;
        }
        self.day = day;
    }

    /// Puts the cursor where an appointment begins.
    pub(super) fn cursor_to(&mut self, occurrence: &Occurrence) {
        let when = occurrence.when;
        let [first, after] = when.days(&self.desk.zone);
        let [from, to] = self.range();
        // One that began before what is shown is still in view.
        let day = if first < from && after > from && after <= to {
            from
        } else {
            first
        };
        self.leave_for(day);
        if !when.is_days() {
            let [start, _] = when.wall(&self.desk.zone);
            self.minute = self.slot_of((start.rem_euclid(DAY_MS) / MINUTE_MS) as u16);
        }
    }

    /// After the view was away: the offset at which the user left it, once there is room.
    pub(super) fn returning(&mut self, room: f32) -> Option<(String, [f32; 2])> {
        if !self.anew || room <= 0.0 {
            return None;
        }
        self.anew = false;
        let back = self.settled && self.offset > 0.0;
        back.then(|| (format!("{}/scroll", self.key), [0.0, self.offset]))
    }

    pub(super) fn slot_of(&self, minute: u16) -> u16 {
        let slot = self.look.get().slot.max(1);
        minute.min(DAY_MINUTES - 1) / slot * slot
    }

    /// The start and the length of the slot at the cursor.
    pub(super) fn slot(&self) -> [i64; 2] {
        let start = self.day * DAY_MS + i64::from(self.slot_of(self.minute)) * MINUTE_MS;
        [start, start + i64::from(self.look.get().slot) * MINUTE_MS]
    }

    /// The first minute of work in the days shown.
    pub(super) fn morning(&self) -> u16 {
        let [from, to] = self.range();
        let Some(calendar) = &self.calendar else {
            return MORNING;
        };
        let days = (from..to).filter_map(Date::from_day_number);
        let starts = days.filter_map(|d| calendar.intervals_on(d).first().map(|i| i.start));
        starts.min().unwrap_or(MORNING)
    }

    /// Whether the mode has hours.
    pub(super) fn is_hours(&self) -> bool {
        matches!(self.mode, ScheduleMode::Day | ScheduleMode::Week)
    }

    /// Whether an appointment stands in the line above the hours.
    pub(super) fn is_long(&self, when: &When) -> bool {
        let [start, end] = when.absolute(&self.desk.zone);
        when.is_days() || end - start >= DAY_MS
    }

    /// The offset that shows the minutes `from` to `to`, moving as little as possible.
    fn bring_in(&mut self, from: f32, to: f32) -> Option<(String, [f32; 2])> {
        if self.viewport <= 0.0 {
            return None;
        }
        let offset = self.offset.max(to - self.viewport).min(from).max(0.0);
        if offset == self.offset {
            return None;
        }
        self.offset = offset;
        Some((format!("{}/scroll", self.key), [0.0, offset]))
    }

    /// Shows the slot of the cursor.
    pub(super) fn reveal_slot(&mut self) -> Option<(String, [f32; 2])> {
        if !self.is_hours() {
            return None;
        }
        let look = self.look.get();
        let at = |minute: u16| f32::from(minute) / 60.0 * look.hour;
        let from = self.slot_of(self.minute);
        self.bring_in(at(from), at(from + look.slot))
    }
}

/// The first day of the month of a day and that of the next month.
pub(super) fn month_of(day: i64) -> [i64; 2] {
    let Some(date) = Date::from_day_number(day) else {
        return [day, day + 1];
    };
    let first = day - i64::from(date.day()) + 1;
    let next = match date.month() {
        12 => Date::new(date.year().saturating_add(1), 1, 1),
        month => Date::new(date.year(), month + 1, 1),
    };
    [first, next.map_or(first + 31, Date::day_number)]
}

impl Planner for ScheduleState {
    type Event = ScheduleEvent;
    const EXCLUSIVE: bool = false;

    fn key(&self) -> &str {
        &self.key
    }

    fn desk(&self) -> &Desk {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }

    fn step(&mut self, act: Act) {
        let quarter = super::desk::STEP_MS;
        let days = self.desk.draft.as_ref();
        let days = days.is_some_and(|d| d.occurrence.when.is_days());
        self.desk.nudge(match act {
            Act::Left => -DAY_MS,
            Act::Right => DAY_MS,
            Act::Up if !days => -quarter,
            Act::Down if !days => quarter,
            // Whole days go by weeks up and down, as the cursor does.
            Act::Up => -7 * DAY_MS,
            Act::Down => 7 * DAY_MS,
            _ => 0,
        });
        if let Some(draft) = &self.desk.draft {
            let [first, after] = draft.after.days(&self.desk.zone);
            let day = if draft.part == super::desk::Part::End {
                after - 1
            } else {
                first
            };
            self.leave_for(day);
        }
    }

    fn pull(&mut self, by: [f32; 2]) {
        let look = self.look.get();
        let days = if look.day > 0.0 {
            (by[0] / look.day).round()
        } else {
            0.0
        };
        let draft = self.desk.draft.as_ref();
        let long = draft.is_some_and(|d| self.is_long(&d.occurrence.when));
        let hours = if long {
            0.0
        } else {
            by[1] / look.hour.max(1.0)
        };
        // The end of whole days goes to the side, that of times goes down.
        let by = f64::from(days) * DAY_MS as f64 + f64::from(hours) * 3_600_000.0;
        self.desk.aim(by, super::desk::STEP_MS);
    }

    fn scroll(&self) -> [f32; 2] {
        [0.0, self.offset]
    }

    fn reveal(&mut self) -> Option<(String, [f32; 2])> {
        let look = self.look.get();
        let draft = self.desk.draft.as_ref();
        let ends = draft.is_some_and(|d| d.part == super::desk::Part::End);
        let when = draft.map(|d| d.after).or_else(|| {
            let id = self.desk.selected.as_ref()?;
            Some(self.desk.schedule.occurrence(id)?.when)
        })?;
        if self.mode == ScheduleMode::Agenda {
            let found = self.found();
            let id = self.desk.selected.as_ref()?;
            let at = found.occurrences.iter().position(|o| o.id == *id)?;
            let top = at as f32 * look.line;
            return self.bring_in(top, top + look.line);
        }
        if !self.is_hours() || self.is_long(&when) {
            return None;
        }
        let [start, end] = when.wall(&self.desk.zone);
        let day = self.day * DAY_MS;
        let at = |wall: i64| (wall - day).clamp(0, DAY_MS) as f32 / 3_600_000.0 * look.hour;
        let (mut from, mut to) = (at(start), at(end));
        // A long one cannot be shown whole; the end that changes matters.
        if to - from > self.viewport {
            if ends {
                from = to - look.hour;
            } else {
                to = from + look.hour;
            }
        }
        self.bring_in(from, to)
    }

    fn selected(id: Option<OccurrenceId>) -> ScheduleEvent {
        ScheduleEvent::Selected(id)
    }

    fn activated(id: OccurrenceId) -> ScheduleEvent {
        ScheduleEvent::Activated(id)
    }

    fn proposed(proposal: ScheduleProposal) -> ScheduleEvent {
        ScheduleEvent::Proposed(proposal)
    }
}

/// The identity of an appointment as a part of a key.
pub(super) fn part(id: &OccurrenceId) -> String {
    let date = id.date.map_or_else(String::new, |d| format!("@{d}"));
    format!("{}{date}", id.appointment.key_part())
}
