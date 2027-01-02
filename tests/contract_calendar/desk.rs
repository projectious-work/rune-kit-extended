//! The host of the tests of `ScheduleView`, `ScheduleSide` and their menus and forms.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Appointment, Guest, OccurrenceId, Repeat, Repeats, Rule, Schedule, When,
};
use rune_kit_extended::model::time::{Date, Instant, WorkCalendar};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Runtime, Tx, row};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::messages::ScheduleMessages;
use rune_kit_extended::view::schedule::{
    ScheduleEvent, ScheduleProposal, ScheduleSide, ScheduleState, ScheduleView,
};

use crate::bench::{
    berlin, day, day_text, is_seen, marked, middle, name, named, press_at, time_text, wall,
};
use crate::support::settle;

pub const MONDAY: &str = "2026-03-02";
pub const TUESDAY: &str = "2026-03-03";
pub const WEDNESDAY: &str = "2026-03-04";
pub const THURSDAY: &str = "2026-03-05";

pub struct Desk {
    pub state: ScheduleState,
    pub events: Vec<ScheduleEvent>,
    pub editable: bool,
    pub locked: Vec<Id>,
    pub now: Option<Instant>,
    pub categories: Vec<&'static str>,
    /// With menus and form.
    pub layer: bool,
    pub side: bool,
    pub away: bool,
    /// An entry of the host in the menu of an appointment.
    pub entry: bool,
    /// The host carries out each edit at once.
    pub obeys: bool,
    /// The texts without marks, for narrow windows.
    pub plain: bool,
}

impl Desk {
    pub fn new(appointments: Vec<Appointment>) -> Desk {
        let schedule = Schedule::new(appointments).unwrap();
        let mut state = ScheduleState::new("desk", schedule, berlin());
        state.set_scale(Some(30));
        state.show(day(TUESDAY));
        Desk {
            state,
            events: Vec::new(),
            editable: true,
            locked: Vec::new(),
            now: None,
            categories: Vec::new(),
            layer: false,
            side: false,
            away: false,
            entry: false,
            obeys: false,
            plain: false,
        }
    }

    pub fn with_layer(appointments: Vec<Appointment>) -> Desk {
        let mut desk = Desk::new(appointments);
        desk.layer = true;
        desk.obeys = true;
        desk
    }

    fn hear(&mut self, event: ScheduleEvent, _: &mut Tx) {
        if let (true, ScheduleEvent::Edited(edit)) = (self.obeys, &event) {
            let next = self.state.schedule().edited(edit).unwrap();
            self.state.set_schedule(next);
        }
        self.events.push(event);
    }

    pub fn proposals(&self) -> Vec<&ScheduleProposal> {
        let all = self.events.iter();
        all.filter_map(|e| match e {
            ScheduleEvent::Proposed(p) => Some(p),
            _ => None,
        })
        .collect()
    }

    pub fn edits(&self) -> usize {
        let all = self.events.iter();
        all.filter(|e| matches!(e, ScheduleEvent::Edited(_)))
            .count()
    }

    pub fn requested(&self) -> Vec<When> {
        let all = self.events.iter();
        all.filter_map(|e| match e {
            ScheduleEvent::Requested(when) => Some(*when),
            _ => None,
        })
        .collect()
    }

    /// Where the cursor went last.
    pub fn cursor(&self) -> Option<(Date, u16)> {
        let all = self.events.iter().rev();
        all.filter_map(|e| match e {
            ScheduleEvent::CursorMoved { date, minute } => Some((*date, *minute)),
            _ => None,
        })
        .next()
    }

    pub fn appointment(&self, id: &str) -> Option<&Appointment> {
        self.state.schedule().appointment(&Id::new(id))
    }

    pub fn is_selected(&self, id: &OccurrenceId) -> bool {
        self.state.selected() == Some(id)
    }
}

/// The texts of a calendar with the marks that the tests look for.
fn messages() -> ScheduleMessages {
    marked!(
        ScheduleMessages::default(),
        accept conflicts count times_over row_before row_after agenda all_dates all_day apply ask_change ask_delete away bad_rule busy cancel cut taken increase decrease
        interval ends ends_after ends_never ends_on times_count
        category change_end change_start changed copy cut_out day day_after day_before decline
        delete dismiss duplicate earlier edit_title elsewhere end_date end_time ends_early
        following found_none free go_to guests is_locked is_waiting later locked longer menu
        menu_time month month_after month_before more more_actions more_named move_it never new
        new_all_day new_repeating next no_date no_reminder no_resources not_now note nothing now
        on_day open outside overlaps paste perhaps place previous private refused rejected
        reminder repeat save search short shorter show_as show_day start_date start_time
        tentative this_date title too_much waiting week week_number whole_day work_week year
        scale scale_minutes minutes_before hours_before zone_of daily weekly monthly yearly
        answered_no answered_perhaps answered_yes answered_open preview preview_on
    )
}

pub fn kit(plain: bool) -> Kit {
    let texts = if plain {
        ScheduleMessages::default()
    } else {
        messages()
    };
    Kit::neutral(false).with_ext(texts)
}

