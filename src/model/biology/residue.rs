//! Residues: the letters of a sequence and what they have in common.

/// What a sequence is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Molecule {
    /// Deoxyribonucleic acid: A, C, G and T.
    Dna,
    /// Ribonucleic acid: A, C, G and U.
    Rna,
    /// Amino acids.
    Protein,
}

/// What residues have in common. A view gives each class a color and names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ResidueClass {
    /// A, I, L, M and V, which avoid water.
    Hydrophobic,
    /// F, W and Y, which have a ring.
    Aromatic,
    /// H, K and R, with a positive charge.
    Basic,
    /// D and E, with a negative charge.
    Acidic,
    /// N, Q, S and T, which like water without a charge.
    Polar,
    /// C, G and P, which shape the chain.
    Special,
    /// The base adenine.
    Adenine,
    /// The base cytosine.
    Cytosine,
    /// The base guanine.
    Guanine,
    /// The bases thymine and uracil.
    Thymine,
}

impl ResidueClass {
    /// The class of a residue, given as a letter; `None` for one that stands for several.
    pub fn of(residue: char, molecule: Molecule) -> Option<ResidueClass> {
        class(u8::try_from(residue.to_ascii_uppercase()).ok()?, molecule)
    }

    /// The classes of the residues of a molecule, in the order of a legend.
    pub fn of_molecule(molecule: Molecule) -> &'static [ResidueClass] {
        use ResidueClass::{
            Acidic, Adenine, Aromatic, Basic, Cytosine, Guanine, Hydrophobic, Polar, Special,
            Thymine,
        };
        match molecule {
            Molecule::Protein => &[Hydrophobic, Aromatic, Basic, Acidic, Polar, Special],
            Molecule::Dna | Molecule::Rna => &[Adenine, Cytosine, Guanine, Thymine],
        }
    }
}

/// The sign of a place without a residue.
pub(super) const GAP: u8 = b'-';

/// The groups of amino acids that often take each other's place (the strong groups of Clustal).
const STRONG: [&[u8]; 9] = [
    b"STA", b"NEQK", b"NHQK", b"NDEQ", b"QHRK", b"MILV", b"MILF", b"HY", b"FYW",
];

/// How strongly an amino acid avoids water (the consensus scale of Eisenberg, 1984).
const HYDROPATHY: [(u8, f32); 20] = [
    (b'A', 0.62),
    (b'R', -2.53),
    (b'N', -0.78),
    (b'D', -0.90),
    (b'C', 0.29),
    (b'Q', -0.85),
    (b'E', -0.74),
    (b'G', 0.48),
    (b'H', -0.40),
    (b'I', 1.38),
    (b'L', 1.06),
    (b'K', -1.50),
    (b'M', 0.64),
    (b'F', 1.19),
    (b'P', 0.12),
    (b'S', -0.18),
    (b'T', -0.05),
    (b'W', 0.81),
    (b'Y', 0.26),
    (b'V', 1.08),
];

/// The letter as it is kept: a large one, with one sign for every gap. `None` is no residue.
pub(super) fn letter(byte: u8, molecule: Molecule) -> Option<u8> {
    let large = byte.to_ascii_uppercase();
    match (large, molecule) {
        (b'-' | b'.' | b'~', _) => Some(GAP),
        (b'A'..=b'Z' | b'*', Molecule::Protein) => Some(large),
        (b'U', Molecule::Dna) => Some(b'T'),
        (b'T', Molecule::Rna) => Some(b'U'),
        // The bases and the letters of IUPAC for several possible ones.
        (
            b'A' | b'C' | b'G' | b'T' | b'U' | b'R' | b'Y' | b'S' | b'W' | b'K' | b'M' | b'B'
            | b'D' | b'H' | b'V' | b'N',
            Molecule::Dna | Molecule::Rna,
        ) => Some(large),
        _ => None,
    }
}

pub(super) fn class(residue: u8, molecule: Molecule) -> Option<ResidueClass> {
    Some(match (molecule, residue) {
        (Molecule::Protein, b'A' | b'I' | b'L' | b'M' | b'V') => ResidueClass::Hydrophobic,
        (Molecule::Protein, b'F' | b'W' | b'Y') => ResidueClass::Aromatic,
        (Molecule::Protein, b'H' | b'K' | b'R') => ResidueClass::Basic,
        (Molecule::Protein, b'D' | b'E') => ResidueClass::Acidic,
        (Molecule::Protein, b'N' | b'Q' | b'S' | b'T') => ResidueClass::Polar,
        (Molecule::Protein, b'C' | b'G' | b'P') => ResidueClass::Special,
        (Molecule::Protein, _) => return None,
        (_, b'A') => ResidueClass::Adenine,
        (_, b'C') => ResidueClass::Cytosine,
        (_, b'G') => ResidueClass::Guanine,
        (_, b'T' | b'U') => ResidueClass::Thymine,
        _ => return None,
    })
}

/// Whether two residues that differ often take each other's place.
pub(super) fn similar(a: u8, b: u8, molecule: Molecule) -> bool {
    match molecule {
        Molecule::Protein => STRONG.iter().any(|g| g.contains(&a) && g.contains(&b)),
        Molecule::Dna | Molecule::Rna => {
            let ring = |r: u8| match r {
                b'A' | b'G' => Some(true),
                b'C' | b'T' | b'U' => Some(false),
                _ => None,
            };
            ring(a).is_some() && ring(a) == ring(b)
        }
    }
}

/// How strongly an amino acid avoids water; above zero it does. `None` for an unknown one.
pub(super) fn hydropathy(residue: u8) -> Option<f32> {
    let found = HYDROPATHY.iter().find(|(r, _)| *r == residue);
    found.map(|(_, value)| *value)
}

/// The bases that a letter of IUPAC stands for, as a set of bits.
pub(super) fn bases(residue: u8) -> u8 {
    const A: u8 = 1;
    const C: u8 = 2;
    const G: u8 = 4;
    const T: u8 = 8;
    match residue {
        b'A' => A,
        b'C' => C,
        b'G' => G,
        b'T' | b'U' => T,
        b'R' => A | G,
        b'Y' => C | T,
        b'S' => G | C,
        b'W' => A | T,
        b'K' => G | T,
        b'M' => A | C,
        b'B' => C | G | T,
        b'D' => A | G | T,
        b'H' => A | C | T,
        b'V' => A | C | G,
        b'N' => A | C | G | T,
        _ => 0,
    }
}
