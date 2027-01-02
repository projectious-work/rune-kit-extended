//! The page `appointments`: the calendar of a made-up team (`calendar-hours`, `recurrence`,
//! `appointment-editing`). The gallery is the host: it takes each change over, for one date or for
//! all, and can undo it.

use rune::{El, Tx, row};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Answer, Appointment, Busy, Exception, Guest, Repeat, Repeats, Rule, Schedule, ScheduleEdit,
    When,
};
use rune_kit_extended::model::time::{Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::schedule::{
    ScheduleEvent, ScheduleProposal, ScheduleSide, ScheduleState, ScheduleView,
};

use super::patterns::button;
use super::{Gallery, export, layout, space};

/// Monday, 2 March 2026.
const MONDAY: i64 = 20_514;
/// How many steps back the page keeps.
const STEPS: usize = 50;

/// The time zones to choose from, with their names.
const ZONES: [(&str, &str, &str); 3] = [
    ("berlin", "Europe/Berlin", "Berlin"),
    ("new-york", "America/New_York", "New York"),
    ("tokyo", "Asia/Tokyo", "Tokyo"),
];

/// The names of the colors.
const CATEGORIES: [&str; 5] = ["Team", "Customers", "Personal", "Planning", "Operations"];

/// The state of the page.
pub struct Diary {
    state: ScheduleState,
    zone: usize,
    /// Whether a change of a repeated appointment holds for all its dates.
    all: bool,
    /// Whether the search, the small month and the categories are shown.
    side: bool,
    before: Vec<Schedule>,
    said: String,
}

fn home() -> Zone {
    Zone::new(ZONES[0].1).unwrap_or_else(|_| Zone::utc())
}

/// A time of the week in Berlin, from the day after Monday and the minute of that day.
pub fn time(day: i64, minute: i64) -> Option<Instant> {
    home().instant_of_wall((MONDAY + day) * super::dates::DAY_MS + minute * 60_000)
}

/// An appointment within one day.
pub fn at(id: &str, title: &str, day: i64, from: i64, to: i64) -> Option<Appointment> {
    let (start, end) = (time(day, from)?, time(day, to)?);
    Some(Appointment::new(id, title, When::Times { start, end }))
}

/// The hours of the office: Monday to Friday, eight to six.
pub fn office() -> WorkCalendar {
    let hours = [WorkInterval::new(8 * 60, 18 * 60)];
    WorkCalendar::default().hours(&hours).unwrap_or_default()
}

fn weekly(days: &[Weekday]) -> Repeat {
    Repeat::new(Rule::new(Repeats::Weekly(days.to_vec())), home())
}

/// One date of a repeated appointment at another time.
fn moved(start: Instant, end: Instant) -> Exception {
    Exception::Moved {
        when: When::Times { start, end },
        resources: Vec::new(),
    }
}

/// Made-up appointments of a made-up team.
fn appointments() -> Vec<Appointment> {
    let days = |id: &str, title: &str, from: i64, to: i64| {
        let start = Date::from_day_number(MONDAY + from)?;
        let end = Date::from_day_number(MONDAY + to)?;
        Some(Appointment::new(id, title, When::Days { start, end }))
    };
    let workdays = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ];
    // Next Tuesday the stand-up is later, once.
    let later = time(8, 11 * 60).zip(time(8, 11 * 60 + 15));
    let mut standup = weekly(&workdays);
    if let (Some((start, end)), Some(date)) = (later, Date::from_day_number(MONDAY + 8)) {
        standup = standup.except(date, moved(start, end));
    }
    let monthly = Repeat::new(Rule::new(Repeats::MonthlyOnDay(5)), home());
    let review = [
        Guest::new("Noor").answered(Answer::Accepted),
        Guest::new("Mira").answered(Answer::Declined),
        Guest::new("Jonas"),
    ];
    let all = [
        at("standup", "Stand-up", 0, 540, 555).map(|a| a.repeating(standup).reminder(Some(5))),
        at("review", "Design review", 0, 600, 690)
            .map(|a| a.place("Room Elbe").guests(review).reminder(Some(15))),
        at("supplier", "Call with the supplier", 0, 630, 660).map(|a| a.color(1)),
        at("lunch", "Lunch with Noor", 1, 720, 780)
            .map(|a| a.color(2).place("Canteen").busy(Busy::Free)),
        at("dentist", "Dentist", 1, 930, 1_020)
            .map(|a| a.color(2).private(true).busy(Busy::Away).reminder(Some(60))),
        at("planning", "Planning", 2, 780, 900).map(|a| a.color(3).note("Bring the roadmap")),
        at("offer", "Offer for the harbour", 2, 930, 990).map(|a| {
            let noor = Guest::new("Noor").answered(Answer::Accepted);
            a.color(1).guests([noor]).answer(Some(Answer::Open))
        }),
        at("course", "Online course", 3, 840, 900).map(|a| {
            a.color(2)
                .busy(Busy::Tentative)
                .repeating(weekly(&[Weekday::Thursday]))
        }),
        at("release", "Release night", 3, 1320, 1530).map(|a| a.color(4)),
        at("invoices", "Pay the invoices", 3, 600, 630).map(|a| a.color(1).repeating(monthly)),
        at("retro", "Look back on the week", 4, 900, 960).map(|a| a.color(3)),
        days("fair", "Trade fair", 2, 5).map(|a| a.color(1).busy(Busy::Elsewhere)),
        days("holiday", "Holiday of Mira", 0, 1).map(|a| a.color(2).busy(Busy::Away)),
    ];
    all.into_iter().flatten().collect()
}

