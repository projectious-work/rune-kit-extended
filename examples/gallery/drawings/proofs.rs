//! The page `proofs`: commutative diagrams, of which some show a way through them, and proof trees. Each is
//! drawn from the text beside it.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{CommutativeDiagram, DiagramArrow, Proof};
use rune_kit_extended::view::patterns::SourceDraft;

use super::written::{Notation, Written};
use super::{Action, Goal, Sample, Shelf, Source};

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

/// Every pair of maps to X and Y that agree in Z comes from one map to P.
const SQUARE: &str = r#"T "$T$" at 0, 0
P "$X \times_Z Y$" pullback at 1, 1
X "$X$" at 2, 1
Y "$Y$" at 1, 2
Z "$Z$" at 2, 2

x: T -> X "$x$" bend 30
y: T -> Y "$y$" bend -30
u: T -> P "$(x, y)$" dashed on
p: P -> X "$p$"
q: P -> Y "$q$"
f: X -> Z "$f$"
g: Y -> Z "$g$"
"#;

/// A map of groups in three steps.
const STEPS: &str = r#"G "$G$" at 0, 0
H "$H$" at 1, 0
Q "$G / \ker f$" at 0, 1
I "$\operatorname{im} f$" at 1, 1

f: G -> H "$f$"
pi: G -> Q "$\pi$" epi
iso: Q -> I "$\bar{f}$" iso dashed
i: I -> H "$i$" inclusion
"#;

/// Two exact rows; with isomorphisms around it, the map in the middle is one too.
const FIVE: &str = r#"A1 "$A$" at 0, 0
B1 "$B$" at 1, 0
C1 "$C$" at 2, 0
D1 "$D$" at 3, 0
E1 "$E$" at 4, 0

A2 "$A'$" at 0, 1
B2 "$B'$" at 1, 1
C2 "$C'$" at 2, 1
D2 "$D'$" at 3, 1
E2 "$E'$" at 4, 1

A1 -> B1 "$f_1$"
B1 -> C1 "$f_2$"
C1 -> D1 "$f_3$"
D1 -> E1 "$f_4$"

A2 -> B2 "$f'_1$"
B2 -> C2 "$f'_2$"
C2 -> D2 "$f'_3$"
D2 -> E2 "$f'_4$"

A1 -> A2 "$\alpha$" epi
B1 -> B2 "$\beta$" iso
C1 -> C2 "$\gamma$" dashed
D1 -> D2 "$\delta$" iso
E1 -> E2 "$\varepsilon$" mono
"#;

/// Three functors and the transformations between them.
const FUNCTORS: &str = r#"C "$\mathcal{C}$" at 0, 0
D "$\mathcal{D}$" at 2, 0
E "$\mathcal{E}$" at 3, 0

F: C -> D "$F$" bend 70
G: C -> D "$G$" bend 0
H: C -> D "$H$" bend -70
D -> E "$L$"
E -> D "$R$"
E -> E "$\mathrm{id}$"

F => G "$\alpha$" left
G => H "$\beta$" left
"#;

/// A cube whose front lies over its back.
const CUBE: &str = r#"# The back
A "$A$" at 0, 0
B "$B$" at 2, 0
C "$C$" at 0, 2
D "$D$" at 2, 2
A -> B
A -> C
B -> D
C -> D

# The front
A' "$A'$" at 1, 1
B' "$B'$" at 3, 1
C' "$C'$" at 1, 3
D' "$D'$" at 3, 3
A' -> B' over
A' -> C' over
B' -> D' over
C' -> D' over

A -> A'
B -> B'
C -> C'
D -> D'
"#;

/// From A and B follows B and A.
const DEDUCTION: &str = r#"left "$[A \land B]^1$"
right "$[A \land B]^1$"
b "$B$" from left by "$\land E_2$"
a "$A$" from right by "$\land E_1$"
ba "$B \land A$" from b, a by "$\land I$"
end "$A \land B \to B \land A$" from ba by "$\to I^1$"
"#;

/// The law of the excluded middle, and a cut that uses it.
const SEQUENTS: &str = r#"axiom "$A \vdash A$" by "$Ax$"
not "$\vdash A, \lnot A$" from axiom by "$\lnot R$"
or "$\vdash A \lor \lnot A, A \lor \lnot A$" from not by "$\lor R$" double
middle "$\vdash A \lor \lnot A$" from or by "$CR$"

case1 "$\Gamma, A \vdash B$"
case2 "$\Gamma, \lnot A \vdash B$"
cases "$\Gamma, A \lor \lnot A \vdash B$" from case1, case2 by "$\lor L$"

end "$\Gamma \vdash B$" from middle, cases by "$Cut$"
"#;

