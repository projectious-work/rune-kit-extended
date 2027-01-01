//! The page `chemistry`: formulas, reactions, structures and a scheme (`chemical-notation@v1`).

use rune::{El, col, row, text};
use rune_kit_extended::model::chemistry::{ChemistryError, Equation, Scheme, Structure};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::chemistry::{
    ChemicalDrawing, ChemicalNotation, ChemistryState, ChemistryView,
};

use super::patterns::words;
use super::written::{self, Kind, LINE, Several, Written};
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

/// Aspirin from salicylic acid.
const ASPIRIN: &str = r#"OC(=O)c1ccccc1O "Salicylic acid"
CC(=O)OC(C)=O "Acetic anhydride"
->[H2SO4]
CC(=O)Oc1ccccc1C(=O)O "Aspirin"
CC(=O)O "Acetic acid"
"#;

/// A notation with what reads it, suggests and explains.
macro_rules! kind {
    ($label:literal, $read:path, $suggest:path, $hints:path) => {
        Kind {
            label: $label,
            read: |text| match $read(text.trim_end()) {
                Ok(read) => Ok(read.into()),
                Err(error) => Err(ChemistryError::mistake(&error, text, &str::to_owned)),
            },
            suggest: |text, caret| $suggest(text, caret, &str::to_owned),
            hints: |_| $hints(&str::to_owned),
        }
    };
}
static EQUATION: Kind<Equation> = kind!(
    "Formula in mhchem",
    Equation::parse,
    Equation::suggest,
    Equation::hints
);
static SMILES: Kind<Structure> = kind!(
    "Molecule in SMILES",
    Structure::from_smiles,
    Structure::suggest_smiles,
    Structure::hints_smiles
);
static ANGLES: Kind<Structure> = kind!(
    "Structure in chemfig",
    Structure::from_chemfig,
    Structure::suggest_chemfig,
    Structure::hints_chemfig
);
static SCHEME: Kind<Scheme> = kind!(
    "Scheme, a part on each line",
    Scheme::parse,
    Scheme::suggest,
    Scheme::hints
);
/// The notations of the last example, in the order of `NOTATIONS`.
static OWN: [Kind<ChemicalDrawing>; 3] = [
    kind!(
        "SMILES",
        Structure::from_smiles,
        Structure::suggest_smiles,
        Structure::hints_smiles
    ),
    kind!(
        "mhchem",
        Equation::parse,
        Equation::suggest,
        Equation::hints
    ),
    kind!(
        "chemfig",
        Structure::from_chemfig,
        Structure::suggest_chemfig,
        Structure::hints_chemfig
    ),
];

/// A drawing with its text.
struct Shown<T: 'static> {
    state: ChemistryState,
    text: Written<T>,
}

impl<T: Into<ChemicalDrawing>> Shown<T> {
    fn new(key: &str, title: &str, mut text: Written<T>) -> Option<Shown<T>> {
        let drawing = text.read()?;
        Some(Shown {
            state: ChemistryState::new(key, title, drawing),
            text,
        })
    }

    /// Draws the text; what cannot be read leaves the last drawing.
    fn draw(&mut self) {
        if let Some(drawing) = self.text.read() {
            self.state.set_drawing(drawing);
        }
    }
}

/// The state of the page.
pub struct Chemistry {
    formulas: Several<Equation>,
    balance: Shown<Equation>,
    molecules: [ChemistryState; 6],
    smiles: Several<Structure>,
    scheme: Shown<Scheme>,
    angles: Shown<Structure>,
    own: ChemistryState,
    /// The text of each notation.
    texts: [Written<ChemicalDrawing>; 3],
    notation: usize,
}

