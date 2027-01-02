//! Contract tests of the adapter for SQLite, written from the contracts and the public interface
//! alone (`SDD-035`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::grid::{
    self, Block, BlockRequest, CellChange, CellValue, ColumnSpec, Condition, ConditionGroup,
    Decimal, Filter, FilterSpec, Finite, PlanRow, Query, RowSource, SortSpec, ViewConfig,
};
use rune_kit_extended::model::time::{Date, Instant};
use rune_kit_extended_adapter_sqlite::rusqlite::Connection;
use rune_kit_extended_adapter_sqlite::{
    Kind, MOST_BYTES, MOST_ROWS, SqliteError, SqliteTable, Table,
};

/// The nine kinds of columns, by the names that the host gives them.
const COLUMNS: [(&str, Kind); 9] = [
    ("word", Kind::Text),
    ("yes", Kind::Boolean),
    ("whole", Kind::Integer),
    ("exact", Kind::Decimal),
    ("measured", Kind::Float),
    ("day", Kind::Date),
    ("moment", Kind::Instant),
    ("seconds", Kind::InstantSeconds),
    ("millis", Kind::InstantMillis),
];

fn id(name: &str) -> Id {
    Id::new(name)
}

fn text(words: &str) -> CellValue {
    CellValue::Text(words.to_owned())
}

fn exact(number: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(number).unwrap())
}

fn measured(number: f64) -> CellValue {
    CellValue::Float(Finite::new(number).unwrap())
}

fn day(words: &str) -> CellValue {
    CellValue::Date(Date::parse(words).unwrap())
}

fn moment(words: &str) -> CellValue {
    CellValue::Instant(Instant::parse(words).unwrap())
}

/// The columns have no type in the table, so that SQLite keeps every value as it is written.
const CREATE: &str = r#"CREATE TABLE "pay; roll ""x""" ("the key" TEXT PRIMARY KEY,
    "word", "yes", "whole", "exact", "measured", "day", "moment", "seconds", "millis", "hidden")"#;
const NAME: &str = r#"pay; roll "x""#;

fn table() -> Table {
    COLUMNS
        .into_iter()
        .fold(Table::new(NAME, "the key"), |table, (name, kind)| {
            table.column(id(name), name, kind)
        })
}

fn open(rows: &[&str]) -> SqliteTable {
    SqliteTable::new(database(rows), table()).unwrap()
}

fn database(rows: &[&str]) -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    fill(&connection, rows);
    connection
}

