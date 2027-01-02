//! `drag-parts@v1`: what a drag does to the text of a drawing.

use std::collections::BTreeMap;
use std::ops::Range;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Circuit, CommutativeDiagram, FeynmanDiagram, Figure, GridPoint, Logic, Mark, Mindmap, PetriNet,
    Sets,
};

use crate::common::*;

type Change = Option<(Range<usize>, String)>;
type Move = fn(&str, &Id, [f32; 2]) -> Change;

#[track_caller]
fn moved(how: Move, text: &str, name: &str, by: [f32; 2]) -> String {
    let change = how(text, &id(name), by).unwrap_or_else(|| panic!("{name} by {by:?} in\n{text}"));
    changed(text, &change)
}

/// Where the parts stand, seen from the first one.
fn apart(drawing: &rune_kit_extended::model::drawing::Drawing, names: &[&str]) -> Vec<[f32; 2]> {
    let first = middle(drawing, names[0]);
    names
        .iter()
        .map(|n| middle(drawing, n))
        .map(|[x, y]| [x - first[0], y - first[1]])
        .collect()
}

#[track_caller]
fn assert_stayed(before: &[[f32; 2]], after: &[[f32; 2]], text: &str) {
    let same = before
        .iter()
        .zip(after)
        .all(|(a, b)| near(a[0], b[0]) && near(a[1], b[1]));
    assert!(same, "{before:?} became {after:?} in\n{text}");
}

const NET: &str =
    "# a net\nplace a at 0, 0 # first\nplace b at 0, 1\ntransition t at 1, 0\na -> t\nt -> b";
const SQUARE: &str = "# a square\nA at 0, 0 # first\nB at 1, 0\nC at 0, 1\nf: A -> B\ng: A -> C";
const PARTICLES: &str =
    "# two\na in at 0, 0 # first\nv vertex at 1, 0\nb out at 2, 1\na -> v\nv -> b photon";

/// `DRP-001`, `DRP-010`: a part gets its new place, all other characters stay.
#[test]
fn drp001_only_the_place_of_the_part_changes() {
    let cases: [(Move, &str, &str, &str, &str); 3] = [
        (PetriNet::moved, NET, "a", "at 0, 0 #", "at 2, 1 #"),
        (
            CommutativeDiagram::moved,
            SQUARE,
            "A",
            "at 0, 0 #",
            "at 2, 1 #",
        ),
        (
            FeynmanDiagram::moved,
            PARTICLES,
            "a",
            "at 0, 0 #",
            "at 2, 1 #",
        ),
    ];
    for (how, text, name, old, new) in cases {
        assert_eq!(moved(how, text, name, [2.0, 1.0]), text.replace(old, new));
    }
    let figure = "# three\nA at 0, 0 # first\nB at 3, 0\nsegment A, B";
    // Up in the figure is up in the window, so a shift down takes from the second number.
    assert_eq!(
        moved(Figure::moved, figure, "point/0", [2.0, 1.0]),
        figure.replace("0, 0 #", "2, -1 #")
    );
    let logic = "# one\na input at 0, 0\nb input at 0, 4 # second\ng and a, b at 1, 2";
    assert_eq!(
        moved(Logic::moved, logic, "b", [0.0, 3.0]),
        logic.replace("0, 4 #", "0, 7 #")
    );
    let circuit = "# one\nR resistor 0, 0 -> 4, 0 # first\nL lamp 0, 8 -> 4, 8";
    let after = moved(Circuit::moved, circuit, "R", [1.0, 2.0]);
    assert_eq!(after, circuit.replace("0, 0 -> 4, 0 #", "1, 2 -> 5, 2 #"));
}

