//! The common time axis of a portfolio: columns of days, weeks or months that have room for a
//! figure (`PFV-012`).

use crate::model::plan::Period;

/// The least width of a column.
const COLUMN: f32 = 60.0;
/// The most columns, whatever the width is.
const MOST: usize = 60;

/// Days on a width in points.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Axis {
    pub(super) from: i64,
    pub(super) to: i64,
    pub(super) width: f32,
    /// The first day and the day after the last one of each column.
    pub(super) columns: Vec<[i64; 2]>,
    /// The unit of the columns; one may cover several of it.
    pub(super) period: Period,
}

impl Axis {
    /// The axis for these days with the smallest unit whose columns have room.
    pub(super) fn new([from, to]: [i64; 2], width: f32, first: u8) -> Axis {
        let room = ((width / COLUMN) as usize).clamp(1, MOST);
        let days = to.saturating_sub(from).max(1);
        let (period, step) = [(Period::Day, 1), (Period::Week, 1), (Period::Week, 2)]
            .into_iter()
            .find(|&(period, step)| {
                let long = if period == Period::Week { 7 * step } else { 1 };
                days / long < room as i64
            })
            .map_or_else(
                || {
                    // A month has 28 days or more.
                    let months = days / 28 + 2;
                    let step = months.div_euclid(room as i64) + 1;
                    (Period::Month, step)
                },
                |found| found,
            );
        let mut columns = Vec::new();
        let mut at = period.start(from, first);
        while at < to && columns.len() <= MOST {
            let next = period.step(at, step);
            if next <= at {
                break;
            }
            columns.push([at, next]);
            at = next;
        }
        let whole = columns.first().zip(columns.last());
        let (from, to) = whole.map_or((from, to), |(a, b)| (a[0], b[1]));
        Axis {
            from,
            to,
            width,
            columns,
            period,
        }
    }

    /// Where a day begins.
    pub(super) fn x(&self, day: i64) -> f32 {
        let share = (day - self.from) as f64 / (self.to - self.from).max(1) as f64;
        (share.clamp(0.0, 1.0) * f64::from(self.width)) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::time::Date;

    fn day(year: i16, month: i8, day: i8) -> i64 {
        Date::new(year, month, day).unwrap().day_number()
    }

    #[test]
    fn pfv012_the_columns_have_room_and_cover_every_day() {
        for (from, to, width, period) in [
            (day(2026, 3, 2), day(2026, 3, 9), 600.0, Period::Day),
            (day(2026, 3, 4), day(2026, 5, 1), 600.0, Period::Week),
            (day(2026, 3, 4), day(2026, 6, 1), 600.0, Period::Week),
            (day(2026, 3, 4), day(2027, 2, 1), 700.0, Period::Month),
            (day(2020, 1, 4), day(2040, 2, 1), 700.0, Period::Month),
            (day(2020, 1, 4), day(2040, 2, 1), 60.0, Period::Month),
        ] {
            let axis = Axis::new([from, to], width, 0);
            assert_eq!(axis.period, period, "{from} {to} {width}");
            assert!(axis.from <= from && axis.to >= to);
            assert!(axis.columns.windows(2).all(|c| c[0][1] == c[1][0]));
            let each = width / axis.columns.len() as f32;
            assert!(each >= 26.0, "{each} for {:?}", axis.columns.len());
            assert_eq!(axis.x(axis.from).to_bits(), 0.0_f32.to_bits());
            assert_eq!(axis.x(axis.to).to_bits(), width.to_bits());
        }
    }
}
