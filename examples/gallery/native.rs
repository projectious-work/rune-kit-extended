//! The command line, the file and the measurements of the native gallery (`GAL-031`, `GAL-036`,
//! `GAL-039`, `GAL-041`), and the access for scripts (`OUC-010`).

use crate::app::{self, Log};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

/// The longest text of `--host`, in characters.
const HOST_MOST: usize = 200;

/// The usage text.
pub const USAGE: &str =
    "usage: gallery [--record <file> [--standard-test] [--host <text>]] [--control <socket>]
  --record <file>   record to a new file until the gallery is closed; its folder must exist
  --standard-test   play the standard test, then quit; only with --record
  --host <text>     describe the computer in the recording; only with --record.
                    At most 200 characters, written into the recording as given.
  --control <socket>  let programs of the same user read and use the gallery through this socket;
                    only in a debug build";

/// What the command line asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The file of the recording.
    pub record: Option<PathBuf>,
    /// Whether to play the standard test.
    pub standard_test: bool,
    /// The description of the computer.
    pub host: Option<String>,
    /// The socket for scripts and agents.
    pub control: Option<String>,
}

impl Options {
    /// What Rune has to know of it.
    #[must_use]
    pub fn for_rune(&self) -> Vec<String> {
        let socket = self.control.iter();
        socket
            .flat_map(|s| ["--inspect-socket".to_owned(), s.clone()])
            .collect()
    }
}

/// Reads the arguments after the program's name; `Ok(None)` asks for the usage text.
///
/// # Errors
///
/// What is wrong with the arguments.
pub fn parse(arguments: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut options = Options::default();
    let mut arguments = arguments;
    while let Some(argument) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "-h" | "--help" => return Ok(None),
            "--record" if options.record.is_none() => options.record = Some(value()?.into()),
            "--host" if options.host.is_none() => {
                let host = value()?;
                if host.chars().count() > HOST_MOST {
                    return Err(format!("--host takes at most {HOST_MOST} characters"));
                }
                options.host = Some(host);
            }
            "--control" if options.control.is_none() => options.control = Some(value()?),
            "--standard-test" if !options.standard_test => options.standard_test = true,
            _ => return Err(format!("unknown or repeated option {argument}")),
        }
    }
    if options.record.is_none() && (options.standard_test || options.host.is_some()) {
        return Err("--standard-test and --host need --record".to_owned());
    }
    Ok(Some(options))
}

/// Creates the file of the recording; an existing file is never overwritten.
///
/// # Errors
///
/// Why the file cannot be made.
// The gallery is a host that writes its own file, not the library of RKA-055.
#[allow(clippy::disallowed_methods)]
pub fn create(log: &Log, path: &PathBuf) -> std::io::Result<()> {
    let file = OpenOptions::new().write(true).create_new(true).open(path)?;
    log.write_to(Box::new(file));
    Ok(())
}

/// Processor time and memory once a second.
struct Sampler {
    before: Duration,
    next: f64,
    peak: f64,
}

impl Sampler {
    fn new() -> Sampler {
        Sampler {
            before: procwatch::usage().cpu_time.unwrap_or_default(),
            next: 1.0,
            peak: 0.0,
        }
    }

    fn sample(&mut self, log: &Log, t: f64) {
        if t < self.next {
            return;
        }
        self.next = t.floor() + 1.0;
        let usage = procwatch::usage();
        let cpu = usage
            .cpu_time
            .map(|now| now.saturating_sub(self.before).as_secs_f64());
        // The footprint on macOS, else the resident memory, in MB of 1,000,000 bytes.
        let memory = usage
            .footprint
            .or(usage.resident)
            .map(|bytes| bytes as f64 / 1e6);
        self.peak = memory.map_or(self.peak, |m| self.peak.max(m));
        log.sample(cpu, memory, memory.map(|_| self.peak));
    }
}

/// Samples and writes from a thread of its own, so that the file is complete up to a moment
/// before a crash, also while the window rests or hangs.
#[allow(clippy::disallowed_methods)]
pub fn write_in_background(log: Log) {
    let mut sampler = Sampler::new();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(250));
            if let Some(t) = log.elapsed() {
                sampler.sample(&log, t);
                log.tick();
            }
            log.flush();
        }
    });
}

/// Records a panic before the process ends.
pub fn record_panics(log: Log) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("panic");
        // The file name only: a path could name the user.
        let file = info
            .location()
            .and_then(|l| l.file().rsplit(['/', '\\']).next());
        log.panic(serde_json::json!({
            "message": app::redact(message),
            "file": file,
            "line": info.location().map(std::panic::Location::line),
        }));
        before(info);
    }));
}

/// Prints to standard error; there is nothing to do if that fails.
pub fn complain(message: &str) {
    let _ = writeln!(std::io::stderr(), "gallery: {message}");
}
