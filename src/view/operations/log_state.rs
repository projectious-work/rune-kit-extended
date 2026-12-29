//! What a log view remembers.

use rune::{ScrollPos, TextEdit, Tx};

use crate::model::log::{Log, LogEntry, LogFilter, LogLevel, LogLimits};

/// What the user changed in a log view.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogEvent {
    /// Another line is selected, or none. The number is that of [`Log::line`].
    Selected(Option<u64>),
    /// Other lines are shown.
    Filtered(LogFilter),
}

/// The state of a [`LogView`](super::LogView). The host keeps it and adds the lines.
pub struct LogState {
    pub(super) key: String,
    log: Log,
    pub(super) query: TextEdit,
    pub(super) selected: Option<u64>,
    /// Whether the newest line is in view, so that the next one will be too.
    pub(super) following: bool,
    /// How many lines had arrived when the user left the end.
    left_at: u64,
}

impl LogState {
    /// An empty log. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>, limits: LogLimits) -> LogState {
        LogState {
            key: key.into(),
            log: Log::new(limits),
            query: TextEdit::new(""),
            selected: None,
            following: true,
            left_at: 0,
        }
    }

    /// Adds a line and gives its number.
    pub fn push(&mut self, entry: &LogEntry) -> u64 {
        let number = self.log.push(entry);
        self.keep_selection();
        number
    }

    /// Removes every line.
    pub fn clear(&mut self) {
        self.log.clear();
        self.selected = None;
        self.following = true;
    }

    /// The lines.
    pub fn log(&self) -> &Log {
        &self.log
    }

    /// Shows other lines. The search field shows the query.
    pub fn set_filter(&mut self, filter: LogFilter) {
        if self.query.text != filter.query {
            self.query = TextEdit::new(filter.query.clone());
        }
        self.log.set_filter(filter);
        self.keep_selection();
    }

    /// The number of the selected line.
    pub fn selected(&self) -> Option<u64> {
        self.selected
    }

    /// Selects a line that is shown, or none.
    pub fn select(&mut self, number: Option<u64>) {
        self.selected = number;
        self.keep_selection();
    }

    /// Whether the view shows each new line as it arrives. It does until the user looks back.
    pub fn is_following(&self) -> bool {
        self.following
    }

    /// A selected line that is gone or hidden is not selected any more.
    fn keep_selection(&mut self) {
        if self.place().is_none() {
            self.selected = None;
        }
    }

    /// Where the selected line is among the shown ones.
    pub(super) fn place(&self) -> Option<usize> {
        self.log.shown().binary_search(&self.selected?).ok()
    }

    /// How many shown lines arrived since the user looks back.
    pub(super) fn unseen(&self) -> usize {
        if self.following {
            return 0;
        }
        let shown = self.log.shown();
        shown.len() - shown.partition_point(|number| *number <= self.left_at)
    }

    /// Notes whether the end is in view. It says whether that changed.
    pub(super) fn scrolled(&mut self, at: ScrollPos, row: f32) -> bool {
        let end = at.max[1] - at.offset[1] <= row / 2.0;
        if end == self.following {
            return false;
        }
        self.following = end;
        self.left_at = self.log.arrived();
        true
    }

    /// The match where the search stands: the selected line, if it is one.
    pub(super) fn match_place(&self) -> Option<usize> {
        self.log.found().binary_search(&self.selected?).ok()
    }

    /// The match after or before the selected line; after the last comes the first.
    pub(super) fn next_match(&self, forward: bool) -> Option<u64> {
        let found = self.log.found();
        let last = found.len().checked_sub(1)?;
        let at = match self.selected {
            // The newest match is the nearest to what the user sees at the end of a log.
            None => last,
            Some(number) if forward => {
                let after = found.partition_point(|n| *n <= number);
                if after > last { 0 } else { after }
            }
            Some(number) => match found.partition_point(|n| *n < number) {
                0 => last,
                before => before - 1,
            },
        };
        found.get(at).copied()
    }

    /// The filter with another part.
    pub(super) fn changed(&self, change: impl FnOnce(&mut LogFilter)) -> LogFilter {
        let mut filter = self.log.filter().clone();
        change(&mut filter);
        filter
    }

    pub(super) fn show_selected(&self, tx: &mut Tx) {
        if let Some(number) = self.selected {
            let line = line_key(&self.key, number);
            tx.scroll_center_unless_visible_in(scroll_key(&self.key), line);
        }
    }
}

pub(super) fn scroll_key(key: &str) -> String {
    format!("{key}/lines")
}

pub(super) fn line_key(key: &str, number: u64) -> String {
    format!("{key}/line/{number}")
}

/// The least levels that the user can choose, in the order of the control.
pub(super) const LEAST: [LogLevel; 4] = [
    LogLevel::Trace,
    LogLevel::Info,
    LogLevel::Warning,
    LogLevel::Error,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> LogState {
        let mut state = LogState::new("log", LogLimits::default());
        for text in ["one", "two", "one", "two", "one"] {
            state.push(&LogEntry::new(LogLevel::Info, text));
        }
        state
    }

    #[test]
    fn log022_the_search_goes_round_from_the_selected_line() {
        let mut state = state();
        assert_eq!(state.next_match(true), None);
        let filter = state.changed(|f| f.query = "one".into());
        state.set_filter(filter);
        assert_eq!(state.query.text, "one");
        assert_eq!(state.next_match(true), Some(5), "the newest first");
        for (from, after, before) in [(5, 1, 3), (1, 3, 5), (2, 3, 1), (4, 5, 3)] {
            state.select(Some(from));
            assert_eq!(state.next_match(true), Some(after), "after {from}");
            assert_eq!(state.next_match(false), Some(before), "before {from}");
        }
    }

    #[test]
    fn log021_a_line_that_goes_is_not_selected_any_more() {
        let mut state = state();
        state.select(Some(2));
        assert_eq!(state.selected(), Some(2));
        let filter = state.changed(|f| f.least = LogLevel::Error);
        state.set_filter(filter);
        assert_eq!(state.selected(), None);
        state.select(Some(2));
        assert_eq!(state.selected(), None, "it is hidden");
    }
}
