//! When a work came out.

/// A date as far as it is known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryDate {
    /// The year, for the order.
    pub year: Option<i32>,
    /// The month, from 1.
    pub month: Option<u8>,
    /// The day, from 1.
    pub day: Option<u8>,
    /// The year as people read it, such as `1984–1986` or `in press`; empty without a date.
    pub shown: String,
}

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// The number of a month from its English name or number.
pub(super) fn month(text: &str) -> Option<u8> {
    let text = text.trim();
    let named = text.get(..3).and_then(|start| {
        let at = MONTHS.iter().position(|m| start.eq_ignore_ascii_case(m))?;
        u8::try_from(at + 1).ok()
    });
    named.or_else(|| text.parse().ok().filter(|month| (1..=12).contains(month)))
}

impl EntryDate {
    /// Reads `2019`, `2019-03`, `2019-03-12`, a range of them with `/`, or any other words, which are
    /// shown as they are.
    pub fn read(text: &str) -> EntryDate {
        let text = text.trim();
        let mut ends = text.splitn(2, '/');
        let first = one(ends.next().unwrap_or_default());
        let last = ends.next().map(one);
        let Some(mut first) = first else {
            // The order takes the first year that the words name.
            let years = text.split(|c: char| !c.is_ascii_digit());
            let year = years.filter(|y| y.len() == 4).find_map(|y| y.parse().ok());
            return EntryDate {
                year,
                shown: text.into(),
                ..EntryDate::default()
            };
        };
        if let Some(Some(last)) = last
            && last.year != first.year
        {
            first.shown = format!("{}–{}", first.shown, last.shown);
        }
        first
    }

    /// Whether nothing is known.
    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }
}

fn one(text: &str) -> Option<EntryDate> {
    let mut parts = text.trim().split('-');
    let year = parts.next().filter(|year| year.len() == 4)?;
    let number: i32 = year.parse().ok().filter(|_| !year.starts_with('+'))?;
    let mut date = EntryDate {
        year: Some(number),
        shown: year.into(),
        ..EntryDate::default()
    };
    if let Some(text) = parts.next() {
        let month = text.parse().ok().filter(|m| (1..=12).contains(m))?;
        date.month = Some(month);
    }
    if let Some(text) = parts.next() {
        let day = text.parse().ok().filter(|d| (1..=31).contains(d))?;
        date.day = Some(day);
    }
    parts.next().is_none().then_some(date)
}