impl Diary {
    pub fn new() -> Diary {
        // The identities are fixed and distinct, so the schedule is never refused.
        let schedule = Schedule::new(appointments()).unwrap_or_default();
        let mut state = ScheduleState::new("diary", schedule, home());
        state.set_zone_label(Some(ZONES[0].2.into()));
        state.set_calendar(Some(office()));
        if let Some(date) = Date::from_day_number(MONDAY + 1) {
            state.show(date);
        }
        Diary {
            state,
            zone: 0,
            all: false,
            side: false,
            before: Vec::new(),
            said: "Right-click or hold an appointment or a free time.".into(),
        }
    }

    fn title(&self, id: &Id) -> String {
        let found = self.state.schedule().appointment(id);
        found.map(|a| a.title().to_owned()).unwrap_or_default()
    }

    /// Shows the changed schedule and keeps the one before for undo.
    fn take(&mut self, schedule: Schedule) {
        self.before.push(self.state.schedule().clone());
        if self.before.len() > STEPS {
            self.before.remove(0);
        }
        self.state.set_schedule(schedule);
    }

    fn undo(&mut self) {
        if let Some(schedule) = self.before.pop() {
            self.state.set_schedule(schedule);
            self.said = "Undone".into();
        }
    }

    fn decide(&mut self, proposal: &ScheduleProposal) {
        let change = &proposal.change;
        let title = self.title(&change.occurrence.appointment);
        let repeated = change.occurrence.date.is_some();
        let schedule = self.state.schedule();
        let changed = if self.all && repeated {
            schedule.applied_to_all(change)
        } else {
            schedule.applied(change)
        };
        match changed {
            Ok(schedule) => {
                self.take(schedule);
                let _ = self.state.accept(proposal.number);
                self.said = match (repeated, self.all) {
                    (true, true) => format!("Changed on all dates: {title}"),
                    (true, false) => format!("Changed on this date: {title}"),
                    _ => format!("Changed: {title}"),
                };
            }
            Err(_) => {
                let _ = self
                    .state
                    .reject(proposal.number, "The calendar has changed");
                self.said = format!("Refused: {title}");
            }
        }
    }

    /// Takes over what the user did in the menu or the form.
    fn edit(&mut self, edit: &ScheduleEdit) {
        let (done, title) = match edit {
            ScheduleEdit::Add(new) => ("Added", new.title().to_owned()),
            ScheduleEdit::Replace { record, .. } => ("Changed", record.title().to_owned()),
            ScheduleEdit::Remove { occurrence, .. } => {
                ("Deleted", self.title(&occurrence.appointment))
            }
            _ => ("Changed", "the calendar".to_owned()),
        };
        if let Ok(schedule) = self.state.schedule().edited(edit) {
            self.take(schedule);
            self.said = format!("{done}: {title}");
        } else {
            self.state.refuse("The calendar has changed");
            self.said = format!("Refused: {title}");
        }
    }

