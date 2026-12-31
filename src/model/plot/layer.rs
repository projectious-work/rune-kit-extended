//! Layers: the data of one series or set of bars, checked when it is made.

use std::collections::HashSet;
use std::sync::Arc;

use super::samples::Samples;
use super::spread::{Bubbles, Extras, Ribbon, Spans};
use super::types::{Along, Candle, IntervalItem, Sample};
use crate::model::base::{Id, ModelError};

/// The data of a layer. The slices are the host's own, shared without a copy.
#[derive(Clone, Debug)]
pub(super) enum Data {
    Line(Samples),
    Bars(Samples, f64),
    Scatter(Samples),
    Candles(Arc<[Candle]>),
    Intervals(Arc<[IntervalItem]>),
    Area(Samples, f64),
    /// A line or band along an axis, from one value to another.
    Reference(Along, f64, f64),
    /// Bars with a base of their own.
    #[cfg_attr(not(feature = "charts-core"), allow(dead_code))]
    Spans(Spans),
    /// The area between two lines.
    #[cfg_attr(not(feature = "charts-core"), allow(dead_code))]
    Ribbon(Ribbon),
    /// Markers with sizes of their own.
    #[cfg_attr(not(feature = "charts-core"), allow(dead_code))]
    Bubbles(Bubbles),
}

impl Data {
    /// Whether the layer counts in the numbering that gives series their look.
    pub(super) fn is_series(&self) -> bool {
        matches!(
            self,
            Data::Line(_)
                | Data::Bars(..)
                | Data::Scatter(_)
                | Data::Area(..)
                | Data::Spans(_)
                | Data::Ribbon(_)
                | Data::Bubbles(_)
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
    /// How candles are drawn.
    pub(super) look: CandleLook,
    /// The period of a candle, where the host gives it.
    pub(super) period: Option<i64>,
    /// What it shows beside its own mark.
    pub(super) extras: Extras,
}

/// How the candles of a layer are drawn (`FIN-014`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum CandleLook {
    /// A wick and a filled body.
    #[default]
    Filled,
    /// A wick and a body that is an outline where the candle rose.
    Hollow,
    /// A line from low to high with a tick at the opening and at the close.
    Ohlc,
    /// The same without the opening, in one color (`SPR-030`).
    Closes,
    /// A filled body without a direction: a volume beside such a line.
    #[cfg_attr(not(feature = "charts-financial"), allow(dead_code))]
    Plain,
}

impl Layer {
    /// The candles of a layer whose look is not the plain one.
    pub(super) fn styled_candles(&self) -> Option<(&[Candle], CandleLook)> {
        match &self.data {
            Data::Candles(candles) if self.look != CandleLook::Filled => Some((candles, self.look)),
            _ => None,
        }
    }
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
            look: CandleLook::default(),
            period: None,
            extras: Extras::default(),
        })
    }

    /// The same layer with other samples, which the caller has checked: ordered by `x`, with
    /// finite values. It has no effect on candles, intervals and references.
    #[cfg_attr(not(feature = "charts-core"), allow(dead_code))]
    pub(crate) fn with_samples(&mut self, samples: Samples, bar_width: Option<f64>) {
        match &mut self.data {
            Data::Line(s) | Data::Scatter(s) | Data::Area(s, _) => *s = samples,
            Data::Bars(s, width) => {
                *s = samples;
                *width = bar_width.unwrap_or(*width);
            }
            // The last three have values that belong to the samples; their owner replaces the layer.
            Data::Candles(_)
            | Data::Intervals(_)
            | Data::Reference(..)
            | Data::Spans(_)
            | Data::Ribbon(_)
            | Data::Bubbles(_) => {}
        }
    }

    /// Checks samples as the constructor of this layer does.
    #[cfg(feature = "charts-core")]
    pub(crate) fn check_samples(&self, samples: &[Sample]) -> Result<(), ModelError> {
        match self.data {
            Data::Line(_) | Data::Area(..) => ordered(samples),
            Data::Bars(..) | Data::Scatter(_) => first_error(samples, finite_sample),
            Data::Candles(_)
            | Data::Intervals(_)
            | Data::Reference(..)
            | Data::Spans(_)
            | Data::Ribbon(_)
            | Data::Bubbles(_) => Ok(()),
        }
    }

    /// A line through `samples`, whose `x` must not decrease. A missing `y` breaks the line.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] or [`ModelError::OutOfOrder`], whichever comes first.
    pub fn line(id: Id, samples: Arc<[Sample]>) -> Result<Layer, ModelError> {
        let check = ordered(&samples);
        Layer::checked(id, Data::Line(samples.into()), check)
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
        Layer::checked(id, Data::Area(samples.into(), base), check)
    }

    /// The same layer, where a line or area connects the present neighbours of a missing value
    /// instead of leaving a gap. It has no effect on other layers.
    #[must_use]
    pub fn bridged(mut self) -> Layer {
        self.bridged = true;
        self
    }

    /// The same candles, where the body of one that closed at or above its opening is an outline,
    /// so that rising and falling differ by more than color. It has no effect on other layers.
    #[must_use]
    pub fn hollow_rising(mut self) -> Layer {
        self.look = CandleLook::Hollow;
        self
    }

    /// The same candles, drawn as OHLC bars: a line from low to high, the opening to its left and
    /// the close to its right. It has no effect on other layers.
    #[must_use]
    pub fn ohlc(mut self) -> Layer {
        self.look = CandleLook::Ohlc;
        self
    }

    /// The same candles without their opening: a line from low to high with the close to its
    /// right, in one color, because nothing tells a direction. It has no effect on other layers.
    #[must_use]
    pub fn closes(mut self) -> Layer {
        self.look = CandleLook::Closes;
        self
    }

    /// The same candles, filled in one color.
    #[cfg(feature = "charts-financial")]
    #[must_use]
    pub(crate) fn plain(mut self) -> Layer {
        self.look = CandleLook::Plain;
        self
    }

    /// The same candles, with bodies as wide as for periods `ms` apart, instead of the smallest
    /// distance in the data. It has no effect on other layers, and none for `ms` of 0 or less.
    #[must_use]
    pub fn spaced(mut self, ms: i64) -> Layer {
        self.period = (ms > 0).then_some(ms);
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
        Layer::checked(id, Data::Bars(samples.into(), width), check)
    }

    /// A marker per sample, in any order.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`].
    pub fn scatter(id: Id, samples: Arc<[Sample]>) -> Result<Layer, ModelError> {
        let check = first_error(&samples, finite_sample);
        Layer::checked(id, Data::Scatter(samples.into()), check)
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
