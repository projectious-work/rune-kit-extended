//! Tests of the readers, the layout and the setting. Letters are measured as half their size wide.

use super::*;

/// A measure without fonts.
fn plain(words: &str, size: f32, _: bool) -> f32 {
    words.chars().count() as f32 * size * 0.55
}

fn smiles(source: &str) -> Structure {
    Structure::from_smiles(source).unwrap_or_else(|e| panic!("{source}: {e}"))
}

fn text(source: &str) -> String {
    let made = Equation::parse(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    made.text()
}

fn letters(sketch: &Sketch) -> Vec<&str> {
    sketch.words.iter().map(|w| w.text.as_str()).collect()
}

/// Whether everything lies in the frame of the drawing.
fn framed(sketch: &Sketch) {
    let [width, height] = sketch.size;
    assert!(width.is_finite() && height.is_finite());
    let lines = sketch.lines.iter().flat_map(|l| &l.points);
    let patches = sketch.patches.iter().flat_map(|p| &p.0);
    for [x, y] in lines.chain(patches) {
        assert!((-0.5..=width + 0.5).contains(x), "{x} of {width}");
        assert!((-0.5..=height + 0.5).contains(y), "{y} of {height}");
    }
    for word in &sketch.words {
        assert!(word.at[0] >= -0.5 && word.at[0] + word.width <= width + 0.5);
        assert!((0.0..=height + 0.5).contains(&word.at[1]));
    }
}

#[test]
fn chn001_formulas_as_plain_text() {
    for (source, expected) in [
        ("H2O", "H₂O"),
        ("Sb2O3", "Sb₂O₃"),
        ("SO4^2-", "SO₄²⁻"),
        ("H+", "H⁺"),
        ("[AgCl2]-", "[AgCl₂]⁻"),
        ("Y^{99}+", "Y⁹⁹⁺"),
        ("^{227}_{90}Th+", "²²⁷₉₀Th⁺"),
        ("CuSO4 * 5 H2O", "CuSO₄ · 5 H₂O"),
        ("C6H5-CHO", "C₆H₅–CHO"),
        ("A=B", "A=B"),
        ("1/2 O2", "1/2 O₂"),
        (
            "Ag+(aq) + Cl-(aq) -> AgCl v",
            "Ag⁺ (aq) + Cl⁻ (aq) → AgCl ↓",
        ),
        ("CH4 + 2 O2 -> CO2 + 2 H2O", "CH₄ + 2 O₂ → CO₂ + 2 H₂O"),
        (
            "N2 + 3 H2 <=>[Fe][400 °C] 2 NH3",
            "N₂ + 3 H₂ ⇌ (Fe, 400 °C) 2 NH₃",
        ),
        (r"\ce{H2O}", "H₂O"),
        ("[Hg^{II}I4]^2-", "[Hg^(II)I₄]²⁻"),
    ] {
        assert_eq!(text(source).replace('\u{2009}', " "), expected, "{source}");
    }
}

#[test]
fn chn002_each_arrow_is_read() {
    for (source, sign) in [
        ("A -> B", '→'),
        ("A <- B", '←'),
        ("A <-> B", '↔'),
        ("A <--> B", '⇄'),
        ("A <=> B", '⇌'),
        ("A <=>> B", '⇌'),
        ("A <<=> B", '⇌'),
    ] {
        assert_eq!(text(source), format!("A {sign} B"));
        let drawn = Equation::parse(source).unwrap().sketch(14.0, &plain);
        assert!(!drawn.lines.is_empty() && !drawn.patches.is_empty());
        framed(&drawn);
    }
}

#[test]
fn chn003_faults_say_where_they_are() {
    let of = |source| Equation::parse(source).unwrap_err();
    assert_eq!(of("  "), ChemistryError::Empty);
    assert_eq!(of("H2O}").index(), Some(3));
    assert_eq!(of("{H2O").index(), Some(0));
    assert_eq!(of(r"H \frac{1}{2}").code(), "unsupported");
    let of = |source| Structure::from_smiles(source).unwrap_err();
    assert_eq!(of("CCX"), ChemistryError::Element { index: 2 });
    assert_eq!(of("CC(C"), ChemistryError::Bracket { index: 2 });
    assert_eq!(of("C1CC"), ChemistryError::OpenRing { index: 1 });
    assert_eq!(of("c1cccc1"), ChemistryError::Aromatic);
    assert_eq!(of("").code(), "empty");
    // The text of a host is not part of the message.
    assert!(!of("CCXsecret").to_string().contains("secret"));
}

#[test]
fn chn004_a_wide_formula_goes_on_before_a_sign() {
    let made = Equation::parse("CH4 + 2 O2 -> CO2 + 2 H2O").unwrap();
    let whole = made.sketch(14.0, &plain);
    let folded = made.sketch_within(whole.size[0] * 0.6, 14.0, &plain);
    assert!(folded.size[0] <= whole.size[0] * 0.6);
    assert!(folded.size[1] > whole.size[1] * 1.5);
    assert_eq!(folded.words.len(), whole.words.len());
    framed(&folded);
    assert_eq!(made.sketch_within(1000.0, 14.0, &plain), whole);
}

#[test]
fn chn010_molecular_formulas_follow_hill() {
    for (source, formula) in [
        ("O", "H2O"),
        ("CN1C=NC2=C1C(=O)N(C(=O)N2C)C", "C8H10N4O2"),
        ("c1ccccc1", "C6H6"),
        ("c1cc[nH]c1", "C4H5N"),
        ("[NH4+]", "H4N^+"),
        ("[O-]S(=O)(=O)[O-]", "O4S^2-"),
        ("[Na+].[Cl-]", "ClNa"),
        ("[2H]O[2H]", "H2O"),
    ] {
        assert_eq!(
            smiles(source).formula().as_deref(),
            Some(formula),
            "{source}"
        );
    }
    assert_eq!(smiles("*C").formula(), None);
    let ring = Structure::from_chemfig("*6(-=-=-=)").unwrap();
    assert_eq!((ring.atoms(), ring.bonds()), (6, 6));
    assert_eq!(ring.formula(), None);
}

#[test]
fn chn011_bonds_have_one_length_and_atoms_do_not_meet() {
    for source in [
        "CC(=O)Oc1ccccc1C(=O)O",
        "CN1C=NC2=C1C(=O)N(C(=O)N2C)C",
        "C[C@H](CCCC(C)C)[C@H]1CC[C@@H]2[C@@]1(CC[C@H]3[C@H]2CC=C4[C@@]3(CC[C@@H](C4)O)C)C",
        "c1cc2ccc3cccc4ccc(c1)c2c34",
        "OCC1OC(O)C(O)C(O)C1O",
    ] {
        let made = smiles(source);
        for bond in &made.bonds {
            let [a, b] = bond.ends.map(|at| made.atoms[at].at);
            let long = (a[0] - b[0]).hypot(a[1] - b[1]);
            assert!((0.85..1.15).contains(&long), "{source}: {long}");
        }
        for (at, one) in made.atoms.iter().enumerate() {
            for other in &made.atoms[..at] {
                let apart = (one.at[0] - other.at[0]).hypot(one.at[1] - other.at[1]);
                assert!(apart > 0.4, "{source}: {apart}");
            }
        }
    }
}

/// The arrangement of an atom as its drawing shows it: 1 if the others stand clockwise as seen from
/// the first neighbor, in the order of the atoms, -1 if not.
fn seen(made: &Structure, center: usize) -> f32 {
    let mut around: Vec<(usize, [f32; 3])> = Vec::new();
    for bond in &made.bonds {
        let Some(end) = bond.ends.iter().position(|&e| e == center) else {
            continue;
        };
        let other = bond.ends[1 - end];
        let height = match bond.look {
            structure::Look::Wedge if end == 0 => 0.6,
            structure::Look::Hashed if end == 0 => -0.6,
            _ => 0.0,
        };
        let (from, to) = (made.atoms[center].at, made.atoms[other].at);
        around.push((other, [to[0] - from[0], to[1] - from[1], height]));
    }
    around.sort_unstable_by_key(|(at, _)| *at);
    assert!(around.iter().any(|(_, v)| v[2] != 0.0), "no wedge");
    let [a, b, c] = [around[0].1, around[1].1, around[2].1];
    let cross = [
        b[1] * c[2] - b[2] * c[1],
        b[2] * c[0] - b[0] * c[2],
        b[0] * c[1] - b[1] * c[0],
    ];
    (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]).signum()
}

