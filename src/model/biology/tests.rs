//! Tests of the notations of biology.

use super::{
    Affection, Alignment, Branches, Membrane, Molecule, NotationError, Pedigree, Person, Phylogeny,
    Sequence, Sex, Shade, Shading, Side, Twins, Union,
};

fn globins() -> Alignment {
    let text =
        ">human\nVLSPADKT-NVK\n>horse\nVLSAADKTNNVK\n>frog\nLLSADDKKHI-K\n>carp\nSLSDKDKAAVRK\n";
    Alignment::parse(text).unwrap()
}

#[test]
fn bio001_reads_fasta_and_clustal_alike() {
    let fasta = Alignment::parse(">a first one\nACGU\nAC-U\n\n>b\nACGUACGU\n").unwrap();
    let clustal =
        Alignment::parse("CLUSTAL O(1.2.4)\n\na  ACGU 4\nb  ACGU 4\n   ****\n\na  AC.U\nb  ACGU\n")
            .unwrap();
    assert_eq!(fasta, clustal);
    assert_eq!(fasta.molecule(), Molecule::Rna);
    assert_eq!(fasta.text(0, 0..99), "ACGUAC-U");
    assert_eq!(globins().molecule(), Molecule::Protein);
}

#[test]
fn bio003_refuses_what_is_no_alignment() {
    let code = |text: &str| Alignment::parse(text).unwrap_err();
    assert_eq!(code(""), NotationError::Empty);
    assert_eq!(code(">a\n"), NotationError::Empty);
    assert_eq!(code("hello"), NotationError::Syntax { line: 1, column: 1 });
    assert_eq!(code(">\nAC"), NotationError::Syntax { line: 1, column: 2 });
    assert_eq!(
        code(">a\nACG\n>b\nAC"),
        NotationError::UnequalLength { index: 1 }
    );
    assert_eq!(
        code(">a\nACG\n>a\nACG"),
        NotationError::Duplicate { index: 1 }
    );
    let odd = NotationError::UnknownResidue { index: 0, place: 3 };
    assert_eq!(code(">a\nAC5G"), odd);
    let wide = vec![Sequence::new("a", "A".repeat(100_001))];
    let error = Alignment::new(Molecule::Dna, wide).unwrap_err();
    assert_eq!(error, NotationError::LimitExceeded { limit: "columns" });
}

#[test]
fn bio011_shades_what_agrees() {
    let all = globins();
    let shade = |row, column, by| all.shade(row, column, by, 0.5);
    assert_eq!(shade(0, 1, Shading::Identity), Shade::Invariant);
    assert_eq!(shade(0, 0, Shading::Identity), Shade::Conserved);
    assert_eq!(shade(2, 0, Shading::Identity), Shade::Plain);
    assert_eq!(shade(2, 0, Shading::Similarity), Shade::Similar);
    assert_eq!(shade(3, 0, Shading::Similarity), Shade::Plain);
    assert_eq!(shade(0, 8, Shading::Identity), Shade::Plain, "a gap");
    assert_eq!(shade(0, 1, Shading::None), Shade::Plain);
    assert!(matches!(shade(3, 0, Shading::Chemistry), Shade::Class(_)));
    let alone = Alignment::parse(">a\nMKV").unwrap();
    assert_eq!(alone.shade(0, 0, Shading::Identity, 0.5), Shade::Plain);
}

#[test]
fn bio003_numbers_residues_without_their_gaps() {
    let rows = vec![Sequence::new("a", "--AC-G").starts_at(10)];
    let all = Alignment::new(Molecule::Dna, rows).unwrap();
    let numbers: Vec<_> = (0..6).map(|c| all.number(0, c)).collect();
    assert_eq!(
        numbers,
        [None, None, Some(10), Some(11), Some(11), Some(12)]
    );
    assert_eq!(all.residue(0, 4), None);
}

