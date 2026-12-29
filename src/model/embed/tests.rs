use super::{BlockError, BlockFault, ChartBlock, EmbedLimits, PlanBlock, json};

const CHART: &str = r#"{"schema":"rune-kit-extended/chart","version":1,"title":"Sales \u00e4 \ud83d\ude00",
"x":{"kind":"categories","categories":["a","b"]},"y":{"title":"EUR","kind":"linear"},
"series":[{"id":"n","title":"North","mark":"line","values":[1.5,null]}]}"#;

const PLAN: &str = r#"{"schema":"rune-kit-extended/plan","version":1,"title":"Plan","tasks":[
{"id":"g","title":"All","group":true},
{"id":"a","title":"A","parent":"g","start":"2026-01-05","end":"2026-01-09","progress":0.5},
{"id":"m","title":"Done","parent":"g","milestone":"2026-01-12"}],
"dependencies":[{"id":"d","from":"a","to":"m","kind":"finish_start","lag_days":1}]}"#;

fn chart(source: &str) -> Result<ChartBlock, BlockError> {
    ChartBlock::read(source, &EmbedLimits::default())
}

fn fault(source: &str) -> (BlockFault, String) {
    let error = chart(source).err().unwrap();
    (error.fault, error.path)
}

#[test]
fn dbl002_reads_a_chart_and_a_plan() {
    let read = chart(CHART).unwrap();
    assert_eq!(read.title, "Sales ä 😀");
    assert_eq!(read.spec.all_series()[0].samples.len(), 2);
    let plan = PlanBlock::read(PLAN, &EmbedLimits::default()).unwrap();
    assert_eq!(plan.plan.tasks().len(), 3);
    let time = CHART
        .replace(
            r#"{"kind":"categories","categories":["a","b"]}"#,
            r#"{"kind":"time"}"#,
        )
        .replace("\"values\":[1.5,null]", "\"points\":[[\"2026-01-01\",2]]");
    let read = chart(&time).unwrap();
    assert_eq!(read.spec.all_series()[0].samples[0].x, 1_767_225_600_000.0);
}

#[test]
fn dbl002_refuses_what_the_schema_does_not_have() {
    use BlockFault::*;
    let cases = [
        (
            "\"title\":\"North\"",
            "\"title\":\"North\",\"url\":\"x\"",
            UnknownField,
            "series[0]",
        ),
        ("\"title\":\"North\",", "", MissingField, "series[0].title"),
        (
            "\"title\":\"North\"",
            "\"title\":7",
            WrongKind,
            "series[0].title",
        ),
        (
            "\"mark\":\"line\"",
            "\"mark\":\"pie\"",
            BadValue,
            "series[0].mark",
        ),
        ("[1.5,null]", "[1.5]", BadValue, "series[0].values"),
        ("[1.5,null]", "[1e999,0]", BadValue, ""),
        (
            "\"version\":1",
            "\"version\":2",
            UnsupportedVersion,
            "version",
        ),
        ("/chart\"", "/plan\"", OtherSchema, "schema"),
        (
            "\"version\":1",
            "\"version\":1,\"version\":1",
            RepeatedField,
            "",
        ),
        (
            "{\"title\":\"EUR\",\"kind\":\"linear\"}",
            "{\"kind\":\"categories\"}",
            BadValue,
            "y.kind",
        ),
    ];
    for (from, to, expected, path) in cases {
        assert_eq!(
            fault(&CHART.replace(from, to)),
            (expected, path.into()),
            "{to}"
        );
    }
    let twice = CHART.replace(
        "]}]}",
        "]},{\"id\":\"n\",\"title\":\"t\",\"mark\":\"line\",\"values\":[1,2]}]}",
    );
    assert_eq!(fault(&twice).0, BadValue);
}

#[test]
fn dbl002_refuses_text_that_is_not_strict_json_and_never_panics() {
    for source in [
        "",
        "{",
        "}",
        "[1,]",
        "{\"a\":1,}",
        "01",
        "1.",
        ".5",
        "+1",
        "-",
        "1e",
        "nul",
        "NaN",
        "\"\u{1}\"",
        "\"\\x\"",
        "\"\\u12\"",
        "\"\\u+123\"",
        "\"\\ud800\"",
        "\"\\ud800\\u0041\"",
        "\"é",
        "{\"a\" 1}",
        "{a:1}",
        "// no\n{}",
        "{} {}",
        "\u{feff}{}",
        "'a'",
    ] {
        assert!(chart(source).is_err(), "{source:?}");
    }
    // Every cut and every changed byte of a good block is answered, not panicked on.
    for at in 0..CHART.len() {
        if CHART.is_char_boundary(at) {
            let _ = chart(&CHART[..at]);
            for c in ["{", "\"", "\\", "9", "é"] {
                let _ = chart(&format!("{}{c}{}", &CHART[..at], &CHART[at..]));
            }
        }
    }
}

#[test]
fn dbl003_keeps_the_limits() {
    let limit = |source: &str, limits: EmbedLimits| {
        let error = ChartBlock::read(source, &limits).err().unwrap();
        assert_eq!(error.code(), "limit_exceeded");
        error.fault
    };
    let all = EmbedLimits::default();
    let small = EmbedLimits {
        embed_bytes: 10,
        ..all
    };
    assert_eq!(limit(CHART, small), BlockFault::Limit("embed_bytes"));
    let few = EmbedLimits {
        embed_items: 5,
        ..all
    };
    assert_eq!(limit(CHART, few), BlockFault::Limit("embed_items"));
    let deep = "[".repeat(100_000);
    assert_eq!(limit(&deep, all), BlockFault::Limit("embed_depth"));
    let slow = CHART.replace(
        "\"title\":\"North\"",
        &format!("\"title\":\"{}\"", r"\u202e".repeat(40_000)),
    );
    assert_eq!(limit(&slow, all), BlockFault::Limit("paragraph_effort"));
    let long = PLAN.replace("2026-01-12", "9999-01-01");
    let error = PlanBlock::read(&long, &all).err().unwrap();
    assert_eq!(error.fault, BlockFault::Limit("plan_days"));
    assert!(json::read("[[1]]", all).is_ok());
}

#[test]
fn dbl004_an_error_holds_no_text_of_the_block() {
    let secret = CHART.replace("\"title\":\"North\"", "\"title\":\"North\",\"hunter2\":1");
    let error = chart(&secret).err().unwrap();
    assert!(
        !format!("{error:?} {error}").contains("hunter2"),
        "{error:?}"
    );
    for broken in [
        PLAN.replace("\"to\":\"m\"", "\"to\":\"hunter2\""),
        PLAN.replace("\"end\":\"2026-01-09\"", "\"end\":\"2025-01-09\""),
    ] {
        let error = PlanBlock::read(&broken, &EmbedLimits::default())
            .err()
            .unwrap();
        assert!(!format!("{error:?}").contains("hunter2"));
        assert_eq!(error.code(), "invalid_block");
    }
}
