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
mod capacity_model;
mod capacity_view;
mod capacity_work;
mod desk;
mod planning_calendar;
mod planning_desk;
mod planning_model;
mod planning_resources;
mod planning_roadmap;
mod planning_shared;
mod planning_work;
mod recurrence_rules;
mod recurrence_view;
mod resource_scheduler;
#[path = "../contract_support/mod.rs"]
mod support;
