//! `notation-diagrams@v1`: commutative diagrams and proof trees.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::drawing::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, Drawing, LabelSide, MOST_ARROWS,
    MOST_COLUMNS, MOST_DEPTH, MOST_OBJECTS, MOST_STEPS, Mark, Proof, ProofLine, ProofStep,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::math_line_words;

use crate::pen::{self, Point, Rect, area, code, drawn, drawn_with_formulas, id, said, texts, way};
use crate::support;
use crate::window;

fn object(name: &str, column: f32, row: f32) -> DiagramObject {
    DiagramObject::new(name, name, column, row)
}

fn arrow(name: &str, from: &str, to: &str) -> DiagramArrow {
    DiagramArrow::new(name, from, to)
}

fn diagram(objects: Vec<DiagramObject>, arrows: Vec<DiagramArrow>) -> CommutativeDiagram {
    CommutativeDiagram::new(objects, arrows).unwrap()
}

/// Two objects side by side.
fn pair() -> Vec<DiagramObject> {
    vec![object("A", 0.0, 0.0), object("B", 1.0, 0.0)]
}

/// A pullback: P with its ways over X and over Y to S.
fn square() -> CommutativeDiagram {
    let objects = vec![
        object("P", 0.0, 0.0).pullback(),
        object("X", 1.0, 0.0),
        object("Y", 0.0, 1.0),
        object("S", 1.0, 1.0),
    ];
    let arrows = vec![
        arrow("p", "P", "X").label("pp"),
        arrow("f", "X", "S").label("ff"),
        arrow("q", "P", "Y").label("qq"),
        arrow("g", "Y", "S").label("gg"),
    ];
    diagram(objects, arrows)
}

/// Where the contract leaves it open which of two codes fits.
fn refused<T>(result: Result<T, ModelError>, name: &str) {
    let code = code(result);
    let fitting = ["invalid_domain", "limit_exceeded"];
    assert!(fitting.contains(&code), "{name}: {code}");
}

fn is_formula(drawing: &Drawing, shown: &str) -> bool {
    let mut marks = drawing.marks().iter();
    marks.any(|mark| matches!(mark, Mark::Formula { words, .. } if words.contains(shown)))
}

fn is_plain(drawing: &Drawing, shown: &str) -> bool {
    let mut marks = drawing.marks().iter();
    marks.any(|mark| matches!(mark, Mark::Text { words, .. } if words == shown))
}

/// `NDG-010`: names, labels, statements and rules, with a pen that can set formulas.
#[test]
fn ndg010_formulas_are_set_only_when_asked_for() {
    let plain = || {
        let objects = vec![
            DiagramObject::new("a", "$A_1$", 0.0, 0.0),
            DiagramObject::new("b", "$B_1$", 1.0, 0.0),
        ];
        diagram(objects, vec![arrow("f", "a", "b").label("$f_1$")])
    };
    let proof = || {
        let steps = vec![
            ProofStep::new("p", "$P_1$"),
            ProofStep::new("c", "$C_1$").from(["p"]).rule("$R_1$"),
        ];
        Proof::new(steps).unwrap()
    };
    let (raw, set) = (
        drawn_with_formulas(&plain()),
        drawn_with_formulas(&plain().formulas()),
    );
    for name in ["A_1", "B_1", "f_1"] {
        assert!(is_plain(&raw, &format!("${name}$")), "{name} is changed");
        assert!(is_formula(&set, name), "{name} is no formula");
    }
    let (raw, set) = (
        drawn_with_formulas(&proof()),
        drawn_with_formulas(&proof().formulas()),
    );
    for name in ["P_1", "C_1", "R_1"] {
        assert!(is_plain(&raw, &format!("${name}$")), "{name} is changed");
        assert!(is_formula(&set, name), "{name} is no formula");
    }
}

const SUM: &str = "$\\frac{a}{b}$";

fn with_formulas() -> Proof {
    let steps = vec![
        ProofStep::new("p", SUM),
        ProofStep::new("q", "$x^2$"),
        ProofStep::new("c", "$y_1$")
            .from(["p", "q"])
            .rule("$\\alpha$"),
    ];
    Proof::new(steps).unwrap().formulas()
}

