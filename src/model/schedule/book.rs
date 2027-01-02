//! `Schedule`: the appointments and what takes place in some days.

use std::collections::BTreeMap;

use super::{
    Appointment, Exception, Occurrence, OccurrenceId, Repeat, RuleError, ScheduleChange, When,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

/// The most occurrences that one question gives. More cannot be looked at, and a schedule of
/// someone else could otherwise ask for any number of them.
pub const MOST_FOUND: usize = 5_000;
/// The longest repeated appointment, so that the search for one that began before stays short.
const LONGEST_REPEATED_MS: i64 = 31 * DAY_MS;

/// Why a schedule or a change was refused.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ScheduleError {
    /// A fault that other models know too: a repeated or unknown identity, or a time that ends
    /// before it starts, with the position of the appointment.
    #[error(transparent)]
    Model(#[from] ModelError),
    /// The rule of an appointment.
    #[error("the appointment {id}: {error}")]
    Rule {
        /// The appointment.
        id: Id,
        /// What is wrong.
        error: RuleError,
    },
    /// A repeated appointment that lasts longer than 31 days.
    #[error("the repeated appointment {id} is longer than 31 days")]
    TooLong {
        /// The appointment.
        id: Id,
    },
    /// All times of a monthly appointment cannot move to another day, because its rule names the
    /// day.
    #[error("the rule of the appointment {id} names the day")]
    NamesDay {
        /// The appointment.
        id: Id,
    },
}

/// What takes place in some days.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// By start, the longer first, then in the order of the schedule.
    pub occurrences: Vec<Occurrence>,
    /// Whether there are more than [`MOST_FOUND`], of which some are missing here.
    pub cut: bool,
}

/// The appointments of a host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Schedule {
    appointments: Vec<Appointment>,
    /// The position of each identity.
    places: BTreeMap<Id, usize>,
    /// The last day of each rule that has an end.
    pub(super) last: Vec<Option<i64>>,
}

/// The date of the first time in the zone of the repetition.
pub(super) fn first_date(when: &When, repeat: &Repeat) -> Result<Date, ScheduleError> {
    let day = when.wall(&repeat.zone)[0].div_euclid(DAY_MS);
    Ok(Date::from_day_number(day).ok_or(ModelError::Overflow)?)
}

/// Whether the rule is one for the appointment; gives its last day.
fn check(item: &Appointment, index: usize) -> Result<Option<i64>, ScheduleError> {
    let ordered = |when: &When| {
        if when.is_ordered() {
            Ok(())
        } else {
            Err(ModelError::InvalidInterval { index })
        }
    };
    ordered(&item.when)?;
    let Some(repeat) = &item.repeat else {
        return Ok(None);
    };
    let [start, end] = item.when.absolute(&repeat.zone);
    if end - start > LONGEST_REPEATED_MS {
        return Err(ScheduleError::TooLong {
            id: item.id.clone(),
        });
    }
    for exception in repeat.exceptions.values() {
        if let Exception::Moved { when, .. } = exception {
            ordered(when)?;
        }
    }
    let start = first_date(&item.when, repeat)?;
    repeat.rule.check(start).map_err(|error| {
        let id = item.id.clone();
        ScheduleError::Rule { id, error }
    })?;
    Ok(repeat.rule.last(start))
}

impl Schedule {
    /// The schedule of these appointments.
    ///
    /// # Errors
    ///
    /// The first [`ScheduleError`] in the order of the appointments.
    pub fn new(appointments: Vec<Appointment>) -> Result<Schedule, ScheduleError> {
        let mut places = BTreeMap::new();
        let mut last = Vec::with_capacity(appointments.len());
        for (at, item) in appointments.iter().enumerate() {
            if places.insert(item.id.clone(), at).is_some() {
                let id = item.id.clone();
                return Err(ModelError::DuplicateId { id }.into());
            }
            last.push(check(item, at)?);
        }
        Ok(Schedule {
            appointments,
            places,
            last,
        })
    }

