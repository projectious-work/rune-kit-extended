//! What a user does to an appointment besides moving it: adds it, changes what it says, or deletes
//! it, for one date of one that repeats, for that and the following ones, or for all
//! (`appointment-editing`).

use super::book::first_date;
use super::{
    Appointment, Ends, Exception, Occurrence, OccurrenceId, Schedule, ScheduleChange, ScheduleError,
};
use crate::model::base::{Edit, Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

/// Which dates of an appointment that repeats an edit is for. One that does not repeat has one date
/// only, so that they are all the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scope {
    /// This date.
    #[default]
    This,
    /// This date and all that come later.
    Following,
    /// All dates.
    All,
}

/// An edit that a user asks for. The host takes it over with [`Schedule::edited`], or not.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScheduleEdit {
    /// A new appointment.
    Add(Appointment),
    /// Other contents. The record is all that the dates of the scope become; begin with the one that
    /// [`Schedule::record`] gives. Its identity is not looked at.
    Replace {
        /// Which one.
        occurrence: OccurrenceId,
        /// For which dates.
        scope: Scope,
        /// What they become, with the first time of the scope.
        record: Appointment,
    },
    /// Takes it away.
    Remove {
        /// Which one.
        occurrence: OccurrenceId,
        /// For which dates.
        scope: Scope,
    },
}

/// A reminder that is due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminder {
    /// Of what.
    pub occurrence: Occurrence,
    /// Since when.
    pub due: Instant,
}

/// The day before a date.
fn day_before(date: Date) -> Option<Date> {
    Date::from_day_number(date.day_number() - 1)
}

/// Whether an appointment that repeats has a date that is not cancelled.
fn has_dates(item: &Appointment) -> bool {
    let Some(repeat) = &item.repeat else {
        return true;
    };
    let cancelled = |date: &Date| repeat.exceptions.get(date) == Some(&Exception::Cancelled);
    let count = repeat.exceptions.len() + 1;
    // One more than there are exceptions: if they are all cancelled, there are no others.
    first_date(&item.when, repeat).is_ok_and(|first| {
        let dates = repeat.rule.dates(first, first, count);
        dates.is_ok_and(|dates| dates.iter().any(|date| !cancelled(date)))
    })
}

impl Schedule {
    /// An identity that no appointment has: `wanted`, or that with a number.
    pub fn free_id(&self, wanted: &str) -> String {
        let taken = |id: &str| self.appointment(&Id::new(id)).is_some();
        if !taken(wanted) {
            return wanted.to_owned();
        }
        let numbered = (2_usize..).map(|n| format!("{wanted}-{n}"));
        // There are more numbers than appointments.
        let free = numbered.take(self.appointments().len() + 1);
        free.into_iter()
            .find(|id| !taken(id))
            .unwrap_or_else(|| wanted.to_owned())
    }

    /// What the dates of `scope` are now, as an appointment of its own: this date without its
    /// repetition, the following ones as a repetition that begins here, or all as they are. `None`
    /// if there is no such date.
    pub fn record(&self, id: &OccurrenceId, scope: Scope) -> Option<Appointment> {
        let found = self.occurrence(id)?;
        let item = &self.appointments()[found.at];
        let (Some(repeat), Some(date)) = (&item.repeat, id.date) else {
            return Some(item.clone());
        };
        match scope {
            Scope::This => {
                let mut out = item.clone().once().at(found.when);
                out.resources = self.resources_of(&found).to_vec();
                Some(out)
            }
            Scope::Following => {
                let start = first_date(&item.when, repeat).ok()?;
                if date == start {
                    return Some(item.clone());
                }
                let mut rest = repeat.clone();
                rest.exceptions.retain(|&at, _| at >= date);
                if let Ends::After(count) = repeat.rule.end() {
                    let range = [start.day_number(), date.day_number()];
                    let most = usize::from(count);
                    let gone = repeat.rule.days_in(start, self.last[found.at], range, most);
                    let left = usize::from(count).saturating_sub(gone.len()).max(1);
                    rest.rule.ends = Ends::After(u16::try_from(left).ok()?);
                }
                let first = Schedule::usual(item, repeat, date)?;
                Some(item.clone().at(first).repeating(rest))
            }
            Scope::All => Some(item.clone()),
        }
    }

    /// The schedule after an edit. This schedule stays.
    ///
    /// One date of an appointment that repeats becomes an exception where only its time or its
    /// resources change; with other contents it becomes an appointment of its own, whose identity
    /// is made of the old one and the date. So do the following dates.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a date that is not there (any more), and what [`Schedule::new`]
    /// says of the new contents.
    pub fn edited(&self, edit: &ScheduleEdit) -> Result<Schedule, ScheduleError> {
        let mut all = self.appointments().to_vec();
        match edit {
            ScheduleEdit::Add(record) => all.push(record.clone()),
            ScheduleEdit::Replace {
                occurrence,
                scope,
                record,
            } => self.replace(&mut all, occurrence, *scope, record)?,
            ScheduleEdit::Remove { occurrence, scope } => {
                let at = self.known(occurrence)?.at;
                if self.part_of(at, occurrence, *scope).is_some() {
                    self.leave(&mut all, at, occurrence, *scope)?;
                    if !has_dates(&all[at]) {
                        all.remove(at);
                    }
                } else {
                    all.remove(at);
                }
            }
        }
        Schedule::new(all)
    }

