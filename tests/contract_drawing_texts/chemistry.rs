//! `chemical-notation@v1`: formulas, structures and schemes.

use rune_kit::Kit;
use rune_kit_extended::model::chemistry::{
    Aromatic, ArrowKind, Carbons, ChemistryError, Equation, Ink, Line, MAX_ATOMS, MAX_SOURCE,
    Scheme, Sketch, Structure, StructureLook, Word,
};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::view::chemistry::{
    ChemicalDrawing, ChemicalNotation, ChemistryEvent, ChemistryState, ChemistryView,
};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::messages::ChemistryMessages;
use rune_kit_extended::view::tokens::ChemistryTokens;

use crate::support;
use crate::window::*;

const CAFFEINE: &str = "CN1C=NC2=C1C(=O)N(C)C(=O)N2C";
const LETTER: f32 = 16.0;

/// Each letter is six tenths of its size wide.
fn measure(words: &str, size: f32, _: bool) -> f32 {
    f32::from(u16::try_from(words.chars().count()).unwrap()) * size * 0.6
}

fn equation(source: &str) -> Equation {
    Equation::parse(source).unwrap_or_else(|e| panic!("{e:?} in {source}"))
}

fn smiles(source: &str) -> Structure {
    Structure::from_smiles(source).unwrap_or_else(|e| panic!("{e:?} in {source}"))
}

fn chemfig(source: &str) -> Structure {
    Structure::from_chemfig(source).unwrap_or_else(|e| panic!("{e:?} in {source}"))
}

fn drawn(structure: &Structure, look: StructureLook) -> Sketch {
    structure.sketch(LETTER, look, &measure)
}

fn look() -> StructureLook {
    StructureLook::default()
}

/// The text without spaces of any width.
fn tight(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn center_of(word: &Word) -> [f32; 2] {
    [word.at[0] + word.width / 2.0, word.at[1]]
}

fn word<'a>(sketch: &'a Sketch, text: &str) -> &'a Word {
    let found = sketch.words.iter().find(|w| w.text == text);
    found.unwrap_or_else(|| panic!("{text} in {:?}", sketch.words))
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The places at which lines begin and end, each once.
fn corners(sketch: &Sketch) -> Vec<[f32; 2]> {
    let mut all: Vec<[f32; 2]> = Vec::new();
    for point in sketch.lines.iter().flat_map(|line| &line.points) {
        if !all.iter().any(|p| apart(*p, *point) < 1.0) {
            all.push(*point);
        }
    }
    all
}

// --- Formulas and reactions ---

/// `CHN-001`, J1: formulas are read, and their text has the raised and lowered signs of Unicode.
#[test]
fn chn001_formulas_are_read_with_unicode_signs() {
    for (source, text) in [
        ("H2O", "H₂O"),
        ("Sb2O3", "Sb₂O₃"),
        ("SO4^2-", "SO₄²⁻"),
        ("CrO4^{2-}", "CrO₄²⁻"),
        ("NH4+", "NH₄⁺"),
        ("H+", "H⁺"),
        ("[AgCl2]-", "[AgCl₂]⁻"),
        ("Y^99+", "Y⁹⁹⁺"),
        ("Fe^{II}", "Fe"),
        ("^{227}_{90}Th+", "²²⁷₉₀Th⁺"),
        ("2 H2O", "2H₂O"),
        ("2H2O", "2H₂O"),
        ("(NH4)2S", "(NH₄)₂S"),
        ("C6H5-CHO", "C₆H₅"),
        ("H2O(l)", "H₂O(l)"),
        ("NaCl (aq)", "NaCl(aq)"),
        ("\\alpha", "α"),
        ("\\Delta", "Δ"),
        ("2H2 + O2 -> 2H2O", "2H₂+O₂→2H₂O"),
    ] {
        let read = tight(&equation(source).text());
        // Words that have no raised form in Unicode stay beside the sign.
        assert!(read.starts_with(text), "{source} is {read}, not {text}");
        assert_eq!(
            equation(&format!("\\ce{{{source}}}")).text(),
            equation(source).text()
        );
        assert!(!equation(source).text().contains('\n'));
    }
    // An addition compound has a point, and its number counts all behind it.
    let crystal = tight(&equation("KCr(SO4)2*12H2O").text());
    assert!(
        crystal.starts_with("KCr(SO₄)₂") && crystal.ends_with("12H₂O") && !crystal.contains('*'),
        "{crystal}"
    );
    let solid = equation("SO4^2- + Ba^2+ -> BaSO4 v").text();
    assert!(solid.contains('↓') && !solid.contains('v'), "{solid}");
    assert!(equation("CaCO3 -> CaO + CO2 ^").text().contains('↑'));
    let halves = [equation("1/2 O2"), equation("(1/2) O2")].map(|e| tight(&e.text()));
    assert!(
        halves
            .iter()
            .all(|h| h.ends_with("O₂") && h.len() > "O₂".len()),
        "{halves:?}"
    );
    assert_ne!(equation("CH2=CH2").text(), equation("CH2#CH2").text());
}

/// `CHN-001`: numbers are lowered, charges raised, and text in `$…$` is slanted.
#[test]
fn chn001_signs_stand_where_they_belong() {
    let sketch = equation("SO4^2-").sketch(LETTER, &measure);
    let letters = sketch
        .words
        .iter()
        .find(|w| w.text.starts_with('S'))
        .unwrap();
    let low = sketch
        .words
        .iter()
        .find(|w| w.text.starts_with('4'))
        .unwrap();
    let high = sketch
        .words
        .iter()
        .find(|w| w.text.starts_with('2'))
        .unwrap();
    assert!(
        low.at[1] > letters.at[1] && high.at[1] < letters.at[1],
        "{:?}",
        sketch.words
    );
    assert!(low.size < letters.size && high.size < letters.size);
    let sketch = equation("NO_$x$").sketch(LETTER, &measure);
    assert!(
        word(&sketch, "x").italic
            && !sketch
                .words
                .iter()
                .any(|w| w.italic && w.text.contains('N'))
    );
}

const ARROWS: [(&str, ArrowKind); 7] = [
    ("->", ArrowKind::Forward),
    ("<-", ArrowKind::Back),
    ("<->", ArrowKind::Resonance),
    ("<-->", ArrowKind::Both),
    ("<=>", ArrowKind::Balance),
    ("<=>>", ArrowKind::MostlyForward),
    ("<<=>", ArrowKind::MostlyBack),
];