/// `NDG-011`, NJ2.2: what `math_line_words` of `math-typesetting@v1` says is what is heard, and no dollar
/// sign is left, neither there nor in the line below the drawing.
#[test]
fn ndg011_journey_2_a_voice_reads_formulas_in_words() {
    let mut rt = window::open(with_formulas(), (900.0, 700.0));
    let kit = Kit::neutral(false);
    let entries = window::entries(&mut rt);
    for tex in [SUM, "$x^2$", "$y_1$"] {
        let words = math_line_words(tex, &kit);
        assert!(!words.contains('$'));
        assert!(
            entries.iter().any(|entry| entry.contains(&words)),
            "{words:?} is not in {entries:?}"
        );
    }
    for part in ["p", "q", "c"] {
        rt.state.state.select(Some(&id(part)));
        support::settle(&mut rt);
        assert!(!window::line_below(&rt).contains('$'));
        assert!(!window::heard(&mut rt).contains('$'));
    }
    let heard = window::heard(&mut rt);
    let rule = math_line_words("$\\alpha$", &kit);
    assert!(heard.contains(&rule), "the rule {rule:?} is not heard");
}

/// `NDG-020`: each fault by itself.
#[test]
fn ndg020_wrong_diagrams_are_refused_with_a_code() {
    let new = |objects, arrows| CommutativeDiagram::new(objects, arrows);
    let twice = vec![object("A", 0.0, 0.0), object("A", 1.0, 0.0)];
    assert_eq!(code(new(twice, vec![])), "duplicate_id");
    let arrows = vec![arrow("f", "A", "B"), arrow("f", "B", "A")];
    assert_eq!(code(new(pair(), arrows)), "duplicate_id");
    for (from, to) in [("A", "Q"), ("Q", "A")] {
        let arrows = vec![arrow("f", from, to)];
        assert_eq!(code(new(pair(), arrows)), "unknown_id");
    }
    for (column, row) in [(f32::NAN, 0.0), (0.0, f32::INFINITY)] {
        let object = vec![object("A", column, row)];
        assert_eq!(code(new(object, vec![])), "non_finite");
    }
    let bent = |degrees| new(pair(), vec![arrow("f", "A", "B").bend(degrees)]);
    assert_eq!(code(bent(f32::NAN)), "non_finite");
    for degrees in [80.0, -80.0] {
        assert_eq!(code(bent(degrees)), "accepted");
    }
    for degrees in [81.0, -81.0] {
        refused(bent(degrees), "a bend of more than 80 degrees");
    }
    let cells = |cells| {
        let arrows = vec![
            arrow("f", "A", "B").bend(30.0),
            arrow("g", "A", "B").bend(-30.0),
        ];
        diagram(pair(), arrows).cells(cells)
    };
    assert_eq!(
        code(cells(vec![DiagramCell::new("t", "f", "g")])),
        "accepted"
    );
    assert_eq!(
        code(cells(vec![DiagramCell::new("t", "f", "x")])),
        "unknown_id"
    );
    let twice = || DiagramCell::new("t", "f", "g");
    assert_eq!(code(cells(vec![twice(), twice()])), "duplicate_id");
}

/// `NDG-020`: the last column and the last row is 100, counted from 0.
#[test]
fn ndg020_the_grid_has_an_end() {
    let at = |column, row| CommutativeDiagram::new(vec![object("A", column, row)], vec![]);
    for (column, row) in [(100.0, 0.0), (0.0, 100.0), (0.0, 0.0)] {
        assert_eq!(code(at(column, row)), "accepted");
    }
    for (column, row) in [(101.0, 0.0), (0.0, 101.0), (-1.0, 0.0), (0.0, -1.0)] {
        refused(at(column, row), "outside of the grid");
    }
}

fn grid(count: u16) -> Vec<DiagramObject> {
    (0..count)
        .map(|n| DiagramObject::new(format!("o{n}"), "X", f32::from(n % 20), f32::from(n / 20)))
        .collect()
}

