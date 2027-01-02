//! `cross-references@v1`: numbers and references in documents, in the block editor and for print.

use rune_kit_extended::model::references::{
    ReferenceFault, ReferenceKind, ReferenceRules, References,
};
use rune_kit_extended::rune::{Cx, El, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentState, DocumentView, LinkTarget,
};
use rune_kit_extended::view::editor::{BlockEditor, BlockEditorState};
use rune_kit_extended::view::messages::ReferenceMessages;
use rune_kit_extended::view::print::{PrintDocument, PrintPart};

use crate::common::{in_order, window};
use crate::support::{click, settle};

/// A text of J1: every kind once, and a paragraph that refers to them.
const PAPER: &str = r"# A paper

## Basics {#sec:basics}

> [!definition] Group {#def:group}
> A set with a law.

> [!theorem] Unique {#thm:one}
> There is one neutral element.

> [!PROOF] @thm:one
> Take two of them.

> [!lemma] {#lem:help}
> A helper.

> [!corollary] {#cor:end}
> An end.

| a | b |
|---|---|
| 1 | 2 |

Table: Some sizes {#tbl:sizes}

![A ship](ship.png)

{#fig:ship}

$$ a = b \label{eq:first} $$

$$ c = d $$

$$ e = f \tag{N} \label{eq:tagged} $$

$$ g = h \label{eq:second} $$
";

const LARGE: (f32, f32) = (900.0, 4000.0);

struct Page {
    kit: Kit,
    document: DocumentState,
    limits: DocumentLimits,
    events: Vec<DocumentEvent>,
}

fn view(s: &Page, _: &mut Cx<Page>) -> El {
    let document = DocumentView::new()
        .limits(s.limits)
        .on_event(|s: &mut Page, event, _| s.events.push(event))
        .build(&s.document, &s.kit);
    col().w_full().h_full().child(document)
}

fn rules() -> ReferenceRules {
    ReferenceRules::new(ReferenceMessages::default().words())
}

fn state(source: &str, rules: Option<ReferenceRules>, limits: &DocumentLimits) -> DocumentState {
    let mut document = DocumentState::new("d");
    document.set_references(rules);
    document.set_source(source, limits).unwrap();
    document
}

fn open(source: &str, rules: Option<ReferenceRules>, size: (f32, f32)) -> Runtime<Page> {
    let limits = DocumentLimits::default();
    let page = Page {
        kit: Kit::neutral(false),
        document: state(source, rules, &limits),
        limits,
        events: Vec::new(),
    };
    window(page, view, size)
}

/// All texts of the window one after the other, with one space for every gap.
fn shown<S: 'static>(rt: &Runtime<S>) -> String {
    let texts = rt.elements().into_iter().filter_map(|e| e.text);
    let all: Vec<String> = texts.collect();
    all.join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The same without any gap, for sentences that may be drawn in pieces.
fn packed<S: 'static>(rt: &Runtime<S>) -> String {
    shown(rt).replace(' ', "")
}

fn targets(all: &References) -> Vec<(&str, ReferenceKind, &str, &str)> {
    let all = all.targets().iter();
    all.map(|t| {
        (
            t.label.as_str(),
            t.kind,
            t.number.as_str(),
            t.title.as_str(),
        )
    })
    .collect()
}

/// `XRF-002`, `XRF-003`, `XRF-004`, `XRF-010`, `XRF-012`, J1.1: the labels of a paper, with number and title.
#[test]
fn xrf002_every_part_takes_its_label() {
    use ReferenceKind::{Corollary, Definition, Figure, Formula, Lemma, Section, Table, Theorem};
    let document = state(PAPER, Some(rules()), &DocumentLimits::default());
    let all = document.references();
    let found = targets(all);
    for (label, kind, number, title) in [
        ("sec:basics", Section, "", "Basics"),
        ("def:group", Definition, "1", "Group"),
        ("thm:one", Theorem, "1", "Unique"),
        ("lem:help", Lemma, "1", ""),
        ("cor:end", Corollary, "1", ""),
        ("tbl:sizes", Table, "1", "Some sizes"),
        ("fig:ship", Figure, "1", "A ship"),
        ("eq:first", Formula, "1", ""),
        ("eq:tagged", Formula, "N", ""),
        ("eq:second", Formula, "2", ""),
    ] {
        let target = found.iter().find(|t| t.0 == label);
        let target = target.unwrap_or_else(|| panic!("{label} is no target"));
        assert_eq!((target.1, target.2), (kind, number), "{label}");
        if kind != Formula {
            assert_eq!(target.3, title, "{label}");
        }
    }
    assert!(all.faults().is_empty(), "{:?}", all.faults());
}

/// `XRF-004`: the three kinds of captions, and both labels for a table.
#[test]
fn xrf004_captions() {
    use ReferenceKind::{Figure, Listing, Table};
    let source = "One {#tab:x}\n\n: Two {#tbl:y}\n\nSome code {#lst:z}\n\nA map {#fig:w}";
    let rt = open(source, Some(rules()), LARGE);
    let found = targets(rt.state.document.references());
    for expected in [
        ("tab:x", Table, "1", "One"),
        ("tbl:y", Table, "2", "Two"),
        ("lst:z", Listing, "1", "Some code"),
        ("fig:w", Figure, "1", "A map"),
    ] {
        assert!(found.contains(&expected), "{expected:?} in {found:?}");
    }
    let text = shown(&rt);
    in_order(
        &text,
        &["Table 1", "One", "Table 2", "Two", "Listing 1", "Some code"],
    );
    in_order(&text, &["Figure 1", "A map"]);
    assert!(!text.contains("{#"), "{text}");
}

/// `XRF-050`, J1.1: each statement begins with word, number and title; a proof ends with a square.
#[test]
fn xrf050_statements_begin_with_word_and_number() {
    let rt = open(PAPER, Some(rules()), LARGE);
    let text = shown(&rt);
    in_order(&text, &["Definition 1", "Group", "A set with a law."]);
    in_order(
        &text,
        &["Theorem 1", "Unique", "There is one neutral element."],
    );
    in_order(
        &text,
        &[
            "Proof",
            "Theorem 1",
            "Take two of them.",
            "Lemma 1",
            "A helper.",
        ],
    );
    in_order(&text, &["Table 1", "Some sizes", "Figure 1", "A ship"]);
    let proof = text.split_once("Take two of them.").unwrap().1;
    let end = proof.trim_start().chars().next().unwrap();
    assert!("∎□■◻◼▢▪▫".contains(end), "no square but {end:?}");
    for sign in ["[!", "{#", "\\label", "\\tag"] {
        assert!(!text.contains(sign), "{sign} in {text}");
    }
}

/// `XRF-050`, `XRF-010`, `XRF-012`: the number of a formula stands at the right edge, in the middle of its height.
#[test]
fn xrf050_a_formula_has_its_number_at_the_right() {
    let source = r"$$ \frac{\frac{a}{b}}{\frac{c}{d}} \label{eq:a} $$

$$ c = d $$

$$ e = f \tag{N} $$";
    let rt = open(source, Some(rules()), (900.0, 600.0));
    let all = rt.elements();
    let images: Vec<_> = all
        .iter()
        .filter(|e| ["image", "img"].contains(&e.role))
        .collect();
    assert_eq!(images.len(), 3, "three formulas");
    let numbers: Vec<_> = all
        .iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| t.trim().starts_with('(')))
        .collect();
    let texts: Vec<&str> = numbers.iter().filter_map(|e| e.text.as_deref()).collect();
    assert_eq!(texts, ["(1)", "(N)"]);
    let middle = |r: [f32; 4]| r[1] + r[3] / 2.0;
    for (number, formula) in [(numbers[0], images[0]), (numbers[1], images[2])] {
        assert!(
            number.rect[0] >= formula.rect[0],
            "{:?} {:?}",
            number.rect,
            formula.rect
        );
        assert!(number.rect[0] + number.rect[2] > 450.0, "the right half");
        let off = middle(number.rect) - middle(formula.rect);
        assert!(off.abs() <= 3.0, "{off} points from the middle");
    }
    let edge = |r: [f32; 4]| r[0] + r[2];
    assert!((edge(numbers[0].rect) - edge(numbers[1].rect)).abs() < 0.6);
}

/// `XRF-020`, `XRF-012`, J1.2: a paragraph that refers to all of them.
#[test]
fn xrf020_a_paragraph_refers_to_all() {
    let source = format!(
        "{PAPER}\nSee @thm:one, @def:group, @lem:help, @cor:end, @tbl:sizes, @fig:ship, {} and @sec:basics.",
        r"\eqref{eq:first}, \eqref{eq:tagged}, [@eq:first; @eq:second]"
    );
    let rt = open(&source, Some(rules()), LARGE);
    let text = packed(&rt);
    let (_, last) = text.rsplit_once("See").unwrap();
    for words in [
        "Theorem1",
        "Definition1",
        "Lemma1",
        "Corollary1",
        "Table1",
        "Figure1",
    ] {
        assert!(last.contains(words), "{words} in {last}");
    }
    in_order(last, &["(1)", "(N)", "1", "2", "Basics"]);
    assert!(!last.contains('@') && !last.contains("ref"), "{last}");
}

/// `XRF-001`, `XRF-022`, `XRF-023`, J1.2: code, a backslash, mail, links and unknown names stay text.
#[test]
fn xrf023_some_signs_stay_text() {
    let base = "> [!theorem] {#thm:a}\n> It holds.\n\n";
    for (source, expected) in [
        ("code `@thm:a` here", "@thm:a"),
        ("```text\n@thm:a\n```", "@thm:a"),
        (r"a backslash \@thm:a here", "@thm:a"),
        ("mail to me@thm.org now", "me@thm.org"),
        ("an unknown @thm:nix here", "@thm:nix"),
        ("a [link @thm:a](https://example.org)", "@thm:a"),
    ] {
        let rt = open(&format!("{base}{source}"), Some(rules()), (900.0, 600.0));
        let text = shown(&rt);
        assert!(text.contains(expected), "{source}: {text}");
        // The theorem itself is the only one that reads "Theorem 1".
        assert_eq!(text.matches("Theorem 1").count(), 1, "{text}");
    }
    let rt = open(&format!("{base}So @thm:a."), Some(rules()), (900.0, 600.0));
    assert!(packed(&rt).ends_with("SoTheorem1."), "{}", packed(&rt));
}

/// `XRF-022`, `XRF-041`, J3.1: the host reads which labels are unknown and which stand twice.
#[test]
fn xrf022_faults_of_a_document() {
    let source = "> [!theorem] First {#thm:a}\n> One.\n\n> [!theorem] Second {#thm:a}\n> Two.\n\nSee @thm:a and [@thm:nix; @thm:a].";
    let document = state(source, Some(rules()), &DocumentLimits::default());
    let faults = document.references().faults();
    assert_eq!(faults.len(), 2, "{faults:?}");
    assert!(faults.contains(&ReferenceFault::Twice("thm:a".to_owned())));
    assert!(faults.contains(&ReferenceFault::Unknown("thm:nix".to_owned())));
    assert_eq!(document.references().get("thm:a").unwrap().title, "First");
}

/// `XRF-051`, J1.3: a pressed reference brings its target into view and tells the host.
#[test]
fn xrf051_a_reference_leads_to_its_target() {
    let fill = "Some words that fill a line.\n\n".repeat(80);
    let source =
        format!("See @thm:far now.\n\n{fill}> [!theorem] Far {{#thm:far}}\n> It is here.\n");
    let mut rt = open(&source, Some(rules()), (900.0, 500.0));
    let (x, y) = rt
        .core()
        .find_link("#thm:far")
        .expect("the reference is a link");
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(&mut rt);
    let [DocumentEvent::Link(LinkTarget::Anchor(label))] = &rt.state.events[..] else {
        panic!("{} events", rt.state.events.len());
    };
    assert_eq!(label, "thm:far");
    let words = |t: &Option<String>| t.as_deref().is_some_and(|t| t.contains("It is here."));
    let all = rt.elements();
    let target = all.iter().find(|e| words(&e.text)).expect("the theorem");
    assert!(
        target.rect[1] >= 0.0 && target.rect[1] < 500.0,
        "{:?}",
        target.rect
    );
}

/// `XRF-052`, J1.4: the source stays what the author wrote.
#[test]
fn xrf052_the_source_is_what_was_written() {
    let document = state(PAPER, Some(rules()), &DocumentLimits::default());
    assert_eq!(document.source(), PAPER);
}

/// `XRF-052`: numbers that would make a text too long are left out, and the source is drawn.
#[test]
fn xrf052_numbers_do_not_exceed_a_limit() {
    // "@a" has 2 bytes and "Theorem 1" has 9, so the numbered text is longer than the limit.
    let source = format!(
        "> [!theorem] {{#a}}\n> Words.\n\nSee {}.",
        "@a ".repeat(200)
    );
    let mut limits = DocumentLimits::default();
    let set: fn(&mut DocumentLimits, usize) = |l, n| l.document_bytes = n;
    set(&mut limits, source.len());
    let page = Page {
        kit: Kit::neutral(false),
        document: state(&source, Some(rules()), &limits),
        limits,
        events: Vec::new(),
    };
    let rt = window(page, view, (900.0, 900.0));
    let text = shown(&rt);
    assert!(text.contains("@a @a @a"), "{text}");
    assert_eq!(rt.state.document.source(), source);
}

/// The rules are off: a view draws as if there were none.
#[test]
fn xrf052_without_rules_nothing_is_numbered() {
    let source = "> Words.\n\nSee @thm:a and {#thm:a}.";
    let rt = open(source, None, (900.0, 400.0));
    assert!(shown(&rt).contains("See @thm:a and {#thm:a}."));
    assert!(rt.state.document.references().targets().is_empty());
}

/// `XRF-011`, `XRF-021`, J2: numbers of headings, counts in a section, and German words.
#[test]
fn xrf021_rules_and_words_of_a_document() {
    let source = "# One\n\n> [!theorem] {#a}\n> Words.\n\n# Two {#two}\n\n> [!theorem] {#b}\n> Words.\n\nSee @b and @two.";
    let german = ReferenceMessages::german();
    let rules = ReferenceRules::new(german.words())
        .headings(true)
        .by_section(true);
    let rt = open(source, Some(rules), (900.0, 900.0));
    let all = rt.state.document.references();
    assert_eq!(all.get("a").unwrap().number, "1.1");
    assert_eq!(all.get("b").unwrap().number, "2.1");
    assert_eq!(all.get("two").unwrap().number, "2");
    let text = packed(&rt);
    in_order(&text, &["1", "One", "1.1", "2", "Two", "2.1", "See"]);
    let last = text.rsplit_once("See").unwrap().1;
    in_order(
        last,
        &[
            &format!("{}2.1", german.theorem),
            &format!("{}2", german.section),
        ],
    );
}

/// `XRF-040`: a tag of 40 bytes stands in place of the number, one of 41 does not.
#[test]
fn xrf040_limit_of_a_tag() {
    for (bytes, taken) in [(40, true), (41, false)] {
        let tag = "t".repeat(bytes);
        let source = format!("$$ a = b \\tag{{{tag}}} \\label{{eq:a}} $$");
        let document = state(&source, Some(rules()), &DocumentLimits::default());
        let number = document.references().get("eq:a").map(|t| t.number.clone());
        assert_eq!(
            number.as_deref() == Some(tag.as_str()),
            taken,
            "{bytes}: {number:?}"
        );
    }
}

/// `XRF-040`, J5: hostile documents are read to their end.
#[test]
fn xrf040_hostile_documents_are_read() {
    let theorems: String = (0..2000)
        .map(|i| format!("> [!theorem] {{#t{i}}}\n> See @t{}.\n\n", 1999 - i))
        .collect();
    for source in [
        theorems,
        "{#".repeat(20_000),
        "@".repeat(40_000),
        "[@".repeat(20_000),
        r"\cref{".repeat(8000),
        format!("$${}$$", r"\label{".repeat(3000)),
        "[!".repeat(20_000),
        "@a;".repeat(15_000),
    ] {
        let document = state(&source, Some(rules()), &DocumentLimits::default());
        assert!(document.references().faults().len() <= 100);
        assert_eq!(document.source(), source);
    }
}

/// `XRF-060`, J4: a document for print has the numbers and references as words.
#[test]
fn xrf060_a_printed_document_is_numbered() {
    let printed = PrintDocument::new("Paper")
        .heading(1, "Basics {#sec:a}")
        .text("[!theorem] Unique {#thm:a}\nIt holds.")
        .formula(r"a = b \label{eq:a}")
        .part(PrintPart::Points(vec![
            "by @thm:a".to_owned(),
            r"by \eqref{eq:a}".to_owned(),
        ]))
        .heading(1, "End")
        .text("As @thm:a in @sec:a says.")
        .with_references(&rules().headings(true));
    let [
        PrintPart::Heading { text: first, .. },
        PrintPart::Text(theorem),
        PrintPart::Formula(_),
        PrintPart::Points(points),
        PrintPart::Heading { text: second, .. },
        PrintPart::Text(last),
    ] = printed.parts()
    else {
        panic!("{} parts", printed.parts().len());
    };
    let plain = |t: &str| t.replace('\u{a0}', " ");
    in_order(first, &["1", "Basics"]);
    in_order(second, &["2", "End"]);
    in_order(&plain(theorem), &["Theorem 1", "Unique", "It holds."]);
    assert!(plain(&points[0]).contains("by Theorem 1"), "{points:?}");
    assert!(points[1].contains("by (1)"), "{points:?}");
    in_order(&plain(last), &["As Theorem 1 in", "1", "says."]);
    for text in [first, theorem, second, last] {
        assert!(
            !text.contains("{#") && !text.contains("[!") && !text.contains('@'),
            "{text}"
        );
    }
}

struct Desk {
    kit: Kit,
    editor: BlockEditorState,
}

fn desk(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut layer = Vec::new();
    let editor = BlockEditor::new(|s: &Desk| &s.editor, |s: &mut Desk| &mut s.editor)
        .on_event(|_, _, _| {})
        .build(s, &s.kit, &mut layer);
    let mut all = col().w_full().h_full().child(editor);
    for el in layer {
        all = all.child(el);
    }
    all
}

fn editor(markdown: &str) -> BlockEditorState {
    let mut editor = BlockEditorState::new("b");
    editor.set_references(Some(rules()));
    editor.open_markdown(markdown).unwrap();
    editor
}

/// `XRF-070`, J3.2: the block with the focus shows what was written, every other the numbers and words.
#[test]
fn xrf070_the_block_with_the_focus_shows_its_signs() {
    let editor = editor("> [!theorem] Unique {#thm:a}\n\nSee @thm:a here.\n\nThe end.");
    let ids: Vec<String> = editor
        .document()
        .blocks()
        .iter()
        .map(|b| b.id.0.to_string())
        .collect();
    assert_eq!(ids.len(), 3);
    let kit = Kit::neutral(false);
    let mut rt = window(Desk { kit, editor }, desk, (900.0, 900.0));
    click(&mut rt, &format!("b/text/{}", ids[2]));
    let text = packed(&rt);
    in_order(
        &text,
        &["Theorem1", "Unique", "SeeTheorem1here.", "Theend."],
    );
    assert!(
        !text.contains("@thm:a") && !text.contains("{#thm:a}"),
        "{text}"
    );
    click(&mut rt, &format!("b/text/{}", ids[1]));
    let text = packed(&rt);
    assert!(
        text.contains("See@thm:ahere.") && !text.contains("{#thm:a}"),
        "{text}"
    );
    click(&mut rt, &format!("b/text/{}", ids[0]));
    let text = packed(&rt);
    assert!(text.contains("[!theorem]Unique{#thm:a}"), "{text}");
    assert!(text.contains("SeeTheorem1here."), "{text}");
}

/// `XRF-071`, `XRF-070`, J3.2, J3.3: the editor has the same numbers, and its Markdown holds them all again.
#[test]
fn xrf071_markdown_of_the_editor_keeps_labels() {
    let first = editor(PAPER);
    let document = state(PAPER, Some(rules()), &DocumentLimits::default());
    let all = first.references();
    assert_eq!(targets(&all), targets(document.references()));
    let written = first.document().to_markdown();
    for sign in [
        "{#sec:basics}",
        "[!definition] Group {#def:group}",
        "[!theorem] Unique {#thm:one}",
        "@thm:one",
        "{#tbl:sizes}",
        "{#fig:ship}",
        r"\label{eq:first}",
        r"\tag{N}",
    ] {
        assert!(written.contains(sign), "{sign} is not in {written}");
    }
    assert!(written.to_lowercase().contains("[!proof] @thm:one"));
    let again = editor(&written);
    assert_eq!(targets(&again.references()), targets(&all));
    // Each statement is a quote of its own: no sign stands inside the quote of another.
    let mut before = "";
    for line in written.lines() {
        if line.starts_with("> [!") {
            assert!(!before.starts_with('>'), "{before} / {line}");
        }
        before = line;
    }
}

/// `XRF-040`: a label of 100 letters names its part, a longer one stays as it is written.
#[test]
fn xrf040_limit_of_a_label_of_a_part() {
    for (length, known) in [(100, true), (101, false)] {
        let label = "x".repeat(length);
        let source = format!("> [!theorem] Long {{#{label}}}\n> It holds.");
        let rt = open(&source, Some(rules()), (1600.0, 600.0));
        let named = rt.state.document.references().get(&label).is_some();
        assert_eq!(named, known, "{length}");
        assert_eq!(packed(&rt).contains(&label), !known, "{length}");
    }
}

/// `XRF-070`: a cell with the focus shows what was written, every other cell the numbers and words.
#[test]
fn xrf070_the_cell_with_the_focus_shows_its_signs() {
    let editor = editor(
        "> [!theorem] {#thm:a}\n\n| A | B |\n| --- | --- |\n| by @thm:a here | and @thm:a there |",
    );
    let id = editor.document().blocks()[1].id.0;
    let kit = Kit::neutral(false);
    let mut rt = window(Desk { kit, editor }, desk, (900.0, 900.0));
    for (cell, other) in [
        (
            ["by@thm:ahere", "byTheorem1here"],
            ["and@thm:athere", "andTheorem1there"],
        ),
        (
            ["and@thm:athere", "andTheorem1there"],
            ["by@thm:ahere", "byTheorem1here"],
        ),
    ] {
        let column = usize::from(cell[0].starts_with("and"));
        click(&mut rt, &format!("b/cell/{id}/1/{column}"));
        let text = packed(&rt);
        assert!(text.contains(cell[0]) && !text.contains(cell[1]), "{text}");
        assert!(
            text.contains(other[1]) && !text.contains(other[0]),
            "{text}"
        );
    }
}
