//! The present time as the host tells it, and how days and times are written.

use rune_kit::Kit;

use crate::model::time::{Date, Instant, Zone};
use crate::view::messages::{NoticeMessages, fill};

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// The present time and the time zone of the user. The library reads neither itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeClock {
    now: Instant,
    zone: Zone,
}

impl NoticeClock {
    /// The clock at `now` in `zone`.
    pub fn new(now: Instant, zone: Zone) -> NoticeClock {
        NoticeClock { now, zone }
    }

    /// The day of an instant, counted from 1970-01-01.
    pub(super) fn day(&self, at: Instant) -> i64 {
        self.zone.wall_millis(at).div_euclid(DAY)
    }

    /// The name of a day: today, yesterday, or its date.
    pub(super) fn day_name(&self, day: i64, kit: &Kit) -> String {
        let messages = kit.ext::<NoticeMessages>();
        match self.day(self.now) - day {
            0 => return messages.today.clone(),
            1 => return messages.yesterday.clone(),
            _ => {}
        }
        let Some(date) = Date::from_day_number(day) else {
            return String::new();
        };
        let at = usize::try_from(date.month() - 1).unwrap_or(0);
        let month = messages.months.get(at).map_or("", String::as_str);
        let (day, year) = (date.day().to_string(), date.year().to_string());
        let parts = [("day", &*day), ("month", month), ("year", &*year)];
        fill(&messages.date, &parts)
    }

    /// The time of day of an instant.
    pub(super) fn time(&self, at: Instant, kit: &Kit) -> String {
        let minutes = self.zone.wall_millis(at).rem_euclid(DAY) / MINUTE;
        let hour = (minutes / 60).to_string();
        let minute = format!("{:02}", minutes % 60);
        let parts = [("hour", &*hour), ("minute", &*minute)];
        fill(&kit.ext::<NoticeMessages>().time, &parts)
    }
}