/// Arrows to the object on the right, then to that below, then across.
fn many(objects: u16, arrows: u16) -> Result<CommutativeDiagram, ModelError> {
    let arrows = (0..arrows).map(|n| {
        let (from, step) = (n % objects, [1, 20, 21][usize::from(n / objects) % 3]);
        let to = (from + step) % objects;
        DiagramArrow::new(format!("a{n}"), format!("o{from}"), format!("o{to}")).label("f")
    });
    CommutativeDiagram::new(grid(objects), arrows.collect())
}

/// `NDG-020` and the capacity: 200 objects and 500 arrows are drawn whole, one more is refused. Arrows
/// between arrows count as well.
#[test]
fn ndg020_the_largest_diagram_is_drawn_whole() {
    assert_eq!((MOST_OBJECTS, MOST_ARROWS), (200, 500));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let last = MOST_COLUMNS as usize;
    assert_eq!(last, 100);
    pen::assert_whole(&drawn(&many(200, 500).unwrap()), 700);
    assert_eq!(code(many(201, 0)), "limit_exceeded");
    assert_eq!(code(many(200, 501)), "limit_exceeded");
    let cells = |count: u16| {
        let cell = |n| DiagramCell::new(format!("c{n}"), "a0", "a1");
        many(200, 499)
            .unwrap()
            .cells((0..count).map(cell).collect())
    };
    assert_eq!(code(cells(1)), "accepted");
    assert_eq!(code(cells(2)), "limit_exceeded");
}

/// `NDG-021`: two columns and two rows; a fraction is higher above and below its baseline than a letter.
/// The pen says that the baseline is 12 points below the top of a letter and 21 below that of a fraction.
#[test]
fn ndg021_objects_stand_in_columns_and_rows_on_baselines() {
    let names = ["$A$", SUM, "$C$", "$D$"];
    let objects = vec![
        DiagramObject::new("a", names[0], 0.0, 0.0),
        DiagramObject::new("b", names[1], 1.0, 0.0),
        DiagramObject::new("c", names[2], 0.0, 1.0),
        DiagramObject::new("d", names[3], 1.0, 1.0),
    ];
    let drawing = drawn_with_formulas(&diagram(objects, vec![]).formulas());
    let rect = |n: usize| pen::text(&drawing, names[n]);
    let column = |n: usize| pen::middle(rect(n))[0];
    assert!((column(0) - column(2)).abs() < 1.0);
    assert!((column(1) - column(3)).abs() < 1.0);
    assert!(column(0) + 20.0 < column(1));
    let base = |n: usize| rect(n)[1] + if n == 1 { 21.0 } else { 12.0 };
    assert!((base(0) - base(1)).abs() < 1.0);
    assert!((base(2) - base(3)).abs() < 1.0);
    assert!(pen::bottom(rect(1)) < rect(3)[1]);
}

/// `NDG-021`: a label of 40 letters is at least 240 points wide.
#[test]
fn ndg021_columns_have_room_for_the_labels_between_them() {
    let label = "m".repeat(40);
    let arrows = vec![arrow("f", "A", "B").label(&label)];
    let drawing = drawn(&diagram(pair(), arrows));
    let gap = area(&drawing, "B")[0] - pen::right(area(&drawing, "A"));
    let wide = pen::text(&drawing, &label)[2];
    assert!(gap >= wide, "{gap} points for a label of {wide}");
}

fn halfway(points: &[Point]) -> Point {
    let all = pen::bounds(points);
    let goal = pen::middle(all)[0];
    let piece = points
        .windows(2)
        .find(|p| (p[0][0] - goal) * (p[1][0] - goal) <= 0.0);
    let piece = piece.expect("a piece in the middle");
    let long = piece[1][0] - piece[0][0];
    let part = if long == 0.0 {
        0.0
    } else {
        (goal - piece[0][0]) / long
    };
    [goal, piece[0][1] + part * (piece[1][1] - piece[0][1])]
}

