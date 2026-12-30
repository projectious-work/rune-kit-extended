//! The search for a short stretch in sequences.

use std::ops::Range;

use super::Molecule;
use super::residue::{GAP, bases};

/// The most letters of a motif.
const LETTERS: usize = 100;

/// Whether a residue is one that the letter of the motif stands for.
fn fits(wanted: u8, residue: u8, molecule: Molecule) -> bool {
    match molecule {
        Molecule::Protein => match wanted {
            b'X' => true,
            b'B' => matches!(residue, b'B' | b'D' | b'N'),
            b'Z' => matches!(residue, b'Z' | b'E' | b'Q'),
            _ => wanted == residue,
        },
        Molecule::Dna | Molecule::Rna => {
            let (wanted, residue) = (bases(wanted), bases(residue));
            // The residue may not be more open than what is looked for.
            residue != 0 && residue & !wanted == 0
        }
    }
}

/// The letters of a motif; none if one of them cannot occur.
pub(super) fn motif(text: &str, molecule: Molecule) -> Vec<u8> {
    let letters = text.bytes().filter(|b| !b.is_ascii_whitespace());
    let read: Option<Vec<u8>> = letters
        .take(LETTERS)
        .map(|b| super::residue::letter(b, molecule).filter(|l| *l != GAP))
        .collect();
    read.unwrap_or_default()
}

/// The columns from the first to the last residue of each place where the motif is. Gaps inside do
/// not count, and places may overlap.
pub(super) fn places(row: &[u8], motif: &[u8], molecule: Molecule) -> Vec<Range<usize>> {
    if motif.is_empty() {
        return Vec::new();
    }
    let full = row.iter().enumerate().filter(|(_, r)| **r != GAP);
    let (columns, residues): (Vec<usize>, Vec<u8>) = full.map(|(at, r)| (at, *r)).unzip();
    let hit = |window: &[u8]| {
        let mut pairs = window.iter().zip(motif);
        pairs.all(|(r, m)| fits(*m, *r, molecule))
    };
    let windows = residues.windows(motif.len()).enumerate();
    windows
        .filter(|(_, window)| hit(window))
        .map(|(at, _)| columns[at]..columns[at + motif.len() - 1] + 1)
        .collect()
}