/// The type of a function that applies another one twice.
const TYPES: &str = r#"f1 "$f : \alpha \to \alpha \in \Gamma$"
f "$\Gamma \vdash f : \alpha \to \alpha$" from f1 by "Var"
f2 "$f : \alpha \to \alpha \in \Gamma$"
g "$\Gamma \vdash f : \alpha \to \alpha$" from f2 by "Var"
x1 "$x : \alpha \in \Gamma$"
x "$\Gamma \vdash x : \alpha$" from x1 by "Var"
fx "$\Gamma \vdash f\,x : \alpha$" from g, x by "App"
ffx "$\Gamma \vdash f\,(f\,x) : \alpha$" from f, fx by "App"
end "$\vdash \lambda f.\, \lambda x.\, f\,(f\,x) : (\alpha \to \alpha) \to \alpha \to \alpha$" from ffx by "Abs, twice" double
"#;

struct Proofs {
    samples: [Sample; 8],
    texts: [Written; 8],
    /// The first two samples show ways.
    diagrams: [CommutativeDiagram; 2],
}

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    fn one<T: Notation>(name: &'static str, key: &str, text: &str) -> Option<(Sample, Written)> {
        let (written, state) = Written::new::<T>(&format!("proof-{key}"), text)?;
        Some((Sample::new(name, state), written))
    }
    type Arrows = CommutativeDiagram;
    let (pullback, mut first) = one::<Arrows>("Pullback", "pullback", SQUARE)?;
    first.draft = first.draft.with_help();
    let (image, second) = one::<Arrows>("Image", "image", STEPS)?;
    let (five, third) = one::<Arrows>("Five lemma", "five", FIVE)?;
    let (functors, fourth) = one::<Arrows>("Functors", "functors", FUNCTORS)?;
    let (cube, fifth) = one::<Arrows>("Cube", "cube", CUBE)?;
    let (deduction, mut sixth) = one::<Proof>("Deduction", "deduction", DEDUCTION)?;
    sixth.draft = sixth.draft.with_help();
    let (sequents, seventh) = one::<Proof>("Sequents", "sequents", SEQUENTS)?;
    let (types, eighth) = one::<Proof>("Types", "types", TYPES)?;
    Some(Box::new(Proofs {
        samples: [
            pullback, image, five, functors, cube, deduction, sequents, types,
        ],
        texts: [first, second, third, fourth, fifth, sixth, seventh, eighth],
        diagrams: [Arrows::parse(SQUARE).ok()?, Arrows::parse(STEPS).ok()?],
    }))
}

fn ways(shown: usize) -> &'static [Way] {
    match shown {
        0 => &PULLBACK,
        1 => &IMAGE,
        _ => &[],
    }
}

fn ids(arrows: &[&str]) -> Vec<Id> {
    arrows.iter().copied().map(Id::new).collect()
}

impl Shelf for Proofs {
    fn samples(&self) -> &[Sample] {
        &self.samples
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.samples
    }

    fn actions(&self, shown: usize) -> Vec<Action> {
        // The text may have lost an arrow by now.
        let ways = ways(shown).iter().map(|(id, label, arrows, _)| Action {
            id: (*id).into(),
            label: (*label).into(),
            enabled: self.diagrams[shown].clone().follow(&ids(arrows)),
        });
        ways.collect()
    }

    fn act(&mut self, shown: usize, id: &str) -> Option<String> {
        let (_, _, arrows, said) = ways(shown).iter().find(|way| way.0 == id)?;
        let arrows = ids(arrows);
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
    fn source(&self, shown: usize) -> Option<Source<'_>> {
        Some(self.texts.get(shown)?.source())
    }

    fn source_mut(&mut self, shown: usize) -> Option<&mut SourceDraft> {
        Some(&mut self.texts.get_mut(shown)?.draft)
    }

    fn moved(&mut self, shown: usize, part: &Id, to: Goal<'_>) -> bool {
        let text = self.texts.get_mut(shown);
        text.is_some_and(|text| text.moved(part, to))
    }

    /// A way that is shown stays, if its arrows are still there.
    fn typed(&mut self, shown: usize) -> Option<String> {
        let (text, sample) = (&mut self.texts[shown], &mut self.samples[shown]);
        if !text.draw(&mut sample.state) {
            return None;
        }
        if let Some(diagram) = self.diagrams.get_mut(shown) {
            let way: Vec<_> = diagram.way().map(|arrow| arrow.id().clone()).collect();
            *diagram = CommutativeDiagram::parse(text.draft.text()).ok()?;
            if diagram.follow(&way) {
                sample.state.set_picture(diagram.clone());
            }
        }
        Some(super::HOW.into())
    }
}
