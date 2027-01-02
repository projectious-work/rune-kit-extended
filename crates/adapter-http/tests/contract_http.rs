//! Contract tests of the adapter for HTTP, written from the contracts and the public interface alone
//! (`SDD-035`). The service is a part of the test and listens on this computer only.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::grid::{
    BlockRequest, CellChange, CellValue, Condition, ConditionGroup, Decimal, Filter, FilterSpec,
    Finite, Query, SortSpec,
};
use rune_kit_extended::model::time::{Date, Instant};
use rune_kit_extended_adapter_http::ureq::middleware::MiddlewareNext;
use rune_kit_extended_adapter_http::ureq::{Agent, SendBody, http};
use rune_kit_extended_adapter_http::{
    HttpError, HttpTable, Kind, MOST_BYTES, MOST_VALUES, TIMEOUT,
};
use serde_json::{Value, json};

const COLUMNS: [(&str, Kind); 7] = [
    ("word", Kind::Text),
    ("yes", Kind::Boolean),
    ("whole", Kind::Integer),
    ("exact", Kind::Decimal),
    ("measured", Kind::Float),
    ("day", Kind::Date),
    ("moment", Kind::Instant),
];

struct Asked {
    head: String,
    body: Value,
}

/// A service that gives these answers one after the other and keeps what it was asked.
struct Service {
    address: String,
    thread: JoinHandle<Vec<Asked>>,
}

impl Service {
    #[allow(
        clippy::disallowed_methods,
        reason = "the service of the test answers while the adapter waits"
    )]
    fn new(answers: Vec<(u16, Vec<u8>)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/secret/path", listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let all = answers.into_iter();
            all.map(|(status, body)| answer(&listener, status, &body))
                .collect()
        });
        Self { address, thread }
    }

    fn one(status: u16, body: &str) -> Self {
        Self::new(vec![(status, body.as_bytes().to_vec())])
    }

    fn asked(self) -> Vec<Asked> {
        self.thread.join().unwrap()
    }
}

/// Reads one question and writes one answer.
fn answer(listener: &TcpListener, status: u16, body: &[u8]) -> Asked {
    let (stream, _) = listener.accept().unwrap();
    let mut reader = BufReader::new(stream);
    let mut head = String::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        head.push_str(&line);
    }
    let low = head.to_lowercase();
    let length = low.lines().find_map(|line| {
        let words = line.strip_prefix("content-length:")?;
        words.trim().parse::<usize>().ok()
    });
    let mut question = Vec::new();
    if let Some(length) = length {
        question.resize(length, 0);
        reader.read_exact(&mut question).unwrap();
    } else if low.contains("transfer-encoding: chunked") {
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let length = usize::from_str_radix(line.trim(), 16).unwrap();
            let mut part = vec![0; length + 2];
            reader.read_exact(&mut part).unwrap();
            if length == 0 {
                break;
            }
            question.extend(&part[..length]);
        }
    }
    let mut stream = reader.into_inner();
    let start = format!(
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
         connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(start.as_bytes()).unwrap();
    // The adapter may stop reading an answer that is too long.
    let _ = stream.write_all(body);
    Asked {
        head,
        body: serde_json::from_slice(&question).expect("the question is JSON"),
    }
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn text(words: &str) -> CellValue {
    CellValue::Text(words.to_owned())
}

fn exact(number: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(number).unwrap())
}

fn day(words: &str) -> CellValue {
    CellValue::Date(Date::parse(words).unwrap())
}

fn moment(words: &str) -> CellValue {
    CellValue::Instant(Instant::parse(words).unwrap())
}

fn table_with(agent: Agent, address: &str) -> HttpTable {
    let table = HttpTable::new(agent, address);
    COLUMNS
        .into_iter()
        .fold(table, |table, (name, kind)| table.column(id(name), kind))
}

fn table(address: &str) -> HttpTable {
    table_with(Agent::new_with_defaults(), address)
}

fn nothing_asked() -> Query {
    Query {
        sort: Vec::new(),
        filters: Vec::new(),
        condition: ConditionGroup::all([]),
        search: String::new(),
    }
}

