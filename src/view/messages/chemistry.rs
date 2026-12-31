//! `ChemistryMessages`: the texts of chemical formulas and structures.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts of the feature `chemistry`, in English by default. A host replaces them with
    /// `Kit::with_ext`.
    ChemistryMessages {
        /// The name of the buttons of a drawing.
        toolbar: "Drawing tools",
        /// The button that copies the formula as text.
        copy: "Copy as text",
        /// The button that writes every carbon atom.
        carbons: "Show all carbon atoms",
        /// The name of a drawing for a screen reader: its title and what it shows.
        named: "{title}: {text}",
        /// What a structure without a molecular formula is called: the number of its atoms.
        structure: "Structure, atoms: {atoms}",
        /// The number of atoms and double bonds whose arrangement in space the drawing does not show.
        unshown: "Arrangement in space not shown at {count} places.",
        /// The first column of the exported table, which tells atoms from bonds.
        column_kind: "Kind",
        /// The number of an atom.
        column_number: "Number",
        /// The element or the group of an atom.
        column_label: "Element",
        /// The charge of an atom.
        column_charge: "Charge",
        /// The hydrogen of an atom.
        column_hydrogen: "Hydrogen",
        /// The first atom of a bond.
        column_from: "From",
        /// The second atom of a bond.
        column_to: "To",
        /// The order of a bond.
        column_order: "Bond order",
        /// The structure of a scheme that a row belongs to.
        column_structure: "Structure",
        /// The formula as text.
        column_formula: "Formula",
        /// An atom, as a kind of row.
        atom: "Atom",
        /// A bond, as a kind of row.
        bond: "Bond",
    }
}
