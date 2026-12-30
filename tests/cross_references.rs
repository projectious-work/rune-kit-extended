//! `cross-references`: numbers and references in documents, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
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

use window::{click, nodes, save, says, settle};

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
    for words in [
        "1\u{2002}Sides",
        "Theorem\u{a0}1.2",
        "Corollary\u{a0}1.4",
        "Section\u{a0}1",
    ] {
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
    assert!(
        document.references().targets().is_empty() && document.references().faults().is_empty()
    );
}

#[test]
fn xrf_a_reference_leads_to_its_target() {
    let filler = "A paragraph of its own.\n\n".repeat(60);
    let source = format!(
        "See @thm:far.\n\n{filler}> [!theorem] Far {{#thm:far}}\n> It is here.\n\n{filler}"
    );
    let mut rt = run(state(&source, rules()), (500.0, 400.0), false);
    assert!(!says(&mut rt, "It is here."));
    let link = nodes(&mut rt)
        .into_iter()
        .find(|n| n["role"] == "link" && n["name"] == "Theorem\u{a0}1")
        .unwrap();
    let key = link["key"].as_str().unwrap().to_owned();
    click(&mut rt, &key);
    let anchor = DocumentEvent::Link(LinkTarget::Anchor("thm:far".into()));
    assert_eq!(rt.state.events, [anchor]);
    assert!(says(&mut rt, "It is here."));
}

/// Signs beside a label or in a title do not change how the rest is read.
#[test]
fn xrf_signs_around_labels_stay_signs() {
    let theorem = "\n\n> [!theorem] {#thm:a}\n> So it is.\n";
    for (source, words) in [
        (
            "Wow!@thm:a and @thm:a!",
            "Wow!Theorem\u{a0}1 and Theorem\u{a0}1!",
        ),
        ("Wow\\!@thm:a", "Wow!Theorem\u{a0}1"),
        ("[-@thm:a]", "1"),
        (
            "> [!lemma] Hotels with 5* or more\n> Text",
            "Lemma\u{a0}1 (Hotels with 5* or more). Text",
        ),
        (
            "> [!lemma] A ` in it\n> and ` there",
            "Lemma\u{a0}1 (A ` in it). and ` there",
        ),
        ("> [!lemma] $a_1$ and a_b* {#lem:b}\n> c", " and a_b*). c"),
        (
            "> [!lemma] An *old* one\n> c",
            "Lemma\u{a0}1 (An old one). c",
        ),
        ("Table: `c` d {#tbl:d}", "Table\u{a0}1: c d"),
        ("**Table:** Bold {#tbl:d}", "Table\u{a0}1: Bold"),
        ("**Table**: Bold {#tbl:d}", "Table\u{a0}1: Bold"),
        ("*Table: all of it* {#tbl:d}", "Table\u{a0}1: all of it"),
        ("*All* of it {#tbl:d}", "Table\u{a0}1: All of it"),
        ("[@thm:a]&#58; so", "Theorem\u{a0}1: so"),
    ] {
        let mut rt = run(
            state(&format!("{source}{theorem}"), rules()),
            (700.0, 500.0),
            false,
        );
        assert!(says(&mut rt, words), "{source}\n{:#?}", nodes(&mut rt));
    }
    let numbered = rules().headings(true);
    let source = format!("# T\n\n## <https://a.example> b\n\n## c{theorem}");
    let mut rt = run(state(&source, numbered), (700.0, 500.0), false);
    assert!(
        says(&mut rt, "1\u{2002}https://a.example b"),
        "{:#?}",
        nodes(&mut rt)
    );
}

/// A document without any label names the missing ones too.
#[test]
fn xrf_missing_labels_are_told_without_any_label() {
    let document = state("See \\cref{thm:a} and @eq:b, not @bernhard.", rules());
    let missing = ["thm:a", "eq:b"].map(|label| ReferenceFault::Unknown(label.into()));
    assert_eq!(document.references().faults(), missing);
}

#[test]
fn xrf_hostile_documents_are_read_in_a_short_time() {
    let start = std::time::Instant::now();
    let many: String = (0..5_000)
        .map(|n| format!("> [!theorem] {{#thm:a{n}}}\n> By @thm:a{}.\n\n", n / 2))
        .collect();
    for source in [
        many,
        "[@a:b; ".repeat(20_000),
        "\\cref{".repeat(20_000),
        "@thm:".repeat(20_000),
        "{#a:".repeat(20_000),
        "> [!proof]\n\n".repeat(5_000),
        format!("$$\n{}\n$$", "\\label{a:b}\\tag{".repeat(5_000)),
        format!("{}[!theorem] x", "> ".repeat(60)),
    ] {
        let mut document = DocumentState::new("doc");
        document.set_references(Some(rules()));
        // A limit of the viewer may refuse it; it must not stop the application.
        let _ = document.set_source(&source, &DocumentLimits::default());
        assert!(document.references().faults().len() <= 100);
    }
    assert!(start.elapsed().as_secs() < 30, "{:?}", start.elapsed());
}