/// `CHN-002`: each arrow has a form of its own.
#[test]
fn chn002_each_arrow_has_its_own_form() {
    let mut texts = Vec::new();
    let mut forms = Vec::new();
    for (sign, kind) in ARROWS {
        let read = equation(&format!("K {sign} B"));
        let sketch = read.sketch(LETTER, &measure);
        let scheme = Scheme::new()
            .formula(equation("K"))
            .arrow(kind, None, None)
            .formula(equation("B"));
        assert_eq!(
            tight(&scheme.text()),
            tight(&read.text()),
            "{sign} is {kind:?}"
        );
        forms.push((sketch.lines, sketch.patches));
        texts.push(read.text());
    }
    for at in 0..forms.len() {
        assert!(!forms[..at].contains(&forms[at]), "{:?}", ARROWS[at]);
        assert!(!texts[..at].contains(&texts[at]), "{texts:?}");
    }
}

/// `CHN-002`: what stands in brackets goes above and below the arrow, which is long enough for it.
#[test]
fn chn002_arrows_are_long_enough_for_their_words() {
    for (sign, _) in ARROWS {
        let plain = equation(&format!("K {sign} B")).sketch(LETTER, &measure);
        let sketch =
            equation(&format!("K {sign}[H2SO4 + H2O + KOH][Ni] B")).sketch(LETTER, &measure);
        let span = |sketch: &Sketch| {
            let points = sketch
                .lines
                .iter()
                .flat_map(|l| &l.points)
                .chain(sketch.patches.iter().flat_map(|p| &p.0));
            points.fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |s, p| {
                [
                    s[0].min(p[0]),
                    s[1].max(p[0]),
                    s[2].min(p[1]),
                    s[3].max(p[1]),
                ]
            })
        };
        let [left, right, top, low] = span(&sketch);
        let [short_left, short_right, ..] = span(&plain);
        assert!(right - left > short_right - short_left, "{sign}");
        let between: Vec<&Word> = sketch
            .words
            .iter()
            .filter(|w| !["K", "B"].contains(&w.text.as_str()))
            .collect();
        for word in &between {
            assert!(
                word.at[0] >= left - 1.0 && word.at[0] + word.width <= right + 1.0,
                "{sign}: {word:?} in {left}..{right}"
            );
        }
        let above = between.iter().find(|w| w.text.contains('S')).unwrap();
        let below = between.iter().find(|w| w.text.contains('N')).unwrap();
        // The letters of the text below begin lower than the arrow: their baseline less their size.
        assert!(
            above.at[1] < top && below.at[1] - 0.5 * below.size > low,
            "{sign}: {above:?} {below:?} {top} {low}"
        );
    }
}

#[track_caller]
fn assert_error(
    result: Result<impl Sized, ChemistryError>,
    code: &str,
    place: Option<usize>,
    source: &str,
) {
    let Err(error) = result else {
        panic!("{source} is read")
    };
    assert_eq!(error.code(), code, "{source}");
    match (place, error.index()) {
        // A fault in brackets may be named at the bracket or at the first letter in it.
        (Some(want), Some(got)) => assert!(got.abs_diff(want) <= 1, "{source}: {got}, not {want}"),
        (want, got) => assert_eq!(want, got, "{source}"),
    }
}

/// `CHN-003`, J4, `[model.codes]`: a fault has its kind and its place.
#[test]
fn chn003_a_fault_has_a_kind_and_a_place() {
    assert_error(Equation::parse(""), "empty", None, "");
    assert_error(Structure::from_smiles(""), "empty", None, "");
    assert_error(Structure::from_chemfig(""), "empty", None, "");
    assert_error(Equation::parse("Ca(OH"), "bracket", Some(2), "Ca(OH");
    assert_error(Structure::from_smiles("CC(C"), "bracket", Some(2), "CC(C");
    assert_error(Structure::from_smiles("CC)C"), "bracket", Some(2), "CC)C");
    assert_error(
        Structure::from_smiles("CCC[Xx]C"),
        "element",
        Some(4),
        "CCC[Xx]C",
    );
    assert_error(
        Structure::from_smiles("CCC1CC"),
        "open_ring",
        Some(3),
        "CCC1CC",
    );
    assert_error(
        Structure::from_smiles("CCC§C"),
        "character",
        Some(3),
        "CCC§C",
    );
    // Five aromatic carbon atoms have no arrangement of double bonds.
    assert_error(
        Structure::from_smiles("c1cccc1"),
        "aromatic",
        None,
        "c1cccc1",
    );
}

/// `CHN-003`: no error repeats the text.
#[test]
fn chn003_no_error_repeats_the_text() {
    let secret = "Zyxwvut";
    for source in [
        format!("CC[{secret}]"),
        format!("({secret}"),
        format!("C1{secret}"),
        format!("{secret}§"),
    ] {
        for error in [
            Equation::parse(&source).err(),
            Structure::from_smiles(&source).err(),
            Structure::from_chemfig(&source).err(),
            Scheme::parse(&source).err(),
        ]
        .into_iter()
        .flatten()
        {
            let all = format!("{error} {error:?}");
            assert!(!all.contains("Zyx") && !all.contains("wvut"), "{all}");
        }
    }
}