/// `DRP-001`, `DRP-002`: what is not there, a number that is none and a place that cannot be give no change.
#[test]
fn drp002_there_is_a_text_or_no_change() {
    let logic = "a input\nb input\ng and a, b";
    let circuit = "R resistor 0, 0 -> 4, 0\nwire 4, 0 -> 8, 0";
    let figure = "A at 0, 0\nB at 3, 0\nsegment A, B";
    let cases: [(Move, &str, &str); 6] = [
        (PetriNet::moved, NET, "a"),
        (CommutativeDiagram::moved, SQUARE, "A"),
        (FeynmanDiagram::moved, PARTICLES, "a"),
        (Logic::moved, logic, "a"),
        (Circuit::moved, circuit, "R"),
        (Figure::moved, figure, "point/0"),
    ];
    for (how, text, name) in cases {
        assert!(how(text, &id("missing"), [1.0, 0.0]).is_none(), "{text}");
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(how(text, &id(name), [bad, 0.0]).is_none(), "{text}");
            assert!(how(text, &id(name), [0.0, bad]).is_none(), "{text}");
        }
        assert!(how("no such: text -> ->", &id(name), [1.0, 0.0]).is_none());
        assert!(how(text, &id(name), [1e30, 0.0]).is_none(), "{text}");
    }
    // At the farthest place and one step beyond it, with the limits of the kinds.
    let far = |how: Move, text: &str, name: &str, good: [f32; 2], bad: [f32; 2]| {
        assert!(how(text, &id(name), good).is_some(), "{good:?} in {text}");
        assert!(how(text, &id(name), bad).is_none(), "{bad:?} in {text}");
    };
    far(PetriNet::moved, NET, "a", [1_000.0, 0.0], [1_001.0, 0.0]);
    far(
        FeynmanDiagram::moved,
        PARTICLES,
        "a",
        [-100.0, 0.0],
        [-101.0, 0.0],
    );
    far(
        Circuit::moved,
        "R resistor 0, 0 -> 4, 0",
        "R",
        [996.0, 0.0],
        [997.0, 0.0],
    );
    far(
        Logic::moved,
        "a input at 0, 0",
        "a",
        [60.0, 0.0],
        [61.0, 0.0],
    );
    far(
        Logic::moved,
        "a input at 0, 0",
        "a",
        [0.0, -400.0],
        [0.0, -401.0],
    );
    far(
        Logic::moved,
        "a input at 0, 0",
        "a",
        [1.0, 400.0],
        [-1.0, 0.0],
    );
}

/// `DRP-002`, `Reliability`: 0 drags lead to a text that cannot be read.
#[test]
fn drp002_every_drag_can_be_read() {
    fn all<N: Notation>(how: Move, text: &str, names: &[&str]) {
        read::<N>(text);
        for name in names {
            for x in [-9.0, -3.0, -1.0, -0.5, 0.0, 0.3, 2.0, 7.0] {
                for y in [-8.0, -2.0, -0.5, 0.0, 1.0, 4.0] {
                    if let Some(change) = how(text, &id(name), [x, y]) {
                        let after = changed(text, &change);
                        assert!(N::read(&after).is_ok(), "{name} by {x}, {y}:\n{after}");
                    }
                }
            }
        }
    }
    all::<PetriNet>(PetriNet::moved, NET, &["a", "b", "t"]);
    all::<CommutativeDiagram>(CommutativeDiagram::moved, SQUARE, &["A", "B", "C"]);
    all::<FeynmanDiagram>(FeynmanDiagram::moved, PARTICLES, &["a", "v", "b"]);
    all::<Logic>(Logic::moved, LATCH, &["s", "r", "q", "p", "o"]);
    all::<Figure>(Figure::moved, TRIANGLE, &["point/0", "point/1", "point/2"]);
    for text in CIRCUITS {
        let circuit = read::<Circuit>(text);
        let names: Vec<&str> = circuit.parts().iter().map(|p| p.id().as_str()).collect();
        all::<Circuit>(Circuit::moved, text, &names);
    }
}

/// `DRP-005`: what has no place of its own in the text cannot be moved.
#[test]
fn drp005_what_has_no_place_is_not_movable() {
    let none = draw(&read::<PetriNet>("place a\ntransition t\na -> t"));
    assert!(none.parts().iter().all(|part| !none.is_movable(&part.id)));
    let drawing = draw(&read::<PetriNet>(NET));
    assert!(drawing.is_movable(&id("a")) && drawing.is_movable(&id("t")));
    let square = draw(&read::<CommutativeDiagram>(SQUARE));
    assert!(square.is_movable(&id("A")) && !square.is_movable(&id("f")));
    let particles = draw(&read::<FeynmanDiagram>(
        "a in at 0, 0\nb out at 1, 0\na -> b as line",
    ));
    assert!(particles.is_movable(&id("a")) && !particles.is_movable(&id("line")));
    let figure = draw(&read::<Figure>(
        "A at 0, 0\nB at 4, 0\nM between A, B 0.5\nsegment A, B \"c\"",
    ));
    assert!(figure.is_movable(&id("point/0")) && !figure.is_movable(&id("point/2")));
    assert!(
        figure
            .parts()
            .iter()
            .filter(|p| p.id.as_str().starts_with("mark/"))
            .all(|p| !figure.is_movable(&p.id))
    );
    assert!(
        Figure::moved(
            "A at 0, 0\nB at 4, 0\nM between A, B 0.5",
            &id("point/2"),
            [1.0, 0.0]
        )
        .is_none()
    );
}

