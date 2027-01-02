//! What the views say: days, times, appointments and rules in the words of the `Kit`.

use std::rc::Rc;

use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::name;
use crate::model::schedule::{Answer, Busy, Ends, Occurrence, Repeats, Rule, Schedule, When};
use crate::model::time::{DAY_MS, Date, Weekday, Zone};
use crate::view::messages::{Messages, ScheduleMessages, Written, fill};

pub(super) const MINUTE_MS: i64 = 60_000;
/// How many titles are named before the rest is a number.
const NAMED: usize = 3;

pub(super) type Dates = Rc<dyn Fn(Date) -> String>;
/// A time of day from the minutes after midnight, 0 to 1,440.
pub(super) type Times = Rc<dyn Fn(u16) -> String>;

/// The texts of one build.
#[derive(Clone)]
pub(super) struct Words {
    pub(super) own: Rc<ScheduleMessages>,
    pub(super) base: Rc<Messages>,
    /// How the host writes a day, if it says so.
    pub(super) dates: Option<Dates>,
    written: Option<Rc<Written>>,
    pub(super) times: Times,
}

impl Default for Words {
    fn default() -> Words {
        Words {
            own: Rc::default(),
            base: Rc::default(),
            dates: None,
            written: None,
            times: Rc::new(|minute| format!("{:02}:{:02}", minute / 60, minute % 60)),
        }
    }
}

impl Words {
    /// Takes the texts of the `Kit`.
    pub(super) fn dressed(&mut self, kit: &Kit) {
        self.own = Rc::new(kit.ext::<ScheduleMessages>().into_owned());
        self.base = Rc::new(kit.ext::<Messages>().into_owned());
        self.written = Some(Rc::new(Written::of(kit)));
    }

    pub(super) fn weekday(&self, day: u8) -> String {
        let mut names = self.base.plan_weekdays.split_whitespace();
        names.nth(usize::from(day % 7)).unwrap_or_default().into()
    }

    pub(super) fn month(&self, month: i8) -> String {
        let mut names = self.base.gantt_months.split_whitespace();
        let at = usize::from(month.unsigned_abs()).saturating_sub(1);
        names.nth(at).unwrap_or_default().into()
    }

    pub(super) fn date(&self, day: i64) -> String {
        Date::from_day_number(day).map_or_else(String::new, |date| self.written_date(date))
    }

    pub(super) fn written_date(&self, date: Date) -> String {
        match (&self.dates, &self.written) {
            (Some(own), _) => own(date),
            (None, Some(written)) => {
                let part = |part: i8| part.unsigned_abs();
                written.day(date.year().into(), part(date.month()), part(date.day()))
            }
            (None, None) => date.to_string(),
        }
    }

    /// A day with its day of the week.
    pub(super) fn full_day(&self, day: i64) -> String {
        let weekday = Date::from_day_number(day).map_or(0, |d| d.weekday() as u8);
        format!("{} {}", self.weekday(weekday), self.date(day))
    }

    /// The time of day of wall-clock milliseconds.
    pub(super) fn time(&self, wall: i64) -> String {
        (self.times)((wall.rem_euclid(DAY_MS) / MINUTE_MS) as u16)
    }

    /// The time that ends at `wall`, where midnight is the end of a day and not its start.
    fn end_time(&self, wall: i64) -> String {
        match wall.rem_euclid(DAY_MS) {
            0 => (self.times)(1_440),
            _ => self.time(wall),
        }
    }

    pub(super) fn when(&self, when: &When, zone: &Zone) -> String {
        let [first, after] = when.days(zone);
        let [start, end] = when.wall(zone);
        if when.is_days() {
            if after - first == 1 {
                return self.full_day(first);
            }
            let (from, to) = (self.full_day(first), self.full_day(after - 1));
            return fill(&self.own.days, &[("from", &from), ("to", &to)]);
        }
        let day = self.full_day(first);
        let from = self.time(start);
        if start == end {
            return fill(&self.own.point, &[("day", &day), ("time", &from)]);
        }
        let to = self.end_time(end);
        if after - first == 1 {
            let values = [("day", day.as_str()), ("from", &from), ("to", &to)];
            return fill(&self.own.times, &values);
        }
        let last = self.full_day(after - 1);
        let values = [
            ("day", day.as_str()),
            ("from", &from),
            ("last", &last),
            ("to", &to),
        ];
        fill(&self.own.times_over, &values)
    }

    /// The times alone, for a place with little room.
    pub(super) fn short(&self, when: &When, zone: &Zone) -> String {
        let [start, end] = when.wall(zone);
        if when.is_days() {
            return self.own.all_day.clone();
        }
        let from = self.time(start);
        if start == end {
            return from;
        }
        fill(
            &self.own.short,
            &[("from", &from), ("to", &self.end_time(end))],
        )
    }

    /// Up to three titles, and how many more there are.
    pub(super) fn titles(&self, schedule: &Schedule, all: &[Occurrence]) -> String {
        let title = |o: &Occurrence| name(schedule.appointments()[o.at].title()).into_owned();
        let mut list: Vec<String> = all.iter().take(NAMED).map(title).collect();
        if all.len() > NAMED {
            let more = (all.len() - NAMED).to_string();
            list.push(fill(&self.base.plan_and_more, &[("count", &more)]));
        }
        list.join(", ")
    }

