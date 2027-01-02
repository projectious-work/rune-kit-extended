//! What the host keeps for a `BookingView`: the bookings, what can be booked, the time zone and
//! the place of the cursor (`RSC-010` to `RSC-014`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::desk::{Desk, Part, STEP_MS, ScheduleProposal};
use super::link::{Act, Planner};
use super::words::MINUTE_MS;
use crate::model::base::{Applied, Id, Spot};
use crate::model::plan::week_start;
use crate::model::schedule::{Bookable, Found, Occurrence, OccurrenceId, Schedule, When};
use crate::model::time::{DAY_MS, Date, Zone};
use crate::view::patterns::columns::Lead;
use crate::view::patterns::people::with_presence;

const HOUR_MS: i64 = 3_600_000;
/// The first hour shown where nothing states its hours.
const MORNING: u16 = 8 * 60;

/// How much time a [`BookingView`](super::BookingView) shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BookingZoom {
    /// One day, hour by hour.
    #[default]
    Day,
    /// A week.
    Week,
}

/// What the user did in a [`BookingView`](super::BookingView), once for each action.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BookingEvent {
    /// The cursor is on another resource or time.
    CursorMoved {
        /// The resource.
        resource: Id,
        /// The day in the zone of the view.
        date: Date,
        /// The minute after midnight.
        minute: u16,
    },
    /// Another zoom is shown.
    ZoomChanged(BookingZoom),
    /// Another booking is chosen, or none.
    Selected(Option<OccurrenceId>),
    /// The user asks for the chosen booking, for example to open it.
    Activated(OccurrenceId),
    /// The user asks for a booking of a free resource.
    Requested {
        /// The resource.
        resource: Id,
        /// The time of the slot.
        when: When,
    },
    /// The user asks for a change. The new time is free.
    Proposed(ScheduleProposal),
}

/// What the last build found out about the room and the kit.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    pub(super) hour: f32,
    pub(super) row: f32,
    pub(super) names: f32,
    pub(super) head: f32,
    pub(super) slot: u16,
    pub(super) first: u8,
}

/// The state of a [`BookingView`](super::BookingView).
#[derive(Clone, Debug)]
pub struct BookingState {
    pub(super) key: String,
    pub(super) desk: Desk,
    pub(super) resources: Vec<Bookable>,
    pub(super) zoom: BookingZoom,
    pub(super) day: i64,
    pub(super) minute: u16,
    pub(super) row: usize,
    /// The width of the view, and the offsets and size of the scrolled part.
    pub(super) width: f32,
    pub(super) offset: [f32; 2],
    pub(super) viewport: [f32; 2],
    pub(super) settled: bool,
    /// Whether the view was built anew and still stands at its start, not where the user left it.
    pub(super) anew: bool,
    /// Whether the view is built with all it holds, not only with what is in view, for a picture.
    pub(super) whole: Cell<bool>,
    pub(super) look: Cell<Look>,
    /// The width of the names.
    pub(super) names: Lead,
    found: RefCell<Option<([i64; 2], Rc<Rows>)>>,
}

/// What each resource has in the days shown.
#[derive(Debug, Default)]
pub(super) struct Rows {
    pub(super) found: Found,
    /// The positions of its bookings in `found`, for each resource.
    pub(super) of: Vec<Vec<usize>>,
}

with_presence!(BookingState, desk);

impl BookingState {
    /// Where the user is, for the others: the appointment that they move, or the chosen one. One
    /// time of an appointment that repeats has its date as the part of the spot.
    pub fn spot(&self) -> Option<Spot> {
        self.desk.spot()
    }

    /// The state of the view with this key: the day of the first booking in the time zone `zone`.
    /// The resources keep their order. The key names the state; use another one for each view.
    pub fn new(
        key: impl Into<String>,
        schedule: Schedule,
        resources: Vec<Bookable>,
        zone: Zone,
    ) -> BookingState {
        let days = schedule.appointments().iter();
        let day = days.map(|a| a.when().days(&zone)[0]).min().unwrap_or(0);
        BookingState {
            key: key.into(),
            desk: Desk::new(schedule, zone),
            resources,
            zoom: BookingZoom::default(),
            day,
            minute: MORNING,
            row: 0,
            width: 0.0,
            offset: [0.0; 2],
            viewport: [0.0; 2],
            settled: false,
            anew: false,
            whole: Cell::new(false),
            look: Cell::new(Look {
                hour: 64.0,
                row: 48.0,
                names: 168.0,
                head: 28.0,
                slot: 30,
                first: 0,
            }),
            names: Lead::default(),
            found: RefCell::default(),
        }
    }