/// `DRP-010`: where others have no place, they get the one at which they stand, and stay there.
#[test]
fn drp010_others_stay_where_they_stand() {
    fn check<N: Notation>(how: Move, text: &str, name: &str, by: [f32; 2], others: &[&str]) {
        let before = apart(&draw(&read::<N>(text)), others);
        let after = moved(how, text, name, by);
        assert_stayed(&before, &apart(&draw(&read::<N>(&after)), others), &after);
        let places = |text: &str| text.lines().filter(|line| line.contains(" at ")).count();
        assert_eq!(places(&after), others.len() + 1, "{after}");
    }
    let net = "place a at 0, 0\nplace b\nplace c\ntransition t at 1, 0\na -> t\nt -> b\nt -> c";
    check::<PetriNet>(PetriNet::moved, net, "b", [0.0, 2.0], &["a", "t", "c"]);
    check::<PetriNet>(PetriNet::moved, net, "a", [0.0, -1.0], &["t", "b", "c"]);
    let square = "A at 0, 0\nB at 1, 0\nC\nA -> B";
    check::<CommutativeDiagram>(
        CommutativeDiagram::moved,
        square,
        "B",
        [0.0, 2.0],
        &["A", "C"],
    );
    let particles = "a in\nv vertex\nw vertex\nb out\na -> v\nv -> w photon\nw -> b";
    check::<FeynmanDiagram>(
        FeynmanDiagram::moved,
        particles,
        "v",
        [0.0, 1.0],
        &["a", "w", "b"],
    );
}

/// `DRP-010`: a Petri net without any place stays arranged by the library.
#[test]
fn drp010_a_net_without_places_stays_arranged() {
    let text = "place a\nplace b\ntransition t\na -> t\nt -> b";
    for name in ["a", "b", "t"] {
        assert!(PetriNet::moved(text, &id(name), [1.0, 0.0]).is_none());
    }
}

/// `DRP-011`: a part of a commutative diagram stands between two columns or rows.
#[test]
fn drp011_a_part_stands_between_columns_and_rows() {
    let after = moved(CommutativeDiagram::moved, SQUARE, "A", [0.5, 0.5]);
    assert_eq!(after, SQUARE.replace("0, 0 #", "0.5, 0.5 #"));
    let drawing = draw(&read::<CommutativeDiagram>(&after));
    let (a, b, c) = (
        middle(&drawing, "A"),
        middle(&drawing, "B"),
        middle(&drawing, "C"),
    );
    assert!(
        c[0] < a[0] && a[0] < b[0] && b[1] < a[1] && a[1] < c[1],
        "{a:?} {b:?} {c:?}"
    );
}

// --- Circuits ---

const CIRCUITS: [&str; 4] = [
    // A loop; the corners are ends of parts, or of wires that go on.
    "B battery 0, 8 -> 0, 0\nS open-switch 0, 0 -> 6, 0\nM motor 12, 0 -> 12, 8\nwire 6, 0 -> 12, 0\n\
     wire 12, 8 -> 6, 8 -> 0, 8\ng ground at 6, 8",
    // Two branches between the same points, one end on another.
    "V voltage-source 0, 6 -> 0, 0\nR1 resistor 0, 0 -> 6, 0\nR2 resistor 6, 0 -> 6, 6\nC capacitor 12, 0 -> 12, 6\n\
     wire 6, 0 -> 12, 0\nwire 0, 6 -> 12, 6",
    // A transistor with a joint on a wire.
    "T npn at 10, 10\nU supply at 10, 0\ng ground at 10, 20\nR resistor 10, 2 -> 10, 6\nwire 10, 0 -> 10, 2\n\
     wire 10, 6 -> 10, 20\nL lamp 2, 4 -> 6, 4\nwire 6, 4 -> 10, 4",
    "A terminal at 0, 0\nF fuse 4, 0 -> 8, 0\nwire 0, 0 -> 4, 0\nD diode 8, 0 -> 8, 4\nE terminal at 8, 8\nwire 8, 4 -> 8, 8",
];

fn is_on([x, y]: GridPoint, wire: &[GridPoint]) -> bool {
    wire.windows(2).any(|ends| {
        let ([ax, ay], [bx, by]) = (ends[0], ends[1]);
        let along = (bx - ax) * (y - ay) == (by - ay) * (x - ax);
        along && x >= ax.min(bx) && x <= ax.max(bx) && y >= ay.min(by) && y <= ay.max(by)
    })
}

