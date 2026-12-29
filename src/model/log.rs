//! Module `model.log`: lines that arrive one after the other, with a limit, a filter and a search
//! (`log-view`).
//!
//! The oldest lines make room for new ones. A line is cleaned when it arrives: what steers a terminal
//! is taken out, and what a reader could miss is shown by its code.

mod clean;
mod find;
mod lines;
#[cfg(test)]
mod tests;

pub(crate) use find::LETTERS;
pub use find::matches;
pub use lines::{Log, LogFilter};

use std::fmt;

use clean::{clean, one_line};

/// How much a line matters, from the least to the most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Every step of a program.
    #[default]
    Trace,
    /// What helps to find a fault.
    Debug,
    /// What happens as planned.
    Info,
    /// What may become a fault.
    Warning,
    /// A fault.
    Error,
}

impl LogLevel {
    /// All, from the least to the most.
    pub const ALL: [LogLevel; 5] = [
        LogLevel::Trace,
        LogLevel::Debug,
        LogLevel::Info,
        LogLevel::Warning,
        LogLevel::Error,
    ];
}

/// A line as the host got it. It may come from anyone. Its debug output does not contain its texts.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct LogEntry {
    /// How much it matters.
    pub level: LogLevel,
    /// When it was written, as the host wants it to be read; empty if that is not known.
    pub time: String,
    /// What wrote it, such as a service; empty if that is not known.
    pub source: String,
    /// What it says. It may have several lines, such as those of a stack trace.
    pub text: String,
}

impl fmt::Debug for LogEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogEntry")
            .field("level", &self.level)
            .field("bytes", &self.text.len())
            .finish_non_exhaustive()
    }
}

impl LogEntry {
    /// A line without a time and a source.
    pub fn new(level: LogLevel, text: impl Into<String>) -> LogEntry {
        LogEntry {
            level,
            text: text.into(),
            ..LogEntry::default()
        }
    }

    /// When it was written.
    #[must_use]
    pub fn time(mut self, time: impl Into<String>) -> LogEntry {
        self.time = time.into();
        self
    }

    /// What wrote it.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> LogEntry {
        self.source = source.into();
        self
    }
}

/// The most that a log keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogLimits {
    /// Lines. With one more, the oldest goes.
    pub lines: usize,
    /// Bytes of all lines together, as they are shown. With more, the oldest go.
    pub bytes: usize,
    /// Bytes of the text of one entry as it arrives. What is longer is cut, and the line says so.
    pub entry_bytes: usize,
}

impl Default for LogLimits {
    fn default() -> LogLimits {
        LogLimits {
            lines: 20_000,
            bytes: 16_777_216,
            entry_bytes: 16_384,
        }
    }
}

/// The most bytes of a time and of a source.
const SHORT: usize = 200;

/// A line of a log. Its debug output does not contain its texts.
#[derive(Clone, PartialEq, Eq)]
pub struct LogLine {
    number: u64,
    level: LogLevel,
    time: String,
    source: String,
    text: String,
    first: usize,
    cut: usize,
}

impl fmt::Debug for LogLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogLine")
            .field("number", &self.number)
            .field("level", &self.level)
            .field("bytes", &self.text.len())
            .finish_non_exhaustive()
    }
}

impl LogLine {
    fn new(number: u64, entry: &LogEntry, most: usize) -> LogLine {
        let kept = upto(&entry.text, most);
        let text = clean(kept);
        LogLine {
            number,
            level: entry.level,
            time: one_line(upto(&entry.time, SHORT)),
            source: one_line(upto(&entry.source, SHORT)),
            first: text.find('\n').unwrap_or(text.len()),
            text,
            cut: entry.text.len() - kept.len(),
        }
    }

    fn bytes(&self) -> usize {
        self.time.len() + self.source.len() + self.text.len()
    }

    /// Its number, from 1 for the first line that ever arrived. It never changes.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// How much it matters.
    pub fn level(&self) -> LogLevel {
        self.level
    }

    /// When it was written.
    pub fn time(&self) -> &str {
        &self.time
    }

    /// What wrote it.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The whole text, cleaned.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The first line of the text.
    pub fn first(&self) -> &str {
        self.text.get(..self.first).unwrap_or_default()
    }

    /// How many lines the text has after the first.
    pub fn more(&self) -> usize {
        self.text.matches('\n').count()
    }

    /// How many bytes were cut off because of [`LogLimits::entry_bytes`].
    pub fn cut(&self) -> usize {
        self.cut
    }
}

/// The start of a text, of at most `most` bytes and whole characters.
fn upto(text: &str, most: usize) -> &str {
    let mut end = most.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