fn fill(connection: &Connection, rows: &[&str]) {
    connection.execute_batch(CREATE).unwrap();
    for row in rows {
        let insert = format!(r#"INSERT INTO "pay; roll ""x""" VALUES ({row}, 'hidden')"#);
        connection.execute_batch(&insert).unwrap();
    }
}

/// Nine rows with equal values, missing ones, signs of SQL and letters beyond ASCII. They stand in
/// the order of their keys.
const ROWS: [&str; 9] = [
    "'a1', 'Apple', 1, 3, '12.50', 1.5, '2026-03-01', '2026-03-01T10:00:00Z', 1772359200, 1772359200000",
    "'a2', 'apple pie', 0, -7, '12.5', -2.25, '2025-12-31', '2026-03-01T12:00:00+02:00', 0, 1",
    "'a3', 'ÄPFEL 100%', 1, 3, '0.1', 1e300, '2026-03-01', '1999-01-01T00:00:00Z', -5, -5000",
    "'a4', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL",
    "'a5', '100_percent', 0, 9007199254740993, '9007199254740993.1', 0.0, '2030-01-01', '2026-03-01T10:00:00.250Z', 5, 250",
    "'a6', '', 1, 0, '-3', -0.5, '0001-01-01', '2026-02-28T23:59:59Z', 1772359199, 1772359199999",
    "'a7', '''; DROP TABLE x', 0, 10, '9007199254740993.2', 1.5, '2026-03-02', '2026-03-01T10:00:00Z', 5, 250",
    "'a8', 'Zebra', 1, 2, '100', 2.0, '2026-02-28', '2040-06-01T00:00:00Z', 2222222222, 2222222222222",
    "'a9', NULL, 0, 3, NULL, 1.5, NULL, NULL, 5, NULL",
];

/// The same nine rows as the host expects them; a minus sign alone stands for no value.
const EXPECTED: [[&str; 10]; 9] = [
    [
        "a1",
        "Apple",
        "1",
        "3",
        "12.50",
        "1.5",
        "2026-03-01",
        "2026-03-01T10:00:00Z",
        "1772359200",
        "1772359200000",
    ],
    [
        "a2",
        "apple pie",
        "0",
        "-7",
        "12.5",
        "-2.25",
        "2025-12-31",
        "2026-03-01T10:00:00Z",
        "0",
        "1",
    ],
    [
        "a3",
        "ÄPFEL 100%",
        "1",
        "3",
        "0.1",
        "1e300",
        "2026-03-01",
        "1999-01-01T00:00:00Z",
        "-5",
        "-5000",
    ],
    ["a4", "-", "-", "-", "-", "-", "-", "-", "-", "-"],
    [
        "a5",
        "100_percent",
        "0",
        "9007199254740993",
        "9007199254740993.1",
        "0",
        "2030-01-01",
        "2026-03-01T10:00:00.250Z",
        "5",
        "250",
    ],
    [
        "a6",
        "",
        "1",
        "0",
        "-3",
        "-0.5",
        "0001-01-01",
        "2026-02-28T23:59:59Z",
        "1772359199",
        "1772359199999",
    ],
    [
        "a7",
        "'; DROP TABLE x",
        "0",
        "10",
        "9007199254740993.2",
        "1.5",
        "2026-03-02",
        "2026-03-01T10:00:00Z",
        "5",
        "250",
    ],
    [
        "a8",
        "Zebra",
        "1",
        "2",
        "100",
        "2",
        "2026-02-28",
        "2040-06-01T00:00:00Z",
        "2222222222",
        "2222222222222",
    ],
    ["a9", "-", "0", "3", "-", "1.5", "-", "-", "5", "-"],
];

fn value(at: usize, words: &str) -> CellValue {
    let millis = |by: i64| {
        let millis = words.parse::<i64>().unwrap() * by;
        CellValue::Instant(Instant::from_millis(millis).unwrap())
    };
    match at {
        _ if words == "-" => CellValue::Missing,
        0 => text(words),
        1 => CellValue::Boolean(words == "1"),
        2 => CellValue::Integer(words.parse().unwrap()),
        3 => exact(words),
        4 => measured(words.parse().unwrap()),
        5 => day(words),
        6 => moment(words),
        7 => millis(1_000),
        _ => millis(1),
    }
}

fn values() -> Vec<(Id, Vec<CellValue>)> {
    let rows = EXPECTED.into_iter().map(|[key, rest @ ..]| {
        let values = rest.into_iter().enumerate();
        (
            id(key),
            values.map(|(at, words)| value(at, words)).collect(),
        )
    });
    rows.collect()
}

/// The same rows in memory, for the grid.
struct Memory(Vec<(Id, Vec<CellValue>)>);

impl RowSource for Memory {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = COLUMNS.iter().position(|(name, _)| id(name) == *column);
        self.0[row].1[at.unwrap()].clone()
    }
}

fn request(query: Query, first: usize, count: usize) -> BlockRequest {
    BlockRequest {
        request_id: RequestId(1),
        first,
        count,
        query,
    }
}

fn nothing_asked() -> Query {
    Query {
        sort: Vec::new(),
        filters: Vec::new(),
        condition: ConditionGroup::all([]),
        search: String::new(),
    }
}