    /// The appointments in the order of the host.
    pub fn appointments(&self) -> &[Appointment] {
        &self.appointments
    }

    /// The appointment with this identity.
    pub fn appointment(&self, id: &Id) -> Option<&Appointment> {
        self.appointments.get(*self.places.get(id)?)
    }

    /// The time that the rule of a repeated appointment gives for a date, apart from exceptions.
    pub(super) fn usual(item: &Appointment, repeat: &Repeat, date: Date) -> Option<When> {
        let first = item.when.wall(&repeat.zone)[0].div_euclid(DAY_MS);
        item.when
            .moved((date.day_number() - first) * DAY_MS, &repeat.zone)
    }

    /// Whether the rule gives this date.
    fn gives(&self, at: usize, repeat: &Repeat, date: Date) -> bool {
        let Ok(start) = first_date(&self.appointments[at].when, repeat) else {
            return false;
        };
        let day = date.day_number();
        let found = repeat.rule.days_in(start, self.last[at], [day, day + 1], 1);
        !found.is_empty()
    }

    /// One time of an appointment; `None` if there is none, also because it is cancelled.
    pub fn occurrence(&self, id: &OccurrenceId) -> Option<Occurrence> {
        let at = *self.places.get(&id.appointment)?;
        let item = &self.appointments[at];
        let found = |when, moved| {
            Some(Occurrence {
                id: id.clone(),
                at,
                when,
                moved,
            })
        };
        match (&item.repeat, id.date) {
            (None, None) => found(item.when, false),
            (Some(repeat), Some(date)) if self.gives(at, repeat, date) => {
                match repeat.exceptions.get(&date) {
                    Some(Exception::Cancelled) => None,
                    Some(Exception::Moved { when, .. }) => found(*when, true),
                    None => found(Schedule::usual(item, repeat, date)?, false),
                }
            }
            _ => None,
        }
    }

    /// What an occurrence needs: that of its appointment or of its exception.
    pub fn resources_of(&self, occurrence: &Occurrence) -> &[Id] {
        let Some(item) = self.appointments.get(occurrence.at) else {
            return &[];
        };
        let exception = item
            .repeat
            .as_ref()
            .zip(occurrence.id.date)
            .and_then(|(repeat, date)| repeat.exceptions.get(&date));
        match exception {
            Some(Exception::Moved { resources, .. }) => resources,
            _ => &item.resources,
        }
    }

    /// What takes place on the days from `from` up to and without `to`, as day numbers in `zone`.
    /// The work grows with the appointments and with what is found, not with how long ago a rule
    /// started.
    pub fn within(&self, [from, to]: [i64; 2], zone: &Zone) -> Found {
        self.search(zone, |_| Some([from, to]), |_| true)
    }

