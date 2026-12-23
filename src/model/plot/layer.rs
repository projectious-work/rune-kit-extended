//! Layers: the data of one series or set of bars, checked when it is made.

use std::collections::HashSet;
use std::sync::Arc;

use super::types::{Along, Candle, IntervalItem, Sample};
use crate::model::base::{Id, ModelError};

/// The data of a layer. The slices are the host's own, shared without a copy.
#[derive(Clone, Debug)]
pub(super) enum Data {
    Line(Arc<[Sample]>),
    Bars(Arc<[Sample]>, f64),
    Scatter(Arc<[Sample]>),
    Candles(Arc<[Candle]>),
    Intervals(Arc<[IntervalItem]>),
    Area(Arc<[Sample]>, f64),
    /// A line or band along an axis, from one value to another.
    Reference(Along, f64, f64),
}

impl Data {
    /// Whether the layer counts in the numbering that gives series their look.
    pub(super) fn is_series(&self) -> bool {
        matches!(
            self,
            Data::Line(_) | Data::Bars(..) | Data::Scatter(_) | Data::Area(..)
        )
    }
}

/// One layer of a plot. Its constructors check the data, so a plot holds only valid layers.
#[derive(Clone, Debug)]
pub struct Layer {
    pub(super) id: Id,
    pub(super) data: Data,
    /// Whether a line or area connects the neighbours of a missing value.
    pub(super) bridged: bool,
}

/// The first error by index, where `check` applies the rules for one index in their order.
fn first_error<T>(
    items: &[T],
    mut check: impl FnMut(usize, &T) -> Result<(), ModelError>,
) -> Result<(), ModelError> {
    items.iter().enumerate().try_for_each(|(i, v)| check(i, v))
}

fn finite(values: &[f64], index: usize) -> Result<(), ModelError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(ModelError::NonFinite { index })
    }
}

fn finite_sample(index: usize, s: &Sample) -> Result<(), ModelError> {
    finite(&[s.x, s.y.unwrap_or(0.0)], index)
}

/// The rules of a line: finite values and an `x` that does not decrease.
fn ordered(samples: &[Sample]) -> Result<(), ModelError> {
    let mut before = f64::NEG_INFINITY;
    first_error(samples, |index, s| {
        finite_sample(index, s)?;
        if s.x < before {
            return Err(ModelError::OutOfOrder { index });
        }
        before = s.x;
        Ok(())
    })
}

impl Layer {
    fn checked(id: Id, data: Data, check: Result<(), ModelError>) -> Result<Layer, ModelError> {
        check.map(|()| Layer {
            id,
            data,
            bridged: false,
        })
    }

    /// A line through `samples`, whose `x` must not decrease. A missing `y` breaks the line.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] or [`ModelError::OutOfOrder`], whichever comes first.
    pub fn line(id: Id, samples: Arc<[Sample]>) -> Result<Layer, ModelError> {
        let check = ordered(&samples);
        Layer::checked(id, Data::Line(samples), check)
    }

    /// The area between the line through `samples` and the value `base`, with that line above
    /// it. The `x` of the samples must not decrease; a missing `y` interrupts the area. On a
    /// logarithmic axis a base of zero or below is the lower edge of the plot.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] for a `base` that is not finite (with the index 0), otherwise
    /// as [`Layer::line`].
    pub fn area(id: Id, samples: Arc<[Sample]>, base: f64) -> Result<Layer, ModelError> {
        let check = finite(&[base], 0).and_then(|()| ordered(&samples));
        Layer::checked(id, Data::Area(samples, base), check)
    }

    /// The same layer, where a line or area connects the present neighbours of a missing value
    /// instead of leaving a gap. It has no effect on other layers.
    #[must_use]
    pub fn bridged(mut self) -> Layer {
        self.bridged = true;
        self
    }

    /// A bar per sample, `width` x units wide, from 0 to the value.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a width that is not finite and positive, otherwise
    /// [`ModelError::NonFinite`].
    pub fn bars(id: Id, samples: Arc<[Sample]>, width: f64) -> Result<Layer, ModelError> {
        let check = if width.is_finite() && width > 0.0 {
            first_error(&samples, finite_sample)
        } else {
            Err(ModelError::InvalidDomain)
        };
        Layer::checked(id, Data::Bars(samples, width), check)
    }

    /// A marker per sample, in any order.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`].
    pub fn scatter(id: Id, samples: Arc<[Sample]>) -> Result<Layer, ModelError> {
        let check = first_error(&samples, finite_sample);
        Layer::checked(id, Data::Scatter(samples), check)
    }

    /// A reference line where `from` equals `to`, otherwise a band between them: along
    /// [`Along::X`] over the whole height, along [`Along::Y`] over the whole width. It is drawn
    /// with [`PaintRole::Annotation`], has no series number, cannot be hit or be current, and is no
    /// end of the data, but [`PlotState::extent`] includes it.
    ///
    /// [`PaintRole::Annotation`]: super::PaintRole::Annotation
    /// [`PlotState::extent`]: super::PlotState::extent
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] with the index 0 for `from` and 1 for `to`, and
    /// [`ModelError::InvalidDomain`] if `to` is less than `from`.
    pub fn reference(id: Id, along: Along, from: f64, to: f64) -> Result<Layer, ModelError> {
        let check = finite(&[from], 0)
            .and_then(|()| finite(&[to], 1))
            .and_then(|()| (to >= from).then_some(()).ok_or(ModelError::InvalidDomain));
        Layer::checked(id, Data::Reference(along, from, to), check)
    }

    /// Candles in strictly increasing time.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`], [`ModelError::InvalidCandle`] or [`ModelError::OutOfOrder`],
    /// whichever comes first.
    pub fn candles(id: Id, candles: Arc<[Candle]>) -> Result<Layer, ModelError> {
        let mut before = None;
        let check = first_error(&candles, |index, c| {
            finite(&[c.open, c.high, c.low, c.close], index)?;
            let range = c.low..=c.high;
            if !range.contains(&c.open) || !range.contains(&c.close) {
                return Err(ModelError::InvalidCandle { index });
            }
            if before.is_some_and(|t| c.t_ms <= t) {
                return Err(ModelError::OutOfOrder { index });
            }
            before = Some(c.t_ms);
            Ok(())
        });
        Layer::checked(id, Data::Candles(candles), check)
    }

    /// The bars of a Gantt chart, each with an identity of its own.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidInterval`] or [`ModelError::DuplicateId`], whichever comes first.
    pub fn intervals(id: Id, items: Arc<[IntervalItem]>) -> Result<Layer, ModelError> {
        let mut seen = HashSet::with_capacity(items.len());
        // A loop rather than `first_error`, so that `seen` can borrow the identities.
        let check = items.iter().enumerate().try_for_each(|(index, item)| {
            if item.span.end_ms < item.span.start_ms {
                return Err(ModelError::InvalidInterval { index });
            }
            if !seen.insert(&item.id) {
                return Err(ModelError::DuplicateId {
                    id: item.id.clone(),
                });
            }
            Ok(())
        });
        Layer::checked(id, Data::Intervals(items), check)
    }
}
