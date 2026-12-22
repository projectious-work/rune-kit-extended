//! Acceptance tests of `gallery-application` v1: recordings, through the items of
//! `recording.item`, which `test_entry` re-exports. All figures are worked by hand.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | GAL-033 (lines, order, `null`) | `gal033_*` |
//! | GAL-034 (summary) | `gal034_*` |
//! | GAL-037 (limits) | `gal037_*` |
//! | GAL-040 (lines and summary from frames and events) | every test here |
//! | GAL-041 (redaction) | `gal041_*` |
//!
//! GAL-031, GAL-032, GAL-035, GAL-036, GAL-038 and GAL-039: see `acceptance_gallery.rs` and the
//! report of the test track.

#![cfg(all(
    feature = "charts-core",
    feature = "planning",
    feature = "data-grid",
    feature = "document-view",
    feature = "diagrams",
    feature = "embeds",
    feature = "export",
    feature = "stories",
    feature = "workbench"
))]
#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

#[allow(dead_code)]
#[path = "../examples/gallery/app.rs"]
mod app;

use app::{Frame, Outcome, Reason, Recorder, redact};
use serde_json::{Map, Value, json};

const START_FIELDS: [&str; 16] = [
    "format",
    "started_at",
    "crate_version",
    "rune_rev",
    "profile",
    "standard_test",
    "platform",
    "system",
    "host",
    "processors",
    "drawing",
    "adapter",
    "driver",
    "window",
    "scale",
    "start_ms",
];
const FRAME_FIELDS: [&str; 11] = [
    "seq",
    "outcome",
    "skipped",
    "gap_ms",
    "update_ms",
    "encode_ms",
    "input_ms",
    "refresh_hz",
    "draw_calls",
    "passes",
    "t",
];
const PER_PAGE: [&str; 11] = [
    "seconds",
    "drawn",
    "skipped",
    "work_p50_ms",
    "work_p95_ms",
    "work_p99_ms",
    "gap_p50_ms",
    "gap_p95_ms",
    "gap_p99_ms",
    "slow",
    "fps",
];

// --- helpers ---

fn frame(t: f64, seq: u64, gap_ms: Option<f64>, update_ms: f64, encode_ms: f64) -> Frame {
    Frame {
        t,
        seq,
        outcome: Outcome::Drawn,
        gap_ms,
        update_ms: Some(update_ms),
        encode_ms: Some(encode_ms),
        input_ms: None,
        refresh_hz: None,
        skipped: None,
        draw_calls: None,
        passes: None,
    }
}

fn lines(recorder: &Recorder) -> Vec<Value> {
    let text = recorder.text();
    text.lines()
        .map(|l| {
            let value: Value = serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}"));
            assert!(value.is_object() && value["type"].is_string(), "{l}");
            assert!(value["t"].is_number(), "{l}");
            value
        })
        .collect()
}

fn of_type(recorder: &Recorder, kind: &str) -> Vec<Value> {
    lines(recorder)
        .into_iter()
        .filter(|l| l["type"] == kind)
        .collect()
}

/// Every listed key is present in the line.
fn assert_keys(line: &Value, keys: &[&str]) {
    let map = line.as_object().expect("object");
    for key in keys {
        assert!(map.contains_key(*key), "no key {key} in {line}");
    }
}

fn page(recorder: &mut Recorder, t: f64, id: &str) {
    recorder.event(t, "page", json!({ "page": id }));
}

fn step(recorder: &mut Recorder, t: f64, id: &str) {
    recorder.event(t, "step", json!({ "step": id }));
}

/// The summary of the end line.
fn summary(recorder: &Recorder) -> Value {
    let end = of_type(recorder, "end");
    assert_eq!(end.len(), 1, "one end line");
    assert_eq!(lines(recorder).last(), end.first(), "the end line is last");
    end[0]["summary"].clone()
}

