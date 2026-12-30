//! Days as numbers, so that a canvas needs no calendar library: the count of days since 1970-01-01, as
//! the day number of a date has it elsewhere in the library.

/// The first and the last day that a record can have: those of the years 1 to 9999.
pub(super) const DAYS: [i64; 2] = [-719_162, 2_932_896];

/// The day with this year, month and day of the month, or `None` where the calendar does not have it.
pub fn day_of(year: i32, month: u8, day: u8) -> Option<i64> {
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || day == 0 {
        return None;
    }
    // The calendar in years that begin with March, so that the leap day is their last.
    let (year, month, day) = (i64::from(year), i64::from(month), i64::from(day));
    let years = if month > 2 { year } else { year - 1 };
    let months = (month + 9) % 12;
    let days = (153 * months + 2) / 5 + day - 1;
    let out = 365 * years + years / 4 - years / 100 + years / 400 + days - 719_468;
    // The 31st of a month with 30 days is a day of the next one.
    (date_of(out) == Some((i32::try_from(year).ok()?, month as u8, day as u8))).then_some(out)
}

/// The year, the month and the day of the month of a day.
pub fn date_of(day: i64) -> Option<(i32, u8, u8)> {
    if !(DAYS[0]..=DAYS[1]).contains(&day) {
        return None;
    }
    let days = day + 719_468;
    let era = days.div_euclid(146_097);
    let rest = days.rem_euclid(146_097);
    let years = (rest - rest / 1_460 + rest / 36_524 - rest / 146_096) / 365;
    let of_year = rest - (365 * years + years / 4 - years / 100);
    let months = (5 * of_year + 2) / 153;
    let date = of_year - (153 * months + 2) / 5 + 1;
    let month = if months < 10 { months + 3 } else { months - 9 };
    let year = years + era * 400 + i64::from(month <= 2);
    Some((
        i32::try_from(year).ok()?,
        u8::try_from(month).ok()?,
        u8::try_from(date).ok()?,
    ))
}

/// The day of the week: 0 for Monday, 6 for Sunday.
pub fn weekday_of(day: i64) -> u8 {
    // 1970-01-01 was a Thursday.
    (day + 3).rem_euclid(7) as u8
}

/// The first day of the month that is `months` after that of `day`; it stays within the years that can
/// be written.
pub(crate) fn month_from(day: i64, months: i64) -> i64 {
    let Some((year, month, _)) = date_of(day.clamp(DAYS[0], DAYS[1])) else {
        return DAYS[0];
    };
    let at = i64::from(year) * 12 + i64::from(month) - 1;
    let at = at.saturating_add(months).clamp(12, 9_999 * 12 + 11);
    let year = i32::try_from(at / 12).unwrap_or(1);
    day_of(year, (at % 12 + 1) as u8, 1).unwrap_or(DAYS[0])
}

/// Reads `2026-03-02`, `2.3.2026` and `3/2/2026`, the last with the month first.
pub(super) fn read_day(text: &str) -> Option<i64> {
    let text = text.trim();
    let parts = |sign: char| -> Option<[i32; 3]> {
        let mut parts = text.split(sign).map(str::trim);
        let mut next = || {
            let part = parts.next()?;
            let digits = (1..=4).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| part.parse().ok())?
        };
        let all = [next()?, next()?, next()?];
        parts.next().is_none().then_some(all)
    };
    let of = |year: i32, month: i32, day: i32| {
        // Two digits mean a year of this century.
        let year = if year < 100 { year + 2_000 } else { year };
        day_of(year, u8::try_from(month).ok()?, u8::try_from(day).ok()?)
    };
    if let Some([year, month, day]) = parts('-') {
        return of(year, month, day);
    }
    if let Some([day, month, year]) = parts('.') {
        return of(year, month, day);
    }
    parts('/').and_then(|[month, day, year]| of(year, month, day))
}

/// A day as `2026-03-02`.
pub(super) fn write_day(day: i64) -> String {
    date_of(day).map_or_else(String::new, |(y, m, d)| format!("{y:04}-{m:02}-{d:02}"))
}
