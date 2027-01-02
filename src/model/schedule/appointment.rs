//! What a schedule holds: when something is, what it is and how it repeats.

use std::collections::BTreeMap;
use std::fmt;

use super::Rule;
use crate::model::base::Id;
use crate::model::time::{DAY_MS, Date, Instant, WorkCalendar, Zone};

/// When something is: on whole days or from one instant to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum When {
    /// Whole days, in whatever time zone they are looked at.
    Days {
        /// The first day.
        start: Date,
        /// The day after the last one.
        end: Date,
    },
    /// A time that is the same everywhere.
    Times {
        /// The first instant.
        start: Instant,
        /// The instant after the last one; the same as `start` for a mere point in time.
        end: Instant,
    },
}

impl When {
    /// One whole day, or `None` for the last day that a date can name.
    pub fn day(date: Date) -> Option<When> {
        let end = Date::from_day_number(date.day_number() + 1)?;
        Some(When::Days { start: date, end })
    }

    /// Whether it is on whole days.
    pub fn is_days(&self) -> bool {
        matches!(self, When::Days { .. })
    }

    /// Whether it ends after it starts; a point in time counts too.
    pub(super) fn is_ordered(&self) -> bool {
        match self {
            When::Days { start, end } => start < end,
            When::Times { start, end } => start <= end,
        }
    }

    /// Start and end on the wall clock of `zone`, in milliseconds as [`Zone::wall_millis`]. An end
    /// that a change of the clock puts before the start gives the start.
    pub fn wall(&self, zone: &Zone) -> [i64; 2] {
        match *self {
            When::Days { start, end } => [start, end].map(|d| d.day_number() * DAY_MS),
            When::Times { start, end } => {
                let [a, b] = [start, end].map(|at| zone.wall_millis(at));
                [a, b.max(a)]
            }
        }
    }

    /// Start and end as milliseconds of absolute time, days as they are in `zone`.
    pub fn absolute(&self, zone: &Zone) -> [i64; 2] {
        match *self {
            When::Days { .. } => self
                .wall(zone)
                .map(|wall| zone.instant_of_wall(wall).map_or(wall, Instant::millis)),
            When::Times { start, end } => [start.millis(), end.millis()],
        }
    }

    /// The first day in `zone` and the day after the last one, as day numbers.
    pub fn days(&self, zone: &Zone) -> [i64; 2] {
        let [start, end] = self.wall(zone);
        let first = start.div_euclid(DAY_MS);
        // An end at midnight does not touch the day that begins there.
        [first, (end - 1).div_euclid(DAY_MS).max(first) + 1]
    }

    /// The same length `by` milliseconds later on the wall clock of `zone`. Whole days move by
    /// whole days. `None` outside the years that the calendar covers.
    pub fn moved(&self, by: i64, zone: &Zone) -> Option<When> {
        match *self {
            When::Days { start, end } => {
                let days = by.div_euclid(DAY_MS);
                let later = |d: Date| Date::from_day_number(d.day_number().checked_add(days)?);
                Some(When::Days {
                    start: later(start)?,
                    end: later(end)?,
                })
            }
            When::Times { start, end } => {
                let wall = zone.wall_millis(start).checked_add(by)?;
                let long = end.millis() - start.millis();
                let start = if by == 0 {
                    start
                } else {
                    zone.instant_of_wall(wall)?
                };
                let end = Instant::from_millis(start.millis().checked_add(long)?)?;
                Some(When::Times { start, end })
            }
        }
    }

    /// The same start with an end `by` milliseconds later on the wall clock of `zone`, but at
    /// least `least` milliseconds after the start; whole days keep at least one day.
    pub fn stretched(&self, by: i64, least: i64, zone: &Zone) -> Option<When> {
        match *self {
            When::Days { start, end } => {
                let last = end.day_number().checked_add(by.div_euclid(DAY_MS))?;
                let end = Date::from_day_number(last.max(start.day_number() + 1))?;
                Some(When::Days { start, end })
            }
            When::Times { start, end } => {
                let moved = if by == 0 {
                    end
                } else {
                    zone.instant_of_wall(zone.wall_millis(end).checked_add(by)?)?
                };
                let first = Instant::from_millis(start.millis().checked_add(least)?)?;
                Some(When::Times {
                    start,
                    end: moved.max(first),
                })
            }
        }
    }

