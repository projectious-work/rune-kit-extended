//! `gallery-application@v7`: the recordings: lines, figures, limits, redaction, events and the standard test.

use serde_json::{Map, Value, json};

use crate::app::{Frame, Gallery, Outcome, Reason, Recorder, redact};
use crate::common::{WINDOW, Window, all_words, at, go, push, window};
use crate::support::{settle, type_text};

/// Each line of a recording.
pub fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e} in {l}")))
        .collect()
}

/// Ends the recording of this window, so that the last viewport of each scene is written too.
pub fn stop(rt: &mut Window) {
    settle(rt);
    rt.state.toggle_recording();
    settle(rt);
}

/// The data of all events with this name.
pub fn events(rt: &Window, name: &str) -> Vec<Value> {
    let text = rt.state.recording_text().expect("nothing was recorded");
    let found = lines(&text)
        .into_iter()
        .filter(|l| l["type"] == "event" && l["name"] == name);
    found.map(|l| l["data"].clone()).collect()
}

/// How much of x a scene shows at the end of the recording, which this ends.
pub fn last_width(rt: &mut Window, scene: &str) -> f64 {
    stop(rt);
    let all = events(rt, "viewport");
    let last = all
        .iter()
        .rfind(|d| d["scene"] == scene)
        .unwrap_or_else(|| panic!("no viewport of {scene}"));
    last["x"][1].as_f64().unwrap() - last["x"][0].as_f64().unwrap()
}

/// A frame that was drawn at `t`, with its work split into `update` and half a millisecond of encoding.
fn drawn(t: f64, seq: u64, gap: Option<f64>, update: Option<f64>) -> Frame {
    Frame {
        t,
        seq,
        outcome: Outcome::Drawn,
        gap_ms: gap,
        update_ms: update,
        encode_ms: Some(0.5),
        input_ms: None,
        refresh_hz: None,
        skipped: None,
        draw_calls: Some(3),
        passes: Some(1),
    }
}

fn open(recorder: &mut Recorder, t: f64, page: &str) {
    recorder.event(t, "page", json!({ "page": page }));
}

fn summary(recorder: &Recorder) -> Value {
    let all = lines(&recorder.text());
    let end = all.last().unwrap();
    assert_eq!(end["type"], "end");
    end["summary"].clone()
}

fn near(found: &Value, wanted: f64) -> bool {
    found.as_f64().is_some_and(|f| (f - wanted).abs() < 1e-6)
}

fn assert_figures(entry: &Value, wanted: &[(&str, f64)]) {
    for (field, value) in wanted {
        assert!(
            near(&entry[*field], *value),
            "{field} is {} and not {value}",
            entry[*field]
        );
    }
}

