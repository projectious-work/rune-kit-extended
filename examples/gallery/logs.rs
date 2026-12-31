//! The page `logs`: the lines of a made-up shop as they arrive (`log-view@v1`). The gallery makes them
//! at the pace of the frames that Rune draws; it reads no file and no clock.

use rune::El;
use rune_kit_extended::model::log::{LogEntry, LogLevel, LogLimits};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::operations::{LogState, LogView};

use super::patterns::button;
use super::{Gallery, layout};

/// How many lines arrive in a second.
const RATE: f64 = 6.0;
/// The most time that one frame makes up for: a window that was hidden does not catch up.
const LONGEST_STEP: f64 = 0.25;
/// The lines that are there from the start.
const START: usize = 400;

/// The state of the page.
pub struct Logs {
    state: LogState,
    running: bool,
    clock: Option<f64>,
    due: f64,
    made: usize,
}

/// The time of a line: three lines a second, from nine o'clock.
fn time(number: usize) -> String {
    let seconds = number / 3;
    let (hours, minutes) = (9 + seconds / 3_600, seconds / 60 % 60);
    format!(
        "{hours:02}:{minutes:02}:{:02}.{:03}",
        seconds % 60,
        number % 3 * 333
    )
}

/// A line of the shop. Every so often something goes wrong.
fn line(number: usize) -> LogEntry {
    let order = 4_000 + number;
    let (level, source, text) = match number % 23 {
        7 => (
            LogLevel::Warning,
            "payment",
            format!("The bank answered after {} ms", 900 + number % 700),
        ),
        15 => (
            LogLevel::Error,
            "mail",
            format!(
                "The receipt of order {order} was not sent\n  caused by: no answer from mail.example\n  at send (mail/outbox.rs:88)\n  at run (mail/worker.rs:41)"
            ),
        ),
        2 | 11 | 19 => (
            LogLevel::Debug,
            "stock",
            format!("Counted {} parts in shelf {}", number % 97, number % 12),
        ),
        n if n % 2 == 0 => (
            LogLevel::Info,
            "shop-web",
            format!("GET /orders/{order} 200 in {} ms", 4 + number % 60),
        ),
        _ => (
            LogLevel::Info,
            "shop-api",
            format!("Order {order} is stored"),
        ),
    };
    LogEntry::new(level, text).time(time(number)).source(source)
}

impl Logs {
    pub fn new() -> Logs {
        let mut logs = Logs {
            state: LogState::new("logs", LogLimits::default()),
            running: false,
            clock: None,
            due: 0.0,
            made: 0,
        };
        logs.make(START);
        logs
    }

    fn make(&mut self, count: usize) {
        for _ in 0..count {
            self.made += 1;
            self.state.push(&line(self.made));
        }
    }

    /// Whether lines arrive, so that the page wants the next frame.
    pub fn running(&self) -> bool {
        self.running
    }

    /// Forgets the time of the last frame, so that no time passes while nobody looks.
    pub fn rest(&mut self) {
        self.clock = None;
    }

    /// Makes the lines that are due at the time of a frame. Whether there were any.
    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| clock - was);
        self.clock = Some(clock);
        self.due += passed.clamp(0.0, LONGEST_STEP) * RATE;
        let mut came = false;
        while self.due >= 1.0 {
            self.due -= 1.0;
            came = true;
            self.make(1);
        }
        came
    }

    /// Shows the newest error whole.
    fn show_error(&mut self) {
        let log = self.state.log();
        let error = log.lines().rfind(|line| line.level() == LogLevel::Error);
        let number = error.map(|line| line.number());
        self.state.select(number);
    }
}

/// The body of the page. `narrow` is a window without room for columns.
pub(super) fn page(state: &Gallery, k: &Kit, narrow: bool) -> El {
    let logs = &state.logs;
    let label = if logs.running {
        "Hold the lines"
    } else {
        "Let lines arrive"
    };
    let run = button(k, "logs-run", label, |s| s.logs.running = !s.logs.running);
    let error = button(k, "logs-error", "Newest error", |s| s.logs.show_error());
    let clear = button(k, "logs-clear", "Clear", |s| s.logs.state.clear());
    let note = layout::status(k, "logs-note", "Made-up lines of a made-up shop");
    let controls = layout::controls(k, [run, error, clear]);
    let main = LogView::new(
        |s: &Gallery| &s.logs.state,
        |s: &mut Gallery| &mut s.logs.state,
    )
    .compact(narrow)
    .build(state, k);
    layout::told(k, Some(controls), note, main, None)
}
