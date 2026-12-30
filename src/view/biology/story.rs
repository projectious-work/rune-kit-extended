//! The pictures of the notations in the catalogue of stories.

use rune::El;
use rune_kit::Kit;

use super::{
    AlignmentPlace, AlignmentState, MembraneState, NotationView, PedigreeState, PhylogenyState,
};
use crate::model::biology::{
    Affection, Alignment, Membrane, Pedigree, Person, Phylogeny, Sex, Shading, Union,
};
use crate::view::tokens::measures;

fn place(kit: &Kit, view: El) -> El {
    let size = measures(kit).size;
    rune::col()
        .size(size.reading, size.reading * 0.75)
        .child(view)
        .inert()
}

/// Some lines of the globins of the human being, the horse and the sperm whale.
const GLOBINS: &str = ">HBA_human\nVLSPADKTNVKAAWGKVGA--HAGEYGAEALERMF\n\
    >HBA_horse\nVLSAADKTNVKAAWSKVGG--HAGEYGAEALERMF\n\
    >HBB_human\nHLTPEEKSAVTALWGKV----NVDEVGGEALGRLL\n\
    >MYG_whale\nVLSEGEWQLVLHVWAKVEA--DVAGHGQDILIRLF\n";

pub(in crate::view) fn story_alignment(kit: &Kit) -> El {
    let Ok(globins) = Alignment::parse(GLOBINS) else {
        return rune::col();
    };
    let mut state = AlignmentState::new("story-alignment", globins)
        .with_shading(Shading::Similarity)
        .with_logo(true);
    state.select(Some(AlignmentPlace {
        sequence: 1,
        column: 13,
    }));
    let view = NotationView::new("Globins", |s: &AlignmentState| s, |s| s).still();
    place(kit, view.build(&state, kit))
}

pub(in crate::view) fn story_wheel(kit: &Kit) -> El {
    // The first helix of bacteriorhodopsin.
    let Ok(protein) = Membrane::parse("TGRPEWIWLALGTALMGLGTLYFLVKGMG", "o6-25i") else {
        return rune::col();
    };
    let mut state = MembraneState::new("story-membrane", protein).with_wheel(0);
    state.select(Some(9));
    let view = NotationView::new("Helix", |s: &MembraneState| s, |s| s).still();
    place(kit, view.build(&state, kit))
}

pub(in crate::view) fn story_phylogeny(kit: &Kit) -> El {
    let text = "((((human:7,chimpanzee:7)99:2,gorilla:9)97:7,orangutan:16)100:4,gibbon:20);";
    let Ok(apes) = Phylogeny::parse(text) else {
        return rune::col();
    };
    let mut state = PhylogenyState::new("story-phylogeny", apes);
    state.select(Some(2));
    let view = NotationView::new("Apes", |s: &PhylogenyState| s, |s| s).still();
    place(kit, view.build(&state, kit))
}

pub(in crate::view) fn story_pedigree(kit: &Kit) -> El {
    use Sex::{Female, Male};
    let person = |id, sex| Person::new(id, sex);
    let persons = vec![
        person("Ida", Female)
            .affection(Affection::Carrier)
            .deceased(),
        person("Karl", Male),
        person("Lea", Female).affection(Affection::Carrier),
        person("Max", Male),
        person("Nora", Female),
        person("Otto", Male)
            .affection(Affection::Affected)
            .proband(),
        person("Pia", Female),
    ];
    let unions = vec![
        Union::new("Ida", "Karl").children(["Lea", "Nora"]),
        Union::new("Max", "Lea").children(["Otto", "Pia"]),
    ];
    let Ok(family) = Pedigree::new(persons, unions, Vec::new()) else {
        return rune::col();
    };
    let mut state = PedigreeState::new("story-pedigree", family);
    state.select(Some(5));
    let view = NotationView::new("Family", |s: &PedigreeState| s, |s| s).still();
    place(kit, view.build(&state, kit))
}
