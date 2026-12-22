use std::path::{Path, PathBuf};

use crate::machine::Machine;
use crate::measure::{Child, measure_with};

/// A directory of this test's own under the build folder.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-output")
        .join(format!("{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn fixture_log(path: &Path) {
    let line = |t: u64| {
        format!(
            "{{\"t\":{t},\"input\":0,\"wake\":0,\"prebuild\":0,\"build\":1000000,\"upload\":0,\"encode\":0,\"submit\":0,\"asked\":[\"/home/somebody/a.rs:1\"]}}\n"
        )
    };
    std::fs::write(path, format!("{}{}", line(0), line(2_000_000_001))).ok();
}

fn child(exit_ok: bool) -> Child {
    let report = "trial-child {\"start_ms\":100.0,\"wall_ms\":1000.0,\"cpu_ms\":250.0,\"memory_bytes\":1048576,\"scale\":1.0}\n";
    Child {
        ok: exit_ok,
        stdout: report.into(),
    }
}

#[test]
fn all_fifteen_runs_are_recorded() {
    let dir = scratch("all");
    let mut calls = Vec::new();
    let session = measure_with(
        &dir,
        "2026-12-22".into(),
        1,
        Machine::default(),
        |w, log| {
            calls.push(w.id());
            fixture_log(log);
            child(true)
        },
    );
    assert_eq!(calls.len(), 15);
    assert!(
        session
            .runs
            .iter()
            .all(|r| !r.failed && r.frames == [1_000_000])
    );
    assert!(session.to_toml().contains("evidence = false"));
    let log = std::fs::read_to_string(dir.join("chart-history-3.jsonl")).unwrap_or_default();
    assert!(
        log.contains("\"build\"") && !log.contains("somebody"),
        "{log}"
    );
}

#[test]
fn a_killed_child_or_an_empty_log_fails_its_run_and_the_rest_goes_on() {
    let dir = scratch("killed");
    let mut n = 0;
    let session = measure_with(
        &dir,
        "2026-12-22".into(),
        1,
        Machine::default(),
        |_, log| {
            n += 1;
            if n != 3 {
                fixture_log(log);
            }
            child(n != 2)
        },
    );
    assert_eq!(n, 15);
    let failed: Vec<usize> = (0..15).filter(|&i| session.runs[i].failed).collect();
    assert_eq!(failed, [1, 2]);
    assert!(session.failed());
}

#[test]
fn a_time_that_cannot_be_read_is_left_out_not_counted_as_zero() {
    let report = |fields: &str| Child {
        ok: true,
        stdout: format!("trial-child {{{fields},\"memory_bytes\":1048576,\"scale\":1.0}}\n"),
    };
    let full = "\"start_ms\":100.0,\"wall_ms\":1000.0,\"cpu_ms\":250.0";
    let measured = |name: &str, readable: &dyn Fn(usize) -> &'static str| {
        let dir = scratch(name);
        let mut n = 0;
        let session = measure_with(
            &dir,
            "2026-12-22".into(),
            1,
            Machine::default(),
            |_, log| {
                fixture_log(log);
                n += 1;
                report(readable(n))
            },
        );
        assert!(!session.failed());
        (session.to_toml(), session.rows())
    };
    // The cold start and one run of each pair of figures cannot be read.
    let (toml, _) = measured("partly", &|n| match n {
        1 => "\"start_ms\":null,\"wall_ms\":1000.0,\"cpu_ms\":null",
        2 => "\"start_ms\":300.0,\"cpu_ms\":900.0",
        _ => full,
    });
    assert!(!toml.contains("cold_start_ms"), "{toml}");
    assert!(toml.contains("warm_start_ms = 100.00\n"), "{toml}");
    assert_eq!(toml.matches("cpu_percent = 25.0\n").count(), 5, "{toml}");
    // Without any value the figure is omitted, and is - in a row.
    let (toml, rows) = measured("never", &|_| "\"wall_ms\":1000.0");
    for name in ["cpu_percent", "cold_start_ms", "warm_start_ms"] {
        assert!(!toml.contains(name), "{toml}");
    }
    assert!(rows[0].contains("| - | 1.0 | - | - |"), "{}", rows[0]);
}

/// Without a service to ask, as in the container, `measure` goes on (`RTR-058`).
#[test]
#[cfg(target_os = "linux")]
fn a_display_that_cannot_be_kept_awake_does_not_stop_a_session() {
    assert!(crate::measure::keep_display_awake().is_none());
}