/// The ends of parts that are connected with each other, after `CIR-041` of `circuit-drawings@v1`: what stands at the
/// same point, and what a wire ends on or passes.
fn nets(circuit: &Circuit) -> BTreeMap<(String, usize), usize> {
    let wires = circuit.wires();
    let ends: Vec<GridPoint> = circuit.parts().iter().flat_map(|p| p.terminals()).collect();
    let mut group: Vec<usize> = (0..wires.len()).collect();
    for _ in 0..wires.len() {
        for one in 0..wires.len() {
            for other in 0..wires.len() {
                let own = [wires[one][0], wires[one][wires[one].len() - 1]];
                let mut joints = own
                    .iter()
                    .chain(ends.iter().filter(|end| is_on(**end, &wires[one])));
                if joints.any(|end| is_on(*end, &wires[other])) {
                    let least = group[one].min(group[other]);
                    (group[one], group[other]) = (least, least);
                }
            }
        }
    }
    let mut nets = BTreeMap::new();
    let mut points: BTreeMap<GridPoint, usize> = BTreeMap::new();
    for part in circuit.parts() {
        for (at, end) in part.terminals().into_iter().enumerate() {
            let fresh = wires.len() + nets.len();
            let wire = wires.iter().position(|w| is_on(end, w)).map(|w| group[w]);
            let net = wire.unwrap_or_else(|| *points.entry(end).or_insert(fresh));
            nets.insert((part.id().as_str().to_owned(), at), net);
        }
    }
    nets
}

fn pairs(circuit: &Circuit) -> Vec<[(String, usize); 2]> {
    let nets = nets(circuit);
    let all: Vec<_> = nets.iter().collect();
    let mut pairs = Vec::new();
    for (at, (one, net)) in all.iter().enumerate() {
        for (other, same) in &all[at + 1..] {
            if net == same {
                pairs.push([(*one).clone(), (*other).clone()]);
            }
        }
    }
    pairs
}

/// `DRP-020`, RJ1.1: each part goes in many directions, and what was connected with its ends still is.
#[test]
fn drp020_what_is_connected_stays_connected() {
    for text in CIRCUITS {
        let before = read::<Circuit>(text);
        let connected = pairs(&before);
        assert!(!connected.is_empty());
        for part in before.parts() {
            for by in [
                [1, 0],
                [-1, 0],
                [0, 1],
                [0, -1],
                [3, 2],
                [-2, 5],
                [-4, -3],
                [20, -15],
                [0, 30],
            ] {
                let shift = by.map(|n: i16| f32::from(n));
                let name = part.id().as_str();
                let after = moved(Circuit::moved, text, name, shift);
                let circuit = read::<Circuit>(&after);
                let places: Vec<GridPoint> = part
                    .terminals()
                    .iter()
                    .map(|[x, y]| [x + i32::from(by[0]), y + i32::from(by[1])])
                    .collect();
                assert_eq!(
                    circuit.part(part.id()).unwrap().terminals(),
                    places,
                    "{name} by {by:?}"
                );
                let now = pairs(&circuit);
                for pair in &connected {
                    assert!(
                        now.contains(pair),
                        "{name} by {by:?} parts {pair:?} in\n{after}"
                    );
                }
                // The other parts stand where they stood.
                for other in before.parts().iter().filter(|p| p.id() != part.id()) {
                    assert_eq!(circuit.part(other.id()), Some(other), "{after}");
                }
            }
        }
    }
}

/// `DRP-022`: in a circuit with room around it, no drag connects what was apart.
#[test]
fn drp022_a_new_way_avoids_other_ends() {
    for (text, name) in [(CIRCUITS[0], "M"), (CIRCUITS[1], "C"), (CIRCUITS[3], "D")] {
        let before = pairs(&read::<Circuit>(text));
        // Far from everything else, where the end of the part itself can be on nothing.
        for by in [[30.0, 0.0], [30.0, 30.0], [40.0, -30.0], [0.0, 40.0]] {
            let after = moved(Circuit::moved, text, name, by);
            let now = pairs(&read::<Circuit>(&after));
            assert_eq!(now, before, "{name} by {by:?}\n{after}");
        }
    }
    // The straight way from the old to the new end would pass the terminal at 8, 0.
    let text = "R resistor 0, 0 -> 4, 0\nA terminal at 8, 0\nB terminal at 4, 0";
    let after = moved(Circuit::moved, text, "B", [8.0, 0.0]);
    assert_eq!(
        pairs(&read::<Circuit>(&after)),
        pairs(&read::<Circuit>(text)),
        "{after}"
    );
}

