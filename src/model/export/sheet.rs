//! Tables with kinds: what a workbook and delimited text are written from (`excel-export`).

use super::{Delimiter, Field, WriteOptions, write};

pub(super) const DAY_MS: i64 = 86_400_000;

/// What a cell of a sheet holds.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SheetCell {
    /// Nothing.
    Empty,
    /// Text. It is never run as a formula.
    Text(String),
    /// Yes or no.
    Boolean(bool),
    /// A whole number.
    Integer(i64),
    /// `mantissa` divided by 10 to the power of `scale`, shown with that many places.
    Decimal {
        /// The digits.
        mantissa: i128,
        /// How many of them follow the point.
        scale: u8,
    },
    /// A measured number.
    Float(f64),
    /// A calendar date as days since 1970-01-01.
    Date(i64),
    /// A date and time on the clock, as milliseconds since 1970-01-01 00:00 on the same clock. A
    /// workbook knows no time zones.
    Time(i64),
}

/// A column of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetColumn {
    /// The title in the first row.
    pub title: String,
    /// The width in characters.
    pub width: f32,
}

/// One sheet of a workbook: a row of titles, which stays in view, and the rows below it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    /// The name on its tab. Characters that Excel refuses become spaces, long names are cut, and a
    /// name that occurs twice gets a number.
    pub name: String,
    /// The columns.
    pub columns: Vec<SheetColumn>,
    /// The rows; a short one leaves the last cells empty.
    pub rows: Vec<Vec<SheetCell>>,
}

impl SheetCell {
    /// The value as text, as [`Sheet::text`] writes it.
    pub fn words(&self) -> String {
        figure(self)
    }
}

impl Sheet {
    /// No rows yet under these titles and widths in characters.
    pub(crate) fn titled<const N: usize>(name: &str, columns: [(&str, f32); N]) -> Sheet {
        let column = |(title, width): (&str, f32)| SheetColumn {
            title: title.to_string(),
            width,
        };
        Sheet {
            name: name.to_string(),
            columns: columns.into_iter().map(column).collect(),
            rows: Vec::new(),
        }
    }

    /// The titles and rows as delimited text. Numbers stand in full with a point, dates as
    /// `2026-03-02`, times as `2026-03-02 14:30:00`.
    ///
    /// The text has no byte order mark. A file for Excel needs one, `\u{feff}` at its start, or
    /// Excel may show letters such as ä wrongly.
    pub fn text(&self, delimiter: Delimiter, options: WriteOptions) -> String {
        let titles = self.columns.iter().map(|c| Field::Text(c.title.clone()));
        let mut rows = vec![titles.collect::<Vec<_>>()];
        rows.extend(self.rows.iter().map(|row| {
            let cells = row.iter().map(|cell| match cell {
                SheetCell::Text(text) => Field::Text(text.clone()),
                other => Field::Plain(figure(other)),
            });
            let missing = self.columns.len().saturating_sub(row.len());
            let rest = std::iter::repeat_n(Field::Plain(String::new()), missing);
            cells.chain(rest).collect()
        }));
        write(&rows, delimiter, options)
    }
}

/// A value in full.
pub(super) fn figure(cell: &SheetCell) -> String {
    match cell {
        SheetCell::Empty => String::new(),
        SheetCell::Text(text) => text.clone(),
        SheetCell::Boolean(value) => value.to_string(),
        SheetCell::Integer(value) => value.to_string(),
        SheetCell::Decimal { mantissa, scale } => decimal(*mantissa, *scale),
        // A whole number needs no point, and very long ones have an exponent.
        SheetCell::Float(v) if v.fract() == 0.0 && v.abs() < 1e15 => format!("{v:.0}"),
        SheetCell::Float(value) => format!("{value:?}"),
        SheetCell::Date(day) => date(*day),
        SheetCell::Time(wall) => {
            let (day, rest) = (wall.div_euclid(DAY_MS), wall.rem_euclid(DAY_MS));
            let (seconds, ms) = (rest / 1000, rest % 1000);
            let [h, m, s] = [seconds / 3600, seconds / 60 % 60, seconds % 60];
            let ms = if ms == 0 {
                String::new()
            } else {
                format!(".{ms:03}")
            };
            format!("{} {h:02}:{m:02}:{s:02}{ms}", date(day))
        }
    }
}

/// The digits with the point before the last `scale` of them.
pub(super) fn decimal(mantissa: i128, scale: u8) -> String {
    let sign = if mantissa < 0 { "-" } else { "" };
    let scale = usize::from(scale);
    let digits = format!("{:0>1$}", mantissa.unsigned_abs(), scale + 1);
    let (whole, rest) = digits.split_at(digits.len() - scale);
    let point = if scale > 0 { "." } else { "" };
    format!("{sign}{whole}{point}{rest}")
}

/// A date of the Gregorian calendar from its day number, as `2026-03-02`. The model of dates is not
/// compiled with every feature that exports.
pub(super) fn date(day: i64) -> String {
    // The days are counted from the first of March of the year 0, in eras of 400 years.
    let shifted = day.saturating_add(719_468);
    let (era, of_era) = (shifted.div_euclid(146_097), shifted.rem_euclid(146_097));
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 {
        (month + 3, 0)
    } else {
        (month - 9, 1)
    };
    format!("{:04}-{month:02}-{day:02}", year + era * 400 + next)
}

#[cfg(test)]
mod tests {
    use super::{Sheet, SheetCell, SheetColumn};
    use crate::model::export::{Delimiter, WriteOptions};

    #[test]
    fn che001_a_sheet_as_text_keeps_every_value() {
        let column = |title: &str| SheetColumn {
            title: title.into(),
            width: 10.0,
        };
        let sheet = Sheet {
            name: String::new(),
            columns: vec![column("When"), column("=Value")],
            rows: vec![
                vec![SheetCell::Time(1_500), SheetCell::Float(-0.1)],
                vec![SheetCell::Date(1), SheetCell::Float(3.0)],
                vec![SheetCell::Text("=1".into())],
                vec![
                    SheetCell::Boolean(true),
                    SheetCell::Decimal {
                        mantissa: -5,
                        scale: 2,
                    },
                ],
                vec![SheetCell::Empty, SheetCell::Float(1e300)],
            ],
        };
        assert_eq!(
            sheet.text(Delimiter::Csv, WriteOptions::default()),
            "When,'=Value\r\n1970-01-01 00:00:01.500,-0.1\r\n1970-01-02,3\r\n'=1,\r\n\
             true,-0.05\r\n,1e300\r\n"
        );
    }
}
