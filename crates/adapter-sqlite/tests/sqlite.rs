//! `host-adapters`: a table of an SQLite file as a remote table.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

use std::sync::mpsc;
use std::thread;

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::grid::{
    BlockRequest, Capabilities, CellChange, CellValue, Condition, ConditionGroup, Decimal, Filter,
    FilterSpec, Finite, Query, RemoteLimits, RemoteRows, RowSource, SortSpec,
};
use rune_kit_extended::model::time::{Date, Instant};
use rune_kit_extended_adapter_sqlite::rusqlite::Connection;
use rune_kit_extended_adapter_sqlite::{Kind, SqliteError, SqliteTable, Table};

const COLUMNS: [(&str, Kind); 8] = [
    ("name", Kind::Text),
    ("paid", Kind::Boolean),
    ("pieces", Kind::Integer),
    ("price", Kind::Decimal),
    ("weight", Kind::Float),
    ("due", Kind::Date),
    ("seen", Kind::Instant),
    ("sent", Kind::InstantSeconds),
];

fn file() -> Connection {
    let file = Connection::open_in_memory().unwrap();
    file.execute_batch(
        r#"CREATE TABLE "or""der" (id INTEGER PRIMARY KEY, name TEXT COLLATE NOCASE, paid INTEGER,
             pieces INTEGER, price TEXT, weight REAL, due TEXT, seen TEXT, sent INTEGER, secret TEXT);
           INSERT INTO "or""der" VALUES
             (1, 'Äpfel', 1, 12, '9.50', 2.0, '2026-03-01', '2026-03-01 10:00:00', 1772359200, 'x'),
             (2, 'birnen', 0, 3, '10.5', 0.25, '2026-02-28', '2026-03-01T09:30:00Z', 0, 'x'),
             (3, 'Birnen', 1, -4, '10.50', 1e3, NULL, NULL, 1, 'x'),
             (4, 'Zwetschgen', NULL, 100, '-0.01', -7.5, '2025-12-31', '2026-03-01T11:00:00+01:00', -1, 'x'),
             (5, NULL, 0, NULL, NULL, NULL, '2026-03-01', 'soon', NULL, 'x'),
             (6, '100% _x', 1, 5, 'about 7', 3.5, 'later', NULL, 5, 'x');"#,
    )
    .unwrap();
    file
}

fn table() -> Table {
    let table = Table::new("or\"der", "id");
    let add = |t: Table, (name, kind): (&str, Kind)| t.column(Id::new(name), name, kind);
    COLUMNS.into_iter().fold(table, add)
}

fn open() -> SqliteTable {
    SqliteTable::new(file(), table()).unwrap()
}

fn ask(first: usize, count: usize, query: Query) -> BlockRequest {
    BlockRequest {
        request_id: RequestId(1),
        first,
        count,
        query,
    }
}

fn keys(table: &SqliteTable, query: Query) -> Vec<String> {
    let block = table.read(&ask(0, 100, query)).unwrap();
    assert_eq!(block.total, Some(block.rows.len()));
    let key = |row: &rune_kit_extended::model::grid::RemoteRow| row.id.as_str().to_owned();
    block.rows.iter().map(key).collect()
}

fn filter(column: &str, filter: Filter) -> Query {
    let filters = vec![FilterSpec {
        column: Id::new(column),
        filter,
    }];
    Query {
        filters,
        ..Query::default()
    }
}

fn sort(column: &str, descending: bool) -> Query {
    let sort = vec![SortSpec {
        column: Id::new(column),
        descending,
    }];
    Query {
        sort,
        ..Query::default()
    }
}

fn dec(text: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(text).unwrap())
}

fn text(text: &str) -> CellValue {
    CellValue::Text(text.into())
}

#[test]
fn had001_values_keep_their_kind() {
    let block = open().read(&ask(0, 10, Query::default())).unwrap();
    let at = |s: &str| CellValue::Instant(Instant::parse(s).unwrap());
    let float = |v: f64| CellValue::Float(Finite::new(v).unwrap());
    assert_eq!(
        block.rows[0].values,
        [
            text("Äpfel"),
            CellValue::Boolean(true),
            CellValue::Integer(12),
            dec("9.50"),
            float(2.0),
            CellValue::Date(Date::new(2026, 3, 1).unwrap()),
            at("2026-03-01T10:00:00Z"),
            at("2026-03-01T10:00:00Z"),
        ]
    );
    // What does not fit its column is shown as it is.
    assert_eq!(block.rows[5].values[3], text("about 7"));
    assert_eq!(block.rows[4].values[2], CellValue::Missing);
}

