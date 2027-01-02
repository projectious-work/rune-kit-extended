//! The notations of biology as subjects of an export (`chart-export`).

use rune_kit::Kit;

use super::parts::{Look, Parts};
#[cfg(feature = "pedigrees")]
use super::pedigree::{condition, roman};
use crate::model::biology::ResidueClass;
#[cfg(feature = "pedigrees")]
use crate::model::biology::Sex;
use crate::model::export::{Sheet, SheetCell};
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::BiologyMessages;

fn text(text: impl Into<String>) -> SheetCell {
    SheetCell::Text(text.into())
}

fn number(value: usize) -> SheetCell {
    SheetCell::Integer(i64::try_from(value).unwrap_or(i64::MAX))
}

fn figure(value: Option<f64>) -> SheetCell {
    value.map_or(SheetCell::Empty, SheetCell::Float)
}

#[cfg(feature = "alignments")]
impl Exportable for super::AlignmentState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<BiologyMessages>().file_alignment.clone()
    }

    /// The sequences with their gaps.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<BiologyMessages>();
        let columns = [
            (&*words.column_name, 24.0),
            (&*words.column_number, 12.0),
            (&*words.column_sequence, 80.0),
        ];
        let mut out = Sheet::titled(&words.file_alignment, columns);
        let alignment = self.alignment();
        for (row, sequence) in alignment.sequences().iter().enumerate() {
            let first = (0..alignment.width()).find_map(|c| alignment.number(row, c));
            out.rows.push(vec![
                text(sequence.name()),
                first.map_or(SheetCell::Empty, number),
                text(alignment.text(row, 0..alignment.width())),
            ]);
        }
        Some(out)
    }
}

#[cfg(feature = "membrane-proteins")]
impl Exportable for super::MembraneState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<BiologyMessages>().file_membrane.clone()
    }

    /// All residues of the protein.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let look = Look::new(kit, self.base());
        let words = &look.words;
        let columns = [
            (&*words.column_number, 12.0),
            (&*words.column_residue, 12.0),
            (&*words.column_place, 16.0),
            (&*words.column_kind, 28.0),
        ];
        let mut out = Sheet::titled(&words.file_membrane, columns);
        for at in 1..=self.protein().len() {
            let class = self.protein().class(at);
            let kind = class.map(|c: ResidueClass| look.classes(&[c]).remove(0).name);
            out.rows.push(vec![
                number(at),
                self.protein().residue(at).map_or(SheetCell::Empty, text),
                text(self.place(at, &look)),
                kind.map_or(SheetCell::Empty, text),
            ]);
        }
        Some(out)
    }
}

#[cfg(feature = "phylogenies")]
impl Exportable for super::PhylogenyState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<BiologyMessages>().file_phylogeny.clone()
    }

    /// All nodes, each with the number of the one above, whether they are closed or not.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let words = kit.ext::<BiologyMessages>();
        let columns = [
            (&*words.column_number, 12.0),
            (&*words.column_name, 32.0),
            (&*words.column_parent, 12.0),
            (&*words.column_length, 16.0),
            (&*words.column_support, 12.0),
        ];
        let mut out = Sheet::titled(&words.file_phylogeny, columns);
        for (at, taxon) in self.phylogeny().taxa().iter().enumerate() {
            out.rows.push(vec![
                number(at + 1),
                text(taxon.name()),
                taxon.parent().map_or(SheetCell::Empty, |p| number(p + 1)),
                figure(taxon.length()),
                figure(taxon.support()),
            ]);
        }
        Some(out)
    }
}

#[cfg(feature = "pedigrees")]
impl Exportable for super::PedigreeState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<BiologyMessages>().file_pedigree.clone()
    }

    /// All persons in their order, with the numbers of their parents.
    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        let look = Look::new(kit, self.base());
        let words = &look.words;
        let columns = [
            (&*words.column_number, 12.0),
            (&*words.column_generation, 12.0),
            (&*words.column_name, 32.0),
            (&*words.column_sex, 16.0),
            (&*words.column_condition, 20.0),
            (&*words.column_deceased, 12.0),
            (&*words.column_father, 12.0),
            (&*words.column_mother, 12.0),
        ];
        let mut out = Sheet::titled(&words.file_pedigree, columns);
        for (at, who) in self.pedigree().persons().iter().enumerate() {
            let parents = self.pedigree().parents(at);
            let parent = |n: usize| parents.map_or(SheetCell::Empty, |p| text(self.number(p[n])));
            let generation = self.generation(at);
            let sex = match who.sex() {
                Sex::Female => &words.female,
                Sex::Male => &words.male,
                Sex::Unknown => &words.sex_unknown,
            };
            out.rows.push(vec![
                text(self.number(at)),
                text(roman(generation + 1)),
                text(who.name()),
                text(sex),
                text(condition(who, &look)),
                SheetCell::Boolean(who.is_deceased()),
                parent(0),
                parent(1),
            ]);
        }
        Some(out)
    }
}