fn number(value: &Value, expected: f64) {
    let got = value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is no number"));
    assert!((got - expected).abs() < 1e-6, "{got}, expected {expected}");
}

struct Row {
    seconds: f64,
    drawn: u64,
    skipped: u64,
    work: [Option<f64>; 3],
    gap: [Option<f64>; 3],
    slow: u64,
    fps: Option<f64>,
}

fn assert_row(row: &Value, expected: &Row) {
    assert_keys(row, &PER_PAGE);
    let optional = |key: &str, value: Option<f64>| match value {
        Some(v) => number(&row[key], v),
        None => assert!(row[key].is_null(), "{key} in {row}"),
    };
    number(&row["seconds"], expected.seconds);
    assert_eq!(row["drawn"], expected.drawn, "{row}");
    assert_eq!(row["skipped"], expected.skipped, "{row}");
    assert_eq!(row["slow"], expected.slow, "{row}");
    for (i, p) in ["p50", "p95", "p99"].into_iter().enumerate() {
        optional(&format!("work_{p}_ms"), expected.work[i]);
        optional(&format!("gap_{p}_ms"), expected.gap[i]);
    }
    optional("fps", expected.fps);
}

// --- GAL-033: lines ---

#[test]
fn gal033_the_start_line_has_every_field_with_null_where_unknown() {
    let recorder = Recorder::new(true, Some("Mac15; M2".to_owned()));
    let start = &lines(&recorder)[0];
    assert_eq!(start["type"], "start");
    assert_keys(start, &START_FIELDS);
    assert_eq!(start["format"], 1);
    assert_eq!(start["standard_test"], true);
    assert_eq!(start["host"], "Mac15; M2");
    for key in [
        "system",
        "processors",
        "adapter",
        "driver",
        "window",
        "scale",
        "start_ms",
    ] {
        assert!(start[key].is_null(), "{key}: {start}");
    }
    let without = Recorder::new(false, None);
    assert!(lines(&without)[0]["host"].is_null());
    assert_eq!(lines(&without)[0]["standard_test"], false);
    assert!(!without.ended());
}

#[test]
fn gal033_start_fills_fields_of_the_start_line() {
    let mut recorder = Recorder::new(false, None);
    let mut values = Map::new();
    values.insert("crate_version".to_owned(), json!("9.8.7"));
    values.insert("processors".to_owned(), json!(8));
    recorder.start(values);
    let all = lines(&recorder);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["crate_version"], "9.8.7");
    assert_eq!(all[0]["processors"], 8);
    assert!(all[0]["driver"].is_null());
}