#[test]
fn bio004_a_logo_is_as_high_as_its_column_says() {
    let same: String = (0..200)
        .map(|n| format!(">{n}\nA{}\n", ["A", "C", "G", "T"][n % 4]))
        .collect();
    let all = Alignment::parse(&same).unwrap();
    let sum = |c: usize| {
        all.columns()[c]
            .bits(Molecule::Dna)
            .iter()
            .map(|b| b.1)
            .sum::<f32>()
    };
    assert!((sum(0) - 2.0).abs() < 0.02, "{}", sum(0));
    assert!(sum(1).abs() < 0.02, "{}", sum(1));
    // The most frequent one stands on top.
    let two = Alignment::parse(">a\nA\n>b\nA\n>c\nA\n>d\nA\n>e\nA\n>f\nC").unwrap();
    let bits = two.columns()[0].bits(Molecule::Dna);
    assert_eq!(bits.iter().map(|b| b.0).collect::<String>(), "CA");
}

#[test]
fn bio005_finds_a_motif_over_gaps_and_by_open_letters() {
    let all = Alignment::parse(">a\nGAT-TACA\n>b\nGACCTACA").unwrap();
    assert_eq!(all.find("tta", 9), [(0, 2..6)]);
    assert_eq!(all.find("GAY", 9), [(0, 0..3), (1, 0..3)]);
    assert_eq!(all.find("TACA", 1).len(), 1);
    assert!(all.find("", 9).is_empty());
    assert!(all.find("Q!", 9).is_empty());
    assert_eq!(globins().find("LSX", 9).len(), 4);
}

fn opsin() -> Membrane {
    let residues = "MNGTEGPNFYVPFSNKTGVVRSPFEAPQYYLAEPWQFSMLAAYMFLLIMLGFPINFLTLYVTVQHKKLRTPLNYILLNLAVADLFMVFGGFTTTLYTSLHGYFVFGPTGCNLEGFFATLGGEIALWSLVVLAIERYVVVCKPMSNFRFGENHAIMGVAFTWVMALACAAPPLVGWSRYIPEGMQCSCGIDYYTPHEETNNESFVIYMFVVHFIIPLIVIFFCYGQLVFTVKEAAAQQQESATTQKAEKEVTRMVIIMVIAFLICWLPYAGVAFYIFTHQGSDFGPIFMTIPAFFAKTSAVYNPVIYIMMNKQFRNCMVTTLCCGKNPLGDDEASTTVSKTETSQVAPA";
    Membrane::parse(
        residues,
        "o37-61i74-96o111-133i153-173o203-224i253-274o285-306i",
    )
    .unwrap()
}

#[test]
fn bio006_knows_the_side_of_each_residue() {
    let protein = opsin();
    assert_eq!(protein.len(), 348);
    assert_eq!(protein.side(1), Some(Side::Outside));
    assert_eq!(protein.side(40), None);
    assert_eq!(protein.side(65), Some(Side::Inside));
    assert_eq!(protein.side(348), Some(Side::Inside));
    assert_eq!((protein.side(0), protein.side(349)), (None, None));
    assert_eq!(protein.stretch_of(305), Some(6));
}

#[test]
fn bio006_refuses_crossings_that_do_not_fit() {
    let read = |topology: &str| Membrane::parse(&"A".repeat(60), topology).unwrap_err();
    assert_eq!(read(""), NotationError::Syntax { line: 1, column: 1 });
    assert_eq!(read("o5-20o"), NotationError::Syntax { line: 1, column: 6 });
    assert_eq!(read("o5x"), NotationError::Syntax { line: 1, column: 3 });
    assert_eq!(
        read("o5-20i15-30o"),
        NotationError::InvalidStretch { index: 1 }
    );
    assert_eq!(
        read("o5-20i21-30o"),
        NotationError::InvalidStretch { index: 1 }
    );
    assert_eq!(read("o50-70i"), NotationError::InvalidStretch { index: 0 });
    assert_eq!(read("o0-20i"), NotationError::InvalidStretch { index: 0 });
    assert_eq!(read("o5-6i"), NotationError::InvalidStretch { index: 0 });
    let gap = Membrane::new("AC-D", &[], Side::Inside).unwrap_err();
    assert_eq!(gap, NotationError::UnknownResidue { index: 0, place: 3 });
}

/// No two beads cover each other, and all lie inside.
fn tidy(protein: &Membrane) {
    let places = protein.places();
    let [width, height] = places.size();
    assert_eq!(places.beads().len(), protein.len());
    for (n, bead) in places.beads().iter().enumerate() {
        let [x, y] = bead.at;
        assert!(
            x >= 0.5 && x <= width - 0.5 && y >= 0.5 && y <= height - 0.5,
            "{bead:?}"
        );
        for other in &places.beads()[..n] {
            let far = (other.at[0] - x).hypot(other.at[1] - y);
            assert!(far > 0.8, "{bead:?} {other:?} {far}");
        }
        let [top, bottom] = places.membrane();
        match protein.side(n + 1) {
            Some(Side::Outside) => assert!(y < top, "{bead:?}"),
            Some(Side::Inside) => assert!(y > bottom, "{bead:?}"),
            None => {}
        }
    }
}

