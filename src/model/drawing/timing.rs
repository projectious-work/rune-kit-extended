//! Timing diagrams: the levels of signals over time, with measures and causes between their edges
//! (`drawings`).

mod draw;
mod wavejson;

use std::collections::{BTreeMap, BTreeSet};

use super::sketch::Tone;
use crate::model::base::{Id, ModelError};

/// The most rows of one diagram, with its spaces and the names of groups.
pub const MOST_ROWS: usize = 500;
/// The most pieces of all signals together: levels, values, halves of clock periods and gaps.
pub const MOST_PIECES: usize = 10_000;
/// The longest diagram, in steps.
pub const MOST_TIME: f32 = 5_000.0;
/// The most links, and the most lines through all signals.
pub const MOST_TIMING_LINKS: usize = 200;
/// How deep groups lie in each other.
const MOST_DEPTH: usize = 8;

/// What a signal is for a while.
#[derive(Clone, Debug, PartialEq)]
enum Level {
    High,
    Low,
    /// Nobody drives the line.
    Floating,
    Unknown,
    /// Only a resistor holds the line.
    PulledUp,
    PulledDown,
    Value(String, Option<Tone>),
}

impl Level {
    /// Whether the line can be high as well as low, so that both show.
    fn is_double(&self) -> bool {
        matches!(self, Level::Value(..) | Level::Unknown)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Piece {
    from: f32,
    to: f32,
    level: Level,
    /// Half of a period of a clock, which begins without a slope.
    clock: bool,
    /// Whether an arrow marks its first edge.
    arrow: bool,
}

/// The periods of a clock in a [`TimingSignal`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    high_first: bool,
    periods: u32,
    period: f32,
    arrows: bool,
}

impl Clock {
    /// So many periods of one step each, which begin with the rising edge.
    pub fn rising(periods: u32) -> Clock {
        Clock {
            high_first: true,
            periods,
            period: 1.0,
            arrows: false,
        }
    }

    /// The same, beginning with the falling edge.
    pub fn falling(periods: u32) -> Clock {
        Clock {
            high_first: false,
            ..Clock::rising(periods)
        }
    }

    /// The length of one period in steps.
    #[must_use]
    pub fn period(mut self, steps: f32) -> Clock {
        self.period = steps;
        self
    }

    /// Marks the first edge of each period with an arrow, as the one that counts.
    #[must_use]
    pub fn arrows(mut self) -> Clock {
        self.arrows = true;
        self
    }
}

/// A signal of a [`TimingDiagram`]. Each call adds a piece after those before; lengths are in steps.
#[derive(Clone, Debug, PartialEq)]
pub struct TimingSignal {
    id: Id,
    name: String,
    active_low: bool,
    pieces: Vec<Piece>,
    gaps: Vec<f32>,
    marks: Vec<(String, f32)>,
    now: f32,
    delay: f32,
    /// A length that is no positive number was given.
    wrong: Option<ModelError>,
}

impl TimingSignal {
    /// A signal without a level yet.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> TimingSignal {
        TimingSignal {
            id: Id::new(id),
            name: name.into(),
            active_low: false,
            pieces: Vec::new(),
            gaps: Vec::new(),
            marks: Vec::new(),
            now: 0.0,
            delay: 0.0,
            wrong: None,
        }
    }

    /// Draws a line over the name: the signal acts while it is low.
    #[must_use]
    pub fn active_low(mut self) -> TimingSignal {
        self.active_low = true;
        self
    }

    fn push(&mut self, level: Level, steps: f32, clock: bool, arrow: bool) {
        if !steps.is_finite() {
            self.wrong = Some(ModelError::NonFinite { index: 0 });
        } else if steps <= 0.0 {
            self.wrong = Some(ModelError::InvalidDomain);
        } else if self.now + steps > MOST_TIME {
            self.wrong = Some(ModelError::LimitExceeded { limit: "time" });
        } else if self.pieces.len() >= MOST_PIECES {
            self.wrong = Some(ModelError::LimitExceeded { limit: "pieces" });
        }
        if self.wrong.is_some() {
            return;
        }
        let from = self.now;
        self.now += steps;
        let to = self.now;
        // The same level again goes on, but a value begins anew.
        let value = matches!(level, Level::Value(..));
        match self.pieces.last_mut() {
            Some(last) if last.level == level && !value && !clock && !last.clock => last.to = to,
            _ => self.pieces.push(Piece {
                from,
                to,
                level,
                clock,
                arrow,
            }),
        }
    }

