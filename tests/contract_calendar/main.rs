//! Contract tests of the calendar, its bookings and the work of a plan by day, written from the
//! contracts and the public interface alone (`SDD-035`).
#![cfg(all(feature = "scheduling", feature = "planning"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod appointment_editing_form;
mod appointment_editing_menu;
mod appointment_editing_model;
mod bench;
mod calendar_hours_changes;
mod calendar_hours_keys;
mod calendar_hours_model;
mod calendar_hours_shown;
mod desk;
mod recurrence_rules;
mod recurrence_view;
mod resource_scheduler;
#[path = "../contract_support/mod.rs"]
mod support;