    /// The bookings that are shown.
    pub fn schedule(&self) -> &Schedule {
        &self.desk.schedule
    }

    /// Shows other bookings, for example after a change. A change in progress goes on if its
    /// booking is as it was; otherwise it ends with a message.
    pub fn set_schedule(&mut self, schedule: Schedule) {
        self.desk.set_schedule(schedule);
        self.found.replace(None);
        // The cursor follows the chosen booking to its new resource.
        let chosen = self.selected();
        let chosen = chosen.and_then(|id| self.desk.schedule.occurrence(id));
        if let Some(chosen) = chosen {
            let used = self.desk.schedule.resources_of(&chosen);
            let here = self.resource().is_some_and(|r| used.contains(r));
            let row = self.resources.iter().position(|r| used.contains(r.id()));
            if let (false, Some(row)) = (here, row) {
                self.row = row;
            }
        }
    }

    /// What can be booked.
    pub fn bookables(&self) -> &[Bookable] {
        &self.resources
    }

    /// Shows other resources. The cursor stays on its resource, if that is still there.
    pub fn set_bookables(&mut self, resources: Vec<Bookable>) {
        let here = self.resources.get(self.row).map(|r| r.id().clone());
        let at = resources.iter().position(|r| Some(r.id()) == here.as_ref());
        let last = resources.len().saturating_sub(1);
        self.row = at.unwrap_or(self.row.min(last));
        self.resources = resources;
        self.desk.draft = None;
        self.desk.grab = None;
        self.found.replace(None);
    }

    /// The time zone in which the times are shown.
    pub fn zone(&self) -> &Zone {
        &self.desk.zone
    }

    /// Shows the times of another time zone. The bookings stay when they are.
    pub fn set_zone(&mut self, zone: Zone) {
        self.desk.draft = None;
        self.desk.zone = zone;
        self.found.replace(None);
    }

    /// How much time is shown.
    pub fn zoom(&self) -> BookingZoom {
        self.zoom
    }

    /// Shows a day or a week.
    pub fn set_zoom(&mut self, zoom: BookingZoom) {
        self.desk.draft = None;
        self.zoom = zoom;
        self.settled = false;
    }

    /// The day of the cursor.
    pub fn date(&self) -> Option<Date> {
        Date::from_day_number(self.day)
    }

    /// Goes to a day and shows it.
    pub fn show(&mut self, date: Date) {
        self.day = date.day_number();
        self.settled = false;
    }

    /// The first day shown and the day after the last one, for a host that loads bookings by their
    /// time.
    pub fn shown(&self) -> Option<[Date; 2]> {
        let [from, to] = self.range();
        Some([Date::from_day_number(from)?, Date::from_day_number(to)?])
    }

    /// The resource of the cursor.
    pub fn resource(&self) -> Option<&Id> {
        self.resources.get(self.row).map(Bookable::id)
    }

    /// The chosen booking.
    pub fn selected(&self) -> Option<&OccurrenceId> {
        self.desk.selected.as_ref()
    }

    /// Chooses a booking and shows its day and its first resource. `false` if the schedule does not
    /// have it.
    pub fn go_to(&mut self, id: &OccurrenceId) -> bool {
        let Some(found) = self.desk.schedule.occurrence(id) else {
            return false;
        };
        let used = self.desk.schedule.resources_of(&found);
        let row = self.resources.iter().position(|r| used.contains(r.id()));
        self.desk.selected = Some(id.clone());
        self.cursor_to(&found, row.unwrap_or(self.row));
        self.settled = false;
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
    /// [`BookingState::set_schedule`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// The host has refused the change, for this reason.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, reason.into())
    }

    /// Whether the user is changing a booking right now.
    pub fn is_changing(&self) -> bool {
        self.desk.draft.is_some()
    }

