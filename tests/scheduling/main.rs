//! Calendars by the hour, repeated appointments and bookings (`calendar-hours@v1`,
//! `recurrence@v1`, `resource-scheduler@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "scheduling")]

mod bookings;
mod calendar;
mod editing;
mod hostile;
mod repeat;
mod support;