impl Chemistry {
    /// The page as it is first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Chemistry> {
        let smiles = Several::new(&SMILES, MOLECULES.map(|(_, smiles)| smiles))?;
        let molecules = std::array::from_fn(|at| {
            let key = format!("chemistry-molecule-{at}");
            ChemistryState::new(key, MOLECULES[at].0, smiles.value(at).clone())
        });
        let formulas = Several::new(&EQUATION, FORMULAS.map(|(_, formula)| formula))?;
        let mut texts = [0, 1, 2].map(|at| Written::new(&OWN[at], FIRST[at]));
        let own = texts[0].read()?;
        Some(Chemistry {
            formulas: formulas.with_help(),
            balance: Shown::new(
                "chemistry-balance",
                "Making ammonia",
                Written::new(&EQUATION, AMMONIA),
            )?,
            molecules,
            smiles,
            scheme: Shown::new(
                "chemistry-scheme",
                "Making aspirin",
                Written::new(&SCHEME, ASPIRIN),
            )?,
            angles: Shown::new(
                "chemistry-angles",
                "Ethanol",
                Written::new(&ANGLES, CHEMFIG),
            )?,
            own: ChemistryState::new("chemistry-own", "Your drawing", own),
            texts,
            notation: 0,
        })
    }

    /// Draws the text of the chosen notation; what cannot be read leaves the last drawing.
    fn draw(&mut self) {
        if let Some(drawing) = self.texts[self.notation].read() {
            self.own.set_drawing(drawing);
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
        .selectable(true)
        .selection_color(k.selection())
}

/// Formulas beside their text.
pub fn formulas(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chemistry else {
        return col();
    };
    let phone = phone::compact(k).on;
    let lines = FORMULAS.iter().enumerate().map(|(at, (name, _))| {
        let mut drawn = ChemicalNotation::new(page.formulas.value(at).clone());
        if let Some((window, _)) = rune::memo::window_size().filter(|_| phone) {
            // The page and the frame of the example have a margin on both sides.
            drawn = drawn.width(window - 4.0 * space::of(k).s5);
        }
        let line = if phone { col() } else { row().items_start() };
        let side = |el: El| if phone { el } else { el.w(0.0).grow(1.0) };
        let key = format!("chemistry-formula-{at}");
        let text = page.formulas.parts(
            state,
            k,
            (&key, name),
            at,
            |g| &mut own_mut(g).formulas,
            |_, _| {},
        );
        let closed = !page.formulas.is_open(at);
        let titled = col()
            .gap(space::of(k).related)
            .min_w(0.0)
            .child(words(k, *name))
            .children(closed.then(|| source(k, page.formulas.text(at))))
            .children(text);
        line.self_stretch()
            .gap(space::of(k).related)
            .child(side(titled))
            .child(side(col().min_w(0.0).child(drawn.build(k))))
    });
    col()
        .self_stretch()
        .gap(space::of(k).section)
        .children(lines.collect::<Vec<_>>())
}

/// A drawing with its text below it, which takes the whole width.
macro_rules! shown {
    ($state:ident, $k:ident, $field:ident, $rows:expr) => {{
        let Some(page) = &$state.chemistry else {
            return col();
        };
        let drawing = exported(
            $state,
            $k,
            concat!("chemistry/", stringify!($field)),
            |g| &own(g).$field.state,
            |g| &mut own_mut(g).$field.state,
        );
        let text = written::editor(
            $state,
            $k,
            (concat!("chemistry/", stringify!($field), "-source"), $rows),
            &page.$field.text,
            |g| Some(&mut own_mut(g).$field.text),
            |g| own_mut(g).$field.draw(),
        );
        col()
            .self_stretch()
            .gap(space::of($k).group)
            .child(drawing)
            .child(text)
    }};
}

/// A balance with its conditions above and below the arrow.
pub fn balance(state: &Gallery, k: &Kit) -> El {
    shown!(state, k, balance, LINE)
}

fn molecule<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let Some(page) = &state.chemistry else {
        return col();
    };
    let key = format!("chemistry/molecule-{N}");
    let view = exported(
        state,
        k,
        &key,
        |g| &own(g).molecules[N],
        |g| &mut own_mut(g).molecules[N],
    );
    let text = page.smiles.parts(
        state,
        k,
        (&key, MOLECULES[N].0),
        N,
        |g| &mut own_mut(g).smiles,
        |g, at| {
            let own = own_mut(g);
            own.molecules[at].set_drawing(own.smiles.value(at).clone());
        },
    );
    // Two or three beside each other; on a phone one takes the whole width.
    let least = if phone::compact(k).on { 0.0 } else { 300.0 };
    let one = if least > 0.0 {
        col().w(least).min_w(least)
    } else {
        col().w_full()
    };
    one.grow(1.0)
        .gap(space::of(k).related)
        .child(view)
        .children(text)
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
    shown!(state, k, scheme, (5, 12))
}

/// A structure whose text says where each atom stands.
pub fn angles(state: &Gallery, k: &Kit) -> El {
    shown!(state, k, angles, LINE)
}

/// A field whose text becomes a drawing while it is written, in one of three notations.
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
            page.draw();
        });
    let text = written::editor(
        state,
        k,
        ("chemistry/source", LINE),
        &page.texts[page.notation],
        |g| {
            let page = own_mut(g);
            Some(&mut page.texts[page.notation])
        },
        |g| own_mut(g).draw(),
    );
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(row().child(layout::choice(k, control, 300.0).build(k)))
        .child(text)
        .child(exported(
            state,
            k,
            "chemistry/own",
            |g| &own(g).own,
            |g| &mut own_mut(g).own,
        ))
}