/// `NDG-022`: two arrows there, or one there and one back: they neither cross nor lie on each other.
#[test]
fn ndg022_arrows_between_the_same_objects_run_beside_each_other() {
    for (from, to) in [("A", "B"), ("B", "A")] {
        let arrows = vec![
            arrow("f", "A", "B").label("ff"),
            arrow("g", from, to).label("gg"),
        ];
        let drawing = drawn(&diagram(pair(), arrows));
        let (f, g) = (way(&drawing, "f"), way(&drawing, "g"));
        assert!(!pen::lines_cross(&f, &g));
        assert!(pen::away(halfway(&f), &g) > 3.0, "{f:?} lies on {g:?}");
        pen::assert_apart(&texts(&drawing));
    }
}

/// `NDG-023`: B lies between A and C; the angle at which the arrow leaves is no more than 55 degrees.
#[test]
fn ndg023_an_arrow_goes_around_an_object() {
    let objects = vec![
        object("A", 0.0, 0.0),
        object("B", 1.0, 0.0),
        object("C", 2.0, 0.0),
    ];
    let drawing = drawn(&diagram(objects, vec![arrow("f", "A", "C")]));
    let way = way(&drawing, "f");
    assert!(!pen::enters(&way, pen::text(&drawing, "B")));
    let (start, next) = (way[0], way[1]);
    let angle = (next[1] - start[1]).abs().atan2(next[0] - start[0]);
    assert!(angle.to_degrees() <= 56.0, "{} degrees", angle.to_degrees());
    let straight = drawn(&diagram(pair(), vec![arrow("f", "A", "B")]));
    assert!(
        pen::bounds(&pen::way(&straight, "f"))[3] < 0.5,
        "nothing is there"
    );
}

/// `NDG-023`.
#[test]
fn ndg023_an_arrow_to_its_own_object_is_a_loop() {
    let arrows = vec![arrow("f", "A", "A").label("ff"), arrow("g", "A", "B")];
    let drawing = drawn(&diagram(pair(), arrows));
    let way = way(&drawing, "f");
    let rect = area(&drawing, "A");
    for end in [way[0], way[way.len() - 1]] {
        assert!(
            pen::holds(pen::grown(rect, 14.0), end),
            "{end:?} at {rect:?}"
        );
    }
    let size = pen::bounds(&way);
    assert!(size[2] > 4.0 && size[3] > 4.0, "{size:?} is no loop");
    assert!(!pen::enters(&way, pen::text(&drawing, "A")));
    assert!(!pen::lines_cross(&way, &pen::way(&drawing, "g")));
}

/// `NDG-024`: for an arrow to the right, left is above. The outer side of a bend is the one away from the
/// straight line between its ends.
#[test]
fn ndg024_a_label_stands_on_the_outer_side_or_as_asked() {
    let of = |arrow: DiagramArrow| {
        let drawing = drawn(&diagram(pair(), vec![arrow.label("ff")]));
        let (way, label) = (way(&drawing, "f"), pen::text(&drawing, "ff"));
        (halfway(&way), way[0], label, pen::enters(&way, label))
    };
    let plain = || arrow("f", "A", "B");
    let (line, _, label, _) = of(plain().side(LabelSide::Left));
    assert!(pen::bottom(label) <= line[1] + 0.5, "left is above");
    let (line, _, label, _) = of(plain().side(LabelSide::Right));
    assert!(label[1] >= line[1] - 0.5, "right is below");
    let (line, _, label, _) = of(plain().side(LabelSide::On));
    assert!(pen::distance(pen::middle(label), line) < 3.0);
    for bend in [40.0, -40.0] {
        let (line, start, label, covered) = of(plain().bend(bend));
        let (bent, stands) = (line[1] - start[1], pen::middle(label)[1] - line[1]);
        assert!(bent.abs() > 3.0, "{bent} is no bend");
        assert!(!covered && bent * stands > 0.0, "{bent} but {stands}");
    }
}

/// `NDG-024`: a square with a diagonal has free places for all five labels.
#[test]
fn ndg024_labels_keep_clear_of_names_labels_and_arrows() {
    let mut arrows = square().arrows().cloned().collect::<Vec<_>>();
    arrows.push(arrow("h", "P", "S").label("hh"));
    let drawing = drawn(&diagram(square().objects().to_vec(), arrows));
    let shown = texts(&drawing);
    pen::assert_apart(&shown);
    for (words, rect) in &shown {
        for part in ["p", "f", "q", "g", "h"] {
            let way = way(&drawing, part);
            assert!(!pen::enters(&way, *rect), "{part} runs through {words}");
        }
    }
}

