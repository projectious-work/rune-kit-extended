//! What a live chart does with appended samples and with following them (`live-charts`).

use super::ChartState;
use crate::model::base::{Id, ModelError};
use crate::model::chart::{Appended, ChartSpec, ChartSummary, Feed, Live, follow, width_of};
use crate::model::plot::{Sample, Samples, Viewport};
use crate::view::charts::parts::told;

/// What a live chart keeps beside its feed.
#[derive(Clone, Debug, Default)]
pub(in crate::view::charts) struct Following {
    /// The width in view while following; all data without it (`LIV-010`).
    width: Option<f64>,
    /// The width of x that following last showed, to see whether the user changed it.
    laid: f64,
    /// The samples added to each series since the pause.
    unseen: Vec<usize>,
    /// The x of the sample that an open readout stays on (`LIV-031`).
    pub(in crate::view::charts) held: Option<f64>,
    /// The summary for assistive technology, which does not change with each call (`LIV-051`).
    pub(super) told: Option<ChartSummary>,
}

fn nothing(spec: &ChartSpec) -> bool {
    spec.all_series().iter().all(|s| s.samples.is_empty())
}

/// Whether the batch names known series and holds only finite values.
fn check(spec: &ChartSpec, batch: &[(Id, &[Sample])]) -> Result<Vec<usize>, ModelError> {
    let number = |id: &Id| spec.all_series().iter().position(|s| &s.id == id);
    batch
        .iter()
        .map(|(id, samples)| {
            let number = number(id).ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
            let finite = |s: &Sample| s.x.is_finite() && s.y.is_none_or(f64::is_finite);
            match samples.iter().position(|s| !finite(s)) {
                Some(index) => Err(ModelError::NonFinite { index }),
                None => Ok(number),
            }
        })
        .collect()
}

impl ChartState {
    /// Makes the chart live: it can be appended to, and it follows its data until the user
    /// pans or zooms (`LIV-010`). Calling it again changes the settings and follows again.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for an axis of categories and for settings that are not
    /// positive, [`ModelError::OutOfOrder`] for a series whose x decreases. Then nothing
    /// changes.
    pub fn go_live(&mut self, live: Live) -> Result<(), ModelError> {
        let mut spec = self.spec.clone();
        // The plot and table let go of the samples, so that they are copied once at most.
        let mut feed = Feed::new(&mut spec, live)?;
        feed.work += self.feed.as_ref().map_or(0, |f| f.work);
        self.spec = spec;
        self.feed = Some(feed);
        self.orders = crate::model::chart::Orders::default();
        self.anchor = None;
        self.compute();
        self.following = Following {
            width: live.span,
            ..Following::default()
        };
        self.plot.set_follow_latest(true);
        let view = self.followed(false);
        self.refill(Some(view));
        self.retell();
        Ok(())
    }

    /// Whether the chart can be appended to.
    pub fn is_live(&self) -> bool {
        self.feed.is_some()
    }

    /// Appends to one series; see [`ChartState::append_batch`].
    ///
    /// # Errors
    ///
    /// As [`ChartState::append_batch`].
    pub fn append(&mut self, series: &Id, samples: &[Sample]) -> Result<Appended, ModelError> {
        self.append_batch(&[(series.clone(), samples)])
    }

    /// Takes new samples for several series at once, which costs one redraw (`LIV-001`). A
    /// sample at a known x replaces, any other is put in the order of x (`LIV-002`). A chart
    /// that is not live becomes so without a history limit.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for an unknown series and [`ModelError::NonFinite`] for a value
    /// that is not finite; also those of [`ChartState::go_live`]. Then nothing changes.
    pub fn append_batch(&mut self, batch: &[(Id, &[Sample])]) -> Result<Appended, ModelError> {
        let numbers = check(&self.spec, batch)?;
        if self.feed.is_none() {
            self.go_live(Live::new())?;
        }
        let samples = batch.iter().flat_map(|(_, s)| s.iter());
        let Some(from) = samples.map(|s| s.x).min_by(f64::total_cmp) else {
            return Ok(Appended::default());
        };
        if self.pointer.is_some() && self.following.held.is_none() {
            self.following.held = told(self).map(|t| t.x);
        }
        let fresh = nothing(&self.spec);
        let numbered: Vec<(usize, &[Sample])> = numbers
            .into_iter()
            .zip(batch.iter().map(|(_, s)| *s))
            .collect();
        let change = self.take(&numbered, from);
        let appended = change.appended;
        if self.follows() {
            self.following.unseen.clear();
        } else {
            let unseen = &mut self.following.unseen;
            unseen.resize(change.added.len(), 0);
            unseen
                .iter_mut()
                .zip(change.added)
                .for_each(|(a, b)| *a += b);
        }
        let view = self.follows().then(|| self.followed(fresh));
        self.refill(view);
        if fresh {
            self.retell();
        }
        Ok(appended)
    }

