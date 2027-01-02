//! `data-grid@v5`: delimited text, written and read.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::export::{Delimiter, Field, ReadLimits, WriteOptions, read, write};
use rune_kit_extended::model::grid::{CellValue, Finite, ViewConfig, copy, paste};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::view::grid::DataGridState;

use crate::fixture::{
    PLAIN, Rows, change, column, day, dec, filter, id, int, order_columns, orders, sort, text,
};
use rune_kit_extended::model::grid::{Editor, Filter};

const SAFE: WriteOptions = WriteOptions {
    neutralize_formulas: true,
};

fn words(text: &str) -> Field {
    Field::Text(text.to_owned())
}

/// One row with this text and a second field, so that the row is never an empty line.
fn written(text: &str, delimiter: Delimiter, options: WriteOptions) -> String {
    let all = write(&[vec![words(text), words("x")]], delimiter, options);
    all.strip_suffix("\r\n").unwrap_or(&all).to_owned()
}

/// What another program reads in the first field.
fn first(text: &str, options: WriteOptions) -> String {
    let all = written(text, Delimiter::Csv, options);
    read(&all, Delimiter::Csv, ReadLimits::default()).unwrap()[0][0].clone()
}

/// `DGR-020`, J4.1: the format of the architecture: quotes, doubled quotes and CRLF.
#[test]
fn dgr020_fields_are_quoted_where_needed() {
    let csv = |text| written(text, Delimiter::Csv, PLAIN);
    assert_eq!(csv("plain"), "plain,x");
    assert_eq!(csv("a,b"), "\"a,b\",x");
    assert_eq!(csv("say \"hi\""), "\"say \"\"hi\"\"\",x");
    assert_eq!(csv("a\nb"), "\"a\nb\",x");
    assert_eq!(csv("a\rb"), "\"a\rb\",x");
    assert_eq!(csv(" a"), "\" a\",x");
    assert_eq!(csv("a "), "\"a \",x");
    assert_eq!(written("a,b", Delimiter::Tsv, PLAIN), "a,b\tx");
    assert_eq!(written("a\tb", Delimiter::Tsv, PLAIN), "\"a\tb\"\tx");
    let two = write(&[vec![words("a")], vec![words("b")]], Delimiter::Csv, PLAIN);
    assert!(two.starts_with("a\r\nb"), "{two:?}");
}

/// `DGR-020`: the grid writes a row of titles, exact decimals, `true`, ISO dates and UTC, and an
/// empty field for a missing value.
#[test]
fn dgr020_an_export_has_exact_values() {
    let rows = Rows::new(
        &["t", "b", "i", "d", "f", "day", "at"],
        vec![
            (
                "one",
                vec![
                    text("a"),
                    CellValue::Boolean(true),
                    int(-12),
                    dec("-12.50"),
                    CellValue::Float(Finite::new(-1.5).unwrap()),
                    day("2026-03-02"),
                    CellValue::Instant(Instant::parse("2026-03-02T01:00:00+01:00").unwrap()),
                ],
            ),
            ("two", vec![CellValue::Missing; 7]),
        ],
    );
    let titles = [
        ("t", "Text"),
        ("b", "Paid"),
        ("i", "Count"),
        ("d", "Amount"),
        ("f", "Rate"),
        ("day", "Day"),
        ("at", "At"),
    ];
    let columns = titles
        .map(|(name, title)| column(name, title, 100.0, None))
        .to_vec();
    let mut grid = DataGridState::new("grid", columns);
    grid.refresh(&rows).unwrap();
    let csv = grid.export(&rows, Delimiter::Csv, SAFE);
    let lines: Vec<_> = csv.split("\r\n").collect();
    assert_eq!(lines[0], "Text,Paid,Count,Amount,Rate,Day,At");
    let start = "a,true,-12,-12.50,-1.5,2026-03-02,2026-03-02T00:00:00";
    assert!(
        lines[1].starts_with(start) && lines[1].ends_with('Z'),
        "{}",
        lines[1]
    );
    assert_eq!(lines[2], ",,,,,,");
}

