//! The lines of a log, and which of them pass the filter.

use std::collections::VecDeque;

use super::find::Query;
use super::{LogEntry, LogLevel, LogLimits, LogLine};

/// Which lines are shown, and what is searched for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogFilter {
    /// Shows this level and those that matter more.
    pub least: LogLevel,
    /// Shows the lines of this source only.
    pub source: Option<String>,
    /// Looks for this text in the source and the text of a line, whatever the case.
    pub query: String,
    /// Shows only the lines in which the search finds something. Without a query it has no effect.
    pub only_matches: bool,
}

/// Lines in the order in which they arrived.
#[derive(Clone, Debug, Default)]
pub struct Log {
    limits: LogLimits,
    lines: VecDeque<LogLine>,
    pub(super) bytes: usize,
    arrived: u64,
    counts: [usize; LogLevel::ALL.len()],
    filter: LogFilter,
    query: Query,
    shown: VecDeque<u64>,
    found: VecDeque<u64>,
    revision: u64,
}

impl Log {
    /// An empty log.
    pub fn new(limits: LogLimits) -> Log {
        Log {
            limits,
            ..Log::default()
        }
    }

    /// Adds a line and gives its number. The oldest lines go if there is no more room.
    pub fn push(&mut self, entry: &LogEntry) -> u64 {
        self.arrived += 1;
        self.revision += 1;
        let line = LogLine::new(self.arrived, entry, self.limits.entry_bytes);
        self.bytes += line.bytes();
        self.counts[line.level() as usize] += 1;
        self.sort_in(&line);
        self.lines.push_back(line);
        // One line stays, however small the limits are.
        while self.lines.len() > 1
            && (self.lines.len() > self.limits.lines || self.bytes > self.limits.bytes)
        {
            self.drop_first();
        }
        self.arrived
    }

    fn drop_first(&mut self) {
        let Some(line) = self.lines.pop_front() else {
            return;
        };
        self.bytes -= line.bytes();
        self.counts[line.level() as usize] -= 1;
        for numbers in [&mut self.shown, &mut self.found] {
            if numbers.front() == Some(&line.number()) {
                numbers.pop_front();
            }
        }
    }

    /// Removes every line. The numbers go on.
    pub fn clear(&mut self) {
        self.revision += 1;
        self.lines.clear();
        self.shown.clear();
        self.found.clear();
        self.counts = Default::default();
        self.bytes = 0;
    }

    /// Notes whether a new last line is shown and found.
    fn sort_in(&mut self, line: &LogLine) {
        let filter = &self.filter;
        let of_source = |source: &String| line.source() == source;
        if line.level() < filter.least || !filter.source.as_ref().is_none_or(of_source) {
            return;
        }
        let found = self.query.is_in(line.text()) || self.query.is_in(line.source());
        if found {
            self.found.push_back(line.number());
        }
        if found || self.query.is_empty() || !filter.only_matches {
            self.shown.push_back(line.number());
        }
    }

    /// Shows other lines, also of those that are there already.
    pub fn set_filter(&mut self, filter: LogFilter) {
        if filter == self.filter {
            return;
        }
        self.revision += 1;
        self.query = Query::new(&filter.query);
        self.filter = filter;
        self.shown.clear();
        self.found.clear();
        let lines = std::mem::take(&mut self.lines);
        for line in &lines {
            self.sort_in(line);
        }
        self.lines = lines;
    }

    /// Which lines are shown.
    pub fn filter(&self) -> &LogFilter {
        &self.filter
    }

    /// The line with this number, if it is still there.
    pub fn line(&self, number: u64) -> Option<&LogLine> {
        let first = self.lines.front()?.number();
        self.lines
            .get(usize::try_from(number.checked_sub(first)?).ok()?)
    }

    /// All lines, also those that the filter hides.
    pub fn lines(&self) -> impl DoubleEndedIterator<Item = &LogLine> + ExactSizeIterator {
        self.lines.iter()
    }

    /// The numbers of the lines that pass the filter, from the oldest.
    pub fn shown(&self) -> &VecDeque<u64> {
        &self.shown
    }

    /// The numbers of the shown lines in which the search finds something.
    pub fn found(&self) -> &VecDeque<u64> {
        &self.found
    }

    /// How many lines of a level there are, also of those that the filter hides.
    pub fn count(&self, level: LogLevel) -> usize {
        self.counts[level as usize]
    }

    /// How many lines ever arrived.
    pub fn arrived(&self) -> u64 {
        self.arrived
    }

    /// Grows with each change, so that a view knows whether it has to look again.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}