/// `DRP-021`: one wire that ends at the part follows it. Otherwise a new one leads to the new place.
#[test]
fn drp021_a_wire_follows_or_a_new_one_leads_there() {
    let text = "# loop\nL lamp 0, 0 -> 4, 0 # lamp\nA terminal at 10, 0\nwire 4, 0 -> 10, 0 # way\nR resistor 0, 8 -> 4, 8";
    let after = moved(Circuit::moved, text, "L", [0.0, 3.0]);
    let circuit = read::<Circuit>(&after);
    assert_eq!(circuit.wires().len(), 1, "{after}");
    let wire = &circuit.wires()[0];
    let mut ends = [wire[0], wire[wire.len() - 1]];
    ends.sort_unstable();
    assert_eq!(ends, [[4, 3], [10, 0]], "{after}");
    assert!(
        wire.windows(2)
            .all(|w| w[0][0] == w[1][0] || w[0][1] == w[1][1]),
        "right angles in\n{after}"
    );
    for kept in [
        "# loop",
        "# lamp",
        "# way",
        "A terminal at 10, 0",
        "R resistor 0, 8 -> 4, 8",
    ] {
        assert!(after.contains(kept), "{after}");
    }

    // Another part stands at the end, so a wire is added from the old place to the new one.
    let text = "L lamp 0, 0 -> 4, 0\nR resistor 4, 0 -> 8, 0";
    let after = moved(Circuit::moved, text, "L", [0.0, 4.0]);
    let circuit = read::<Circuit>(&after);
    assert_eq!(circuit.wires().len(), 1, "{after}");
    let wire = &circuit.wires()[0];
    let mut ends = [wire[0], wire[wire.len() - 1]];
    ends.sort_unstable();
    assert_eq!(ends, [[4, 0], [4, 4]], "{after}");
    // Nothing was connected with the end at 0, 0, so nothing leads there.
    assert!(!is_on([0, 0], wire) && !is_on([0, 4], wire));

    // The wire of the loop gets no length when the lamp comes to the terminal.
    let text = "L lamp 0, 0 -> 4, 0\nA terminal at 10, 0\nwire 4, 0 -> 10, 0";
    let after = moved(Circuit::moved, text, "L", [6.0, 0.0]);
    assert!(
        read::<Circuit>(&after).wires().is_empty() && !after.contains("wire"),
        "{after}"
    );
}

// --- Logic ---

const LATCH: &str =
    "# a latch\ns input 0\nr input 1\nq nor r, p # upper\np nor s, q # lower\no output q";

/// `DRP-030`, `DRP-032`, RJ2: only the dragged gate gets a place, and the latch keeps its value.
#[test]
fn drp032_only_the_dragged_gate_gets_a_place() {
    let before = read::<Logic>(LATCH);
    let after = moved(Logic::moved, LATCH, "p", [0.0, 4.0]);
    let [old, new] = other_lines(LATCH, &after);
    assert_eq!(old, ["p nor s, q # lower"]);
    assert!(
        new.len() == 1 && new[0].starts_with("p nor s, q at ") && new[0].ends_with("# lower"),
        "{new:?}"
    );
    let logic = read::<Logic>(&after);
    for part in before.parts() {
        assert_eq!(
            logic.value(part.id()),
            before.value(part.id()),
            "{:?}",
            part.id()
        );
        assert_eq!(
            logic.part(part.id()).unwrap().place().is_some(),
            part.id().as_str() == "p"
        );
    }
    // r is 1 and s is 0: q is 0 and p is 1.
    assert_eq!(
        (logic.value(&id("q")), logic.value(&id("p"))),
        (Some(false), Some(true))
    );
    // A row has 8 points, and the others stay.
    let names = ["s", "r", "q", "o", "p"];
    let (one, two) = (apart(&draw(&before), &names), apart(&draw(&logic), &names));
    assert_stayed(&one[..4], &two[..4], &after);
    assert!(
        near(two[4][0], one[4][0]) && near(two[4][1], one[4][1] + 32.0),
        "{one:?} {two:?}"
    );
}

/// `DRP-030`: row 0 is that of the topmost part as the library arranges all of them.
#[test]
fn drp030_row_zero_is_the_topmost_part() {
    let text = "a input\nb input\nc input\ng and a, b, c";
    let drawing = draw(&read::<Logic>(text));
    let all = ["a", "b", "c", "g"].map(|name| (middle(&drawing, name)[1], name));
    let top = all
        .iter()
        .copied()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let low = all
        .iter()
        .copied()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    assert!(low.0 > top.0);
    let place = |name: &str| {
        let after = moved(Logic::moved, text, name, [0.0, 0.0]);
        read::<Logic>(&after)
            .part(&id(name))
            .unwrap()
            .place()
            .unwrap()
    };
    assert!(place(top.1)[1].abs() < 0.01, "{:?}", place(top.1));
    assert!(
        (place(low.1)[1] - (low.0 - top.0) / 8.0).abs() < 0.1,
        "{:?}",
        place(low.1)
    );
    // What feeds stands left of what is fed, in columns from 0.
    assert!(place("a")[0].abs() < 0.01 && place("g")[0] >= 1.0);
}