    fn event(&mut self, event: ScheduleEvent) {
        match event {
            ScheduleEvent::Selected(Some(id)) => {
                let title = self.title(&id.appointment);
                // What was just added or changed is chosen too, which needs no word of its own.
                if !self.said.ends_with(&title) {
                    self.said = format!("Selected: {title}");
                }
            }
            ScheduleEvent::Activated(id) => {
                self.said = format!("Opened: {}", self.title(&id.appointment));
            }
            ScheduleEvent::Edited(edit) => self.edit(&edit),
            ScheduleEvent::Proposed(proposal) => self.decide(&proposal),
            // Where the user goes and what is not chosen any more needs no word.
            _ => {}
        }
    }

    fn set_zone(&mut self, at: usize) {
        let Some((_, name, label)) = ZONES.get(at) else {
            return;
        };
        if let Ok(zone) = Zone::new(name) {
            self.zone = at;
            self.state.set_zone(zone);
            self.state.set_zone_label(Some((*label).into()));
            // The team is in Berlin: elsewhere its time stands beside.
            let second = (at > 0).then(|| (home(), ZONES[0].2.to_owned()));
            self.state.set_second_zone(second);
            self.said = format!("Times of {label}");
        }
    }
}

/// The choice of a time zone, and which dates a change holds for.
fn choices(diary: &Diary, k: &Kit) -> [El; 2] {
    let mut zones = SegmentedControl::new(&ZONES.map(|z| z.2), Some(diary.zone))
        .label("Time zone")
        .key("diary/zone")
        .width(Some(260.0));
    for (at, (id, ..)) in ZONES.iter().enumerate() {
        zones = zones.segment_key(at, format!("diary/zone/{id}"));
    }
    let dates = SegmentedControl::new(&["This date", "All dates"], Some(usize::from(diary.all)))
        .label("Changes of repeated appointments")
        .key("diary/dates")
        .width(Some(180.0))
        .segment_key(0, "diary/dates/this")
        .segment_key(1, "diary/dates/all");
    [
        zones
            .on_pick(|g: &mut Gallery, at, _| g.diary.set_zone(at))
            .build(k),
        dates
            .on_pick(|g: &mut Gallery, at, _| g.diary.all = at == 1)
            .build(k),
    ]
}

/// The page. `room` is the width beside the navigation.
pub fn page(state: &Gallery, k: &Kit, room: f32) -> El {
    let diary = &state.diary;
    let mut items = choices(diary, k).to_vec();
    let label = if diary.side {
        "Hide categories"
    } else {
        "Search and categories"
    };
    items.push(button(k, "diary/aside", label, |g| {
        g.diary.side = !g.diary.side;
    }));
    if !diary.before.is_empty() {
        items.push(button(k, "diary/undo", "Undo last change", |g| {
            g.diary.undo()
        }));
    }
    let said = layout::status(k, "diary/said", &diary.said);
    let controls = layout::controls(k, items);
    let now = time(1, 10 * 60 + 40);
    let side = diary.side.then(|| {
        let mut side = ScheduleSide::new(|g: &Gallery| &g.diary.state, |g| &mut g.diary.state)
            .categories(CATEGORIES)
            .width(space::SIDE - 2.0 * space::ring(k))
            .on_event(|g: &mut Gallery, event, _: &mut Tx| g.diary.event(event));
        if let Some(now) = now {
            side = side.now(now);
        }
        layout::side(k, "diary/column", [side.build(state, k)])
    });
    // Without room for both the column stands alone until it is hidden again.
    if let (Some(side), true) = (&side, room < space::COMPACT) {
        return layout::told(k, Some(controls), said, row().child(side.clone()), None);
    }
    let mut view = ScheduleView::new(
        "Appointments of the team",
        |g: &Gallery| &g.diary.state,
        |g| &mut g.diary.state,
    )
    .editable(true)
    .categories(CATEGORIES)
    .on_event(|g: &mut Gallery, event, _: &mut Tx| g.diary.event(event));
    if let Some(now) = now {
        view = view.now(now);
    }
    let view = export::on(
        state,
        k,
        "appointments",
        |g| &g.diary.state,
        view.build_in(state, k, &mut state.layers.borrow_mut()),
    );
    layout::told(k, Some(controls), said, layout::panel(k, view), side)
}