/// `GAL-033`, `GAL-034`, `GAL-040`, J4.8: the figures of 100 drawn frames on two pages, with a gap of
/// 300 ms and a skipped frame.
#[test]
fn gal040_the_figures_of_a_hundred_frames() {
    let mut recorder = Recorder::new(false, None);
    open(&mut recorder, 0.0, "overview");
    for i in 1..=50_u32 {
        let gap = match i {
            1 => 5000.0,
            2..=40 => 10.0,
            41..=48 => 26.0,
            49 => 25.0,
            _ => 300.0,
        };
        recorder.frame(drawn(
            f64::from(i) * 0.03,
            u64::from(i),
            Some(gap),
            Some(f64::from(i)),
        ));
    }
    open(&mut recorder, 2.0, "plot");
    for i in 1..=50_u32 {
        let gap = if i == 30 { 250.0 } else { 20.0 };
        let update = (i != 7).then_some(1.5);
        recorder.frame(drawn(
            2.0 + f64::from(i) * 0.05,
            u64::from(50 + i),
            Some(gap),
            update,
        ));
    }
    let skipped = Frame {
        outcome: Outcome::Skipped,
        skipped: Some("hidden".to_owned()),
        ..drawn(5.0, 101, None, None)
    };
    recorder.frame(skipped);
    recorder.end(5.5, Reason::Stopped);

    let found = summary(&recorder);
    let pages = found["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(
        (&pages[0]["page"], &pages[1]["page"]),
        (&json!("overview"), &json!("plot"))
    );
    // Work is i + 0.5 for i = 1..50: positions ceil(25), ceil(47.5) and ceil(49.5) are 25, 48 and 50.
    // 48 gaps count: the first after the page event and the one of 300 ms do not. Ascending they are
    // 39 * 10, 25, 8 * 26; positions ceil(24), ceil(45.6), ceil(47.52) are 24, 46, 48.
    // fps = 1000 * 48 / (390 + 25 + 208) = 77.05 -> 77.0. Above 25 ms are the 8 of 26 ms.
    let first = [
        ("seconds", 2.0),
        ("drawn", 50.0),
        ("skipped", 0.0),
        ("work_p50_ms", 25.5),
        ("work_p95_ms", 48.5),
        ("work_p99_ms", 50.5),
        ("gap_p50_ms", 10.0),
        ("gap_p95_ms", 26.0),
        ("gap_p99_ms", 26.0),
        ("slow", 8.0),
        ("fps", 77.0),
    ];
    assert_figures(&pages[0], &first);
    // 49 gaps count, 48 of 20 ms and one of exactly 250 ms: positions ceil(24.5), ceil(46.55), ceil(48.51)
    // are 25, 47, 49. fps = 1000 * 49 / 1210 = 40.496 -> 40.5. The work is 2.0 wherever it is known.
    let second = [
        ("seconds", 3.5),
        ("drawn", 50.0),
        ("skipped", 1.0),
        ("work_p50_ms", 2.0),
        ("work_p95_ms", 2.0),
        ("work_p99_ms", 2.0),
        ("gap_p50_ms", 20.0),
        ("gap_p95_ms", 20.0),
        ("gap_p99_ms", 250.0),
        ("slow", 1.0),
        ("fps", 40.5),
    ];
    assert_figures(&pages[1], &second);
    assert_eq!(found["steps"], json!([]), "steps without a standard test");
}

/// `GAL-034`: a gap of more than 250 ms is a rest, except in the moving steps of the standard test.
#[test]
fn gal034_a_long_gap_counts_only_while_a_step_moves() {
    let mut recorder = Recorder::new(true, None);
    recorder.event(0.0, "step", json!({ "step": "idle" }));
    open(&mut recorder, 0.0, "overview");
    for (i, gap) in [(1, 10.0), (2, 250.001), (3, 300.0)] {
        recorder.frame(drawn(f64::from(i), i as u64, Some(gap), Some(1.0)));
    }
    recorder.event(3.0, "step", json!({ "step": "mixed" }));
    open(&mut recorder, 3.0, "plot");
    for (i, gap) in [(4, 900.0), (5, 100.0), (6, 300.0)] {
        recorder.frame(drawn(f64::from(i), i as u64, Some(gap), Some(1.0)));
    }
    recorder.end(8.0, Reason::TestComplete);
    let found = summary(&recorder);
    for list in ["steps", "pages"] {
        let entries = found[list].as_array().unwrap();
        assert_eq!(entries.len(), 2, "{list}");
        assert_eq!(entries[0]["fps"], Value::Null, "{list}: a rest counts");
        assert_eq!(entries[0]["gap_p50_ms"], Value::Null, "{list}");
        assert_figures(
            &entries[0],
            &[("seconds", 3.0), ("slow", 0.0), ("drawn", 3.0)],
        );
        // Two gaps count, 100 and 300: fps = 1000 * 2 / 400 = 5.0.
        assert_figures(
            &entries[1],
            &[
                ("seconds", 5.0),
                ("slow", 2.0),
                ("fps", 5.0),
                ("gap_p99_ms", 300.0),
            ],
        );
    }
    assert_eq!(
        (&found["steps"][0]["step"], &found["steps"][1]["step"]),
        (&json!("idle"), &json!("mixed"))
    );
}

