//! A drawing as the subject of an export (`chart-export`): its atoms and bonds, or its text.

use rune_kit::Kit;

use super::{ChemicalDrawing, ChemistryState};
use crate::model::chemistry::Structure;
use crate::model::export::{Sheet, SheetCell, SheetColumn};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::ChemistryMessages;

fn text(text: &str) -> SheetCell {
    SheetCell::Text(text.to_owned())
}

fn number(value: impl Into<i64>) -> SheetCell {
    SheetCell::Integer(value.into())
}

fn count(value: usize) -> SheetCell {
    number(i64::try_from(value).unwrap_or(i64::MAX))
}

/// The atoms of a structure, then its bonds, which name their ends by number.
fn rows(out: &mut Sheet, structure: &Structure, name: Option<&str>, words: &ChemistryMessages) {
    let (atoms, bonds) = structure.parts();
    let mut row = |cells: Vec<SheetCell>| {
        let first = name.map(text);
        out.rows.push(first.into_iter().chain(cells).collect());
    };
    for (at, atom) in atoms.iter().enumerate() {
        row(vec![
            text(&words.atom),
            count(at + 1),
            text(&atom.label),
            number(atom.charge),
            number(atom.hydrogens),
        ]);
    }
    for (at, (ends, order)) in bonds.iter().enumerate() {
        let empty = SheetCell::Empty;
        row(vec![
            text(&words.bond),
            count(at + 1),
            empty.clone(),
            empty.clone(),
            empty,
            count(ends[0] + 1),
            count(ends[1] + 1),
            number(*order),
        ]);
    }
}

impl Exportable for ChemistryState {
    fn export_name(&self, kit: &Kit) -> String {
        let title = Some(self.title().to_owned()).filter(|t| !t.is_empty());
        title.unwrap_or_else(|| self.drawing().spoken(&kit.ext::<ChemistryMessages>()))
    }

    /// The text of a formula, or the atoms and bonds of its structures.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<ChemistryMessages>();
        let name = self.export_name(kit);
        let columns = [
            (words.column_kind.as_str(), 12.0),
            (&words.column_number, 12.0),
            (&words.column_label, 14.0),
            (&words.column_charge, 12.0),
            (&words.column_hydrogen, 14.0),
            (&words.column_from, 12.0),
            (&words.column_to, 12.0),
            (&words.column_order, 14.0),
        ];
        Some(match self.drawing() {
            ChemicalDrawing::Equation(equation) => {
                let mut out = Sheet::titled(&name, [(words.column_formula.as_str(), 60.0)]);
                out.rows.push(vec![text(&equation.text())]);
                out
            }
            ChemicalDrawing::Structure(structure) => {
                let mut out = Sheet::titled(&name, columns);
                rows(&mut out, structure, None, &words);
                out
            }
            ChemicalDrawing::Scheme(scheme) => {
                let mut out = Sheet::titled(&name, columns);
                let title = words.column_structure.clone();
                out.columns.insert(0, SheetColumn { title, width: 28.0 });
                for (at, (structure, name)) in scheme.structures().enumerate() {
                    let number = (at + 1).to_string();
                    rows(&mut out, structure, Some(name.unwrap_or(&number)), &words);
                }
                out
            }
        })
    }
}