fn request(query: Query) -> BlockRequest {
    BlockRequest {
        request_id: RequestId(1),
        first: 20,
        count: 10,
        query,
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

const NO_ROWS: &str = r#"{"rows": [], "total": 0}"#;

/// What the adapter makes of this answer.
fn read(answer: &str) -> Result<rune_kit_extended::model::grid::Block, HttpError> {
    let service = Service::one(200, answer);
    let block = table(&service.address).read(&request(nothing_asked()));
    assert_eq!(service.asked().len(), 1);
    block
}

/// `HAD-020`, HJ2.1: each value is read by the kind that the host names; numbers keep every digit.
#[test]
fn had020_rows_are_read_by_their_kinds() {
    let block = read(
        r#"{"rows": [
            {"id": "r1", "values": ["Ärger", true, 9007199254740993, "12345678901234567890.10",
                1.5, "2026-03-01", "2026-03-01T12:00:00+02:00"]},
            {"id": "r2", "values": [null, null, null, null, null, null, null]}
        ], "total": 42}"#,
    )
    .unwrap();
    assert_eq!(block.total, Some(42));
    let ids: Vec<&str> = block.rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["r1", "r2"]);
    let wanted = [
        text("Ärger"),
        CellValue::Boolean(true),
        CellValue::Integer(9_007_199_254_740_993),
        exact("12345678901234567890.10"),
        CellValue::Float(Finite::new(1.5).unwrap()),
        day("2026-03-01"),
        moment("2026-03-01T10:00:00Z"),
    ];
    assert_eq!(block.rows[0].values, wanted);
    assert!(block.rows[1].values.iter().all(CellValue::is_missing));

    // The number of all rows may be left out.
    let block = read(r#"{"rows": []}"#).unwrap();
    assert!(block.rows.is_empty() && block.total.is_none());
    let table = table("http://127.0.0.1/");
    assert_eq!(table.columns(), COLUMNS.map(|(name, _)| id(name)));
}

/// `HAD-021`: a question without wishes.
#[test]
fn had021_a_plain_question_has_the_form_of_the_contract() {
    let service = Service::one(200, NO_ROWS);
    table(&service.address)
        .read(&request(nothing_asked()))
        .unwrap();
    let asked = service.asked().remove(0);
    let first = asked.head.lines().next().unwrap();
    assert!(first.starts_with("POST /secret/path "), "{first}");
    let head = asked.head.to_lowercase();
    assert!(head.contains("content-type: application/json"), "{head}");
    let wanted = json!({ "version": 1, "read": {
        "columns": ["word", "yes", "whole", "exact", "measured", "day", "moment"],
        "first": 20, "count": 10, "sort": [], "filters": [], "search": ""
    }});
    assert_eq!(asked.body, wanted);
}

/// `HAD-021`, HJ2.1: a question with everything: sorting, each kind of test, a nested condition and
/// a search.
#[test]
fn had021_a_full_question_has_the_form_of_the_contract() {
    let test = |column: &str, filter| Condition::Test(spec(column, filter));
    let query = Query {
        sort: vec![
            SortSpec {
                column: id("day"),
                descending: true,
            },
            SortSpec {
                column: id("word"),
                descending: false,
            },
        ],
        filters: vec![
            spec("word", Filter::Is(vec![text("a"), text("b")])),
            spec(
                "whole",
                Filter::IsNot(vec![CellValue::Integer(9_007_199_254_740_993)]),
            ),
            spec("word", Filter::Contains("x\"y".to_owned())),
            spec("word", Filter::NotContains("z".to_owned())),
            spec("exact", Filter::AtLeast(exact("12.5"))),
            spec("day", Filter::AtMost(day("2026-03-01"))),
            spec("yes", Filter::Missing),
            spec("measured", Filter::Present),
        ],
        condition: ConditionGroup::any([
            test("yes", Filter::Is(vec![CellValue::Boolean(false)])),
            Condition::Group(ConditionGroup::all([
                test(
                    "measured",
                    Filter::AtLeast(CellValue::Float(Finite::new(0.5).unwrap())),
                ),
                test("word", Filter::Present),
            ])),
        ]),
        search: "Köln".to_owned(),
    };
    let service = Service::one(200, NO_ROWS);
    table(&service.address).read(&request(query)).unwrap();
    let wanted = json!({ "version": 1, "read": {
        "columns": ["word", "yes", "whole", "exact", "measured", "day", "moment"],
        "first": 20, "count": 10,
        "sort": [{ "column": "day", "descending": true }, { "column": "word", "descending": false }],
        "filters": [
            { "column": "word", "is": ["a", "b"] },
            { "column": "whole", "is_not": [9_007_199_254_740_993_i64] },
            { "column": "word", "contains": "x\"y" },
            { "column": "word", "not_contains": "z" },
            { "column": "exact", "at_least": "12.5" },
            { "column": "day", "at_most": "2026-03-01" },
            { "column": "yes", "missing": true },
            { "column": "measured", "present": true }
        ],
        "condition": { "any": [
            { "column": "yes", "is": [false] },
            { "all": [
                { "column": "measured", "at_least": 0.5 },
                { "column": "word", "present": true }
            ] }
        ] },
        "search": "Köln"
    }});
    assert_eq!(service.asked()[0].body, wanted);
}