    fn with(mut self, level: Level, steps: f32) -> TimingSignal {
        self.push(level, steps, false, false);
        self
    }

    /// High for so many steps.
    #[must_use]
    pub fn high(self, steps: f32) -> TimingSignal {
        self.with(Level::High, steps)
    }

    /// Low.
    #[must_use]
    pub fn low(self, steps: f32) -> TimingSignal {
        self.with(Level::Low, steps)
    }

    /// Nobody drives the line: high impedance.
    #[must_use]
    pub fn floating(self, steps: f32) -> TimingSignal {
        self.with(Level::Floating, steps)
    }

    /// High or low, but unknown or without a meaning.
    #[must_use]
    pub fn unknown(self, steps: f32) -> TimingSignal {
        self.with(Level::Unknown, steps)
    }

    /// Only a resistor pulls the line up.
    #[must_use]
    pub fn pulled_up(self, steps: f32) -> TimingSignal {
        self.with(Level::PulledUp, steps)
    }

    /// Only a resistor pulls the line down.
    #[must_use]
    pub fn pulled_down(self, steps: f32) -> TimingSignal {
        self.with(Level::PulledDown, steps)
    }

    /// A value on several lines, with its words, which may be empty.
    #[must_use]
    pub fn value(self, words: impl Into<String>, steps: f32) -> TimingSignal {
        self.with(Level::Value(words.into(), None), steps)
    }

    /// A value on an area with a color, such as one for each kind of word.
    #[must_use]
    pub fn colored(self, words: impl Into<String>, steps: f32, tone: Tone) -> TimingSignal {
        self.with(Level::Value(words.into(), Some(tone)), steps)
    }

    /// The periods of a clock.
    #[must_use]
    pub fn clock(mut self, clock: Clock) -> TimingSignal {
        let half = clock.period / 2.0;
        for _ in 0..clock.periods {
            for first in [true, false] {
                let level = if first == clock.high_first {
                    Level::High
                } else {
                    Level::Low
                };
                self.push(level, half, true, first && clock.arrows);
            }
            if self.wrong.is_some() {
                break;
            }
        }
        self
    }

    /// Breaks the line half a step before here: some time is left out there.
    #[must_use]
    pub fn gap(mut self) -> TimingSignal {
        self.gaps.push(self.now - 0.5);
        self
    }

    /// Names the edge that comes next, for a [`TimingLink`].
    #[must_use]
    pub fn mark(mut self, name: impl Into<String>) -> TimingSignal {
        self.marks.push((name.into(), self.now));
        self
    }

    /// Moves the whole signal to a later time, or with a negative number to an earlier one; what
    /// then lies before the start is cut off.
    #[must_use]
    pub fn delay(mut self, steps: f32) -> TimingSignal {
        self.delay = steps;
        self
    }

    /// Checks what was given and moves the pieces by the delay.
    fn settle(&mut self, index: usize) -> Result<(), ModelError> {
        let far = self.delay;
        if !far.is_finite() || matches!(self.wrong, Some(ModelError::NonFinite { .. })) {
            return Err(ModelError::NonFinite { index });
        }
        if let Some(wrong) = self.wrong.take() {
            return Err(wrong);
        }
        if self.now + far > MOST_TIME {
            return Err(ModelError::LimitExceeded { limit: "time" });
        }
        if self.gaps.len() > MOST_PIECES || self.marks.len() > MOST_PIECES {
            return Err(ModelError::LimitExceeded { limit: "pieces" });
        }
        for piece in &mut self.pieces {
            if piece.from + far < 0.0 {
                piece.arrow = false;
            }
            piece.from = (piece.from + far).max(0.0);
            piece.to += far;
        }
        self.pieces.retain(|p| p.to > p.from);
        self.gaps.iter_mut().for_each(|at| *at += far);
        let last = self.pieces.last().map_or(0.0, |p| p.to);
        self.gaps.retain(|at| *at > 0.0 && *at < last);
        for (_, at) in &mut self.marks {
            *at = (*at + far).max(0.0);
        }
        self.delay = 0.0;
        Ok(())
    }
}