fn filtered(column: &str, filter: Filter) -> Query {
    Query {
        filters: vec![spec(column, filter)],
        ..nothing_asked()
    }
}

fn spec(column: &str, filter: Filter) -> FilterSpec {
    FilterSpec {
        column: id(column),
        filter,
    }
}

fn searched(words: &str) -> Query {
    Query {
        search: words.to_owned(),
        ..nothing_asked()
    }
}

fn keys(block: &Block) -> Vec<String> {
    let all = block.rows.iter();
    all.map(|row| row.id.as_str().to_owned()).collect()
}

/// What the grid itself gives for the question.
fn from_the_grid(query: &Query) -> Vec<String> {
    let memory = Memory(values());
    let columns = COLUMNS.map(|(name, _)| ColumnSpec::new(id(name), name, 100.0));
    let config = ViewConfig {
        sort: query.sort.clone(),
        filters: query.filters.clone(),
        condition: query.condition.clone(),
        search: query.search.clone(),
        ..ViewConfig::default()
    };
    let plan = grid::plan(&memory, &columns, &config).unwrap();
    let rows = plan.rows.iter().filter_map(|row| match row {
        PlanRow::Data { row } => Some(memory.id(*row).as_str().to_owned()),
        _ => None,
    });
    rows.collect()
}

/// `HAD-001`, HJ1.1: a cell of each kind is read as this kind, decimal numbers without rounding, and
/// nothing but the named columns comes.
#[test]
fn had001_every_kind_is_read_as_named() {
    let table = open(&ROWS);
    assert_eq!(table.columns(), COLUMNS.map(|(name, _)| id(name)));
    let block = table.read(&request(nothing_asked(), 0, 100)).unwrap();
    assert_eq!(block.total, Some(9));
    for (row, (key, values)) in block.rows.iter().zip(values()) {
        assert_eq!(row.id, key);
        assert_eq!(
            row.values.len(),
            9,
            "no value of a column that was not named"
        );
        for (at, (found, wanted)) in row.values.iter().zip(&values).enumerate() {
            let same = found == wanted
                || found.compare(wanted).is_eq() && found.is_missing() == wanted.is_missing();
            assert!(same, "{key} {}: {found:?}, not {wanted:?}", COLUMNS[at].0);
        }
    }
}

fn one(value: &str, at: usize) -> SqliteTable {
    let mut row = ["NULL"; 9];
    row[at] = value;
    open(&[&format!("'k', {}", row.join(", "))])
}

fn cell(value: &str, at: usize) -> Result<CellValue, SqliteError> {
    let block = one(value, at).read(&request(nothing_asked(), 0, 1))?;
    Ok(block.rows[0].values[at].clone())
}

/// `HAD-001`: a value that is stored in another way shows as it is stored.
#[test]
fn had001_a_value_of_another_kind_shows_as_it_is_stored() {
    for (at, (name, _)) in COLUMNS.iter().enumerate().skip(1) {
        assert_eq!(cell("'soon'", at).unwrap(), text("soon"), "{name}");
    }
    assert_eq!(cell("7", 0).unwrap(), CellValue::Integer(7));
    assert_eq!(cell("7", 1).unwrap(), CellValue::Integer(7));
    assert_eq!(cell("2.5", 2).unwrap(), measured(2.5));
    assert_eq!(cell("7", 5).unwrap(), CellValue::Integer(7));
}

/// `HAD-001`: raw bytes, and numbers that are not finite, are an error that names the column.
#[test]
fn had001_raw_bytes_and_infinite_numbers_are_unreadable() {
    for (at, (name, _)) in COLUMNS.iter().enumerate() {
        let error = cell("x'00ff'", at).unwrap_err();
        assert_eq!(error.code(), "unreadable_value", "{name}");
        assert!(matches!(&error, SqliteError::Unreadable { column } if *column == id(name)));
    }
    for number in ["9e999", "-9e999"] {
        assert_eq!(cell(number, 4).unwrap_err().code(), "unreadable_value");
    }
}