/// `DRP-030`, `[limits]`: column 60 and rows from -400 to 400 can be had, more not.
#[test]
fn drp030_places_of_logic_have_ends() {
    let mut logic = read::<Logic>("a input\nx output a");
    for (place, good) in [
        ([60.0, 0.0], true),
        ([61.0, 0.0], false),
        ([-1.0, 0.0], false),
        ([0.0, 400.0], true),
        ([0.0, -400.0], true),
        ([0.0, 401.0], false),
        ([0.0, -401.0], false),
        ([0.0, f32::NAN], false),
    ] {
        assert_eq!(logic.set_place(&id("a"), Some(place)), good, "{place:?}");
        let text = format!("a input at {}, {}", place[0], place[1]);
        assert_eq!(Logic::parse(&text).is_ok(), good, "{text}");
    }
    assert!(!logic.set_place(&id("missing"), Some([0.0, 0.0])));
    assert!(logic.set_place(&id("a"), Some([1.0, 2.0])));
    assert_eq!(logic.part(&id("a")).unwrap().place(), Some([1.0, 2.0]));
    assert!(logic.set_place(&id("a"), None));
    assert_eq!(logic.part(&id("a")).unwrap().place(), None);
}

/// `DRP-031`: a part without a place stands where it stands if no part has one, and wires run around parts.
#[test]
fn drp031_wires_run_around_parts() {
    let text = "a input\nb input\ng1 and a, b\ng2 or g1, b\ng3 not g2\nx output g3\ny output g1";
    let before = draw(&read::<Logic>(text));
    for (name, by) in [
        ("g1", [0.0, 6.0]),
        ("g2", [0.0, -5.0]),
        ("g2", [0.0, 9.0]),
        ("g3", [0.0, 12.0]),
    ] {
        let after = moved(Logic::moved, text, name, by);
        let drawing = draw(&read::<Logic>(&after));
        let others: Vec<&str> = ["a", "b", "g1", "g2", "g3", "x", "y"]
            .into_iter()
            .filter(|n| *n != name)
            .collect();
        assert_stayed(&apart(&before, &others), &apart(&drawing, &others), &after);
        for part in drawing
            .parts()
            .iter()
            .filter(|part| part.id.as_str().starts_with('g'))
        {
            let [x, y, w, h] = part.area.bounds();
            for mark in drawing.marks() {
                let Mark::Line { points, .. } = mark else {
                    continue;
                };
                for ends in points.windows(2) {
                    let (a, b) = (ends[0], ends[1]);
                    // A straight piece that comes in on one side and leaves on the other one.
                    let across = a[0].min(b[0]) < x - 1.0
                        && a[0].max(b[0]) > x + w + 1.0
                        && a[1] > y + 1.0
                        && a[1] < y + h - 1.0
                        && near(a[1], b[1]);
                    let down = a[1].min(b[1]) < y - 1.0
                        && a[1].max(b[1]) > y + h + 1.0
                        && a[0] > x + 1.0
                        && a[0] < x + w - 1.0
                        && near(a[0], b[0]);
                    assert!(
                        !across && !down,
                        "{ends:?} runs through {:?} in\n{after}",
                        part.id
                    );
                }
            }
        }
    }
}

// --- Figures ---

const TRIANGLE: &str = "A at 0, 0\nB at 4, 0\nC at 1, 3\nF foot C on A, B\nM between A, C 0.5\npolygon A, B, C\n\
    length A, C\nangle B, A, C";

/// `DRP-040`, `DRP-041`, RJ3: what is constructed from a point follows it.
#[test]
fn drp041_what_is_constructed_follows() {
    let after = moved(Figure::moved, TRIANGLE, "point/2", [1.0, -1.0]);
    assert_eq!(after, TRIANGLE.replace("C at 1, 3", "C at 2, 4"));
    let figure = read::<Figure>(&after);
    let place = |name: &str| figure.place(&id(name)).unwrap();
    assert!((place("F")[0] - 2.0).abs() < 1e-6 && place("F")[1].abs() < 1e-6);
    assert_eq!(place("M"), [1.0, 2.0]);
    // |AC| is √(2² + 4²).
    assert!((figure.length(&id("A"), &id("C")).unwrap() - 20.0_f64.sqrt()).abs() < 1e-6);
}