/// A row of a [`TimingDiagram`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TimingRow {
    /// A signal.
    Signal(TimingSignal),
    /// Some room between two signals.
    Space,
    /// The rows up to the matching [`TimingRow::End`] belong together below this name.
    Group(String),
    /// The end of the last group that is still open.
    End,
}

impl From<TimingSignal> for TimingRow {
    fn from(signal: TimingSignal) -> TimingRow {
        TimingRow::Signal(signal)
    }
}

/// How a [`TimingLink`] is led.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Lead {
    /// In a curve.
    #[default]
    Curve,
    Straight,
    /// Along the axes; the turn is at this share of the way across, in percent.
    Steps(u8),
    /// As a measure below the signals.
    Measure,
}

/// What joins two marks of a [`TimingDiagram`]: an arrow from a cause to its effect, or a measure of the
/// time between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingLink {
    id: Id,
    ends: [String; 2],
    words: String,
    lead: Lead,
    /// Whether there is an arrow head at the first and at the last end.
    heads: [bool; 2],
}

impl TimingLink {
    /// A curved arrow from the edge with the mark `from` to the one with the mark `to`.
    pub fn new(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> TimingLink {
        TimingLink {
            id: Id::new(id),
            ends: [from.into(), to.into()],
            words: String::new(),
            lead: Lead::Curve,
            heads: [false, true],
        }
    }

    /// A measure of the time between two marks. Without words it says the time.
    pub fn measure(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> TimingLink {
        TimingLink {
            lead: Lead::Measure,
            heads: [true; 2],
            ..TimingLink::new(id, from, to)
        }
    }

    /// What stands at it, such as the name of a time in a data sheet.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> TimingLink {
        self.words = words.into();
        self
    }

    /// Leads an arrow straight instead of in a curve.
    #[must_use]
    pub fn straight(mut self) -> TimingLink {
        if self.lead != Lead::Measure {
            self.lead = Lead::Straight;
        }
        self
    }
}

/// The numbers above a [`TimingDiagram`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ticks {
    first: f64,
    each: f64,
    /// Whether a number stands for the time between two lines instead of for a line.
    between: bool,
}

/// Signals below each other over one time axis.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimingDiagram {
    rows: Vec<TimingRow>,
    links: Vec<TimingLink>,
    /// The row and the time of each mark that a link can use.
    marks: BTreeMap<String, (usize, f32)>,
    title: String,
    note: String,
    ticks: Option<Ticks>,
    unit: Option<(f64, String)>,
    guides: Vec<(f32, String)>,
    wide: f32,
}

impl TimingDiagram {
    /// Checks a diagram.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above one of the limits, [`ModelError::DuplicateId`] for an
    /// identity or a mark that occurs twice, [`ModelError::UnknownId`] for a link to a mark that is not
    /// there, [`ModelError::NonFinite`] for a length that is no number, and
    /// [`ModelError::InvalidDomain`] for a length that is not above 0 and for a group without its end or
    /// an end without its group.
    pub fn new(
        mut rows: Vec<TimingRow>,
        links: Vec<TimingLink>,
    ) -> Result<TimingDiagram, ModelError> {
        if rows.len() > MOST_ROWS {
            return Err(ModelError::LimitExceeded { limit: "rows" });
        }
        if links.len() > MOST_TIMING_LINKS {
            return Err(ModelError::LimitExceeded { limit: "links" });
        }
        let (mut open, mut pieces) = (0_usize, 0);
        let mut ids = BTreeSet::new();
        let mut marks = BTreeMap::new();
        let twice = |id: Id| Err(ModelError::DuplicateId { id });
        for (index, row) in rows.iter_mut().enumerate() {
            match row {
                TimingRow::Space => {}
                TimingRow::Group(_) => open += 1,
                TimingRow::End => open = open.checked_sub(1).ok_or(ModelError::InvalidDomain)?,
                TimingRow::Signal(signal) => {
                    signal.settle(index)?;
                    pieces += signal.pieces.len() + signal.gaps.len();
                    let own = signal.values().map(|(id, _)| id);
                    for id in own.chain([signal.id.clone()]) {
                        if !ids.insert(id.clone()) {
                            return twice(id);
                        }
                    }
                    for (name, at) in &signal.marks {
                        if marks.insert(name.clone(), (index, *at)).is_some() {
                            return twice(Id::new(name.clone()));
                        }
                    }
                }
            }
            if open > MOST_DEPTH {
                return Err(ModelError::LimitExceeded { limit: "depth" });
            }
            if pieces > MOST_PIECES {
                return Err(ModelError::LimitExceeded { limit: "pieces" });
            }
        }
        if open > 0 {
            return Err(ModelError::InvalidDomain);
        }
        for link in &links {
            if !ids.insert(link.id.clone()) {
                return twice(link.id.clone());
            }
            if let Some(end) = link.ends.iter().find(|end| !marks.contains_key(*end)) {
                let id = Id::new(end.clone());
                return Err(ModelError::UnknownId { id });
            }
        }
        Ok(TimingDiagram {
            rows,
            links,
            marks,
            wide: 1.0,
            ..TimingDiagram::default()
        })
    }