/// Every test that a user can set on this column, with the values that occur in it and some between
/// and beyond them.
fn filters(at: usize) -> Vec<Filter> {
    let mut known: Vec<CellValue> = values()
        .into_iter()
        .map(|(_, row)| row[at].clone())
        .collect();
    known.retain(|value| !value.is_missing());
    known.extend(match at {
        0 => vec![text("apple"), text("M"), text("zzz")],
        2 => vec![CellValue::Integer(4), CellValue::Integer(i64::MAX)],
        3 => vec![exact("12.499999999999999999"), exact("9007199254740993.15")],
        4 => vec![measured(1.499_999), measured(-1e300)],
        5 => vec![day("2026-02-27")],
        6..=8 => vec![moment("2026-03-01T10:00:00.001Z")],
        _ => Vec::new(),
    });
    let mut all = vec![
        Filter::Missing,
        Filter::Present,
        Filter::Is(known.clone()),
        Filter::IsNot(known.clone()),
        Filter::Is(Vec::new()),
        Filter::IsNot(Vec::new()),
    ];
    for value in known {
        all.push(Filter::Is(vec![value.clone()]));
        all.push(Filter::IsNot(vec![value.clone()]));
        all.push(Filter::AtLeast(value.clone()));
        all.push(Filter::AtMost(value));
    }
    if at == 0 {
        for words in ["apple", "ä", "%", "_", "100", "'", "", "q", "APPLE PIE"] {
            all.push(Filter::Contains(words.to_owned()));
            all.push(Filter::NotContains(words.to_owned()));
        }
    }
    all
}

/// `HAD-002`: every filter on every kind of column gives the rows that the grid gives for the same
/// values, sorted both ways by another column.
#[test]
fn had002_filters_give_what_the_grid_gives() {
    let table = open(&ROWS);
    for (at, (name, _)) in COLUMNS.iter().enumerate() {
        for filter in filters(at) {
            for descending in [false, true] {
                let what = format!("{name} {filter:?} {descending}");
                let query = Query {
                    sort: vec![SortSpec {
                        column: id(COLUMNS[(at + 4) % 9].0),
                        descending,
                    }],
                    ..filtered(name, filter.clone())
                };
                let wanted = from_the_grid(&query);
                let block = table
                    .read(&request(query, 0, 100))
                    .unwrap_or_else(|error| panic!("{what}: {error:?}"));
                assert_eq!(keys(&block), wanted, "{what}");
                assert_eq!(block.total, Some(wanted.len()), "{what}");
            }
        }
    }
}

/// `HAD-002`: sorting by each column, up and down, and by two of them. Equal and missing values keep
/// the order of the keys.
#[test]
fn had002_sorting_gives_the_order_of_the_grid() {
    let table = open(&ROWS);
    let by = |column: &str, descending| SortSpec {
        column: id(column),
        descending,
    };
    for (first, _) in COLUMNS {
        for (second, _) in COLUMNS {
            for (up, down) in [(false, false), (true, false), (false, true)] {
                let sort = vec![by(first, up), by(second, down)];
                let query = Query {
                    sort,
                    ..nothing_asked()
                };
                let found = keys(&table.read(&request(query.clone(), 0, 100)).unwrap());
                assert_eq!(
                    found,
                    from_the_grid(&query),
                    "{first} {up}, {second} {down}"
                );
            }
        }
    }
    // By hand: whole numbers 3, -7, 3, none, 2^53 + 1, 0, 10, 2, 3.
    let query = Query {
        sort: vec![by("whole", false)],
        ..nothing_asked()
    };
    let found = keys(&table.read(&request(query, 0, 100)).unwrap());
    assert_eq!(
        found,
        ["a2", "a6", "a8", "a1", "a3", "a9", "a7", "a5", "a4"]
    );
}

