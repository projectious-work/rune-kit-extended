//! Sequences under each other, so that what belongs together stands in one column.

use std::collections::HashSet;
use std::ops::Range;

use super::residue::{GAP, class, letter};
use super::{Column, Molecule, NotationError, ResidueClass, Shade, Shading, motif};
use super::{name_of, readable};

/// The most sequences and columns, and the most places of all sequences together.
const SEQUENCES: usize = 2_000;
const COLUMNS: usize = 100_000;
const PLACES: usize = 4_000_000;

/// The share of the letters that must be bases, if a text does not say what it is.
const BASES: f32 = 0.9;

/// One row of an alignment. `-`, `.` and `~` are gaps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence {
    name: String,
    residues: Vec<u8>,
    first: usize,
}

impl Sequence {
    /// A sequence with its gaps. White space does not count.
    pub fn new(name: impl AsRef<str>, residues: impl AsRef<str>) -> Sequence {
        let text = residues.as_ref().bytes();
        Sequence {
            name: name_of(name.as_ref()),
            residues: text.filter(|b| !b.is_ascii_whitespace()).collect(),
            first: 1,
        }
    }

    /// The number of its first residue, where only a part of the whole is shown; 1 unless said
    /// otherwise.
    pub fn starts_at(mut self, number: usize) -> Sequence {
        self.first = number;
        self
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Sequences of the same length, column by column.
///
/// ```
/// use rune_kit_extended::model::biology::Alignment;
///
/// let globins = Alignment::parse(">human\nVLSPADKTNV\n>horse\nVLSAADKTNV\n")?;
/// assert_eq!((globins.sequences().len(), globins.width()), (2, 10));
/// assert_eq!(globins.residue(1, 3), Some('A'));
/// assert_eq!(globins.identity(0, 1), Some(0.9));
/// # Ok::<(), rune_kit_extended::model::biology::NotationError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Alignment {
    molecule: Molecule,
    sequences: Vec<Sequence>,
    columns: Vec<Column>,
}

impl Alignment {
    /// An alignment of these sequences. All are as long as the first one, and their names differ.
    pub fn new(
        molecule: Molecule,
        mut sequences: Vec<Sequence>,
    ) -> Result<Alignment, NotationError> {
        let width = sequences.first().map_or(0, |s| s.residues.len());
        if width == 0 {
            return Err(NotationError::Empty);
        }
        if sequences.len() > SEQUENCES {
            return Err(NotationError::LimitExceeded { limit: "sequences" });
        }
        if width > COLUMNS || width * sequences.len() > PLACES {
            return Err(NotationError::LimitExceeded { limit: "columns" });
        }
        let mut names = HashSet::new();
        for (index, sequence) in sequences.iter_mut().enumerate() {
            if sequence.residues.len() != width {
                return Err(NotationError::UnequalLength { index });
            }
            if !names.insert(sequence.name.clone()) {
                return Err(NotationError::Duplicate { index });
            }
            for (place, residue) in sequence.residues.iter_mut().enumerate() {
                let place = place + 1;
                let unknown = NotationError::UnknownResidue { index, place };
                *residue = letter(*residue, molecule).ok_or(unknown)?;
            }
        }
        let column = |at: usize| Column::of(sequences.iter().map(|s| s.residues[at]));
        let columns = (0..width).map(column).collect();
        Ok(Alignment {
            molecule,
            sequences,
            columns,
        })
    }

    /// Reads a text in the format FASTA, or in that of Clustal, which starts with a word such as
    /// `CLUSTAL` or `MUSCLE`. What the sequences are made of follows from their letters.
    pub fn parse(text: &str) -> Result<Alignment, NotationError> {
        readable(text)?;
        let first = text.lines().find(|line| !line.trim().is_empty());
        let sequences = if first.is_some_and(|line| line.trim_start().starts_with('>')) {
            fasta(text)?
        } else {
            clustal(text)?
        };
        let molecule = guess(&sequences);
        Alignment::new(molecule, sequences)
    }

    /// What the sequences are made of.
    pub fn molecule(&self) -> Molecule {
        self.molecule
    }

    /// The sequences, from top to bottom.
    pub fn sequences(&self) -> &[Sequence] {
        &self.sequences
    }

    /// The columns, from left to right.
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// How many columns there are.
    pub fn width(&self) -> usize {
        self.columns.len()
    }

    /// The residue of a sequence in a column; `None` for a gap or outside.
    pub fn residue(&self, row: usize, column: usize) -> Option<char> {
        let residue = *self.sequences.get(row)?.residues.get(column)?;
        (residue != GAP).then(|| char::from(residue))
    }

    /// The letters of a sequence in some columns, with `-` for gaps.
    pub fn text(&self, row: usize, columns: Range<usize>) -> String {
        let row = self.sequences.get(row).map_or(&[][..], |s| &s.residues);
        let end = columns.end.min(row.len());
        let start = columns.start.min(end);
        row[start..end].iter().map(|r| char::from(*r)).collect()
    }

    /// The class of the residue of a sequence in a column.
    pub fn class(&self, row: usize, column: usize) -> Option<ResidueClass> {
        let residue = self.residue(row, column)?;
        class(u8::try_from(residue).ok()?, self.molecule)
    }