    pub(super) fn count(&self, count: usize) -> String {
        fill(&self.own.count, &[("count", &count.to_string())])
    }

    /// An appointment for a screen reader, with what stands beside it as signs only.
    pub(super) fn occurrence(
        &self,
        schedule: &Schedule,
        zone: &Zone,
        occurrence: &Occurrence,
        marks: Marks,
    ) -> String {
        let item = &schedule.appointments()[occurrence.at];
        let mut parts = vec![item.title().to_owned(), self.when(&occurrence.when, zone)];
        parts.extend(item.place_text().map(str::to_owned));
        parts.extend(item.note_text().map(str::to_owned));
        if occurrence.moved {
            parts.push(self.own.moved.clone());
        } else if item.repeat().is_some() {
            parts.push(self.own.repeats.clone());
        }
        let own = &self.own;
        // That a time is taken is what everyone expects of an appointment.
        parts.extend(match item.busy_kind() {
            Busy::Busy => None,
            busy => Some(busy_text(own, busy).clone()),
        });
        parts.extend(item.own_answer().map(|answer| {
            let said = match answer {
                Answer::Open => &own.not_answered,
                Answer::Accepted => &own.accepted,
                Answer::Tentative => &own.perhaps_said,
                Answer::Declined => &own.declined,
            };
            said.clone()
        }));
        for (on, text) in [
            (item.is_private(), &self.own.private),
            (marks.waiting, &self.own.waiting),
            (marks.locked, &self.own.locked),
        ] {
            if on {
                parts.push(text.clone());
            }
        }
        parts.join(", ")
    }

    /// The day of a month that a rule names, such as "On the 2nd Tue".
    pub(super) fn month_day(&self, repeats: &Repeats) -> String {
        match repeats {
            Repeats::MonthlyOnDay(day) => fill(&self.own.on_day, &[("day", &day.to_string())]),
            Repeats::MonthlyOn { nth, weekday } => {
                let at = usize::from(nth.unsigned_abs()).saturating_sub(1);
                let at = if *nth < 0 { at + 5 } else { at };
                let nth = self.own.nths.split(',').nth(at).unwrap_or_default();
                let weekday = self.weekday(*weekday as u8);
                fill(&self.own.on_nth, &[("nth", nth), ("weekday", &weekday)])
            }
            _ => String::new(),
        }
    }

    /// A rule as a sentence.
    pub(super) fn rule(&self, rule: &Rule) -> String {
        let own = &self.own;
        let count = rule.interval().to_string();
        let one = rule.interval() == 1;
        let pick = |single: &str, many: &str, values: &[(&str, &str)]| {
            let mut all = vec![("count", count.as_str())];
            all.extend_from_slice(values);
            fill(if one { single } else { many }, &all)
        };
        let said = match rule.repeats() {
            Repeats::Daily => pick(&own.says_daily, &own.says_days, &[]),
            Repeats::Weekly(days) => {
                let name = |d: &Weekday| self.weekday(*d as u8);
                let days: Vec<_> = days.iter().map(name).collect();
                let days = days.join(", ");
                pick(&own.says_weekly, &own.says_weeks, &[("days", &days)])
            }
            Repeats::Yearly => pick(&own.says_yearly, &own.says_years, &[]),
            monthly => {
                let day = self.month_day(monthly);
                pick(&own.says_monthly, &own.says_months, &[("day", &day)])
            }
        };
        let end = match rule.end() {
            Ends::Never => return said,
            Ends::After(times) => fill(&own.says_times, &[("count", &times.to_string())]),
            Ends::On(date) => fill(&own.says_until, &[("date", &self.written_date(date))]),
        };
        fill(&own.says_with_end, &[("rule", &said), ("end", &end)])
    }
}

/// What an appointment is besides its time.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Marks {
    pub(super) selected: bool,
    pub(super) waiting: bool,
    pub(super) locked: bool,
    /// It is being changed, and its new place is drawn.
    pub(super) held: bool,
}

/// The rule in the words of the `Kit`, such as "Every 2 weeks on Mon, Wed, until 31 Dec 2026".
/// `date` writes the last date.
pub fn rule_text(rule: &Rule, kit: &Kit, date: impl Fn(Date) -> String + 'static) -> String {
    let mut words = Words {
        dates: Some(Rc::new(date)),
        ..Words::default()
    };
    words.dressed(kit);
    words.rule(rule)
}

/// The name of a resource, or its identity where it is not listed.
pub(super) fn name_of<'a>(list: &'a [crate::model::schedule::Bookable], id: &'a Id) -> &'a str {
    let found = list.iter().find(|b| b.id() == id);
    found.map_or(id.as_str(), |b| b.name())
}

pub(super) fn busy_text(own: &ScheduleMessages, busy: Busy) -> &String {
    match busy {
        Busy::Free => &own.free,
        Busy::Elsewhere => &own.elsewhere,
        Busy::Tentative => &own.tentative,
        Busy::Busy => &own.busy,
        Busy::Away => &own.away,
    }
}