/// `HAD-002`: the condition joins its parts by and and or, also nested, and holds together with the
/// filters.
#[test]
fn had002_conditions_join_by_and_and_or() {
    let table = open(&ROWS);
    let test = |column: &str, filter| Condition::Test(spec(column, filter));
    let threes = || test("whole", Filter::Is(vec![CellValue::Integer(3)]));
    let yes = || test("yes", Filter::Is(vec![CellValue::Boolean(true)]));
    let none = || test("word", Filter::Missing);
    let ask = |condition: ConditionGroup, filters: Vec<FilterSpec>| {
        let query = Query {
            condition,
            filters,
            ..nothing_asked()
        };
        let found = keys(&table.read(&request(query.clone(), 0, 100)).unwrap());
        assert_eq!(found, from_the_grid(&query));
        found
    };
    assert_eq!(
        ask(ConditionGroup::all([threes(), yes()]), Vec::new()),
        ["a1", "a3"]
    );
    assert_eq!(
        ask(ConditionGroup::any([threes(), none()]), Vec::new()),
        ["a1", "a3", "a4", "a9"]
    );
    let nested = || {
        let inner = Condition::Group(ConditionGroup::any([none(), yes()]));
        ConditionGroup::all([threes(), inner])
    };
    assert_eq!(ask(nested(), Vec::new()), ["a1", "a3", "a9"]);
    let filter = spec("exact", Filter::AtLeast(exact("1")));
    assert_eq!(ask(nested(), vec![filter]), ["a1"]);
}

/// `HAD-003`: the search looks into every named column, without regard to case, also beyond ASCII.
/// Percent, underline and star stand for themselves. A column that was not named is not searched.
#[test]
fn had003_the_search_is_without_case_and_wildcards() {
    let table = open(&ROWS);
    let find = |words: &str| keys(&table.read(&request(searched(words), 0, 100)).unwrap());
    assert_eq!(find("APPLE"), ["a1", "a2"]);
    assert_eq!(find("äpfel"), ["a3"]);
    assert_eq!(find("0%"), ["a3"]);
    assert_eq!(find("0_p"), ["a5"]);
    assert_eq!(find("a%e"), Vec::<String>::new());
    assert_eq!(find("*"), Vec::<String>::new());
    assert_eq!(find("hidden"), Vec::<String>::new());
    assert_eq!(find("").len(), 9, "an empty search finds everything");
}

/// `HAD-004`, HJ1.2: what the user types never becomes a statement. The table has signs of SQL in
/// its name and is still there.
#[test]
fn had004_hj1_texts_of_the_user_stay_texts() {
    let table = open(&ROWS);
    let attack = "'; DROP TABLE x";
    let block = table.read(&request(searched(attack), 0, 100)).unwrap();
    assert_eq!(keys(&block), ["a7"]);
    for evil in [
        r#"'; DROP TABLE "pay; roll ""x""""#,
        "\" OR 1=1 --",
        "' OR '1'='1",
        "?1",
        ":a",
    ] {
        for query in [
            searched(evil),
            filtered("word", Filter::Contains(evil.to_owned())),
            filtered("word", Filter::Is(vec![text(evil)])),
        ] {
            let block = table.read(&request(query, 0, 100)).unwrap();
            assert!(block.rows.is_empty(), "{evil}");
        }
    }
    let change = |before: CellValue, after: CellValue| CellChange {
        row: id("a1"),
        column: id("word"),
        before,
        after,
    };
    let evil = r#"x', "whole" = 99 --"#;
    table.write(&[change(text("Apple"), text(evil))]).unwrap();
    let block = table.read(&request(nothing_asked(), 0, 100)).unwrap();
    assert_eq!(block.rows.len(), 9);
    assert_eq!(block.rows[0].values[0], text(evil));
    assert_eq!(block.rows[0].values[2], CellValue::Integer(3));
}