#[test]
fn bio013_beads_never_cover_each_other() {
    tidy(&opsin());
    for (count, topology) in [
        (1, "o"),
        (400, "i"),
        (30, "i3-20o"),
        (60, "o1-20i22-42o"),
        (60, "o2-20i24-42o45-60i"),
        (300, "i10-30o150-170i"),
        (900, "o200-220i600-650o"),
    ] {
        tidy(&Membrane::parse(&"A".repeat(count), topology).unwrap());
    }
    // Loops of every length up to one that needs several bends.
    for gap in 1..70 {
        let next = 25 + gap;
        let topology = format!("o5-24i{next}-{}o", next + 20);
        tidy(&Membrane::parse(&"A".repeat(next + 25), &topology).unwrap());
    }
}

#[test]
fn bio013_a_wheel_points_to_the_side_that_avoids_water() {
    // Every residue at the top side avoids water, the others do not.
    let half: String = (0..18)
        .map(|n| {
            if (n * 100 % 360 + 90) % 360 < 180 {
                'L'
            } else {
                'K'
            }
        })
        .collect();
    let protein = Membrane::new(&half, &[(1, 18)], Side::Outside).unwrap();
    let wheel = protein.wheel(0).unwrap();
    let [x, y] = wheel.moment();
    assert!(y < -0.5 && x.abs() < 0.3, "{x} {y}");
    assert_eq!(wheel.places()[0].at[0].round(), 0.0);
    assert!(wheel.places()[0].at[1] < 0.0, "the first stands on top");
    for (n, a) in wheel.places().iter().enumerate() {
        for b in &wheel.places()[..n] {
            assert!((a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]) > 1.0);
        }
    }
    assert!(protein.wheel(1).is_none());
}

#[test]
fn bio001_reads_names_lengths_supports_and_comments() {
    let text = "((A_a:0.1,'it''s [x]':2e-1)95[&&NHX:S=x]:0.3,\n (C,D)clade:1)root;";
    let tree = Phylogeny::parse(text).unwrap();
    let names: Vec<&str> = tree.taxa().iter().map(super::Taxon::name).collect();
    assert_eq!(names, ["root", "", "A a", "it's [x]", "clade", "C", "D"]);
    assert_eq!(tree.taxa()[1].support(), Some(95.0));
    assert_eq!(tree.taxa()[3].length(), Some(0.2));
    assert_eq!(tree.taxa()[4].children(), [5, 6]);
    let written = tree.to_newick();
    assert_eq!(
        written,
        "(('A a':0.1,'it''s [x]':0.2)95:0.3,(C,D)clade:1)root;"
    );
    assert_eq!(Phylogeny::parse(&written).unwrap(), tree);
    assert_eq!(Phylogeny::parse("A").unwrap().tips(0), 1);
}

#[test]
fn bio001_says_where_a_tree_is_wrong() {
    let at = |text: &str| match Phylogeny::parse(text).unwrap_err() {
        NotationError::Syntax { line, column } => (line, column),
        other => panic!("{other}"),
    };
    assert_eq!(at("(A,B"), (1, 5));
    assert_eq!(at("(A,B));"), (1, 6));
    assert_eq!(at("(A,\nB:x);"), (2, 3));
    assert_eq!(at("(A,B);C"), (1, 7));
    assert_eq!(at("(A,'B);"), (1, 4));
    assert_eq!(at("(A[B);"), (1, 3));
    assert_eq!(at("(A:NaN);"), (1, 4));
    assert_eq!(Phylogeny::parse(" ").unwrap_err(), NotationError::Empty);
}

#[test]
fn bio002_deep_and_large_trees_need_no_deep_calls() {
    let deep = format!("{}A{}", "(".repeat(19_000), ")".repeat(19_000));
    let tree = Phylogeny::parse(&deep).unwrap();
    let places = tree.places(Branches::Splits, &[]);
    assert_eq!(places.rows().len(), 1);
    assert_eq!(
        Phylogeny::parse(&tree.ladderized().to_newick()).unwrap(),
        tree
    );
    let more = format!("({})", "A,".repeat(20_000));
    let error = Phylogeny::parse(&more).unwrap_err();
    assert_eq!(error, NotationError::LimitExceeded { limit: "taxa" });
}