/// `DRP-041`: the point stays if a construction would have no result.
#[test]
fn drp041_a_point_stays_without_a_result() {
    let lines = "A at 0, 0\nB at 4, 0\nC at 0, 2\nD at 4, 3\nX crossing A, B and C, D";
    // D one lower makes both lines level: they never cross.
    assert!(Figure::moved(lines, &id("point/3"), [0.0, 1.0]).is_none());
    assert!(Figure::moved(lines, &id("point/3"), [0.0, 2.0]).is_some());
    let circles = "A at 0, 0\nB at 2, 0\nR at 0, 2\nP at 2, 2\nX circles A, R and B, P";
    // Both radii are 2 and then the centers are 12 apart.
    assert!(Figure::moved(circles, &id("point/1"), [10.0, 0.0]).is_none());
    let foot = "A at 0, 0\nB at 4, 0\nC at 1, 3\nF foot C on A, B";
    assert!(
        Figure::moved(foot, &id("point/1"), [-4.0, 0.0]).is_none(),
        "a line needs two places"
    );
}

/// `DRP-040`: the text gets no more digits than its numbers and the step have.
#[test]
fn drp040_the_text_gets_few_digits() {
    // 0.1, 0.2 and 0.7 have no exact form, and are written with one digit.
    for (text, by, place) in [
        ("A at 0, 0\nB at 3, 0\nscale 40", [0.1, -0.2], "0.1, 0.2"),
        (
            "A at 0.5, 0.25\nB at 3, 0\nscale 40",
            [0.2, -0.1],
            "0.7, 0.35",
        ),
        ("A at 1, 2\nB at 3, 0\nscale 1", [5.0, 10.0], "6, -8"),
        (
            "A at 100, 0\nB at 3000, 0\nscale 0.01",
            [500.0, 0.0],
            "600, 0",
        ),
    ] {
        let after = moved(Figure::moved, text, "point/0", by);
        let line = after.lines().next().unwrap();
        assert_eq!(line, format!("A at {place}"), "{by:?} in\n{text}");
    }
}

// --- Parts that belong to another one ---

const SETS: &str = "# animals\na set \"Birds\"\nb set \"Swimmers\"\nin a: Robin, Eagle # fly\n\
    in b value 3: Pike\noutside: Fox\naround \"Animals\"";

fn entries(sets: &Sets, names: &[&str]) -> Vec<String> {
    sets.region(names)
        .map(|r| r.shown_entries().to_vec())
        .unwrap_or_default()
}

/// `DRP-050`, RJ4.1: an entry goes to the end of the line of its new region.
#[test]
fn drp050_an_entry_goes_to_another_region() {
    let drop = |text: &str, entry: &str, onto: &str| {
        let change = Sets::moved_onto(text, &id(entry), &id(onto))
            .unwrap_or_else(|| panic!("{entry} {onto}"));
        changed(text, &change)
    };
    // Bit 0 is the first set: region/1 is a, region/2 is b, region/3 both, region/0 outside.
    let after = drop(SETS, "entry/Robin", "region/2");
    assert_eq!(entries(&read::<Sets>(&after), &["b"]), ["Pike", "Robin"]);
    assert_eq!(entries(&read::<Sets>(&after), &["a"]), ["Eagle"]);
    assert!(
        after.contains("# animals") && after.contains("# fly") && after.contains("outside: Fox"),
        "{after}"
    );
    assert!(after.contains("in b value 3: Pike, Robin"), "{after}");

    // The line of both is missing and is added; `outside` says nothing any more and goes.
    let after = drop(SETS, "entry/Fox", "region/3");
    let sets = read::<Sets>(&after);
    assert_eq!(entries(&sets, &["a", "b"]), ["Fox"]);
    assert!(
        entries(&sets, &[]).is_empty() && !after.contains("outside"),
        "{after}"
    );
    assert!(
        after.contains("in a: Robin, Eagle # fly\n") && after.contains("in b value 3: Pike\n"),
        "{after}"
    );

    // `in b` still says a value, so it stays. Nothing is outside before, the frame is there.
    let after = drop(
        "b set\nin b value 3: Pike\naround \"All\"",
        "entry/Pike",
        "region/0",
    );
    let sets = read::<Sets>(&after);
    assert_eq!(sets.region(&["b"]).unwrap().amount(), Some(3.0));
    assert_eq!(entries(&sets, &[]), ["Pike"]);
}