/// `HAD-004`: a column that the host did not name is refused everywhere, also if the table has it.
#[test]
fn had004_a_column_that_was_not_named_is_unknown() {
    let table = open(&ROWS);
    for name in ["hidden", "the key", "word\"", "rowid"] {
        let sort = vec![SortSpec {
            column: id(name),
            descending: false,
        }];
        let test = Condition::Test(spec(name, Filter::Present));
        for query in [
            filtered(name, Filter::Present),
            Query {
                sort,
                ..nothing_asked()
            },
            Query {
                condition: ConditionGroup::any([test]),
                ..nothing_asked()
            },
        ] {
            let error = table.read(&request(query, 0, 10)).unwrap_err();
            assert_eq!(error.code(), "unknown_column", "{name}");
        }
        let change = CellChange {
            row: id("a1"),
            column: id(name),
            before: text("hidden"),
            after: text("x"),
        };
        assert_eq!(table.write(&[change]).unwrap_err().code(), "unknown_column");
    }
}

/// `HAD-005`: opening fails if the table, its key or a column is missing, or a column is named twice.
#[test]
fn had005_opening_checks_the_names() {
    assert!(SqliteTable::new(database(&[]), table()).is_ok());
    let one = |table: Table| table.column(id("word"), "word", Kind::Text);
    for wrong in [
        one(Table::new("nowhere", "the key")),
        one(Table::new(NAME, "no key")),
        one(Table::new(NAME, "the key")).column(id("b"), "not there", Kind::Text),
        one(one(Table::new(NAME, "the key"))),
    ] {
        assert!(SqliteTable::new(database(&[]), wrong).is_err());
    }
}

/// `HAD-006`: 500 rows and 10,000 values are answered, one more is refused. No transaction stays
/// open after an error.
#[test]
fn had006_requests_are_bounded() {
    assert_eq!((MOST_ROWS, MOST_BYTES), (500, 16_777_216));
    let table = open(&ROWS);
    assert_eq!(
        table
            .read(&request(nothing_asked(), 0, 500))
            .unwrap()
            .rows
            .len(),
        9
    );
    let error = table.read(&request(nothing_asked(), 0, 501)).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");

    let many = |count: i64| {
        let all = (0..count).map(CellValue::Integer).collect();
        table.read(&request(filtered("whole", Filter::Is(all)), 0, 10))
    };
    // 0 to 9,999: the rows with 3, 3, 0, 10, 2 and 3.
    assert_eq!(many(10_000).unwrap().rows.len(), 6);
    assert_eq!(many(10_001).unwrap_err().code(), "limit_exceeded");
    let connection = table.into_connection();
    assert!(connection.is_autocommit(), "no transaction is open");
}

/// `HAD-006`: one block holds at most 16 MiB. Two texts of 8 MiB and a few more bytes are too much;
/// one of them is not.
#[test]
fn had006_the_bytes_of_a_block_are_bounded() {
    let big = |key: &str| {
        let text = "printf('%.*c', 8388700, 'x')";
        format!("'{key}', {text}, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL")
    };
    let table = open(&[&big("k1"), &big("k2")]);
    assert_eq!(
        table
            .read(&request(nothing_asked(), 0, 1))
            .unwrap()
            .rows
            .len(),
        1
    );
    let error = table.read(&request(nothing_asked(), 0, 2)).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    assert!(table.into_connection().is_autocommit());
}

/// `HAD-006`: after an unreadable value, a conflict and an unknown column nothing stays open either,
/// and the table goes on.
#[test]
fn had006_no_transaction_stays_open_after_an_error() {
    let table = one("x'00'", 0);
    assert!(table.read(&request(nothing_asked(), 0, 1)).is_err());
    let change = |before| CellChange {
        row: id("k"),
        column: id("whole"),
        before,
        after: CellValue::Integer(1),
    };
    assert!(table.write(&[change(CellValue::Integer(5))]).is_err());
    table.write(&[change(CellValue::Missing)]).unwrap();
    assert!(table.into_connection().is_autocommit());
}

