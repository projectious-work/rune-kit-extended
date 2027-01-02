//! Notes that each person writes for themselves until all are shown.

use std::collections::{BTreeMap, BTreeSet};

use super::Stamp;
use crate::model::base::{Id, PEOPLE};

/// The most notes that are named together.
const NOTES: usize = 20_000;

/// A change of what is hidden.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VeilChange {
    /// From now on new notes are hidden from the others.
    Drawn {
        /// When, and by whom.
        stamp: Stamp,
        /// The notes that were there before, which stay to be read.
        open: Vec<Id>,
    },
    /// All notes are shown.
    Lifted {
        /// When, and by whom.
        stamp: Stamp,
    },
    /// Someone wrote notes, which they alone can read.
    Wrote {
        /// Which time of hidden writing it belongs to.
        veil: Stamp,
        /// Which notes.
        notes: Vec<Id>,
    },
}

/// Whether notes are written hidden, and who wrote which. It hides them from a glance only: the notes
/// themselves are part of the drawing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Veil {
    last: Option<Stamp>,
    drawn: bool,
    open: BTreeSet<Id>,
    wrote: BTreeMap<Id, BTreeSet<Id>>,
    /// Notes of a time of hidden writing that this person has not heard of yet, with their writers.
    early: BTreeMap<Id, (Stamp, BTreeSet<Id>)>,
}

impl Veil {
    /// Whether notes are written hidden now.
    pub fn is_drawn(&self) -> bool {
        self.drawn
    }

    /// Who hid or showed the notes last.
    pub fn by(&self) -> Option<&Id> {
        self.last.as_ref().map(|last| &last.by)
    }

    /// Whether this person must not read a note.
    pub fn hides(&self, note: &Id, me: &Id) -> bool {
        self.drawn && !self.open.contains(note) && !self.has(me, note)
    }

    fn has(&self, who: &Id, note: &Id) -> bool {
        self.wrote.get(who).is_some_and(|own| own.contains(note))
    }

    /// The notes that this person wrote since then.
    pub fn wrote(&self, who: &Id) -> impl Iterator<Item = &Id> {
        self.wrote.get(who).into_iter().flatten()
    }

    /// Hides new notes from now on; `open` are those that are there.
    pub fn draw(&self, me: &Id, open: impl IntoIterator<Item = Id>) -> Option<VeilChange> {
        (!self.drawn).then(|| VeilChange::Drawn {
            stamp: Stamp::after(self.last.as_ref(), me),
            open: open.into_iter().take(NOTES).collect(),
        })
    }

    /// Shows all notes.
    pub fn lift(&self, me: &Id) -> Option<VeilChange> {
        self.drawn.then(|| VeilChange::Lifted {
            stamp: Stamp::after(self.last.as_ref(), me),
        })
    }

    /// Says that the user wrote these new notes. Those of which someone else said so stay theirs.
    pub fn write(&self, notes: impl IntoIterator<Item = Id>) -> Option<VeilChange> {
        let veil = self.last.clone().filter(|_| self.drawn)?;
        let known = |note: &Id| self.wrote.values().any(|own| own.contains(note));
        let new = |note: &Id| !self.open.contains(note) && !known(note);
        let notes: Vec<Id> = notes.into_iter().filter(new).take(NOTES).collect();
        (!notes.is_empty()).then_some(VeilChange::Wrote { veil, notes })
    }

    pub(super) fn apply(&mut self, change: &VeilChange, who: &Id, leap: u64) -> bool {
        match change {
            VeilChange::Drawn { stamp, open } => {
                let takes = self.takes(stamp, who, leap) && open.len() <= NOTES;
                if takes {
                    self.set(stamp, true);
                    self.open = open.iter().cloned().collect();
                }
                takes
            }
            VeilChange::Lifted { stamp } => {
                let takes = self.takes(stamp, who, leap);
                if takes {
                    self.set(stamp, false);
                }
                takes
            }
            VeilChange::Wrote { veil, notes } => {
                if notes.len() > NOTES {
                    return false;
                }
                if !self.drawn || self.last.as_ref() != Some(veil) {
                    self.wait(veil, notes, who, leap);
                    return false;
                }
                if !self.wrote.contains_key(who) && self.wrote.len() >= PEOPLE {
                    return false;
                }
                let own = self.wrote.entry(who.clone()).or_default();
                let before = own.len();
                for note in notes {
                    if own.len() < NOTES {
                        own.insert(note.clone());
                    }
                }
                own.len() > before
            }
        }
    }

    /// Keeps what came before the beginning of its time: who began it may be farther away than the writer.
    fn wait(&mut self, veil: &Stamp, notes: &[Id], who: &Id, leap: u64) {
        let room = self.early.contains_key(who) || self.early.len() < PEOPLE;
        if !room || !veil.follows(self.last.as_ref(), leap) {
            return;
        }
        let new = || (veil.clone(), BTreeSet::new());
        let (of, known) = self.early.entry(who.clone()).or_insert_with(new);
        if *of < *veil {
            *of = veil.clone();
            known.clear();
        }
        if of == veil {
            let left = NOTES.saturating_sub(known.len());
            known.extend(notes.iter().take(left).cloned());
        }
    }

    fn takes(&self, stamp: &Stamp, who: &Id, leap: u64) -> bool {
        stamp.by == *who && stamp.follows(self.last.as_ref(), leap)
    }

    fn set(&mut self, stamp: &Stamp, drawn: bool) {
        self.last = Some(stamp.clone());
        self.drawn = drawn;
        self.open.clear();
        self.wrote.clear();
        for (who, (of, notes)) in std::mem::take(&mut self.early) {
            if of == *stamp && drawn {
                self.wrote.insert(who, notes);
            } else if of > *stamp {
                self.early.insert(who, (of, notes));
            }
        }
    }

    pub(super) fn recap(&self) -> Vec<(Id, VeilChange)> {
        let Some(stamp) = self.last.clone() else {
            return Vec::new();
        };
        if !self.drawn {
            return vec![(stamp.by.clone(), VeilChange::Lifted { stamp })];
        }
        let wrote = self.wrote.iter().map(|(who, notes)| {
            let notes = notes.iter().cloned().collect();
            let veil = stamp.clone();
            (who.clone(), VeilChange::Wrote { veil, notes })
        });
        let open = self.open.iter().cloned().collect();
        let drawn = VeilChange::Drawn {
            stamp: stamp.clone(),
            open,
        };
        std::iter::once((stamp.by.clone(), drawn))
            .chain(wrote)
            .collect()
    }
}
