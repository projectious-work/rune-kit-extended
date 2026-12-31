//! How the user moves through a calendar: days, times, modes and appointments (`CHR-020` to
//! `CHR-024`).

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::link::Link;
use super::state::{AGENDA_DAYS, ScheduleEvent, ScheduleMode, ScheduleState};
use super::words::MINUTE_MS;
use crate::model::schedule::Occurrence;
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;

pub(super) type Ties<S> = Link<S, ScheduleState>;

impl<S: 'static> Ties<S> {
    /// The slot or the day of the cursor in words.
    pub(super) fn slot_name(&self, state: &ScheduleState, day: i64, minute: Option<u16>) -> String {
        let words = &self.words;
        let own = &words.own;
        let start = day * DAY_MS + i64::from(minute.unwrap_or(0)) * MINUTE_MS;
        let slot = i64::from(state.look.get().slot) * MINUTE_MS;
        let end = if minute.is_some() {
            start + slot
        } else {
            start + DAY_MS
        };
        let mut parts = vec![words.full_day(day)];
        if let Some(minute) = minute {
            let time = (words.times)(minute);
            parts = vec![fill(&own.slot, &[("day", &parts[0]), ("time", &time)])];
            if state.calendar.is_some() && !state.works(day, minute) {
                parts.push(own.outside.clone());
            }
        } else if self.today(state) == Some(day) {
            parts.push(words.base.gantt_today.clone());
        }
        let here = state.at(start, end);
        if !here.is_empty() {
            parts.push(words.count(here.len()));
            parts.push(words.titles(state.schedule(), &here));
        }
        parts.join(", ")
    }

    pub(super) fn today(&self, state: &ScheduleState) -> Option<i64> {
        let now = state.zone().wall_millis(self.now?);
        Some(now.div_euclid(DAY_MS))
    }

    /// Moves the cursor, says where it is and reports it.
    pub(super) fn go(&self, s: &mut S, day: i64, minute: u16, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let was = (state.day, state.minute);
        let left = state.left;
        state.leave_for(day);
        state.minute = state.slot_of(minute);
        if (state.day, state.minute) == was && left == state.left {
            return;
        }
        // An appointment stays chosen only while the cursor is on it.
        let [start, end] = state.slot();
        let chosen = state.desk.selected.clone();
        let on = |o: &Occurrence| Some(&o.id) == chosen.as_ref();
        let hours = state.is_hours().then_some(state.minute);
        let gone = chosen.is_some() && !state.at(start, end).iter().any(on);
        if let Some((key, [x, y])) = state.reveal_slot() {
            tx.scroll_to_instant(key, x, y);
        }
        let state = (self.get)(s);
        let (date, minute) = (state.date(), state.minute);
        tx.announce(self.slot_name(state, state.day, hours), LiveRegion::Polite);
        if gone {
            self.select(s, None, tx);
        }
        if let Some(date) = date {
            self.send(s, ScheduleEvent::CursorMoved { date, minute }, tx);
        }
    }

    pub(super) fn set_mode(&self, s: &mut S, mode: ScheduleMode, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.mode != mode {
            state.set_mode(mode);
            self.send(s, ScheduleEvent::ModeChanged(mode), tx);
        }
    }

    /// Shows one day by hours, or as a list from the view of a day.
    pub(super) fn open_day(&self, s: &mut S, day: i64, tx: &mut Tx) {
        let minute = (self.get)(s).minute;
        self.keep_focus(s, tx);
        self.go(s, day, minute, tx);
        let mode = match (self.get)(s).mode {
            ScheduleMode::Day => ScheduleMode::Agenda,
            _ => ScheduleMode::Day,
        };
        self.set_mode(s, mode, tx);
    }

    /// What was before or follows, as far as the mode shows.
    pub(super) fn page(&self, s: &mut S, by: i64, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let step = match state.mode {
            ScheduleMode::Day => by,
            ScheduleMode::Week | ScheduleMode::WorkWeek => {
                let look = state.look.get();
                by * if look.full { 7 } else { look.days }
            }
            ScheduleMode::Agenda => by * AGENDA_DAYS,
            ScheduleMode::Month => state.months_later(by) - state.day,
            ScheduleMode::Year => state.months_later(12 * by) - state.day,
        };
        if state.mode == ScheduleMode::Agenda {
            state.offset = 0.0;
        }
        let (day, left) = (state.day + step, state.left + step);
        if Date::from_day_number(day).is_some() && Date::from_day_number(left).is_some() {
            if matches!(
                state.mode,
                ScheduleMode::Week | ScheduleMode::WorkWeek | ScheduleMode::Agenda
            ) {
                state.left = left;
            }
            let minute = state.minute;
            self.go(s, day, minute, tx);
        }
    }

    /// Chooses the appointment after or before the chosen one, or the nearest to the cursor.
    fn beside(&self, s: &mut S, by: isize, tx: &mut Tx) {
        let state = (self.get)(s);
        let found = state.found();
        let all = &found.occurrences;
        let chosen = state.selected();
        let at = chosen.and_then(|id| all.iter().position(|o| o.id == *id));
        let [cursor, _] = state.slot();
        let next = match at {
            Some(at) => at.checked_add_signed(by),
            None if by > 0 => all
                .iter()
                .position(|o| o.when.wall(state.zone())[1] > cursor),
            None => all
                .iter()
                .rposition(|o| o.when.wall(state.zone())[0] < cursor),
        };
        let Some(next) = next.and_then(|at| all.get(at)) else {
            return;
        };
        self.choose(s, &next.clone(), tx);
    }

    /// Chooses an appointment, puts the cursor on it and says it.
    pub(super) fn choose(&self, s: &mut S, next: &Occurrence, tx: &mut Tx) {
        let mode = (self.get)(s).mode;
        (self.get_mut)(s).cursor_to(next);
        let now = (self.get)(s).mode;
        if now != mode {
            self.send(s, ScheduleEvent::ModeChanged(now), tx);
        }
        self.select(s, Some(next.id.clone()), tx);
        let desk = &(self.get)(s).desk;
        let marks = desk.marks(&next.id, &self.locked);
        let said = self
            .words
            .occurrence(&desk.schedule, &desk.zone, next, marks);
        tx.announce(said, LiveRegion::Polite);
    }

    /// Enter: opens the chosen appointment, chooses the one at the cursor or asks for a new one.
    pub(super) fn enter(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        if let Some(id) = state.selected().cloned() {
            self.activate(s, &id, tx);
            return;
        }
        match state.mode {
            ScheduleMode::Year | ScheduleMode::Month => {
                let day = state.day;
                self.open_day(s, day, tx);
            }
            ScheduleMode::Agenda => self.beside(s, 1, tx),
            _ => {
                let [start, end] = state.slot();
                match state.at(start, end).first() {
                    Some(first) => self.choose(s, &first.clone(), tx),
                    None => self.request(s, tx),
                }
            }
        }
    }

    /// Asks for an appointment in the slot of the cursor.
    pub(super) fn request(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let when = state.desk.time_of(state.slot());
        if let Some(when) = when.filter(|_| self.editable) {
            let when = if self.layered {
                self.new_time(s, when)
            } else {
                when
            };
            self.begin_new(s, when, false, tx);
        }
    }

    /// The keys of the calendar. `false` leaves a key to what is around it.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.alt {
            return false;
        }
        if mods.cmd || mods.ctrl {
            return match &event.key {
                Key::Text(letter) => self.command(s, letter, tx),
                _ => false,
            };
        }
        if self.edit_key(s, event, None, tx) {
            return true;
        }
        let state = (self.get)(s);
        let look = state.look.get();
        let (day, minute, mode) = (state.day, state.minute, state.mode);
        let hours = state.is_hours();
        let list = mode == ScheduleMode::Agenda;
        let week = crate::model::plan::week_start(day, look.first);
        let later = |by: i32| (i32::from(minute) + by).clamp(0, 1_439) as u16;
        let slot = i32::from(look.slot);
        match &event.key {
            Key::Up if list => self.beside(s, -1, tx),
            Key::Down if list => self.beside(s, 1, tx),
            Key::Left => self.go(s, state.beside_day(-1), minute, tx),
            Key::Right => self.go(s, state.beside_day(1), minute, tx),
            Key::Up if hours => self.go(s, day, later(-slot), tx),
            Key::Down if hours => self.go(s, day, later(slot), tx),
            Key::Up => self.go(s, day - 7, minute, tx),
            Key::Down => self.go(s, day + 7, minute, tx),
            Key::Home if hours => {
                let morning = state.morning();
                self.go(s, day, morning, tx);
            }
            Key::End if hours => self.go(s, day, 1_439, tx),
            Key::Home => self.go(s, week, minute, tx),
            Key::End => self.go(s, week + 6, minute, tx),
            Key::PageUp => self.page(s, -1, tx),
            Key::PageDown => self.page(s, 1, tx),
            Key::Enter => self.enter(s, tx),
            Key::Text(c) => return self.letter(s, c, tx),
            _ => return false,
        }
        true
    }

    fn letter(&self, s: &mut S, letter: &str, tx: &mut Tx) -> bool {
        match letter.to_lowercase().as_str() {
            " " => self.enter(s, tx),
            "n" => self.beside(s, 1, tx),
            "p" => self.beside(s, -1, tx),
            "t" => self.go_today(s, tx),
            "1" => self.set_mode(s, ScheduleMode::Day, tx),
            "2" => self.set_mode(s, ScheduleMode::WorkWeek, tx),
            "3" => self.set_mode(s, ScheduleMode::Week, tx),
            "4" => self.set_mode(s, ScheduleMode::Month, tx),
            "5" => self.set_mode(s, ScheduleMode::Agenda, tx),
            "6" => self.set_mode(s, ScheduleMode::Year, tx),
            _ => return false,
        }
        true
    }

    pub(super) fn go_today(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(now) = self.now.map(|now| state.zone().wall_millis(now)) else {
            return;
        };
        let minute = (now.rem_euclid(DAY_MS) / MINUTE_MS) as u16;
        let day = now.div_euclid(DAY_MS);
        if state.mode == ScheduleMode::Agenda {
            let state = (self.get_mut)(s);
            (state.left, state.offset) = (day, 0.0);
        }
        self.go(s, day, minute, tx);
    }
}