fn change(row: &str, column: &str, before: CellValue, after: CellValue) -> CellChange {
    CellChange {
        row: id(row),
        column: id(column),
        before,
        after,
    }
}

/// `HAD-007`, `HAD-001`: a change of every kind is written and read again as it was given, also to
/// nothing and from nothing.
#[test]
fn had007_changes_of_every_kind_are_written() {
    let table = open(&ROWS);
    let old = values();
    let new = [
        text("new"),
        CellValue::Boolean(false),
        CellValue::Integer(i64::MIN),
        exact("0.10"),
        measured(0.1),
        day("2027-01-02"),
        moment("2027-01-02T03:04:05.678Z"),
        moment("2027-01-02T03:04:05Z"),
        moment("2027-01-02T03:04:05.678Z"),
    ];
    let mut changes = Vec::new();
    for (at, (name, _)) in COLUMNS.iter().enumerate() {
        changes.push(change("a1", name, old[0].1[at].clone(), new[at].clone()));
        changes.push(change("a2", name, old[1].1[at].clone(), CellValue::Missing));
        changes.push(change("a4", name, CellValue::Missing, new[at].clone()));
    }
    table.write(&changes).unwrap();
    let block = table.read(&request(nothing_asked(), 0, 100)).unwrap();
    for at in 0..9 {
        let name = COLUMNS[at].0;
        assert!(block.rows[0].values[at].compare(&new[at]).is_eq(), "{name}");
        assert!(block.rows[1].values[at].is_missing(), "{name}");
        assert!(block.rows[3].values[at].compare(&new[at]).is_eq(), "{name}");
    }
}

fn file(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/contract-sqlite");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(name);
    for end in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(folder.join(format!("{name}{end}")));
    }
    file
}