    /// The same end with a start `by` milliseconds later on the wall clock of `zone`, but at least
    /// `least` milliseconds before the end; whole days keep at least one day.
    pub fn begun(&self, by: i64, least: i64, zone: &Zone) -> Option<When> {
        match *self {
            When::Days { start, end } => {
                let first = start.day_number().checked_add(by.div_euclid(DAY_MS))?;
                let start = Date::from_day_number(first.min(end.day_number() - 1))?;
                Some(When::Days { start, end })
            }
            When::Times { start, end } => {
                let moved = if by == 0 {
                    start
                } else {
                    zone.instant_of_wall(zone.wall_millis(start).checked_add(by)?)?
                };
                let last = Instant::from_millis(end.millis().checked_sub(least)?)?;
                Some(When::Times {
                    start: moved.min(last),
                    end,
                })
            }
        }
    }

    /// Whether the two share some time; one that ends where the other starts does not.
    pub fn overlaps(&self, other: &When, zone: &Zone) -> bool {
        let ([a, b], [c, d]) = (self.absolute(zone), other.absolute(zone));
        a < d && c < b
    }
}

/// What replaces one time of a repeated appointment.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Exception {
    /// It does not take place.
    Cancelled,
    /// It takes place then, with these resources.
    Moved {
        /// When it is instead.
        when: When,
        /// What it needs then.
        resources: Vec<Id>,
    },
}

/// How an appointment repeats: the rule, the time zone whose wall clock it follows and the
/// exceptions by the date that the rule gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeat {
    pub(super) rule: Rule,
    pub(super) zone: Zone,
    pub(super) exceptions: BTreeMap<Date, Exception>,
}

impl Repeat {
    /// By `rule`, at the same time of day on the clocks of `zone`, also after they change.
    pub fn new(rule: Rule, zone: Zone) -> Repeat {
        Repeat {
            rule,
            zone,
            exceptions: BTreeMap::new(),
        }
    }

    /// Without the time of this date.
    #[must_use]
    pub fn without(self, date: Date) -> Repeat {
        self.except(date, Exception::Cancelled)
    }

    /// With this instead of the time of the date. A date that the rule does not give has no
    /// effect.
    #[must_use]
    pub fn except(mut self, date: Date, exception: Exception) -> Repeat {
        self.exceptions.insert(date, exception);
        self
    }

    /// The same rule for an appointment that begins on `first` now, with the exceptions of the dates
    /// that are left, without that of `without`.
    pub(crate) fn carried(&self, first: Date, without: Option<Date>) -> Repeat {
        let mut out = self.clone();
        out.exceptions.retain(|&date, _| {
            let on = || self.rule.dates(first, date, 1);
            date >= first && Some(date) != without && on().is_ok_and(|d| d.first() == Some(&date))
        });
        out
    }

    /// The rule.
    pub fn rule(&self) -> &Rule {
        &self.rule
    }

    /// The time zone whose wall clock the rule follows.
    pub fn zone(&self) -> &Zone {
        &self.zone
    }

    /// The exceptions by the date that the rule gives, in order.
    pub fn exceptions(&self) -> impl Iterator<Item = (Date, &Exception)> + '_ {
        self.exceptions.iter().map(|(&date, e)| (date, e))
    }
}

/// How an appointment takes up the time of its owner, for people who look for a free one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Busy {
    /// The time stays free.
    Free,
    /// At work, but somewhere else.
    Elsewhere,
    /// It may take place.
    Tentative,
    /// The time is taken.
    #[default]
    Busy,
    /// Out of the office.
    Away,
}

impl Busy {
    /// All of them, from free to away.
    pub const ALL: [Busy; 5] = [
        Busy::Free,
        Busy::Elsewhere,
        Busy::Tentative,
        Busy::Busy,
        Busy::Away,
    ];
}

/// What someone said to an invitation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Answer {
    /// Nothing yet.
    #[default]
    Open,
    /// Yes.
    Accepted,
    /// Perhaps.
    Tentative,
    /// No.
    Declined,
}

/// Someone who is invited.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Guest {
    /// The name or address.
    pub name: String,
    /// What they said.
    pub answer: Answer,
}