/// `CHN-004`: a formula that is too wide begins a new line before an arrow or a plus sign.
#[test]
fn chn004_a_wide_formula_goes_on_in_a_new_line() {
    let read = equation("H2SO4 + 2NaOH -> Na2SO4 + 2H2O");
    let whole = read.sketch(LETTER, &measure);
    assert_eq!(
        read.sketch_within(whole.size[0] + 1.0, LETTER, &measure),
        whole
    );
    let narrow = read.sketch_within(whole.size[0] * 0.6, LETTER, &measure);
    assert!(
        narrow.size[0] <= whole.size[0] * 0.6 + 0.5 && narrow.size[1] > 1.5 * whole.size[1],
        "{:?}",
        narrow.size
    );

    // With plus signs only, each further line begins with one.
    let sum = equation("NaCl + KBr + LiF + CaO");
    let width = sum.sketch(LETTER, &measure).size[0];
    let narrow = sum.sketch_within(width * 0.55, LETTER, &measure);
    let mut lines: Vec<(f32, &Word)> = Vec::new();
    for word in &narrow.words {
        // Lines lie at least the height of a letter apart.
        match lines
            .iter_mut()
            .find(|(y, _)| (*y - word.at[1]).abs() < LETTER * 0.8)
        {
            Some((_, first)) if word.at[0] < first.at[0] => *first = word,
            Some(_) => {}
            None => lines.push((word.at[1], word)),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(lines.len() > 1, "{:?}", narrow.words);
    assert!(
        lines[1..].iter().all(|(_, first)| first.text.trim() == "+"),
        "{lines:?}"
    );
}

// --- Structures ---

/// `CHN-010`, J1: the molecular formula stands in Hill's order with the hydrogen that the text implies.
#[test]
fn chn010_the_formula_has_hills_order() {
    for (source, formula, atoms, bonds) in [
        ("CCO", "C2H6O", 3, 2),
        ("C", "CH4", 1, 0),
        ("O=C=O", "CO2", 3, 2),
        ("C#N", "CHN", 2, 1),
        ("c1ccccc1", "C6H6", 6, 6),
        ("c1ccncc1", "C5H5N", 6, 6),
        ("c1cc[nH]c1", "C4H5N", 5, 5),
        ("CC(=O)O", "C2H4O2", 4, 3),
        (CAFFEINE, "C8H10N4O2", 14, 15),
        ("ClC(Cl)Br", "CHBrCl2", 4, 3),
        ("OS(=O)(=O)O", "H2O4S", 5, 4),
        ("FP(F)F", "F3P", 4, 3),
        ("CCO.O", "C2H8O2", 4, 2),
        ("C%10CC%10", "C3H6", 3, 3),
        ("OC[C@H]1OC(O)[C@H](O)[C@@H](O)[C@@H]1O", "C6H12O6", 12, 12),
        ("[CH3][CH2][OH]", "C2H6O", 3, 2),
        ("F/C=C/F", "C2H2F2", 4, 3),
    ] {
        let read = smiles(source);
        assert_eq!(read.formula().as_deref(), Some(formula), "{source}");
        assert_eq!((read.atoms(), read.bonds()), (atoms, bonds), "{source}");
    }
    assert_eq!(smiles("CCO").formula_text().as_deref(), Some("C₂H₆O"));
    let unknown = smiles("*CC");
    assert_eq!((unknown.formula(), unknown.formula_text()), (None, None));
}

/// `CHN-010`, `[notation] smiles`: charges, isotopes and hydrogen in brackets are drawn.
#[test]
fn chn010_what_stands_in_brackets_is_drawn() {
    let letters = |source: &str| {
        let sketch = drawn(&smiles(source), look());
        sketch
            .words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<String>()
    };
    assert!(letters("C[N+](C)(C)C").contains('+'));
    let minus = letters("CC(=O)[O-]");
    assert!(
        minus.contains('-') || minus.contains('−') || minus.contains('⁻'),
        "{minus}"
    );
    assert!(letters("[13CH4]").contains("13"));
    assert!(letters("[NH4+]").contains('4'));
}

/// `CHN-011`: a single ring is a regular polygon, a chain has angles of 120 degrees, and all bonds have one length.
#[test]
fn chn011_rings_and_chains_are_regular() {
    let mut bond = 0.0_f32;
    for count in 3..=8_usize {
        let sketch = drawn(&smiles(&format!("C1{}C1", "C".repeat(count - 2))), look());
        let all = corners(&sketch);
        assert_eq!(all.len(), count);
        let sides = all.len() as f32;
        let middle = [
            all.iter().map(|p| p[0]).sum::<f32>() / sides,
            all.iter().map(|p| p[1]).sum::<f32>() / sides,
        ];
        let out = apart(all[0], middle);
        assert!(
            all.iter()
                .all(|p| (apart(*p, middle) - out).abs() < 0.02 * out),
            "{count}: {all:?}"
        );
        let side = 2.0 * out * (std::f32::consts::PI / sides).sin();
        let next = all.iter().map(|p| {
            all.iter()
                .filter(|q| *q != p)
                .map(|q| apart(*p, *q))
                .fold(f32::MAX, f32::min)
        });
        assert!(
            next.into_iter().all(|d| (d - side).abs() < 0.02 * side),
            "{count}: {all:?}"
        );
        assert!(
            bond == 0.0 || (side - bond).abs() < 0.02 * bond,
            "{count}: {side}, not {bond}"
        );
        bond = side;
    }
    let sketch = drawn(&smiles("CCCCCC"), look());
    let all = corners(&sketch);
    assert_eq!(all.len(), 6);
    // Along the bonds, wherever the chain goes: two bonds at 120 degrees end √3 bonds apart.
    let mut ends = 0;
    for corner in &all {
        let beside: Vec<_> = all
            .iter()
            .filter(|other| (apart(*corner, **other) - bond).abs() < 0.02 * bond)
            .collect();
        match beside[..] {
            [_] => ends += 1,
            [a, b] => assert!(
                (apart(*a, *b) - 3.0_f32.sqrt() * bond).abs() < 0.03 * bond,
                "{all:?}"
            ),
            _ => panic!("{} bonds at {corner:?} in {all:?}", beside.len()),
        }
    }
    assert_eq!(ends, 2, "{all:?}");
}

/// `CHN-011`: no two atoms stand on the same place.
#[test]
fn chn011_no_two_atoms_stand_on_one_place() {
    for source in [
        CAFFEINE,
        "C1CC2CCC1C2",
        "CC(C)(C)C(C(C)(C)C)(C(C)(C)C)C(C)(C)C",
        "C1CCC2(CC1)CCCCC2",
        "CC12CCC3C(C1CCC2O)CCC4=CC(=O)CCC34C",
        "C1C2CC3CC1CC(C2)C3",
        "CCCCCCCCCCCCCCCCCCCCCCCCCCCCCC",
        "C1CCCCCCCCCCCCCC1",
        "c1ccc2cc3ccccc3cc2c1",
        "OC(C(O)C(O)C(O)CO)C=O",
    ] {
        let read = smiles(source);
        let sketch = drawn(&read, look().carbons(Carbons::All));
        let elements = ["C", "N", "O"];
        let atoms: Vec<&Word> = sketch
            .words
            .iter()
            .filter(|w| elements.iter().any(|e| w.text.contains(e)) && w.size >= LETTER * 0.9)
            .collect();
        assert!(
            atoms.len() >= read.atoms(),
            "{source}: {} of {}",
            atoms.len(),
            read.atoms()
        );
        for (at, one) in atoms.iter().enumerate() {
            for other in &atoms[at + 1..] {
                assert!(
                    apart(center_of(one), center_of(other)) > LETTER * 0.3,
                    "{source}: {one:?} on {other:?}"
                );
            }
        }
    }
}

/// Where the lines of a sketch meet: the place of the only atom without letters.
fn joint(lines: &[Line]) -> [f32; 2] {
    let ends: Vec<[f32; 2]> = lines
        .iter()
        .flat_map(|l| [l.points[0], l.points[l.points.len() - 1]])
        .collect();
    let count = |p: &[f32; 2]| ends.iter().filter(|q| apart(*p, **q) < 1.0).count();
    let best = ends.iter().max_by_key(|p| count(p)).unwrap();
    assert!(count(best) >= 2, "{lines:?}");
    *best
}

/// The sign of the space that F, Cl, Br and I span around the atom in the middle, as the drawing shows it.
fn handedness(sketch: &Sketch) -> f32 {
    let middle = joint(&sketch.lines);
    let toward = |name: &str| {
        let at = center_of(word(sketch, name));
        // The middle of a letter is about a third of its size above the baseline.
        let way = [at[0] - middle[0], at[1] - LETTER * 0.35 - middle[1]];
        let long = way[0].hypot(way[1]);
        [way[0] / long, way[1] / long]
    };
    let along = |way: [f32; 2], point: [f32; 2]| {
        let to = [point[0] - middle[0], point[1] - middle[1]];
        (way[0] * to[0] + way[1] * to[1]) / to[0].hypot(to[1]).max(0.01)
    };
    let places: Vec<[f32; 3]> = ["F", "Cl", "Br", "I"]
        .map(|name| {
            let way = toward(name);
            let wedge = sketch.patches.iter().any(|patch| {
                let count = patch.0.len() as f32;
                let mean = [
                    patch.0.iter().map(|p| p[0]).sum::<f32>() / count,
                    patch.0.iter().map(|p| p[1]).sum::<f32>() / count,
                ];
                along(way, mean) > 0.95
            });
            let line = sketch.lines.iter().any(|line| {
                let (one, other) = (line.points[0], line.points[line.points.len() - 1]);
                (apart(one, middle) < 1.0 && along(way, other) > 0.95)
                    || (apart(other, middle) < 1.0 && along(way, one) > 0.95)
            });
            // To the eye, away from it, or in the plane. Up in the window is up in space.
            [
                way[0],
                -way[1],
                if wedge {
                    1.0
                } else if line {
                    0.0
                } else {
                    -1.0
                },
            ]
        })
        .into();
    let [f, a, b, c] = places[..] else {
        unreachable!()
    };
    let less = |p: [f32; 3]| [p[0] - f[0], p[1] - f[1], p[2] - f[2]];
    let (a, b, c) = (less(a), less(b), less(c));
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// `CHN-012`: wedges show the arrangement that the text gives, whatever the order of its atoms.
#[test]
fn chn012_wedges_show_the_arrangement() {
    // `@`: seen from F, the others follow each other against the clock. With F at the top of a tetrahedron the three
    // others lie below, and the product of their ways from F is then below 0.
    for (source, sign) in [
        ("F[C@](Cl)(Br)I", -1.0),
        ("F[C@@](Cl)(Br)I", 1.0),
        // The same as the first one: each exchange of two neighbors turns the sign around.
        ("F[C@@](Br)(Cl)I", -1.0),
        ("Cl[C@@](F)(Br)I", -1.0),
        ("I[C@](Br)(Cl)F", -1.0),
        ("[C@](F)(Cl)(Br)I", -1.0),
        ("Br[C@](I)(F)Cl", -1.0),
    ] {
        let sketch = drawn(&smiles(source), look());
        let turn = handedness(&sketch);
        assert!(turn * sign > 0.01, "{source}: {turn}\n{sketch:?}");
        assert_eq!(smiles(source).unshown(), 0);
    }
    // Without a sign there is no wedge.
    let flat = drawn(&smiles("FC(Cl)(Br)I"), look());
    assert!(flat.patches.is_empty() && flat.lines.len() == 4, "{flat:?}");
}

/// `CHN-012`: both forms of an amino acid differ, and each center has a wedge.
#[test]
fn chn012_each_center_has_a_wedge() {
    let (left, right) = (
        drawn(&smiles("N[C@@H](C)C(=O)O"), look()),
        drawn(&smiles("N[C@H](C)C(=O)O"), look()),
    );
    assert_ne!((&left.patches, &left.lines), (&right.patches, &right.lines));
    let plain = drawn(&smiles("NC(C)C(=O)O"), look());
    for form in [&left, &right] {
        // A wedge is a patch, a hatched one has more lines than the plain bond.
        assert!(
            form.patches.len() > plain.patches.len() || form.lines.len() > plain.lines.len() + 1
        );
    }
}

/// `CHN-013`: the sides of a double bond are those of the text.
#[test]
fn chn013_double_bonds_show_their_sides() {
    let between = |source: &str| {
        let sketch = drawn(&smiles(source), look());
        let all: Vec<[f32; 2]> = sketch
            .words
            .iter()
            .filter(|w| w.text == "F")
            .map(center_of)
            .collect();
        assert_eq!(all.len(), 2, "{source}");
        assert_eq!(smiles(source).unshown(), 0);
        apart(all[0], all[1])
    };
    // On opposite sides two atoms are √7 bonds apart, on the same side 2.
    let (far, near) = (between("F/C=C/F"), between("F/C=C\\F"));
    assert!(far > 1.15 * near, "{far} {near}");
    for source in ["F\\C=C\\F", "C(\\F)=C/F", "C(/F)=C\\F"] {
        assert!((between(source) - far).abs() < 1.0, "{source}");
    }
    for source in ["F\\C=C/F", "C(/F)=C/F", "C(\\F)=C\\F"] {
        assert!((between(source) - near).abs() < 1.0, "{source}");
    }
}

/// `CHN-014`: one of both forms of a double bond in a large ring is not shown, and is counted.
#[test]
fn chn014_what_is_not_shown_is_counted() {
    // A regular polygon has both neighbors on the same side of each bond.
    let ring = |way: &str| smiles(&format!("C/1=C{way}CCCCCCCCCC1")).unshown();
    let (one, other) = (ring("/"), ring("\\"));
    assert_eq!(one.min(other), 0, "{one} {other}");
    assert_eq!(one.max(other), 1, "{one} {other}");
    assert_eq!(
        smiles("C1=CCCCCCCCCCC1").unshown(),
        0,
        "the text says nothing about it"
    );
}

/// The angle of the way from F to I in degrees, against the clock, and its length.
fn way(source: &str) -> [f32; 2] {
    let sketch = drawn(&chemfig(source), look());
    let (from, to) = (center_of(word(&sketch, "F")), center_of(word(&sketch, "I")));
    [
        (from[1] - to[1])
            .atan2(to[0] - from[0])
            .to_degrees()
            .rem_euclid(360.0),
        apart(from, to),
    ]
}

/// `CHN-015`: chemfig puts each atom where the text says.
#[test]
fn chn015_chemfig_puts_atoms_where_it_says() {
    let same = |got: f32, want: f32| ((got - want + 180.0).rem_euclid(360.0) - 180.0).abs() < 4.0;
    for (source, angle) in [
        ("F-I", 0.0),
        ("F-[1]I", 45.0),
        ("F-[2]I", 90.0),
        ("F-[3]I", 135.0),
        ("F-[4]I", 180.0),
        ("F-[6]I", 270.0),
        ("F-[7]I", 315.0),
        ("F-[:30]I", 30.0),
        ("F-[:-60]I", 300.0),
        ("F=[:30]I", 30.0),
        ("F~[2]I", 90.0),
        // 30 degrees, then 60 more: cos 30 to the right and sin 30 + 1 up.
        ("F-[:30]-[::60]I", 60.0),
        ("F-[:30]-[:-30]I", 0.0),
        ("F>[:30]I", 30.0),
        ("F<:[:30]I", 30.0),
        ("F>|[:30]I", 30.0),
    ] {
        let [got, _] = way(source);
        assert!(same(got, angle), "{source}: {got}, not {angle}");
    }
    let (one, two) = (way("F-[:0]I")[1], way("F-[:0,2]I")[1]);
    assert!((two - 2.0 * one).abs() < 0.06 * two, "{one} {two}");

    let sketch = drawn(
        &chemfig("C(-[2]F)(-[4]I)(-[6]Br)-Cl"),
        look().carbons(Carbons::All),
    );
    let (carbon, others) = (
        center_of(word(&sketch, "C")),
        ["F", "I", "Br", "Cl"].map(|n| center_of(word(&sketch, n))),
    );
    assert!(others[0][1] < carbon[1] - 10.0 && others[1][0] < carbon[0] - 10.0);
    assert!(others[2][1] > carbon[1] + 10.0 && others[3][0] > carbon[0] + 10.0);
}

/// `CHN-015`, `[notation] chemfig`: bonds, rings, hooks and groups.
#[test]
fn chn015_chemfig_reads_rings_and_bonds() {
    let counts = |source: &str| (chemfig(source).atoms(), chemfig(source).bonds());
    assert_eq!(counts("*6(------)"), (6, 6));
    assert_eq!(counts("*5(-----)"), (5, 5));
    assert_eq!(counts("**6(------)"), (6, 6));
    assert_eq!(counts("*6(-=-(-F)=-=)"), (7, 7));
    assert_eq!(counts("C?[a]-[:0]C-[:120]C?[a]"), (3, 3));
    let hexagon = corners(&drawn(&chemfig("*6(------)"), look()));
    assert_eq!(hexagon.len(), 6);
    let ring = drawn(&chemfig("**6(------)"), look());
    let plain = drawn(&chemfig("*6(------)"), look());
    assert_ne!(ring.lines, plain.lines, "a ring of two stars has a circle");
    let signs: Vec<_> = [
        "F-I", "F=I", "F~I", "F>I", "F<I", "F>:I", "F<:I", "F>|I", "F<|I",
    ]
    .iter()
    .map(|source| drawn(&chemfig(source), look()))
    .map(|s| (s.lines, s.patches))
    .collect();
    for at in 0..signs.len() {
        assert!(
            !signs[..at].contains(&signs[at]),
            "bond {at} looks like another one"
        );
    }
    let sketch = drawn(&chemfig("CH_3-NO_2"), look());
    let low: Vec<&Word> = sketch
        .words
        .iter()
        .filter(|w| w.text == "3" || w.text == "2")
        .collect();
    assert!(
        low.len() == 2 && low.iter().all(|w| w.size < LETTER),
        "{:?}",
        sketch.words
    );
    for wrong in ["F-[", "F-[2I", "*6(---", "F(-I"] {
        assert!(Structure::from_chemfig(wrong).is_err(), "{wrong}");
    }
}

// --- Drawing ---

/// `CHN-020`, J2: carbon atoms are corners unless the look asks for them.
#[test]
fn chn020_carbon_atoms_are_corners() {
    let carbons = |source: &str, carbons: Carbons| {
        let sketch = drawn(&smiles(source), look().carbons(carbons));
        sketch.words.iter().filter(|w| w.text.contains('C')).count()
    };
    assert_eq!(StructureLook::default().carbons, Carbons::Hidden);
    assert_eq!(carbons("CCCO", Carbons::Hidden), 0);
    assert_eq!(
        carbons("CCCO", Carbons::Ends),
        1,
        "only the end has letters"
    );
    assert_eq!(carbons("CCCC", Carbons::Ends), 2);
    assert_eq!(carbons("CCCO", Carbons::All), 3);
    // Between two double bonds the line is straight and would hide the atom.
    assert_eq!(carbons("CC=C=CC", Carbons::Hidden), 1);
    assert_eq!(carbons("O=C=O", Carbons::Hidden), 1);
    let (bonds, circle) = (
        drawn(&smiles("c1ccccc1"), look().aromatic(Aromatic::Bonds)),
        drawn(&smiles("c1ccccc1"), look().aromatic(Aromatic::Circle)),
    );
    // Six sides and three second lines; or six sides and one round line.
    let segments = |s: &Sketch| s.lines.iter().map(|l| l.points.len() - 1).sum::<usize>();
    assert_eq!(segments(&bonds), 9, "{:?}", bonds.lines);
    assert!(
        circle.lines.iter().any(|l| l.points.len() > 12),
        "{:?}",
        circle.lines
    );
}

/// `CHN-021`: letters have the color of their element only if the look is colored.
#[test]
fn chn021_letters_have_colors_if_wanted() {
    let inks = |colored: bool| {
        let sketch = drawn(&smiles("OC(S)(N)CP(Cl)(Br)"), look().colored(colored));
        ["O", "S", "N", "P", "Cl", "Br"].map(|name| {
            sketch
                .words
                .iter()
                .find(|w| w.text.starts_with(name))
                .unwrap_or_else(|| panic!("{name}"))
                .ink
        })
    };
    assert_eq!(inks(false), [Ink::Text; 6]);
    assert_eq!(
        inks(true),
        [
            Ink::Oxygen,
            Ink::Sulfur,
            Ink::Nitrogen,
            Ink::Phosphorus,
            Ink::Halogen,
            Ink::Halogen
        ]
    );
}

/// `CHN-022`: twice the size of the letters gives twice of each length.
#[test]
fn chn022_all_lengths_grow_with_the_letters() {
    let scheme = || {
        Scheme::new().named(smiles(CAFFEINE), "Caffeine").arrow(
            ArrowKind::Forward,
            Some(equation("H2O")),
            None,
        )
    };
    for (one, two) in [
        (
            equation("2H2 + O2 ->[Pt] 2H2O").sketch(10.0, &measure),
            equation("2H2 + O2 ->[Pt] 2H2O").sketch(20.0, &measure),
        ),
        (
            smiles("N[C@@H](C)C(=O)O").sketch(10.0, look(), &measure),
            smiles("N[C@@H](C)C(=O)O").sketch(20.0, look(), &measure),
        ),
        (
            scheme().sketch(10.0, look(), &measure),
            scheme().sketch(20.0, look(), &measure),
        ),
    ] {
        let twice = |a: f32, b: f32| (2.0 * a - b).abs() < 0.05 + 0.002 * b.abs();
        assert!(
            twice(one.size[0], two.size[0])
                && twice(one.size[1], two.size[1])
                && twice(one.baseline, two.baseline)
        );
        assert_eq!(
            (one.lines.len(), one.words.len()),
            (two.lines.len(), two.words.len())
        );
        for (a, b) in one.lines.iter().zip(&two.lines) {
            assert!(twice(a.width, b.width));
            assert!(
                a.points
                    .iter()
                    .zip(&b.points)
                    .all(|(p, q)| twice(p[0], q[0]) && twice(p[1], q[1]))
            );
        }
        assert!(
            one.words
                .iter()
                .zip(&two.words)
                .all(|(a, b)| twice(a.size, b.size) && twice(a.at[0], b.at[0]))
        );
    }
}

/// `CHN-030`, J3: a plus sign stands between substances without an arrow, and the names stand on one line below.
#[test]
fn chn030_a_scheme_has_plus_signs_and_names() {
    let scheme = Scheme::new()
        .named(smiles("CC(=O)O"), "Acid")
        .named(smiles("CCO"), "Alcohol")
        .arrow(ArrowKind::Balance, None, None)
        .named(smiles("CC(=O)OCC"), "Ester")
        .formula(equation("H2O"));
    let sketch = scheme.sketch(LETTER, look(), &measure);
    let plus: Vec<&Word> = sketch
        .words
        .iter()
        .filter(|w| w.text.trim() == "+")
        .collect();
    assert_eq!(
        plus.len(),
        2,
        "one on each side of the arrow: {:?}",
        sketch.words
    );
    assert!((plus[0].at[1] - plus[1].at[1]).abs() < 0.5);
    let water = sketch
        .words
        .iter()
        .rfind(|w| w.text.starts_with('H'))
        .unwrap();
    assert!(
        (water.at[1] - plus[0].at[1]).abs() < 0.5,
        "{water:?} {plus:?}"
    );
    let names = ["Acid", "Alcohol", "Ester"].map(|name| word(&sketch, name).at[1]);
    assert!(names.iter().all(|y| (y - names[0]).abs() < 0.5));
    let lowest = sketch
        .lines
        .iter()
        .flat_map(|l| &l.points)
        .map(|p| p[1])
        .fold(0.0, f32::max);
    assert!(names[0] > lowest, "{names:?} {lowest}");
    assert_eq!(
        scheme
            .structures()
            .map(|(_, name)| name)
            .collect::<Vec<_>>(),
        [Some("Acid"), Some("Alcohol"), Some("Ester")]
    );
    assert!(Scheme::new().is_empty() && !scheme.is_empty());
    let text = scheme.text();
    assert_eq!(text.matches('+').count(), 2, "{text}");
}

// --- Limits ---

/// `CHN-040`, `[limits]`: each limit is reached, and one more is refused.
#[test]
fn chn040_there_is_a_most_of_everything() {
    assert_eq!((MAX_SOURCE, MAX_ATOMS), (4_000, 300));
    // 3 and 666 times 6 letters are 3,999.
    let long = |amount: &str| format!("{amount}H2O{}", " + H2O".repeat(666));
    assert!(long("2").len() == 4_000 && Equation::parse(&long("2")).is_ok());
    for error in [
        Equation::parse(&long("12")).err(),
        Structure::from_smiles(&"C".repeat(4_001)).err(),
        Structure::from_chemfig(&"-C".repeat(2_001)).err(),
        Scheme::parse(&"C".repeat(4_001)).err(),
    ] {
        assert!(
            matches!(error, Some(ChemistryError::TooLarge { .. })),
            "{error:?}"
        );
    }
    let refused = |source: &str| {
        matches!(
            Structure::from_smiles(source),
            Err(ChemistryError::TooLarge { .. })
        )
    };
    assert_eq!(smiles(&"C".repeat(300)).atoms(), 300);
    assert!(refused(&"C".repeat(301)));
    // Rings of three atoms, each on the one before.
    assert_eq!(smiles(&"C1CC1".repeat(60)).bonds(), 60 * 4 - 1);
    assert!(refused(&"C1CC1".repeat(61)));
    let deep = |levels: usize| format!("{}C{}", "C(".repeat(levels), ")".repeat(levels));
    assert!(Structure::from_smiles(&deep(24)).is_ok());
    assert!(refused(&deep(26)));
    let nested = |levels: usize| format!("{}H{}", "(".repeat(levels), ")".repeat(levels));
    assert!(matches!(
        Equation::parse(&nested(26)),
        Err(ChemistryError::TooLarge { .. })
    ));
}

/// `CHN-041`, `Security`: no text stops a reader or a drawing. The texts are always the same 6,000.
#[test]
fn chn041_no_text_stops_the_program() {
    let signs: Vec<char> = "CNOcnoHFPSlr()[]{}1234567890%=#-+/\\@.*:^_$<>~!?|, \\cevé→\u{0}"
        .chars()
        .collect();
    let mut seed = 7_u64;
    let mut next = |most: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 33).unwrap() % most
    };
    for _ in 0..6_000 {
        let length = 1 + next(24);
        let text: String = (0..length).map(|_| signs[next(signs.len())]).collect();
        if let Ok(read) = Equation::parse(&text) {
            let _ = (read.text(), read.sketch_within(30.0, LETTER, &measure));
        }
        for read in [
            Structure::from_smiles(&text),
            Structure::from_chemfig(&text),
        ]
        .into_iter()
        .flatten()
        {
            let sketch = drawn(&read, look());
            assert!(sketch.size.iter().all(|n| n.is_finite()), "{text}");
            let _ = (read.formula_text(), read.unshown());
        }
        if let Ok(read) = Scheme::parse(&text) {
            let _ = read.sketch_within(50.0, LETTER, look(), &measure);
        }
    }
}

// --- Components ---

struct Page {
    kit: Kit,
    drawing: ChemistryState,
    events: Vec<ChemistryEvent>,
}

fn page(page: &Page, _: &mut Cx<Page>) -> El {
    let view = ChemistryView::new(
        |page: &Page| &page.drawing,
        |page: &mut Page| &mut page.drawing,
    );
    let view = view.on_event(|page: &mut Page, event, _| page.events.push(event));
    col().w_full().h_full().child(view.build(page, &page.kit))
}

fn open_with(kit: Kit, drawing: impl Into<ChemicalDrawing>, size: (f32, f32)) -> Runtime<Page> {
    let state = Page {
        kit,
        drawing: ChemistryState::new("c", "Sample", drawing),
        events: Vec::new(),
    };
    let mut rt = Runtime::new(state, page, size, Env::new(false, 1.0));
    support::settle(&mut rt);
    rt
}

fn show(drawing: impl Into<ChemicalDrawing>, size: (f32, f32)) -> Runtime<Page> {
    open_with(Kit::neutral(false), drawing, size)
}

/// Left, top, width and height of the picture.
fn picture(rt: &mut Runtime<Page>) -> Vec<f64> {
    let all = with_role(rt, "image");
    assert_eq!(all.len(), 1, "{all:?}");
    match &all[0]["bounds"] {
        serde_json::Value::Array(sides) => {
            sides.iter().filter_map(serde_json::Value::as_f64).collect()
        }
        other => ["x", "y", "w", "h"]
            .iter()
            .filter_map(|side| other[side].as_f64())
            .collect(),
    }
}

/// `CHN-050`, J1: each drawing is one picture with its title and its plain text as its name.
#[test]
fn chn050_a_drawing_is_one_picture() {
    let scheme = || {
        Scheme::new()
            .structure(smiles("CCO"))
            .arrow(ArrowKind::Forward, None, None)
            .formula(equation("H2O"))
    };
    let drawings: [ChemicalDrawing; 3] = [
        equation("2H2 + O2 -> 2H2O").into(),
        smiles(CAFFEINE).into(),
        scheme().into(),
    ];
    for drawing in drawings {
        let text = ChemicalDrawing::text(&drawing).unwrap();
        let mut rt = show(drawing, (900.0, 600.0));
        let all = with_role(&mut rt, "image");
        assert_eq!(all.len(), 1, "{all:?}");
        let name = all[0]["name"].as_str().unwrap();
        assert!(
            name.contains("Sample") && name.contains(&text),
            "{name} without {text}"
        );
    }
    assert_eq!(
        ChemicalDrawing::from(smiles(CAFFEINE)).text().as_deref(),
        Some("C₈H₁₀N₄O₂")
    );
    let build = |kit: &Kit, _: &mut Cx<Kit>| {
        col().child(
            ChemicalNotation::new(equation("H2O"))
                .label("Water")
                .size(20.0)
                .build(kit),
        )
    };
    let mut rt = Runtime::new(
        Kit::neutral(false),
        build,
        (400.0, 300.0),
        Env::new(false, 1.0),
    );
    support::settle(&mut rt);
    let all = with_role(&mut rt, "image");
    assert_eq!(all.len(), 1);
    let name = all[0]["name"].as_str().unwrap();
    assert!(name.contains("Water") && name.contains("H₂O"), "{name}");
}

/// `CHN-051`, J1, J2: buttons copy the text and write all carbon atoms, and each is one event.
#[test]
fn chn051_buttons_copy_and_write_carbon_atoms() {
    let mut rt = show(smiles(CAFFEINE), (900.0, 600.0));
    support::click(&mut rt, "c/toolbar/copy");
    assert_eq!(rt.take_copy_request().as_deref(), Some("C₈H₁₀N₄O₂"));
    assert_eq!(rt.state.events, [ChemistryEvent::Copied]);
    rt.state.events.clear();
    for on in [true, false] {
        let before = pixels(&mut rt, (900, 600));
        support::click(&mut rt, "c/toolbar/carbons");
        assert_eq!(rt.state.events, [ChemistryEvent::CarbonsToggled(on)]);
        assert_eq!(rt.state.drawing.shows_carbons(), on);
        let stage = support::rect(&rt, "c/stage");
        assert!(differing(&before, &pixels(&mut rt, (900, 600)), 900, stage) > 0);
        rt.state.events.clear();
    }
    // A formula has no corners, and a structure with an unknown atom no text.
    let rt = show(equation("H2O"), (900.0, 600.0));
    assert!(rt.find("c/toolbar/carbons").is_none() && rt.find("c/toolbar/copy").is_some());
    assert_eq!(ChemicalDrawing::from(smiles("*CC")).text(), None);
    let rt = show(smiles("*CC"), (900.0, 600.0));
    assert!(rt.find("c/toolbar/copy").is_none());
}

/// `CHN-052`, J3: a scheme of four substances goes on in further lines at 360 points.
#[test]
fn chn052_a_scheme_goes_on_in_the_next_line() {
    let scheme = || {
        Scheme::new()
            .structure(smiles("CC(=O)O"))
            .structure(smiles("CCO"))
            .arrow(ArrowKind::Balance, None, None)
            .structure(smiles("CC(=O)OCC"))
            .formula(equation("H2O"))
    };
    let (wide, narrow) = (
        picture(&mut show(scheme(), (1_400.0, 700.0))),
        picture(&mut show(scheme(), (360.0, 700.0))),
    );
    assert!(narrow[3] > 1.5 * wide[3], "{wide:?} {narrow:?}");
    assert!(
        narrow[0] >= 0.0 && narrow[0] + narrow[2] <= 361.0,
        "{narrow:?}"
    );
    let long = || equation("H2SO4 + 2NaOH + 3KOH -> Na2SO4 + 2H2O + K2SO4 + NaHSO4");
    let (wide, narrow) = (
        picture(&mut show(long(), (1_400.0, 700.0))),
        picture(&mut show(long(), (360.0, 700.0))),
    );
    assert!(
        narrow[3] > 1.5 * wide[3] && narrow[2] <= 361.0,
        "{wide:?} {narrow:?}"
    );
}

/// `CHN-052`: a structure gets smaller down to six tenths, and then scrolls sideways, with the keyboard too.
#[test]
fn chn052_what_is_still_too_wide_scrolls() {
    let chain = || smiles(&"C".repeat(60));
    let whole = picture(&mut show(chain(), (4_000.0, 600.0)))[2];
    // At eight tenths of the width all of it fits.
    let less = (whole * 0.8) as f32;
    let small = picture(&mut show(chain(), (less, 600.0)));
    assert!(
        small[2] < whole && small[0] + small[2] <= f64::from(less) + 1.0,
        "{whole} {small:?}"
    );

    let mut rt = show(chain(), (400.0, 600.0));
    assert!(whole * 0.6 > 500.0, "the chain is long enough: {whole}");
    let sketch = |rt: &mut Runtime<Page>| pixels(rt, (400, 600));
    let before = sketch(&mut rt);
    support::tab_to(&mut rt, "c/stage");
    for _ in 0..4 {
        support::press(&mut rt, Key::Right);
    }
    let [x, y, w, h] = support::rect(&rt, "c/stage");
    let inner = [x + 8.0, y + 8.0, w - 16.0, h - 16.0];
    assert!(
        differing(&before, &sketch(&mut rt), 400, inner) > 0,
        "the keyboard does not scroll"
    );
}

/// `CHN-053`: what is not shown is said in words below the drawing.
#[test]
fn chn053_what_is_not_shown_is_said() {
    let ring = ["/", "\\"].map(|way| smiles(&format!("C/1=C{way}CCCCCCCCCC1")));
    for structure in ring {
        let hidden = structure.unshown();
        let rt = show(structure, (900.0, 700.0));
        assert_eq!(rt.find("c/unshown").is_some(), hidden > 0);
        if hidden > 0 {
            assert!(support::rect(&rt, "c/unshown")[1] >= support::rect(&rt, "c/stage")[1]);
        }
    }
}

/// `CHN-054`: all texts are there in English and German, and come from the kit.
#[test]
fn chn054_texts_are_there_in_both_languages() {
    assert_both_languages(&ChemistryMessages::default(), &ChemistryMessages::german());
    for messages in [ChemistryMessages::default(), ChemistryMessages::german()] {
        let mut rt = open_with(
            Kit::neutral(false).with_ext(messages.clone()),
            smiles(CAFFEINE),
            (900.0, 600.0),
        );
        assert!(says(&mut rt, &messages.copy) && says(&mut rt, &messages.carbons));
    }
}

/// `CHN-055`: a structure is exported with its atoms and bonds, a formula with its plain text.
#[test]
fn chn055_atoms_and_bonds_are_exported() {
    let kit = Kit::neutral(false);
    let sheet = |drawing: ChemicalDrawing| {
        ChemistryState::new("c", "Sample", drawing)
            .export_sheet(&Zone::utc(), &kit)
            .unwrap()
    };
    let words = ChemistryMessages::default();
    let ethanol = sheet(smiles("CC=O").into());
    let titles: Vec<&str> = ethanol.columns.iter().map(|c| c.title.as_str()).collect();
    for title in [
        &words.column_kind,
        &words.column_number,
        &words.column_label,
        &words.column_from,
        &words.column_to,
        &words.column_order,
    ] {
        assert!(titles.contains(&title.as_str()), "{title} in {titles:?}");
    }
    let kind = titles.iter().position(|t| *t == words.column_kind).unwrap();
    let count = |name: &str| {
        ethanol
            .rows
            .iter()
            .filter(|row| row[kind] == SheetCell::Text(name.to_owned()))
            .count()
    };
    assert_eq!(
        (count(&words.atom), count(&words.bond), ethanol.rows.len()),
        (3, 2, 5)
    );
    let order = titles
        .iter()
        .position(|t| *t == words.column_order)
        .unwrap();
    let orders: Vec<String> = ethanol
        .rows
        .iter()
        .filter(|r| r[kind] == SheetCell::Text(words.bond.clone()))
        .map(|r| r[order].words())
        .collect();
    assert!(
        orders.contains(&"1".to_owned()) && orders.contains(&"2".to_owned()),
        "{orders:?}"
    );
    let water = sheet(equation("2H2 + O2 -> 2H2O").into());
    let text = equation("2H2 + O2 -> 2H2O").text();
    assert!(
        water.rows.iter().flatten().any(|cell| cell.words() == text),
        "{:?}",
        water.rows
    );
}

/// `CHN-056`: the color of each element has at least 4.5 to 1 on the page and on a card.
#[test]
fn chn056_each_element_can_be_read() {
    for (name, kit) in all_kits() {
        let tokens = kit.ext::<ChemistryTokens>();
        for ink in [
            Ink::Text,
            Ink::Oxygen,
            Ink::Nitrogen,
            Ink::Sulfur,
            Ink::Phosphorus,
            Ink::Halogen,
        ] {
            // The page and a card (`design-layer@v5`).
            for ground in [kit.c.page, kit.c.bg_base] {
                let got = contrast(tokens.of(ink), ground);
                assert!(got >= 4.49, "{ink:?} in {name}: {got}");
            }
        }
    }
}

/// `CHN-052`, `[limits] least_share`: a formula that cannot go on in the next line gets smaller down to three quarters,
/// by itself and in a scheme, and then scrolls sideways.
#[test]
fn chn052_a_formula_gets_smaller_down_to_three_quarters() {
    let long = || equation(&format!("CH3{}CH3", "CH2".repeat(40)));
    let drawings: [fn(Equation) -> ChemicalDrawing; 2] =
        [|e| e.into(), |e| Scheme::new().formula(e).into()];
    for make in drawings {
        let whole = picture(&mut show(make(long()), (4_000.0, 600.0)))[2];
        assert!(whole > 1_000.0, "the formula is long enough: {whole}");
        // At eight tenths of the width all of it fits.
        let less = (whole * 0.8) as f32;
        let small = picture(&mut show(make(long()), (less, 600.0)));
        assert!(
            small[2] < whole && small[0] + small[2] <= f64::from(less) + 1.0,
            "{whole} {small:?}"
        );
        // At less than seven tenths it does not, and the keyboard scrolls.
        let width = (whole * 0.65) as u32;
        let mut rt = show(make(long()), (width as f32, 600.0));
        let before = pixels(&mut rt, (width, 600));
        support::tab_to(&mut rt, "c/stage");
        for _ in 0..4 {
            support::press(&mut rt, Key::Right);
        }
        let [x, y, w, h] = support::rect(&rt, "c/stage");
        let inner = [x + 8.0, y + 8.0, w - 16.0, h - 16.0];
        assert!(
            differing(&before, &pixels(&mut rt, (width, 600)), width, inner) > 0,
            "the keyboard does not scroll"
        );
    }
}
