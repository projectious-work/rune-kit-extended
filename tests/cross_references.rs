//! `cross-references`: numbers and references in documents, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "document-view", feature = "math"))]

use rune_kit_extended::model::references::{ReferenceFault, ReferenceRules};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentState, DocumentView, LinkTarget,
};
use rune_kit_extended::view::messages::ReferenceMessages;

#[path = "support/editor_window.rs"]
mod window;

use window::{nodes, save, says, settle};

struct App {
    document: DocumentState,
    size: (f32, f32),
    dark: bool,
    events: Vec<DocumentEvent>,
}

fn rules() -> ReferenceRules {
    ReferenceRules::new(ReferenceMessages::default().words())
}

fn state(source: &str, rules: ReferenceRules) -> DocumentState {
    let mut document = DocumentState::new("doc");
    document.set_references(Some(rules));
    let set = document.set_source(source, &DocumentLimits::default());
    set.unwrap();
    document
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let document = DocumentView::<App>::new()
        .on_event(|app: &mut App, event, _| app.events.push(event))
        .build(&app.document, &kit);
    col()
        .size(app.size.0, app.size.1)
        .fill(kit.c.bg_base)
        .child(document)
}

fn run(document: DocumentState, size: (f32, f32), dark: bool) -> Runtime<App> {
    let app = App {
        document,
        size,
        dark,
        events: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 1.0));
    settle(&mut rt);
    rt
}

const PAPER: &str = r"# On triangles

## Sides {#sec:sides}

> [!definition] Right triangle {#def:right}
> A triangle is *right* if one of its angles measures $90^\circ$.

> [!theorem] Pythagoras {#thm:pythagoras}
> In a right triangle with the legs $a$ and $b$ and the hypotenuse $c$
>
> $$
> a^2 + b^2 = c^2 \label{eq:sides}
> $$

> [!proof] @thm:pythagoras
> Four copies of the triangle fill a square with the side $a + b$ up to a square with the side $c$.
> Comparing the areas gives @eq:sides.

> [!lemma]
> The hypotenuse is the longest side.

> [!corollary] {#cor:two}
> Two sides give the third, by @thm:pythagoras.

## Numbers

| a | b | c |
|---|---|---|
| 3 | 4 | 5 |
| 5 | 12 | 13 |

Table: Sides that are whole numbers {#tbl:whole}

![A triangle with $a$ and $b$](triangle.png){#fig:triangle}

$$
\sin^2 \alpha + \cos^2 \alpha = 1 \label{eq:angle}
$$

$$
c = 5 \tag{*}
$$

By [@eq:angle; @eq:sides] and \cref{thm:pythagoras,cor:two,fig:triangle}, see @tbl:whole and
section “@sec:sides”. The number alone is \eqref{eq:angle} or -@thm:pythagoras; in a formula
$x \overset{\eqref{eq:sides}}{=} y$. `@thm:pythagoras`, \@thm:pythagoras and @thm:nothing stay, and mail@thm.example too.
";

const SIZE: (f32, f32) = (800.0, 1500.0);

#[test]
fn xrf_a_paper_reads_as_printed() {
    let document = state(PAPER, rules());
    assert_eq!(
        document.references().faults(),
        [ReferenceFault::Unknown("thm:nothing".into())]
    );
    assert_eq!(document.source(), PAPER);
    let mut rt = run(document, SIZE, false);
    save(&mut rt, "references", "paper-light.png", SIZE);
    for words in [
        "Theorem\u{a0}1 (Pythagoras).",
        "Definition\u{a0}1 (Right triangle).",
        "Lemma\u{a0}1.",
        "Corollary\u{a0}1.",
        "Proof of Theorem\u{a0}1.",
        "□",
        "Table\u{a0}1: Sides that are whole numbers",
        "Figure\u{a0}1:",
        "Equations\u{a0}(1) and (2)",
        "Theorem\u{a0}1, Corollary\u{a0}1 and Figure\u{a0}1",
        "@thm:pythagoras, @thm:pythagoras and @thm:nothing stay",
        "(*)",
    ] {
        assert!(says(&mut rt, words), "{words}");
    }
    for sign in ["{#", "[!", "\\label", "\\tag", "\\cref"] {
        assert!(!says(&mut rt, sign), "{sign}");
    }
    let headings = rules().headings(true).by_section(true).together(true);
    let mut rt = run(state(PAPER, headings), SIZE, true);
    save(&mut rt, "references", "paper-dark.png", SIZE);
    for words in ["1\u{2002}Sides", "Theorem\u{a0}1.2", "Corollary\u{a0}1.4", "Section\u{a0}1"] {
        assert!(says(&mut rt, words), "{words}");
    }
    let narrow = (360.0, 1800.0);
    let mut rt = run(state(PAPER, rules()), narrow, false);
    save(&mut rt, "references", "paper-360.png", narrow);
}

#[test]
fn xrf_nothing_changes_without_rules() {
    let mut document = DocumentState::new("doc");
    let limits = DocumentLimits::default();
    document.set_source(PAPER, &limits).unwrap();
    let mut rt = run(document, SIZE, false);
    assert!(says(&mut rt, "{#tbl:whole}") && says(&mut rt, "@tbl:whole"));
    // With rules a document without signs is the same one.
    let plain = "# A\n\ntext @bernhard, a@b.example\n\n> quote\n";
    let document = state(plain, rules());
    assert!(document.references().targets().is_empty() && document.references().faults().is_empty());
}
