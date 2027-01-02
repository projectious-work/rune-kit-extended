//! `excel-export@v1`

use std::collections::{BTreeMap, BTreeSet};

use roxmltree::{Document, Node};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::export::{
    Delimiter, Sheet, SheetCell, SheetColumn, WorkbookLimits, WriteOptions, workbook,
};
use rune_kit_extended::model::grid::{self, CellValue, ColumnSpec, Decimal, EntryTable};
use rune_kit_extended::model::time::{Instant, Zone};

use crate::archive::unzip;
use crate::harness::{close, id};

/// What a program reads in a cell.
#[derive(Clone, Debug, PartialEq)]
enum Found {
    Empty,
    Number(f64),
    Boolean(bool),
    Text(String),
}

#[derive(Clone, Debug)]
struct Cell {
    value: Found,
    format: String,
    at_right: bool,
}

struct Table {
    name: String,
    cells: BTreeMap<String, Cell>,
    frozen: Option<u32>,
}

impl Table {
    fn cell(&self, at: &str) -> Cell {
        let none = Cell {
            value: Found::Empty,
            format: String::new(),
            at_right: false,
        };
        self.cells.get(at).cloned().unwrap_or(none)
    }

    fn number(&self, at: &str) -> f64 {
        match self.cell(at).value {
            Found::Number(number) => number,
            other => panic!("{at} is {other:?}"),
        }
    }

    fn text(&self, at: &str) -> String {
        match self.cell(at).value {
            Found::Text(text) => text,
            other => panic!("{at} is {other:?}"),
        }
    }
}

fn tags<'a>(node: Node<'a, 'a>, name: &'static str) -> impl Iterator<Item = Node<'a, 'a>> {
    node.descendants()
        .filter(move |n| n.tag_name().name() == name)
}

/// `_x0041_` stands for the sign with this number.
fn unescaped(text: &str) -> String {
    let (mut all, mut rest) = (String::new(), text);
    while let Some(at) = rest.find("_x") {
        all.push_str(&rest[..at]);
        let part = rest.get(at..at + 7).filter(|part| part.ends_with('_'));
        match part
            .and_then(|part| u32::from_str_radix(&part[2..6], 16).ok())
            .and_then(char::from_u32)
        {
            Some(sign) => {
                all.push(sign);
                rest = &rest[at + 7..];
            }
            None => {
                all.push_str("_x");
                rest = &rest[at + 2..];
            }
        }
    }
    all + rest
}

/// The words of a cell or of an entry of the shared texts.
fn words(node: Node<'_, '_>) -> String {
    let parts = node.descendants().filter(|n| n.tag_name().name() == "t");
    let parts = parts.map(|part| {
        let text: String = part.children().filter_map(|n| n.text()).collect();
        let edges = text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace);
        let kept = part.attribute(("http://www.w3.org/XML/1998/namespace", "space"));
        assert!(
            !edges || kept == Some("preserve"),
            "white space at the edge of {text:?} gets lost"
        );
        unescaped(&text)
    });
    parts.collect()
}