impl ScheduleState {
    /// What takes place between two wall-clock times in the days shown.
    pub(super) fn at(&self, start: i64, end: i64) -> Vec<Occurrence> {
        let found = self.found();
        let here = found.occurrences.iter().filter(|o| {
            let [a, b] = o.when.wall(self.zone());
            a < end && b.max(a + 1) > start
        });
        here.cloned().collect()
    }

    /// The day before or after the cursor. In a week of working days the others are left out.
    fn beside_day(&self, by: i64) -> i64 {
        let look = self.look.get();
        let next = self.day + by;
        if self.mode != ScheduleMode::WorkWeek || !look.full {
            return next;
        }
        let place = (next - crate::model::plan::week_start(next, look.first)) - look.from;
        if (0..look.days).contains(&place) {
            next
        } else {
            next + by * (7 - look.days)
        }
    }

    /// Whether a slot is one of work.
    pub(super) fn works(&self, day: i64, minute: u16) -> bool {
        let (Some(calendar), Some(date)) = (&self.calendar, Date::from_day_number(day)) else {
            return true;
        };
        if !calendar.has_hours() {
            return calendar.is_working(date);
        }
        let mut intervals = calendar.intervals_on(date).iter();
        intervals.any(|i| (i.start..i.end).contains(&minute))
    }

    /// The day some months later, or the last one of that month.
    pub(super) fn months_later(&self, by: i64) -> i64 {
        let Some(date) = self.date() else {
            return self.day;
        };
        let months = i64::from(date.year()) * 12 + i64::from(date.month()) - 1 + by;
        let year = i16::try_from(months.div_euclid(12)).unwrap_or(date.year());
        let month = (months.rem_euclid(12) + 1) as i8;
        let day = (1..=date.day()).rev();
        let mut day = day.filter_map(|day| Date::new(year, month, day));
        day.next().map_or(self.day, Date::day_number)
    }
}
