//! Module `view.schedule`: appointments by hours, days, weeks, months, years and as a list, and
//! the bookings of people, rooms and machines (`calendar-hours`, `recurrence`,
//! `resource-scheduler`, `appointment-editing`).
//!
//! The host owns the [`Schedule`](crate::model::schedule::Schedule). A view shows it in one time
//! zone and reports what the user asks for; the host applies a proposal or refuses it.

mod agenda;
mod booking;
mod booking_input;
mod booking_rows;
mod booking_state;
mod desk;
#[cfg(feature = "export")]
mod export;
mod hours;
mod input;
mod link;
mod menu;
mod month;
mod over;
mod parts;
mod repeat;
mod sheet;
mod side;
mod state;
#[cfg(feature = "stories")]
mod story;
mod view;
mod words;
mod year;

pub use booking::BookingView;
pub use booking_state::{BookingEvent, BookingState, BookingZoom};
pub use desk::ScheduleProposal;
pub use repeat::RepeatField;
pub use side::ScheduleSide;
pub use state::{ScheduleEvent, ScheduleMode, ScheduleState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_bookings, story_repeat, story_schedule, story_side};
pub use view::ScheduleView;
pub use words::rule_text;