/// The same question to the grid and to SQLite, for every column and kind of filter.
#[test]
fn had002_rows_are_those_of_the_grid() {
    let table = open();
    let all = table.read(&ask(0, 10, Query::default())).unwrap().rows;
    let mut limits: Vec<CellValue> = all.iter().flat_map(|r| r.values.clone()).collect();
    limits.extend([
        dec("2.5"),
        dec("12.0"),
        CellValue::Integer(10),
        text("b"),
        text("ä"),
        CellValue::Float(Finite::new(12.0).unwrap()),
    ]);
    let mut tests: Vec<Filter> = vec![Filter::Missing, Filter::Present, Filter::Is(vec![])];
    tests.push(Filter::IsNot(vec![]));
    tests.push(Filter::IsNot(vec![CellValue::Missing]));
    for limit in &limits {
        tests.push(Filter::Is(vec![limit.clone(), CellValue::Integer(5)]));
        tests.push(Filter::IsNot(vec![limit.clone(), CellValue::Integer(5)]));
        tests.push(Filter::IsNot(vec![limit.clone(), CellValue::Missing]));
        tests.push(Filter::AtLeast(limit.clone()));
        tests.push(Filter::AtMost(limit.clone()));
        tests.push(Filter::Contains(limit.to_string().to_uppercase()));
        tests.push(Filter::NotContains(limit.to_string().to_uppercase()));
    }
    for (at, (column, _)) in COLUMNS.iter().enumerate() {
        for test in &tests {
            // A cell that does not fit its column has no order among the others.
            let odd = |key: &str| match *column {
                "price" | "due" => key == "6",
                "seen" => key == "5",
                _ => false,
            };
            let ranged = matches!(
                test,
                Filter::AtLeast(_) | Filter::AtMost(_) | Filter::Is(_) | Filter::IsNot(_)
            );
            let grid = all.iter().filter(|r| test.accepts(&r.values[at]));
            let grid: Vec<&str> = grid.map(|r| r.id.as_str()).collect();
            let found = keys(&table, filter(column, test.clone()));
            let keep = |k: &&str| !(ranged && odd(k));
            let grid: Vec<&str> = grid.into_iter().filter(keep).collect();
            let found: Vec<&str> = found.iter().map(String::as_str).filter(keep).collect();
            assert_eq!(found, grid, "{column} {test:?}");
        }
        for descending in [false, true] {
            let mut grid: Vec<_> = all.iter().collect();
            grid.sort_by(|a, b| {
                let (a, b) = (&a.values[at], &b.values[at]);
                let order = a.compare(b);
                let turn = descending && !a.is_missing() && !b.is_missing();
                if turn { order.reverse() } else { order }
            });
            let grid: Vec<&str> = grid.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(keys(&table, sort(column, descending)), grid, "{column}");
        }
    }
}

#[test]
fn had002_joined_conditions_give_the_rows_of_the_grid() {
    let table = open();
    let all = table.read(&ask(0, 10, Query::default())).unwrap().rows;
    let test = |column: &str, filter: Filter| {
        Condition::Test(FilterSpec {
            column: Id::new(column),
            filter,
        })
    };
    let low = || test("pieces", Filter::AtMost(CellValue::Integer(5)));
    let name = || test("name", Filter::NotContains("B".into()));
    let day = || test("due", Filter::Missing);
    let group = Condition::Group;
    for condition in [
        ConditionGroup::all([low(), name()]),
        ConditionGroup::any([low(), name()]),
        ConditionGroup::any([day(), group(ConditionGroup::all([low(), name()]))]),
        ConditionGroup::all([low(), group(ConditionGroup::any([day(), name()]))]),
        ConditionGroup::any([day(), group(ConditionGroup::default())]),
        ConditionGroup::all([group(ConditionGroup::any([]))]),
    ] {
        let value = |row: &[CellValue], id: &Id| {
            let at = COLUMNS.iter().position(|(name, _)| *name == id.as_str());
            row[at.unwrap()].clone()
        };
        let grid = all
            .iter()
            .filter(|r| condition.accepts(&|id: &Id| value(&r.values, id)));
        let grid: Vec<&str> = grid.map(|r| r.id.as_str()).collect();
        let query = Query {
            condition: condition.clone(),
            ..Query::default()
        };
        assert_eq!(keys(&table, query), grid, "{condition:?}");
    }
    let deep = (0..6).fold(ConditionGroup::all([low()]), |inner, _| {
        ConditionGroup::all([group(inner)])
    });
    let query = Query {
        condition: deep,
        ..Query::default()
    };
    assert_eq!(
        table.read(&ask(0, 10, query)).unwrap_err().code(),
        "limit_exceeded"
    );
}

