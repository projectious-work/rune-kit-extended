//! The page `proofs`: commutative diagrams, of which some show a way through them, and proof trees.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, LabelSide, Proof, ProofLine,
    ProofStep,
};
use rune_kit_extended::view::graph::DrawingState;

use super::{Action, Sample, Shelf};

/// A way through a diagram: the identity of its button, the label of it and the arrows.
type Way = (
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);

const PULLBACK: [Way; 2] = [
    (
        "upper",
        "Over X",
        &["u", "p", "f"],
        "Over X and over Y: both ways from T to Z are the same.",
    ),
    (
        "lower",
        "Over Y",
        &["u", "q", "g"],
        "Over X and over Y: both ways from T to Z are the same.",
    ),
];
const IMAGE: [Way; 2] = [
    ("map", "Direct", &["f"], "The map f itself."),
    (
        "parts",
        "In steps",
        &["pi", "iso", "i"],
        "First onto the quotient, then to the image, then into H: this is f.",
    ),
];

struct Proofs {
    samples: [Sample; 8],
    /// The first two samples show ways.
    diagrams: [CommutativeDiagram; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let diagrams = [pullback()?, image()?];
    let [first, second] = diagrams.clone();
    let samples = [
        Sample::new("Pullback", DrawingState::new("proof-pullback", first)),
        Sample::new("Image", DrawingState::new("proof-image", second)),
        Sample::new("Five lemma", DrawingState::new("proof-five", five()?)),
        Sample::new("Functors", DrawingState::new("proof-functors", functors()?)),
        Sample::new("Cube", DrawingState::new("proof-cube", cube()?)),
        Sample::new("Deduction", DrawingState::new("proof-deduction", swap()?)),
        Sample::new("Sequents", DrawingState::new("proof-sequents", middle()?)),
        Sample::new("Types", DrawingState::new("proof-types", types()?)),
    ];
    Some(Box::new(Proofs { samples, diagrams }))
}

/// Every pair of maps to X and Y that agree in Z comes from one map to P.
fn pullback() -> Option<CommutativeDiagram> {
    let objects = vec![
        DiagramObject::new("T", "$T$", 0.0, 0.0),
        DiagramObject::new("P", r"$X \times_Z Y$", 1.0, 1.0).pullback(),
        DiagramObject::new("X", "$X$", 2.0, 1.0),
        DiagramObject::new("Y", "$Y$", 1.0, 2.0),
        DiagramObject::new("Z", "$Z$", 2.0, 2.0),
    ];
    let arrows = vec![
        DiagramArrow::new("x", "T", "X").label("$x$").bend(30.0),
        DiagramArrow::new("y", "T", "Y").label("$y$").bend(-30.0),
        DiagramArrow::new("u", "T", "P")
            .label("$(x, y)$")
            .side(LabelSide::On)
            .dashed(),
        DiagramArrow::new("p", "P", "X").label("$p$"),
        DiagramArrow::new("q", "P", "Y").label("$q$"),
        DiagramArrow::new("f", "X", "Z").label("$f$"),
        DiagramArrow::new("g", "Y", "Z").label("$g$"),
    ];
    let diagram = CommutativeDiagram::new(objects, arrows).ok()?;
    Some(diagram.formulas())
}

/// A map of groups in three steps.
fn image() -> Option<CommutativeDiagram> {
    let objects = vec![
        DiagramObject::new("G", "$G$", 0.0, 0.0),
        DiagramObject::new("H", "$H$", 1.0, 0.0),
        DiagramObject::new("Q", r"$G / \ker f$", 0.0, 1.0),
        DiagramObject::new("I", r"$\operatorname{im} f$", 1.0, 1.0),
    ];
    let arrows = vec![
        DiagramArrow::new("f", "G", "H").label("$f$"),
        DiagramArrow::new("pi", "G", "Q").label(r"$\pi$").epi(),
        DiagramArrow::new("iso", "Q", "I")
            .label(r"$\bar{f}$")
            .iso()
            .dashed(),
        DiagramArrow::new("i", "I", "H").label("$i$").inclusion(),
    ];
    let diagram = CommutativeDiagram::new(objects, arrows).ok()?;
    Some(diagram.formulas())
}

/// Two exact rows; with isomorphisms around it, the map in the middle is one too.
fn five() -> Option<CommutativeDiagram> {
    let letters = ["A", "B", "C", "D", "E"];
    let maps = [r"\alpha", r"\beta", r"\gamma", r"\delta", r"\varepsilon"];
    let mut objects = Vec::new();
    let mut arrows = Vec::new();
    for (column, (letter, map)) in (0_u8..).zip(letters.iter().zip(maps)) {
        let (upper, lower) = (format!("{letter}1"), format!("{letter}2"));
        let place = f32::from(column);
        objects.push(DiagramObject::new(
            &upper,
            format!("${letter}$"),
            place,
            0.0,
        ));
        objects.push(DiagramObject::new(
            &lower,
            format!("${letter}'$"),
            place,
            1.0,
        ));
        let down = DiagramArrow::new(map, upper, lower).label(format!("${map}$"));
        arrows.push(match column {
            0 => down.epi(),
            2 => down.dashed(),
            4 => down.mono(),
            _ => down.iso(),
        });
    }
    for (at, pair) in (1_u8..).zip(letters.windows(2)) {
        for (row, sign) in [("1", ""), ("2", "'")] {
            let [from, to] = [pair[0], pair[1]].map(|letter| format!("{letter}{row}"));
            let label = format!("$f{sign}_{at}$");
            arrows.push(DiagramArrow::new(format!("f{row}{at}"), from, to).label(label));
        }
    }
    let diagram = CommutativeDiagram::new(objects, arrows).ok()?;
    Some(diagram.formulas())
}

/// Three functors and the transformations between them.
fn functors() -> Option<CommutativeDiagram> {
    let objects = vec![
        DiagramObject::new("C", r"$\mathcal{C}$", 0.0, 0.0),
        DiagramObject::new("D", r"$\mathcal{D}$", 2.0, 0.0),
        DiagramObject::new("E", r"$\mathcal{E}$", 3.0, 0.0),
    ];
    let arrows = vec![
        DiagramArrow::new("F", "C", "D").label("$F$").bend(70.0),
        DiagramArrow::new("G", "C", "D").label("$G$").bend(0.0),
        DiagramArrow::new("H", "C", "D").label("$H$").bend(-70.0),
        DiagramArrow::new("L", "D", "E").label("$L$"),
        DiagramArrow::new("R", "E", "D").label("$R$"),
        DiagramArrow::new("1", "E", "E").label(r"$\mathrm{id}$"),
    ];
    let cells = vec![
        DiagramCell::new("alpha", "F", "G")
            .label(r"$\alpha$")
            .side(LabelSide::Left),
        DiagramCell::new("beta", "G", "H")
            .label(r"$\beta$")
            .side(LabelSide::Left),
    ];
    let diagram = CommutativeDiagram::new(objects, arrows).ok()?;
    Some(diagram.cells(cells).ok()?.formulas())
}

/// A cube whose front lies over its back.
fn cube() -> Option<CommutativeDiagram> {
    let mut objects = Vec::new();
    let mut arrows = Vec::new();
    for (side, name, [x, y]) in [("b", "", [0.0, 0.0]), ("f", "'", [1.0, 1.0])] {
        for (letter, column, row) in [
            ("A", 0.0, 0.0),
            ("B", 2.0, 0.0),
            ("C", 0.0, 2.0),
            ("D", 2.0, 2.0),
        ] {
            let id = format!("{letter}{side}");
            let name = format!("${letter}{name}$");
            objects.push(DiagramObject::new(id, name, column + x, row + y));
        }
        for (from, to) in [("A", "B"), ("A", "C"), ("B", "D"), ("C", "D")] {
            let ends = [from, to].map(|letter| format!("{letter}{side}"));
            let id = format!("{side}{from}{to}");
            let [from, to] = ends;
            let arrow = DiagramArrow::new(id, from, to);
            arrows.push(if side == "f" { arrow.over() } else { arrow });
        }
    }
    for letter in ["A", "B", "C", "D"] {
        let ends = [format!("{letter}b"), format!("{letter}f")];
        let [from, to] = ends;
        arrows.push(DiagramArrow::new(format!("t{letter}"), from, to));
    }
    let diagram = CommutativeDiagram::new(objects, arrows).ok()?;
    Some(diagram.formulas())
}

/// From A and B follows B and A.
fn swap() -> Option<Proof> {
    let steps = vec![
        ProofStep::new("left", r"$[A \land B]^1$"),
        ProofStep::new("right", r"$[A \land B]^1$"),
        ProofStep::new("b", "$B$")
            .from(["left"])
            .rule(r"$\land E_2$"),
        ProofStep::new("a", "$A$")
            .from(["right"])
            .rule(r"$\land E_1$"),
        ProofStep::new("ba", r"$B \land A$")
            .from(["b", "a"])
            .rule(r"$\land I$"),
        ProofStep::new("end", r"$A \land B \to B \land A$")
            .from(["ba"])
            .rule(r"$\to I^1$"),
    ];
    Proof::new(steps).ok().map(Proof::formulas)
}

/// The law of the excluded middle, and a cut that uses it.
fn middle() -> Option<Proof> {
    let steps = vec![
        ProofStep::new("axiom", r"$A \vdash A$").rule("$Ax$"),
        ProofStep::new("not", r"$\vdash A, \lnot A$")
            .from(["axiom"])
            .rule(r"$\lnot R$"),
        ProofStep::new("or", r"$\vdash A \lor \lnot A, A \lor \lnot A$")
            .from(["not"])
            .rule(r"$\lor R$")
            .line(ProofLine::Double),
        ProofStep::new("middle", r"$\vdash A \lor \lnot A$")
            .from(["or"])
            .rule("$CR$"),
        ProofStep::new("case1", r"$\Gamma, A \vdash B$"),
        ProofStep::new("case2", r"$\Gamma, \lnot A \vdash B$"),
        ProofStep::new("cases", r"$\Gamma, A \lor \lnot A \vdash B$")
            .from(["case1", "case2"])
            .rule(r"$\lor L$"),
        ProofStep::new("end", r"$\Gamma \vdash B$")
            .from(["middle", "cases"])
            .rule("$Cut$"),
    ];
    Proof::new(steps).ok().map(Proof::formulas)
}

/// The type of a function that applies another one twice.
fn types() -> Option<Proof> {
    let context = r"\Gamma";
    let has = |term: &str, kind: &str| format!(r"${context} \vdash {term} : {kind}$");
    let map = r"\alpha \to \alpha";
    let steps = vec![
        ProofStep::new("f-known", format!(r"$f : {map} \in {context}$")),
        ProofStep::new("f", has("f", map))
            .from(["f-known"])
            .rule("Var"),
        ProofStep::new("f2-known", format!(r"$f : {map} \in {context}$")),
        ProofStep::new("f2", has("f", map))
            .from(["f2-known"])
            .rule("Var"),
        ProofStep::new("x-known", format!(r"$x : \alpha \in {context}$")),
        ProofStep::new("x", has("x", r"\alpha"))
            .from(["x-known"])
            .rule("Var"),
        ProofStep::new("fx", has(r"f\,x", r"\alpha"))
            .from(["f2", "x"])
            .rule("App"),
        ProofStep::new("ffx", has(r"f\,(f\,x)", r"\alpha"))
            .from(["f", "fx"])
            .rule("App"),
        ProofStep::new(
            "end",
            format!(r"$\vdash \lambda f.\, \lambda x.\, f\,(f\,x) : ({map}) \to {map}$"),
        )
        .from(["ffx"])
        .rule("Abs, twice")
        .line(ProofLine::Double),
    ];
    Proof::new(steps).ok().map(Proof::formulas)
}

fn ways(shown: usize) -> &'static [Way] {
    match shown {
        0 => &PULLBACK,
        1 => &IMAGE,
        _ => &[],
    }
}

impl Shelf for Proofs {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        let ways = ways(shown).iter().map(|(id, label, ..)| Action {
            id: (*id).into(),
            label: (*label).into(),
            enabled: true,
        });
        ways.collect()
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        let (_, _, arrows, said) = ways(shown).iter().find(|way| way.0 == id)?;
        let arrows: Vec<_> = arrows.iter().copied().map(Id::new).collect();
        let diagram = self.diagrams.get_mut(shown)?;
        // The same button takes the way back.
        let same = diagram.way().map(DiagramArrow::id).eq(&arrows);
        let said = if same {
            diagram.follow(&[]);
            "No way is shown."
        } else {
            diagram.follow(&arrows);
            said
        };
        self.samples[shown].state.set_picture(diagram.clone());
        Some(said.into())
    }
}
