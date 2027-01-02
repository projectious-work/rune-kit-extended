//! The values a host passes in: axis kinds, windows and data items.

use crate::model::base::{Id, ModelError};

/// What an axis measures. Time values are milliseconds since the Unix epoch, UTC; band `i`
/// covers the values `i` to `i + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Axis {
    /// Plain numbers.
    Linear,
    /// Instants.
    Time,
    /// Rows or categories of equal size.
    Band,
    /// Positive numbers, placed by their decimal logarithm. A value of zero or below has no
    /// place on such an axis and is shown as missing.
    Log,
}

impl Axis {
    /// Whether a viewport change may lead to this window: wide enough, and on a logarithmic axis
    /// above zero.
    pub(super) fn accepts(self, window: Window) -> bool {
        match self {
            Axis::Linear => window.width() >= 1e-9,
            Axis::Time => window.width() >= 60_000.0,
            Axis::Band => window.width() >= 1.0,
            Axis::Log => window.start > 0.0 && window.end >= window.start * 1.000_001,
        }
    }

    /// Whether the axis has a place for `value`.
    pub(super) fn shows(self, value: f64) -> bool {
        self != Axis::Log || value > 0.0
    }
}

/// The range of values an axis shows: finite, with a start before its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    start: f64,
    end: f64,
}

impl Window {
    /// From 0 to 1, for a view that sets its window once it knows its size.
    #[cfg(feature = "planning-base")]
    pub(crate) const UNIT: Window = Window {
        start: 0.0,
        end: 1.0,
    };

    /// The window from `start` to `end`.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] for an argument that is not finite, and
    /// [`ModelError::InvalidDomain`] if the width is not finite, not positive, or so small beside
    /// the values that 64-bit arithmetic cannot divide it.
    pub fn new(start: f64, end: f64) -> Result<Window, ModelError> {
        for (index, value) in [start, end].into_iter().enumerate() {
            if !value.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
        }
        let width = end - start;
        if !width.is_finite() || width <= 0.0 || width < 1e-13 * start.abs().max(end.abs()) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(Window { start, end })
    }

    /// The window that an axis shows around a single value: half a unit on each side, half a
    /// day on a time axis, more beside a very large value, and from a half to twice the value on
    /// a logarithmic axis.
    pub(crate) fn beside(axis: Axis, middle: f64) -> Option<Window> {
        let within = |v: f64| v.clamp(-f64::MAX, f64::MAX);
        let (start, end) = match axis {
            // Zero has no place on a logarithmic axis, so the smallest number above it does.
            Axis::Log => ((middle / 2.0).max(f64::from_bits(1)), within(middle * 2.0)),
            Axis::Time => around(middle, HALF_DAY_MS),
            _ => around(middle, 0.5),
        };
        Window::new(within(start), within(end)).ok()
    }

    /// The window from `low` to `high`; where they are one value, or so close that 64-bit
    /// arithmetic cannot divide the range, one around them (see [`Window::beside`]). `None` for
    /// values too far apart for one window.
    #[cfg(feature = "charts-base")]
    pub(crate) fn readable(axis: Axis, low: f64, high: f64) -> Option<Window> {
        // The logarithms of closer values than these can be one number.
        let apart = axis != Axis::Log || high >= low * (1.0 + 1e-9);
        match Window::new(low, high) {
            Ok(window) if apart => Some(window),
            _ if (high - low).is_finite() => Window::beside(axis, low / 2.0 + high / 2.0),
            _ => None,
        }
    }

    /// The first value shown.
    pub fn start(&self) -> f64 {
        self.start
    }

    /// The last value shown.
    pub fn end(&self) -> f64 {
        self.end
    }

    pub(super) fn width(&self) -> f64 {
        self.end - self.start
    }

    pub(super) fn contains(&self, value: f64) -> bool {
        value >= self.start && value <= self.end
    }

    /// Whether the range from `low` to `high` reaches into the window.
    pub(super) fn meets(&self, low: f64, high: f64) -> bool {
        low <= self.end && high >= self.start
    }
}

const HALF_DAY_MS: f64 = 43_200_000.0;

/// `least` on each side of `middle`, and more where that is nothing beside the value.
fn around(middle: f64, least: f64) -> (f64, f64) {
    let half = (middle.abs() * 1e-12).max(least);
    (middle - half, middle + half)
}

/// Which axis the values of a reference line or band belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    /// They are x values; the line or band runs over the whole height.
    X,
    /// They are y values; the line or band runs over the whole width.
    Y,
}

/// The windows of both axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// The horizontal window.
    pub x: Window,
    /// The vertical window.
    pub y: Window,
}

/// One point of a series. A `y` of `None` is missing, not zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Where the sample is on the x axis.
    pub x: f64,
    /// Its value, if it has one.
    pub y: Option<f64>,
}

/// Opening, highest, lowest and closing value of a period.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candle {
    /// The period's time, in milliseconds since the Unix epoch.
    pub t_ms: i64,
    /// The first value.
    pub open: f64,
    /// The highest value.
    pub high: f64,
    /// The lowest value.
    pub low: f64,
    /// The last value.
    pub close: f64,
}

/// A stretch of time that includes `start_ms` and excludes `end_ms` (`RKA-035`). Equal values
/// are a milestone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first instant.
    pub start_ms: i64,
    /// The first instant after the span.
    pub end_ms: i64,
}

/// One bar of a Gantt chart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalItem {
    /// The item's identity, unique within its layer.
    pub id: Id,
    /// The band of the y axis it lies in.
    pub row: u32,
    /// When it lasts.
    pub span: Span,
}