    /// How a residue is colored. A column counts where at least `share` of the sequences have its most
    /// frequent residue.
    pub fn shade(&self, row: usize, column: usize, by: Shading, share: f32) -> Shade {
        let residue = self.sequences.get(row).and_then(|s| s.residues.get(column));
        match (residue, self.columns.get(column)) {
            (Some(residue), Some(at)) => at.shade(*residue, by, self.molecule, share),
            _ => Shade::Plain,
        }
    }

    /// The number of the last residue of a sequence up to and with a column, without its gaps; `None`
    /// where none has come yet.
    pub fn number(&self, row: usize, column: usize) -> Option<usize> {
        let sequence = self.sequences.get(row)?;
        let end = (column + 1).min(sequence.residues.len());
        let count = sequence.residues[..end]
            .iter()
            .filter(|r| **r != GAP)
            .count();
        (count > 0).then(|| sequence.first + count - 1)
    }

    /// The share of the columns in which two sequences have the same residue, of those in which both have
    /// one; `None` where there is no such column.
    pub fn identity(&self, a: usize, b: usize) -> Option<f32> {
        let (a, b) = (self.sequences.get(a)?, self.sequences.get(b)?);
        let pairs = a.residues.iter().zip(&b.residues);
        let both = pairs.filter(|(a, b)| **a != GAP && **b != GAP);
        let (same, all) = both.fold((0u32, 0u32), |(same, all), (a, b)| {
            (same + u32::from(a == b), all + 1)
        });
        (all > 0).then(|| same as f32 / all as f32)
    }

    /// The places of a motif as row and columns, from top to bottom, at most `most`. Gaps between its
    /// residues do not count. `X` is any amino acid, and the letters of IUPAC for bases stand for each of
    /// theirs. A motif with a letter that cannot occur is nowhere.
    pub fn find(&self, text: &str, most: usize) -> Vec<(usize, Range<usize>)> {
        let motif = motif::motif(text, self.molecule);
        let rows = self.sequences.iter().enumerate();
        let found = rows.flat_map(|(row, sequence)| {
            let places = motif::places(&sequence.residues, &motif, self.molecule);
            places.into_iter().map(move |columns| (row, columns))
        });
        found.take(most).collect()
    }
}

fn syntax(line: usize, column: usize) -> NotationError {
    NotationError::Syntax { line, column }
}

fn fasta(text: &str) -> Result<Vec<Sequence>, NotationError> {
    let mut sequences: Vec<Sequence> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('>') {
            // The first word is the name, the rest describes it.
            let name = name.split_whitespace().next().unwrap_or_default();
            if name.is_empty() {
                return Err(syntax(number + 1, 2));
            }
            if sequences.len() == SEQUENCES {
                return Err(NotationError::LimitExceeded { limit: "sequences" });
            }
            sequences.push(Sequence::new(name, ""));
        } else if let Some(sequence) = sequences.last_mut() {
            let residues = line.bytes().filter(|b| !b.is_ascii_whitespace());
            sequence.residues.extend(residues);
        } else if !line.is_empty() {
            return Err(syntax(number + 1, 1));
        }
    }
    Ok(sequences)
}

/// Blocks of lines with a name and residues; lines that start with a space hold the marks below.
fn clustal(text: &str) -> Result<Vec<Sequence>, NotationError> {
    let mut lines = text.lines().enumerate();
    let head = lines.find(|(_, line)| !line.trim().is_empty());
    let known = |line: &str| {
        let word = line.split_whitespace().next().unwrap_or_default();
        ["CLUSTAL", "MUSCLE", "PROBCONS", "MAFFT"]
            .iter()
            .any(|k| word.starts_with(k))
    };
    match head {
        None => return Err(NotationError::Empty),
        Some((number, line)) if !known(line) => return Err(syntax(number + 1, 1)),
        Some(_) => {}
    }
    let mut sequences: Vec<Sequence> = Vec::new();
    let mut places = std::collections::HashMap::new();
    for (number, line) in lines {
        if line.trim().is_empty() || line.starts_with(char::is_whitespace) {
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(name), Some(residues)) = (words.next(), words.next()) else {
            return Err(syntax(number + 1, line.chars().count() + 1));
        };
        let at = *places.entry(name).or_insert(sequences.len());
        if at == SEQUENCES {
            return Err(NotationError::LimitExceeded { limit: "sequences" });
        }
        if at == sequences.len() {
            sequences.push(Sequence::new(name, ""));
        }
        sequences[at].residues.extend(residues.bytes());
    }
    Ok(sequences)
}

fn guess(sequences: &[Sequence]) -> Molecule {
    let (mut all, mut bases, mut uracil) = (0usize, 0usize, 0usize);
    let letters = sequences.iter().flat_map(|s| &s.residues);
    for letter in letters.filter(|b| b.is_ascii_alphabetic()) {
        all += 1;
        match letter.to_ascii_uppercase() {
            b'A' | b'C' | b'G' | b'T' | b'N' => bases += 1,
            b'U' => (bases, uracil) = (bases + 1, uracil + 1),
            _ => {}
        }
    }
    if (bases as f32) < BASES * all as f32 {
        Molecule::Protein
    } else if uracil > 0 {
        Molecule::Rna
    } else {
        Molecule::Dna
    }
}