/// `GAL-034`: one entry per page in the order of the first visit, all visits together; and a frame without
/// its times has no work.
#[test]
fn gal034_visits_of_a_page_are_counted_together() {
    let mut recorder = Recorder::new(false, None);
    for (t, page) in [(0.0, "forms"), (1.0, "plot"), (3.0, "forms")] {
        open(&mut recorder, t, page);
        recorder.frame(drawn(t + 0.1, t as u64, None, None));
    }
    recorder.end(7.5, Reason::Closed);
    let found = summary(&recorder);
    let pages = found["pages"].as_array().unwrap();
    assert_eq!(
        pages
            .iter()
            .map(|p| p["page"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["forms", "plot"]
    );
    assert_figures(&pages[0], &[("seconds", 5.5), ("drawn", 2.0)]);
    assert_figures(&pages[1], &[("seconds", 2.0), ("drawn", 1.0)]);
    for field in [
        "work_p50_ms",
        "work_p95_ms",
        "work_p99_ms",
        "gap_p50_ms",
        "fps",
    ] {
        assert_eq!(pages[0][field], Value::Null, "{field}");
    }
    assert_eq!(found["cpu_percent"], Value::Null);
    assert_eq!(found["memory_peak_mb"], Value::Null);
}

/// `GAL-034`: processor time, memory and the number of errors of the whole recording.
#[test]
fn gal034_the_figures_of_the_whole_recording() {
    let mut recorder = Recorder::new(false, None);
    open(&mut recorder, 0.0, "overview");
    recorder.sample(5.0, Some(2.0), Some(90.0), Some(120.0));
    recorder.event(6.0, "error", json!({ "code": "clip_failed" }));
    recorder.event(
        7.0,
        "panic",
        json!({ "message": "m", "file": "a.rs", "line": 1 }),
    );
    recorder.sample(10.0, Some(5.0), Some(100.0), Some(120.0));
    recorder.end(10.0, Reason::Stopped);
    // 100 * 5 s of processor time / 10 s = 50; one error and one panic event.
    let wanted = [
        ("cpu_percent", 50.0),
        ("memory_peak_mb", 120.0),
        ("errors", 2.0),
    ];
    assert_figures(&summary(&recorder), &wanted);
}

const START: [&str; 16] = [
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

fn assert_keys(line: &Value, kind: &str, fields: &[&str]) {
    assert_eq!(line["type"], kind);
    assert!(line["t"].is_number());
    let object = line.as_object().unwrap();
    for field in fields {
        assert!(object.contains_key(*field), "{kind} has no {field}");
    }
    assert_eq!(
        object.len(),
        fields.len() + 2,
        "{kind} has other fields: {line}"
    );
}

/// `GAL-033`, J4.4: the lines with all their fields, in the order in which they happened, and `null` for
/// what is not known.
#[test]
fn gal033_each_line_has_its_fields() {
    let mut recorder = Recorder::new(true, Some("Mac15,3; Apple M2 /x".to_owned()));
    let mut values = Map::new();
    values.insert("processors".to_owned(), json!(8));
    recorder.start(values);
    open(&mut recorder, 0.0, "overview");
    recorder.frame(drawn(0.123_46, 7, None, Some(1.234_56)));
    recorder.gpu_time(0.2, 7, 0.987_65);
    recorder.sample(1.0, Some(0.5), Some(80.0), None);
    recorder.end(2.0, Reason::Stopped);
    let text = recorder.text();
    let all = lines(&text);
    let kinds: Vec<_> = all.iter().map(|l| l["type"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["start", "event", "frame", "gpu-time", "sample", "end"]
    );

    assert_keys(&all[0], "start", &START);
    assert_eq!(
        (&all[0]["format"], &all[0]["standard_test"]),
        (&json!(1), &json!(true))
    );
    assert_eq!(
        all[0]["host"], "Mac15,3; Apple M2 /x",
        "the host text is written as given"
    );
    assert_eq!(all[0]["processors"], 8);
    for unknown in ["adapter", "driver", "start_ms", "window", "scale"] {
        assert_eq!(all[0][unknown], Value::Null, "{unknown} is an estimate");
    }
    assert_keys(&all[1], "event", &["name", "data"]);
    let frame = [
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
    ];
    assert_keys(&all[2], "frame", &frame);
    assert_eq!(all[2]["outcome"], "drawn");
    assert!(
        near(&all[2]["t"], 0.1235),
        "t has 4 decimals: {}",
        all[2]["t"]
    );
    assert!(
        near(&all[2]["update_ms"], 1.235),
        "times have 3 decimals: {}",
        all[2]["update_ms"]
    );
    assert_eq!(
        (&all[2]["refresh_hz"], &all[2]["gap_ms"]),
        (&Value::Null, &Value::Null)
    );
    assert_keys(&all[3], "gpu-time", &["seq", "gpu_ms"]);
    assert!(near(&all[3]["gpu_ms"], 0.988));
    assert_keys(&all[4], "sample", &["cpu_s", "memory_mb", "memory_peak_mb"]);
    assert_eq!(all[4]["memory_peak_mb"], Value::Null);
    assert_keys(&all[5], "end", &["reason", "summary"]);
    assert_eq!(all[5]["reason"], "stopped");
}

/// `GAL-033`: the three outcomes of a frame and the four reasons of an end, as they are written.
#[test]
fn gal033_outcomes_and_reasons_have_their_names() {
    let mut recorder = Recorder::new(false, None);
    for (seq, outcome) in [Outcome::Drawn, Outcome::Unchanged, Outcome::Skipped]
        .into_iter()
        .enumerate()
    {
        recorder.frame(Frame {
            outcome,
            ..drawn(0.1, seq as u64, None, None)
        });
    }
    let all = lines(&recorder.text());
    let names: Vec<_> = all
        .iter()
        .filter(|l| l["type"] == "frame")
        .map(|l| l["outcome"].clone())
        .collect();
    assert_eq!(names, ["drawn", "unchanged", "skipped"]);
    let reasons = [
        (Reason::Stopped, "stopped"),
        (Reason::Closed, "closed"),
        (Reason::TestComplete, "test-complete"),
        (Reason::Limit, "limit"),
    ];
    for (reason, name) in reasons {
        let mut recorder = Recorder::new(false, None);
        assert!(!recorder.ended());
        recorder.end(1.0, reason);
        assert!(recorder.ended());
        assert_eq!(lines(&recorder.text()).last().unwrap()["reason"], name);
    }
}

/// `recording.item`: a frame and an event after the end do nothing.
#[test]
fn gal037_nothing_follows_the_end() {
    let mut recorder = Recorder::new(false, None);
    recorder.end(1.0, Reason::Stopped);
    let before = recorder.text();
    recorder.frame(drawn(2.0, 1, None, None));
    open(&mut recorder, 2.0, "plot");
    assert_eq!(recorder.text(), before);
}

/// `GAL-037`, J4.6: a line at exactly 15 minutes is written; one after that ends the recording.
#[test]
fn gal037_fifteen_minutes_are_the_limit() {
    let mut recorder = Recorder::new(false, None);
    open(&mut recorder, 0.0, "overview");
    open(&mut recorder, 900.0, "plot");
    assert!(
        !recorder.ended(),
        "the recording ends at 15 minutes and not above"
    );
    open(&mut recorder, 900.001, "forms");
    assert!(recorder.ended());
    let text = recorder.text();
    assert!(
        !text.contains("forms"),
        "the line that passes the limit is written"
    );
    let all = lines(&text);
    assert_eq!(all[all.len() - 2]["data"]["page"], "plot");
    assert_eq!(
        (&all[all.len() - 1]["type"], &all[all.len() - 1]["reason"]),
        (&json!("end"), &json!("limit"))
    );
}

/// `GAL-037`: lines up to exactly 30,000,000 bytes are written; one byte more ends the recording.
#[test]
fn gal037_thirty_megabytes_are_the_limit() {
    let fill = |letters: usize| json!({ "code": "x".repeat(letters) });
    for (more, ends) in [(0, false), (1, true)] {
        let mut recorder = Recorder::new(false, None);
        open(&mut recorder, 0.0, "overview");
        let before = recorder.text().len();
        recorder.event(1.0, "error", fill(0));
        // What a line with an event takes besides its letters, its line break included.
        let empty = recorder.text().len() - before;
        for _ in 0..29 {
            recorder.event(1.0, "error", fill(1_000_000));
        }
        let left = 30_000_000 - recorder.text().len();
        recorder.event(1.0, "error", fill(left - empty + more));
        assert_eq!(recorder.ended(), ends, "with {} bytes", 30_000_000 + more);
        if !ends {
            assert_eq!(recorder.text().len(), 30_000_000);
            open(&mut recorder, 1.0, "plot");
            assert!(recorder.ended());
        }
        let text = recorder.text();
        let last: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
        assert_eq!(
            (&last["type"], &last["reason"]),
            (&json!("end"), &json!("limit"))
        );
    }
}

/// `GAL-041`, J4.8: every word with a slash or a backslash is replaced, and nothing else.
#[test]
fn gal041_paths_are_replaced() {
    let cases = [
        (
            "cannot open /home/ada/clip.mp4 now",
            "cannot open <path> now",
        ),
        (r"missing C:\Users\ada\clip.mp4", "missing <path>"),
        ("a/b and c\\d", "<path> and <path>"),
        ("index 7 is out of 5", "index 7 is out of 5"),
        ("", ""),
    ];
    for (text, wanted) in cases {
        assert_eq!(redact(text), wanted, "{text}");
    }
}

/// `GAL-034`, `GAL-040`, J4.4: what a person does on the plot page is recorded, from the page, appearance
/// and theme at the start to the last viewport.
#[test]
fn gal040_the_gallery_records_what_happens() {
    let mut rt = window(Gallery::new(), WINDOW);
    assert_eq!(
        rt.state.recording_text(),
        None,
        "something was collected before the start"
    );
    rt.state.start_recording(false, None);
    settle(&mut rt);
    go(&mut rt, "#plot");
    push(&mut rt, "appearance/dark");
    push(&mut rt, "control/mixed/Zoom in");
    push(&mut rt, "control/gantt/Move one day later");
    push(&mut rt, "gantt-switch");
    push(&mut rt, "control/gantt/Move one day later");
    stop(&mut rt);

    assert_eq!(
        events(&rt, "page"),
        [json!({ "page": "start" }), json!({ "page": "plot" })]
    );
    let light = json!({ "appearance": "light" });
    assert_eq!(
        events(&rt, "appearance"),
        [light, json!({ "appearance": "dark" })]
    );
    assert_eq!(events(&rt, "theme"), [json!({ "theme": "neutral" })]);
    assert!(events(&rt, "control").contains(&json!({ "scene": "mixed", "label": "Zoom in" })));
    let proposals = events(&rt, "proposal");
    assert_eq!(proposals.len(), 2, "{proposals:?}");
    for (proposal, accepted) in proposals.iter().zip([true, false]) {
        assert_eq!(
            (&proposal["scene"], &proposal["accepted"]),
            (&json!("gantt"), &json!(accepted))
        );
        for span in ["old", "new"] {
            assert_eq!(
                proposal[span].as_array().map(Vec::len),
                Some(2),
                "{proposal}"
            );
        }
        assert_ne!(proposal["old"], proposal["new"]);
    }
    assert_eq!(
        proposals[0]["new"], proposals[1]["old"],
        "the accepted span is not the next old one"
    );
    let text = rt.state.recording_text().unwrap();
    let all = lines(&text);
    assert_eq!(
        (&all[0]["type"], &all[all.len() - 1]["reason"]),
        (&json!("start"), &json!("stopped"))
    );
}

/// `GAL-034`: what the pointer is on is recorded with its scene, `null` for nothing.
#[test]
fn gal034_hovering_is_recorded() {
    let mut rt = at("#plot");
    let plot = crate::common::get(&rt, "plot/mixed").visible;
    let nothing = "Nothing under the pointer";
    // One place on a line, a bar or a point and one on nothing, as `hover_text` tells them.
    let (mut on, mut off) = (None, None);
    for step in 1..400_u16 {
        let (column, row) = (step % 20, step / 20);
        let x = plot[0] + plot[2] * (f32::from(column) + 0.5) / 20.0;
        let y = plot[1] + plot[3] * (f32::from(row) + 0.5) / 20.0;
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let words = crate::common::words_in(&rt, "hover-text");
        if words.contains(nothing) {
            off.get_or_insert((x, y));
        } else if !words.trim().is_empty() {
            on.get_or_insert((x, y));
        }
        if on.is_some() && off.is_some() {
            break;
        }
    }
    let (on, off) = (
        on.expect("no item in the plot"),
        off.expect("no free place"),
    );
    rt.pointer_move(off.0, off.1);
    settle(&mut rt);
    rt.state.start_recording(false, None);
    for at in [on, off] {
        // More than a tenth of a second between two of them: at most 10 per second are recorded.
        std::thread::sleep(std::time::Duration::from_millis(150));
        rt.frame(0.15);
        rt.pointer_move(at.0, at.1);
        settle(&mut rt);
    }
    stop(&mut rt);
    let all = events(&rt, "hover");
    for hover in &all {
        assert_eq!(hover["scene"], "mixed", "{hover}");
        assert!(
            hover.as_object().is_some_and(|o| o.contains_key("layer")),
            "{hover}"
        );
    }
    assert!(
        all.iter().any(|h| h["layer"].is_string()),
        "no item: {all:?}"
    );
    assert!(all.iter().any(|h| h["layer"].is_null()), "no null: {all:?}");
}

fn says_recording(rt: &Window) -> bool {
    all_words(rt).lines().any(|l| {
        l.trim().strip_prefix("Recording ").is_some_and(|time| {
            let parts: Vec<&str> = time.split(':').collect();
            parts.len() == 2
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        })
    })
}

/// `GAL-038`, J4.2: the indicator stands in the window while it records, and only then.
#[test]
fn gal038_the_indicator_shows_a_recording() {
    let mut rt = window(Gallery::new(), WINDOW);
    assert!(!says_recording(&rt));
    rt.state.start_recording(false, None);
    settle(&mut rt);
    assert!(says_recording(&rt), "no indicator");
    stop(&mut rt);
    assert!(!says_recording(&rt), "the indicator stays");
    let text = rt.state.recording_text();
    go(&mut rt, "#forms");
    assert_eq!(
        rt.state.recording_text(),
        text,
        "something is collected after the end"
    );
}

/// `GAL-035`: the standard test begins with its step "idle" on the overview.
#[test]
fn gal035_the_standard_test_begins_with_idle() {
    let mut rt = window(Gallery::new(), WINDOW);
    rt.state.start_recording(true, None);
    settle(&mut rt);
    assert_eq!(rt.state.page().id(), "overview");
    assert_eq!(
        events(&rt, "step").first(),
        Some(&json!({ "step": "idle" }))
    );
    stop(&mut rt);
    let all = lines(&rt.state.recording_text().unwrap());
    assert_eq!(all[0]["standard_test"], true);
    let end = all.last().unwrap();
    assert_eq!(end["summary"]["steps"][0]["step"], "idle");
}

/// Plays the whole standard test in frames of a tenth of a second and gives its lines. 23 or 28 seconds pass
/// in the window; should the gallery count real time, this waits for it.
fn standard_test() -> Vec<Value> {
    let mut rt = window(Gallery::new(), WINDOW);
    rt.state.start_recording(true, None);
    for frame in 0..1200_u32 {
        rt.frame(0.1);
        if frame > 320 {
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        let text = rt.state.recording_text().unwrap();
        if text.lines().last().is_some_and(|l| l.contains("\"end\"")) {
            return lines(&text);
        }
    }
    panic!("the standard test does not end");
}

/// `GAL-035`, `standard_test.steps`: five steps of 3, 5, 5, 5 and 5 seconds in this order, `video` only where the
/// clip plays; then the recording ends by itself.
#[test]
fn gal035_the_standard_test_plays_its_steps() {
    let mut wanted = vec![
        ("idle", 3.0),
        ("mixed", 5.0),
        ("large", 5.0),
        ("candles", 5.0),
        ("gantt", 5.0),
    ];
    if cfg!(target_os = "macos") {
        wanted.push(("video", 5.0));
    }
    let all = standard_test();
    let steps: Vec<(f64, &str)> = all
        .iter()
        .filter(|l| l["type"] == "event" && l["name"] == "step")
        .map(|l| {
            (
                l["t"].as_f64().unwrap(),
                l["data"]["step"].as_str().unwrap(),
            )
        })
        .collect();
    let names: Vec<&str> = steps.iter().map(|s| s.1).collect();
    assert_eq!(names, wanted.iter().map(|w| w.0).collect::<Vec<_>>());
    let end = all.last().unwrap();
    assert_eq!(end["reason"], "test-complete");
    let mut times: Vec<f64> = steps.iter().map(|s| s.0).collect();
    times.push(end["t"].as_f64().unwrap());
    for (i, (step, seconds)) in wanted.iter().enumerate() {
        let took = times[i + 1] - times[i];
        assert!((took - seconds).abs() < 0.35, "{step} took {took} s");
        assert_eq!(end["summary"]["steps"][i]["step"], *step);
    }
    let pages: Vec<&Value> = all
        .iter()
        .filter(|l| l["type"] == "event" && l["name"] == "page")
        .map(|l| &l["data"]["page"])
        .collect();
    let place = |id: &str| pages.iter().position(|p| **p == id);
    assert!(
        place("overview").unwrap() < place("plot").unwrap(),
        "{pages:?}"
    );
}

/// `GAL-035`, `standard_test.moves`: on each scene the window of x narrows about its centre to a quarter, goes
/// right by half its width and back, and widens again; in the last second the pointer goes over the plot.
#[test]
fn gal035_each_scene_is_moved_the_same_way() {
    let all = standard_test();
    let event = |l: &&Value, name: &str| l["type"] == "event" && l["name"] == name;
    let time = |l: &Value| l["t"].as_f64().unwrap();
    for scene in ["mixed", "large", "candles", "gantt"] {
        let begin = all
            .iter()
            .find(|l| event(l, "step") && l["data"]["step"] == scene)
            .map(time)
            .expect(scene);
        let views: Vec<(f64, f64, f64)> = all
            .iter()
            .filter(|l| event(l, "viewport") && l["data"]["scene"] == scene)
            .filter(|l| time(l) >= begin - 0.01 && time(l) <= begin + 5.3)
            .map(|l| {
                let side = |i: usize| l["data"]["x"][i].as_f64().unwrap();
                (time(l) - begin, side(0), side(1))
            })
            .collect();
        let width = |v: &(f64, f64, f64)| v.2 - v.1;
        let whole = *views
            .iter()
            .max_by(|a, b| width(a).total_cmp(&width(b)))
            .unwrap_or_else(|| panic!("{scene} is not moved"));
        let least = views.iter().map(width).fold(f64::MAX, f64::min);
        let part = least / width(&whole);
        assert!(
            (0.24..0.30).contains(&part),
            "{scene}: narrowest part {part}"
        );
        // How far the narrow window stands right of the centre, in its own widths.
        let centre = f64::midpoint(whole.1, whole.2);
        let narrow = views.iter().filter(|v| width(v) < width(&whole) * 0.3);
        let moved = narrow
            .map(|v| (f64::midpoint(v.1, v.2) - centre) / width(v))
            .fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
        assert!(moved.0 > -0.06, "{scene} goes left: {moved:?}");
        assert!((0.38..0.56).contains(&moved.1), "{scene}: {moved:?}");
        let last = views.last().unwrap();
        assert!(width(last) > width(&whole) * 0.8, "{scene} stays narrow");
    }
    assert!(
        all.iter()
            .any(|l| event(&l, "hover") && l["data"]["layer"].is_string()),
        "the pointer goes over no item"
    );
}

/// `GAL-053`, J5.11, J4.7: what a person types is not in a recording, and neither are names of this computer.
#[test]
fn gal053_typed_text_is_not_recorded() {
    let mut rt = at("#forms");
    rt.state.start_recording(false, None);
    push(&mut rt, "order/customer");
    type_text(&mut rt, "Zebulon Quux");
    let typed = crate::common::value_of(&rt, "order/customer");
    assert!(typed.contains("Zebulon Quux"), "nothing was typed: {typed}");
    stop(&mut rt);
    let text = rt.state.recording_text().unwrap();
    assert!(
        !text.contains("Zebulon") && !text.contains("Quux"),
        "{text}"
    );
    let folder = env!("CARGO_MANIFEST_DIR");
    assert!(
        !text.contains(folder),
        "a path of this computer is recorded"
    );
}

/// `GAL-036`: each line is in the file within a second, without a call that empties a buffer, and the last one
/// after the end.
#[test]
fn gal036_every_line_goes_to_the_file() {
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);
    impl Write for Shared {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let file = Shared::default();
    let mut rt = window(Gallery::new(), WINDOW);
    rt.state.log().write_to(Box::new(file.clone()));
    rt.state.start_recording(false, None);
    go(&mut rt, "#plot");
    for _ in 0..11 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        rt.frame(0.1);
    }
    let so_far = String::from_utf8(file.0.lock().unwrap().clone()).unwrap();
    assert!(
        lines(&so_far).iter().any(|l| l["data"]["page"] == "plot"),
        "a crash would lose the last page"
    );
    stop(&mut rt);
    rt.state.log().try_flush().unwrap();
    let written = String::from_utf8(file.0.lock().unwrap().clone()).unwrap();
    assert_eq!(lines(&written).last().unwrap()["type"], "end");
}

/// `recording.file_name`: `gallery-<UTC YYYY-MM-DDTHHMMSSZ>.jsonl`.
#[test]
fn gal039_the_file_has_its_name() {
    let name = crate::app::file_name();
    let time = name
        .strip_prefix("gallery-")
        .and_then(|n| n.strip_suffix(".jsonl"))
        .expect("another name");
    let shape: String = time
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    assert_eq!(shape, "0000-00-00T000000Z", "{name}");
}
