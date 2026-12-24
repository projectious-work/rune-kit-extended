//! The shared recording of the gallery: what a late first frame, the limits, the file and the
//! frame clock ask of it (`GAL-036` to `GAL-038`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::io::Write;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use app::{Frame, Gallery, Info, Log, Outcome, Report};
use rune::time::Instant;
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct File(Arc<Mutex<Vec<u8>>>);

impl Write for File {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn events(all: &[Value], name: &str) -> Vec<Value> {
    all.iter()
        .filter(|v| v["type"] == "event" && v["name"] == name)
        .map(|v| v["data"].clone())
        .collect()
}

fn seen(info: &mut Info) {
    info.drawing = Some("CPU");
    info.window = Some((1200.0, 800.0));
    info.scale = Some(2.0);
}

#[allow(clippy::disallowed_methods)] // The start line waits in real time.
fn pause(millis: u64) {
    std::thread::sleep(Duration::from_millis(millis));
}

#[test]
fn what_the_start_line_could_not_say_follows_as_events() {
    let file = File::default();
    let log = Log::default();
    log.write_to(Box::new(file.clone()));
    log.start(false, None);
    pause(800);
    log.try_flush().unwrap();
    log.observe(seen);
    log.observe(seen);
    log.stop(app::Reason::Stopped);

    let all = lines(&String::from_utf8(file.0.lock().unwrap().clone()).unwrap());
    assert_eq!(all[0]["type"], "start");
    assert_eq!(all[0]["drawing"], Value::Null);
    assert_eq!(
        events(&all, "drawing"),
        [json!({ "drawing": "CPU", "adapter": null, "driver": null })]
    );
    assert_eq!(
        events(&all, "window"),
        [json!({ "width": 1200.0, "height": 800.0, "scale": 2.0 })]
    );
}

#[test]
fn what_the_start_line_says_is_not_repeated() {
    let file = File::default();
    let log = Log::default();
    log.write_to(Box::new(file.clone()));
    log.observe(seen);
    log.start(false, None);
    pause(800);
    log.try_flush().unwrap();
    log.observe(seen);
    log.observe(|info| info.scale = Some(1.0));
    log.stop(app::Reason::Stopped);

    let all = lines(&String::from_utf8(file.0.lock().unwrap().clone()).unwrap());
    assert_eq!(all[0]["drawing"], "CPU");
    assert!(events(&all, "drawing").is_empty());
    assert_eq!(events(&all, "window").len(), 1);
}

/// Waiting events come before the end line, and GPU times are no longer asked for.
fn ended_at_a_limit(log: &Log) {
    let all = lines(&log.text().unwrap());
    let end = all.last().unwrap();
    assert_eq!(end["reason"], "limit");
    let viewports = events(&all, "viewport");
    assert_eq!(viewports.last().unwrap()["at"], 2);
    assert!(!log.observing());
}

fn two_viewports(log: &Log) {
    log.viewport(0, json!({ "at": 1 }));
    // Within a tenth of a second: it waits.
    log.viewport(0, json!({ "at": 2 }));
}

#[test]
fn the_time_limit_writes_the_waiting_events_and_stops_observing() {
    let log = Log::default();
    log.start(false, None);
    assert!(log.observing());
    two_viewports(&log);
    log.backdate(Duration::from_secs(901));
    // Any line may be the first to come too late, not only the one of the clock.
    log.event("page", json!({ "page": "plot" }));
    assert!(!log.running());
    ended_at_a_limit(&log);
}

#[test]
fn the_size_limit_writes_the_waiting_events_and_stops_observing() {
    let log = Log::default();
    log.start(false, None);
    let large = "x".repeat(999_000);
    for _ in 0..29 {
        log.event("test", json!(large));
    }
    two_viewports(&log);
    for _ in 0..2_000 {
        log.event("test", json!("y".repeat(1_000)));
    }
    assert!(!log.running());
    assert!(log.text().unwrap().len() < 30_100_000);
    ended_at_a_limit(&log);
}

/// A file that, while it is written, needs the recording from another thread.
struct Busy(Log, Arc<Mutex<Vec<bool>>>);

impl Write for Busy {
    #[allow(clippy::disallowed_methods)] // The other thread of this test.
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let (log, (done, waited)) = (self.0.clone(), mpsc::channel());
        std::thread::spawn(move || {
            log.event("page", json!({ "page": "plot" }));
            let _ = done.send(());
        });
        let free = waited.recv_timeout(Duration::from_secs(2)).is_ok();
        self.1.lock().unwrap().push(free);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn writing_the_file_does_not_hold_up_the_recording() {
    let log = Log::default();
    let free = Arc::default();
    log.write_to(Box::new(Busy(log.clone(), Arc::clone(&free))));
    log.start(false, None);
    log.observe(seen);
    log.stop(app::Reason::Closed);
    let free = free.lock().unwrap();
    assert!(!free.is_empty() && free.iter().all(|&f| f), "{free:?}");
}

#[test]
fn a_recording_alone_asks_for_no_new_view() {
    let mut gallery = Gallery::new();
    gallery.start_recording(false, None);
    gallery.tick();
    let tick = gallery.tick();
    assert!(!tick.changed);
    assert!(tick.wake.is_some());
}

#[test]
fn a_resting_test_step_asks_for_no_new_view() {
    let mut gallery = Gallery::new();
    gallery.start_recording(true, None);
    assert!(gallery.tick().changed);
    gallery.tick();
    assert!(!gallery.tick().changed);
}

fn late_frame(started: Instant) -> Report {
    Report {
        started,
        frame: Frame {
            t: 0.0,
            seq: 1,
            outcome: Outcome::Drawn,
            gap_ms: None,
            update_ms: None,
            encode_ms: None,
            input_ms: None,
            refresh_hz: None,
            skipped: None,
            draw_calls: None,
            passes: None,
        },
    }
}

#[test]
#[allow(clippy::disallowed_methods)] // The time at which the frame began.
fn lines_are_written_in_the_order_in_which_things_happened() {
    let file = File::default();
    let log = Log::default();
    log.write_to(Box::new(file.clone()));
    log.observe(seen);
    log.start(false, None);
    let main_start = Instant::now();
    let began = Instant::now();
    pause(10);
    // Happens while the frame is drawn; Rune reports the frame afterwards.
    log.event("page", json!({ "page": "plot" }));
    log.tick();
    log.try_flush().unwrap();
    pause(50);
    log.frame(late_frame(began), main_start);
    pause(600);
    log.tick();
    log.try_flush().unwrap();

    let all = lines(&String::from_utf8(file.0.lock().unwrap().clone()).unwrap());
    let kinds: Vec<&str> = all.iter().map(|v| v["type"].as_str().unwrap()).collect();
    // Written while the recording still runs, within a second.
    assert_eq!(kinds, ["start", "frame", "event"]);
    let times: Vec<f64> = all.iter().map(|v| v["t"].as_f64().unwrap()).collect();
    assert!(times.is_sorted(), "{times:?}");
}

#[test]
fn lines_already_written_are_not_counted_again_for_the_size_limit() {
    let log = Log::default();
    log.start(false, None);
    let large = "x".repeat(999_000);
    for _ in 0..25 {
        log.event("test", json!(large));
        log.backdate(Duration::from_secs(1));
        // Still waits when the clock ticks, as lines do while drawing never pauses.
        log.event("test", json!("y"));
        log.tick();
    }
    assert!(log.running());
}

#[test]
fn a_panic_before_the_first_frame_leaves_the_recording_in_the_file() {
    let file = File::default();
    let log = Log::default();
    log.write_to(Box::new(file.clone()));
    log.start(false, None);
    two_viewports(&log);
    log.panic(json!({ "message": "boom" }));

    let all = lines(&String::from_utf8(file.0.lock().unwrap().clone()).unwrap());
    assert_eq!(all[0]["type"], "start");
    let names: Vec<&str> = all[1..].iter().filter_map(|v| v["name"].as_str()).collect();
    // The waiting viewport comes before the panic.
    assert_eq!(names, ["viewport", "viewport", "panic"]);
    assert_eq!(all[2]["data"]["at"], 2);
}
