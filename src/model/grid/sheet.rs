//! Rows of a grid as a sheet of a workbook (`excel-export`).

use super::{CellValue, ColumnSpec, RowSource};
use crate::model::export::{Sheet, SheetCell, SheetColumn};
use crate::model::time::Zone;

/// The points of the screen in one character of a column's width in Excel.
const PER_CHARACTER: f32 = 7.0;

/// The value as a cell. A workbook knows no time zones, so an instant becomes the time on the
/// clock of `zone`.
pub fn sheet_cell(value: CellValue, zone: &Zone) -> SheetCell {
    match value {
        CellValue::Missing => SheetCell::Empty,
        CellValue::Text(text) => SheetCell::Text(text),
        CellValue::Boolean(value) => SheetCell::Boolean(value),
        CellValue::Integer(value) => SheetCell::Integer(value),
        CellValue::Decimal(value) => SheetCell::Decimal {
            mantissa: value.mantissa(),
            scale: value.scale(),
        },
        CellValue::Float(value) => SheetCell::Float(value.get()),
        CellValue::Date(date) => SheetCell::Date(date.day_number()),
        CellValue::Instant(instant) => SheetCell::Time(zone.wall_millis(instant)),
    }
}

/// These rows and columns as a sheet with the titles of the columns: the same data as
/// [`table`](super::table), with their kinds.
pub fn sheet(
    name: impl Into<String>,
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    zone: &Zone,
) -> Sheet {
    let line = |&row: &usize| {
        let cell = |c: &&ColumnSpec| sheet_cell(source.value(row, &c.id), zone);
        columns.iter().map(cell).collect()
    };
    Sheet {
        name: name.into(),
        columns: columns
            .iter()
            .map(|c| SheetColumn {
                title: c.title.clone(),
                width: c.width / PER_CHARACTER,
            })
            .collect(),
        rows: rows.iter().map(line).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{sheet, sheet_cell};
    use crate::model::base::Id;
    use crate::model::export::SheetCell;
    use crate::model::grid::{CellValue, ColumnSpec, Decimal, Finite, RowSource};
    use crate::model::time::{Date, Instant, Zone};

    struct Rows(Vec<Id>);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.0[row]
        }
        fn value(&self, row: usize, column: &Id) -> CellValue {
            CellValue::Text(format!("{column}{row}"))
        }
    }

    #[test]
    fn xls001_each_kind_of_value_keeps_its_kind() {
        let berlin = Zone::new("Europe/Berlin").unwrap();
        let cell = |value| sheet_cell(value, &berlin);
        assert_eq!(cell(CellValue::Missing), SheetCell::Empty);
        assert_eq!(
            cell(CellValue::Decimal(Decimal::parse("12.50").unwrap())),
            SheetCell::Decimal {
                mantissa: 1250,
                scale: 2
            }
        );
        assert_eq!(
            cell(CellValue::Float(Finite::new(0.5).unwrap())),
            SheetCell::Float(0.5)
        );
        assert_eq!(
            cell(CellValue::Date(Date::new(1970, 1, 3).unwrap())),
            SheetCell::Date(2)
        );
        // Midnight in Greenwich is one o'clock in Berlin.
        assert_eq!(
            cell(CellValue::Instant(Instant::from_millis(0).unwrap())),
            SheetCell::Time(3_600_000)
        );
    }

    #[test]
    fn xls002_the_sheet_has_the_rows_and_columns_as_shown() {
        let column = |id: &str| ColumnSpec {
            id: Id::new(id),
            title: id.to_uppercase(),
            width: 70.0,
            editor: None,
            aggregate: None,
        };
        let (a, b) = (column("a"), column("b"));
        let rows = Rows(vec![Id::new("1"), Id::new("2")]);
        let sheet = sheet("Orders", &rows, &[1, 0], &[&b, &a], &Zone::utc());
        let titles: Vec<_> = sheet.columns.iter().map(|c| (&*c.title, c.width)).collect();
        assert_eq!(titles, [("B", 10.0), ("A", 10.0)]);
        let text = |t: &str| SheetCell::Text(t.into());
        assert_eq!(
            sheet.rows,
            [[text("b1"), text("a1")], [text("b0"), text("a0")]]
        );
    }
}
