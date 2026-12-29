//! `host-adapters`: a table of an HTTP service as a remote table. The service runs in the test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::grid::{
    BlockRequest, Capabilities, CellChange, CellValue, Condition, ConditionGroup, Decimal, Filter,
    FilterSpec, Finite, Query, RemoteLimits, RemoteRows, RowSource, SortSpec,
};
use rune_kit_extended::model::time::{Date, Instant};
use rune_kit_extended_adapter_http::ureq::middleware::MiddlewareNext;
use rune_kit_extended_adapter_http::ureq::{Agent, SendBody, http};
use rune_kit_extended_adapter_http::{HttpError, HttpTable, Kind};
use serde_json::{Value, json};

/// What the service got: the lines of the head, and the body.
type Got = (Vec<String>, Value);

/// A service that gives one answer to each connection.
fn service(answers: Vec<(u16, String)>) -> (SocketAddr, Receiver<Got>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (tell, got) = channel();
    thread::spawn(move || {
        for (status, body) in answers {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                head.push(line.trim().to_ascii_lowercase());
            }
            let length = head.iter().find_map(|l| l.strip_prefix("content-length: "));
            let mut sent = vec![0; length.map_or(0, |l| l.parse().unwrap())];
            reader.read_exact(&mut sent).unwrap();
            let sent = serde_json::from_slice(&sent).unwrap_or(Value::Null);
            let _ = tell.send((head, sent));
            let mut stream = stream;
            // The client can hang up early.
            let _ = write!(
                stream,
                "HTTP/1.1 {status} x\r\ncontent-length: {}\r\nconnection: close\r\n\
                 location: http://127.0.0.1:1/\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (address, got)
}

fn agent() -> Agent {
    Agent::config_builder().proxy(None).build().new_agent()
}

fn table(agent: Agent, address: SocketAddr) -> HttpTable {
    HttpTable::new(agent, format!("http://{address}/orders?key=hunter2"))
        .column(Id::new("name"), Kind::Text)
        .column(Id::new("paid"), Kind::Boolean)
        .column(Id::new("pieces"), Kind::Integer)
        .column(Id::new("price"), Kind::Decimal)
        .column(Id::new("weight"), Kind::Float)
        .column(Id::new("due"), Kind::Date)
        .column(Id::new("seen"), Kind::Instant)
}

fn ask(query: Query) -> BlockRequest {
    BlockRequest {
        request_id: RequestId(1),
        first: 100,
        count: 50,
        query,
    }
}

fn dec(text: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(text).unwrap())
}

fn text(text: &str) -> CellValue {
    CellValue::Text(text.into())
}

fn answer_of(body: &str) -> Result<rune_kit_extended::model::grid::Block, HttpError> {
    let (address, _got) = service(vec![(200, body.into())]);
    table(agent(), address).read(&ask(Query::default()))
}

#[test]
fn had020_a_block_keeps_every_kind() {
    let body = json!({"rows": [
        {"id": "7", "values": ["Birnen", true, 3, "10.50", 0.25, "2026-02-28", "2026-03-01T11:00:00+01:00"]},
        {"id": "8", "values": [null, null, null, 4, 2, null, null]},
    ], "total": 102});
    let block = answer_of(&body.to_string()).unwrap();
    let float = |v: f64| CellValue::Float(Finite::new(v).unwrap());
    assert_eq!(block.total, Some(102));
    assert_eq!(
        block.rows[0].values,
        [
            text("Birnen"),
            CellValue::Boolean(true),
            CellValue::Integer(3),
            dec("10.50"),
            float(0.25),
            CellValue::Date(Date::new(2026, 2, 28).unwrap()),
            CellValue::Instant(Instant::parse("2026-03-01T10:00:00Z").unwrap()),
        ]
    );
    assert_eq!(block.rows[1].values[3], dec("4"));
    assert_eq!(block.rows[1].values[4], float(2.0));
    assert_eq!(answer_of(r#"{"rows": []}"#).unwrap().total, None);
}

#[test]
fn had021_the_service_gets_the_whole_question() {
    let filter = |column: &str, filter| FilterSpec {
        column: Id::new(column),
        filter,
    };
    let query = Query {
        sort: vec![SortSpec {
            column: Id::new("price"),
            descending: true,
        }],
        filters: vec![
            filter("name", Filter::Contains("\"}'; --".into())),
            filter(
                "name",
                Filter::Is(vec![text("a"), CellValue::Missing, dec("1")]),
            ),
            filter("name", Filter::NotContains("x".into())),
            filter(
                "name",
                Filter::IsNot(vec![text("a"), CellValue::Missing, dec("1")]),
            ),
            filter("price", Filter::AtLeast(dec("10.50"))),
            filter("pieces", Filter::AtMost(dec("2.5"))),
            filter("pieces", Filter::AtMost(text("x"))),
            filter("due", Filter::Missing),
            filter("due", Filter::Present),
        ],
        condition: ConditionGroup::any([
            Condition::Test(filter("name", Filter::Contains("a".into()))),
            Condition::Group(ConditionGroup::default()),
            Condition::Group(ConditionGroup::all([Condition::Test(filter(
                "due",
                Filter::Missing,
            ))])),
        ]),
        search: "bi".into(),
    };
    let (address, got) = service(vec![(200, r#"{"rows": []}"#.into())]);
    table(agent(), address).read(&ask(query)).unwrap();
    let (head, body) = got.recv().unwrap();
    assert_eq!(head[0], "post /orders?key=hunter2 http/1.1");
    assert!(head.contains(&"content-type: application/json".into()));
    assert_eq!(
        body,
        json!({"version": 1, "read": {
            "columns": ["name", "paid", "pieces", "price", "weight", "due", "seen"],
            "first": 100, "count": 50,
            "sort": [{"column": "price", "descending": true}],
            "filters": [
                {"column": "name", "contains": "\"}'; --"},
                {"column": "name", "is": ["a", null]},
                {"column": "name", "not_contains": "x"},
                {"column": "name", "is_not": ["a", null]},
                {"column": "price", "at_least": "10.50"},
                {"column": "pieces", "at_most": "2.5"},
                {"column": "pieces", "is": []},
                {"column": "due", "missing": true},
                {"column": "due", "present": true},
            ],
            "condition": {"any": [
                {"column": "name", "contains": "a"},
                {"all": [{"column": "due", "missing": true}]},
            ]},
            "search": "bi",
        }})
    );
}

#[test]
fn had022_wrong_answers_are_refused() {
    let row = |values: &str| format!(r#"{{"rows": [{{"id": "1", "values": {values}}}]}}"#);
    let deep = "[".repeat(100_000);
    for (body, code) in [
        ("", "invalid_answer"),
        ("<html>", "invalid_answer"),
        ("{}", "invalid_answer"),
        (deep.as_str(), "invalid_answer"),
        (&row("[1]"), "invalid_answer"),
        (
            &row(r#"[5, null, null, null, null, null, null]"#),
            "invalid_cell",
        ),
        (
            &row(r#"["a", null, 1.5, null, null, null, null]"#),
            "invalid_cell",
        ),
        (
            &row(r#"["a", null, 99999999999999999999, null, null, null, null]"#),
            "invalid_cell",
        ),
        (
            &row(r#"["a", null, null, null, null, "2026-02-30", null]"#),
            "invalid_cell",
        ),
    ] {
        assert_eq!(answer_of(body).unwrap_err().code(), code, "{body:.80}");
    }
    let nulls = r#"{"id": "1", "values": [null, null, null, null, null, null, null]}"#;
    let many = format!(r#"{{"rows": [{}]}}"#, vec![nulls; 51].join(","));
    assert_eq!(answer_of(&many).unwrap_err().code(), "limit_exceeded");
    let long = " ".repeat(5 * 1024 * 1024);
    assert_eq!(answer_of(&long).unwrap_err().code(), "limit_exceeded");
}

#[test]
fn had023_refused_credentials_stay_secret() {
    let token = "Bearer s3cret";
    let agent = Agent::config_builder()
        .proxy(None)
        .middleware(
            move |mut request: http::Request<SendBody>, next: MiddlewareNext| {
                let value = token.parse().unwrap();
                request.headers_mut().insert("authorization", value);
                next.handle(request)
            },
        )
        .build()
        .new_agent();
    let (address, got) = service(vec![
        (401, "your token s3cret is wrong".into()),
        (302, String::new()),
        (500, "hunter2".into()),
    ]);
    let table = table(agent, address);
    let mut errors = vec![];
    for code in ["access_denied", "connection", "status"] {
        let error = table.read(&ask(Query::default())).unwrap_err();
        assert_eq!(error.code(), code);
        errors.push(error);
    }
    let (head, _) = got.recv().unwrap();
    assert!(head.contains(&"authorization: bearer s3cret".into()));
    let shown = format!("{errors:?} {table:?} {}", errors[0]);
    assert!(
        !shown.contains("s3cret") && !shown.contains("hunter2"),
        "{shown}"
    );
    assert!(!shown.contains("127.0.0.1"), "{shown}");
}

#[test]
fn had024_a_silent_service_ends_in_time() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let agent = Agent::config_builder()
        .proxy(None)
        .timeout_global(Some(Duration::from_millis(200)))
        .build()
        .new_agent();
    let error = table(agent.clone(), address).read(&ask(Query::default()));
    assert_eq!(error, Err(HttpError::Timeout));
    drop(listener);
    let error = table(agent, address).read(&ask(Query::default()));
    assert_eq!(error, Err(HttpError::Connection));
}

#[test]
fn had025_edits_are_sent_together() {
    let change = |column: &str, before, after| CellChange {
        row: Id::new("7"),
        column: Id::new(column),
        before,
        after,
    };
    let price = change("price", dec("10.50"), dec("11.00"));
    let (address, got) = service(vec![(204, String::new()), (409, String::new())]);
    let table = table(agent(), address);
    table.write(std::slice::from_ref(&price)).unwrap();
    assert_eq!(
        got.recv().unwrap().1,
        json!({"version": 1, "write": [
            {"row": "7", "column": "price", "before": "10.50", "after": "11.00"}
        ]})
    );
    assert_eq!(table.write(&[price]), Err(HttpError::Conflict));
    let wrong = change("pieces", CellValue::Missing, text("four"));
    assert_eq!(table.write(&[wrong]).unwrap_err().code(), "invalid_value");
    let hidden = change("secret", text("a"), text("b"));
    assert_eq!(table.write(&[hidden]).unwrap_err().code(), "unknown_column");
}

#[test]
fn had026_questions_that_no_service_can_answer_are_not_sent() {
    // Nothing listens there; an attempt would be a connection error.
    let table = table(agent(), "127.0.0.1:1".parse().unwrap());
    let read = |filter| {
        let filters = vec![filter];
        let query = Query {
            filters,
            ..Query::default()
        };
        table.read(&ask(query)).unwrap_err().code()
    };
    let spec = |column: &str, filter| FilterSpec {
        column: Id::new(column),
        filter,
    };
    assert_eq!(read(spec("secret", Filter::Present)), "unknown_column");
    let custom = Filter::Custom("odd".into(), std::sync::Arc::new(|_| true));
    assert_eq!(read(spec("name", custom)), "unsupported_filter");
    let many = Filter::IsNot(vec![text("a"); 10_001]);
    assert_eq!(read(spec("name", many)), "limit_exceeded");
}

#[test]
fn had020_the_answer_fills_the_rows_of_the_grid() {
    let row = |i: usize| json!({"id": i.to_string(), "values": [i]});
    let rows: Vec<Value> = (0..3).map(row).collect();
    let body = json!({"rows": rows, "total": 3}).to_string();
    let (address, _got) = service(vec![(200, body)]);
    let table =
        HttpTable::new(agent(), format!("http://{address}/")).column(Id::new("n"), Kind::Integer);
    let mut rows = RemoteRows::new(table.columns(), Capabilities::ALL, RemoteLimits::default());
    let request = rows.need(0, 20).load.remove(0);
    let (id, block) = thread::spawn(move || (request.request_id, table.read(&request)))
        .join()
        .unwrap();
    assert!(rows.answer(id, block.unwrap()).is_ok());
    assert_eq!(rows.len(), 3);
}
