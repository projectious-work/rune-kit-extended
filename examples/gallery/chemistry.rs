//! The page `chemistry`: formulas, reactions, structures and a scheme (`chemical-notation@v1`).

use rune::{El, TextEdit, Tx, col, row, text};
use rune_kit_extended::model::chemistry::{ArrowKind, ChemistryError, Equation, Scheme, Structure};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, TextInput};
use rune_kit_extended::view::chemistry::{
    ChemicalDrawing, ChemicalNotation, ChemistryState, ChemistryView,
};

use super::patterns::{note, words};
use super::{Gallery, export, layout, phone, space};

/// Formulas as a text of LaTeX has them, and what they are.
const FORMULAS: [(&str, &str); 6] = [
    ("Burning of methane", "CH4 + 2 O2 -> CO2 + 2 H2O"),
    ("Blue vitriol", "CuSO4 * 5 H2O"),
    ("Precipitation", "Ag+(aq) + Cl-(aq) -> AgCl v"),
    ("Complex", "[Cu(NH3)4]^2+"),
    ("Redox", "MnO4^- + 8 H+ + 5 e- -> Mn^2+ + 4 H2O"),
    (
        "Fission",
        "^{235}_{92}U + ^{1}_{0}n -> ^{141}_{56}Ba + ^{92}_{36}Kr + 3 ^{1}_{0}n",
    ),
];
const AMMONIA: &str = "N2(g) + 3 H2(g) <=>[450 °C, 250 bar][Fe] 2 NH3(g)";
/// Molecules in SMILES, the notation of most databases.
const MOLECULES: [(&str, &str); 6] = [
    ("Caffeine", "CN1C=NC2=C1C(=O)N(C(=O)N2C)C"),
    ("Paracetamol", "CC(=O)Nc1ccc(O)cc1"),
    (
        "Penicillin G",
        "CC1(C)S[C@@H]2[C@H](NC(=O)Cc3ccccc3)C(=O)N2[C@H]1C(O)=O",
    ),
    ("L-Alanine", "C[C@H](N)C(=O)O"),
    (
        "Cholesterol",
        "C[C@H](CCCC(C)C)[C@H]1CC[C@@H]2[C@@]1(CC[C@H]3[C@H]2CC=C4[C@@]3(CC[C@@H](C4)O)C)C",
    ),
    ("Chlorpyrifos", "CCOP(=S)(OCC)Oc1nc(Cl)c(Cl)cc1Cl"),
];
const CHEMFIG: &str = "H-C(-[2]H)(-[6]H)-C(-[2]H)(-[6]H)-O-H";
const NOTATIONS: [&str; 3] = ["SMILES", "mhchem", "chemfig"];
/// What the field begins with in each notation.
const FIRST: [&str; 3] = [
    "COc1cc(C=O)ccc1O",
    "2 Fe^3+ + 2 I- -> 2 Fe^2+ + I2",
    "*6(-=-(-OH)=-=)",
];

/// The state of the page.
pub struct Chemistry {
    balance: ChemistryState,
    molecules: [ChemistryState; 6],
    scheme: ChemistryState,
    angles: ChemistryState,
    own: ChemistryState,
    source: TextEdit,
    notation: usize,
    wrong: Option<String>,
}

/// Aspirin from salicylic acid.
fn aspirin() -> Result<Scheme, ChemistryError> {
    let smiles = Structure::from_smiles;
    let above = Equation::parse("H2SO4")?;
    Ok(Scheme::new()
        .named(smiles("OC(=O)c1ccccc1O")?, "Salicylic acid")
        .named(smiles("CC(=O)OC(C)=O")?, "Acetic anhydride")
        .arrow(ArrowKind::Forward, Some(above), None)
        .named(smiles("CC(=O)Oc1ccccc1C(=O)O")?, "Aspirin")
        .named(smiles("CC(=O)O")?, "Acetic acid"))
}

fn read(notation: usize, source: &str) -> Result<ChemicalDrawing, ChemistryError> {
    Ok(match notation {
        0 => Structure::from_smiles(source)?.into(),
        1 => Equation::parse(source)?.into(),
        _ => Structure::from_chemfig(source)?.into(),
    })
}

impl Chemistry {
    /// The page as it is first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Chemistry> {
        let mut molecules = Vec::new();
        for (at, (name, smiles)) in MOLECULES.into_iter().enumerate() {
            let key = format!("chemistry-molecule-{at}");
            let structure = Structure::from_smiles(smiles).ok()?;
            molecules.push(ChemistryState::new(key, name, structure));
        }
        let ammonia = Equation::parse(AMMONIA).ok()?;
        let ethanol = Structure::from_chemfig(CHEMFIG).ok()?;
        Some(Chemistry {
            balance: ChemistryState::new("chemistry-balance", "Making ammonia", ammonia),
            molecules: molecules.try_into().ok()?,
            scheme: ChemistryState::new("chemistry-scheme", "Making aspirin", aspirin().ok()?),
            angles: ChemistryState::new("chemistry-angles", "Ethanol", ethanol),
            own: ChemistryState::new("chemistry-own", "Your drawing", read(0, FIRST[0]).ok()?),
            source: TextEdit::new(FIRST[0]),
            notation: 0,
            wrong: None,
        })
    }

    /// Draws the text of the field; what cannot be read leaves the last drawing.
    fn draw(&mut self) {
        match read(self.notation, &self.source.text) {
            Ok(drawing) => {
                self.own.set_drawing(drawing);
                self.wrong = None;
            }
            Err(ChemistryError::Empty) => self.wrong = Some("Write a formula or molecule.".into()),
            Err(error) => {
                let place = error.index().map(|at| format!(" (character {})", at + 1));
                let what = match error {
                    ChemistryError::Element { .. } => "There is no element with this name",
                    ChemistryError::Bracket { .. } => "A bracket has no partner",
                    ChemistryError::OpenRing { .. } => "A ring is not closed",
                    ChemistryError::TooLarge { .. } => "This is too large to draw",
                    ChemistryError::Aromatic => "The double bonds of a ring do not work out",
                    _ => "This cannot be read",
                };
                self.wrong = Some(format!("{what}{}.", place.unwrap_or_default()));
            }
        }
    }
}