/// The stroke that is drawn along an arrow.
fn stroke(drawing: &Drawing, name: &str) -> String {
    let at = way(drawing, name);
    let at = pen::middle(pen::bounds(&at));
    let lines = pen::strokes(drawing).into_iter();
    let line = lines.min_by(|a, b| pen::away(at, a.0).total_cmp(&pen::away(at, b.0)));
    let (_, stroke) = line.expect("a line");
    format!("{stroke:?}")
}

/// `NDG-025`, NJ1.2: the way over X stands out, then the one over Y. Arrows that do not follow each other
/// change nothing.
#[test]
fn ndg025_journey_1_a_way_through_the_diagram_stands_out() {
    let ids = |names: [&str; 2]| names.map(id).to_vec();
    let named = |diagram: &CommutativeDiagram| {
        let way = diagram.way().map(|a| a.id().as_str().to_owned());
        way.collect::<Vec<_>>()
    };
    let mut diagram = square();
    let plain = drawn(&diagram);
    assert_eq!(stroke(&plain, "p"), stroke(&plain, "q"));
    for (wanted, others) in [(["p", "f"], ["q", "g"]), (["q", "g"], ["p", "f"])] {
        assert!(diagram.follow(&ids(wanted)));
        assert_eq!(named(&diagram), wanted);
        let drawing = drawn(&diagram);
        for (on, off) in wanted.iter().zip(others) {
            assert_ne!(stroke(&drawing, on), stroke(&drawing, off));
        }
    }
    for broken in [["f", "p"], ["p", "g"], ["q", "x"]] {
        assert!(!diagram.follow(&ids(broken)), "{broken:?}");
        assert_eq!(named(&diagram), ["q", "g"], "the way has changed");
    }
}

type Look = fn(DiagramArrow) -> DiagramArrow;

const LOOKS: [(&str, Look); 8] = [
    ("plain", |a| a),
    ("mono", DiagramArrow::mono),
    ("inclusion", DiagramArrow::inclusion),
    ("maps to", DiagramArrow::maps_to),
    ("epi", DiagramArrow::epi),
    ("iso", DiagramArrow::iso),
    ("dashed", DiagramArrow::dashed),
    ("equal", DiagramArrow::equal),
];

/// `NDG-026`: ends, and for each look words of its own.
#[test]
fn ndg026_objects_arrows_and_cells_are_parts_with_ends_and_looks() {
    let objects = || {
        vec![
            DiagramObject::new("A", "Apple", 0.0, 0.0),
            DiagramObject::new("B", "Berry", 1.0, 0.0),
        ]
    };
    let mut all: Vec<(String, &str)> = Vec::new();
    for (name, look) in LOOKS {
        let arrows = vec![look(arrow("f", "A", "B").label("ff"))];
        let drawing = drawn(&diagram(objects(), arrows));
        let words = said(pen::part(&drawing, "f"));
        assert!(
            words.contains("Apple") && words.contains("Berry"),
            "{words}"
        );
        for (other, found) in &all {
            assert_ne!(&words, other, "{name} sounds as {found}");
        }
        all.push((words, name));
    }
    let arrows = vec![
        arrow("f", "A", "B").label("ff").bend(40.0),
        arrow("g", "A", "B").label("gg").bend(-40.0),
    ];
    let cell = DiagramCell::new("t", "f", "g").label("tt");
    let diagram = diagram(objects(), arrows).cells(vec![cell]).unwrap();
    let drawing = drawn(&diagram);
    assert_eq!(drawing.parts().len(), 5);
    let words = said(pen::part(&drawing, "t"));
    assert!(words.contains("ff") && words.contains("gg"), "{words}");
    for name in ["Apple", "Berry"] {
        pen::named(&drawing, name);
    }
    pen::assert_german(&diagram);
}

/// `NDG-026` and DRW: the arrow keys reach all eight parts of a square.
#[test]
fn ndg026_every_part_is_reached_by_keyboard() {
    let parts = ["P", "X", "Y", "S", "p", "f", "q", "g"].map(str::to_owned);
    let mut rt = window::open(square(), (900.0, 700.0));
    window::assert_all_reached(&mut rt, &parts);
}

