use crate::machine::{Machine, parse};
use crate::results::{Run, Session, civil, redact, sanitize_log};
use crate::workload::Workload;

fn run(workload: Workload, ms: u64) -> Run {
    Run {
        workload,
        // 60 frames a second for the 10 measured seconds.
        frames: vec![ms * 1_000_000; 600],
        cpu_ms: Some(500.0),
        wall_ms: Some(1000.0),
        memory_bytes: Some(2 * 1_048_576),
        start_ms: Some(120.0),
        scale: 2.0,
        failed: false,
    }
}

fn all_runs(ms: u64) -> Vec<Run> {
    Workload::ALL
        .into_iter()
        .flat_map(|w| [run(w, ms), run(w, ms), run(w, ms)])
        .collect()
}

fn reference() -> Machine {
    parse(
        "Mac14,15\nApple M2\n17179869184\n{ sec = 0, usec = 0 }\n",
        "26.1",
        r#"{"SPDisplaysDataType":[{"spdisplays_ndrvs":[{"spdisplays_main":"spdisplays_yes","spdisplays_connection_type":"spdisplays_internal","_spdisplays_resolution":"1710 x 1107 @ 60.00Hz"}]}]}"#,
        600,
    )
}

fn session(machine: Machine, seconds: u32, runs: Vec<Run>) -> Session {
    Session {
        date: "2026-12-22".into(),
        release: true,
        seconds,
        machine,
        runs,
    }
}

#[test]
fn the_results_file_and_the_rows() {
    let s = session(reference(), 10, all_runs(8));
    let toml = s.to_toml();
    let head = "date = \"2026-12-22\"\nevidence = true\nrune_rev = \"6e57ad774e94\"\nprofile = \"release\"\nseconds = 10\nscale = 2.0\ncold_start_ms = 120.00\nwarm_start_ms = 120.00\n";
    assert!(toml.starts_with(head), "{toml}");
    assert!(
        toml.contains("[machine]\nmodel = \"Mac14,15\"\nchip = \"Apple M2\"\nmemory_gb = 16\n")
    );
    assert!(toml.contains("[[workload]]\nid = \"chart-hover\"\nframes = 1800\nframes_per_s = 60.0\np50_ms = 8.00\np95_ms = 8.00\np99_ms = 8.00\ncpu_percent = 50.0\nmemory_peak_mb = 2.0\nwithin_target = \"yes\"\n"), "{toml}");
    assert_eq!(toml.matches("[[workload]]").count(), 5);
    assert_eq!(toml.matches("within_target = \"no target\"").count(), 1);
    let rows = s.rows();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows[0],
        "| 2026-12-22 | 6e57ad774e94 | chart-hover | 60.0 | 8.00 | 8.00 | 8.00 | 50.0 | 2.0 | 120.00 | 120.00 | yes |"
    );
}

#[test]
fn a_missed_target_and_a_workload_without_frames() {
    let mut runs = all_runs(17);
    for r in &mut runs[3..6] {
        r.failed = true;
    }
    let s = session(reference(), 10, runs);
    let toml = s.to_toml();
    assert!(!s.evidence());
    assert!(toml.contains("within_target = \"no\"\n"));
    assert!(
        toml.contains("id = \"chart-zoom\"\nframes = 0\nwithin_target = \"no data\"\n"),
        "{toml}"
    );
}

#[test]
fn a_workload_that_drops_frames_is_not_within_target() {
    let of = |frames: usize| {
        let mut runs = all_runs(5);
        for r in &mut runs {
            r.frames.truncate(frames);
        }
        session(reference(), 10, runs).to_toml()
    };
    let slow = of(400);
    assert!(
        slow.contains("frames_per_s = 40.0\np50_ms = 5.00\n"),
        "{slow}"
    );
    assert_eq!(slow.matches("within_target = \"no\"").count(), 4);
    assert_eq!(of(570).matches("within_target = \"yes\"").count(), 4);
    assert_eq!(of(569).matches("within_target = \"no\"").count(), 4);
}

#[test]
fn frames_per_second_are_of_the_runs_that_succeeded() {
    let mut runs = all_runs(5);
    runs[0].failed = true;
    let toml = session(reference(), 10, runs).to_toml();
    assert!(
        toml.contains("id = \"chart-hover\"\nframes = 1200\nframes_per_s = 60.0\n"),
        "{toml}"
    );
}

#[test]
fn evidence_needs_every_condition() {
    assert!(session(reference(), 10, all_runs(8)).evidence());
    assert!(!session(reference(), 9, all_runs(8)).evidence());
    assert!(!session(Machine::default(), 10, all_runs(8)).evidence());
    let mut debug = session(reference(), 10, all_runs(8));
    debug.release = false;
    assert!(!debug.evidence());
    assert!(!session(reference(), 10, all_runs(8)[1..].to_vec()).evidence());
    let other = |change: fn(&mut Machine)| {
        let mut m = reference();
        change(&mut m);
        session(m, 10, all_runs(8)).evidence()
    };
    assert!(!other(|m| m.model = Some("Mac15,3".into())));
    assert!(!other(|m| m.memory_gb = Some(8)));
    assert!(!other(|m| m.display = Some("external")));
    assert!(!other(|m| m.uptime_min = None));
    let unknown = session(Machine::default(), 10, all_runs(8)).to_toml();
    assert!(
        unknown.contains("model = \"unknown\"") && unknown.contains("uptime_min = \"unknown\"")
    );
}

#[test]
fn dates_in_utc() {
    assert_eq!(
        civil(0),
        ("1970-01-01".to_owned(), "1970-01-01T000000Z".to_owned())
    );
    assert_eq!(civil(1_709_251_199).1, "2024-02-29T235959Z");
    assert_eq!(civil(1_798_761_600).0, "2027-01-01");
}

#[test]
fn paths_are_removed_from_logs_and_messages() {
    let log = "{\"t\":1,\"build\":2,\"asked\":[\"/home/somebody/x.rs:3\"],\"wakers\":[\"/Users/somebody/y.rs:4 0ms\"],\"why\":\"/home/somebody/z\",\"loops\":[\"C:\\\\Users\\\\somebody\"]}\nbroken /home/somebody\n";
    let clean = sanitize_log(log);
    assert!(!clean.contains("somebody"), "{clean}");
    assert!(clean.contains("\"build\":2") && clean.contains("\"t\":1"));
    assert_eq!(clean.lines().count(), 1);
    let message =
        redact("panicked at /Users/somebody/a.rs:1:2: 'x' (\"/home/somebody/b\") path=/tmp/c ok");
    assert!(
        !message.contains("somebody") && !message.contains("/tmp"),
        "{message}"
    );
    assert!(message.starts_with("panicked at <path>") && message.ends_with("ok"));
}
