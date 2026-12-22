//! The measuring program of the rendering trial (`rendering-trial@v1`): plays five workloads on
//! one [`rune_kit_extended::view::render::PlotSurface`] and records frame times, processor,
//! memory and start-up figures. `trial/README.md` says how to use it.

#![forbid(unsafe_code)]
// The root's clippy.toml keeps the library away from files, processes and clocks; this program
// is the tool that uses them, within what RTR-072 allows.
#![allow(clippy::disallowed_methods)]

mod figures;
mod machine;
mod measure;
mod options;
mod results;
mod scenario;
mod window;
mod workload;

#[cfg(test)]
mod tests;

use std::process::ExitCode;
use std::time::Instant;

use options::Command;

fn main() -> ExitCode {
    let start = Instant::now();
    // A panic message names source files, which lie below the user's home (`RTR-073`).
    std::panic::set_hook(Box::new(|panic| {
        eprintln!("rendering-trial: {}", results::redact(&panic.to_string()));
    }));
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let outcome = match options::parse(&args) {
        Ok(Command::Run { workload, seconds }) => window::run(workload, seconds, start),
        Ok(Command::Measure { seconds }) => measure::measure(seconds),
        Err(problem) => {
            eprintln!("rendering-trial: {problem}\n{}", options::USAGE);
            return ExitCode::from(2);
        }
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(problem) => {
            eprintln!("rendering-trial: {}", results::redact(&problem));
            ExitCode::from(1)
        }
    }
}
