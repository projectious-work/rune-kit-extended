//! Tick labels (`tick_label`): their text and where they fit, and the numbers and times that a plot
//! or chart says.

use std::rc::Rc;

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};
use rune_kit::Kit;

use crate::model::plot::Axis;
#[cfg(feature = "charts-statistical-base")]
use crate::model::time::Date;
use crate::view::messages::Written;

const SECOND: f64 = 1_000.0;
const MINUTE: f64 = 60.0 * SECOND;
const DAY: f64 = 86_400.0 * SECOND;

/// Writes the numbers and times of plots and charts as the host's language does. The default one
/// writes them without a language, for a file.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Numbers {
    written: Option<Rc<Written>>,
    /// Whether a number of four digits can be a year and gets no groups.
    years: bool,
}

impl Numbers {
    pub(crate) fn of(kit: &Kit) -> Numbers {
        Numbers {
            written: Some(Rc::new(Written::of(kit))),
            years: false,
        }
    }

    /// The same for the places of an axis of numbers, which can be years.
    pub(crate) fn places(&self) -> Numbers {
        Numbers {
            written: self.written.clone(),
            years: true,
        }
    }

    /// A number written with a point and without groups, as the language writes it.
    fn local(&self, plain: String) -> String {
        let Some(written) = &self.written else {
            return plain;
        };
        let said = match self.years {
            true => written.number(&plain),
            false => written.amount(&plain),
        };
        // A minus sign is as wide as a digit and easier to see than a hyphen.
        match said.strip_prefix('-') {
            Some(size) => format!("\u{2212}{size}"),
            None => said,
        }
    }

    /// The text of a tick without a `tick_format`. A time says its year only where the label
    /// `before` it, if there is one, does not have the same.
    pub(crate) fn axis(&self, value: f64, step: f64, axis: Axis, before: Option<f64>) -> String {
        match axis {
            Axis::Linear => {
                // More decimals than this say nothing about a 64-bit number.
                let decimals = (-step.log10().floor()).clamp(0.0, 30.0) as usize;
                self.local(format!("{value:.decimals$}"))
            }
            Axis::Band => format!("{:.0}", value.floor()),
            Axis::Log => self.local(log_text(value)),
            Axis::Time => self.time(value, step, before).unwrap_or_default(),
        }
    }

    /// UTC, as fine as the step needs; `None` outside the years 1 to 9999.
    fn time(&self, value: f64, step: f64, before: Option<f64>) -> Option<String> {
        let at = utc(value)?;
        let before = before.and_then(utc);
        if step < DAY {
            return Some(self.clock_by(at, step, before));
        }
        let known = before.is_some_and(|b| b.year() == at.year());
        Some(self.day_by(at.date(), step, known))
    }

    /// A time of day, with its day at the first label and where the day differs from that of the
    /// label `before`. Seconds go by without a first day, because they are mostly watched live.
    fn clock_by(&self, at: DateTime, step: f64, before: Option<DateTime>) -> String {
        let time = clock(at, step < MINUTE);
        let known = before.map_or(step < MINUTE, |b| b.date() == at.date());
        if known {
            return time;
        }
        let this_year = before.is_none_or(|b| b.year() == at.year());
        let day = self.day_by(at.date(), DAY, this_year);
        if at.time() == civil::Time::midnight() {
            day
        } else {
            format!("{day} {time}")
        }
    }

    /// A day as a tick of an axis with this step says it.
    fn day_by(&self, day: civil::Date, step: f64, known: bool) -> String {
        let Some(written) = &self.written else {
            return day.to_string();
        };
        let (year, month) = (i32::from(day.year()), day.month().unsigned_abs());
        if step >= 360.0 * DAY {
            year.to_string()
        } else if step >= 28.0 * DAY {
            if known {
                written.month_short(month)
            } else {
                written.month(year, month)
            }
        } else if known {
            written.day_short(year, month, day.day().unsigned_abs())
        } else {
            written.day(year, month, day.day().unsigned_abs())
        }
    }

    /// A day of the calendar.
    #[cfg(feature = "charts-statistical-base")]
    pub(crate) fn day(&self, day: Date) -> String {
        civil::Date::new(day.year(), day.month(), day.day())
            .map_or_else(|_| day.to_string(), |d| self.day_by(d, DAY, false))
    }

    /// A day as a label of an axis of days, which says the year only if the label before does not.
    #[cfg(feature = "charts-statistical-base")]
    pub(crate) fn next_day(&self, day: Date, before: Option<Date>) -> String {
        let known = before.is_some_and(|b| b.year() == day.year());
        civil::Date::new(day.year(), day.month(), day.day())
            .map_or_else(|_| day.to_string(), |d| self.day_by(d, DAY, known))
    }

