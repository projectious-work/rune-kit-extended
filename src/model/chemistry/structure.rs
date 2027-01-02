//! `Structure`: the atoms and bonds of one or more molecules, each atom with its place.

use std::collections::BTreeMap;

use super::sketch::{Measure, Sketch};
use super::{ChemistryError, arrange, chemfig, smiles, strokes};

/// How many pairs of electrons a bond has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Order {
    /// Drawn as nothing: atoms of a ring that only stand beside each other.
    None,
    Single,
    Double,
    Triple,
    Quadruple,
}

impl Order {
    pub(super) fn count(self) -> u8 {
        match self {
            Order::None => 0,
            Order::Single => 1,
            Order::Double => 2,
            Order::Triple => 3,
            Order::Quadruple => 4,
        }
    }
}

/// How a bond is drawn beyond its order. The narrow end of a wedge is at the first atom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Look {
    #[default]
    Plain,
    /// Toward the reader.
    Wedge,
    /// Away from the reader.
    Hashed,
    /// A wedge of which only the outline is drawn.
    Hollow,
    /// A weak bond, such as one of hydrogen.
    Dashed,
    /// Toward or away, unknown.
    Wavy,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Bond {
    pub ends: [usize; 2],
    /// Which piece of the label of each end the bond belongs to, for labels of several atoms.
    pub pieces: [Option<usize>; 2],
    pub order: Order,
    pub look: Look,
    /// Where the second line of a double bond stands.
    pub side: Side,
}

/// The place of the second line of a double bond, seen from the first atom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Side {
    /// Inside a ring, or where the neighbors are.
    #[default]
    Free,
    /// Both lines stand beside the axis.
    Middle,
    Left,
    Right,
}

impl Bond {
    pub(super) fn new(a: usize, b: usize, order: Order) -> Bond {
        Bond {
            ends: [a, b],
            pieces: [None; 2],
            order,
            look: Look::Plain,
            side: Side::Free,
        }
    }

    /// The other end of the bond.
    pub(super) fn other(&self, atom: usize) -> usize {
        if self.ends[0] == atom {
            self.ends[1]
        } else {
            self.ends[0]
        }
    }
}

/// The order of the neighbors around an atom, as SMILES writes it. `None` is its hydrogen.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Turn {
    pub around: Vec<Option<usize>>,
    /// Seen from the first neighbor, the others follow each other clockwise.
    pub clockwise: bool,
}

/// Which neighbors of a double bond stand on the same side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sides {
    pub bond: usize,
    pub outer: [usize; 2],
    pub same: bool,
}

/// Where an atom stands from another one, when labels of several letters lie between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hook {
    pub from: usize,
    /// The piece of the label of `from` where the bond begins, and that of this atom where it ends.
    pub pieces: [usize; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Atom {
    /// The symbol of the element, or `*`. Empty for a corner without a letter.
    pub symbol: String,
    pub isotope: u16,
    pub charge: i8,
    pub hydrogens: u8,
    /// The label as the host wrote it, piece by piece, in the notation of chemfig.
    pub written: Option<Vec<String>>,
    pub turn: Option<Turn>,
    pub hook: Option<Hook>,
    /// In lengths of a bond, with y upward.
    pub at: [f32; 2],
}

/// Which carbon atoms are written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Carbons {
    /// None, as in most drawings: each corner and each end is a carbon atom.
    #[default]
    Hidden,
    /// Those at the ends of a chain, such as CH₃.
    Ends,
    /// All of them, with their hydrogen.
    All,
}

/// How aromatic rings are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aromatic {
    /// With double bonds at every other place.
    #[default]
    Bonds,
    /// With a circle inside.
    Circle,
}

/// The choices for the drawing of a [`Structure`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct StructureLook {
    /// Which carbon atoms are written; a structure from chemfig shows what its text says.
    pub carbons: Carbons,
    /// How aromatic rings are drawn; a structure from chemfig shows what its text says.
    pub aromatic: Aromatic,
    /// Whether the letters have the colors that chemists use for the elements.
    pub colored: bool,
}

impl StructureLook {
    /// The same with these carbon atoms written.
    #[must_use]
    pub fn carbons(mut self, carbons: Carbons) -> Self {
        self.carbons = carbons;
        self
    }

    /// The same with aromatic rings drawn like this.
    #[must_use]
    pub fn aromatic(mut self, aromatic: Aromatic) -> Self {
        self.aromatic = aromatic;
        self
    }

    /// The same with or without colors for the elements.
    #[must_use]
    pub fn colored(mut self, colored: bool) -> Self {
        self.colored = colored;
        self
    }
}

/// One or more molecules with the place of each atom.
///
/// ```
/// use rune_kit_extended::model::chemistry::Structure;
///
/// let caffeine = Structure::from_smiles("CN1C=NC2=C1C(=O)N(C(=O)N2C)C")?;
/// assert_eq!(caffeine.formula().as_deref(), Some("C8H10N4O2"));
/// let same_ring = Structure::from_chemfig("*6(-=-=-=)")?;
/// assert_eq!(same_ring.atoms(), 6);
/// # Ok::<(), rune_kit_extended::model::chemistry::ChemistryError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    pub(super) atoms: Vec<Atom>,
    pub(super) bonds: Vec<Bond>,
    /// Rings whose atoms are aromatic.
    pub(super) aromatic: Vec<Vec<usize>>,
    /// Circles that the text asks for: the middle in lengths of a bond, the atom it hangs on, the
    /// radius and the angles in degrees.
    pub(super) circles: Vec<Circle>,
    /// The rings, for the side of the second line of a double bond.
    pub(super) rings: Vec<Vec<usize>>,
    pub(super) sides: Vec<Sides>,
    /// Atoms and double bonds whose arrangement in space the drawing does not show.
    pub(super) unshown: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Circle {
    pub middle: [f32; 2],
    pub from: usize,
    pub radius: f32,
    pub angles: [f32; 2],
}