#[test]
fn bio014_places_follow_the_lengths_or_the_splits() {
    let tree = Phylogeny::parse("((A:1,B:3):1,C:2);").unwrap();
    let by = tree.places(Branches::Lengths, &[]);
    assert_eq!(by.rows(), [2, 3, 4]);
    assert_eq!(by.span(), Some(4.0));
    assert_eq!(by.at(0), Some([0.0, 1.25]));
    assert_eq!(by.at(1), Some([0.25, 0.5]));
    assert_eq!(by.at(3), Some([1.0, 1.0]));
    let by = tree.places(Branches::Splits, &[]);
    assert_eq!((by.at(1), by.at(4)), (Some([0.5, 0.5]), Some([1.0, 2.0])));
    let folded = tree.places(Branches::Lengths, &[false, true]);
    assert_eq!(folded.rows(), [1, 4]);
    assert_eq!((folded.at(2), folded.span()), (None, Some(2.0)));
    let none = Phylogeny::parse("(A,B);").unwrap();
    assert_eq!(none.places(Branches::Lengths, &[]).span(), None);
    assert!(!none.has_lengths());
}

#[test]
fn bio014_the_stair_has_the_small_branches_first() {
    let tree = Phylogeny::parse("(((A,B),C),D);").unwrap().ladderized();
    assert_eq!(tree.to_newick(), "(D,(C,(A,B)));");
}

fn family(persons: &[(&str, Sex)], unions: Vec<Union>) -> Pedigree {
    let persons = persons.iter().map(|(id, sex)| Person::new(*id, *sex));
    Pedigree::new(persons.collect(), unions, Vec::new()).unwrap()
}

/// Neighbours keep their distance and children stand below their parents.
fn arranged(family: &Pedigree) {
    let places = family.places();
    let shown: usize = places.rows().iter().map(Vec::len).sum();
    assert_eq!(shown, family.persons().len(), "everybody stands once");
    for row in places.rows() {
        for pair in row.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|p| places.at(p).unwrap().1);
            assert!(b - a > 0.99, "{pair:?} {a} {b}");
        }
    }
    for ([one, other], children, _) in family.couples() {
        let above = places.at(one).unwrap().0.max(places.at(other).unwrap().0);
        for child in children {
            assert!(places.at(*child).unwrap().0 > above);
        }
    }
}

#[test]
fn bio001_reads_a_file_of_families() {
    let text = "# family\nF1 1 0 0 1 1\nF1 2 0 0 2 2\nF1 3 1 2 2 2\nF1 4 1 2 0 0\n";
    let family = Pedigree::parse(text).unwrap();
    assert_eq!(family.persons()[2].sex(), Sex::Female);
    assert_eq!(family.persons()[3].condition(), Affection::Unknown);
    assert_eq!(family.couples().next().unwrap().1, [2, 3]);
    arranged(&family);
    let two = Pedigree::parse("A 1 0 0 1 1\nB 1 0 0 1 1").unwrap();
    assert_eq!(two.persons()[1].id(), "B:1");
    let short = Pedigree::parse("A 1 0 0").unwrap_err();
    assert_eq!(short, NotationError::Syntax { line: 1, column: 8 });
    assert!(Pedigree::parse("A 1 2 0 1 1").is_err());
    let stranger = Pedigree::parse("A 1 2 3 1 1").unwrap_err();
    assert_eq!(stranger, NotationError::Unknown { index: 0 });
}

#[test]
fn bio008_nobody_is_their_own_ancestor() {
    let persons = ["a", "b", "c", "d"].map(|id| Person::new(id, Sex::Unknown));
    let unions = vec![
        Union::new("a", "b").children(["c"]),
        Union::new("c", "d").children(["a"]),
    ];
    let error = Pedigree::new(persons.to_vec(), unions, Vec::new()).unwrap_err();
    assert_eq!(error.code(), "cycle");
    let twice = vec![
        Union::new("a", "b").children(["c"]),
        Union::new("a", "d").children(["c"]),
    ];
    assert!(Pedigree::new(persons.to_vec(), twice, Vec::new()).is_err());
    let twins = vec![Twins::new(["a", "b"], true)];
    assert!(Pedigree::new(persons.to_vec(), Vec::new(), twins).is_err());
}

