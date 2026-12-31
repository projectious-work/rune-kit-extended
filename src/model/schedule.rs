//! Module `model.schedule`: appointments, repetition and bookings (`calendar-hours`, `recurrence`,
//! `resource-scheduler`, `appointment-editing`).
//!
//! A [`Schedule`] holds the [`Appointment`]s of the host. An appointment may repeat by a [`Rule`];
//! [`Schedule::within`] gives what takes place in some days, computed for these days alone, so that
//! a rule without an end costs nothing beyond them. A [`ScheduleChange`] is what a user asks for;
//! the host applies it or not.

mod appointment;
mod book;
mod change;
mod edit;
mod lanes;
mod rule;
mod rule_text;
mod together;

pub use appointment::{
    Answer, Appointment, Bookable, Busy, Exception, Guest, Occurrence, OccurrenceId, Repeat, When,
};
pub use book::{Found, MOST_FOUND, Schedule, ScheduleError};
pub use change::ScheduleChange;
pub use edit::{Reminder, ScheduleEdit, Scope};
pub use lanes::{Crowd, Packed, Placed, pack};
pub use rule::{Ends, MOST_COUNT, MOST_INTERVAL, Repeats, Rule, RuleError};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_edit;
#[cfg(test)]
mod tests_rule;
