//! Excel export (`excel-export@v1`): workbooks as files, which `scripts` and people can open with
//! other programs. They stand in `target/gallery/excel-export/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "export", feature = "data-grid"))]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::export::{Sheet, SheetCell, SheetColumn, WorkbookLimits, workbook};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Decimal, Finite, RowSource, sheet};
use rune_kit_extended::model::time::{Date, Instant, Zone};

struct Orders(Vec<Id>);

impl RowSource for Orders {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row]
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        match (column.as_str(), row) {
            ("text", 0) => CellValue::Text("=1+1".into()),
            ("text", 1) => CellValue::Text("Müller & Söhne <\"1\">\nzweite Zeile".into()),
            ("text", _) => CellValue::Text("_x0041_ \u{1} 漢字 🦀".into()),
            ("price", 0) => CellValue::Decimal(Decimal::parse("1234.50").unwrap()),
            ("price", 1) => CellValue::Decimal(Decimal::parse("-0.10").unwrap()),
            ("price", _) => CellValue::Decimal(Decimal::parse("12345678901234567.89").unwrap()),
            ("number", 0) => CellValue::Integer(42),
            ("number", 1) => CellValue::Integer(9_007_199_254_740_993),
            ("number", _) => CellValue::Missing,
            ("share", _) => CellValue::Float(Finite::new(0.1).unwrap()),
            ("day", 0) => CellValue::Date(Date::new(2028, 2, 29).unwrap()),
            ("day", 1) => CellValue::Date(Date::new(1900, 3, 1).unwrap()),
            ("day", _) => CellValue::Date(Date::new(1899, 12, 31).unwrap()),
            ("at", _) => CellValue::Instant(Instant::from_millis(1_772_323_200_000).unwrap()),
            ("paid", _) => CellValue::Boolean(row == 0),
            _ => CellValue::Missing,
        }
    }
}

fn column(id: &str) -> ColumnSpec {
    ColumnSpec {
        id: Id::new(id),
        title: id.to_uppercase(),
        width: 140.0,
        editor: None,
        aggregate: None,
    }
}

/// Written for other programs to open; the test itself looks at the frame of the file only. What
/// the cells hold is tested in the module.
#[test]
fn xls020_a_table_becomes_a_file() {
    let rows = Orders((0..3).map(|i| Id::new(i.to_string())).collect());
    let columns = ["text", "price", "number", "share", "day", "at", "paid"].map(column);
    let shown: Vec<&ColumnSpec> = columns.iter().collect();
    let berlin = Zone::new("Europe/Berlin").unwrap();
    let orders = sheet("Orders/2026", &rows, &[0, 1, 2], &shown, &berlin);
    let second = Sheet {
        name: "orders 2026".into(),
        columns: vec![SheetColumn {
            title: "Total".into(),
            width: 12.0,
        }],
        rows: vec![vec![SheetCell::Integer(1)]],
    };
    let bytes = workbook(&[orders, second], WorkbookLimits::default()).unwrap();
    assert!(bytes.starts_with(b"PK\x03\x04"));
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/excel-export");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("orders.xlsx"), bytes).unwrap();
}
