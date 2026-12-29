//! How the user moves through the bookings by keys and buttons (`RSC-015` to `RSC-018`).

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::booking_state::{BookingEvent, BookingState, BookingZoom};
use super::link::Link;
use super::words::MINUTE_MS;
use crate::model::base::Id;
use crate::model::schedule::{Bookable, Occurrence, When};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;

pub(super) type Ties<S> = Link<S, BookingState>;

/// Whether a resource can be booked at a minute of a day.
pub(super) fn is_open(resource: &Bookable, day: i64, minute: u16) -> bool {
    let (Some(hours), Some(date)) = (resource.work_hours(), Date::from_day_number(day)) else {
        return true;
    };
    if !hours.has_hours() {
        return hours.is_working(date);
    }
    let mut intervals = hours.intervals_on(date).iter();
    intervals.any(|i| (i.start..i.end).contains(&minute))
}

impl<S: 'static> Ties<S> {
    /// A slot of a resource in words, with what takes it.
    pub(super) fn slot_name(
        &self,
        state: &BookingState,
        (row, day, minute): (usize, i64, u16),
    ) -> String {
        let words = &self.words;
        let own = &words.own;
        let Some(resource) = state.resources.get(row) else {
            return String::new();
        };
        let (full, time) = (words.full_day(day), (words.times)(minute));
        let slot = fill(&own.slot, &[("day", &full), ("time", &time)]);
        let mut parts = vec![resource.name().to_owned(), slot];
        if !is_open(resource, day, minute) {
            parts.push(own.outside.clone());
        }
        let start = day * DAY_MS + i64::from(minute) * MINUTE_MS;
        let end = start + i64::from(state.look.get().slot) * MINUTE_MS;
        let here = state.at(row, [start, end]);
        if !here.is_empty() {
            let others = words.titles(state.schedule(), &here);
            parts.push(fill(&own.taken, &[("others", &others)]));
        }
        parts.join(", ")
    }

    /// Moves the cursor to a row and a minute counted from midnight of `day`, says where it is and
    /// reports it.
    pub(super) fn go(&self, s: &mut S, row: usize, (day, minute): (i64, i64), tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let day = day + minute.div_euclid(24 * 60);
        let minute = minute.rem_euclid(24 * 60) as u16;
        let row = row.min(state.resources.len().saturating_sub(1));
        let was = (state.row, state.day, state.minute);
        let to = (row, day, state.slot_of(minute));
        if was == to || Date::from_day_number(day).is_none() {
            return;
        }
        (state.row, state.day, state.minute) = to;
        // A booking stays chosen only while the cursor is on it.
        let slot = state.slot();
        let chosen = state.selected();
        let on = |o: &Occurrence| Some(&o.id) == chosen;
        let gone = chosen.is_some() && !state.at(row, slot).iter().any(on);
        if let Some((key, [x, y])) = state.bring_in(slot, row) {
            tx.scroll_to_instant(key, x, y);
        }
        let state = (self.get)(s);
        tx.announce(self.slot_name(state, to), LiveRegion::Polite);
        let resource = state.resource().cloned();
        let (date, minute) = (state.date(), state.minute);
        if gone {
            self.select(s, None, tx);
        }
        if let (Some(resource), Some(date)) = (resource, date) {
            let event = BookingEvent::CursorMoved {
                resource,
                date,
                minute,
            };
            self.send(s, event, tx);
        }
    }

    pub(super) fn set_zoom(&self, s: &mut S, zoom: BookingZoom, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.zoom != zoom {
            state.set_zoom(zoom);
            self.send(s, BookingEvent::ZoomChanged(zoom), tx);
        }
    }

    pub(super) fn page(&self, s: &mut S, by: i64, tx: &mut Tx) {
        let state = (self.get)(s);
        let days = match state.zoom {
            BookingZoom::Day => by,
            BookingZoom::Week => 7 * by,
        };
        let to = (state.day + days, i64::from(state.minute));
        let row = state.row;
        self.go(s, row, to, tx);
    }

    pub(super) fn go_today(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(now) = self.now.map(|now| state.zone().wall_millis(now)) else {
            return;
        };
        let minute = now.rem_euclid(DAY_MS) / MINUTE_MS;
        let row = state.row;
        self.go(s, row, (now.div_euclid(DAY_MS), minute), tx);
    }

    /// Chooses a booking in a row, puts the cursor on it and says it.
    fn choose(&self, s: &mut S, (next, row): (&Occurrence, usize), tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.cursor_to(next, row);
        let name = state.resources[row].name().to_owned();
        self.select(s, Some(next.id.clone()), tx);
        let desk = &(self.get)(s).desk;
        let marks = desk.marks(&next.id, &self.locked);
        let said = self
            .words
            .occurrence(&desk.schedule, &desk.zone, next, marks);
        tx.announce(format!("{name}, {said}"), LiveRegion::Polite);
    }

    /// The next or previous booking, row by row.
    fn beside(&self, s: &mut S, forward: bool, tx: &mut Tx) {
        let state = (self.get)(s);
        let rows = state.rows();
        let all: Vec<(usize, usize)> = rows
            .of
            .iter()
            .enumerate()
            .flat_map(|(row, of)| of.iter().map(move |&at| (row, at)))
            .collect();
        let found = &rows.found.occurrences;
        let chosen = state.selected();
        let here = all
            .iter()
            .position(|&(row, at)| row == state.row && Some(&found[at].id) == chosen);
        let [cursor, _] = state.slot();
        let start = |at: usize| found[at].when.wall(state.zone())[0];
        let next = match here {
            Some(at) if forward => Some(at + 1),
            Some(at) => at.checked_sub(1),
            None if forward => all
                .iter()
                .position(|&(row, at)| (row, start(at)) >= (state.row, cursor)),
            None => all
                .iter()
                .rposition(|&(row, at)| (row, start(at)) < (state.row, cursor)),
        };
        let next = next.and_then(|at| all.get(at));
        if let Some((row, at)) = next.copied() {
            self.choose(s, (&found[at], row), tx);
        }
    }

    /// Enter: opens the chosen booking, chooses the one at the cursor or asks for a new one.
    pub(super) fn enter(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        if let Some(id) = state.selected().cloned() {
            self.send(s, BookingEvent::Activated(id), tx);
            return;
        }
        let row = state.row;
        if let Some(first) = state.at(row, state.slot()).first() {
            self.choose(s, (&first.clone(), row), tx);
            return;
        }
        let [start, end] = state.slot().map(|wall| state.zone().instant_of_wall(wall));
        let resource = state.resource().cloned();
        if let (true, Some(start), Some(end), Some(resource)) =
            (self.editable, start, end, resource)
        {
            let when = When::Times { start, end };
            self.send(s, BookingEvent::Requested { resource, when }, tx);
        }
    }

    /// The resource whose booking is chosen: the one of the cursor.
    pub(super) fn chosen_row(state: &BookingState) -> Option<Id> {
        let found = state.desk.schedule.occurrence(state.selected()?)?;
        let used = state.desk.schedule.resources_of(&found);
        state.resource().filter(|r| used.contains(r)).cloned()
    }

    /// The keys of the bookings. `false` leaves a key to what is around it.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let row = Ties::<S>::chosen_row((self.get)(s));
        if self.edit_key(s, event, row, tx) {
            return true;
        }
        let state = (self.get)(s);
        let (row, day, minute) = (state.row, state.day, i64::from(state.minute));
        let slot = i64::from(state.look.get().slot);
        let morning = i64::from(state.morning());
        match &event.key {
            Key::Left => self.go(s, row, (day, minute - slot), tx),
            Key::Right => self.go(s, row, (day, minute + slot), tx),
            Key::Up => self.go(s, row.saturating_sub(1), (day, minute), tx),
            Key::Down => self.go(s, row + 1, (day, minute), tx),
            Key::Home => self.go(s, row, (day, morning), tx),
            Key::End => self.go(s, row, (day, 24 * 60 - slot), tx),
            Key::PageUp => self.page(s, -1, tx),
            Key::PageDown => self.page(s, 1, tx),
            Key::Enter => self.enter(s, tx),
            Key::Text(c) => match c.to_lowercase().as_str() {
                " " => self.enter(s, tx),
                "n" => self.beside(s, true, tx),
                "p" => self.beside(s, false, tx),
                "t" => self.go_today(s, tx),
                "1" => self.set_zoom(s, BookingZoom::Day, tx),
                "2" => self.set_zoom(s, BookingZoom::Week, tx),
                _ => return false,
            },
            _ => return false,
        }
        true
    }
}
