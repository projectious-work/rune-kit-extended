//! Module `view.schedule`: appointments by hours, days, weeks, months, years and as a list, and
//! the bookings of people, rooms and machines (`calendar-hours`, `recurrence`,
//! `resource-scheduler`, `appointment-editing`).
//!
//! The host owns the [`Schedule`](crate::model::schedule::Schedule). A view shows it in one time
//! zone and reports what the user asks for; the host applies a proposal or refuses it.

#[cfg(feature = "schedule-calendar")]
mod agenda;
#[cfg(feature = "resource-booking")]
mod booking;
#[cfg(feature = "resource-booking")]
mod booking_input;
#[cfg(feature = "resource-booking")]
mod booking_rows;
#[cfg(feature = "resource-booking")]
mod booking_state;
mod desk;
#[cfg(all(feature = "schedule-calendar", feature = "file-export"))]
mod export;
#[cfg(feature = "schedule-calendar")]
mod hours;
#[cfg(feature = "schedule-calendar")]
mod input;
mod link;
#[cfg(feature = "schedule-calendar")]
mod menu;
#[cfg(feature = "schedule-calendar")]
mod month;
#[cfg(feature = "schedule-calendar")]
mod over;
mod parts;
mod repeat;
#[cfg(feature = "schedule-calendar")]
mod sheet;
#[cfg(feature = "schedule-calendar")]
mod side;
#[cfg(feature = "schedule-calendar")]
mod state;
#[cfg(all(feature = "scheduling", feature = "stories"))]
mod story;
#[cfg(feature = "schedule-calendar")]
mod view;
mod words;
#[cfg(feature = "schedule-calendar")]
mod year;

#[cfg(feature = "resource-booking")]
pub use booking::BookingView;
#[cfg(feature = "resource-booking")]
pub use booking_state::{BookingEvent, BookingState, BookingZoom};
pub use desk::ScheduleProposal;
pub use repeat::RepeatField;
#[cfg(feature = "schedule-calendar")]
pub use side::ScheduleSide;
#[cfg(feature = "schedule-calendar")]
pub use state::{ScheduleEvent, ScheduleMode, ScheduleState};
#[cfg(all(feature = "scheduling", feature = "stories"))]
pub(in crate::view) use story::{story_bookings, story_repeat, story_schedule, story_side};
#[cfg(feature = "schedule-calendar")]
pub use view::ScheduleView;
pub use words::rule_text;