#[test]
fn chn012_mirror_images_get_opposite_wedges() {
    // L and D, and the same molecule written in another way.
    let left = seen(&smiles("C[C@H](N)C(=O)O"), 1);
    let right = seen(&smiles("C[C@@H](N)C(=O)O"), 1);
    assert_eq!(left, -right);
    // Swapping two neighbors in the text and the sign leaves the molecule as it is.
    let again = seen(&smiles("C[C@@H](C(=O)O)N"), 1);
    // Atoms 2 and 3 changed places in the order, so the measured sign turns.
    assert_eq!(again, -left);
    // The other end of a ring stands behind the hydrogen, an atom before the center in front of it.
    let ring = seen(&smiles("C1.[C@@H]1(F)Cl"), 1);
    assert_eq!(ring, seen(&smiles("[C@@H](C)(F)Cl"), 0));
    assert_eq!(ring, -seen(&smiles("C[C@@H](F)Cl"), 1));
}

#[test]
fn chn013_double_bonds_keep_their_sides() {
    let side = |source: &str| {
        let made = smiles(source);
        let [a, b, c, d] = [0, 1, 2, 3].map(|at| made.atoms[at].at);
        let turn = |p: [f32; 2]| (c[0] - b[0]) * (p[1] - b[1]) - (c[1] - b[1]) * (p[0] - b[0]);
        (turn(a) * turn(d)).signum()
    };
    assert_eq!(side("F/C=C/F"), -1.0, "opposite sides");
    assert_eq!(side("F/C=C\\F"), 1.0, "the same side");
    assert_eq!(smiles("F/C=C/F").unshown(), 0);
}