impl Guest {
    /// A guest who has not answered.
    pub fn new(name: impl Into<String>) -> Guest {
        Guest {
            name: name.into(),
            answer: Answer::Open,
        }
    }

    /// With this answer.
    #[must_use]
    pub fn answered(mut self, answer: Answer) -> Guest {
        self.answer = answer;
        self
    }
}

/// Something that takes place at a time: a meeting, a shift, the booking of a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appointment {
    pub(super) id: Id,
    pub(super) title: String,
    pub(super) place: Option<String>,
    pub(super) note: Option<String>,
    pub(super) busy: Busy,
    pub(super) private: bool,
    pub(super) reminder: Option<u32>,
    pub(super) guests: Vec<Guest>,
    pub(super) answer: Option<Answer>,
    pub(super) when: When,
    pub(super) resources: Vec<Id>,
    pub(super) color: usize,
    pub(super) repeat: Option<Repeat>,
}

impl Appointment {
    /// An appointment with this identity and title.
    pub fn new(id: impl Into<String>, title: impl Into<String>, when: When) -> Appointment {
        Appointment {
            id: Id::new(id),
            title: title.into(),
            place: None,
            note: None,
            busy: Busy::default(),
            private: false,
            reminder: None,
            guests: Vec::new(),
            answer: None,
            when,
            resources: Vec::new(),
            color: 0,
            repeat: None,
        }
    }

    /// What the user made of `base`, on top of what others made of it meanwhile (`now`). The time
    /// and the repetition belong together.
    pub(crate) fn merged(self, base: &Appointment, now: &Appointment) -> Appointment {
        fn pick<T: PartialEq + Clone>(mine: T, base: &T, now: &T) -> T {
            if mine == *base { now.clone() } else { mine }
        }
        let time = |a: &Appointment| (a.when, a.repeat.clone());
        let (when, repeat) = pick(time(&self), &time(base), &time(now));
        Appointment {
            id: self.id,
            title: pick(self.title, &base.title, &now.title),
            place: pick(self.place, &base.place, &now.place),
            note: pick(self.note, &base.note, &now.note),
            busy: pick(self.busy, &base.busy, &now.busy),
            private: pick(self.private, &base.private, &now.private),
            reminder: pick(self.reminder, &base.reminder, &now.reminder),
            guests: pick(self.guests, &base.guests, &now.guests),
            answer: pick(self.answer, &base.answer, &now.answer),
            resources: pick(self.resources, &base.resources, &now.resources),
            color: pick(self.color, &base.color, &now.color),
            when,
            repeat,
        }
    }

    /// With another identity, for a copy.
    #[must_use]
    pub fn named(mut self, id: impl Into<String>) -> Appointment {
        self.id = Id::new(id);
        self
    }

    /// With another title.
    #[must_use]
    pub fn titled(mut self, title: impl Into<String>) -> Appointment {
        self.title = title.into();
        self
    }

    /// At another time.
    #[must_use]
    pub fn at(mut self, when: When) -> Appointment {
        self.when = when;
        self
    }

    /// Where it takes place. An empty text takes the place away.
    #[must_use]
    pub fn place(mut self, place: impl Into<String>) -> Appointment {
        self.place = Some(place.into()).filter(|p| !p.is_empty());
        self
    }