fn view(desk: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit(desk.plain);
    let mut layer: Vec<El> = Vec::new();
    let mut body = row().w_full().h_full();
    if desk.side {
        let mut side = ScheduleSide::new(|d: &Desk| &d.state, |d| &mut d.state)
            .categories(desk.categories.clone())
            .width(240.0)
            .on_event(Desk::hear);
        if let Some(now) = desk.now {
            side = side.now(now);
        }
        body = body.child(side.build(desk, &kit));
    }
    if !desk.away {
        let mut view = ScheduleView::new("Team", |d: &Desk| &d.state, |d| &mut d.state)
            .editable(desk.editable)
            .locked(desk.locked.clone())
            .categories(desk.categories.clone())
            .format_date(day_text)
            .format_time(time_text)
            .on_event(Desk::hear);
        if let Some(now) = desk.now {
            view = view.now(now);
        }
        if desk.entry {
            view = view.entry("bill", "Write a bill");
        }
        body = body.child(if desk.layer {
            view.build_in(desk, &kit, &mut layer)
        } else {
            view.build(desk, &kit)
        });
    }
    root(body, layer)
}

pub fn open(desk: Desk) -> Runtime<Desk> {
    open_at(desk, (1400.0, 900.0))
}

pub fn open_at(desk: Desk, size: (f32, f32)) -> Runtime<Desk> {
    let mut rt = Runtime::new(desk, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// A phone: 390 points wide, for fingers.
pub fn open_phone(mut desk: Desk) -> Runtime<Desk> {
    desk.plain = true;
    let mut rt = Runtime::new(desk, view, (390.0, 800.0), Env::new(false, 1.0));
    rt.set_touch_controls(true);
    settle(&mut rt);
    rt
}

/// From one minute of a day in Berlin to another. Every title of the tests starts with `#`.
pub fn timed(id: &str, title: &str, date: &str, from: i64, to: i64) -> Appointment {
    Appointment::new(id, title, times(date, from, to))
}

pub fn times(date: &str, from: i64, to: i64) -> When {
    let zone = berlin();
    When::Times {
        start: wall(&zone, date, from),
        end: wall(&zone, date, to),
    }
}

/// Whole days; `end` is the day after the last one.
pub fn days(start: &str, end: &str) -> When {
    When::Days {
        start: day(start),
        end: day(end),
    }
}

pub fn repeating(appointment: Appointment, rule: Rule) -> Appointment {
    appointment.repeating(Repeat::new(rule, berlin()))
}

pub fn daily() -> Rule {
    Rule::new(Repeats::Daily)
}

pub fn guest(name: &str) -> Guest {
    Guest::new(name)
}

pub fn office(from: u16, to: u16) -> WorkCalendar {
    let hours = rune_kit_extended::model::time::WorkInterval::new(from, to);
    WorkCalendar::default().hours(&[hours]).unwrap()
}

/// The parts that stand for an appointment with this title: their names have its days.
/// From left to right, each once, also where parts within it carry the same name.
pub fn cards(rt: &Runtime<Desk>, title: &str) -> Vec<ElementInfo> {
    let mut all = named(rt, &[title, "<"]);
    all.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
    let mut kept: Vec<ElementInfo> = Vec::new();
    for one in all {
        let (x, y) = middle(one.rect);
        let within = |k: &ElementInfo| {
            let [left, top, w, h] = k.rect;
            name(k) == name(&one) && x >= left && x <= left + w && y >= top && y <= top + h
        };
        if !kept.iter().any(within) {
            kept.push(one);
        }
    }
    kept
}

pub fn card(rt: &Runtime<Desk>, title: &str) -> ElementInfo {
    crate::bench::part(rt, &[title, "<"])
}

/// The day and the first time in the name of a slot.
fn slot_of(part: &ElementInfo) -> Option<(String, String)> {
    let words = name(part);
    if words.contains('#') {
        return None;
    }
    let date = words.split_once('<')?.1.split_once('>')?.0;
    let time = words.split_once('[')?.1.split_once(']')?.0;
    Some((format!("<{date}>"), format!("[{time}]")))
}

/// Every slot of the grid: its day, its time and its part.
pub fn slots(rt: &Runtime<Desk>) -> Vec<(String, String, ElementInfo)> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && e.role != "text" && e.rect[3] < 400.0)
        .filter_map(|e| slot_of(&e).map(|(date, time)| (date, time, e)))
        .collect()
}

pub fn slot(rt: &Runtime<Desk>, date: &str, minute: u16) -> ElementInfo {
    let (date, time) = (day_text(day(date)), time_text(minute));
    let all = slots(rt);
    let found = all.iter().find(|(d, t, _)| *d == date && *t == time);
    let found = found.map(|(_, _, part)| part.clone());
    found.unwrap_or_else(|| {
        let names: Vec<_> = all.iter().map(|(d, t, _)| format!("{d}{t}")).collect();
        panic!("no slot {date} {time} in {names:?}")
    })
}

/// The days whose slots the window shows, in order.
pub fn days_seen(rt: &Runtime<Desk>) -> Vec<String> {
    let all = slots(rt).into_iter().filter(|(_, _, part)| is_seen(part));
    let mut days: Vec<_> = all.map(|(date, _, _)| date).collect();
    days.sort();
    days.dedup();
    days
}

/// The time of the first slot that is seen whole.
pub fn first_time(rt: &Runtime<Desk>) -> String {
    let all = slots(rt).into_iter();
    let whole = all.filter(|(_, _, part)| part.visible[3] > part.rect[3] * 0.6);
    whole.map(|(_, time, _)| time).min().unwrap()
}

/// Puts the cursor and the keys on a free slot.
pub fn stand_at(rt: &mut Runtime<Desk>, date: &str, minute: u16) {
    let part = slot(rt, date, minute);
    press_at(rt, middle(part.rect));
    rt.state.events.clear();
    rt.take_announcements();
}

/// Presses an appointment once, which chooses it.
pub fn choose(rt: &mut Runtime<Desk>, title: &str) {
    let part = card(rt, title);
    press_at(rt, middle(part.visible));
    rt.state.events.clear();
    rt.take_announcements();
}