#[test]
fn chn014_what_the_drawing_leaves_out_is_counted() {
    // A ring of eight atoms is drawn as a polygon, which has no opposite sides.
    assert!(smiles("C1CCC/C=C/CC1").unshown() > 0);
    assert_eq!(smiles("C1CCCC=CCC1").unshown(), 0);
}

#[test]
fn chn020_carbons_and_circles_follow_the_look() {
    let made = smiles("CCc1ccccc1");
    let draw = |look| made.sketch(14.0, look, &plain);
    let look = StructureLook::default();
    assert!(draw(look).words.is_empty());
    assert!(!draw(look.carbons(Carbons::Ends)).words.is_empty());
    let all = draw(look.carbons(Carbons::All));
    let count = letters(&all).iter().filter(|w| w.starts_with('C')).count();
    assert_eq!(count, 8);
    let circle = draw(look.aromatic(Aromatic::Circle));
    assert!(circle.lines.iter().any(|l| l.points.len() > 8));
    for sketch in [draw(look), all, circle] {
        framed(&sketch);
    }
}

#[test]
fn chn021_elements_have_their_colors_only_on_request() {
    let made = smiles("OCC(N)S");
    let inks = |colored| {
        let look = StructureLook::default().colored(colored);
        let words = made.sketch(14.0, look, &plain).words;
        words.into_iter().map(|w| w.ink).collect::<Vec<_>>()
    };
    assert!(inks(false).iter().all(|i| *i == Ink::Text));
    for ink in [Ink::Oxygen, Ink::Nitrogen, Ink::Sulfur] {
        assert!(inks(true).contains(&ink), "{ink:?}");
    }
}

#[test]
fn chn022_letters_grow_with_their_size() {
    let made = smiles("CC(=O)O");
    let look = StructureLook::default();
    let [small, large] = [10.0, 20.0].map(|size| made.sketch(size, look, &plain).size);
    assert!((large[0] / small[0] - 2.0).abs() < 0.05);
    for size in [f32::NAN, -3.0, f32::INFINITY, 0.0, 1e9] {
        framed(&made.sketch(size, look, &plain));
    }
}

#[test]
fn chn030_chemfig_says_where_atoms_stand() {
    let at = |source: &str| {
        let made = Structure::from_chemfig(source).unwrap_or_else(|e| panic!("{source}: {e}"));
        let [a, b] = [0, 1].map(|n| made.atoms[n].at);
        let [x, y] = [b[0] - a[0], b[1] - a[1]];
        (y.atan2(x).to_degrees() * 10.0).round() / 10.0
    };
    // Steps of 45 degrees, an angle, and one that counts from the bond before.
    assert_eq!(at("A-B"), 0.0);
    assert_eq!(at("A-[2]B"), 90.0);
    assert_eq!(at("A-[:30]B"), 30.0);
    assert_eq!(at("A-[::-60]B"), -60.0);
    let made = Structure::from_chemfig("H-C(-[2]H)(-[6]H)-O-H").unwrap();
    assert_eq!((made.atoms(), made.bonds()), (6, 5));
    let drawn = made.sketch(14.0, StructureLook::default(), &plain);
    assert_eq!(drawn.words.len(), 6);
    framed(&drawn);
    assert!(Structure::from_chemfig(r"A-B@{x}").is_err());
}

