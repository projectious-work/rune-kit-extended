//! The recorder of the gallery (`GAL-033`, `GAL-034`, `GAL-037`, `GAL-040`, `GAL-041`).
// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use app::{Frame, Outcome, Reason, Recorder, redact};
use serde_json::{Value, json};

fn frame(t: f64, seq: u64, gap_ms: Option<f64>, work: f64) -> Frame {
    Frame {
        t,
        seq,
        outcome: Outcome::Drawn,
        gap_ms,
        update_ms: Some(work / 2.0),
        encode_ms: Some(work / 2.0),
        input_ms: None,
        refresh_hz: None,
        skipped: None,
        draw_calls: Some(3),
        passes: None,
    }
}

fn lines(recorder: &Recorder) -> Vec<Value> {
    recorder
        .text()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn summary(recorder: &Recorder) -> Value {
    let all = lines(recorder);
    all.last().unwrap()["summary"].clone()
}

#[test]
fn the_start_line_has_every_field_and_null_where_nothing_is_known() {
    let recorder = Recorder::new(true, Some("a laptop".into()));
    let start = &lines(&recorder)[0];
    assert_eq!(start["type"], "start");
    assert_eq!(start["format"], 1);
    assert_eq!(start["standard_test"], true);
    assert_eq!(start["host"], "a laptop");
    for key in [
        "started_at",
        "crate_version",
        "rune_rev",
        "profile",
        "platform",
        "system",
        "processors",
        "drawing",
        "adapter",
        "driver",
        "window",
        "scale",
        "start_ms",
    ] {
        assert_eq!(start.get(key), Some(&Value::Null), "{key}");
    }
    let mut recorder = Recorder::new(false, None);
    let mut values = serde_json::Map::new();
    values.insert("platform".into(), json!("linux x86_64"));
    recorder.start(values);
    let start = &lines(&recorder)[0];
    assert_eq!(start["platform"], "linux x86_64");
    assert_eq!(start["host"], Value::Null);
}

#[test]
fn lines_keep_their_order_and_every_key() {
    let mut recorder = Recorder::new(false, None);
    recorder.event(0.0, "page", json!({"page": "overview"}));
    recorder.frame(frame(0.1, 1, None, 4.0));
    recorder.gpu_time(0.2, 1, 1.5);
    recorder.sample(1.0, Some(0.5), Some(100.0), Some(120.0));
    recorder.end(2.0, Reason::Stopped);
    let all = lines(&recorder);
    let kinds: Vec<&str> = all.iter().map(|l| l["type"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["start", "event", "frame", "gpu-time", "sample", "end"]
    );
    for key in [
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
    ] {
        assert!(all[2].get(key).is_some(), "{key}");
    }
    assert_eq!(all[2]["outcome"], "drawn");
    assert_eq!(all[2]["skipped"], Value::Null);
    assert!(recorder.text().contains("\"t\":0.1000"));
    assert!(recorder.text().contains("\"update_ms\":2.000"));
    assert_eq!(all[3]["gpu_ms"], 1.5);
    assert_eq!(all[4]["memory_mb"], 100.0);
    assert_eq!(all[5]["reason"], "stopped");
    assert_eq!(all[5]["summary"]["cpu_percent"], 50.0);
    assert_eq!(all[5]["summary"]["memory_peak_mb"], 120.0);
    assert_eq!(all[5]["summary"]["steps"], json!([]));
}

#[test]
fn the_summary_has_the_expected_figures() {
    let mut recorder = Recorder::new(false, None);
    recorder.event(0.0, "page", json!({"page": "overview"}));
    // 60 frames on the first page: the first gap does not count, one gap of 300 ms is a rest.
    for i in 0..60_u64 {
        let gap = if i == 30 { 300.0 } else { 10.0 };
        recorder.frame(frame(0.01 * i as f64, i, Some(gap), (i + 1) as f64));
    }
    recorder.frame(Frame {
        outcome: Outcome::Skipped,
        skipped: Some("covered".into()),
        ..frame(0.7, 60, None, 1.0)
    });
    recorder.event(2.0, "page", json!({"page": "plot"}));
    // 40 frames on the second page, every fourth one late.
    for i in 0..40_u64 {
        let gap = if i % 4 == 3 { 30.0 } else { 10.0 };
        recorder.frame(frame(2.0 + 0.01 * i as f64, 100 + i, Some(gap), 2.0));
    }
    recorder.event(3.0, "error", json!({"code": "invalid_domain"}));
    recorder.end(5.0, Reason::Closed);

    let summary = summary(&recorder);
    let first = &summary["pages"][0];
    assert_eq!(first["page"], "overview");
    assert_eq!(first["seconds"], 2.0);
    assert_eq!(first["drawn"], 60);
    assert_eq!(first["skipped"], 1);
    // Nearest rank of 1..=60.
    assert_eq!(first["work_p50_ms"], 30.0);
    assert_eq!(first["work_p95_ms"], 57.0);
    assert_eq!(first["work_p99_ms"], 60.0);
    assert_eq!(first["gap_p99_ms"], 10.0);
    assert_eq!(first["slow"], 0);
    assert_eq!(first["fps"], 100.0);
    let second = &summary["pages"][1];
    assert_eq!(second["page"], "plot");
    assert_eq!(second["seconds"], 3.0);
    // 39 gaps count: 29 of 10 ms and 10 of 30 ms.
    assert_eq!(second["slow"], 10);
    assert_eq!(second["gap_p50_ms"], 10.0);
    assert_eq!(second["gap_p95_ms"], 30.0);
    assert_eq!(second["fps"], 66.1);
    assert_eq!(summary["errors"], 1);
    assert_eq!(summary["cpu_percent"], Value::Null);
}

#[test]
fn a_long_gap_counts_in_a_moving_step() {
    let mut recorder = Recorder::new(true, None);
    recorder.event(0.0, "step", json!({"step": "idle"}));
    recorder.frame(frame(0.0, 1, Some(10.0), 1.0));
    recorder.frame(frame(1.0, 2, Some(900.0), 1.0));
    recorder.event(3.0, "step", json!({"step": "mixed"}));
    recorder.frame(frame(3.0, 3, Some(10.0), 1.0));
    recorder.frame(frame(4.0, 4, Some(900.0), 1.0));
    recorder.end(8.0, Reason::TestComplete);
    let summary = summary(&recorder);
    assert_eq!(summary["steps"][0]["step"], "idle");
    assert_eq!(summary["steps"][0]["fps"], Value::Null);
    assert_eq!(summary["steps"][0]["gap_p50_ms"], Value::Null);
    assert_eq!(summary["steps"][1]["gap_p50_ms"], 900.0);
    assert_eq!(summary["steps"][1]["seconds"], 5.0);
}

#[test]
fn nothing_is_added_after_the_end() {
    let mut recorder = Recorder::new(false, None);
    recorder.end(1.0, Reason::Stopped);
    let text = recorder.text();
    recorder.frame(frame(2.0, 1, None, 1.0));
    recorder.event(2.0, "page", json!({"page": "plot"}));
    recorder.sample(2.0, None, None, None);
    recorder.end(3.0, Reason::Closed);
    assert_eq!(recorder.text(), text);
    assert!(recorder.ended());
}

#[test]
fn the_time_limit_ends_the_recording() {
    let mut recorder = Recorder::new(false, None);
    recorder.frame(frame(899.0, 1, None, 1.0));
    recorder.frame(frame(900.5, 2, None, 1.0));
    assert!(recorder.ended());
    let all = lines(&recorder);
    assert_eq!(all.len(), 3);
    assert_eq!(all[2]["reason"], "limit");
}

#[test]
fn the_size_limit_ends_the_recording_before_the_line_that_would_pass_it() {
    let mut recorder = Recorder::new(false, None);
    let large = "x".repeat(1_000_000);
    for i in 0..40 {
        recorder.event(f64::from(i), "control", json!({"label": large}));
    }
    assert!(recorder.ended());
    let text = recorder.text();
    let end = text.lines().last().unwrap();
    assert!(end.contains("\"limit\""));
    assert!(text.len() - end.len() <= 30_000_000);
    assert_eq!(text.lines().count(), 31);
}

#[test]
fn paths_are_replaced() {
    assert_eq!(
        redact("cannot open /home/ada/clip.mp4: denied"),
        "cannot open <path> denied"
    );
    assert_eq!(
        redact("C:\\Users\\ada\\x\nnext  line"),
        "<path>\nnext  line"
    );
    assert_eq!(redact("no path here"), "no path here");
}