/// `DRP-050`, `DRP-052`: only other regions are targets, outside only with a frame.
#[test]
fn drp050_the_targets_are_the_other_regions() {
    let targets = |text: &str, entry: &str| {
        let drawing = draw(&read::<Sets>(text));
        let mut all: Vec<String> = drawing
            .targets(&id(entry))
            .map(|t| t.as_str().to_owned())
            .collect();
        all.sort();
        all
    };
    assert_eq!(
        targets(SETS, "entry/Robin"),
        ["region/0", "region/2", "region/3"]
    );
    assert_eq!(
        targets(SETS, "entry/Fox"),
        ["region/1", "region/2", "region/3"]
    );
    let plain = "a set\nb set\nin a: x\nin b: y";
    assert_eq!(targets(plain, "entry/x"), ["region/2", "region/3"]);
    for (text, entry, onto) in [
        (SETS, "entry/Robin", "region/1"),
        (SETS, "entry/Robin", "entry/Pike"),
        (SETS, "entry/Robin", "region/9"),
        (SETS, "entry/missing", "region/2"),
        (SETS, "region/1", "region/2"),
        (plain, "entry/x", "region/0"),
    ] {
        assert!(
            Sets::moved_onto(text, &id(entry), &id(onto)).is_none(),
            "{entry} onto {onto}"
        );
    }
}

/// `DRP-050`, `[part_ids]`: of entries with the same text the one that was dragged goes.
#[test]
fn drp050_of_the_same_entries_the_dragged_one_goes() {
    let text = "a set\nb set\nin a: x, y\nin b: x";
    let after = changed(
        text,
        &Sets::moved_onto(text, &id("entry/x\n2"), &id("region/3")).unwrap(),
    );
    let sets = read::<Sets>(&after);
    assert_eq!(entries(&sets, &["a"]), ["x", "y"]);
    assert_eq!(entries(&sets, &["a", "b"]), ["x"]);
    assert!(entries(&sets, &["b"]).is_empty());
    // 20 texts are the most in a region (`figure-texts@v1`), so the 21st cannot go there.
    let full: Vec<String> = (0..20).map(|n| format!("e{n}")).collect();
    let text = format!("a set\nb set\nin a: {}\nin b: x", full.join(", "));
    assert!(Sets::moved_onto(&text, &id("entry/x"), &id("region/1")).is_none());
}

const GARDEN: &str = "# plan\nGarden {#garden}\n  Spring {#spring} # early\n    Tulips {#tulips}\n  Summer {#summer}\n    \
    Tomatoes {#tomatoes} # red\n      Sow {#sow}\n      Water {#water}\n      Pick {#pick}\n    Beans {#beans}";

fn parent(map: &Mindmap, name: &str) -> Option<String> {
    let tree = map.concepts();
    let at = tree.parent(tree.position(&id(name)).unwrap())?;
    Some(tree.items()[at].id().as_str().to_owned())
}

/// `DRP-051`, RJ5.1: a concept goes onto another one as the last one, with all that hangs on it.
#[test]
fn drp051_a_concept_goes_with_its_branches() {
    let drop = |concept: &str, onto: &str| Mindmap::moved_onto(GARDEN, &id(concept), &id(onto));
    let after = changed(GARDEN, &drop("tomatoes", "spring").unwrap());
    let map = read::<Mindmap>(&after);
    assert_eq!(parent(&map, "tomatoes").as_deref(), Some("spring"));
    for branch in ["sow", "water", "pick"] {
        assert_eq!(parent(&map, branch).as_deref(), Some("tomatoes"), "{after}");
    }
    assert_eq!(
        (
            parent(&map, "tulips").as_deref(),
            parent(&map, "beans").as_deref()
        ),
        (Some("spring"), Some("summer"))
    );
    assert!(
        after.find("Tulips").unwrap() < after.find("Tomatoes").unwrap(),
        "as the last one:\n{after}"
    );
    for kept in [
        "# plan",
        "# early",
        "# red",
        "  Summer {#summer}\n    Beans {#beans}",
    ] {
        assert!(after.contains(kept), "{kept} in\n{after}");
    }
    let after = changed(GARDEN, &drop("spring", "pick").unwrap());
    let map = read::<Mindmap>(&after);
    assert_eq!(
        (
            parent(&map, "spring").as_deref(),
            parent(&map, "tulips").as_deref()
        ),
        (Some("pick"), Some("spring"))
    );

    // Not onto itself, what hangs on it, or the one on which it hangs.
    for onto in ["tomatoes", "sow", "summer", "missing"] {
        assert!(drop("tomatoes", onto).is_none(), "{onto}");
    }
    assert!(drop("missing", "spring").is_none() && drop("garden", "spring").is_none());
    let drawing = draw(&read::<Mindmap>(GARDEN));
    let mut targets: Vec<&str> = drawing.targets(&id("tomatoes")).map(Id::as_str).collect();
    targets.sort_unstable();
    assert_eq!(targets, ["beans", "garden", "spring", "tulips"]);
    assert_eq!(drawing.targets(&id("garden")).count(), 0);
}