/// Reads a workbook as ECMA-376 describes it.
fn read(bytes: &[u8]) -> Vec<Table> {
    let files: BTreeMap<String, String> = unzip(bytes)
        .into_iter()
        .map(|entry| (entry.name, String::from_utf8(entry.bytes).unwrap()))
        .collect();
    let parse =
        |name: &str| Document::parse(&files[name]).unwrap_or_else(|e| panic!("{name}: {e}"));
    let styles = files
        .contains_key("xl/styles.xml")
        .then(|| parse("xl/styles.xml"));
    let mut formats: Vec<(String, bool)> = Vec::new();
    if let Some(styles) = &styles {
        let own: BTreeMap<_, _> = tags(styles.root(), "numFmt")
            .map(|n| {
                (
                    n.attribute("numFmtId").unwrap(),
                    n.attribute("formatCode").unwrap(),
                )
            })
            .collect();
        let list = tags(styles.root(), "cellXfs").next().unwrap();
        for style in tags(list, "xf") {
            let key = style.attribute("numFmtId").unwrap_or("0");
            let known = match key {
                "1" => "0",
                "2" => "0.00",
                "3" => "#,##0",
                "4" => "#,##0.00",
                "14" => "mm-dd-yy",
                "22" => "m/d/yy h:mm",
                _ => "",
            };
            let code = own.get(key).copied().unwrap_or(known).to_owned();
            let right =
                tags(style, "alignment").any(|a| a.attribute("horizontal") == Some("right"));
            formats.push((code, right));
        }
    }
    let shared: Vec<String> = if files.contains_key("xl/sharedStrings.xml") {
        tags(parse("xl/sharedStrings.xml").root(), "si")
            .map(words)
            .collect()
    } else {
        Vec::new()
    };
    let links = parse("xl/_rels/workbook.xml.rels");
    let targets: BTreeMap<_, _> = tags(links.root(), "Relationship")
        .map(|n| (n.attribute("Id").unwrap(), n.attribute("Target").unwrap()))
        .collect();
    let book = parse("xl/workbook.xml");
    let mut all = Vec::new();
    for sheet in tags(book.root(), "sheet") {
        let link = sheet
            .attributes()
            .find(|a| a.name() == "id")
            .unwrap()
            .value();
        let target = targets[link].trim_start_matches("/xl/");
        let document = parse(&format!("xl/{target}"));
        assert_eq!(tags(document.root(), "f").count(), 0, "a formula");
        let cells = tags(document.root(), "c").map(|cell| {
            let style: usize = cell.attribute("s").map_or(0, |s| s.parse().unwrap());
            let (format, at_right) = formats.get(style).cloned().unwrap_or_default();
            let raw = tags(cell, "v")
                .next()
                .and_then(|v| v.text())
                .unwrap_or_default()
                .to_owned();
            let value = match cell.attribute("t").unwrap_or("n") {
                "inlineStr" => Found::Text(words(cell)),
                "s" => Found::Text(shared[raw.parse::<usize>().unwrap()].clone()),
                "str" => Found::Text(unescaped(&raw)),
                "b" => Found::Boolean(raw == "1"),
                "n" if raw.is_empty() => Found::Empty,
                "n" => Found::Number(raw.parse().unwrap()),
                kind => panic!("a cell of the kind {kind}"),
            };
            (
                cell.attribute("r").unwrap().to_owned(),
                Cell {
                    value,
                    format,
                    at_right,
                },
            )
        });
        let cells = cells.collect();
        let pane = tags(document.root(), "pane").find(|p| p.attribute("state") == Some("frozen"));
        let frozen = pane
            .and_then(|p| p.attribute("ySplit"))
            .map(|y| y.parse::<f64>().unwrap() as u32);
        all.push(Table {
            name: sheet.attribute("name").unwrap().to_owned(),
            cells,
            frozen,
        });
    }
    all
}

fn column(title: &str) -> SheetColumn {
    SheetColumn {
        title: title.into(),
        width: 12.0,
    }
}

/// A sheet of one column with these cells from A2 on.
fn one(cells: Vec<SheetCell>) -> Sheet {
    Sheet {
        name: "S".into(),
        columns: vec![column("T")],
        rows: cells.into_iter().map(|c| vec![c]).collect(),
    }
}

fn saved(cells: Vec<SheetCell>) -> Table {
    read(&workbook(&[one(cells)], WorkbookLimits::default()).unwrap()).remove(0)
}

/// `XLS-010`, XJ1.2: whole numbers of up to 15 digits are numbers.
#[test]
fn xls010_numbers_of_fifteen_digits_are_numbers() {
    let table = saved(vec![
        SheetCell::Integer(42),
        SheetCell::Integer(-999_999_999_999_999),
        SheetCell::Decimal {
            mantissa: 123_450,
            scale: 2,
        },
        SheetCell::Decimal {
            mantissa: -1_125,
            scale: 3,
        },
        SheetCell::Float(0.1),
        SheetCell::Boolean(true),
        SheetCell::Empty,
    ]);
    for (at, wanted) in [
        ("A2", 42.0),
        ("A3", -999_999_999_999_999.0),
        ("A4", 1234.5),
        ("A5", -1.125),
        ("A6", 0.1),
    ] {
        close(table.number(at), wanted, 0.0);
    }
    assert_eq!(table.cell("A7").value, Found::Boolean(true));
    assert_eq!(table.cell("A8").value, Found::Empty);
    let places = |at: &str| {
        let format = table.cell(at).format;
        let first = format.split(';').next().unwrap().to_owned();
        first
            .split_once('.')
            .map_or(0, |(_, part)| part.chars().filter(|c| *c == '0').count())
    };
    assert_eq!((places("A2"), places("A4"), places("A5")), (0, 2, 3));
}

