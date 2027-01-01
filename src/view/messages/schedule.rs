//! `ScheduleMessages`: the texts of the feature `scheduling` (`calendar-hours`, `recurrence`,
//! `resource-scheduler`). Months, days of the week and "today" are those of `Messages`.

use rune_kit::{Kit, KitExt};

/// Makes the type from a table, as the one of `Messages`.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts of calendars, bookings and rules of repetition, in English by default. The
        /// `Kit` carries it: a host replaces it once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct ScheduleMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for ScheduleMessages {
            fn default() -> ScheduleMessages {
                ScheduleMessages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

texts! {
    /// The name of the choice between day, week, month, agenda and year.
    modes: "View",
    /// One day by hours.
    day: "Day",
    /// A week by hours.
    week: "Week",
    /// A month by days.
    month: "Month",
    /// A list of what comes.
    agenda: "Agenda",
    /// The twelve months of a year.
    year: "Year",
    /// The button for what was before.
    previous: "Previous",
    /// The button for what follows.
    next: "Next",
    /// The line of appointments on whole days.
    all_day: "All day",
    /// A slot of time in the grid; knows `{day}` and `{time}`.
    slot: "{day}, {time}",
    /// Said of a day or slot with appointments; knows `{count}`.
    count: "appointments: {count}",
    /// Said of a time outside the hours of work.
    outside: "outside working hours",
    /// What a narrow day or a crowded time has no room for; knows `{count}`.
    more: "+{count}",
    /// The same for a screen reader; knows `{count}` and `{day}`.
    more_named: "{count} more on {day}, show the day",
    /// Something on one whole day or several; knows `{from}` and `{to}`.
    days: "{from} to {to}",
    /// A time within a day; knows `{day}`, `{from}` and `{to}`.
    times: "{day}, {from} to {to}",
    /// A time over midnight; knows `{day}`, `{from}`, `{last}` and `{to}`.
    times_over: "{day}, {from} to {last}, {to}",
    /// A point in time; knows `{day}` and `{time}`.
    point: "{day}, {time}",
    /// From one time to another where there is little room; knows `{from}` and `{to}`.
    short: "{from}–{to}",
    /// Said of an appointment that repeats.
    repeats: "repeats",
    /// Said of one time of a repeated appointment that was moved.
    moved: "moved",
    /// Said of an appointment that cannot be changed.
    locked: "locked",
    /// Said of an appointment whose change waits for the host.
    waiting: "waiting for an answer",
    /// The agenda without an appointment.
    nothing: "Nothing planned",
    /// Shown when there is more than can be listed.
    cut: "There is more than can be shown here. Choose a shorter time.",
    /// The hour now; knows `{time}`.
    now: "Now, {time}",
    /// The name of the buttons that change an appointment.
    edit_bar: "Change the appointment",
    /// The button that starts moving the chosen appointment.
    move_it: "Move",
    /// The button that starts changing its end.
    change_end: "Change end",
    /// The button for an earlier time.
    earlier: "Earlier",
    /// The button for a later time.
    later: "Later",
    /// The button for the day before.
    day_before: "Day before",
    /// The button for the day after.
    day_after: "Day after",
    /// The button for an earlier end.
    shorter: "Shorter",
    /// The button for a later end.
    longer: "Longer",
    /// The button for the resource above.
    row_before: "Up",
    /// The button for the resource below.
    row_after: "Down",
    /// The button that proposes the change.
    apply: "Apply",
    /// The button that gives a change up.
    cancel: "Cancel",
    /// The button that closes a message.
    dismiss: "Dismiss",
    /// What a change would do; knows `{title}` and `{when}`.
    preview: "{title}: {when}",
    /// The same with a resource; knows `{title}`, `{when}` and `{resource}`.
    preview_on: "{title}: {when}, {resource}",
    /// Said when a change begins; knows `{value}`.
    picked: "{value}. Enter applies, Escape cancels",
    /// Said when a change waits for the host; knows `{value}`.
    proposed: "Proposed, waiting for an answer: {value}",
    /// Said when a change is given up.
    cancelled: "Cancelled",
    /// The host refused a change; knows `{title}` and `{reason}`.
    rejected: "Not changed, {title}: {reason}",
    /// Why a locked appointment stays; knows `{title}`.
    is_locked: "{title} is locked",
    /// Why one with an open change stays; knows `{title}`.
    is_waiting: "{title} waits for an answer",
    /// Why a booking is not possible; knows `{title}`, `{resource}` and `{others}`.
    overlaps: "Not possible, {title}: {resource} is taken by {others}",
    /// Said of a time that is taken; knows `{others}`.
    taken: "taken by {others}",
    /// Why an appointment cannot go to a resource that it has already; knows `{title}` and
    /// `{resource}`.
    has_already: "{title} has {resource} already",
    /// The schedule of the host changed during a change.
    changed: "The schedule changed; the change was cancelled",
    /// The column of people, rooms or machines.
    resource: "Resource",
    /// The summary of a booking view; knows `{resources}` and `{count}`.
    summary: "Resources: {resources}, bookings: {count}",
    /// Bookings that overlap; knows `{count}`.
    conflicts: "overlaps: {count}",
    /// A schedule without anything to book.
    no_resources: "Nothing to book",
    /// The label of the choice how something repeats.
    repeat: "Repeat",
    /// It does not repeat.
    never: "Never",
    /// Every day.
    daily: "Daily",
    /// Every week.
    weekly: "Weekly",
    /// Every month.
    monthly: "Monthly",
    /// Every year.
    yearly: "Yearly",
    /// The label of the interval.
    interval: "Interval",
    /// The interval in days; knows `{count}`.
    interval_days: "Days: {count}",
    /// The interval in weeks; knows `{count}`.
    interval_weeks: "Weeks: {count}",
    /// The interval in months; knows `{count}`.
    interval_months: "Months: {count}",
    /// The interval in years; knows `{count}`.
    interval_years: "Years: {count}",
    /// The button for a larger number; knows `{label}`.
    increase: "More, {label}",
    /// The button for a smaller number; knows `{label}`.
    decrease: "Fewer, {label}",
    /// The label of the days of a weekly rule.
    on_days: "On",
    /// The label of the kind of a monthly rule.
    in_month: "In the month",
    /// A monthly rule by the day of the month; knows `{day}`.
    on_day: "On day {day}",
    /// A monthly rule by a day of the week; knows `{nth}` and `{weekday}`.
    on_nth: "On the {nth} {weekday}",
    /// First to fifth, then last to fifth from the end, divided by commas.
    nths: "1st,2nd,3rd,4th,5th,last,2nd last,3rd last,4th last,5th last",
    /// The label of the end of a rule.
    ends: "Ends",
    /// A rule without an end.
    ends_never: "Never",
    /// A rule that ends after a number.
    ends_after: "After a number",
    /// A rule that ends on a date.
    ends_on: "On a date",
    /// The number of times; knows `{count}`.
    times_count: "Times: {count}",
    /// The last date; knows `{date}`.
    last_date: "Until {date}",
    /// A rule in words, every day.
    says_daily: "Every day",
    /// Every so many days; knows `{count}`.
    says_days: "Every {count} days",
    /// Every week; knows `{days}`.
    says_weekly: "Every week on {days}",
    /// Every so many weeks; knows `{count}` and `{days}`.
    says_weeks: "Every {count} weeks on {days}",
    /// Every month; knows `{day}`.
    says_monthly: "Every month: {day}",
    /// Every so many months; knows `{count}` and `{day}`.
    says_months: "Every {count} months: {day}",
    /// Every year.
    says_yearly: "Every year",
    /// Every so many years; knows `{count}`.
    says_years: "Every {count} years",
    /// A rule with its end; knows `{rule}` and `{end}`.
    says_with_end: "{rule}, {end}",
    /// The end after a number; knows `{count}`.
    says_times: "{count} times",
    /// The end on a date; knows `{date}`.
    says_until: "until {date}",
    /// The working days of a week by hours.
    work_week: "Work week",
    /// The days shown with the number of their week; knows `{days}` and `{number}`.
    week_number: "{days}, week {number}",
    /// The button that starts changing the start of the chosen appointment.
    change_start: "Change start",
    /// The name of the menu of an appointment; knows `{title}`.
    menu: "Actions for {title}",
    /// The name of the menu of a free time; knows `{when}`.
    menu_time: "Actions for {when}",
    /// Opens an appointment to read and change it.
    open: "Open",
    /// The button that opens the menu of the chosen appointment.
    more_actions: "More actions",
    /// Takes an appointment to another time.
    cut_out: "Cut",
    /// Copies an appointment.
    copy: "Copy",
    /// Puts the copied appointment here.
    paste: "Paste",
    /// A new appointment with the same contents.
    duplicate: "Duplicate",
    /// Takes an appointment away.
    delete: "Delete",
    /// How an appointment takes up the time.
    show_as: "Show as",
    /// The time stays free.
    free: "Free",
    /// At work, but somewhere else.
    elsewhere: "Working elsewhere",
    /// It may take place.
    tentative: "Tentative",
    /// The time is taken.
    busy: "Busy",
    /// Out of the office.
    away: "Out of office",
    /// The label of the choice of a category.
    category: "Category",
    /// The label of the choice of a reminder.
    reminder: "Reminder",
    /// No reminder.
    no_reminder: "None",
    /// A reminder when it starts.
    at_start: "At the start",
    /// A reminder some minutes before; knows `{count}`.
    minutes_before: "{count} min before",
    /// A reminder some hours before; knows `{count}`.
    hours_before: "{count} h before",
    /// A reminder some days before; knows `{count}`.
    days_before: "{count} d before",
    /// Only its owner may read it.
    private: "Private",
    /// The label of the answer to an invitation.
    answer: "Answer",
    /// Says yes to an invitation.
    accept: "Accept",
    /// Says perhaps to an invitation.
    perhaps: "Perhaps",
    /// Says no to an invitation.
    decline: "Decline",
    /// A guest who has not answered; knows `{name}`.
    answered_open: "{name}: no answer yet",
    /// A guest who comes; knows `{name}`.
    answered_yes: "{name}: accepted",
    /// A guest who may come; knows `{name}`.
    answered_perhaps: "{name}: perhaps",
    /// A guest who does not come; knows `{name}`.
    answered_no: "{name}: declined",
    /// Said of an invitation without an answer of the user.
    not_answered: "not answered",
    /// Said of an invitation that the user accepted.
    accepted: "accepted",
    /// Said of an invitation that the user may follow.
    perhaps_said: "perhaps",
    /// Said of an invitation that the user declined.
    declined: "declined",
    /// Asks for a new appointment.
    new: "New appointment",
    /// Asks for a new appointment on a whole day.
    new_all_day: "New all-day appointment",
    /// Asks for a new appointment that repeats.
    new_repeating: "New repeating appointment",
    /// Asks for a day to show.
    go_to: "Go to date",
    /// Shows the day that was given.
    show_day: "Show",
    /// The label of the choice of the lines of an hour.
    scale: "Time scale",
    /// Lines that are so many minutes apart; knows `{count}`.
    scale_minutes: "{count} minutes",
    /// The title of the form of an appointment.
    edit_title: "Appointment",
    /// The label of the title.
    title: "Title",
    /// The label of the place.
    place: "Place",
    /// The box for whole days.
    whole_day: "All day",
    /// The label of the first day.
    start_date: "Start date",
    /// The label of the first time.
    start_time: "Start time",
    /// The label of the last day.
    end_date: "End date",
    /// The label of the last time.
    end_time: "End time",
    /// The label of the guests.
    guests: "Guests",
    /// How to write the guests.
    guests_help: "Names or addresses, with commas between them",
    /// The label of the note.
    note: "Notes",
    /// Under a text of the form that takes too long to show.
    too_much: "This text is too long to show it all here. It stays as it is.",
    /// Takes the form over.
    save: "Save",
    /// The title of an appointment without one.
    untitled: "No title",
    /// In which time zone the times of the form are; knows `{zone}`.
    zone_of: "Times of {zone}",
    /// A date or time is missing.
    no_date: "Enter the start and the end",
    /// The end is before the start.
    ends_early: "The end is before the start",
    /// The appointment of the form cannot be changed now.
    not_now: "This appointment is locked or waits for an answer",
    /// The repetition does not fit.
    bad_rule: "The repetition does not fit the date",
    /// The question which dates to open; knows `{title}`.
    ask_open: "Open which dates? {title}",
    /// The question which dates to change; knows `{title}`.
    ask_change: "Change which dates? {title}",
    /// The question which dates to delete; knows `{title}`.
    ask_delete: "Delete which dates? {title}",
    /// Why the question is asked.
    ask_detail: "This appointment repeats.",
    /// For one date.
    this_date: "This date",
    /// For a date and all later ones.
    following: "This and following",
    /// For all dates.
    all_dates: "All dates",
    /// Said when an appointment is copied; knows `{title}`.
    copied: "Copied: {title}",
    /// The host did not take an edit over; knows `{reason}`.
    refused: "Not changed: {reason}",
    /// Said of a time that is drawn for a new appointment; knows `{when}`.
    drawn: "New appointment: {when}",
    /// The name of the column beside the calendar.
    side: "Months and categories",
    /// The label of the search.
    search: "Search appointments",
    /// Nothing further matches the search.
    found_none: "No further match",
    /// The month before the small one.
    month_before: "Month before",
    /// The month after the small one.
    month_after: "Month after",
    /// The label of the categories to show.
    categories: "Categories",
}

impl KitExt for ScheduleMessages {
    fn derive(_: &Kit) -> ScheduleMessages {
        ScheduleMessages::default()
    }
}