/// `DGR-020`: the export has the rows that pass, in the order of the arrangement.
#[test]
fn dgr020_an_export_follows_the_arrangement() {
    let mut grid = DataGridState::new("grid", order_columns());
    grid.refresh(&orders()).unwrap();
    let config = ViewConfig {
        sort: vec![sort("amount", true)],
        filters: vec![filter("amount", Filter::AtLeast(int(6)))],
        ..ViewConfig::default()
    };
    grid.set_config(config).unwrap();
    grid.refresh(&orders()).unwrap();
    let csv = grid.export(&orders(), Delimiter::Csv, SAFE);
    let expected = "City,Note,Amount,Count\r\nAachen,paid,20.00,4\r\nBonn,draft,10.00,3\r\n\
                    Berlin,sent,7.50,6";
    assert_eq!(csv.trim_end_matches("\r\n"), expected);
}

/// `DGR-021`, J4.1: text that begins like a formula gets an apostrophe; a number does not.
#[test]
fn dgr021_a_formula_is_prefixed() {
    for trigger in ["=", "+", "-", "@", "\t", "\r", "＝", "＋", "－", "＠"] {
        let formula = format!("{trigger}1+1");
        assert_eq!(first(&formula, SAFE), format!("'{formula}"), "{trigger:?}");
        assert_eq!(first(&formula, PLAIN), formula, "{trigger:?}");
    }
    for harmless in ["1=1", "a-b", "", "x@y"] {
        assert_eq!(first(harmless, SAFE), harmless);
    }
    let number = vec![vec![Field::Plain("-12.50".into()), words("x")]];
    assert!(write(&number, Delimiter::Csv, SAFE).starts_with("-12.50,x"));
}

/// `DGR-021`: white space, quotes and invisible characters before the trigger do not hide it; only
/// before CR they do, and a CR that the text does not begin with is no trigger.
#[test]
fn dgr021_nothing_hides_a_formula() {
    for before in [
        " ",
        "\"",
        "\u{a0}",
        "\u{200b}",
        "\u{feff}",
        "\u{2060}\u{202e}",
        "\u{1}",
    ] {
        let formula = format!("{before}=1+1");
        assert_eq!(first(&formula, SAFE), format!("'{formula}"), "{before:?}");
    }
    assert_eq!(first(" \rabc", SAFE), " \rabc");
}

/// `DGR-024`, J4.2: in CSV each part after a semicolon or a line break is looked at as well.
#[test]
fn dgr024_a_formula_inside_a_text_is_prefixed() {
    for (text, safe) in [
        ("a;=1+1", "a;'=1+1"),
        ("a;\"=1+1", "a;'\"=1+1"),
        ("a; =1+1", "a;' =1+1"),
        ("a\n=1+1", "a\n'=1+1"),
        ("a\r@x", "a\r'@x"),
        ("a\r\n-x", "a\r\n'-x"),
        ("=a;=b;c", "'=a;'=b;c"),
        ("a;＝1", "a;'＝1"),
        ("a;b\nc", "a;b\nc"),
    ] {
        assert_eq!(first(text, SAFE), safe, "{text:?}");
        assert_eq!(first(text, PLAIN), text, "{text:?}");
    }
}

/// `DGR-024`, J4.2: the clipboard, which is TSV, keeps such a text as it is.
#[test]
fn dgr024_the_clipboard_keeps_inner_parts() {
    let rows = Rows::new(&["t"], vec![("one", vec![text("a;=1+1")])]);
    assert_eq!(
        copy(&rows, &[0], &[&id("t")], SAFE).trim_end_matches("\r\n"),
        "a;=1+1"
    );
}

/// Numbers that look random and are the same in each run.
struct Mix(u64);

impl Mix {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % below
    }

    fn text(&mut self) -> String {
        const SIGNS: [&str; 16] = [
            "a", "é", "1", ",", ";", "\"", "'", "\n", "\r", "\t", " ", "=", "+", "-", "@",
            "\u{200b}",
        ];
        (0..self.next(8))
            .map(|_| SIGNS[self.next(SIGNS.len())])
            .collect()
    }
}

/// `DGR-023`, J4.1: without neutralization what is written is read again, field by field.
#[test]
fn dgr023_what_is_written_is_read_again() {
    let mut mix = Mix(7);
    for _ in 0..500 {
        let rows: Vec<Vec<String>> = (0..3)
            .map(|_| (0..3).map(|_| mix.text()).collect())
            .collect();
        let fields: Vec<Vec<Field>> = rows
            .iter()
            .map(|row| row.iter().map(|one| Field::Text(one.clone())).collect())
            .collect();
        for delimiter in [Delimiter::Csv, Delimiter::Tsv] {
            let written = write(&fields, delimiter, PLAIN);
            assert_eq!(
                read(&written, delimiter, ReadLimits::default()).unwrap(),
                rows
            );
        }
    }
}

