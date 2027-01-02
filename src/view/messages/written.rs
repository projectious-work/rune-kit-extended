//! How the views write numbers and days that people read: one way for tables, charts and plans, from
//! the [`Locale`] and the [`InputMessages`] of the `Kit`.

use rune_kit::Kit;

use super::{InputMessages, Locale, fill};

/// From this many digits on, the whole part of a number stands in groups of three. A shorter number
/// is easy to read as it is, and a year never gets a separator.
const GROUPED: usize = 5;

/// The conventions of a `Kit`, to keep in the closures of a view.
// Not every set of features writes numbers and days.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub(crate) struct Written {
    decimal: char,
    group: Option<char>,
    months: [String; 12],
    day: String,
    day_short: String,
    month: String,
}

#[allow(dead_code)]
impl Written {
    pub(crate) fn of(kit: &Kit) -> Written {
        let locale = kit.ext::<Locale>();
        let words = kit.ext::<InputMessages>();
        let mut months = words.date_months_short.split_whitespace();
        Written {
            decimal: locale.decimal,
            group: locale.group.filter(|sign| *sign != locale.decimal),
            months: std::array::from_fn(|_| months.next().unwrap_or_default().to_owned()),
            day: words.written_day.clone(),
            day_short: words.written_day_short.clone(),
            month: words.written_month.clone(),
        }
    }

    /// A number that was written with `.` and without groups, as this locale writes it. Signs, units
    /// and exponents around the digits stay; a text without digits comes back as it is.
    /// Give it the number alone: only the first digits of a sentence get groups.
    ///
    /// A whole number of four digits can be a year and stays as it is; see [`Written::amount`].
    pub(crate) fn number(&self, plain: &str) -> String {
        self.grouped(plain, GROUPED)
    }

    /// As [`Written::number`], for what is surely no year: sums, counts and the values of an axis.
    /// So 4,374 and 21,118 stand below each other in the same way.
    pub(crate) fn amount(&self, plain: &str) -> String {
        self.grouped(plain, 4)
    }

    fn grouped(&self, plain: &str, from: usize) -> String {
        let Some(start) = plain.find(|c: char| c.is_ascii_digit()) else {
            return plain.to_owned();
        };
        let (before, rest) = plain.split_at(start);
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let (whole, rest) = rest.split_at(end);
        let places = rest.strip_prefix('.');
        let places = places.filter(|p| p.starts_with(|c: char| c.is_ascii_digit()));
        // A year has no decimal places.
        let from = if places.is_some() { 4 } else { from };
        let mut out = String::with_capacity(plain.len() + whole.len() / 3);
        out.push_str(before);
        for (at, digit) in whole.chars().enumerate() {
            let left = whole.len() - at;
            if whole.len() >= from
                && at > 0
                && left.is_multiple_of(3)
                && let Some(sign) = self.group
            {
                out.push(sign);
            }
            out.push(digit);
        }
        if let Some(places) = places {
            out.push(self.decimal);
            out.push_str(places);
        } else {
            out.push_str(rest);
        }
        out
    }

    /// `2 Mar 2026`; `month` counts from 1.
    pub(crate) fn day(&self, year: i32, month: u8, day: u8) -> String {
        self.fill(&self.day, year, month, day)
    }

    /// `2 Mar`, where the year is clear.
    pub(crate) fn day_short(&self, year: i32, month: u8, day: u8) -> String {
        self.fill(&self.day_short, year, month, day)
    }

    /// When something was said: `09:05` today, otherwise with the day.
    #[cfg(feature = "marks")]
    pub(crate) fn moment(
        &self,
        when: crate::model::time::Instant,
        now: Option<crate::model::time::Instant>,
        zone: &crate::model::time::Zone,
    ) -> String {
        use crate::model::time::{DAY_MS, Date};
        let wall = zone.wall_millis(when);
        let day = |wall: i64| Date::from_day_number(wall.div_euclid(DAY_MS));
        let Some(date) = day(wall) else {
            return String::new();
        };
        let today = now.and_then(|now| day(zone.wall_millis(now)));
        let minutes = wall.rem_euclid(DAY_MS) / 60_000;
        let clock = format!("{:02}:{:02}", minutes / 60, minutes % 60);
        if today == Some(date) {
            return clock;
        }
        let year = i32::from(date.year());
        let [month, of_month] = [date.month(), date.day()].map(|v| v.unsigned_abs());
        let day = if today.is_some_and(|today| today.year() == date.year()) {
            self.day_short(year, month, of_month)
        } else {
            self.day(year, month, of_month)
        };
        format!("{day}, {clock}")
    }

    /// `Mar 2026`.
    pub(crate) fn month(&self, year: i32, month: u8) -> String {
        self.fill(&self.month, year, month, 1)
    }

    /// `Mar`, where the year is clear.
    pub(crate) fn month_short(&self, month: u8) -> String {
        let at = usize::from(month).saturating_sub(1);
        self.months.get(at).cloned().unwrap_or_default()
    }

    fn fill(&self, template: &str, year: i32, month: u8, day: u8) -> String {
        let at = usize::from(month).saturating_sub(1);
        let name = self.months.get(at).map_or("", String::as_str);
        fill(
            template,
            &[
                ("day", &day.to_string()),
                ("month", name),
                ("year", &year.to_string()),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::messages::german;

    #[test]
    fn numbers_get_groups_from_five_digits_on() {
        let en = Written::of(&Kit::neutral(false));
        for (plain, want) in [
            ("0", "0"),
            ("2026", "2026"),
            ("13777", "13,777"),
            ("-1234567.891", "-1,234,567.891"),
            ("5569.91", "5,569.91"),
            ("345138 €", "345,138 €"),
            ("0.12345", "0.12345"),
            ("1e21", "1e21"),
            ("n/a", "n/a"),
            ("12.", "12."),
        ] {
            assert_eq!(en.number(plain), want);
        }
        assert_eq!(en.amount("4374"), "4,374");
        assert_eq!(en.amount("999"), "999");
        let de = Written::of(&german(Kit::neutral(false)));
        assert_eq!(de.amount("4374 h"), "4.374 h");
        assert_eq!(de.number("-50019322.08"), "-50.019.322,08");
    }

    #[test]
    fn days_name_their_month() {
        let en = Written::of(&Kit::neutral(false));
        assert_eq!(en.day(2026, 3, 2), "2 Mar 2026");
        assert_eq!(en.day_short(2026, 12, 31), "31 Dec");
        assert_eq!(en.month(2026, 1), "Jan 2026");
        assert_eq!(en.month_short(12), "Dec");
        let de = Written::of(&german(Kit::neutral(false)));
        assert_eq!(de.day(2026, 3, 2), "2. Mär 2026");
    }
}