#[cfg(feature = "print")]
mod print {
    use super::*;
    use rune_kit_extended::view::print::{PrintDocument, PrintPart, PrintState, PrintView};

    fn paper(app: &PrintState, _: &mut Cx<PrintState>) -> El {
        let kit = Kit::neutral(false);
        let mut layer = Vec::new();
        let view = PrintView::new(|app: &PrintState| app, |app: &mut PrintState| app)
            .on_event(|_, _, _| {})
            .build(app, &kit, &mut layer);
        col()
            .size(900.0, 1100.0)
            .fill(kit.c.bg_base)
            .child(view)
            .children(layer)
    }

    #[test]
    fn xrf_numbers_stand_on_paper() {
        let document = PrintDocument::new("Report")
            .with_formulas(true)
            .heading(1, "Triangles {#sec:t}")
            .text("[!theorem] Pythagoras {#thm:p}\nIt holds that")
            .formula("a^2 + b^2 = c^2 \\label{eq:p}")
            .formula("c = 5 \\tag{*}")
            .text("[!proof] @thm:p\nBy areas.")
            .part(PrintPart::Points(vec![
                "see @thm:p and @eq:p".into(),
                "as in $x \\overset{\\eqref{eq:p}}{=} y$".into(),
            ]))
            .with_references(&rules());
        let state = PrintState::new("print", document).unwrap();
        let size = (900.0, 1100.0);
        let mut rt = Runtime::new(state, paper, size, Env::new(false, 1.0));
        settle(&mut rt);
        save(&mut rt, "references", "print.png", size);
        for words in [
            "Theorem\u{a0}1 (Pythagoras).",
            "Proof of Theorem\u{a0}1.",
            "□",
            "see Theorem\u{a0}1 and Equation\u{a0}(1)",
            "(*)",
        ] {
            assert!(says(&mut rt, words), "{words}");
        }
        for sign in ["{#", "[!", "\\label", "\\tag", "eqref"] {
            assert!(!says(&mut rt, sign), "{sign}");
        }
    }
}

#[cfg(feature = "editors")]
mod blocks {
    use super::*;
    use rune_kit_extended::view::editor::{BlockEditor, BlockEditorState, read_blocks};

    const SIZE: (f32, f32) = (900.0, 1600.0);

    fn editor(app: &BlockEditorState, _: &mut Cx<BlockEditorState>) -> El {
        let kit = Kit::neutral(false);
        let mut layer = Vec::new();
        let view = BlockEditor::new(|app: &BlockEditorState| app, |app: &mut _| app)
            .on_event(|_, _, _| {})
            .build(app, &kit, &mut layer);
        col()
            .size(SIZE.0, SIZE.1)
            .fill(kit.c.bg_base)
            .child(view)
            .children(layer)
    }

    #[test]
    fn xrf_the_block_editor_keeps_the_signs() {
        for markdown in [
            PAPER,
            "> [!theorem] {#thm:a}\n> Text\n",
            "[@thm:a; @thm:b] and \\cref{thm:a}, -@thm:a\n",
            "[@thm:a]&#58; https://e.example\n",
        ] {
            let first = read_blocks(markdown).document;
            let written = first.to_markdown();
            for escaped in ["\\[!", "\\[@", "\\\\cref", "\\\\ref", "\\{#", "\\#"] {
                assert!(!written.contains(escaped), "{escaped} in {written}");
            }
            assert_eq!(read_blocks(&written).document, first, "{written}");
            let numbers = |source: &str| {
                let state = state(source, rules());
                let targets = state.references().targets().iter();
                targets
                    .map(|t| (t.label.clone(), t.number.clone()))
                    .collect::<Vec<_>>()
            };
            assert_eq!(numbers(markdown), numbers(&written), "{written}");
        }
    }

    #[test]
    fn xrf_the_block_editor_shows_the_numbers() {
        let mut state = BlockEditorState::new("e");
        state.set_references(Some(rules()));
        state.open_markdown(PAPER).unwrap();
        assert!(state.references().get("thm:pythagoras").is_some());
        let mut rt = Runtime::new(state, editor, SIZE, Env::new(false, 1.0));
        settle(&mut rt);
        save(&mut rt, "references", "blocks.png", SIZE);
        // The words in the fields are drawn; the fields themselves say what is written.
        // Where someone writes, the signs show.
        let blocks = rt.state.document().blocks().iter();
        let head = blocks
            .clone()
            .find(|b| b.text.text().starts_with("[!theorem]"));
        let key = format!("e/text/{}", head.unwrap().id.0);
        click(&mut rt, &key);
        assert!(says(&mut rt, "[!theorem] Pythagoras {#thm:pythagoras}"));
        save(&mut rt, "references", "blocks-writing.png", SIZE);
    }
}