impl Structure {
    /// Reads a molecule in SMILES (OpenSMILES) and arranges its atoms.
    ///
    /// # Errors
    ///
    /// Any [`ChemistryError`], with the place of the fault in the text.
    pub fn from_smiles(source: &str) -> Result<Structure, ChemistryError> {
        let mut made = smiles::read(source)?;
        arrange::arrange(&mut made);
        Ok(made)
    }

    /// Reads a molecule in the notation of the LaTeX package chemfig, without `\chemfig{}` or with
    /// it. The text says where each atom stands.
    ///
    /// # Errors
    ///
    /// Any [`ChemistryError`], with the place of the fault in the text.
    pub fn from_chemfig(source: &str) -> Result<Structure, ChemistryError> {
        chemfig::read(source)
    }

    /// How many atoms or groups of atoms the structure has, without hydrogen that belongs to them.
    pub fn atoms(&self) -> usize {
        self.atoms.len()
    }

    /// How many bonds it draws.
    pub fn bonds(&self) -> usize {
        self.bonds.iter().filter(|b| b.order != Order::None).count()
    }

    /// The molecular formula in Hill's order: carbon, hydrogen, then the rest by the alphabet.
    /// `None` where atoms are unknown, as in every text of chemfig, whose labels are free.
    pub fn formula(&self) -> Option<String> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let mut charge = 0_i32;
        for atom in &self.atoms {
            if atom.written.is_some() || atom.symbol == "*" || atom.symbol.is_empty() {
                return None;
            }
            *counts.entry(&atom.symbol).or_default() += 1;
            if atom.hydrogens > 0 {
                *counts.entry("H").or_default() += usize::from(atom.hydrogens);
            }
            charge += i32::from(atom.charge);
        }
        let mut order: Vec<&str> = Vec::new();
        if counts.contains_key("C") {
            order.extend(["C", "H"].iter().filter(|e| counts.contains_key(**e)));
        }
        let rest = counts.keys().filter(|e| !order.contains(*e)).copied();
        let rest: Vec<&str> = rest.collect();
        order.extend(rest);
        let mut out = String::new();
        for element in order {
            out.push_str(element);
            let count = counts[element];
            if count > 1 {
                out.push_str(&count.to_string());
            }
        }
        out.push_str(&match charge {
            0 => String::new(),
            1 => "^+".into(),
            -1 => "^-".into(),
            c if c > 0 => format!("^{c}+"),
            c => format!("^{}-", -c),
        });
        Some(out)
    }

    /// The molecular formula with lowered digits, for people to read.
    pub fn formula_text(&self) -> Option<String> {
        let formula = super::Equation::parse(&self.formula()?).ok()?;
        Some(formula.text())
    }

    /// Whether it has carbon atoms that are drawn as corners.
    pub(crate) fn has_corners(&self) -> bool {
        let corner = |a: &Atom| a.written.is_none() && a.symbol == "C";
        self.atoms.iter().any(corner)
    }

    /// The atoms and bonds as rows: number, label, charge, hydrogen; then the bonds.
    #[cfg(feature = "file-export")]
    pub(crate) fn parts(&self) -> (Vec<AtomRow>, Vec<BondRow>) {
        let atoms = self.atoms.iter().map(|a| AtomRow {
            label: match &a.written {
                Some(pieces) => super::letters::plain(pieces),
                None => a.symbol.clone(),
            },
            charge: a.charge,
            hydrogens: a.hydrogens,
        });
        let bonds = self.bonds.iter().filter(|b| b.order != Order::None);
        let bonds = bonds.map(|b| (b.ends, b.order.count()));
        (atoms.collect(), bonds.collect())
    }

    /// How many atoms and double bonds have an arrangement in space that the text gives and the
    /// drawing does not show, such as a double bond in a large ring whose neighbors stand on opposite
    /// sides. A view has to say so.
    pub fn unshown(&self) -> usize {
        self.unshown
    }

    /// The drawing with letters of `size` points; a bond is about twice as long.
    pub fn sketch(&self, size: f32, look: StructureLook, measure: Measure<'_>) -> Sketch {
        strokes::draw(self, size, look, measure)
    }

    /// The numbers of the bonds at each atom.
    pub(super) fn around(&self) -> Vec<Vec<usize>> {
        let mut out = vec![Vec::new(); self.atoms.len()];
        for (at, bond) in self.bonds.iter().enumerate() {
            for end in bond.ends {
                out[end].push(at);
            }
        }
        out
    }
}

#[cfg(feature = "file-export")]
pub(crate) struct AtomRow {
    pub label: String,
    pub charge: i8,
    pub hydrogens: u8,
}

#[cfg(feature = "file-export")]
pub(crate) type BondRow = ([usize; 2], u8);