/// Everything that is drawn, without colors.
fn seen(drawing: &Drawing) -> String {
    let [wide, high] = drawing.size();
    let all = pen::form(drawing, [-50.0, -50.0, wide + 100.0, high + 100.0]);
    format!("{all:?} {:?}", texts(drawing))
}

/// `NDG-027`, NJ1.1: each sign differs from the others, also when two of them are put together, and the
/// right angles of a pullback and a pushout from nothing.
#[test]
fn ndg027_journey_1_every_kind_has_a_sign_of_its_own() {
    let both: [(&str, Look); 2] = [
        ("mono and epi", |a| a.mono().epi()),
        ("inclusion and dashed", |a| a.inclusion().dashed()),
    ];
    let mut all: Vec<(String, &str)> = Vec::new();
    for (name, look) in LOOKS.into_iter().chain(both) {
        let form = seen(&drawn(&diagram(pair(), vec![look(arrow("f", "A", "B"))])));
        for (other, found) in &all {
            assert_ne!(&form, other, "{name} looks as {found}");
        }
        all.push((form, name));
    }
    let corner = |sign: fn(DiagramObject) -> DiagramObject, at: usize| {
        let mut objects: Vec<_> = [
            ("P", 0.0, 0.0),
            ("X", 1.0, 0.0),
            ("Y", 0.0, 1.0),
            ("S", 1.0, 1.0),
        ]
        .map(|(name, column, row)| object(name, column, row))
        .to_vec();
        objects[at] = sign(objects[at].clone());
        seen(&drawn(&diagram(
            objects,
            square().arrows().cloned().collect(),
        )))
    };
    let plain = corner(|o| o, 0);
    let (pullback, pushout) = (
        corner(DiagramObject::pullback, 0),
        corner(DiagramObject::pushout, 3),
    );
    assert!(plain != pullback && plain != pushout && pullback != pushout);
}

fn step(name: &str) -> ProofStep {
    ProofStep::new(name, name)
}

/// `NDG-030`: two conclusions, one premise for two steps, and a circle are no tree.
#[test]
fn ndg030_wrong_proofs_are_refused_with_a_code() {
    let new = |steps| code(Proof::new(steps));
    let wrong = [
        vec![step("a"), step("b")],
        vec![step("a"), step("b").from(["a"]), step("c").from(["a"])],
        vec![step("a"), step("b").from(["a"]), step("c").from(["a", "b"])],
        vec![step("a").from(["b"]), step("b").from(["a"])],
        vec![step("a").from(["a"])],
        vec![step("r"), step("a").from(["b"]), step("b").from(["a"])],
    ];
    for steps in wrong {
        assert_eq!(
            new(steps.clone()),
            "invalid_domain",
            "{} steps",
            steps.len()
        );
    }
    assert_eq!(new(vec![step("a"), step("a").from(["a"])]), "duplicate_id");
    assert_eq!(new(vec![step("a").from(["x"])]), "unknown_id");
}

fn tall(levels: usize) -> Result<Proof, ModelError> {
    let steps = (0..levels).map(|n| {
        let step = ProofStep::new(n.to_string(), "A");
        if n == 0 {
            step
        } else {
            step.from([(n - 1).to_string()])
        }
    });
    Proof::new(steps.collect())
}

/// Each statement has up to twenty premises.
fn wide(count: usize) -> Result<Proof, ModelError> {
    let steps = (0..count).map(|n| {
        let premises = (n * 20 + 1..=n * 20 + 20).filter(|m| *m < count);
        ProofStep::new(n.to_string(), "A").from(premises.map(|m| m.to_string()))
    });
    Proof::new(steps.collect())
}

/// `NDG-030` and the capacity: 2,000 steps and 200 levels are drawn whole, one more is refused.
#[test]
fn ndg030_the_largest_proof_is_drawn_whole() {
    assert_eq!((MOST_STEPS, MOST_DEPTH), (2_000, 200));
    pen::assert_whole(&drawn(&wide(2_000).unwrap()), 2_000);
    pen::assert_whole(&drawn(&tall(200).unwrap()), 200);
    assert_eq!(code(wide(2_001)), "limit_exceeded");
    assert_eq!(code(tall(201)), "limit_exceeded");
}