    /// An instant in UTC: its day, with the time of day as far as it has one. `None` outside the
    /// years 1 to 9999.
    #[cfg(feature = "charts-base")]
    pub(crate) fn instant(&self, value: f64) -> Option<String> {
        let at = utc(value)?;
        let day = self.day_by(at.date(), DAY, false);
        let millis = value.floor().rem_euclid(DAY);
        Some(match millis {
            0.0 => day,
            m if m % MINUTE == 0.0 => format!("{day} {}", clock(at, false)),
            m if m % SECOND == 0.0 => format!("{day} {}", clock(at, true)),
            m => format!("{day} {}.{:03}", clock(at, true), m % SECOND),
        })
    }

    /// A value that the host gave, with all digits that tell it from another (`CHT-008`,
    /// `RKA-033`); with an exponent only if it is very large or very small.
    #[cfg(feature = "charts-base")]
    pub(crate) fn number(&self, value: f64) -> String {
        self.local(number_text(value))
    }

    /// A value that the library computed, without the noise of binary fractions: 12 significant
    /// digits, but never fewer than two decimals, and a whole number as it is.
    #[cfg(feature = "charts-base")]
    pub(crate) fn computed(&self, value: f64) -> String {
        if value.fract() == 0.0 && value.abs() <= LARGEST_WHOLE {
            return self.number(value);
        }
        let whole = value.abs().max(1.0).log10().floor().clamp(0.0, 15.0) as usize;
        let after = (whole + 2).max(11);
        self.number(format!("{value:.after$e}").parse().unwrap_or(value))
    }

    /// A count of things.
    #[cfg(feature = "charts-base")]
    pub(crate) fn count(&self, count: usize) -> String {
        self.local(count.to_string())
    }

    /// The value of a tick, short rather than complete.
    #[cfg(feature = "charts-statistical-base")]
    pub(crate) fn tick(&self, value: f64) -> String {
        // A logarithm has no zero, so `log_text` writes it with an exponent.
        if value == 0.0 {
            "0".to_owned()
        } else {
            self.local(log_text(value))
        }
    }
}

/// The day and time in UTC; `None` outside the years 1 to 9999.
fn utc(value: f64) -> Option<DateTime> {
    let instant = Timestamp::from_millisecond(value.floor() as i64).ok()?;
    let at = TimeZone::UTC.to_datetime(instant);
    (1..=9999).contains(&at.year()).then_some(at)
}

fn clock(at: DateTime, seconds: bool) -> String {
    let (hour, minute) = (at.hour(), at.minute());
    if seconds {
        format!("{hour:02}:{minute:02}:{:02}", at.second())
    } else {
        format!("{hour:02}:{minute:02}")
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

/// The largest number up to which every whole number has its own 64-bit value.
#[cfg(feature = "charts-base")]
const LARGEST_WHOLE: f64 = 9_007_199_254_740_992.0;

#[cfg(feature = "charts-base")]
fn number_text(value: f64) -> String {
    let size = value.abs();
    if value == 0.0 {
        "0".to_owned()
    } else if (1e-6..=LARGEST_WHOLE).contains(&size) {
        value.to_string()
    } else {
        format!("{value:e}")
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
    /// Along the bottom, centred on their tick. One that reaches out of the room `within` is moved
    /// by at most `slack`, too little to see, or left out.
    Bottom {
        height: f32,
        within: [f32; 2],
        slack: f32,
    },
    /// Along the left, centred on their tick; every label there is one line of this height.
    Left { line: f32 },
}

/// The labels of one axis in tick order. An empty one, and one that would come too close to the
/// last kept one, is left out.
///
/// A tick whose label could not fit whatever it said is left out without asking `text` for it. On
/// the left, where the height is known, that bounds the work by the room on the axis. At the
/// bottom a label covers at least its tick, but its width is known only once it is written, so the
/// ticks within half a label after a kept one are still asked for. `text` gets the value of the
/// label kept before, too.
pub(super) fn place(
    ticks: impl Iterator<Item = (f32, f64)>,
    text: impl Fn(f64, Option<f64>) -> String,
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
    let mut before = None;
    for (tick, (position, value)) in ticks.enumerate() {
        if last.is_some_and(|(from, to)| (position - reach - to).max(from - position - reach) < gap)
        {
            continue;
        }
        let text = text(value, before);
        if text.is_empty() {
            continue;
        }
        let (width, height) = measure(&text);
        let (start, length, at) = match edge {
            Edge::Bottom {
                height: plot,
                within: [least, most],
                slack,
            } => {
                let centred = position - width / 2.0;
                let start = centred.min(most - width).max(least);
                if (start - centred).abs() > slack {
                    continue;
                }
                (start, width, [start, plot - height])
            }
            Edge::Left { line } => {
                let start = position - line / 2.0;
                (start, line, [0.0, start])
            }
        };
        let end = start + length;
        // Positions fall along a linear y axis, so the gap may lie on either side.
        if last.is_some_and(|(from, to)| (start - to).max(from - end) < gap) {
            continue;
        }
        last = Some((start, end));
        before = Some(value);
        kept.push(Label { tick, text, at });
    }
    kept
}
