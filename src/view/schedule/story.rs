//! The data of the stories: one week with everything that the views can show, at a fixed time.

use rune::{El, col};
use rune_kit::Kit;

use super::words::MINUTE_MS;
use super::{
    BookingState, BookingView, BookingZoom, RepeatField, ScheduleMode, ScheduleSide, ScheduleState,
    ScheduleView,
};
use crate::model::schedule::{Appointment, Bookable, Ends, Repeat, Repeats, Rule, Schedule, When};
use crate::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};

/// Monday, 2 March 2026.
const MONDAY: i64 = 20_514;
const SIZE: [f32; 2] = [960.0, 420.0];
/// The height of the controls above the calendar.
const BAR: f32 = 60.0;

fn time(day: i64, minute: i64) -> Option<Instant> {
    Instant::from_millis((MONDAY + day) * DAY_MS + minute * MINUTE_MS)
}

fn appointment(id: &str, title: &str, day: i64, from: i64, to: i64) -> Option<Appointment> {
    let (start, end) = (time(day, from)?, time(day, to)?);
    Some(Appointment::new(id, title, When::Times { start, end }))
}

fn office() -> WorkCalendar {
    let hours = [WorkInterval::new(8 * 60, 18 * 60)];
    WorkCalendar::default().hours(&hours).unwrap_or_default()
}

fn schedule() -> Schedule {
    let days = [Weekday::Monday, Weekday::Wednesday, Weekday::Friday];
    let often = Rule::new(Repeats::Weekly(days.to_vec()));
    // The times are fixed and lie far within the calendar: none is left out.
    let all = [
        appointment("standup", "Stand-up", 0, 540, 570)
            .map(|a| a.repeating(Repeat::new(often, Zone::utc()))),
        appointment("review", "Design review", 0, 600, 690)
            .map(|a| a.note("Room Elbe").resources(["elbe", "mira"])),
        appointment("call", "Call with the supplier", 0, 630, 660)
            .map(|a| a.color(1).resources(["theo"])),
        appointment("plan", "Planning", 2, 780, 900).map(|a| a.color(3).resources(["elbe"])),
    ];
    let mut all: Vec<_> = all.into_iter().flatten().collect();
    let days = [2, 5].map(|day| Date::from_day_number(MONDAY + day));
    if let [Some(start), Some(end)] = days {
        all.push(Appointment::new("fair", "Trade fair", When::Days { start, end }).color(2));
    }
    // The identities are fixed and distinct, so the schedule is never refused.
    Schedule::new(all).unwrap_or_default()
}

/// The calendar in one mode, at a size of its own.
pub(in crate::view) fn story_schedule(kit: &Kit, mode: ScheduleMode) -> El {
    let mut state = ScheduleState::new("schedule", schedule(), Zone::utc());
    state.set_mode(mode);
    state.set_calendar(Some(office()));
    state.size = SIZE;
    let view = ScheduleView::new("Appointments", |s: &ScheduleState| s, |s| s);
    let view = time(1, 640).into_iter().fold(view, ScheduleView::now);
    let view = view.picture(&state, kit);
    col().w(SIZE[0]).h(SIZE[1] + BAR).child(view)
}

/// The column beside the calendar.
pub(in crate::view) fn story_side(kit: &Kit) -> El {
    let mut state = ScheduleState::new("schedule", schedule(), Zone::utc());
    state.set_shown(1, false);
    if let Some(date) = Date::from_day_number(MONDAY) {
        state.show(date);
    }
    let side = ScheduleSide::new(|s: &ScheduleState| s, |s| s).categories(["Team", "Customers"]);
    let side = time(1, 640).into_iter().fold(side, ScheduleSide::now);
    side.picture(&state, kit)
}

/// The bookings of a day.
pub(in crate::view) fn story_bookings(kit: &Kit) -> El {
    let resources = vec![
        Bookable::new("elbe", "Room Elbe")
            .detail("12 seats")
            .hours(office()),
        Bookable::new("mira", "Mira Vale").detail("Design"),
        Bookable::new("theo", "Theo Brandt").detail("Purchasing"),
    ];
    let mut state = BookingState::new("bookings", schedule(), resources, Zone::utc());
    state.set_zoom(BookingZoom::Day);
    state.width = 1_700.0;
    let view = BookingView::new("Rooms and people", |s: &BookingState| s, |s| s);
    let view = time(0, 640).into_iter().fold(view, BookingView::now);
    let view = view.picture(&state, kit);
    col().w(state.width).child(view)
}

/// A rule for every second week until it took place ten times.
pub(in crate::view) fn story_repeat(kit: &Kit) -> El {
    let days = vec![Weekday::Monday, Weekday::Thursday];
    let rule = Rule::new(Repeats::Weekly(days))
        .every(2)
        .ends(Ends::After(10));
    let field = |date| RepeatField::<()>::new("repeat", Some(&rule), date).build(kit);
    Date::from_day_number(MONDAY).map_or_else(rune::el, field)
}