/// `XLS-010`, XJ2.1: a number with more digits is text with all of them, at the right.
#[test]
fn xls010_longer_numbers_are_text_with_all_digits() {
    let table = saved(vec![
        SheetCell::Integer(i64::MAX),
        SheetCell::Integer(-1_234_567_890_123_457),
        SheetCell::Decimal {
            mantissa: 12_345_678_901_234_567_891,
            scale: 2,
        },
        SheetCell::Decimal {
            mantissa: i128::MIN,
            scale: 0,
        },
    ]);
    let digits = |at: &str| -> String {
        table
            .text(at)
            .replace('\u{2212}', "-")
            .chars()
            .filter(|c| !matches!(c, ',' | ' ' | '\u{a0}'))
            .collect()
    };
    assert_eq!(digits("A2"), "9223372036854775807");
    assert_eq!(digits("A3"), "-1234567890123457");
    assert_eq!(digits("A4"), "123456789012345678.91");
    assert_eq!(digits("A5"), i128::MIN.to_string());
    for at in ["A2", "A3", "A4", "A5"] {
        assert!(table.cell(at).at_right, "{at}");
    }
}

/// `XLS-011`: day 61 of Excel is 1900-03-01, day 25,569 is 1970-01-01, and the last one is
/// 9999-12-31 with 2,958,465. The day before the first one is 1900-02-28.
#[test]
fn xls011_dates_of_excel_are_dates_and_others_text() {
    let table = saved(
        [
            61 - 25_569,
            0,
            2_958_465 - 25_569,
            60 - 25_569,
            2_958_466 - 25_569,
            -43_829,
            i64::MAX,
            i64::MIN,
        ]
        .map(SheetCell::Date)
        .to_vec(),
    );
    for (at, wanted) in [("A2", 61.0), ("A3", 25_569.0), ("A4", 2_958_465.0)] {
        close(table.number(at), wanted, 0.0);
        let format = table.cell(at).format.to_lowercase();
        assert!(
            format.contains('y') && format.contains('d') && !format.contains('h'),
            "{at}: {format}"
        );
    }
    assert!(
        table.text("A5").contains("1900") && table.text("A5").contains("28"),
        "{}",
        table.text("A5")
    );
    assert!(!table.text("A6").is_empty());
    // 120 years of 365 days and 29 days of leap years before 1970: 1850-01-01.
    assert!(table.text("A7").contains("1850"), "{}", table.text("A7"));
}

/// `XLS-011`: 10 o'clock UTC is noon in Berlin in summer.
#[test]
fn xls011_an_instant_is_the_time_on_the_clock_of_the_zone() {
    let instant = Instant::parse("2026-07-01T10:00:00Z").unwrap();
    let cell = |zone: &Zone| grid::sheet_cell(CellValue::Instant(instant), zone);
    let table = saved(vec![
        cell(&Zone::utc()),
        cell(&Zone::new("Europe/Berlin").unwrap()),
        SheetCell::Time(0),
    ]);
    // 2026-07-01 is 20,635 days after 1970-01-01: 56 years with 14 leap days and 181 days.
    close(table.number("A2"), 25_569.0 + 20_635.0 + 10.0 / 24.0, 1e-7);
    close(table.number("A3"), 25_569.0 + 20_635.0 + 0.5, 1e-7);
    close(table.number("A4"), 25_569.0, 1e-9);
    let format = table.cell("A3").format.to_lowercase();
    assert!(format.contains('y') && format.contains('h'), "{format}");
}

/// `XLS-012`, XJ1.2: text arrives as it was, whatever it looks like.
#[test]
fn xls012_text_stays_text() {
    let all = [
        "=1+1",
        "+1",
        "-1",
        "@SUM(A1)",
        "0123",
        "TRUE",
        "2026-01-01",
        "<b>&amp; \"'</b>]]>",
        "  two  ",
        "line\nline\ttab",
        "return\r\nline",
        "\u{1}\u{8}\u{1f}",
        "_x0001_",
        "_x0041_ and _x",
        "😀 Ärger \u{ffff}",
        "",
    ];
    let table = saved(
        all.iter()
            .map(|text| SheetCell::Text((*text).into()))
            .collect(),
    );
    for (at, text) in all.iter().enumerate() {
        let found = match table.cell(&format!("A{}", at + 2)).value {
            Found::Empty => String::new(),
            Found::Text(text) => text,
            other => panic!("{text:?} is {other:?}"),
        };
        assert_eq!(found, *text);
    }
    let titles = Sheet {
        name: "S".into(),
        columns: vec![column("=1+1 <x>")],
        rows: vec![],
    };
    let book = workbook(&[titles], WorkbookLimits::default()).unwrap();
    assert_eq!(read(&book)[0].text("A1"), "=1+1 <x>");
}