    /// Reads a diagram in WaveJSON, the notation of WaveDrom. The signals get the identities
    /// `signal-1`, `signal-2` and so on, the links `link-1` and so on. What only sets a look, such as
    /// a skin, is left out, and so is a link to a mark that is not there.
    ///
    /// Three names are read that WaveDrom does not know and leaves out: `activeLow: true` in a signal is
    /// [`TimingSignal::active_low`], `guides: [[1.5, 'words'], 2.5]` gives the lines of
    /// [`guide`](TimingDiagram::guide), and `config: { step: 10, unit: 'ns' }` says how long a
    /// [`step`](TimingDiagram::step) is.
    ///
    /// # Errors
    ///
    /// A [`WaveError`](super::WaveError) with the place where the text cannot be read, or with the fault of its data.
    pub fn from_wavejson(text: &str) -> Result<TimingDiagram, super::WaveError> {
        wavejson::diagram(text)
    }

    /// A title above the diagram.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> TimingDiagram {
        self.title = title.into();
        self
    }

    /// A note below the diagram.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> TimingDiagram {
        self.note = note.into();
        self
    }

    /// Numbers the lines between the steps, from this number.
    #[must_use]
    pub fn numbered(mut self, first: i32) -> TimingDiagram {
        self.ticks = Some(Ticks {
            first: f64::from(first),
            each: 1.0,
            between: false,
        });
        self
    }

    /// Numbers the steps themselves, from this number.
    #[must_use]
    pub fn counted(mut self, first: i32) -> TimingDiagram {
        self.ticks = Some(Ticks {
            first: f64::from(first),
            each: 1.0,
            between: true,
        });
        self
    }

    /// How long a step is, such as `10.0` and `"ns"`. The axis, the measures and the words for screen
    /// readers then say times. A step that is no positive number changes nothing.
    #[must_use]
    pub fn step(mut self, long: f64, unit: impl Into<String>) -> TimingDiagram {
        if long.is_finite() && long > 0.0 {
            self.unit = Some((long, unit.into()));
            self.ticks = Some(Ticks {
                first: 0.0,
                each: long,
                between: false,
            });
        }
        self
    }

    /// A line through all signals at a time in steps, such as where data are read, with words below it
    /// that may be empty. One outside of the diagram, and one above [`MOST_TIMING_LINKS`], is left out.
    #[must_use]
    pub fn guide(mut self, at: f32, words: impl Into<String>) -> TimingDiagram {
        if (0.0..=MOST_TIME).contains(&at) && self.guides.len() < MOST_TIMING_LINKS {
            self.guides.push((at, words.into()));
        }
        self
    }

    /// How long the diagram is, in steps.
    pub fn steps(&self) -> f32 {
        let ends = self.signals().filter_map(|s| s.pieces.last());
        ends.fold(0.0, |far, piece| piece.to.max(far))
    }

    /// The signals in their order.
    fn signals(&self) -> impl Iterator<Item = &TimingSignal> {
        self.rows.iter().filter_map(|row| match row {
            TimingRow::Signal(signal) => Some(signal),
            _ => None,
        })
    }
}

impl TimingSignal {
    /// The values that can be selected, with their identities `<signal>/<n>`, from 1.
    fn values(&self) -> impl Iterator<Item = (Id, &Piece)> {
        let own = self.pieces.iter();
        let own = own.filter(|p| matches!(p.level, Level::Value(..)));
        own.enumerate().map(|(n, piece)| {
            let id = Id::new(format!("{}/{}", self.id.as_str(), n + 1));
            (id, piece)
        })
    }
}