    fn known(&self, id: &OccurrenceId) -> Result<Occurrence, ScheduleError> {
        let unknown = || ModelError::UnknownId {
            id: id.appointment.clone(),
        };
        Ok(self.occurrence(id).ok_or_else(unknown)?)
    }

    /// The date from which an edit splits an appointment that repeats; `None` if it is for all of it.
    fn part_of(&self, at: usize, id: &OccurrenceId, scope: Scope) -> Option<Date> {
        let item = &self.appointments()[at];
        let (repeat, date) = (item.repeat.as_ref()?, id.date?);
        match scope {
            Scope::All => None,
            Scope::This => Some(date),
            Scope::Following => {
                let start = first_date(&item.when, repeat).ok()?;
                (date != start).then_some(date)
            }
        }
    }

    /// Takes one date or the following ones out of an appointment that repeats.
    fn leave(
        &self,
        all: &mut [Appointment],
        at: usize,
        id: &OccurrenceId,
        scope: Scope,
    ) -> Result<(), ScheduleError> {
        let (Some(repeat), Some(date)) = (&mut all[at].repeat, id.date) else {
            return Ok(());
        };
        if scope == Scope::This {
            repeat.exceptions.insert(date, Exception::Cancelled);
        } else {
            repeat.exceptions.retain(|&at, _| at < date);
            let last = day_before(date).ok_or(ModelError::Overflow)?;
            repeat.rule.ends = Ends::On(last);
        }
        Ok(())
    }

    fn replace(
        &self,
        all: &mut Vec<Appointment>,
        id: &OccurrenceId,
        scope: Scope,
        record: &Appointment,
    ) -> Result<(), ScheduleError> {
        let found = self.known(id)?;
        let at = found.at;
        let Some(date) = self.part_of(at, id, scope) else {
            let own = all[at].id.clone();
            all[at] = record.clone();
            all[at].id = own;
            return Ok(());
        };
        if scope == Scope::This && record.repeat.is_none() {
            // The same words at another time stay a date of the repetition.
            let now = self.record(id, Scope::This);
            let same = now.map(|mut now| {
                (now.when, now.resources) = (record.when, record.resources.clone());
                now.id = record.id.clone();
                now == *record
            });
            if same == Some(true) {
                let moved = Exception::Moved {
                    when: record.when,
                    resources: record.resources.clone(),
                };
                let item = &mut all[at];
                let usual = item
                    .repeat
                    .as_ref()
                    .and_then(|r| Schedule::usual(item, r, date));
                let back = usual == Some(record.when) && item.resources == record.resources;
                if let Some(repeat) = &mut item.repeat {
                    if back {
                        repeat.exceptions.remove(&date);
                    } else {
                        repeat.exceptions.insert(date, moved);
                    }
                }
                return Ok(());
            }
        }
        self.leave(all, at, id, scope)?;
        let mut own = record.clone();
        own.id = Id::new(self.free_id(&format!("{}@{date}", id.appointment)));
        all.insert(at + 1, own);
        if !has_dates(&all[at]) {
            all.remove(at);
        }
        Ok(())
    }

    /// The single steps from this schedule to `next`, for a host whose users work together
    /// ([`Shared`](crate::model::base::Shared)): one for each appointment that is gone, new or
    /// different.
    pub fn steps_to(&self, next: &Schedule) -> Vec<Edit<ScheduleChange, Appointment>> {
        let gone = self.appointments().iter();
        let gone = gone.filter(|a| next.appointment(a.id()).is_none());
        let mut out: Vec<_> = gone.map(|a| Edit::Take(a.id().clone())).collect();
        for item in next.appointments() {
            let was = self.appointment(item.id());
            if was != Some(item) {
                out.push(Edit::Put {
                    record: item.clone(),
                    before: None,
                });
            }
        }
        out
    }

    /// The reminders that fall due after `from` and up to `to`, by the time at which they do. A
    /// host asks from time to time with the time of its last question.
    pub fn reminders(&self, [from, to]: [Instant; 2], zone: &Zone) -> Vec<Reminder> {
        if from >= to {
            return Vec::new();
        }
        let minutes = |count: u32| i64::from(count) * 60_000;
        let day = |at: Instant| zone.wall_millis(at).div_euclid(DAY_MS);
        let days = [day(from) - 1, day(to) + 3];
        // Each appointment is looked for where its own reminder can fall due.
        let near = |a: &Appointment| {
            let ahead = minutes(a.reminder?) / DAY_MS;
            Some(days.map(|day| day + ahead))
        };
        let due = |o: &Occurrence| {
            let before = self.appointments()[o.at].reminder?;
            Instant::from_millis(o.when.absolute(zone)[0] - minutes(before))
        };
        let wanted = |o: &Occurrence| due(o).is_some_and(|at| from < at && at <= to);
        let found = self.search(zone, near, wanted);
        let mut out: Vec<_> = found
            .occurrences
            .into_iter()
            .filter_map(|occurrence| {
                let due = due(&occurrence)?;
                Some(Reminder { occurrence, due })
            })
            .collect();
        out.sort_by_key(|r| r.due);
        out
    }
}