#[test]
fn chn031_schemes_put_signs_between_substances() {
    let scheme = Scheme::new()
        .named(smiles("CCO"), "Ethanol")
        .formula(Equation::parse("O2").unwrap())
        .arrow(ArrowKind::Forward, None, None)
        .named(smiles("CC(=O)O"), "Acetic acid")
        .formula(Equation::parse("H2O").unwrap());
    assert_eq!(
        scheme.text(),
        "Ethanol (C₂H₆O) + O₂ → Acetic acid (C₂H₄O₂) + H₂O"
    );
    let look = StructureLook::default();
    let whole = scheme.sketch(14.0, look, &plain);
    framed(&whole);
    let pluses = letters(&whole).iter().filter(|w| **w == "+").count();
    assert_eq!(pluses, 2);
    let names: Vec<_> = whole.words.iter().filter(|w| w.text.len() > 6).collect();
    assert_eq!(names[0].at[1], names[1].at[1], "names stand on one line");
    let folded = scheme.sketch_within(whole.size[0] / 2.0, 14.0, look, &plain);
    assert!(folded.size[0] < whole.size[0] && folded.size[1] > whole.size[1]);
    framed(&folded);
    assert!(Scheme::new().is_empty());
    assert_eq!(Scheme::new().sketch(14.0, look, &plain), Sketch::default());
}

#[test]
fn chn040_inputs_beyond_the_limits_are_refused() {
    let large = |source: String| {
        for error in [
            Structure::from_smiles(&source).err(),
            Structure::from_chemfig(&source).err(),
        ] {
            assert_eq!(error.unwrap().code(), "limit_exceeded");
        }
    };
    large("C".repeat(MAX_SOURCE + 1));
    let code = |r: Result<Structure, ChemistryError>| r.unwrap_err().code();
    assert_eq!(
        code(Structure::from_smiles(&"C".repeat(MAX_ATOMS + 1))),
        "limit_exceeded"
    );
    assert!(Structure::from_smiles(&"C".repeat(MAX_ATOMS)).is_ok());
    let deep = format!("{}C{}", "C(".repeat(300), ")".repeat(300));
    assert!(Structure::from_smiles(&deep).is_err());
    let deep = format!("{}H{}", "{".repeat(300), "}".repeat(300));
    assert!(Equation::parse(&deep).is_err());
    // An escaped bracket closes no group.
    let deep = format!("H^{}a{}", r"{\}".repeat(900), "}".repeat(900));
    let small = std::thread::Builder::new().stack_size(1024 * 1024);
    let read = small.spawn(move || {
        let label = Structure::from_chemfig(&deep).map(|_| ());
        (Equation::parse(&deep).unwrap_err().code(), label.is_err())
    });
    assert_eq!(read.unwrap().join().unwrap(), ("limit_exceeded", true));
    assert_eq!(
        Equation::parse(&"H".repeat(MAX_SOURCE + 1))
            .unwrap_err()
            .code(),
        "limit_exceeded"
    );
}

/// Pieces of all three notations in an order that a fixed row of numbers gives.
#[test]
fn chn041_no_text_makes_a_reader_or_a_drawing_fail() {
    const PIECES: [&str; 44] = [
        "C", "c", "N", "n", "O", "[", "]", "(", ")", "=", "#", "-", "/", "\\", "@", "@@", "H", "+",
        "1", "2", "%12", ".", "{", "}", "^", "_", "->", "<=>", "$", "*", "*6(", "**5(", "[:30]",
        "[::60]", "[2,1.5]", "<", ">", "\\ce{", "\\alpha", " ", "ö", "🧪", "v", ",",
    ];
    let mut state = 7_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize
    };
    let look = StructureLook::default().colored(true);
    let mut drawn = 0;
    for _ in 0..20_000 {
        let count = 1 + next() % 12;
        let source: String = (0..count).map(|_| PIECES[next() % PIECES.len()]).collect();
        if let Ok(made) = Equation::parse(&source) {
            framed(&made.sketch_within(80.0, 14.0, &plain));
            let _ = made.text();
        }
        let read = [
            Structure::from_smiles(&source),
            Structure::from_chemfig(&source),
        ];
        for made in read.into_iter().flatten() {
            framed(&made.sketch(14.0, look, &plain));
            let _ = made.formula_text();
            drawn += 1;
        }
    }
    assert!(drawn > 500, "{drawn}");
}
