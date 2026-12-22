//! The command line (`trial.command`).

use crate::workload::Workload;

/// Printed to standard error for a command line that is not understood.
pub const USAGE: &str = "usage: rendering-trial <measure | run <workload>> [--seconds <n>]
  measure          run every workload three times and write trial-results/<time>/
  run <workload>   play one workload in a window: chart-hover, chart-zoom, candles-live,
                   gantt-drag or chart-history
  --seconds <n>    measured seconds per run, a whole number from 1 to 60 (default 10)";

/// What the program is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// All workloads, with results.
    Measure {
        /// Measured seconds per run.
        seconds: u32,
    },
    /// One workload in a window.
    Run {
        /// Which one.
        workload: Workload,
        /// Measured seconds.
        seconds: u32,
    },
}

/// Reads the arguments after the program's name.
pub fn parse(args: &[String]) -> Result<Command, String> {
    let mut words = args.iter().map(String::as_str);
    let command = words.next().ok_or("no command")?;
    let workload = match command {
        "measure" => None,
        "run" => {
            let id = words.next().ok_or("run needs a workload")?;
            Some(Workload::from_id(id).ok_or("unknown workload")?)
        }
        _ => return Err("unknown command".into()),
    };
    let mut seconds = None;
    while let Some(word) = words.next() {
        if word != "--seconds" || seconds.is_some() {
            return Err("unknown or repeated option".into());
        }
        let value = words.next().ok_or("--seconds needs a value")?;
        let n: u32 = value
            .parse()
            .ok()
            .filter(|n| (1..=60).contains(n))
            .ok_or("--seconds takes a whole number from 1 to 60")?;
        seconds = Some(n);
    }
    let seconds = seconds.unwrap_or(10);
    Ok(match workload {
        Some(workload) => Command::Run { workload, seconds },
        None => Command::Measure { seconds },
    })
}