/// `HAD-021`: an instant is a string in the form of RFC 3339.
#[test]
fn had021_an_instant_is_a_string() {
    let when = "2026-03-01T10:00:00.250Z";
    let service = Service::one(200, NO_ROWS);
    table(&service.address)
        .read(&request(filtered("moment", Filter::AtLeast(moment(when)))))
        .unwrap();
    let asked = service.asked().remove(0);
    let sent = asked.body["read"]["filters"][0]["at_least"]
        .as_str()
        .unwrap();
    assert!(sent.contains('T'), "{sent}");
    assert_eq!(Instant::parse(sent), Instant::parse(when));
}

/// `HAD-022`, HJ2.2: an answer of another form gives an error and no rows.
#[test]
fn had022_an_answer_of_another_form_is_refused() {
    let row = r#"{"id": "r", "values": ["a", true, 1, "1", 1.0, "2026-03-01"]}"#;
    for wrong in [
        "",
        "nonsense",
        "<html>no</html>",
        "[]",
        "{}",
        r#"{"rows": 3}"#,
        r#"{"rows": [3]}"#,
        r#"{"rows": [{"id": "r"}]}"#,
        r#"{"rows": [{"id": 7, "values": [null, null, null, null, null, null, null]}]}"#,
        r#"{"rows": [], "total": "many"}"#,
        r#"{"rows": [], "total": -1}"#,
        r#"{"rows": []"#,
        // One value too few.
        &format!(r#"{{"rows": [{row}]}}"#),
    ] {
        let error = read(wrong).unwrap_err();
        assert_eq!(error.code(), "invalid_answer", "{wrong}");
    }
}

/// `HAD-022`: as many rows as asked for are taken, one more is refused.
#[test]
fn had022_more_rows_than_asked_for_are_refused() {
    let rows = |count: usize| {
        let row = |at| json!({ "id": format!("r{at}"), "values": vec![Value::Null; 7] });
        json!({ "rows": (0..count).map(row).collect::<Vec<Value>>() }).to_string()
    };
    assert_eq!(read(&rows(10)).unwrap().rows.len(), 10);
    assert!(read(&rows(11)).is_err());
}

/// `HAD-022`: a value that does not fit its column is refused, with the column.
#[test]
fn had022_a_value_has_to_fit_its_column() {
    let wrong: [(usize, Value); 15] = [
        (0, json!(5)),
        (0, json!(true)),
        (1, json!("true")),
        (1, json!(1)),
        (2, json!(1.5)),
        (2, json!("3")),
        (2, json!(9_223_372_036_854_775_808_u64)),
        (3, json!("abc")),
        (3, json!(true)),
        (4, json!("1.5")),
        (5, json!("2026-02-30")),
        (5, json!(20_260_301)),
        (6, json!("yesterday")),
        (6, json!("2026-03-01")),
        (6, json!([])),
    ];
    for (at, value) in wrong {
        let good = vec![Value::Null; 7];
        let mut bad = good.clone();
        bad[at] = value.clone();
        let answer = json!({ "rows": [
            { "id": "r0", "values": good }, { "id": "r1", "values": bad }
        ]});
        let error = read(&answer.to_string()).unwrap_err();
        assert_eq!(error.code(), "invalid_cell", "{at}: {value}");
        let HttpError::Cell { row, column } = error else {
            panic!("the error names the cell");
        };
        assert_eq!((row, column), (1, id(COLUMNS[at].0)));
    }
}

/// `HAD-022`: an answer may have exactly as many bytes as the limit, the one of the host and the one
/// of 4 MiB without a wish.
#[test]
fn had022_the_bytes_of_an_answer_are_bounded() {
    assert_eq!(MOST_BYTES, 4_194_304);
    let padded = |bytes: usize| format!("{NO_ROWS:<bytes$}").into_bytes();
    let ask = |bytes: usize, limit: Option<u64>| {
        let service = Service::new(vec![(200, padded(bytes))]);
        let table = table(&service.address);
        let table = match limit {
            Some(limit) => table.most_bytes(limit),
            None => table,
        };
        let block = table.read(&request(nothing_asked()));
        drop(service.asked());
        block.map(|block| block.rows.len())
    };
    assert_eq!(ask(1_000, Some(1_000)).unwrap(), 0);
    assert_eq!(
        ask(1_001, Some(1_000)).unwrap_err().code(),
        "limit_exceeded"
    );
    assert_eq!(ask(4_194_304, None).unwrap(), 0);
    assert_eq!(ask(4_194_305, None).unwrap_err().code(), "limit_exceeded");
}

/// A client of the host that adds a token to every request.
fn with_token() -> Agent {
    let add = |mut request: http::Request<SendBody>, next: MiddlewareNext| {
        let token = http::HeaderValue::from_static("Bearer topsecret");
        request.headers_mut().insert("authorization", token);
        next.handle(request)
    };
    Agent::config_builder().middleware(add).build().new_agent()
}

/// `HAD-023`, HJ2.1: the token of the client reaches the service.
#[test]
fn had023_hj2_the_client_of_the_host_adds_the_token() {
    let service = Service::one(200, NO_ROWS);
    table_with(with_token(), &service.address)
        .read(&request(nothing_asked()))
        .unwrap();
    let head = service.asked().remove(0).head.to_lowercase();
    assert!(head.contains("authorization: bearer topsecret"), "{head}");
}

/// `HAD-023`, HJ2.2: each refusal of the service has its kind, and no error names the address, the
/// token or what the service wrote.
#[test]
fn had023_hj2_errors_hold_no_address_token_or_text() {
    let secrets = ["127.0.0.1", "secret", "Bearer", "stack trace", "http://"];
    let check = |words: String| {
        for secret in secrets {
            assert!(!words.contains(secret), "{secret} in {words}");
        }
    };
    for (status, code) in [
        (401, "access_denied"),
        (403, "access_denied"),
        (409, "conflict"),
        (400, "status"),
        (404, "status"),
        (500, "status"),
        (503, "status"),
    ] {
        let service = Service::one(status, "stack trace of topsecret");
        let table = table_with(with_token(), &service.address);
        check(format!("{table:?}"));
        let error = table.read(&request(nothing_asked())).unwrap_err();
        assert_eq!(error.code(), code, "{status}");
        if code == "status" {
            assert!(matches!(error, HttpError::Status { status: s } if s == status));
        }
        check(format!("{error} {error:?}"));
        drop(service.asked());
    }
    let service = Service::one(200, "stack trace");
    let table = table_with(with_token(), &service.address);
    let error = table.read(&request(nothing_asked())).unwrap_err();
    check(format!("{error} {error:?}"));
    drop(service.asked());
    // Now nobody listens there any more.
    let error = table.read(&request(nothing_asked())).unwrap_err();
    assert_eq!(error.code(), "connection");
    check(format!("{error} {error:?}"));
}

/// `HAD-024`, HJ2.2: a service that stays silent ends with the time that the client of the host
/// names. Without one it is 30 seconds.
#[test]
fn had024_hj2_a_silent_service_ends_with_the_time() {
    assert_eq!(TIMEOUT, Duration::from_secs(30));
    // It takes the connection and never answers.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    let agent = Agent::config_builder()
        .timeout_global(Some(Duration::from_millis(200)))
        .build()
        .new_agent();
    let table = table_with(agent, &address);
    let error = table.read(&request(nothing_asked())).unwrap_err();
    assert_eq!(error.code(), "timeout");
}

fn change(column: &str, before: CellValue, after: CellValue) -> CellChange {
    CellChange {
        row: id("r1"),
        column: id(column),
        before,
        after,
    }
}

/// `HAD-025`: all changes go in one request, in the form of the contract.
#[test]
fn had025_changes_go_in_one_request() {
    let service = Service::one(200, "{}");
    let changes = [
        change("word", text("old"), text("new")),
        change("exact", CellValue::Missing, exact("0.25")),
        change("whole", CellValue::Integer(3), CellValue::Missing),
        change("yes", CellValue::Boolean(true), CellValue::Boolean(false)),
        change("day", day("2026-03-01"), day("2026-03-02")),
    ];
    table(&service.address).write(&changes).unwrap();
    let asked = service.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].head.starts_with("POST "));
    let wanted = json!({ "version": 1, "write": [
        { "row": "r1", "column": "word", "before": "old", "after": "new" },
        { "row": "r1", "column": "exact", "before": null, "after": "0.25" },
        { "row": "r1", "column": "whole", "before": 3, "after": null },
        { "row": "r1", "column": "yes", "before": true, "after": false },
        { "row": "r1", "column": "day", "before": "2026-03-01", "after": "2026-03-02" }
    ]});
    assert_eq!(asked[0].body, wanted);
}

