use crate::figures::{Frame, counted, cpu_percent, median, memory_mb, parse_log, percentile};

const S: u64 = 1_000_000_000;
const MS: u64 = 1_000_000;

fn line(t: u64, build: u64) -> String {
    format!(
        r#"{{"t":{t},"input":1,"wake":2,"prebuild":3,"build":{build},"upload":5,"encode":6,"submit":7,"acquire":1000,"present":1000,"total":9999}}"#
    )
}

#[test]
fn a_frame_time_leaves_out_the_waits_and_the_wake() {
    let log = format!("{}\n{{\"t\":1}}\nnot json\n{}\n", line(5, 10), line(9, 100));
    let frames = parse_log(&log);
    assert_eq!(
        frames,
        [Frame { t: 5, time: 32 }, Frame { t: 9, time: 122 }]
    );
}

/// On macOS Rune draws inside a wake, so the `wake` of a line holds the whole frame before it,
/// the wait for the display included.
#[test]
fn a_log_like_the_macs_counts_each_frame_once() {
    let mac = |wake: [u64; 2]| {
        format!(
            "{}\n{}\n",
            format_args!(
                r#"{{"t":1000000,"inputs":0,"input":0,"wakes":1,"wake":{},"prebuild":40000,"acquire":9000000,"build":3000000,"upload":200000,"encode":300000,"submit":100000,"present":4000000,"total":16640000}}"#,
                wake[0]
            ),
            format_args!(
                r#"{{"t":17660000,"inputs":0,"input":0,"wakes":1,"wake":{},"prebuild":40000,"acquire":9100000,"build":3100000,"upload":200000,"encode":300000,"submit":100000,"present":3900000,"total":16640000}}"#,
                wake[1]
            ),
        )
    };
    let times: Vec<u64> = parse_log(&mac([0, 16_660_000]))
        .iter()
        .map(|f| f.time)
        .collect();
    assert_eq!(times, [3_640_000, 3_740_000]);
    assert_eq!(parse_log(&mac([5, 900_000_000])), parse_log(&mac([0, 0])));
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