#[test]
fn had003_search_looks_at_every_listed_column() {
    let table = open();
    let search = |text: &str| {
        let query = Query {
            search: text.into(),
            ..Query::default()
        };
        keys(&table, query)
    };
    assert_eq!(search("BIRNEN"), ["2", "3"]);
    assert_eq!(search("10.5"), ["2", "3"]);
    assert_eq!(search("0% _"), ["6"], "no wildcards");
    assert_eq!(search("äPF"), ["1"]);
    assert!(search("zz").is_empty());
}

#[test]
fn had004_text_of_users_never_becomes_a_statement() {
    let table = open();
    let evil = "'; DROP TABLE x; --\"";
    for test in [
        Filter::Contains(evil.into()),
        Filter::Is(vec![text(evil)]),
        Filter::AtLeast(text(evil)),
    ] {
        table.read(&ask(0, 10, filter("name", test))).unwrap();
    }
    for name in ["secret", "name\" OR 1=1 --", "id", ""] {
        let column = Id::new(name);
        let refused = SqliteError::Column { column };
        let asked = [sort(name, true), filter(name, Filter::Present)];
        for query in asked {
            assert_eq!(table.read(&ask(0, 10, query)), Err(refused.clone()));
        }
    }
    assert_eq!(keys(&table, Query::default()).len(), 6);
}

#[test]
fn had005_wrong_lists_are_refused_at_the_start() {
    let new = |table: Table| SqliteTable::new(file(), table).map(|_| ()).unwrap_err();
    // Without care SQLite takes an unknown quoted name for a text.
    let typo = Table::new("or\"der", "id").column(Id::new("a"), "nmae", Kind::Text);
    assert_eq!(new(typo).code(), "database");
    assert_eq!(new(Table::new("order", "id")).code(), "database");
    let twice = table().column(Id::new("name"), "secret", Kind::Text);
    assert_eq!(new(twice).code(), "unknown_column");
    assert_eq!(new(Table::new("", "id")).code(), "invalid_name");
}

#[test]
fn had006_limits_hold() {
    let table = open();
    let big = ask(0, 501, Query::default());
    assert_eq!(table.read(&big).unwrap_err().code(), "limit_exceeded");
    let many = Filter::IsNot(vec![CellValue::Integer(1); 10_001]);
    let many = ask(0, 10, filter("pieces", many));
    assert_eq!(table.read(&many).unwrap_err().code(), "limit_exceeded");
    let custom = Filter::Custom("odd".into(), std::sync::Arc::new(|_| true));
    let custom = ask(0, 10, filter("pieces", custom));
    assert_eq!(
        table.read(&custom).unwrap_err().code(),
        "unsupported_filter"
    );
    // Nothing stays open after an error.
    let file = table.into_connection();
    assert!(file.is_autocommit());
    file.execute_batch("UPDATE \"or\"\"der\" SET name = zeroblob(9)")
        .unwrap();
    let table = SqliteTable::new(file, self::table()).unwrap();
    let block = table.read(&ask(0, 10, Query::default()));
    assert_eq!(block.unwrap_err().code(), "unreadable_value");
    let file = table.into_connection();
    assert!(file.is_autocommit());
    let huge = "UPDATE \"or\"\"der\" SET name = printf('%.*c', 3000000, 'x')";
    file.execute_batch(huge).unwrap();
    let table = SqliteTable::new(file, self::table()).unwrap();
    let block = table.read(&ask(0, 10, Query::default()));
    assert_eq!(block.unwrap_err().code(), "limit_exceeded");
}

fn change(row: &str, column: &str, before: CellValue, after: CellValue) -> CellChange {
    CellChange {
        row: Id::new(row),
        column: Id::new(column),
        before,
        after,
    }
}

#[test]
fn had007_edits_are_written_together_or_not_at_all() {
    let table = open();
    let good = change("2", "price", dec("10.5"), dec("11.25"));
    let at = |s: &str| CellValue::Instant(Instant::parse(s).unwrap());
    let sent = change("1", "sent", at("2026-03-01T10:00:00Z"), CellValue::Missing);
    table.write(&[good.clone(), sent]).unwrap();
    let rows = table.read(&ask(0, 10, Query::default())).unwrap().rows;
    assert_eq!(rows[1].values[3], dec("11.25"));
    assert_eq!(rows[0].values[7], CellValue::Missing);

    let first = change("3", "name", text("Birnen"), text("Quitten"));
    let stale = good;
    let gone = change("99", "name", text("x"), text("y"));
    let wrong = change("3", "pieces", CellValue::Integer(-4), text("four"));
    let half = change(
        "4",
        "sent",
        at("1969-12-31T23:59:59Z"),
        at("2026-01-01T00:00:00.5Z"),
    );
    let other_case = change("2", "name", text("BIRNEN"), text("y"));
    let hidden = change("3", "secret", text("x"), text("y"));
    for (bad, code) in [
        (stale, "conflict"),
        (gone, "conflict"),
        (other_case, "conflict"),
        (wrong, "invalid_value"),
        (half, "invalid_value"),
        (hidden, "unknown_column"),
    ] {
        let error = table.write(&[first.clone(), bad]).unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(
            table.read(&ask(0, 10, Query::default())).unwrap().rows,
            rows
        );
    }
}