/// `HAD-007`, HJ1.3: another program changed one of the cells meanwhile. The host gets a conflict
/// with the row, and no other change of the list is written.
#[test]
fn had007_hj1_a_conflict_writes_nothing() {
    let path = file("conflict.db");
    let other = Connection::open(&path).unwrap();
    fill(&other, &ROWS);
    let table = SqliteTable::new(Connection::open(&path).unwrap(), table()).unwrap();
    other
        .execute_batch(r#"UPDATE "pay; roll ""x""" SET "word" = 'Pear' WHERE "the key" = 'a8'"#)
        .unwrap();
    let before = table.read(&request(nothing_asked(), 0, 100)).unwrap();
    let good = change("a1", "word", text("Apple"), text("Plum"));
    for bad in [
        change("a8", "word", text("Zebra"), text("Lion")),
        change("gone", "word", text("Zebra"), text("Lion")),
        change("a4", "word", text(""), text("Lion")),
        change("a6", "word", CellValue::Missing, text("Lion")),
    ] {
        let row = bad.row.clone();
        for changes in [vec![good.clone(), bad.clone()], vec![bad, good.clone()]] {
            let error = table.write(&changes).unwrap_err();
            assert_eq!(error.code(), "conflict");
            assert!(matches!(&error, SqliteError::Conflict { row: found } if *found == row));
            let after = table.read(&request(nothing_asked(), 0, 100)).unwrap();
            assert_eq!(after.rows, before.rows, "{row}");
        }
    }
    table.write(&[good]).unwrap();
    drop(table);
    let word: String = other
        .query_row(
            r#"SELECT "word" FROM "pay; roll ""x""" WHERE "the key" = 'a1'"#,
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(word, "Plum");
}

/// `HAD-002`, HJ1.1: 2,000 rows arrive in blocks, sorted by a column in which many are equal. Each
/// row comes exactly once.
#[test]
fn had002_hj1_each_row_comes_once() {
    let connection = database(&[]);
    connection
        .execute_batch(
            r#"WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1999)
            INSERT INTO "pay; roll ""x""" ("the key", "whole")
            SELECT printf('r%04d', i), i % 7 FROM n"#,
        )
        .unwrap();
    let table = SqliteTable::new(connection, table()).unwrap();
    let query = Query {
        sort: vec![SortSpec {
            column: id("whole"),
            descending: true,
        }],
        ..nothing_asked()
    };
    let mut seen = Vec::new();
    for first in (0..2_000).step_by(130) {
        let block = table.read(&request(query.clone(), first, 130)).unwrap();
        assert_eq!(block.total, Some(2_000));
        seen.extend(keys(&block));
    }
    assert_eq!(seen.len(), 2_000);
    assert_eq!(seen.iter().collect::<BTreeSet<_>>().len(), 2_000);
    // First those with the rest 6, in the order of their keys.
    assert_eq!(seen[..3], ["r0006", "r0013", "r0020"]);
    let beyond = table.read(&request(query, 5_000, 10)).unwrap();
    assert!(beyond.rows.is_empty());
}

/// `HAD-009`, HJ1.4: another thread stops a request again and again until one was met while it ran.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "the contract speaks of another thread"
)]
fn had009_hj1_a_request_can_be_stopped() {
    let connection = database(&[]);
    connection
        .execute_batch(
            r#"WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 99999)
            INSERT INTO "pay; roll ""x""" ("the key", "word")
            SELECT i, 'word number ' || i FROM n"#,
        )
        .unwrap();
    let table = SqliteTable::new(connection, table()).unwrap();
    let handle = table.interrupt_handle();
    let done = Arc::new(AtomicBool::new(false));
    let end = Arc::clone(&done);
    let other = std::thread::spawn(move || {
        while !end.load(Ordering::Relaxed) {
            handle.interrupt();
        }
    });
    let stopped = (0..50).find_map(|_| {
        let answer = table.read(&request(searched("not there"), 0, 10));
        answer.err()
    });
    done.store(true, Ordering::Relaxed);
    other.join().unwrap();
    assert_eq!(
        stopped.expect("no request was stopped").code(),
        "interrupted"
    );
    // The table goes on.
    let block = table
        .read(&request(searched("NUMBER 99999"), 0, 10))
        .unwrap();
    assert_eq!(keys(&block), ["99999"]);
}

/// `HAD-010`: no error and no debug text names a value, a statement, the table or the file.
#[test]
fn had010_errors_name_no_data() {
    let path = file("secret-file.db");
    let connection = Connection::open(&path).unwrap();
    fill(&connection, &ROWS);
    connection
        .execute_batch(r#"UPDATE "pay; roll ""x""" SET "whole" = x'00' WHERE "the key" = 'a9'"#)
        .unwrap();
    let table = SqliteTable::new(connection, table()).unwrap();
    let mut words = vec![format!("{table:?}")];
    let mut take = |error: SqliteError| words.push(format!("{error} {error:?}"));
    take(table.read(&request(nothing_asked(), 0, 100)).unwrap_err());
    take(table.read(&request(nothing_asked(), 0, 501)).unwrap_err());
    let wrong = change("a1", "word", text("Topsecret"), text("Classified"));
    take(table.write(&[wrong]).unwrap_err());
    let wrong = change("a1", "whole", CellValue::Integer(3), text("Classified"));
    if let Err(error) = table.write(&[wrong]) {
        take(error);
    }
    let missing = Table::new("payments", "the key").column(id("word"), "word", Kind::Text);
    take(SqliteTable::new(Connection::open(&path).unwrap(), missing).unwrap_err());
    for words in words {
        for secret in [
            "Topsecret",
            "Classified",
            "Apple",
            "pay",
            "payments",
            "secret-file",
            "SELECT",
            "UPDATE",
        ] {
            assert!(!words.contains(secret), "{secret} in {words}");
        }
    }
}
