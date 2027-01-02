//! `biological-notation@v1`: what is read, and where its items stand.

use rune_kit_extended::model::biology::{
    Affection, Alignment, Branches, Membrane, Molecule, NotationError, Pedigree, Person, Phylogeny,
    Sequence, Sex, Shade, Shading, Side, Twins, Union,
};

const FASTA: &str = ">one first of all\nMKV-\nLA\n\n>two\nmkvalA\n";
const CLUSTAL: &str = "CLUSTAL W (1.83) multiple sequence alignment\n\none   MKV-LA 5\ntwo   MKVALA 6\n      *** **\n\n\
    one   GG 7\ntwo   GA 8\n      * \n";
pub const TREE: &str = "((A:1,B:2)90:0.5,('C c':3[a comment],D_d:1e0)75:1.5,E:4)root;";

pub fn alignment(text: &str) -> Alignment {
    Alignment::parse(text).unwrap_or_else(|e| panic!("{e:?} in {text}"))
}

pub fn phylogeny(text: &str) -> Phylogeny {
    Phylogeny::parse(text).unwrap_or_else(|e| panic!("{e:?} in {}", &text[..text.len().min(200)]))
}

/// A protein with 100 residues and two helices.
pub fn protein() -> Membrane {
    Membrane::parse(&"MKLVFAGWSD".repeat(10), "o11-30i51-70o").unwrap()
}

/// Two grandparents, their daughter and her husband, and three grandchildren of whom two are twins.
pub fn family() -> Pedigree {
    let persons = vec![
        Person::new("gf", Sex::Male).named("Grandfather").deceased(),
        Person::new("gm", Sex::Female)
            .named("Grandmother")
            .affection(Affection::Carrier),
        Person::new("m", Sex::Female)
            .named("Mother")
            .affection(Affection::Carrier),
        Person::new("f", Sex::Male).named("Father"),
        Person::new("s", Sex::Male)
            .named("Son")
            .affection(Affection::Affected)
            .proband(),
        Person::new("t1", Sex::Female).named("Twin one"),
        Person::new("t2", Sex::Female)
            .named("Twin two")
            .affection(Affection::Unknown),
    ];
    let unions = vec![
        Union::new("gf", "gm").children(["m"]),
        Union::new("f", "m").children(["s", "t1", "t2"]),
    ];
    Pedigree::new(persons, unions, vec![Twins::new(["t1", "t2"], true)]).unwrap()
}

/// `BIO-001`, J1.1: FASTA and Clustal are read, and the molecule follows from the letters.
#[test]
fn bio001_alignments_are_read() {
    let fasta = alignment(FASTA);
    assert_eq!(
        (fasta.molecule(), fasta.width(), fasta.sequences().len()),
        (Molecule::Protein, 6, 2)
    );
    assert!(fasta.sequences()[0].name().starts_with("one") && fasta.sequences()[1].name() == "two");
    assert_eq!(fasta.text(0, 0..6), "MKV-LA");
    assert_eq!(fasta.text(1, 0..6).to_uppercase(), "MKVALA");
    let clustal = alignment(CLUSTAL);
    assert_eq!((clustal.width(), clustal.sequences().len()), (8, 2));
    assert_eq!(
        (clustal.text(0, 0..8), clustal.text(1, 0..8)),
        ("MKV-LAGG".to_owned(), "MKVALAGA".to_owned())
    );
    assert_eq!(
        alignment(">a\nACGT-A\n>b\nACGTTA").molecule(),
        Molecule::Dna
    );
    assert_eq!(
        alignment(">a\nACGU-A\n>b\nACGUUA").molecule(),
        Molecule::Rna
    );
}