    /// As [`Schedule::within`], of the appointments to which `days` gives days, and of their
    /// occurrences that `kept` picks. Only those count towards the limit.
    pub(crate) fn search(
        &self,
        zone: &Zone,
        days: impl Fn(&Appointment) -> Option<[i64; 2]>,
        kept: impl Fn(&Occurrence) -> bool,
    ) -> Found {
        let mut out: Vec<Occurrence> = Vec::new();
        let mut cut = false;
        for (at, item) in self.appointments.iter().enumerate() {
            let Some([from, to]) = days(item) else {
                continue;
            };
            let shown = [from, to].map(|day| day.saturating_mul(DAY_MS));
            let mut add = |date: Option<Date>, when: When, moved: bool| {
                let [start, end] = when.wall(zone);
                // A point in time belongs to the day that it begins.
                if start < shown[1] && (end > shown[0] || (start == end && start >= shown[0])) {
                    let appointment = item.id.clone();
                    let id = OccurrenceId { appointment, date };
                    let found = Occurrence {
                        id,
                        at,
                        when,
                        moved,
                    };
                    if kept(&found) {
                        out.push(found);
                    }
                }
            };
            let Some(repeat) = &item.repeat else {
                add(None, item.when, false);
                continue;
            };
            let Ok(start) = first_date(&item.when, repeat) else {
                continue;
            };
            for (&date, exception) in &repeat.exceptions {
                if let Exception::Moved { when, .. } = exception
                    && self.gives(at, repeat, date)
                {
                    add(Some(date), *when, true);
                }
            }
            // The clocks of two zones are at most 26 hours apart, and one that began before may go
            // on.
            let long = item.when.absolute(&repeat.zone);
            let before = (long[1] - long[0]).div_euclid(DAY_MS) + 3;
            let range = [from.saturating_sub(before), to.saturating_add(2)];
            let days = repeat
                .rule
                .days_in(start, self.last[at], range, MOST_FOUND + 1);
            cut |= days.len() > MOST_FOUND;
            for day in days {
                let Some(date) = Date::from_day_number(day) else {
                    continue;
                };
                if repeat.exceptions.contains_key(&date) {
                    continue;
                }
                if let Some(when) = Schedule::usual(item, repeat, date) {
                    add(Some(date), when, false);
                }
            }
            if out.len() > 2 * MOST_FOUND {
                cut = true;
                break;
            }
        }
        let key = |o: &Occurrence| {
            let [start, end] = o.when.wall(zone);
            (start, std::cmp::Reverse(end), o.at, o.id.date)
        };
        out.sort_by_cached_key(key);
        cut |= out.len() > MOST_FOUND;
        out.truncate(MOST_FOUND);
        Found {
            occurrences: out,
            cut,
        }
    }

    /// What else uses `resource` during `when`, apart from the occurrence `except`. Whole days count
    /// as they are in `zone`. Of more than [`MOST_FOUND`] it gives so many.
    pub fn conflicts(
        &self,
        resource: &Id,
        when: &When,
        except: Option<&OccurrenceId>,
        zone: &Zone,
    ) -> Vec<Occurrence> {
        let uses = |item: &Appointment| {
            let moved = item.repeat.iter().flat_map(|r| r.exceptions.values());
            let mut moved = moved.filter_map(|e| match e {
                Exception::Moved { resources, .. } => Some(resources),
                Exception::Cancelled => None,
            });
            item.resources.contains(resource) || moved.any(|r| r.contains(resource))
        };
        let taken = |o: &Occurrence| {
            Some(&o.id) != except
                && self.resources_of(o).contains(resource)
                && o.when.overlaps(when, zone)
        };
        let days = when.days(zone);
        let of = |item: &Appointment| uses(item).then_some(days);
        self.search(zone, of, taken).occurrences
    }

    /// The schedule after a change of one time of an appointment. For one that repeats, it becomes
    /// an exception; back at its usual time and resources it is none any more. This schedule stays.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a time or resource that is not there (any more),
    /// [`ModelError::DuplicateId`] for a resource that the appointment has already, and
    /// [`ModelError::InvalidInterval`] for a time that ends before it starts.
    pub fn applied(&self, change: &ScheduleChange) -> Result<Schedule, ScheduleError> {
        let unknown = || ModelError::UnknownId {
            id: change.occurrence.appointment.clone(),
        };
        let found = self.occurrence(&change.occurrence).ok_or_else(unknown)?;
        let resources = exchanged(self.resources_of(&found), change)?;
        if !change.after.is_ordered() {
            return Err(ModelError::InvalidInterval { index: found.at }.into());
        }
        let mut next = self.clone();
        let item = &mut next.appointments[found.at];
        match (item.repeat.as_ref(), change.occurrence.date) {
            (Some(repeat), Some(date)) => {
                let usual = Schedule::usual(item, repeat, date);
                let back = usual == Some(change.after) && resources == item.resources;
                let Some(repeat) = &mut item.repeat else {
                    return Err(unknown().into());
                };
                if back {
                    repeat.exceptions.remove(&date);
                } else {
                    let when = change.after;
                    let moved = Exception::Moved { when, resources };
                    repeat.exceptions.insert(date, moved);
                }
            }
            _ => {
                item.when = change.after;
                item.resources = resources;
            }
        }
        Ok(next)
    }