#[test]
fn gal033_lines_follow_in_order_with_rounded_values() {
    let mut recorder = Recorder::new(false, None);
    page(&mut recorder, 0.0, "plot");
    let mut skipped = frame(0.123_456, 1, None, 1.234_56, 2.0);
    skipped.outcome = Outcome::Skipped;
    skipped.skipped = Some("occluded".to_owned());
    recorder.frame(skipped);
    recorder.gpu_time(0.2, 1, 3.456_78);
    recorder.sample(1.0, Some(0.5), Some(120.0), Some(130.0));
    recorder.sample(2.0, None, None, None);
    let mut unchanged = frame(2.5, 2, Some(16.666_66), 0.5, 0.25);
    unchanged.outcome = Outcome::Unchanged;
    recorder.frame(unchanged);

    let all = lines(&recorder);
    let kinds: Vec<_> = all
        .iter()
        .map(|l| l["type"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(
        kinds,
        [
            "start", "event", "frame", "gpu-time", "sample", "sample", "frame"
        ]
    );
    assert_eq!(all[1]["name"], "page");
    assert_eq!(all[1]["data"], json!({ "page": "plot" }));
    assert_keys(&all[2], &FRAME_FIELDS);
    number(&all[2]["t"], 0.1235);
    number(&all[2]["update_ms"], 1.235);
    assert_eq!(all[2]["outcome"], "skipped");
    assert_eq!(all[2]["skipped"], "occluded");
    for key in ["gap_ms", "input_ms", "refresh_hz", "draw_calls", "passes"] {
        assert!(all[2][key].is_null(), "{key}");
    }
    assert_eq!(all[3]["seq"], 1);
    number(&all[3]["gpu_ms"], 3.457);
    number(&all[4]["cpu_s"], 0.5);
    number(&all[4]["memory_mb"], 120.0);
    number(&all[4]["memory_peak_mb"], 130.0);
    for key in ["cpu_s", "memory_mb", "memory_peak_mb"] {
        assert!(all[5][key].is_null(), "{key}");
    }
    assert_eq!(all[6]["outcome"], "unchanged");
    number(&all[6]["gap_ms"], 16.667);
}

#[test]
fn gal033_end_names_the_reason_and_nothing_follows() {
    let reasons = [
        (Reason::Stopped, "stopped"),
        (Reason::Closed, "closed"),
        (Reason::TestComplete, "test-complete"),
        (Reason::Limit, "limit"),
    ];
    for (reason, name) in reasons {
        let mut recorder = Recorder::new(false, None);
        recorder.end(1.0, reason);
        assert!(recorder.ended());
        let text = recorder.text();
        assert_eq!(
            lines(&recorder).last().map(|l| l["reason"].clone()),
            Some(json!(name))
        );
        recorder.frame(frame(2.0, 1, None, 1.0, 1.0));
        page(&mut recorder, 3.0, "video");
        assert_eq!(
            recorder.text(),
            text,
            "frame and event after the end do nothing"
        );
    }
}

// --- GAL-034: the summary ---

/// 100 drawn frames on two pages, one gap of 300 ms and one skipped frame (journey J4 step 8).
fn two_pages() -> Recorder {
    let mut recorder = Recorder::new(false, None);
    page(&mut recorder, 0.0, "overview");
    // Gaps: 1000 (first after the event), 1 to 48, then 300 (a rest). Work 1.0 + 0.1 i.
    for i in 0..50_u32 {
        let gap = match i {
            0 => 1000.0,
            49 => 300.0,
            _ => f64::from(i),
        };
        let t = 0.05 * f64::from(i + 1);
        recorder.frame(frame(t, u64::from(i), Some(gap), 0.1 * f64::from(i), 1.0));
    }
    page(&mut recorder, 5.0, "plot");
    let mut skipped = frame(5.01, 50, None, 90.0, 90.0);
    skipped.outcome = Outcome::Skipped;
    recorder.frame(skipped);
    // Gaps: the first is left out, then 44 of 16 and 5 of 40. One frame has no update time.
    for i in 0..50_u32 {
        let gap = if i >= 45 { 40.0 } else { 16.0 };
        let mut drawn = frame(
            5.02 + 0.05 * f64::from(i),
            u64::from(51 + i),
            Some(gap),
            2.0,
            3.0,
        );
        if i == 10 {
            drawn.update_ms = None;
        }
        recorder.frame(drawn);
    }
    let mut unchanged = frame(7.9, 101, Some(90.0), 90.0, 90.0);
    unchanged.outcome = Outcome::Unchanged;
    recorder.frame(unchanged);
    recorder.end(8.0, Reason::Stopped);
    recorder
}

#[test]
fn gal034_per_page_counts_percentiles_slow_and_fps() {
    let summary = summary(&two_pages());
    assert_keys(
        &summary,
        &["pages", "steps", "cpu_percent", "memory_peak_mb", "errors"],
    );
    assert_eq!(summary["steps"], json!([]), "no standard test");
    let pages = summary["pages"].as_array().expect("pages");
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0]["page"], "overview");
    // 48 gaps 1..48: ranks 24, 46, 48; 23 above 25; 1000 * 48 / 1176 = 40.8.
    // 50 work values 1.0..5.9: ranks 25, 48, 50.
    let overview = Row {
        seconds: 5.0,
        drawn: 50,
        skipped: 0,
        work: [Some(3.4), Some(5.7), Some(5.9)],
        gap: [Some(24.0), Some(46.0), Some(48.0)],
        slow: 23,
        fps: Some(40.8),
    };
    assert_row(&pages[0], &overview);
    assert_eq!(pages[1]["page"], "plot");
    // 49 gaps: 44 * 16 + 5 * 40 = 904; ranks 25, 47, 49; 1000 * 49 / 904 = 54.2.
    let plot = Row {
        seconds: 3.0,
        drawn: 50,
        skipped: 1,
        work: [Some(5.0), Some(5.0), Some(5.0)],
        gap: [Some(16.0), Some(40.0), Some(40.0)],
        slow: 5,
        fps: Some(54.2),
    };
    assert_row(&pages[1], &plot);
    assert!(summary["cpu_percent"].is_null() && summary["memory_peak_mb"].is_null());
    assert_eq!(summary["errors"], 0);
}

