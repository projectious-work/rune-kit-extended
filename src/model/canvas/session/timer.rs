//! The timer that all see. It has no clock: whoever asks gives the time, in milliseconds.

use super::Stamp;
use crate::model::base::Id;

/// The longest time, in milliseconds: a day.
pub const TIMER: i64 = 24 * 60 * 60 * 1_000;

/// What the timer does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimerRun {
    /// It is not in use.
    #[default]
    Off,
    /// It runs until this time.
    Until(i64),
    /// It is paused, with so many milliseconds left.
    Paused(i64),
}

/// What the timer does from now on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimerChange {
    /// When it was changed, and by whom.
    pub stamp: Stamp,
    /// What it does.
    pub run: TimerRun,
}

/// A timer that several people start and stop. The last change counts as a whole, so that all see the same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timer {
    last: Option<TimerChange>,
}

impl Timer {
    /// What it does.
    pub fn run(&self) -> TimerRun {
        self.last.as_ref().map_or(TimerRun::Off, |last| last.run)
    }

    /// How many milliseconds are left at a time, 0 after its end. `None` while it is not in use.
    pub fn left(&self, now: i64) -> Option<i64> {
        match self.run() {
            TimerRun::Off => None,
            TimerRun::Until(end) => Some(end.saturating_sub(now).clamp(0, TIMER)),
            TimerRun::Paused(left) => Some(left),
        }
    }

    fn change(&self, me: &Id, run: TimerRun) -> TimerChange {
        let stamp = Stamp::after(self.last.as_ref().map(|last| &last.stamp), me);
        TimerChange { stamp, run }
    }

    /// Starts it with so many milliseconds.
    pub fn start(&self, me: &Id, now: i64, length: i64) -> TimerChange {
        let end = now.saturating_add(length.clamp(0, TIMER));
        self.change(me, TimerRun::Until(end))
    }

    /// Pauses it, if it runs and has not ended.
    pub fn pause(&self, me: &Id, now: i64) -> Option<TimerChange> {
        let left = self.left(now).filter(|left| *left > 0)?;
        matches!(self.run(), TimerRun::Until(_)).then(|| self.change(me, TimerRun::Paused(left)))
    }

    /// Lets it go on, if it is paused.
    pub fn go_on(&self, me: &Id, now: i64) -> Option<TimerChange> {
        match self.run() {
            TimerRun::Paused(left) => Some(self.start(me, now, left)),
            _ => None,
        }
    }

    /// Gives so many milliseconds more, also after its end.
    pub fn add(&self, me: &Id, now: i64, more: i64) -> Option<TimerChange> {
        let left = self.left(now)?.saturating_add(more).clamp(0, TIMER);
        Some(match self.run() {
            TimerRun::Paused(_) => self.change(me, TimerRun::Paused(left)),
            _ => self.start(me, now, left),
        })
    }

    /// Puts it away.
    pub fn stop(&self, me: &Id) -> Option<TimerChange> {
        (self.run() != TimerRun::Off).then(|| self.change(me, TimerRun::Off))
    }

    pub(super) fn apply(&mut self, change: &TimerChange, who: &Id, leap: u64) -> bool {
        let good = match change.run {
            TimerRun::Paused(left) => (0..=TIMER).contains(&left),
            _ => true,
        };
        let last = self.last.as_ref().map(|last| &last.stamp);
        let takes = good && change.stamp.by == *who && change.stamp.follows(last, leap);
        if takes {
            self.last = Some(change.clone());
        }
        takes
    }

    pub(super) fn recap(&self) -> Option<(Id, TimerChange)> {
        let last = self.last.clone()?;
        Some((last.stamp.by.clone(), last))
    }
}
