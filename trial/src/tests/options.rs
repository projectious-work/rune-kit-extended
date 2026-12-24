use crate::options::{Command, USAGE, parse};
use crate::workload::Workload;

fn args(text: &str) -> Result<Command, String> {
    parse(
        &text
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>(),
    )
}

#[test]
fn commands_and_their_seconds() {
    assert_eq!(args("measure"), Ok(Command::Measure { seconds: 10 }));
    assert_eq!(
        args("measure --seconds 60"),
        Ok(Command::Measure { seconds: 60 })
    );
    let workload = Workload::GanttDrag;
    assert_eq!(
        args("run gantt-drag --seconds 1"),
        Ok(Command::Run {
            workload,
            seconds: 1
        })
    );
}

#[test]
fn everything_else_is_a_usage_error() {
    for wrong in [
        "",
        "nothing",
        "run",
        "run no-such",
        "measure extra",
        "measure --seconds",
        "measure --seconds 0",
        "measure --seconds 61",
        "measure --seconds 1.5",
        "measure --seconds -1",
        "measure --fast",
        "measure --seconds 1 --seconds 2",
        "run chart-zoom chart-hover",
        "--seconds 1 measure",
    ] {
        assert!(args(wrong).is_err(), "{wrong:?}");
    }
    assert!(USAGE.contains("measure") && USAGE.contains("run <workload>"));
}