#[test]
fn had008_a_host_thread_fills_the_grid_block_by_block() {
    let file = Connection::open_in_memory().unwrap();
    file.execute_batch(
        "CREATE TABLE n (k TEXT PRIMARY KEY, v INTEGER);
         WITH RECURSIVE c(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM c WHERE i < 1999)
         INSERT INTO n SELECT 'k' || i, i / 10 FROM c;",
    )
    .unwrap();
    let table = Table::new("n", "k").column(Id::new("v"), "v", Kind::Integer);
    let table = SqliteTable::new(file, table).unwrap();
    let mut rows = RemoteRows::new(table.columns(), Capabilities::ALL, RemoteLimits::default());
    let (ask, asked) = mpsc::channel::<BlockRequest>();
    let (tell, told) = mpsc::channel();
    let worker = thread::spawn(move || {
        for request in asked {
            tell.send((request.request_id, table.read(&request)))
                .unwrap();
        }
    });
    let config = rune_kit_extended::model::grid::ViewConfig {
        sort: sort("v", true).sort,
        ..Default::default()
    };
    rows.arrange(&config);
    let mut seen = std::collections::BTreeSet::new();
    let mut first = 0;
    while first < 2000 {
        let load = rows.need(first, 50).load;
        for request in &load {
            ask.send(request.clone()).unwrap();
        }
        for _ in &load {
            let (id, block) = told.recv().unwrap();
            // `Answered::cancel` is empty: nothing beyond the end was asked for.
            let _ = rows.answer(id, block.unwrap()).unwrap();
        }
        for row in first..first + 50 {
            assert!(rows.is_loaded(row));
            assert!(
                seen.insert(rows.id(row).clone()),
                "equal values keep their places"
            );
        }
        first += 50;
    }
    assert_eq!(rows.total(), Some(2000));
    drop(ask);
    worker.join().unwrap();
}

#[test]
fn had009_the_host_can_stop_a_slow_question() {
    let file = Connection::open_in_memory().unwrap();
    file.execute_batch(
        "CREATE VIEW slow (k, v) AS WITH RECURSIVE c(i) AS
           (SELECT 0 UNION ALL SELECT i + 1 FROM c) SELECT i, i FROM c;",
    )
    .unwrap();
    let table = Table::new("slow", "k").column(Id::new("v"), "v", Kind::Integer);
    let table = SqliteTable::new(file, table).unwrap();
    let stop = table.interrupt_handle();
    let worker = thread::spawn(move || table.read(&ask(0, 10, Query::default())));
    while !worker.is_finished() {
        stop.interrupt();
        thread::yield_now();
    }
    assert_eq!(worker.join().unwrap(), Err(SqliteError::Interrupted));
}

#[test]
fn had010_errors_name_no_content() {
    let table = open();
    let shown = format!("{table:?}");
    assert!(!shown.contains("der"), "{shown}");
    let file = table.into_connection();
    file.execute_batch("ALTER TABLE \"or\"\"der\" DROP COLUMN name")
        .unwrap();
    let error = SqliteTable::new(file, self::table()).unwrap_err();
    let shown = format!("{error} {error:?}");
    assert!(!shown.contains("name") && !shown.contains("der"), "{shown}");
}

#[test]
fn had007_a_key_without_a_type_finds_its_row() {
    let file = Connection::open_in_memory().unwrap();
    file.execute_batch(
        "CREATE TABLE loose (k, v INTEGER);
         INSERT INTO loose VALUES (1, 10), ('b', 20), ('03', 30), (3, 40);",
    )
    .unwrap();
    let list = Table::new("loose", "k").column(Id::new("v"), "v", Kind::Integer);
    let table = SqliteTable::new(file, list).unwrap();
    let whole = CellValue::Integer;
    let changes = [("1", 10, 11), ("b", 20, 21), ("03", 30, 31), ("3", 40, 41)];
    let changes = changes.map(|(row, from, to)| change(row, "v", whole(from), whole(to)));
    table.write(&changes).unwrap();
    let file = table.into_connection();
    let sum: i64 = file
        .query_row("SELECT sum(v) FROM loose", [], |r| r.get(0))
        .unwrap();
    assert_eq!(sum, 104);
}
