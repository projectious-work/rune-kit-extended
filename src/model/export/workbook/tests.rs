use super::{WorkbookLimits, body, letters, names, workbook};
use crate::model::base::ModelError;
use crate::model::export::sheet::{Sheet, SheetCell, SheetColumn, date};

fn sheet(name: &str, rows: Vec<Vec<SheetCell>>) -> Sheet {
    let title = |title: &str| SheetColumn {
        title: title.into(),
        width: 12.0,
    };
    Sheet {
        name: name.into(),
        columns: vec![title("A & B"), title("=1+1")],
        rows,
    }
}

fn cell(cell: SheetCell) -> String {
    let xml = body(&sheet("s", vec![vec![cell]]));
    let row = xml.split("<row r=\"2\">").nth(1).unwrap();
    row.split("</row>").next().unwrap().to_string()
}

fn words(text: &str) -> String {
    let all = cell(SheetCell::Text(text.into()));
    let inside = all.split("\"preserve\">").nth(1).unwrap();
    inside.split("</t>").next().unwrap().to_string()
}

#[test]
fn xls010_numbers_keep_every_digit() {
    let number =
        |style: usize, value: &str| format!("<c r=\"A2\" s=\"{style}\"><v>{value}</v></c>");
    let decimal = |mantissa, scale| cell(SheetCell::Decimal { mantissa, scale });
    assert_eq!(cell(SheetCell::Integer(-5)), number(7, "-5"));
    assert_eq!(decimal(1250, 2), number(9, "12.50"));
    assert_eq!(decimal(-5, 2), number(9, "-0.05"));
    assert_eq!(cell(SheetCell::Float(0.1)), number(0, "0.1"));
    assert_eq!(cell(SheetCell::Float(1e300)), number(0, "1e300"));
    // 15 digits are a number, 16 are text.
    assert_eq!(
        cell(SheetCell::Integer(999_999_999_999_999)),
        number(7, "999999999999999")
    );
    let long = cell(SheetCell::Integer(1_000_000_000_000_001));
    assert!(long.contains("s=\"6\" t=\"inlineStr\"") && long.contains(">1000000000000001<"));
    assert!(decimal(12_345_678_901_234_567, 2).contains(">123456789012345.67<"));
    assert!(decimal(1, 31).contains("inlineStr"));
    assert!(cell(SheetCell::Float(5e-324)).contains(">5e-324</t>"));
    assert!(cell(SheetCell::Float(f64::NAN)).contains(">NaN</t>"));
    assert_eq!(cell(SheetCell::Empty), "");
    assert_eq!(
        cell(SheetCell::Boolean(true)),
        "<c r=\"A2\" t=\"b\"><v>1</v></c>"
    );
}

#[test]
fn xls011_dates_are_dates_and_early_ones_text() {
    // 2026-12-29 is day 20816 since 1970 and day 46385 of Excel.
    assert_eq!(
        cell(SheetCell::Date(20_816)),
        "<c r=\"A2\" s=\"2\"><v>46385</v></c>"
    );
    assert_eq!(
        cell(SheetCell::Time(20_816 * 86_400_000 + 43_200_000)),
        "<c r=\"A2\" s=\"3\"><v>46385.5</v></c>"
    );
    assert!(cell(SheetCell::Time(1)).starts_with("<c r=\"A2\" s=\"4\"><v>25569.0000000"));
    assert!(cell(SheetCell::Date(-25_509)).contains(">1900-02-28</t>"));
    assert!(cell(SheetCell::Date(-25_508)).contains("<v>61</v>"));
    assert!(
        cell(SheetCell::Time(-25_509 * 86_400_000 - 1)).contains(">1900-02-27 23:59:59.999</t>")
    );
}

#[test]
fn xls011_day_numbers_are_dates() {
    for (day, text) in [
        (0, "1970-01-01"),
        (-1, "1969-12-31"),
        (11_016, "2000-02-29"),
        (11_017, "2000-03-01"),
        (-719_528, "0000-01-01"),
        (2_932_896, "9999-12-31"),
    ] {
        assert_eq!(date(day), text);
    }
}

#[test]
fn xls012_text_stays_text() {
    assert_eq!(words("=1+1"), "=1+1");
    assert_eq!(
        words("<a> & \"b\"\n c"),
        "&lt;a&gt; &amp; &quot;b&quot;&#10; c"
    );
    assert_eq!(words("\u{1}\r"), "_x0001__x000D_");
    // What looks like such a code is written so that it reads back as it was.
    assert_eq!(
        words("_x0041_ _x004 _xé041_"),
        "_x005F_x0041_ _x004 _xé041_"
    );
    assert_eq!(words("\u{ffff}"), "_xFFFF_");
}

#[test]
fn xls013_names_of_sheets_are_accepted() {
    let long = "x".repeat(40);
    let all = [
        "a/b:c",
        "",
        "'q'",
        "A b c",
        "a b C",
        "History",
        &long,
        &long,
        "\u{1F600}",
    ];
    let sheets: Vec<Sheet> = all.iter().map(|n| sheet(n, vec![])).collect();
    let found = names(&sheets);
    assert_eq!(
        found[..6],
        ["a b c", "Sheet", "q", "A b c 2", "a b C 3", "History 1"]
    );
    assert_eq!(found[6], "x".repeat(31));
    assert_eq!(found[7], format!("{} 2", "x".repeat(29)));
}

#[test]
fn xls014_limits_refuse_the_whole() {
    let refused = |sheets: &[Sheet], cells| match workbook(sheets, WorkbookLimits { cells }) {
        Err(ModelError::LimitExceeded { limit }) => limit,
        other => panic!("{other:?}"),
    };
    let rows = vec![vec![SheetCell::Empty, SheetCell::Integer(1)]; 3];
    let one = sheet("s", rows);
    assert!(workbook(std::slice::from_ref(&one), WorkbookLimits { cells: 8 }).is_ok());
    assert_eq!(refused(std::slice::from_ref(&one), 7), "workbook_cells");
    assert_eq!(refused(&[], 7), "workbook_sheets");
    let text = |n| sheet("s", vec![vec![SheetCell::Text("é".repeat(n))]]);
    assert!(workbook(&[text(32_767)], WorkbookLimits::default()).is_ok());
    assert_eq!(refused(&[text(32_768)], 99), "sheet_text");
    let wide = sheet("s", vec![vec![SheetCell::Empty; 16_385]]);
    assert_eq!(refused(&[wide], usize::MAX), "sheet_columns");
    let long = sheet("s", vec![vec![]; 1_048_576]);
    assert_eq!(refused(&[long], usize::MAX), "sheet_rows");
}

#[test]
fn xls015_equal_sheets_give_equal_bytes() {
    let one = sheet("s", vec![vec![SheetCell::Float(0.5)]]);
    let make = || workbook(std::slice::from_ref(&one), WorkbookLimits::default()).unwrap();
    assert_eq!(make(), make());
    assert_eq!(
        [0, 25, 26, 701, 702, 16_383].map(letters),
        ["A", "Z", "AA", "ZZ", "AAA", "XFD"]
    );
}