    /// The schedule after the same change of every time of an appointment that repeats: all move by
    /// as much on the wall clock of the rule's zone and get the new length and resource. Exceptions keep
    /// their own times and resources. For one that does not repeat it is [`Schedule::applied`].
    ///
    /// The other times may now overlap other bookings, also where the view found the changed one
    /// free. Ask [`Schedule::conflicts`] for those that matter.
    ///
    /// # Errors
    ///
    /// As [`Schedule::applied`], and [`ScheduleError::NamesDay`] where a monthly rule would have to
    /// name another day.
    pub fn applied_to_all(&self, change: &ScheduleChange) -> Result<Schedule, ScheduleError> {
        let id = &change.occurrence.appointment;
        let unknown = || ModelError::UnknownId { id: id.clone() };
        let at = *self.places.get(id).ok_or_else(unknown)?;
        let item = &self.appointments[at];
        let Some(repeat) = &item.repeat else {
            return self.applied(change);
        };
        let zone = &repeat.zone;
        let ([before, _], [after, _]) = (change.before.wall(zone), change.after.wall(zone));
        let by = after - before;
        let mut next = item.clone();
        next.resources = exchanged(&item.resources, change)?;
        next.when = first_time(item, by, change, zone).ok_or(ModelError::Overflow)?;
        let days =
            next.when.wall(zone)[0].div_euclid(DAY_MS) - item.when.wall(zone)[0].div_euclid(DAY_MS);
        let names_day = || ScheduleError::NamesDay { id: id.clone() };
        let rule = repeat.rule.shifted(days).ok_or_else(names_day)?;
        let mut exceptions = BTreeMap::new();
        for (date, exception) in &repeat.exceptions {
            let date = Date::from_day_number(date.day_number() + days);
            exceptions.insert(date.ok_or(ModelError::Overflow)?, exception.clone());
        }
        next.repeat = Some(Repeat {
            rule,
            zone: zone.clone(),
            exceptions,
        });
        let last = check(&next, at)?;
        let mut all = self.clone();
        all.appointments[at] = next;
        all.last[at] = last;
        Ok(all)
    }
}

/// The first time of a repeated appointment, moved by `by` on the wall clock, with the length and
/// the kind of the changed time: whole days can become a time of day and the other way round.
fn first_time(item: &Appointment, by: i64, change: &ScheduleChange, zone: &Zone) -> Option<When> {
    let wall = item.when.wall(zone)[0].checked_add(by)?;
    match change.after {
        When::Times { start: a, end: b } => {
            let start = match item.when {
                // Of a time that occurs twice it stays the same one.
                When::Times { start, .. } if by == 0 => start,
                _ => zone.instant_of_wall(wall)?,
            };
            let end = start.millis().checked_add(b.millis() - a.millis())?;
            let end = Instant::from_millis(end)?;
            Some(When::Times { start, end })
        }
        When::Days { start: a, end: b } => {
            let first = wall.div_euclid(DAY_MS);
            let start = Date::from_day_number(first)?;
            let end = Date::from_day_number(first + b.day_number() - a.day_number())?;
            Some(When::Days { start, end })
        }
    }
}

/// The resources with the one of the change in place of the one that it leaves.
fn exchanged(resources: &[Id], change: &ScheduleChange) -> Result<Vec<Id>, ScheduleError> {
    if change.from == change.to {
        return Ok(resources.to_vec());
    }
    let mut out = resources.to_vec();
    if let Some(to) = change.to.as_ref().filter(|to| out.contains(to)) {
        return Err(ModelError::DuplicateId { id: to.clone() }.into());
    }
    let at = match &change.from {
        None => out.len(),
        Some(from) => {
            let at = out.iter().position(|r| r == from);
            let at = at.ok_or_else(|| ModelError::UnknownId { id: from.clone() })?;
            out.remove(at);
            at
        }
    };
    if let Some(to) = &change.to {
        out.insert(at, to.clone());
    }
    Ok(out)
}