    /// Puts the samples into the series and brings the current item, summary and table along.
    fn take(&mut self, batch: &[(usize, &[Sample])], from: f64) -> crate::model::chart::Change {
        let ids: Vec<Id> = self.ids();
        self.plot.let_go(&ids);
        if let Some(table) = self.table.get_mut() {
            table.release_from(from);
        }
        let mut current = self.current.as_ref().and_then(|c| {
            let number = self.position(&c.series)?;
            Some((number, Some(c.index)))
        });
        let Some(feed) = self.feed.as_mut() else {
            return Default::default();
        };
        let item = current.as_mut().map(|(n, i)| (*n, i));
        let change = feed.append(&mut self.spec, batch, item);
        match current {
            Some((_, Some(index))) => {
                if let Some(current) = &mut self.current {
                    current.index = index;
                }
            }
            Some((_, None)) => {
                self.current = None;
                self.anchor = None;
            }
            None => {}
        }
        if let Some(table) = self.table.get_mut() {
            table.resume(self.spec.all_series(), from, change.cut);
        }
        self.summary = ChartSummary::of(&self.spec, &self.orders, &self.hidden);
        change
    }

    fn ids(&self) -> Vec<Id> {
        self.spec
            .all_series()
            .iter()
            .map(|s| s.id.clone())
            .collect()
    }

    /// The viewport that following shows now.
    pub(super) fn followed(&mut self, fresh: bool) -> Viewport {
        let now = self.plot.viewport();
        let Some(feed) = self.feed.as_mut() else {
            return now;
        };
        let width = self.following.width;
        let view = follow(feed, &self.spec, &self.hidden, now, width, fresh);
        self.following.laid = width_of(self.spec.x().plot_axis(), view.x);
        view
    }

    /// Gives the plot the samples of every series again.
    pub(super) fn refill(&mut self, view: Option<Viewport>) {
        let Some(feed) = &self.feed else { return };
        let fills = self
            .spec
            .all_series()
            .iter()
            .enumerate()
            .map(|(number, series)| {
                let (mut samples, width) = feed.drawn(&self.spec, number);
                if self.hidden.contains(&series.id) {
                    samples = Samples::from(Vec::new());
                }
                (series.id.clone(), samples, width)
            })
            .collect();
        self.plot.refill(fills, view);
    }

    /// Whether the chart moves with the end of its data.
    pub fn follows(&self) -> bool {
        self.plot.follows_latest()
    }

    /// Follows the latest data again, with the width that the user has, or pauses (`LIV-013`).
    /// A chart that is not live only keeps the flag of its plot.
    pub fn set_follow(&mut self, on: bool) {
        self.plot.set_follow_latest(on);
        if !self.is_live() {
            return;
        }
        if on {
            self.following.unseen.clear();
            self.resume();
        }
        self.retell();
    }

    fn resume(&mut self) {
        let axis = self.spec.x().plot_axis();
        let now = width_of(axis, self.plot.viewport().x);
        let laid = self.following.laid;
        // Only a width that the user chose is kept; a pause alone changes nothing.
        if (now - laid).abs() > 1e-9 * laid.abs() {
            let all = self.feed.as_ref().and_then(|feed| {
                let x = crate::model::chart::extent_x(feed, &self.spec, &self.hidden)?;
                Some(width_of(axis, x))
            });
            self.following.width = all.is_none_or(|all| now < all).then_some(now);
        }
        let view = self.followed(false);
        self.plot.set_viewport(view);
    }

    /// Follows with all data in view (`LIV-014`).
    pub(super) fn follow_all(&mut self) {
        if self.is_live() {
            self.following.width = None;
            self.following.unseen.clear();
            self.following.laid = width_of(self.spec.x().plot_axis(), self.plot.viewport().x);
            self.plot.set_follow_latest(true);
        }
    }

    /// The samples added since the chart paused: the most of one series; 0 while it follows.
    pub fn unseen(&self) -> usize {
        if self.follows() {
            0
        } else {
            self.following.unseen.iter().copied().max().unwrap_or(0)
        }
    }

    /// The samples and blocks that appending and following have read and written so far
    /// (`LIV-006`).
    pub fn live_work(&self) -> u64 {
        self.feed.as_ref().map_or(0, |f| f.work)
    }

    /// Takes the summary of now for assistive technology.
    pub(in crate::view::charts) fn retell(&mut self) {
        if self.is_live() {
            self.following.told = Some(self.summary.clone());
        }
    }

    /// The summary that the chart is described with.
    pub(in crate::view::charts) fn described(&self) -> &ChartSummary {
        self.following.told.as_ref().unwrap_or(&self.summary)
    }
}