/// `XLS-012`: the escape is the one of Excel.
#[test]
fn xls012_unknown_signs_are_written_in_the_way_of_excel() {
    let book = workbook(
        &[one(vec![SheetCell::Text("a\u{1}b".into())])],
        WorkbookLimits::default(),
    )
    .unwrap();
    let all: String = unzip(&book)
        .iter()
        .map(|e| String::from_utf8_lossy(&e.bytes).into_owned())
        .collect();
    assert!(all.contains("a_x0001_b"));
}

/// `XLS-013`, XJ2.1.
#[test]
fn xls013_names_that_excel_refuses_are_changed() {
    let names = [
        "Orders",
        "a/b",
        "",
        "Orders",
        "orders",
        "[x]:*?\\",
        "'quoted'",
        "A name of more than thirty-one characters",
        "A name of more than thirty-one characters, too",
        "😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀",
        "<&>",
    ];
    let sheets: Vec<Sheet> = names
        .iter()
        .map(|name| Sheet {
            name: (*name).into(),
            ..one(vec![])
        })
        .collect();
    let tables = read(&workbook(&sheets, WorkbookLimits::default()).unwrap());
    assert_eq!(tables.len(), names.len());
    assert_eq!(tables[0].name, "Orders", "a good name stays");
    assert_eq!(tables[10].name, "<&>");
    let mut seen = BTreeSet::new();
    for Table { name, .. } in &tables {
        assert!(
            !name.is_empty() && name.encode_utf16().count() <= 31,
            "{name:?}"
        );
        assert!(
            !name.contains(['/', '\\', '?', '*', '[', ']', ':']),
            "{name:?}"
        );
        assert!(!name.starts_with('\'') && !name.ends_with('\''), "{name:?}");
        assert!(seen.insert(name.to_lowercase()), "{name:?} is there twice");
    }
}

fn refused(sheet: Sheet, limits: WorkbookLimits) -> bool {
    matches!(
        workbook(&[sheet], limits),
        Err(ModelError::LimitExceeded { .. })
    )
}

/// `XLS-014`, XJ2.2, `limits`.
#[test]
fn xls014_too_large_sheets_are_refused() {
    assert_eq!(WorkbookLimits::default().cells, 2_000_000);
    let wide = |columns: usize, rows: usize| Sheet {
        name: "S".into(),
        columns: (0..columns).map(|_| column("T")).collect(),
        rows: vec![vec![SheetCell::Integer(1); columns]; rows],
    };
    // Whether the titles count is not said: both sheets are far enough from the limit.
    let limits = || WorkbookLimits { cells: 100 };
    assert!(workbook(&[wide(5, 15)], limits()).is_ok());
    assert!(refused(wide(5, 21), limits()));
    assert!(
        matches!(
            workbook(&[wide(5, 15), wide(5, 15)], limits()),
            Err(ModelError::LimitExceeded { .. })
        ),
        "all sheets count"
    );

    assert!(workbook(&[wide(16_384, 1)], WorkbookLimits::default()).is_ok());
    assert!(refused(wide(16_385, 1), WorkbookLimits::default()));
    let long = Sheet {
        rows: vec![vec![]; 1_048_577],
        ..one(vec![])
    };
    assert!(refused(long, WorkbookLimits { cells: usize::MAX }));
    let text = |length: usize| one(vec![SheetCell::Text("x".repeat(length))]);
    assert!(workbook(&[text(32_767)], WorkbookLimits::default()).is_ok());
    assert!(refused(text(32_768), WorkbookLimits::default()));
}

/// `XLS-015`.
#[test]
fn xls015_equal_sheets_give_equal_bytes_without_a_time() {
    let make = || {
        let sheet = one(vec![
            SheetCell::Text("x".into()),
            SheetCell::Date(3),
            SheetCell::Integer(5),
        ]);
        workbook(&[sheet], WorkbookLimits::default()).unwrap()
    };
    let book = make();
    assert_eq!(book, make());
    for entry in unzip(&book) {
        // A ZIP entry cannot be without a date; 1980 is its zero.
        assert_eq!(entry.year, 1980, "{}", entry.name);
        let text = String::from_utf8_lossy(&entry.bytes);
        for word in [
            "dcterms:created",
            "dcterms:modified",
            "<dc:creator>",
            "lastModifiedBy",
            "/home/",
            "/root/",
        ] {
            assert!(!text.contains(word), "{word} in {}", entry.name);
        }
    }
}

