//! What the residues below each other have in common.

use super::residue::{GAP, class, similar};
use super::{Molecule, ResidueClass};

/// By what an alignment is colored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Shading {
    /// Residues that are as in most of the sequences.
    #[default]
    Identity,
    /// The same, and residues that often take the place of the most frequent one.
    Similarity,
    /// The class of each residue, whatever stands below it.
    Chemistry,
    /// Nothing.
    None,
}

impl Shading {
    /// All of them, in the order of a choice.
    pub const ALL: [Shading; 4] = [
        Shading::Identity,
        Shading::Similarity,
        Shading::Chemistry,
        Shading::None,
    ];
}

/// How one residue is colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Shade {
    /// Not at all.
    Plain,
    /// It often takes the place of the most frequent one.
    Similar,
    /// It is the most frequent one of its column.
    Conserved,
    /// The whole column is the same.
    Invariant,
    /// By its class.
    Class(ResidueClass),
}

/// One column of an alignment.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// Each residue and how often it occurs, the most frequent one first.
    counts: Vec<(u8, u32)>,
    rows: u32,
}

impl Column {
    pub(super) fn of(residues: impl Iterator<Item = u8>) -> Column {
        let mut found = [0u32; 128];
        let mut rows = 0;
        for residue in residues {
            rows += 1;
            if residue != GAP {
                found[usize::from(residue & 127)] += 1;
            }
        }
        let counts = (0u8..128).zip(found).filter(|(_, count)| *count > 0);
        let mut counts: Vec<(u8, u32)> = counts.collect();
        counts.sort_by_key(|&(residue, count)| (std::cmp::Reverse(count), residue));
        Column { counts, rows }
    }

    /// The most frequent residue and the share of the sequences that have it; `None` where all have a
    /// gap. Of residues that are as frequent, the first one of the alphabet counts.
    pub fn most(&self) -> Option<(char, f32)> {
        let &(residue, count) = self.counts.first()?;
        Some((char::from(residue), count as f32 / self.rows as f32))
    }

    /// The residue that stands for the column: the most frequent one, if at least `share` of the
    /// sequences have it.
    pub fn consensus(&self, share: f32) -> Option<char> {
        self.most().filter(|m| m.1 >= share).map(|m| m.0)
    }

    /// How much the column says, in bits, divided among its residues by how often they occur; the
    /// smallest one first, as a sequence logo piles them up. A few sequences say less than many, so the
    /// error of a small sample is taken off (Schneider, 1986). Gaps make the pile lower.
    pub fn bits(&self, molecule: Molecule) -> Vec<(char, f32)> {
        let kinds: f32 = match molecule {
            Molecule::Protein => 20.0,
            Molecule::Dna | Molecule::Rna => 4.0,
        };
        let here: f32 = self.counts.iter().map(|c| c.1 as f32).sum();
        if here == 0.0 {
            return Vec::new();
        }
        let share = |count: u32| count as f32 / here;
        let entropy: f32 = self
            .counts
            .iter()
            .map(|c| share(c.1))
            .map(|p| -p * p.log2())
            .sum();
        let error = (kinds - 1.0) / (2.0 * std::f32::consts::LN_2 * here);
        let height = (kinds.log2() - entropy - error).max(0.0) * here / self.rows as f32;
        let piled = self.counts.iter().rev();
        piled
            .map(|&(residue, count)| (char::from(residue), height * share(count)))
            .filter(|(_, bits)| *bits > 0.0)
            .collect()
    }

    pub(super) fn shade(&self, residue: u8, by: Shading, molecule: Molecule, share: f32) -> Shade {
        if residue == GAP {
            return Shade::Plain;
        }
        match by {
            Shading::None => Shade::Plain,
            Shading::Chemistry => class(residue, molecule).map_or(Shade::Plain, Shade::Class),
            Shading::Identity | Shading::Similarity => {
                let Some(&(most, count)) = self.counts.first() else {
                    return Shade::Plain;
                };
                // One sequence alone has nothing to agree with.
                if self.rows < 2 || (count as f32) < share * self.rows as f32 {
                    return Shade::Plain;
                }
                if residue == most {
                    if count == self.rows {
                        Shade::Invariant
                    } else {
                        Shade::Conserved
                    }
                } else if by == Shading::Similarity && similar(residue, most, molecule) {
                    Shade::Similar
                } else {
                    Shade::Plain
                }
            }
        }
    }
}