    /// The day numbers shown, the end excluded.
    pub(super) fn range(&self) -> [i64; 2] {
        match self.zoom {
            BookingZoom::Day => [self.day, self.day + 1],
            BookingZoom::Week => {
                let start = week_start(self.day, self.look.get().first);
                [start, start + 7]
            }
        }
    }

    /// The bookings of the days shown by resource, searched again only when these or the schedule
    /// change.
    pub(super) fn rows(&self) -> Rc<Rows> {
        let range = self.range();
        let mut kept = self.found.borrow_mut();
        if let Some((of, rows)) = kept.as_ref()
            && *of == range
        {
            return Rc::clone(rows);
        }
        let found = self.desk.schedule.within(range, &self.desk.zone);
        let places = self.resources.iter().enumerate();
        let places: std::collections::BTreeMap<&Id, usize> =
            places.map(|(at, r)| (r.id(), at)).collect();
        let mut of = vec![Vec::new(); self.resources.len()];
        for (at, occurrence) in found.occurrences.iter().enumerate() {
            for resource in self.desk.schedule.resources_of(occurrence) {
                // Named twice, it still takes the resource once.
                if let Some(&row) = places.get(resource)
                    && of[row].last() != Some(&at)
                {
                    of[row].push(at);
                }
            }
        }
        let rows = Rc::new(Rows { found, of });
        *kept = Some((range, Rc::clone(&rows)));
        rows
    }

    /// The bookings of a row that touch a wall-clock range.
    pub(super) fn at(&self, row: usize, [start, end]: [i64; 2]) -> Vec<Occurrence> {
        let rows = self.rows();
        let all = rows.of.get(row).into_iter().flatten();
        let all = all.map(|&at| &rows.found.occurrences[at]);
        let here = all.filter(|o| {
            let [a, b] = o.when.wall(self.zone());
            a < end && b.max(a + 1) > start
        });
        here.cloned().collect()
    }

    pub(super) fn slot_of(&self, minute: u16) -> u16 {
        let slot = self.look.get().slot.max(1);
        minute.min(24 * 60 - 1) / slot * slot
    }

    /// The wall-clock start and end of the slot at the cursor.
    pub(super) fn slot(&self) -> [i64; 2] {
        let start = self.day * DAY_MS + i64::from(self.slot_of(self.minute)) * MINUTE_MS;
        [start, start + i64::from(self.look.get().slot) * MINUTE_MS]
    }

    pub(super) fn cursor_to(&mut self, occurrence: &Occurrence, row: usize) {
        let [start, _] = occurrence.when.wall(&self.desk.zone);
        let [from, to] = self.range();
        let start = if start < from * DAY_MS && occurrence.when.days(&self.desk.zone)[1] > from {
            from * DAY_MS
        } else {
            start
        };
        let day = start.div_euclid(DAY_MS);
        if day < from || day >= to {
            self.settled = false;
        }
        self.day = day;
        self.minute = self.slot_of((start.rem_euclid(DAY_MS) / MINUTE_MS) as u16);
        self.row = row;
    }

    /// Where a wall-clock time stands from the start of the first day.
    pub(super) fn x(&self, wall: i64) -> f32 {
        let [from, to] = self.range();
        let wall = wall.clamp(from * DAY_MS, to * DAY_MS);
        (wall - from * DAY_MS) as f32 / HOUR_MS as f32 * self.look.get().hour
    }

    /// The first minute at which something can be booked on the day of the cursor.
    pub(super) fn morning(&self) -> u16 {
        let Some(date) = self.date() else {
            return MORNING;
        };
        let hours = self.resources.iter().filter_map(Bookable::work_hours);
        let starts = hours.filter_map(|h| h.intervals_on(date).first().map(|i| i.start));
        starts.min().unwrap_or(MORNING)
    }

    /// The offsets that show a wall-clock range in a row, moving as little as possible.
    pub(super) fn bring_in(
        &mut self,
        [start, end]: [i64; 2],
        row: usize,
    ) -> Option<(String, [f32; 2])> {
        let look = self.look.get();
        let room = [self.viewport[0] - look.names, self.viewport[1] - look.head];
        if room[0] <= 0.0 || room[1] <= 0.0 {
            return None;
        }
        let (left, right) = (self.x(start), self.x(end));
        // The start of a long one matters more than its end.
        let x = self.offset[0].max(right - room[0]).min(left);
        let top = row as f32 * look.row;
        let y = self.offset[1].max(top + look.row - room[1]).min(top);
        let offset = [x.max(0.0), y.max(0.0)];
        if offset == self.offset {
            return None;
        }
        self.offset = offset;
        Some((format!("{}/scroll", self.key), offset))
    }