/// `HAD-025`: 409 is a conflict; other answers have their kind here too.
#[test]
fn had025_409_is_a_conflict() {
    for (status, code) in [(409, "conflict"), (403, "access_denied"), (500, "status")] {
        let service = Service::one(status, "");
        let error = table(&service.address)
            .write(&[change("word", text("a"), text("b"))])
            .unwrap_err();
        assert_eq!(error.code(), code);
        drop(service.asked());
    }
    // Every 2xx is done, also one without an answer.
    let service = Service::one(204, "");
    table(&service.address)
        .write(&[change("word", text("a"), text("b"))])
        .unwrap();
    drop(service.asked());
}

/// `HAD-026`: a question that the format cannot hold is not sent: a test of the host's own, a column
/// that it did not name, a value of another kind and more than 10,000 values.
#[test]
fn had026_what_the_format_cannot_hold_is_not_sent() {
    assert_eq!(MOST_VALUES, 10_000);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let table = table(&format!("http://{}/", listener.local_addr().unwrap()));
    let own = Filter::Custom("own".to_owned(), Arc::new(CellValue::is_missing));
    let sort = vec![SortSpec {
        column: id("nowhere"),
        descending: false,
    }];
    let hidden = Condition::Test(spec("word", own.clone()));
    let many = (0..10_001).map(CellValue::Integer).collect();
    for (query, code) in [
        (filtered("word", own), "unsupported_filter"),
        (
            Query {
                condition: ConditionGroup::any([Condition::Group(ConditionGroup::all([hidden]))]),
                ..nothing_asked()
            },
            "unsupported_filter",
        ),
        (filtered("nowhere", Filter::Missing), "unknown_column"),
        (
            Query {
                sort,
                ..nothing_asked()
            },
            "unknown_column",
        ),
        (
            filtered("whole", Filter::AtLeast(text("x"))),
            "invalid_value",
        ),
        (filtered("whole", Filter::Is(many)), "limit_exceeded"),
    ] {
        let error = table.read(&request(query)).unwrap_err();
        assert_eq!(error.code(), code, "{error:?}");
    }
    let wrong = [
        change("nowhere", text("a"), text("b")),
        change("whole", CellValue::Integer(1), text("b")),
    ];
    for (change, code) in wrong.into_iter().zip(["unknown_column", "invalid_value"]) {
        assert_eq!(table.write(&[change]).unwrap_err().code(), code);
    }
    let called = listener.accept().map(|_| ());
    assert!(called.is_err(), "nobody called the service");
}

/// `HAD-026`: 10,000 values are still sent.
#[test]
fn had026_as_many_values_as_allowed_are_sent() {
    let service = Service::one(200, NO_ROWS);
    let many = (0..10_000).map(CellValue::Integer).collect();
    table(&service.address)
        .read(&request(filtered("whole", Filter::Is(many))))
        .unwrap();
    let asked = service.asked().remove(0);
    let sent = asked.body["read"]["filters"][0]["is"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(sent, 10_000);
}
