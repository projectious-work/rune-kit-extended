//! Periods that arrive, and following them (`LIV-040` to `LIV-043`). The data are computed as
//! for a new chart, so the work of one call grows with the periods held.

use super::FinancialState;
use crate::model::base::ModelError;
use crate::model::chart::{Appended, FinancialSummary, Period};

/// What a live chart of prices keeps.
#[derive(Clone, Debug, Default)]
pub(in crate::view::charts) struct Following {
    /// The most periods kept.
    history: Option<usize>,
    /// Whether the user paused it with its toggle; then even a view of the last period stays.
    pub(super) paused: bool,
    /// The time of the period that an open readout stays on (`LIV-031`).
    pub(in crate::view::charts) held: Option<i64>,
    /// The summary for assistive technology, which does not change with each call (`LIV-051`).
    told: Option<FinancialSummary>,
}

impl FinancialState {
    /// Keeps at most `history` periods from now on, or all, and makes the chart live: it shows
    /// its toggle for following.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a history of 0; then nothing changes.
    pub fn set_history(&mut self, history: Option<usize>) -> Result<(), ModelError> {
        if history == Some(0) {
            return Err(ModelError::InvalidDomain);
        }
        self.live().history = history;
        self.update(&[]).map(|_| ())
    }

    /// Whether the chart shows its toggle for following.
    pub fn is_live(&self) -> bool {
        self.following.is_some()
    }

    fn live(&mut self) -> &mut Following {
        let summary = &self.summary;
        self.following.get_or_insert_with(|| Following {
            told: Some(summary.clone()),
            ..Following::default()
        })
    }

    /// Takes periods as they arrive: one at a known time replaces that period, any other is put
    /// in the order of time (`LIV-040`). A window that holds the last period follows the new
    /// end, any other keeps its periods; a drag goes on.
    ///
    /// # Errors
    ///
    /// The first error of the periods given, as [`FinancialSpec::check`]; then nothing changes.
    ///
    /// [`FinancialSpec::check`]: crate::model::chart::FinancialSpec::check
    pub fn update(&mut self, periods: &[Period]) -> Result<Appended, ModelError> {
        let history = self.following.as_ref().and_then(|f| f.history);
        let (spec, done) = self.spec.merged(periods, history)?;
        let held = self.pointed_time();
        let fresh = self.spec.periods().is_empty();
        let live = self.live();
        live.held = live.held.or(held);
        let seen = self.seen();
        let current = self.current_time();
        self.closes.follow(&self.spec, &spec, periods);
        self.places = self.closes.most();
        self.take(spec);
        // The data were checked above, so the layers of the plots can be made.
        self.redraw()?;
        let x = seen.and_then(|seen| self.kept_window(&seen));
        let x = x.unwrap_or_else(|| self.full());
        self.fit(x);
        self.current = current.and_then(|time| self.period_at(time));
        if fresh {
            self.retell();
        }
        Ok(done)
    }

    /// Whether the window moves with new periods: the last one is in view and the toggle did not
    /// pause it.
    pub fn follows(&self) -> bool {
        let paused = self.following.as_ref().is_some_and(|f| f.paused);
        let count = self.spec.periods().len();
        let at_end = self
            .shown_periods()
            .is_none_or(|(_, last)| last + 1 == count);
        !paused && at_end
    }

    /// Follows the latest periods again, with the width of the window as it is, or pauses.
    pub fn set_follow(&mut self, on: bool) {
        self.live().paused = !on;
        if on {
            let x = self.x();
            let end = self.full().end();
            if let Ok(moved) = crate::model::plot::Window::new(end - (x.end() - x.start()), end) {
                self.fit(moved);
            }
        }
        self.retell();
    }

    /// The periods after the last one in view; 0 while the chart follows.
    pub fn unseen(&self) -> usize {
        if self.follows() {
            return 0;
        }
        let count = self.spec.periods().len();
        self.shown_periods()
            .map_or(0, |(_, last)| count.saturating_sub(last + 1))
    }

    /// Ends the pause of the toggle.
    pub(in crate::view::charts) fn unpause(&mut self) {
        if let Some(following) = &mut self.following {
            following.paused = false;
        }
    }

    /// Lets the readout follow the pointer again.
    pub(in crate::view::charts) fn release_readout(&mut self) {
        if let Some(following) = &mut self.following {
            following.held = None;
        }
    }

    /// Takes the summary of now for assistive technology.
    pub(in crate::view::charts) fn retell(&mut self) {
        if let Some(following) = &mut self.following {
            following.told = Some(self.summary.clone());
        }
    }

    /// The summary that the chart is described with.
    pub(in crate::view::charts) fn described(&self) -> &FinancialSummary {
        let told = self.following.as_ref().and_then(|f| f.told.as_ref());
        told.unwrap_or(&self.summary)
    }
}