    /// What else there is to say. An empty text takes the note away.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Appointment {
        self.note = Some(note.into()).filter(|n| !n.is_empty());
        self
    }

    /// How it takes up the time; [`Busy::Busy`] unless set.
    #[must_use]
    pub fn busy(mut self, busy: Busy) -> Appointment {
        self.busy = busy;
        self
    }

    /// Whether only its owner may read it. The host keeps it from others; the views mark it.
    #[must_use]
    pub fn private(mut self, private: bool) -> Appointment {
        self.private = private;
        self
    }

    /// How many minutes before the start to remind of it, or `None` for no reminder. The host does
    /// that: [`Schedule::reminders`](super::Schedule::reminders) says when.
    #[must_use]
    pub fn reminder(mut self, minutes: Option<u32>) -> Appointment {
        self.reminder = minutes;
        self
    }

    /// Who is invited.
    #[must_use]
    pub fn guests(mut self, guests: impl IntoIterator<Item = Guest>) -> Appointment {
        self.guests = guests.into_iter().collect();
        self
    }

    /// The answer of the user, if someone else invited them.
    #[must_use]
    pub fn answer(mut self, answer: Option<Answer>) -> Appointment {
        self.answer = answer;
        self
    }

    /// What it needs: the people, rooms or machines that it books.
    #[must_use]
    pub fn resources<T: Into<String>>(mut self, ids: impl IntoIterator<Item = T>) -> Appointment {
        self.resources = ids.into_iter().map(Id::new).collect();
        self
    }

    /// Which of the theme's series colors it has, from 0; the numbers beyond them begin again.
    #[must_use]
    pub fn color(mut self, number: usize) -> Appointment {
        self.color = number;
        self
    }

    /// Lets it repeat. Its own time is the first one and has to follow the rule.
    #[must_use]
    pub fn repeating(mut self, repeat: Repeat) -> Appointment {
        self.repeat = Some(repeat);
        self
    }

    /// Takes place once.
    #[must_use]
    pub fn once(mut self) -> Appointment {
        self.repeat = None;
        self
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Where it takes place.
    pub fn place_text(&self) -> Option<&str> {
        self.place.as_deref()
    }

    /// What else there is to say.
    pub fn note_text(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// How it takes up the time.
    pub fn busy_kind(&self) -> Busy {
        self.busy
    }

    /// Whether only its owner may read it.
    pub fn is_private(&self) -> bool {
        self.private
    }

    /// How many minutes before the start to remind of it.
    pub fn reminder_minutes(&self) -> Option<u32> {
        self.reminder
    }

    /// Who is invited.
    pub fn guest_list(&self) -> &[Guest] {
        &self.guests
    }

    /// The answer of the user, if someone else invited them.
    pub fn own_answer(&self) -> Option<Answer> {
        self.answer
    }

    /// When it is, the first time if it repeats.
    pub fn when(&self) -> When {
        self.when
    }

    /// What it needs.
    pub fn resource_ids(&self) -> &[Id] {
        &self.resources
    }

    /// The number of its color.
    pub fn color_number(&self) -> usize {
        self.color
    }

    /// How it repeats.
    pub fn repeat(&self) -> Option<&Repeat> {
        self.repeat.as_ref()
    }
}

/// Names one time at which an appointment takes place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OccurrenceId {
    /// The appointment.
    pub appointment: Id,
    /// For one that repeats, the date that its rule gives in its own zone, also where an exception
    /// moved it.
    pub date: Option<Date>,
}

impl OccurrenceId {
    /// The only time of an appointment that does not repeat.
    pub fn single(appointment: impl Into<String>) -> OccurrenceId {
        OccurrenceId {
            appointment: Id::new(appointment),
            date: None,
        }
    }

    /// One time of an appointment that repeats.
    pub fn repeated(appointment: impl Into<String>, date: Date) -> OccurrenceId {
        OccurrenceId {
            appointment: Id::new(appointment),
            date: Some(date),
        }
    }
}

impl fmt::Display for OccurrenceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.date {
            Some(date) => write!(f, "{}@{date}", self.appointment),
            None => self.appointment.fmt(f),
        }
    }
}

/// One time at which an appointment takes place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    /// Which one.
    pub id: OccurrenceId,
    /// The position of its appointment in the schedule.
    pub at: usize,
    /// When it is.
    pub when: When,
    /// Whether an exception put it there.
    pub moved: bool,
}

/// What can be booked: a person, a room or a machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookable {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) detail: Option<String>,
    pub(super) hours: Option<WorkCalendar>,
}

impl Bookable {
    /// With this identity and name.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Bookable {
        Bookable {
            id: Id::new(id),
            name: name.into(),
            detail: None,
            hours: None,
        }
    }

    /// A second line, such as the number of seats.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Bookable {
        self.detail = Some(detail.into());
        self
    }

    /// When it is available; otherwise as the view says.
    #[must_use]
    pub fn hours(mut self, hours: WorkCalendar) -> Bookable {
        self.hours = Some(hours);
        self
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The second line.
    pub fn detail_text(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// When it is available, if it says so itself.
    pub fn work_hours(&self) -> Option<&WorkCalendar> {
        self.hours.as_ref()
    }
}