/// Nine statements on four levels; all names have two letters.
fn nine() -> Proof {
    let steps = vec![
        step("a1").rule("axiom"),
        step("a2"),
        step("b1").from(["a1", "a2"]).rule("join"),
        step("b2"),
        step("c1").from(["b1", "b2"]).rule("apply"),
        step("b3"),
        step("c2").from(["b3"]).rule("weaken"),
        step("c3"),
        step("d1").from(["c1", "c2", "c3"]).rule("cases"),
    ];
    Proof::new(steps).unwrap()
}

/// `NDG-040`: levels count from the conclusion, whose statement is the lowest. All names are equally
/// wide, so the middle below the premises is the middle between the first and the last one.
#[test]
fn ndg040_premises_stand_side_by_side_above_their_conclusion() {
    let drawing = drawn(&nine());
    let rect = |name: &str| pen::text(&drawing, name);
    for level in [
        vec!["a1", "a2"],
        vec!["b1", "b2", "b3"],
        vec!["c1", "c2", "c3"],
    ] {
        for pair in level.windows(2) {
            assert!((rect(pair[0])[1] - rect(pair[1])[1]).abs() < 0.5);
            assert!(pen::right(rect(pair[0])) < rect(pair[1])[0], "{pair:?}");
        }
    }
    for (conclusion, first, last) in [
        ("b1", "a1", "a2"),
        ("c1", "b1", "b2"),
        ("c2", "b3", "b3"),
        ("d1", "c1", "c3"),
    ] {
        let below = rect(conclusion);
        assert!(below[1] > pen::bottom(rect(first)));
        let middle = f32::midpoint(pen::middle(rect(first))[0], pen::middle(rect(last))[0]);
        assert!(
            (pen::middle(below)[0] - middle).abs() < 1.0,
            "{conclusion} is not in the middle of {first} and {last}"
        );
    }
}

/// `NDG-040`: the third statement above "a1" is 280 points wide. The tree of "b1" ends two levels lower, so
/// it has room below that statement and stands nearer than 140 points, half of its width.
#[test]
fn ndg040_trees_stand_near_to_each_other_and_cover_nothing() {
    let long = "w".repeat(40);
    let steps = vec![
        ProofStep::new("a4", &long),
        step("a3").from(["a4"]),
        step("a2").from(["a3"]),
        step("a1").from(["a2"]),
        step("b2"),
        step("b1").from(["b2"]),
        step("c1").from(["a1", "b1"]),
    ];
    let drawing = drawn(&Proof::new(steps).unwrap());
    let gap = pen::text(&drawing, "b1")[0] - pen::right(pen::text(&drawing, "a1"));
    assert!(gap > 0.0 && gap < 100.0, "{gap} points apart");
    for drawing in [drawing, drawn(&nine())] {
        let shown = texts(&drawing);
        pen::assert_apart(&shown);
        for (words, rect) in &shown {
            for (points, _) in pen::strokes(&drawing) {
                assert!(!pen::enters(points, *rect), "a line covers {words}");
            }
        }
    }
}

/// `NDG-040`: a fraction beside a letter, as in `NDG-021`.
#[test]
fn ndg040_the_statements_of_a_level_share_a_baseline() {
    let drawing = drawn_with_formulas(&with_formulas());
    let fraction = pen::text(&drawing, SUM)[1] + 21.0;
    let letter = pen::text(&drawing, "$x^2$")[1] + 12.0;
    assert!((fraction - letter).abs() < 1.0);
}

