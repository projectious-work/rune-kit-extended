//! Tick labels (`tick_label`): their text and where they fit.

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::model::plot::Axis;

/// The text of a tick without a `tick_format`.
pub(super) fn default_text(value: f64, step: f64, axis: Axis) -> String {
    match axis {
        Axis::Linear => {
            // More decimals than this say nothing about a 64-bit number.
            let decimals = (-step.log10().floor()).clamp(0.0, 30.0) as usize;
            format!("{value:.decimals$}")
        }
        Axis::Band => format!("{:.0}", value.floor()),
        Axis::Log => log_text(value),
        Axis::Time => time_text(value, step).unwrap_or_default(),
    }
}

/// A value of a logarithmic axis, written by its own size: its ticks have no common number of
/// decimals. Twelve significant digits hide the error of the multiplication that gave it.
fn log_text(value: f64) -> String {
    let rounded: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    if (1e-6..1e9).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}

/// UTC, as fine as the step needs; `None` outside the years 1 to 9999.
fn time_text(value: f64, step: f64) -> Option<String> {
    let instant = Timestamp::from_millisecond(value.floor() as i64).ok()?;
    let t = TimeZone::UTC.to_datetime(instant);
    let (hour, minute) = (t.hour(), t.minute());
    if !(1..=9999).contains(&t.year()) {
        return None;
    }
    Some(if step < 60_000.0 {
        format!("{hour:02}:{minute:02}:{:02}", t.second())
    } else if step < 86_400_000.0 {
        format!("{hour:02}:{minute:02}")
    } else {
        format!("{:04}-{:02}-{:02}", t.year(), t.month(), t.day())
    })
}

/// An instant in UTC: its date, with the time of day as far as it has one. `None` outside the
/// years 1 to 9999.
#[cfg(feature = "charts-core")]
pub(crate) fn instant_text(value: f64) -> Option<String> {
    let date = time_text(value, 86_400_000.0)?;
    let millis = value.floor().rem_euclid(86_400_000.0);
    Some(match millis {
        0.0 => date,
        m if m % 60_000.0 == 0.0 => format!("{date} {}", time_text(value, 60_000.0)?),
        m if m % 1_000.0 == 0.0 => format!("{date} {}", time_text(value, 1_000.0)?),
        m => format!("{date} {}.{:03}", time_text(value, 1_000.0)?, m % 1_000.0),
    })
}

/// The largest number up to which every whole number has its own 64-bit value.
#[cfg(feature = "charts-core")]
const LARGEST_WHOLE: f64 = 9_007_199_254_740_992.0;

/// A value that the host gave, with all digits that tell it from another (`CHT-008`,
/// `RKA-033`); with an exponent only if it is very large or very small.
#[cfg(feature = "charts-core")]
pub(crate) fn number_text(value: f64) -> String {
    let size = value.abs();
    if value == 0.0 {
        "0".to_owned()
    } else if (1e-6..=LARGEST_WHOLE).contains(&size) {
        value.to_string()
    } else {
        format!("{value:e}")
    }
}

/// A value that the library computed, without the noise of binary fractions: 12 significant
/// digits, but never fewer than two decimals, and a whole number as it is.
#[cfg(any(
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-statistical",
    feature = "maps"
))]
pub(crate) fn computed_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() <= LARGEST_WHOLE {
        return number_text(value);
    }
    let whole = value.abs().max(1.0).log10().floor().clamp(0.0, 15.0) as usize;
    let after = (whole + 2).max(11);
    number_text(format!("{value:.after$e}").parse().unwrap_or(value))
}

/// The value of a tick, short rather than complete.
#[cfg(feature = "charts-statistical")]
pub(crate) fn tick_text(value: f64) -> String {
    // A logarithm has no zero, so `log_text` writes it with an exponent.
    if value == 0.0 {
        "0".to_owned()
    } else {
        log_text(value)
    }
}

/// A label that is drawn: which tick it belongs to and its top-left corner.
#[derive(Debug, PartialEq)]
pub(super) struct Label {
    pub(super) tick: usize,
    pub(super) text: String,
    pub(super) at: [f32; 2],
}

/// Which edge the labels stand at.
#[derive(Clone, Copy)]
pub(super) enum Edge {
    /// Along the bottom, centred on their tick.
    Bottom { height: f32 },
    /// Along the left, centred on their tick; every label there is one line of this height.
    Left { line: f32 },
}

/// The labels of one axis in tick order. An empty one, and one that would come too close to the
/// last kept one, is left out.
///
/// A tick whose label could not fit whatever it said is left out without asking `text` for it. On
/// the left, where the height is known, that bounds the work by the room on the axis. At the
/// bottom a label covers at least its tick, but its width is known only once it is written, so the
/// ticks within half a label after a kept one are still asked for.
pub(super) fn place(
    ticks: impl Iterator<Item = (f32, f64)>,
    text: impl Fn(f64) -> String,
    edge: Edge,
    measure: impl Fn(&str) -> (f32, f32),
    gap: f32,
) -> Vec<Label> {
    // How far a label reaches to each side of its tick, as far as that is known beforehand.
    let reach = match edge {
        Edge::Bottom { .. } => 0.0,
        Edge::Left { line } => line / 2.0,
    };
    let mut kept = Vec::new();
    // Where the last kept label starts and ends along the axis.
    let mut last: Option<(f32, f32)> = None;
    for (tick, (position, value)) in ticks.enumerate() {
        if last.is_some_and(|(from, to)| (position - reach - to).max(from - position - reach) < gap)
        {
            continue;
        }
        let text = text(value);
        if text.is_empty() {
            continue;
        }
        let (width, height) = measure(&text);
        let (length, at) = match edge {
            Edge::Bottom { height: plot } => (width, [position - width / 2.0, plot - height]),
            Edge::Left { line } => (line, [0.0, position - line / 2.0]),
        };
        let (start, end) = (position - length / 2.0, position + length / 2.0);
        // Positions fall along a linear y axis, so the gap may lie on either side.
        if last.is_some_and(|(from, to)| (start - to).max(from - end) < gap) {
            continue;
        }
        last = Some((start, end));
        kept.push(Label { tick, text, at });
    }
    kept
}
