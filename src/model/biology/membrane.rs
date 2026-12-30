//! A protein that crosses a membrane.

use std::ops::Range;

use super::residue::{GAP, class, letter};
use super::{Molecule, NotationError, ResidueClass, readable};

/// The most residues, and the most times that the chain crosses the membrane.
const RESIDUES: usize = 3_000;
const STRETCHES: usize = 60;
/// How many residues one crossing may have.
const LENGTHS: std::ops::RangeInclusive<usize> = 3..=60;

/// A side of a membrane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The outside of the cell, drawn above the membrane.
    Outside,
    /// The inside of the cell, drawn below.
    Inside,
}

impl Side {
    /// The other one.
    pub fn other(self) -> Side {
        match self {
            Side::Outside => Side::Inside,
            Side::Inside => Side::Outside,
        }
    }
}

/// The residues of a protein and where it crosses a membrane.
///
/// ```
/// use rune_kit_extended::model::biology::{Membrane, Side};
///
/// // As prediction programs write it: outside, one crossing from 5 to 12, then inside.
/// let protein = Membrane::parse("MKTALLVVAIGGLLRK", "o5-12i")?;
/// assert_eq!(protein.start(), Side::Outside);
/// assert_eq!(protein.side(16), Some(Side::Inside));
/// assert_eq!(protein.stretch_of(8), Some(0));
/// # Ok::<(), rune_kit_extended::model::biology::NotationError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Membrane {
    residues: Vec<u8>,
    /// The places of each crossing, from 0.
    stretches: Vec<Range<usize>>,
    start: Side,
}

impl Membrane {
    /// A protein whose first residue is on the side `start` and which crosses the membrane at these
    /// stretches, each from its first to its last residue, counted from 1. They stand in order and
    /// between two of them is at least one residue.
    pub fn new(
        residues: &str,
        stretches: &[(usize, usize)],
        start: Side,
    ) -> Result<Membrane, NotationError> {
        readable(residues)?;
        let letters = residues.bytes().filter(|b| !b.is_ascii_whitespace());
        let mut read = Vec::new();
        for (at, byte) in letters.enumerate() {
            if at == RESIDUES {
                return Err(NotationError::LimitExceeded { limit: "residues" });
            }
            let unknown = NotationError::UnknownResidue {
                index: 0,
                place: at + 1,
            };
            let found = letter(byte, Molecule::Protein).filter(|l| *l != GAP);
            read.push(found.ok_or(unknown)?);
        }
        if read.is_empty() {
            return Err(NotationError::Empty);
        }
        if stretches.len() > STRETCHES {
            return Err(NotationError::LimitExceeded { limit: "stretches" });
        }
        let mut before: Option<usize> = None;
        let mut places = Vec::with_capacity(stretches.len());
        for (index, &(from, to)) in stretches.iter().enumerate() {
            let apart = before.is_none_or(|end| from > end && from - end > 1);
            let fits = from >= 1 && from <= to && to <= read.len();
            if !fits || !apart || !LENGTHS.contains(&(to - from + 1)) {
                return Err(NotationError::InvalidStretch { index });
            }
            before = Some(to);
            places.push(from - 1..to);
        }
        Ok(Membrane {
            residues: read,
            stretches: places,
            start,
        })
    }

    /// The same from a text such as `o27-49i62-84o`, as TMHMM and Phobius write it: the side by its first
    /// letter, and between two sides the first and last residue of a crossing.
    pub fn parse(residues: &str, topology: &str) -> Result<Membrane, NotationError> {
        let text = topology.trim();
        let wrong = |at: usize| NotationError::Syntax {
            line: 1,
            column: at + 1,
        };
        let side = |at: usize| match text.as_bytes().get(at) {
            Some(b'o' | b'O') => Ok(Side::Outside),
            Some(b'i' | b'I') => Ok(Side::Inside),
            _ => Err(wrong(at)),
        };
        let start = side(0)?;
        let (mut at, mut now, mut stretches) = (1, start, Vec::new());
        while at < text.len() {
            if stretches.len() == STRETCHES {
                return Err(NotationError::LimitExceeded { limit: "stretches" });
            }
            let number = |at: &mut usize| {
                let begin = *at;
                let digits = text.as_bytes()[begin..]
                    .iter()
                    .take_while(|b| b.is_ascii_digit());
                *at += digits.count();
                text[begin..*at].parse::<usize>().map_err(|_| wrong(begin))
            };
            let from = number(&mut at)?;
            if text.as_bytes().get(at) != Some(&b'-') {
                return Err(wrong(at));
            }
            at += 1;
            let to = number(&mut at)?;
            // Each crossing leads to the other side.
            if side(at)? != now.other() {
                return Err(wrong(at));
            }
            now = now.other();
            at += 1;
            stretches.push((from, to));
        }
        Membrane::new(residues, &stretches, start)
    }

    /// How many residues there are.
    pub fn len(&self) -> usize {
        self.residues.len()
    }

    /// Whether there are none, which [`Self::new`] refuses.
    pub fn is_empty(&self) -> bool {
        self.residues.is_empty()
    }

    /// The residue with this number, from 1.
    pub fn residue(&self, number: usize) -> Option<char> {
        let residue = self.residues.get(number.checked_sub(1)?)?;
        Some(char::from(*residue))
    }

    /// The class of the residue with this number.
    pub fn class(&self, number: usize) -> Option<ResidueClass> {
        class(
            *self.residues.get(number.checked_sub(1)?)?,
            Molecule::Protein,
        )
    }

    /// The side of the first residue.
    pub fn start(&self) -> Side {
        self.start
    }

    /// The first and last residue of each crossing.
    pub fn stretches(&self) -> impl ExactSizeIterator<Item = (usize, usize)> + '_ {
        self.stretches.iter().map(|s| (s.start + 1, s.end))
    }

    /// Which crossing a residue is in, from 0.
    pub fn stretch_of(&self, number: usize) -> Option<usize> {
        let at = number.checked_sub(1)?;
        self.stretches.iter().position(|s| s.contains(&at))
    }

    /// The side of a residue that is not in the membrane.
    pub fn side(&self, number: usize) -> Option<Side> {
        let at = number.checked_sub(1).filter(|at| *at < self.len())?;
        if self.stretch_of(number).is_some() {
            return None;
        }
        let crossed = self.stretches.iter().filter(|s| s.end <= at).count();
        Some(self.after(crossed))
    }

    /// The side after so many crossings.
    pub(super) fn after(&self, crossed: usize) -> Side {
        if crossed.is_multiple_of(2) {
            self.start
        } else {
            self.start.other()
        }
    }

    /// The letters of a crossing.
    pub(super) fn letters(&self, stretch: usize) -> &[u8] {
        let places = self.stretches.get(stretch).cloned();
        &self.residues[places.unwrap_or(0..0)]
    }
}