/// Whether a spreadsheet would take this part for a formula.
fn is_formula(part: &str) -> bool {
    let start = part
        .chars()
        .find(|one| *one == '\t' || !(one.is_whitespace() || matches!(one, '"' | '\u{200b}')));
    start.is_some_and(|one| "=+-@\t".contains(one))
}

/// `DGR-024`, Quality: in 5,000 rows no part begins like a formula, read with commas or semicolons.
#[test]
fn dgr024_no_part_of_5000_rows_is_a_formula() {
    let mut mix = Mix(11);
    let rows: Vec<Vec<Field>> = (0..5_000)
        .map(|_| (0..3).map(|_| Field::Text(mix.text())).collect())
        .collect();
    let csv = write(&rows, Delimiter::Csv, SAFE);
    for field in read(&csv, Delimiter::Csv, ReadLimits::default())
        .unwrap()
        .iter()
        .flatten()
    {
        for part in field.split([';', '\r', '\n']) {
            assert!(!is_formula(part), "{field:?}");
        }
    }
    // A program that separates at semicolons does not honor the quotes.
    for part in csv.split([';', '\r', '\n']) {
        assert!(!is_formula(part), "{part:?}");
    }
}

/// `DGR-022`, J4.3: at the limit the text is read, one above it is `limit_exceeded`.
#[test]
fn dgr022_the_limits_of_reading() {
    let text = "ab,cd\r\nef,gh"; // 12 bytes, 4 cells
    let run = |bytes, cells| read(text, Delimiter::Csv, ReadLimits { bytes, cells });
    assert_eq!(run(12, 4).unwrap(), [["ab", "cd"], ["ef", "gh"]]);
    for (bytes, cells, name) in [(11, 4, "bytes"), (12, 3, "cells")] {
        let wrong = run(bytes, cells).unwrap_err();
        assert_eq!(wrong.code(), "limit_exceeded", "{name}");
    }
}

/// `DGR-020`: CRLF, LF and CR end a row outside quotes; one at the end adds no row.
#[test]
fn dgr020_every_line_ending_is_read() {
    for text in ["a,b\r\nc,d\r\n", "a,b\nc,d\n", "a,b\rc,d\r", "a,b\nc,d"] {
        let rows = read(text, Delimiter::Csv, ReadLimits::default()).unwrap();
        assert_eq!(rows, [["a", "b"], ["c", "d"]], "{text:?}");
    }
}

/// `DGR-034`, J3.2: a paste of 2 x 2 cells is one list of changes with the values from before.
#[test]
fn dgr034_a_paste_is_one_list_of_changes() {
    let columns = order_columns();
    let run = |text: &str, rows: &[usize], from: usize| {
        let to: Vec<_> = columns[from..].iter().collect();
        paste(&orders(), rows, &to, text, ReadLimits::default())
    };
    let changes = run("1.5\t7\r\n2.50\t8", &[0, 1], 2).unwrap();
    assert_eq!(
        changes,
        [
            change("a", "amount", dec("10.00"), dec("1.5")),
            change("a", "count", int(3), int(7)),
            change("b", "amount", dec("4.60"), dec("2.50")),
            change("b", "count", int(1), int(8)),
        ]
    );
    let wrong = |result: Result<_, ModelError>| Result::<Vec<_>, _>::unwrap_err(result).code();
    assert_eq!(
        wrong(run("1\t2\t3", &[0], 2)),
        "paste_shape",
        "past the last column"
    );
    assert_eq!(
        wrong(run("1\r\n2", &[5], 2)),
        "paste_shape",
        "past the last row"
    );
    assert_eq!(wrong(run("1\tabc", &[0], 2)), "invalid_number");
}

/// `DGR-033`: an editor reads what its kind can hold and nothing else.
#[test]
fn dgr033_an_editor_reads_its_own_kind() {
    assert_eq!(Editor::Decimal.read("12.50"), Some(dec("12.50")));
    assert_eq!(Editor::Decimal.read("abc"), None);
    assert_eq!(Editor::Integer.read("7"), Some(int(7)));
    assert_eq!(Editor::Integer.read("7.5"), None);
    assert_eq!(Editor::Date.read("2026-03-02"), Some(day("2026-03-02")));
    assert_eq!(Editor::Boolean.read("true"), Some(CellValue::Boolean(true)));
    assert_eq!(Editor::Text.read("abc"), Some(text("abc")));
}