#[test]
fn gal034_limits_of_rest_and_slow_and_empty_percentiles() {
    let mut recorder = Recorder::new(false, None);
    page(&mut recorder, 0.0, "patterns");
    // 250 is not above 250 and counts; 25 is not above 25; 250.001 is a rest.
    for (i, gap) in [1.0, 250.0, 25.0, 250.001].into_iter().enumerate() {
        recorder.frame(frame(0.1, i as u64, Some(gap), 1.0, 1.0));
    }
    page(&mut recorder, 1.0, "charts");
    recorder.frame(frame(1.1, 9, Some(16.0), 1.0, 1.0));
    recorder.end(1.5, Reason::Stopped);
    let summary = summary(&recorder);
    let first = Row {
        seconds: 1.0,
        drawn: 4,
        skipped: 0,
        work: [Some(2.0); 3],
        gap: [Some(25.0), Some(250.0), Some(250.0)],
        slow: 1,
        fps: Some(7.3), // 2000 / 275
    };
    assert_row(&summary["pages"][0], &first);
    let second = Row {
        seconds: 0.5,
        drawn: 1,
        skipped: 0,
        work: [Some(2.0); 3],
        gap: [None; 3],
        slow: 0,
        fps: None,
    };
    assert_row(&summary["pages"][1], &second);
}

#[test]
fn gal034_visits_add_up_in_the_order_of_the_first_visit() {
    let mut recorder = Recorder::new(false, None);
    page(&mut recorder, 0.0, "video");
    page(&mut recorder, 1.25, "overview");
    page(&mut recorder, 2.0, "video");
    recorder.end(4.0, Reason::Closed);
    let summary = summary(&recorder);
    let pages = summary["pages"].as_array().expect("pages");
    let got: Vec<_> = pages
        .iter()
        .map(|p| (p["page"].as_str().unwrap_or(""), p["seconds"].as_f64()))
        .collect();
    assert_eq!(got, [("video", Some(3.25)), ("overview", Some(0.75))]);
}

