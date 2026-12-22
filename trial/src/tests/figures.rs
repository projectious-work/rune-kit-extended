use crate::figures::{Frame, counted, cpu_percent, median, memory_mb, parse_log, percentile};

const S: u64 = 1_000_000_000;
const MS: u64 = 1_000_000;

fn line(t: u64, build: u64) -> String {
    format!(
        r#"{{"t":{t},"input":1,"wake":2,"prebuild":3,"build":{build},"upload":5,"encode":6,"submit":7,"acquire":1000,"present":1000,"total":9999}}"#
    )
}

#[test]
fn a_frame_time_leaves_out_the_waits_for_the_display() {
    let log = format!("{}\n{{\"t\":1}}\nnot json\n{}\n", line(5, 10), line(9, 100));
    let frames = parse_log(&log);
    assert_eq!(
        frames,
        [Frame { t: 5, time: 34 }, Frame { t: 9, time: 124 }]
    );
}

#[test]
fn only_frames_after_the_warm_up_and_within_the_seconds_count() {
    let frame = |t: u64| Frame {
        t: 7 * S + t,
        time: t,
    };
    let frames: Vec<Frame> = [0, 2 * S - 1, 2 * S, 3 * S, 4 * S - 1, 4 * S]
        .into_iter()
        .map(frame)
        .collect();
    assert_eq!(counted(&frames, 2), [2 * S, 3 * S, 4 * S - 1]);
    assert!(counted(&[], 2).is_empty());
}

#[test]
fn percentiles_use_the_nearest_rank() {
    let times: Vec<u64> = (1..=100).map(|n| n * MS).collect();
    assert_eq!(percentile(&times, 50), Some(50 * MS));
    assert_eq!(percentile(&times, 95), Some(95 * MS));
    assert_eq!(percentile(&times, 99), Some(99 * MS));
    assert_eq!(percentile(&[4], 50), Some(4));
    assert_eq!(percentile(&[1, 2, 3], 95), Some(3));
    assert_eq!(percentile(&[], 95), None);
}

#[test]
fn processor_memory_and_start_figures() {
    assert_eq!(
        cpu_percent(&[(500.0, 1000.0), (1000.0, 2000.0)]),
        Some(50.0)
    );
    assert_eq!(cpu_percent(&[]), None);
    assert_eq!(memory_mb(&[1_048_576, 3_145_728]), Some(3.0));
    assert_eq!(memory_mb(&[]), None);
    assert_eq!(median(&[5.0, 1.0, 3.0]), Some(3.0));
    assert_eq!(median(&[4.0, 2.0]), Some(3.0));
    assert_eq!(median(&[]), None);
}
