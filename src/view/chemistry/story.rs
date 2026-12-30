//! What the stories of the module show.

use rune::{El, col, text};
use rune_kit::Kit;

use super::{ChemicalNotation, ChemistryState, ChemistryView};
use crate::model::chemistry::{ArrowKind, ChemistryError, Equation, Scheme, Structure};
use crate::view::tokens::measures;

/// The width of the story.
const WIDTH: f32 = 560.0;

fn parts(kit: &Kit) -> Result<Vec<El>, ChemistryError> {
    let salicylic = Structure::from_smiles("OC(=O)c1ccccc1O")?;
    let aspirin = Structure::from_smiles("CC(=O)Oc1ccccc1C(=O)O")?;
    let scheme = Scheme::new()
        .named(salicylic, "Salicylic acid")
        .arrow(ArrowKind::Forward, Some(Equation::parse("Ac2O")?), None)
        .named(aspirin, "Aspirin");
    let state = ChemistryState::new("story-chemistry", "Making aspirin", scheme);
    let view = ChemistryView::new(|s: &ChemistryState| s, |s: &mut ChemistryState| s);
    let burning = Equation::parse("CH4 + 2 O2 -> CO2 + 2 H2O")?;
    Ok(vec![
        ChemicalNotation::new(burning).build(kit),
        view.element(&state, kit, false),
    ])
}

/// A reaction as a formula and one as a scheme.
pub(in crate::view) fn story_chemistry(kit: &Kit) -> El {
    parts(kit).map_or_else(
        |error| text(error.to_string()),
        |parts| {
            let gap = measures(kit).space.group;
            col().w(WIDTH).gap(gap).children(parts)
        },
    )
}