/// `BIO-001`, J1.1: a topology, Newick and PED are read.
#[test]
fn bio001_proteins_trees_and_families_are_read() {
    let protein = Membrane::parse(&"ACDEFGHIKL".repeat(9), "o27-49i62-84o").unwrap();
    assert_eq!((protein.len(), protein.start()), (90, Side::Outside));
    assert_eq!(
        protein.stretches().collect::<Vec<_>>(),
        [(27, 49), (62, 84)]
    );
    assert_eq!(protein.residue(3), Some('D'));
    assert_eq!((protein.residue(0), protein.residue(91)), (None, None));

    let tree = phylogeny(TREE);
    let names: Vec<&str> = tree
        .taxa()
        .iter()
        .map(|t| t.name())
        .filter(|n| n.len() < 4 && !n.is_empty())
        .collect();
    for name in ["A", "B", "C c", "E"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    let family =
        Pedigree::parse("F1 dad 0 0 1 1\nF1 mum 0 0 2 1\nF1 kid dad mum 2 2\nF1 odd dad mum 0 0\n")
            .unwrap();
    let persons = family.persons();
    assert_eq!(
        persons.iter().map(Person::id).collect::<Vec<_>>(),
        ["dad", "mum", "kid", "odd"]
    );
    assert_eq!(
        persons.iter().map(Person::sex).collect::<Vec<_>>(),
        [Sex::Male, Sex::Female, Sex::Female, Sex::Unknown]
    );
    assert_eq!(
        (persons[0].condition(), persons[2].condition()),
        (Affection::Unaffected, Affection::Affected)
    );
    assert_eq!(
        family.parents(2).map(|mut p| {
            p.sort_unstable();
            p
        }),
        Some([0, 1])
    );
    assert_eq!(family.parents(0), None);
    assert_eq!(family.couples().len(), 1);
}

/// `BIO-001`: other text is refused, with its place, and no error holds text of the input.
#[test]
fn bio001_other_text_is_refused_without_its_words() {
    let secret = "Qxzqz";
    let mut errors: Vec<(String, NotationError)> = Vec::new();
    for text in [
        "",
        "   \n",
        "Qxzqz with no form",
        ">Qxzqz\nAC1T\n>b\nACGT",
        ">Qxzqz\nACGT\n>b\nACG",
    ] {
        errors.push((text.to_owned(), Alignment::parse(text).expect_err(text)));
    }
    for text in [
        "",
        "((Qxzqz,b);",
        "(Qxzqz,b))x;",
        "(Qxzqz:abc,b);",
        "(Qxzqz,b) (c,d);",
        "('Qxzqz,b);",
    ] {
        errors.push((text.to_owned(), Phylogeny::parse(text).expect_err(text)));
    }
    for text in [
        "",
        "F1 Qxzqz 0 0",
        "F1 Qxzqz nobody mum 1 1\nF1 mum 0 0 2 1",
    ] {
        errors.push((text.to_owned(), Pedigree::parse(text).expect_err(text)));
    }
    for (residues, topology) in [
        ("", "o"),
        ("ACDEF", "x2-4i"),
        ("ACDEFGHIKL", "o2-Qxzqz"),
        ("ACDEFGHIKL", "o2-40i"),
    ] {
        errors.push((
            topology.to_owned(),
            Membrane::parse(residues, topology).expect_err(topology),
        ));
    }
    for (text, error) in &errors {
        let words = format!("{error} {error:?}");
        assert!(
            !words.contains(secret) && !error.code().is_empty(),
            "{words} for {text}"
        );
    }
    // The second line, and in it the third sign.
    match Phylogeny::parse("(a,\n b;c)") {
        Err(NotationError::Syntax { line, column }) => {
            assert!(line == 2 && (2..=4).contains(&column), "{line}:{column}")
        }
        other => panic!("{other:?}"),
    }
}

/// `BIO-001` and `BIO-002`: an alignment names the sequence and the place of a wrong letter.
#[test]
fn bio003_length_and_letters_are_checked() {
    let new = |molecule, rows: [&str; 2]| {
        Alignment::new(
            molecule,
            rows.iter()
                .enumerate()
                .map(|(n, row)| Sequence::new(format!("s{n}"), row))
                .collect(),
        )
    };
    assert_eq!(
        new(Molecule::Dna, ["ACGT", "ACG"]).err(),
        Some(NotationError::UnequalLength { index: 1 })
    );
    assert_eq!(
        new(Molecule::Dna, ["ACGT", "ACET"]).err(),
        Some(NotationError::UnknownResidue { index: 1, place: 2 })
    );
    assert!(matches!(
        new(Molecule::Protein, ["MKV", "M1V"]),
        Err(NotationError::UnknownResidue { index: 1, .. })
    ));
    assert!(new(Molecule::Rna, ["ACGU", "AC-U"]).is_ok());
    assert!(matches!(
        Alignment::new(Molecule::Dna, Vec::new()),
        Err(NotationError::Empty)
    ));
}

/// `BIO-003`, J1.2: numbers count from the start of each sequence and leave out gaps.
#[test]
fn bio003_numbers_leave_out_gaps() {
    let rows = vec![
        Sequence::new("a", "-MK--VL").starts_at(41),
        Sequence::new("b", "AMKAAVL"),
    ];
    let read = Alignment::new(Molecule::Protein, rows).unwrap();
    let numbers = |row: usize| {
        (0..7)
            .map(|column| read.number(row, column))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        numbers(0),
        [None, Some(41), Some(42), None, None, Some(43), Some(44)]
    );
    assert_eq!(numbers(1), (1..=7).map(Some).collect::<Vec<_>>());
    assert_eq!(
        (read.number(2, 0), read.number(0, 7), read.residue(0, 9)),
        (None, None, None)
    );
}

fn column(molecule: Molecule, letters: &str) -> Vec<(char, f32)> {
    let rows = letters
        .chars()
        .enumerate()
        .map(|(n, c)| Sequence::new(format!("s{n}"), format!("{c}A")))
        .collect();
    Alignment::new(molecule, rows).unwrap().columns()[0].bits(molecule)
}

fn height(bits: &[(char, f32)]) -> f32 {
    bits.iter().map(|(_, height)| height).sum()
}

/// `BIO-004`, J1.2: the height of a logo is the information of its column less the error of a small sample.
#[test]
fn bio004_a_logo_has_the_height_of_its_information() {
    // The error is (signs - 1) / (2 ln 2 · sequences).
    let error = |signs: f32, count: f32| (signs - 1.0) / (2.0 * std::f32::consts::LN_2 * count);
    let close = |got: f32, want: f32| assert!((got - want).abs() < 0.01, "{got}, not {want}");
    close(
        height(&column(Molecule::Dna, &"C".repeat(10))),
        2.0 - error(4.0, 10.0),
    );
    close(
        height(&column(Molecule::Rna, &"U".repeat(20))),
        2.0 - error(4.0, 20.0),
    );
    close(
        height(&column(Molecule::Protein, &"W".repeat(20))),
        20.0_f32.log2() - error(20.0, 20.0),
    );
    // Eight of C and two of G: 0.7219 bits are not known.
    let mixed = column(Molecule::Dna, "CCCCCCCCGG");
    close(height(&mixed), 2.0 - 0.7219 - error(4.0, 10.0));
    let of = |letter: char| mixed.iter().find(|(c, _)| *c == letter).unwrap().1;
    close(of('C') / of('G'), 4.0);
    let order: Vec<char> = mixed.iter().map(|(c, _)| *c).collect();
    assert_eq!(order.len(), 2);
    // All four alike say nothing, and a height is never below 0.
    close(height(&column(Molecule::Dna, "ACGTACGTACGT")), 0.0);
    close(height(&column(Molecule::Protein, "WWW")), 0.0);
    // Half of the column are gaps. The contract leaves open whether they count for the error.
    let gaps = height(&column(Molecule::Dna, "CCCCCCCCCC----------"));
    let wants = [
        (2.0 - error(4.0, 10.0)) / 2.0,
        (2.0 - error(4.0, 20.0)) / 2.0,
    ];
    assert!(
        wants.iter().any(|want| (gaps - want).abs() < 0.01),
        "{gaps}, not {wants:?}"
    );
}

/// `BIO-004`, `[alignment] column`: the most frequent letter and the consensus.
#[test]
fn bio004_a_column_has_a_most_frequent_letter() {
    let read = alignment(">a\nAA\n>b\nAC\n>c\nAG\n>d\nCT");
    let columns = read.columns();
    assert_eq!(columns[0].most(), Some(('A', 0.75)));
    assert_eq!(
        (columns[0].consensus(0.7), columns[0].consensus(0.8)),
        (Some('A'), None)
    );
    assert_eq!(columns[1].consensus(0.5), None);
}

/// `BIO-005`, J1.2: a motif is found across gaps, whatever its case, and letters that stand for several match each.
#[test]
fn bio005_a_motif_is_found_across_gaps() {
    let read = alignment(">a\nMK-VLAMKV\n>b\nMKAVLA--W");
    assert_eq!(read.find("kvl", 10), [(0, 1..5)]);
    assert_eq!(read.find("MK", 10), [(0, 0..2), (0, 6..8), (1, 0..2)]);
    assert_eq!(read.find("MK", 2).len(), 2, "no more than asked for");
    assert_eq!(read.find("MKXVL", 10), [(1, 0..5)]);
    assert!(read.find("WWW", 10).is_empty() && read.find("", 10).is_empty());
    assert_eq!(read.find("LAW", 10), [(1, 4..9)]);
    let gene = alignment(">a\nACGTACCT\n>b\nTTTTTTTT");
    // N is each one, R is A or G, Y is C or T, S is C or G, W is A or T, K is G or T, M is A or C.
    for (motif, places) in [
        ("ANG", &[0_usize][..]),
        ("YRC", &[3]),
        ("CSW", &[1, 5]),
        ("ACK", &[0]),
        ("MMC", &[4]),
    ] {
        let found: Vec<usize> = gene
            .find(motif, 10)
            .into_iter()
            .filter(|(row, _)| *row == 0)
            .map(|(_, at)| at.start)
            .collect();
        assert_eq!(found, places, "{motif}");
    }
}

/// `BIO-006`, J1.3: crossings have 3 to 60 residues, do not overlap, and the sides change with each.
#[test]
fn bio006_crossings_are_checked() {
    let residues = "L".repeat(200);
    let new = |stretches: &[(usize, usize)]| Membrane::new(&residues, stretches, Side::Inside);
    for good in [
        &[(10, 12)][..],
        &[(10, 69)],
        &[(1, 20), (21, 40)],
        &[(181, 200)],
    ] {
        assert!(new(good).is_ok(), "{good:?}");
    }
    for bad in [
        &[(10, 11)][..],
        &[(10, 70)],
        &[(1, 20), (20, 40)],
        &[(0, 20)],
        &[(190, 201)],
        &[(30, 10)],
    ] {
        assert!(
            matches!(new(bad), Err(NotationError::InvalidStretch { .. })),
            "{bad:?}: {:?}",
            new(bad)
        );
    }
    let protein = new(&[(20, 40), (60, 80), (100, 120)]).unwrap();
    assert_eq!(
        [1, 50, 90, 200].map(|n| protein.side(n)),
        [
            Some(Side::Inside),
            Some(Side::Outside),
            Some(Side::Inside),
            Some(Side::Outside)
        ]
    );
    assert_eq!(
        [19, 20, 40, 41, 100].map(|n| protein.stretch_of(n)),
        [None, Some(0), Some(0), None, Some(2)]
    );
}

/// `BIO-006`, `BIO-013`, J1.3: no bead lies on another one, and the helices stand in the membrane.
#[test]
fn bio013_beads_do_not_lie_on_each_other() {
    let protein = protein();
    let places = protein.places();
    let beads = places.beads();
    assert_eq!(
        beads.iter().map(|b| b.number).collect::<Vec<_>>(),
        (1..=100).collect::<Vec<_>>()
    );
    let apart = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let next = beads
        .windows(2)
        .map(|b| apart(b[0].at, b[1].at))
        .fold(f32::MAX, f32::min);
    assert!(next > 0.0);
    for (at, one) in beads.iter().enumerate() {
        for other in &beads[at + 1..] {
            assert!(apart(one.at, other.at) > 0.9 * next, "{one:?} {other:?}");
        }
        let [width, height] = places.size();
        assert!(one.at[0] >= 0.0 && one.at[0] <= width && one.at[1] >= 0.0 && one.at[1] <= height);
    }
    assert_eq!(places.helices().len(), 2);
    let [top, low] = places.membrane();
    assert!(top < low);
    for bead in beads {
        let inside = bead.at[1] >= top - 0.01 && bead.at[1] <= low + 0.01;
        assert_eq!(
            inside,
            protein.stretch_of(bead.number).is_some(),
            "{bead:?} {top} {low}"
        );
    }
    // The chain begins outside, so its ends lie on one side and its middle on the other one.
    assert!(
        (beads[0].at[1] < top) == (beads[99].at[1] < top)
            && (beads[0].at[1] < top) != (beads[40].at[1] < top)
    );
}

/// `BIO-013`: in the wheel each residue follows the one before at 100 degrees.
#[test]
fn bio013_a_wheel_turns_by_100_degrees() {
    let protein = protein();
    let wheel = protein.wheel(0).unwrap();
    assert_eq!(
        wheel.places().iter().map(|p| p.number).collect::<Vec<_>>(),
        (11..=30).collect::<Vec<_>>()
    );
    let angle = |at: [f32; 2]| at[1].atan2(at[0]).to_degrees();
    for two in wheel.places().windows(2) {
        let turn = (angle(two[1].at) - angle(two[0].at)).rem_euclid(360.0);
        assert!(
            (turn - 100.0).abs() < 0.5 || (turn - 260.0).abs() < 0.5,
            "{turn}"
        );
    }
    assert!(protein.wheel(2).is_none());
    // Water on one side only: the arrow points to L and away from K.
    let sides: String = (0..18)
        .map(|n| {
            if (n * 100 % 360_i32 - 180).abs() > 90 {
                'L'
            } else {
                'K'
            }
        })
        .collect();
    let uneven = Membrane::new(&sides, &[(1, 18)], Side::Outside)
        .unwrap()
        .wheel(0)
        .unwrap();
    let even = Membrane::new(&"L".repeat(18), &[(1, 18)], Side::Outside)
        .unwrap()
        .wheel(0)
        .unwrap();
    let long = |[x, y]: [f32; 2]| x.hypot(y);
    assert!(
        long(uneven.moment()) > long(even.moment()) + 0.1,
        "{:?} {:?}",
        uneven.moment(),
        even.moment()
    );
    let dot = |number: usize| {
        let place = uneven.places().iter().find(|p| p.number == number).unwrap();
        place.at[0] * uneven.moment()[0] + place.at[1] * uneven.moment()[1]
    };
    // The first one is L. The tenth stands at 180 degrees and is K.
    assert!(sides.starts_with('L') && sides.as_bytes()[9] == b'K' && dot(1) > 0.0 && dot(10) < 0.0);
}

/// `BIO-007`: names, lengths and supports are kept, and are written as Newick again.
#[test]
fn bio007_a_tree_is_written_again() {
    for text in [
        TREE,
        "(a,b,(c,d));",
        "('it''s (one)':0.25,b:1)'the root':0;",
        "(,(,));",
    ] {
        let (one, other) = (phylogeny(text), phylogeny(&phylogeny(text).to_newick()));
        let all = |tree: &Phylogeny| {
            let taxa = tree.taxa().iter();
            taxa.map(|t| {
                (
                    t.name().to_owned(),
                    t.length(),
                    t.support(),
                    t.parent(),
                    t.children().to_vec(),
                )
            })
            .collect::<Vec<_>>()
        };
        assert_eq!(all(&one), all(&other), "{text} became {}", one.to_newick());
    }
    let tree = phylogeny(TREE);
    let at = |name: &str| tree.taxa().iter().position(|t| t.name() == name).unwrap();
    assert_eq!(
        (
            tree.taxa()[at("B")].length(),
            tree.taxa()[at("C c")].length()
        ),
        (Some(2.0), Some(3.0))
    );
    let above = tree.taxa()[at("A")].parent().unwrap();
    assert_eq!(
        (tree.taxa()[above].support(), tree.taxa()[above].length()),
        (Some(90.0), Some(0.5))
    );
    assert_eq!(tree.taxa()[0].parent(), None);
    assert!(
        tree.taxa()
            .iter()
            .enumerate()
            .skip(1)
            .all(|(n, t)| t.parent().unwrap() < n),
        "the root comes first"
    );
    assert_eq!(
        (tree.tips(0), tree.tips(above), tree.has_lengths()),
        (5, 2, true)
    );
    let below = tree.below(above);
    assert!(
        below.contains(&at("A")) && below.contains(&at("B")) && !below.contains(&at("E")),
        "{below:?}"
    );
    assert!((tree.distances()[at("B")] - 2.5).abs() < 1e-9);
    assert!(
        phylogeny("('it''s (one)',b);")
            .taxa()
            .iter()
            .any(|t| t.name() == "it's (one)")
    );
}

/// `BIO-008`: what cannot be a family is refused.
#[test]
fn bio008_impossible_families_are_refused() {
    let persons = |names: &[&str]| {
        names
            .iter()
            .map(|n| Person::new(*n, Sex::Unknown))
            .collect::<Vec<_>>()
    };
    let new = |names: &[&str], unions: Vec<Union>| {
        Pedigree::new(persons(names), unions, Vec::new()).err()
    };
    assert!(matches!(
        new(&["a", "b", "a"], vec![]),
        Some(NotationError::Duplicate { index: 2 })
    ));
    assert!(matches!(
        new(&["a", "b"], vec![Union::new("a", "x")]),
        Some(NotationError::Unknown { .. })
    ));
    assert!(matches!(
        new(&["a", "b"], vec![Union::new("a", "b").children(["x"])]),
        Some(NotationError::Unknown { .. })
    ));
    let two = vec![
        Union::new("a", "b").children(["e"]),
        Union::new("c", "d").children(["e"]),
    ];
    assert!(new(&["a", "b", "c", "d", "e"], two).is_some());
    let circle = vec![
        Union::new("a", "b").children(["c"]),
        Union::new("c", "d").children(["a"]),
    ];
    assert!(matches!(
        new(&["a", "b", "c", "d"], circle),
        Some(NotationError::Cycle { .. })
    ));
    assert!(new(&["a", "b"], vec![Union::new("a", "b").children(["a"])]).is_some());
    let twins = Pedigree::new(
        persons(&["a", "b"]),
        vec![],
        vec![Twins::new(["a", "x"], false)],
    );
    assert!(matches!(twins, Err(NotationError::Unknown { .. })));
    let family = family();
    assert_eq!(family.ancestors(4).len(), 4);
}

/// `BIO-011`: a shade tells how alike a column is, or what the residue is.
#[test]
fn bio011_a_shade_tells_how_alike_a_column_is() {
    let rows = ["DLD", "DLE", "DLD", "DKE", "DKW"];
    let rows = rows
        .iter()
        .enumerate()
        .map(|(n, row)| Sequence::new(format!("s{n}"), row))
        .collect();
    let read = Alignment::new(Molecule::Protein, rows).unwrap();
    let shade = |row, column, by| read.shade(row, column, by, 0.6);
    assert_eq!(Shading::ALL.len(), 4);
    assert_eq!(shade(0, 0, Shading::Identity), Shade::Invariant);
    assert_eq!(
        shade(0, 1, Shading::Identity),
        Shade::Conserved,
        "three of five"
    );
    assert_eq!(shade(4, 1, Shading::Identity), Shade::Plain);
    // Aspartic and glutamic acid are both acids: four of five.
    assert_eq!(shade(1, 2, Shading::Similarity), Shade::Similar);
    assert_eq!(shade(4, 2, Shading::Similarity), Shade::Plain);
    assert!(
        matches!(shade(0, 0, Shading::Chemistry), Shade::Class(class) if Some(class) == read.class(0, 0))
    );
    assert_eq!(shade(0, 0, Shading::None), Shade::Plain);
}

/// `BIO-014`, J1.3: branches are as long as their lengths, or one step for each split.
#[test]
fn bio014_branches_show_lengths_or_splits() {
    let tree = phylogeny(TREE);
    let at = |name: &str| tree.taxa().iter().position(|t| t.name() == name).unwrap();
    let none = vec![false; tree.taxa().len()];
    let lengths = tree.places(Branches::Lengths, &none);
    let x = |name: &str| f64::from(lengths.at(at(name)).unwrap()[0] - lengths.at(0).unwrap()[0]);
    // A 1.5, B 2.5, C 4.5, D 2.5 and E 4 from the root.
    assert!(
        (x("B") / x("A") - 2.5 / 1.5).abs() < 0.01 && (x("E") / x("C c") - 4.0 / 4.5).abs() < 0.01
    );
    let splits = tree.places(Branches::Splits, &none);
    assert!(
        splits.span().is_none() && lengths.span().is_some_and(|span| (span - 4.5).abs() < 1e-6)
    );
    for places in [&lengths, &splits] {
        let tips = ["A", "B", "C c", "E"].map(|name| places.at(at(name)).unwrap()[1]);
        assert!(
            tips.windows(2).all(|t| (t[0] - t[1]).abs() > 0.0),
            "each tip has a row: {tips:?}"
        );
    }
    // A closed branch takes one row, and what is in it has no place.
    let inner = tree.taxa()[at("A")].parent().unwrap();
    let mut folded = none;
    folded[inner] = true;
    let places = tree.places(Branches::Splits, &folded);
    assert!(
        places.at(inner).is_some() && places.at(at("A")).is_none() && places.at(at("E")).is_some()
    );
    assert_eq!(places.rows().len() + 1, splits.rows().len());
}

/// `BIO-016`, J1.3: each generation has a row, and no person stands on another one.
#[test]
fn bio016_each_generation_has_a_row() {
    let family = family();
    let places = family.places();
    assert_eq!(
        places.rows().iter().map(Vec::len).collect::<Vec<_>>(),
        [2, 2, 3]
    );
    let at = |person: usize| places.at(person).unwrap();
    assert_eq!(
        (at(0).0, at(2).0, at(3).0, at(4).0),
        (0, 1, 1, 2),
        "a husband stands beside his wife"
    );
    for row in places.rows() {
        for two in row.windows(2) {
            assert!(at(two[1]).1 - at(two[0]).1 > 0.5, "{two:?}");
        }
    }
    assert!(row_numbers(
        &places.rows()[2]
            .iter()
            .map(|p| places.number(*p).unwrap())
            .collect::<Vec<_>>()
    ));
    assert!((0..7).all(|p| at(p).1 <= places.width()));
    let couple = family.couples().next().unwrap();
    assert!(!couple.2 && couple.1 == [2]);
    assert_eq!(
        family
            .twins()
            .map(|(who, same)| (who.to_vec(), same))
            .collect::<Vec<_>>(),
        [(vec![5, 6], true)]
    );
}

/// The persons of a row count from 1, from the left to the right.
fn row_numbers(all: &[usize]) -> bool {
    all.iter().enumerate().all(|(n, number)| *number == n + 1)
}

// --- Limits ---

fn is_limit<T>(result: Result<T, NotationError>) -> bool {
    matches!(result, Err(NotationError::LimitExceeded { .. }))
}

/// `BIO-002`, `[limits]`: alignments up to each limit are read, one more is refused.
#[test]
fn bio002_alignments_have_limits() {
    let rows = |count: usize, width: usize| {
        let residues = "A".repeat(width);
        (0..count)
            .map(|n| Sequence::new(format!("s{n}"), &residues))
            .collect::<Vec<_>>()
    };
    let new = |count, width| Alignment::new(Molecule::Protein, rows(count, width));
    assert!(new(2_000, 4).is_ok() && is_limit(new(2_001, 4)));
    assert!(new(1, 100_000).is_ok() && is_limit(new(1, 100_001)));
    // 40 × 100,000 are four million places.
    assert!(new(40, 100_000).is_ok() && is_limit(new(41, 100_000)));
    let long = |bytes: usize| format!(">a\nACGT{}", "\n".repeat(bytes - 7));
    assert_eq!(long(8_388_608).len(), 8_388_608);
    assert!(Alignment::parse(&long(8_388_608)).is_ok());
    assert!(is_limit(Alignment::parse(&long(8_388_609))));
    assert!(is_limit(Phylogeny::parse(&format!(
        "(a,b);{}",
        " ".repeat(8_388_609)
    ))));
    assert!(is_limit(Pedigree::parse(&"\n".repeat(8_388_609))));
}

/// `BIO-002`, `[limits]`: proteins and families up to each limit are taken, one more is refused.
#[test]
fn bio002_proteins_and_families_have_limits() {
    let new = |residues: usize, stretches: &[(usize, usize)]| {
        Membrane::new(&"L".repeat(residues), stretches, Side::Inside)
    };
    assert!(new(3_000, &[]).is_ok() && is_limit(new(3_001, &[])));
    let many = |count: usize| {
        (0..count)
            .map(|n| (n * 10 + 1, n * 10 + 5))
            .collect::<Vec<_>>()
    };
    assert!(new(3_000, &many(60)).is_ok() && is_limit(new(3_000, &many(61))));
    let persons = |count: usize| {
        (0..count)
            .map(|n| Person::new(format!("p{n}"), Sex::Male))
            .collect::<Vec<_>>()
    };
    assert!(Pedigree::new(persons(500), vec![], vec![]).is_ok());
    assert!(is_limit(Pedigree::new(persons(501), vec![], vec![])));
    // Each two of the first 40 are a couple: 780 pairs, of which 500 are taken.
    let unions = |count: usize| {
        let pairs = (0..40).flat_map(|a| (a + 1..40).map(move |b| (a, b)));
        pairs
            .take(count)
            .map(|(a, b)| Union::new(format!("p{a}"), format!("p{b}")))
            .collect::<Vec<_>>()
    };
    assert!(Pedigree::new(persons(40), unions(500), vec![]).is_ok());
    assert!(is_limit(Pedigree::new(persons(40), unions(501), vec![])));
}

/// A tree in which each ancestor hangs on the one before: `2 · depth + 1` nodes.
pub fn comb(depth: usize) -> String {
    format!("{}x{};", "(t,".repeat(depth), ")".repeat(depth))
}

/// `BIO-002`, `[limits]`: trees up to each limit are read, however deep they are.
#[test]
fn bio002_trees_have_limits() {
    assert_eq!(phylogeny(&comb(5_000)).taxa().len(), 10_001);
    let flat = |tips: usize| format!("({}a);", "a,".repeat(tips - 1));
    assert_eq!(phylogeny(&flat(19_999)).taxa().len(), 20_000);
    assert!(is_limit(Phylogeny::parse(&flat(20_000))));
    assert!(is_limit(Phylogeny::parse(&comb(1_000_000))));
    let deep = phylogeny(&comb(5_000));
    assert_eq!((deep.tips(0), deep.distances().len()), (5_001, 10_001));
    assert_eq!(phylogeny(&deep.to_newick()).taxa().len(), 10_001);
    let _ = (
        deep.ladderized(),
        deep.places(Branches::Splits, &vec![false; 10_001]),
    );
    assert!(Phylogeny::parse("(a:1000000000000,b:1);").is_ok());
    assert!(Phylogeny::parse("(a:1000000000001,b:1);").is_err());
}

/// `BIO-040`: a name is cut after 200 letters.
#[test]
fn bio040_a_name_is_cut() {
    let long = "ä".repeat(100_000);
    let count = |name: &str| name.chars().count();
    // The sign for what is left out may come on top.
    assert!((200..=201).contains(&count(Sequence::new(&long, "A").name())));
    assert!((200..=201).contains(&count(Person::new("a", Sex::Male).named(&long).name())));
    let tree = phylogeny(&format!("('{long}',b);"));
    assert!(tree.taxa().iter().all(|t| count(t.name()) <= 201));
    assert_eq!(count(Sequence::new("ä".repeat(200), "A").name()), 200);
}