#[test]
fn bio016_couples_stand_side_by_side_above_their_children() {
    use Sex::{Female, Male};
    // Two families whose children marry, and a marriage of cousins.
    let family = family(
        &[
            ("a", Male),
            ("b", Female),
            ("c", Male),
            ("d", Female),
            ("e", Female),
            ("f", Male),
            ("g", Female),
            ("h", Male),
            ("i", Female),
            ("j", Male),
            ("k", Female),
            ("l", Male),
        ],
        vec![
            Union::new("a", "b").children(["e", "f", "h"]),
            Union::new("c", "d").children(["g", "i"]),
            Union::new("f", "g").children(["j"]),
            Union::new("h", "i").children(["k"]),
            Union::new("j", "k").children(["l"]),
        ],
    );
    arranged(&family);
    let related: Vec<bool> = family.couples().map(|c| c.2).collect();
    assert_eq!(related, [false, false, false, false, true]);
    let places = family.places();
    let beside = |a: usize, b: usize| {
        let row = &places.rows()[places.at(a).unwrap().0];
        let at = |p: usize| row.iter().position(|q| *q == p).unwrap();
        at(a).abs_diff(at(b)) == 1
    };
    for ([one, other], _, _) in family.couples() {
        assert!(beside(one, other), "{one} {other} {:?}", places.rows());
    }
    let middle = f32::midpoint(places.at(9).unwrap().1, places.at(10).unwrap().1);
    assert!((middle - places.at(11).unwrap().1).abs() < 0.05);
}

#[test]
fn bio016_partners_of_different_ages_and_many_partners_have_a_place() {
    use Sex::{Female, Male};
    // An uncle and his niece; a man with three partners.
    let family = family(
        &[
            ("a", Male),
            ("b", Female),
            ("c", Male),
            ("d", Female),
            ("e", Female),
            ("f", Male),
            ("g", Female),
            ("h", Female),
            ("i", Male),
            ("j", Male),
            ("k", Female),
        ],
        vec![
            Union::new("a", "b").children(["c", "d"]),
            Union::new("f", "d").children(["e"]),
            Union::new("c", "e").children(["i"]),
            Union::new("i", "g").children(["j"]),
            Union::new("i", "h").children(["k"]),
        ],
    );
    arranged(&family);
    assert_eq!(
        family.places().at(2).unwrap().0,
        family.places().at(4).unwrap().0
    );
    // A mother and her son: they cannot stand in one row.
    let odd = self::family(
        &[("a", Male), ("b", Female), ("c", Male), ("d", Male)],
        vec![
            Union::new("a", "b").children(["c"]),
            Union::new("c", "b").children(["d"]),
        ],
    );
    assert_eq!(odd.places().rows().len(), 3);
}

#[test]
fn bio016_lines_of_children_do_not_lie_on_each_other() {
    use Sex::{Female, Male};
    // One man with children of two partners: their lines share the room below the row.
    let family = family(
        &[
            ("a", Male),
            ("b", Female),
            ("c", Female),
            ("d", Male),
            ("e", Male),
            ("f", Male),
            ("g", Male),
        ],
        vec![
            Union::new("a", "b").children(["d", "e"]),
            Union::new("a", "c").children(["f", "g"]),
        ],
    );
    let places = family.places();
    let row = &places.rows()[0];
    assert_eq!(row[1], 0, "he stands between them: {row:?}");
    let lines: Vec<(f32, f32, usize)> = family
        .couples()
        .enumerate()
        .map(|(n, ([one, other], children, _))| {
            let mut all: Vec<f32> = children.iter().map(|c| places.at(*c).unwrap().1).collect();
            all.push(f32::midpoint(
                places.at(one).unwrap().1,
                places.at(other).unwrap().1,
            ));
            let low = all.iter().copied().fold(f32::INFINITY, f32::min);
            (low, all.iter().copied().fold(0.0, f32::max), places.lane(n))
        })
        .collect();
    assert!(lines[0].2 != lines[1].2 || lines[0].1 < lines[1].0 || lines[1].1 < lines[0].0);
}
