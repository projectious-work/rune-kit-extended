//! Appointments from others: whatever a rule, a time or a title holds, the views draw it, take keys
//! and presses, and end soon. The inputs are made from a fixed seed.

use rune_kit_extended::model::schedule::{
    Appointment, Ends, Repeat, Repeats, Rule, Schedule, When,
};
use rune_kit_extended::model::time::{Date, Instant, Weekday, Zone};
use rune_kit_extended::rune::{Env, Key, Runtime, col};
use rune_kit_extended::view::schedule::{
    BookingState, BookingView, BookingZoom, ScheduleMode, ScheduleState, ScheduleView,
};

use super::support::*;

/// Xorshift: the same numbers in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        i64::try_from(self.0 >> 2).unwrap() % end
    }

    fn date(&mut self) -> Date {
        let ends = [Date::new(-9999, 1, 1), Date::new(9999, 12, 31)];
        let [first, last] = ends.map(|d| d.unwrap().day_number());
        let day = match self.below(4) {
            0 => first + self.below(40),
            1 => last - self.below(40),
            _ => date(2).day_number() + self.below(60) - 30,
        };
        Date::from_day_number(day).unwrap()
    }

    fn when(&mut self) -> Option<When> {
        let start = self.date();
        if self.below(3) == 0 {
            let end = Date::from_day_number(start.day_number() + self.below(4_000))?;
            return Some(When::Days { start, end });
        }
        let start = start.day_number() * 86_400_000 + self.below(86_400_000);
        let long = [0, 1, 900_000, 86_400_000, 40 * 86_400_000][self.below(5) as usize];
        let (start, end) = (Instant::from_millis(start)?, start + long);
        let end = Instant::from_millis(end)?;
        Some(When::Times { start, end })
    }

    fn rule(&mut self) -> Rule {
        let weekday = Weekday::ALL[self.below(7) as usize];
        let repeats = match self.below(5) {
            0 => Repeats::Daily,
            1 => Repeats::Weekly(vec![weekday, weekday, Weekday::Sunday]),
            2 => Repeats::MonthlyOnDay(self.below(256) as u8),
            3 => Repeats::MonthlyOn {
                nth: (self.below(256) - 128) as i8,
                weekday,
            },
            _ => Repeats::Yearly,
        };
        let ends = match self.below(3) {
            0 => Ends::Never,
            1 => Ends::After(self.below(65_536) as u16),
            _ => Ends::On(self.date()),
        };
        Rule::new(repeats)
            .every(self.below(i64::from(u16::MAX)) as _)
            .ends(ends)
    }

    fn appointment(&mut self, at: usize) -> Option<Appointment> {
        let title = match self.below(5) {
            0 => String::new(),
            1 => "\u{202e}\0\n\t\u{200d}".into(),
            2 => "long ".repeat(4_000),
            3 => "עברית 日本語 🇩🇪👩‍👩‍👧".into(),
            _ => "Meeting".into(),
        };
        let out = Appointment::new(format!("a/{at}@#"), title, self.when()?)
            .color(self.below(i64::MAX) as usize)
            .resources(["elbe", "elbe", "nowhere"]);
        Some(match self.below(3) {
            0 => out.repeating(Repeat::new(self.rule(), berlin())),
            _ => out,
        })
    }

    /// A schedule of what the model takes: one that it refuses is no schedule.
    fn schedule(&mut self, count: usize) -> Schedule {
        let all: Vec<_> = (0..count).filter_map(|at| self.appointment(at)).collect();
        let good = all
            .into_iter()
            .filter(|a| Schedule::new(vec![a.clone()]).is_ok());
        Schedule::new(good.collect()).unwrap()
    }
}

const KEYS: [&str; 6] = ["n", "m", "e", "p", "t", " "];

fn keys<S>(rt: &mut Runtime<S>, dice: &mut Dice, key: &str) {
    focus(rt, key);
    let all = [
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::PageUp,
        Key::PageDown,
        Key::Home,
        Key::End,
        Key::Enter,
        Key::Escape,
    ];
    for _ in 0..12 {
        let at = dice.below(16) as usize;
        match all.get(at) {
            Some(key) => press(rt, key.clone()),
            None => letter(rt, KEYS[at - all.len()]),
        }
    }
}

fn calendars(seed: u64) {
    let mut dice = Dice(seed);
    for mode in ScheduleMode::ALL {
        let schedule = dice.schedule(30);
        let mut state = ScheduleState::new("cal", schedule, berlin());
        state.set_second_zone(Some((Zone::new("Asia/Kathmandu").unwrap(), String::new())));
        state.set_mode(mode);
        state.show(dice.date());
        let view = |s: &ScheduleState, _: &mut rune_kit_extended::rune::Cx<ScheduleState>| {
            let view = ScheduleView::new("Calendar", |s: &ScheduleState| s, |s| s);
            let view = view.editable(true).build(s, &WIDE.kit());
            col().size(WIDE.size.0, WIDE.size.1).child(view)
        };
        let mut rt = Runtime::new(state, view, WIDE.size, Env::new(false, 1.0));
        settle(&mut rt);
        keys(&mut rt, &mut dice, "cal/grid");
        assert!(rt.elements().len() < 6_000, "{mode:?}");
    }
}

#[test]
fn hostile_appointments_do_not_stop_the_calendar_1() {
    calendars(0x9E37_79B9_7F4A_7C15);
}

#[test]
fn hostile_appointments_do_not_stop_the_calendar_2() {
    calendars(0x0123_4567_89AB_CDEF);
}

#[test]
fn hostile_appointments_do_not_stop_the_bookings() {
    let mut dice = Dice(0xD1B5_4A32_D192_ED03);
    for zoom in [BookingZoom::Day, BookingZoom::Week] {
        let schedule = dice.schedule(60);
        let mut state = BookingState::new("plan", schedule, bookables(), berlin());
        state.set_zoom(zoom);
        state.show(dice.date());
        let view = |s: &BookingState, _: &mut rune_kit_extended::rune::Cx<BookingState>| {
            let view = BookingView::new("Rooms", |s: &BookingState| s, |s| s);
            let view = view.editable(true).build(s, &WIDE.kit());
            col().size(WIDE.size.0, WIDE.size.1).child(view)
        };
        let mut rt = Runtime::new(state, view, WIDE.size, Env::new(false, 1.0));
        settle(&mut rt);
        keys(&mut rt, &mut dice, "plan/grid");
    }
}