fn orders() -> (EntryTable, Vec<ColumnSpec>) {
    let columns = vec![
        ColumnSpec::new(id("name"), "Name", 100.0),
        ColumnSpec::new(id("amount"), "Amount", 80.0),
        ColumnSpec::new(id("paid"), "Paid", 60.0),
    ];
    let row = |name: &str, cents: i128, paid: CellValue| {
        vec![
            CellValue::Text(name.into()),
            CellValue::Decimal(Decimal::new(cents, 2).unwrap()),
            paid,
        ]
    };
    let rows = vec![
        row("Ada", 1050, CellValue::Boolean(true)),
        row("=1+1", 300, CellValue::Missing),
        row("a; =2, \"b\"", 99_999, CellValue::Boolean(false)),
    ];
    (EntryTable::new(columns.clone(), rows).unwrap(), columns)
}

/// `XLS-020`, XJ1.1: rows, order and columns are those of the host.
#[test]
fn xls020_a_grid_gives_the_rows_and_columns_of_the_host() {
    let (table, columns) = orders();
    let sheet = grid::sheet(
        "Orders",
        &table,
        &[2, 0, 1],
        &[&columns[1], &columns[0]],
        &Zone::utc(),
    );
    assert_eq!(sheet.name, "Orders");
    let titles: Vec<_> = sheet.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["Amount", "Name"]);
    assert!(sheet.rows.iter().all(|row| row.len() == 2));
    let book = read(&workbook(&[sheet], WorkbookLimits::default()).unwrap()).remove(0);
    assert_eq!(
        (book.text("A1"), book.text("B1")),
        ("Amount".into(), "Name".into())
    );
    close(book.number("A2"), 999.99, 0.0);
    close(book.number("A3"), 10.5, 0.0);
    close(book.number("A4"), 3.0, 0.0);
    assert_eq!(
        (book.text("B3"), book.text("B4")),
        ("Ada".into(), "=1+1".into())
    );
    assert_eq!(book.frozen, Some(1), "the titles stay in view");

    let part = grid::sheet("Part", &table, &[1], &[&columns[2]], &Zone::utc());
    assert_eq!(part.rows.len(), 1);
    assert!(matches!(part.rows[0][0], SheetCell::Empty));
}

/// `XLS-021`: the text of the same sheet, with the prefix of `DGR-021` and `DGR-024`.
#[test]
fn xls021_the_same_sheet_gives_delimited_text() {
    let (table, columns) = orders();
    let sheet = grid::sheet(
        "Orders",
        &table,
        &[0, 1, 2],
        &[&columns[0], &columns[1]],
        &Zone::utc(),
    );
    let lines = |text: &str| text.lines().map(str::to_owned).collect::<Vec<_>>();
    let plain = lines(&sheet.text(
        Delimiter::Csv,
        WriteOptions {
            neutralize_formulas: false,
        },
    ));
    assert_eq!(
        plain,
        [
            "Name,Amount",
            "Ada,10.50",
            "=1+1,3.00",
            "\"a; =2, \"\"b\"\"\",999.99"
        ]
    );
    let safe = lines(&sheet.text(Delimiter::Csv, WriteOptions::default()));
    assert_eq!(safe[2], "'=1+1,3.00");
    assert!(
        safe[3].starts_with("\"a;") && safe[3].contains("'=2") || safe[3].contains("' =2"),
        "{safe:?}"
    );
    let tabs = lines(&sheet.text(Delimiter::Tsv, WriteOptions::default()));
    assert_eq!(
        (tabs[0].as_str(), tabs[2].as_str()),
        ("Name\tAmount", "'=1+1\t3.00")
    );
}

/// `XLS-002`: a plain function over data: what it takes and gives may go to a thread of the host.
#[test]
fn xls002_a_workbook_can_be_made_in_another_thread() {
    fn movable<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
        job()
    }
    let sheet = one(vec![SheetCell::Integer(7)]);
    let book = movable(move || workbook(&[sheet], WorkbookLimits::default()).unwrap());
    close(read(&book)[0].number("A2"), 7.0, 0.0);
}