/// The state of the page, which asks only while it is there.
fn own(g: &Gallery) -> &Chemistry {
    g.chemistry.as_deref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Chemistry {
    g.chemistry.as_deref_mut().unwrap_or_else(|| unreachable!())
}

/// A drawing with its button for files.
fn exported(
    state: &Gallery,
    k: &Kit,
    key: &str,
    get: fn(&Gallery) -> &ChemistryState,
    get_mut: fn(&mut Gallery) -> &mut ChemistryState,
) -> El {
    if state.chemistry.is_none() {
        return col();
    }
    let view = ChemistryView::new(get, get_mut).build(state, k);
    export::on(state, k, key, get, view)
}

/// The source of a drawing, as a host writes it.
fn source(k: &Kit, words: &str) -> El {
    text(words.to_owned())
        .font(k.ty.mono)
        .color(k.c.text_muted)
        .wrap_anywhere()
        .min_w(0.0)
}

/// Formulas beside their text.
pub fn formulas(_: &Gallery, k: &Kit) -> El {
    let phone = phone::compact(k).on;
    let lines = FORMULAS.iter().filter_map(|&(name, formula)| {
        let mut drawn = ChemicalNotation::new(Equation::parse(formula).ok()?);
        if let Some((window, _)) = rune::memo::window_size().filter(|_| phone) {
            // The page and the frame of the example have a margin on both sides.
            drawn = drawn.width(window - 4.0 * space::of(k).s5);
        }
        let line = if phone { col() } else { row().items_center() };
        let side = |el: El| if phone { el } else { el.w(0.0).grow(1.0) };
        let titled = col()
            .gap(space::of(k).hairline)
            .min_w(0.0)
            .child(words(k, name))
            .child(source(k, formula));
        Some(
            line.self_stretch()
                .gap(space::of(k).related)
                .child(side(titled))
                .child(side(col().min_w(0.0).child(drawn.build(k)))),
        )
    });
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .children(lines.collect::<Vec<_>>())
}

/// A balance with its conditions above and below the arrow.
pub fn balance(state: &Gallery, k: &Kit) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(exported(
            state,
            k,
            "chemistry/balance",
            |g| &own(g).balance,
            |g| &mut own_mut(g).balance,
        ))
        .child(source(k, AMMONIA))
}

fn molecule<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let key = format!("chemistry/molecule-{N}");
    let view = exported(
        state,
        k,
        &key,
        |g| &own(g).molecules[N],
        |g| &mut own_mut(g).molecules[N],
    );
    // Two or three beside each other; on a phone one takes the whole width.
    let least = if phone::compact(k).on { 0.0 } else { 300.0 };
    let one = if least > 0.0 {
        col().w(least).min_w(least)
    } else {
        col().w_full()
    };
    one.grow(1.0).child(view)
}

/// Six molecules with the colors of their elements.
pub fn molecules(state: &Gallery, k: &Kit) -> El {
    let all: [fn(&Gallery, &Kit) -> El; 6] = [
        molecule::<0>,
        molecule::<1>,
        molecule::<2>,
        molecule::<3>,
        molecule::<4>,
        molecule::<5>,
    ];
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "Each corner is a carbon atom. A wedge points toward you, a hatched one away. The left \
             button writes all carbon atoms.",
        ))
        .child(
            row()
                .self_stretch()
                .flex_wrap()
                .items_start()
                .gap(space::of(k).section)
                .children(all.map(|one| one(state, k))),
        )
}

/// The making of aspirin.
pub fn scheme(state: &Gallery, k: &Kit) -> El {
    exported(
        state,
        k,
        "chemistry/scheme",
        |g| &own(g).scheme,
        |g| &mut own_mut(g).scheme,
    )
}

/// A structure whose text says where each atom stands.
pub fn angles(state: &Gallery, k: &Kit) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(exported(
            state,
            k,
            "chemistry/angles",
            |g| &own(g).angles,
            |g| &mut own_mut(g).angles,
        ))
        .child(source(k, CHEMFIG))
}

/// A field whose text becomes a drawing while it is written.
pub fn own_text(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chemistry else {
        return col();
    };
    let control = SegmentedControl::new(&NOTATIONS, Some(page.notation))
        .label("Notation")
        .key("chemistry/notation")
        .on_pick(|g: &mut Gallery, at, _| {
            let page = own_mut(g);
            page.notation = at.min(2);
            page.source = TextEdit::new(FIRST[page.notation]);
            page.draw();
        });
    let mut field = TextInput::new(&page.source)
        .label(NOTATIONS[page.notation])
        .width(None)
        .on_edit(|g: &mut Gallery| &mut own_mut(g).source)
        .on_change(|g: &mut Gallery, _: &mut Tx| own_mut(g).draw());
    if let Some(wrong) = &page.wrong {
        field = field.invalid(true).description(wrong.clone());
    }
    let hint = "The drawing follows what you write.";
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(row().child(layout::choice(k, control, 300.0).build(k)))
        .child(field.build(k).self_stretch().key("chemistry/source"))
        .child(note(
            k,
            "chemistry/said",
            page.wrong.as_deref().unwrap_or(hint),
        ))
        .child(exported(
            state,
            k,
            "chemistry/own",
            |g| &own(g).own,
            |g| &mut own_mut(g).own,
        ))
}