/// `NDG-041`: also when the steps are given from the conclusion upwards.
#[test]
fn ndg041_statements_are_parts_read_from_the_premises_on() {
    let mut steps = nine().steps().to_vec();
    steps.reverse();
    let proof = Proof::new(steps).unwrap();
    assert_eq!(proof.conclusion().map(ProofStep::words), Some("d1"));
    let drawing = drawn(&proof);
    assert_eq!(drawing.parts().len(), 9);
    let at = |name: &str| {
        let mut parts = drawing.parts().iter();
        parts.position(|p| p.id == id(name)).expect("a part")
    };
    for (step, rule, premises) in [
        ("b1", "join", vec!["a1", "a2"]),
        ("c1", "apply", vec!["b1", "b2"]),
        ("c2", "weaken", vec!["b3"]),
        ("d1", "cases", vec!["c1", "c2", "c3"]),
    ] {
        let words = said(pen::part(&drawing, step));
        assert!(words.contains(rule), "{words} without {rule}");
        for premise in premises {
            assert!(words.contains(premise), "{words} without {premise}");
            assert!(at(premise) < at(step), "{premise} is read after {step}");
        }
    }
    assert_eq!(at("d1"), 8);
    let detail = |name: &str| pen::part(&drawing, name).detail.clone();
    assert!(!detail("b2").is_empty(), "nothing says that it is assumed");
    assert_eq!(detail("b2"), detail("a2"));
    assert_ne!(detail("a1"), detail("a2"), "an axiom is not assumed");
    assert!(detail("a1").contains("axiom"));
    pen::assert_german(&proof);
}

/// `NDG-041`, NJ2.1.
#[test]
fn ndg041_journey_2_every_statement_is_reached_by_keyboard() {
    let parts: Vec<_> = nine()
        .steps()
        .iter()
        .map(|s: &ProofStep| Id::as_str(s.id()).to_owned())
        .collect();
    let mut rt = window::open(nine(), (900.0, 700.0));
    window::assert_all_reached(&mut rt, &parts);
    rt.state.state.select(Some(&id("c1")));
    support::settle(&mut rt);
    let line = window::line_below(&rt);
    assert!(line.contains("apply") && line.contains("b2"), "{line}");
}

/// NJ3.1: every statement lies within a phone of 390 by 700 points.
#[test]
fn ndg041_journey_3_a_proof_shows_as_a_whole_on_a_phone() {
    let rt = window::open(nine(), (390.0, 700.0));
    let pane = support::rect(&rt, "d/pane");
    for step in nine().steps() {
        let place: Rect = window::place(&rt, step.id().as_str());
        assert!(pen::encloses(pen::grown(pane, 0.5), place), "{place:?}");
    }
    assert!(pane[2] <= 390.0);
}

/// `NDG-042`: counted are the level lines between a premise and its conclusion.
#[test]
fn ndg042_the_line_of_a_step_is_as_asked() {
    let of = |line: Option<ProofLine>| {
        let mut last = step("c1").from(["a1"]);
        if let Some(line) = line {
            last = last.line(line);
        }
        let drawing = drawn(&Proof::new(vec![step("a1"), last]).unwrap());
        let (top, bottom) = (pen::text(&drawing, "a1"), pen::text(&drawing, "c1"));
        let lines = pen::strokes(&drawing).into_iter().filter(|(points, _)| {
            let rect = pen::bounds(points);
            rect[3] < 0.5 && rect[1] > pen::middle(top)[1] && rect[1] < pen::middle(bottom)[1]
        });
        lines
            .map(|(_, s)| format!("{:?}", s.dash))
            .collect::<Vec<_>>()
    };
    let solid = of(Some(ProofLine::Solid));
    assert_eq!(solid.len(), 1);
    assert_eq!(of(None), solid, "without a word, a line is solid");
    assert_eq!(
        of(Some(ProofLine::Double)),
        [solid[0].clone(), solid[0].clone()]
    );
    let dashed = of(Some(ProofLine::Dashed));
    assert!(!dashed.is_empty() && dashed[0] != solid[0], "{dashed:?}");
    assert!(of(Some(ProofLine::None)).is_empty());

    let drawing = drawn(&Proof::new(vec![step("a1").rule("axiom")]).unwrap());
    let statement = pen::text(&drawing, "a1");
    let above = pen::strokes(&drawing).iter().any(|(points, _)| {
        let rect = pen::bounds(points);
        rect[3] < 0.5 && rect[1] < pen::middle(statement)[1] && rect[2] > 5.0
    });
    assert!(above, "a rule without premises has no line");
}
