//! The stories of the calendar with hours (`calendar-hours`), repeated appointments (`recurrence`)
//! and the bookings (`resource-scheduler`). They are pictures and take no input.

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::schedule::{
    ScheduleMode, story_bookings, story_repeat, story_schedule, story_side,
};

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, variant, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant,
        states: &["data"],
        feature: "scheduling",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[("grid", "Appointments")],
        build,
    };
    vec![
        Story {
            states: &["overlapping", "whole days", "now"],
            ..story("scheduling.calendar.week", "ScheduleView", "week", |kit| {
                page(kit, story_schedule(kit, ScheduleMode::Week))
            })
        },
        story(
            "scheduling.calendar.work-week",
            "ScheduleView",
            "work-week",
            |kit| page(kit, story_schedule(kit, ScheduleMode::WorkWeek)),
        ),
        Story {
            states: &["shown", "hidden", "today"],
            expected: &[("group", "Months and categories")],
            ..story("scheduling.side.month", "ScheduleSide", "month", |kit| {
                page(kit, story_side(kit))
            })
        },
        story(
            "scheduling.calendar.month",
            "ScheduleView",
            "month",
            |kit| page(kit, story_schedule(kit, ScheduleMode::Month)),
        ),
        Story {
            states: &["repeated"],
            expected: &[("list-box", "Appointments")],
            ..story(
                "scheduling.calendar.agenda",
                "ScheduleView",
                "agenda",
                |kit| page(kit, story_schedule(kit, ScheduleMode::Agenda)),
            )
        },
        Story {
            states: &["booked", "closed", "now"],
            expected: &[("grid", "Rooms and people")],
            ..story("scheduling.bookings.day", "BookingView", "day", |kit| {
                page(kit, story_bookings(kit))
            })
        },
        Story {
            states: &["disabled"],
            expected: &[("group", "Repeat")],
            ..story("scheduling.repeat.weekly", "RepeatField", "weekly", |kit| {
                page(kit, story_repeat(kit))
            })
        },
    ]
}