#[test]
fn gal034_in_a_moving_step_a_long_gap_counts() {
    let mut recorder = Recorder::new(true, None);
    page(&mut recorder, 0.0, "overview");
    step(&mut recorder, 0.0, "idle");
    for (seq, gap) in [999.0, 300.0, 20.0].into_iter().enumerate() {
        recorder.frame(frame(1.0, seq as u64, Some(gap), 1.0, 1.0));
    }
    page(&mut recorder, 3.0, "plot");
    step(&mut recorder, 3.0, "mixed");
    for (seq, gap) in [999.0, 300.0, 10.0].into_iter().enumerate() {
        recorder.frame(frame(4.0, 10 + seq as u64, Some(gap), 1.0, 1.0));
    }
    recorder.end(8.0, Reason::TestComplete);
    let summary = summary(&recorder);
    let steps = summary["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["step"], "idle");
    let idle = Row {
        seconds: 3.0,
        drawn: 3,
        skipped: 0,
        work: [Some(2.0); 3],
        gap: [Some(20.0); 3],
        slow: 0,
        fps: Some(50.0),
    };
    assert_row(&steps[0], &idle);
    assert_eq!(steps[1]["step"], "mixed");
    let mixed = Row {
        seconds: 5.0,
        drawn: 3,
        skipped: 0,
        work: [Some(2.0); 3],
        gap: [Some(10.0), Some(300.0), Some(300.0)],
        slow: 1,
        fps: Some(6.5), // 2000 / 310
    };
    assert_row(&steps[1], &mixed);
}

#[test]
fn gal034_processor_memory_and_errors_of_the_whole_recording() {
    let mut recorder = Recorder::new(false, None);
    page(&mut recorder, 0.0, "overview");
    recorder.sample(1.0, Some(1.5), Some(100.0), Some(100.0));
    recorder.sample(2.0, Some(3.0), Some(200.0), Some(200.0));
    recorder.sample(4.0, Some(6.0), Some(150.0), Some(200.0));
    recorder.event(4.0, "error", json!({ "code": "clip_failed" }));
    recorder.event(
        4.0,
        "panic",
        json!({ "message": "m", "file": "a.rs", "line": 1 }),
    );
    recorder.event(
        4.0,
        "control",
        json!({ "scene": "mixed", "label": "Reset" }),
    );
    recorder.end(4.0, Reason::Stopped);
    let summary = summary(&recorder);
    number(&summary["cpu_percent"], 150.0); // 6 s in 4 s, more than one core
    number(&summary["memory_peak_mb"], 200.0);
    assert_eq!(summary["errors"], 2);
}

// --- GAL-037: limits ---

#[test]
fn gal037_the_recording_ends_before_a_line_after_15_minutes() {
    let mut recorder = Recorder::new(false, None);
    recorder.frame(frame(899.9, 1, None, 1.0, 1.0));
    assert!(!recorder.ended());
    recorder.frame(frame(900.1, 2, None, 1.0, 1.0));
    assert!(recorder.ended());
    assert_eq!(
        of_type(&recorder, "frame").len(),
        1,
        "the passing line is not written"
    );
    let end = of_type(&recorder, "end");
    assert_eq!(end.len(), 1);
    assert_eq!(end[0]["reason"], "limit");
}

#[test]
fn gal037_the_recording_ends_before_a_line_that_passes_30_mb() {
    let mut recorder = Recorder::new(false, None);
    let filler = "x".repeat(1_000_000);
    for i in 0..29 {
        recorder.event(1.0, "error", json!({ "code": filler }));
        assert!(!recorder.ended(), "after line {i}");
    }
    recorder.event(2.0, "error", json!({ "code": filler }));
    assert!(recorder.ended());
    let text = recorder.text();
    let body: usize = text
        .lines()
        .filter(|l| !l.contains("\"limit\""))
        .map(|l| l.len() + 1)
        .sum();
    assert!(body <= 30_000_000, "{body}");
    assert_eq!(of_type(&recorder, "event").len(), 29);
    assert_eq!(
        lines(&recorder).last().map(|l| l["reason"].clone()),
        Some(json!("limit"))
    );
}

// --- GAL-041: redaction ---

#[test]
fn gal041_words_with_a_separator_become_path() {
    let cases = [
        ("open /Users/ada/clip.mp4 failed", "open <path> failed"),
        (r"cannot read C:\Users\ada\x", "cannot read <path>"),
        ("src/model/plot.rs", "<path>"),
        ("a / b", "a <path> b"),
        ("two /a/b and ./c words", "two <path> and <path> words"),
        ("no paths here.", "no paths here."),
        ("", ""),
    ];
    for (text, expected) in cases {
        assert_eq!(redact(text), expected, "{text:?}");
    }
}