    /// The row of a resource.
    pub(super) fn row_of(&self, resource: &Id) -> Option<usize> {
        self.resources.iter().position(|r| r.id() == resource)
    }

    fn snap(&self) -> i64 {
        match self.zoom {
            BookingZoom::Day => STEP_MS,
            BookingZoom::Week => HOUR_MS,
        }
    }

    /// Lets the held booking go to the row `by` rows from where it was.
    fn hop(&mut self, from: Option<usize>, by: i64) {
        let last = self.resources.len().saturating_sub(1) as i64;
        let Some(from) = from else { return };
        let row = (from as i64 + by).clamp(0, last) as usize;
        let to = self.resources.get(row).map(|r| r.id().clone());
        if let Some(draft) = &mut self.desk.draft
            && draft.part == Part::Whole
            && draft.from.is_some()
        {
            draft.to = to;
        }
    }
}

impl Planner for BookingState {
    type Event = BookingEvent;
    const EXCLUSIVE: bool = true;

    fn key(&self) -> &str {
        &self.key
    }

    fn desk(&self) -> &Desk {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }

    fn resources(&self) -> &[Bookable] {
        &self.resources
    }

    fn to_row(&mut self, row: &Id) {
        self.row = self.row_of(row).unwrap_or(self.row);
    }

    fn step(&mut self, act: Act) {
        let whole = self.desk.draft.as_ref();
        let whole = whole.is_some_and(|d| d.occurrence.when.is_days());
        let step = if whole { DAY_MS } else { self.snap() };
        match act {
            Act::Left => self.desk.nudge(-step),
            Act::Right => self.desk.nudge(step),
            Act::Up | Act::Down => {
                let to = self.desk.draft.as_ref().and_then(|d| d.to.clone());
                let at = to.and_then(|to| self.row_of(&to));
                self.hop(at, if act == Act::Up { -1 } else { 1 });
            }
            _ => {}
        }
        if let Some(draft) = &self.desk.draft {
            let [first, after] = draft.after.days(&self.desk.zone);
            let day = if draft.part == Part::End {
                after - 1
            } else {
                first
            };
            let [from, to] = self.range();
            if day < from || day >= to {
                self.day = day;
            }
        }
    }

    fn pull(&mut self, by: [f32; 2]) {
        let look = self.look.get();
        let hours = f64::from(by[0] / look.hour.max(1.0));
        self.desk.aim(hours * HOUR_MS as f64, self.snap());
        let from = self.desk.draft.as_ref().and_then(|d| d.from.clone());
        let from = from.and_then(|from| self.row_of(&from));
        self.hop(from, (by[1] / look.row.max(1.0)).round() as i64);
    }

    fn scroll(&self) -> [f32; 2] {
        self.offset
    }

    fn reveal(&mut self) -> Option<(String, [f32; 2])> {
        let (when, row, ends) = match &self.desk.draft {
            Some(draft) => {
                let row = draft.to.as_ref().and_then(|to| self.row_of(to));
                (draft.after, row, draft.part == Part::End)
            }
            None => {
                let id = self.desk.selected.as_ref()?;
                (self.desk.schedule.occurrence(id)?.when, None, false)
            }
        };
        let [start, end] = when.wall(&self.desk.zone);
        let start = if ends {
            (end - HOUR_MS).max(start)
        } else {
            start
        };
        self.bring_in([start, end], row.unwrap_or(self.row))
    }

    fn selected(id: Option<OccurrenceId>) -> BookingEvent {
        BookingEvent::Selected(id)
    }

    fn activated(id: OccurrenceId) -> BookingEvent {
        BookingEvent::Activated(id)
    }

    fn proposed(proposal: ScheduleProposal) -> BookingEvent {
        BookingEvent::Proposed(proposal)
    }
}
