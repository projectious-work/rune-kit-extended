//! `document-viewer@v4` with the feature `math`: `DOC-030` to `DOC-034`, J5.

use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::rune::{Cx, El, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{
    DocumentLimits, DocumentSearch, DocumentState, DocumentView,
};
use rune_kit_extended::view::math::math_words;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::tokens::DocumentTokens;

use crate::common::{copied_by, high, light, page, rest, shows, window};
use crate::support;

struct Reader {
    doc: DocumentState,
    kit: Kit,
}

fn view(s: &Reader, _: &mut Cx<Reader>) -> El {
    let search = DocumentSearch::new(|s: &mut Reader| &mut s.doc).build(&s.doc, &s.kit);
    let document: DocumentView<Reader> = DocumentView::new();
    page(vec![
        high(search, 56.0),
        rest(document.build(&s.doc, &s.kit)),
    ])
}

fn open(source: &str) -> Runtime<Reader> {
    open_in(source, light())
}

fn open_in(source: &str, kit: Kit) -> Runtime<Reader> {
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default())
        .expect("the source is within the limits");
    window(Reader { doc, kit }, view)
}

/// What a voice says for the formula.
fn said(tex: &str, style: MathStyle) -> String {
    let formula = Formula::parse(tex, style).unwrap_or_else(|_| panic!("{tex} is a formula"));
    math_words(&formula, &light())
}

fn is_said(rt: &mut Runtime<Reader>, words: &str) -> bool {
    support::nodes(rt)
        .iter()
        .any(|n| n["name"].as_str().is_some_and(|name| name.contains(words)))
}

/// The rectangle of the smallest element that is named by these words.
fn place(rt: &Runtime<Reader>, words: &str) -> [f32; 4] {
    let all = rt.elements().into_iter().filter(|e| {
        e.accessible_name
            .as_deref()
            .is_some_and(|n| n.trim() == words)
            && e.rect[2] > 0.0
    });
    all.min_by(|a, b| a.rect[2].total_cmp(&b.rect[2]))
        .unwrap_or_else(|| panic!("nothing is named {words}"))
        .rect
}

/// `DOC-030`, J5.1: formulas are set in a paragraph, a heading, a list, a quote and a table, and a voice
/// says their words.
#[test]
fn doc030_a_formula_is_set_wherever_text_stands() {
    let source = "# Head $b^2$\n\nPara $a^2$ and \\(c^2\\) end.\n\n- item $d^2$\n\n> quote $e^2$\n\n| T |\n|---|\n| cell $f^2$ |\n";
    let mut rt = open(source);
    for letter in ['a', 'b', 'c', 'd', 'e', 'f'] {
        let tex = format!("{letter}^2");
        let words = said(&tex, MathStyle::Text);
        assert!(is_said(&mut rt, &words), "{words} is said");
        assert!(!shows(&rt, &format!("${tex}$")), "{tex} is not source");
    }
    assert!(!shows(&rt, "\\(c^2\\)"));
}

/// `DOC-030`, J5.1: each form of a formula of its own is set, and stands centered in the width of the
/// text.
#[test]
fn doc030_a_formula_of_its_own_stands_centered_on_its_line() {
    for source in ["$$x^2+y$$", "\\[x^2+y\\]", "```math\nx^2+y\n```"] {
        let text = format!("{}\n\n{source}\n\nend", "many words in a line ".repeat(30));
        let mut rt = open(&text);
        let words = said("x^2+y", MathStyle::Display);
        assert!(is_said(&mut rt, &words), "{source} is set");
        let all = rt.elements();
        let paragraph = all
            .iter()
            .find(|e| e.text.as_deref().is_some_and(|t| t.contains("many words")))
            .expect("the paragraph is drawn")
            .rect;
        let formula = place(&rt, &words);
        let middle = |r: [f32; 4]| r[0] + r[2] / 2.0;
        assert!(
            (middle(formula) - middle(paragraph)).abs() < 12.0,
            "{source}: {formula:?} in {paragraph:?}"
        );
        assert!(formula[1] >= paragraph[1] + paragraph[3] - 1.0);
    }
}

/// `DOC-031`, J5.1: an amount, code and a formula that cannot be read stay as they are written.
#[test]
fn doc031_what_is_no_formula_stays_as_it_is_written() {
    let mut rt = open("It costs $5 to $10 now.\n\nSee `$g^2$` here.\n\nA broken $\\frac{a$ one.");
    assert!(shows(&rt, "$5 to $10"));
    assert!(shows(&rt, "$g^2$"));
    assert!(shows(&rt, "$\\frac{a$"));
    assert!(!is_said(&mut rt, &said("g^2", MathStyle::Text)));
}

/// `DOC-031`, J5.2: when the host turns formulas off, their source is drawn; turned on they are set again.
#[test]
fn doc031_without_formulas_their_source_is_drawn() {
    let mut rt = open("Para $a^2$ end.");
    rt.state.doc.set_formulas(false);
    support::settle(&mut rt);
    assert!(shows(&rt, "$a^2$"));
    rt.state.doc.set_formulas(true);
    support::settle(&mut rt);
    assert!(!shows(&rt, "$a^2$"));
}

/// `DOC-032`, J5.2: a word in a set formula gives no match, the one beside it does; with the formulas off
/// both count. The copy of the source has each formula as it is written.
#[test]
fn doc032_search_counts_what_it_can_mark() {
    let source = "The rate is $\\text{rate}+1$ today.";
    let mut rt = open(source);
    rt.state.doc.set_query("rate");
    assert_eq!(rt.state.doc.matches(), 1);
    rt.state.doc.set_formulas(false);
    rt.state.doc.set_query("rate");
    assert_eq!(rt.state.doc.matches(), 2);
    rt.state.doc.set_formulas(true);
    support::settle(&mut rt);
    let name = light().ext::<Messages>().into_owned().document_copy;
    let all = copied_by(&mut rt, |rt| rt.click_by_role("button", &name));
    assert_eq!(all, source);
}

fn column(width: f32) -> Kit {
    let kit = light();
    let mut tokens = kit.ext::<DocumentTokens>().into_owned();
    tokens.content_width = width;
    kit.with_ext(tokens)
}

/// Whether something with these words in it can be scrolled sideways.
fn scrolls(rt: &Runtime<Reader>, words: &str) -> bool {
    let all = rt.elements();
    let named = all.iter().position(|e| {
        e.accessible_name
            .as_deref()
            .is_some_and(|n| n.trim() == words)
            && e.rect[2] > 0.0
    });
    let mut at = named;
    while let Some(index) = at {
        if all[index].scroll_axes[0] {
            return true;
        }
        at = all[index].parent;
    }
    false
}

const LONG: &str = "a+b+c+d+e+f+g+h+k+l+m+n+p+q+r+s";

/// `DOC-033`, J5.3: a formula in a line that is a little wider than its column becomes smaller and fits;
/// one that would need less than `smallest`, 0.7, of its size keeps that share and scrolls.
#[test]
fn doc033_a_wide_formula_in_a_line_shrinks_and_then_scrolls() {
    let source = format!("${LONG}$");
    let words = said(LONG, MathStyle::Text);
    let natural = place(&open(&source), &words)[2];
    assert!(natural > 100.0, "the formula is {natural} wide");
    let rt = open_in(&source, column(natural * 0.85));
    let width = place(&rt, &words)[2];
    assert!(width <= natural * 0.85 + 1.0, "{width} fits");
    assert!(width >= natural * 0.69);
    assert!(!scrolls(&rt, &words), "nothing has to scroll");
    let rt = open_in(&source, column(natural * 0.5));
    assert!(scrolls(&rt, &words), "the rest is reached by scrolling");
}

/// `DOC-033`, J5.3: a wide formula of its own scrolls within the column.
#[test]
fn doc033_a_wide_formula_of_its_own_scrolls() {
    let words = said(LONG, MathStyle::Display);
    let source = format!("$${LONG}$$");
    let natural = place(&open(&source), &words)[2];
    let rt = open_in(&source, column(natural * 0.4));
    assert!(scrolls(&rt, &words));
}

/// `DOC-034`, J5.4: `together` allows 2,000 formulas; with one more all show their source, and the
/// document is not refused.
#[test]
fn doc034_above_two_thousand_formulas_all_show_their_source() {
    let source = |count: usize| {
        (0..count).fold(String::from("first $z^2$\n\n"), |mut all, n| {
            all.push_str("$a$ ");
            if n % 20 == 19 {
                all.push_str("\n\n");
            }
            all
        })
    };
    let mut rt = open(&source(1_999));
    assert!(!shows(&rt, "$z^2$"), "2,000 formulas are set");
    let limits = DocumentLimits::default();
    rt.state
        .doc
        .set_source(source(2_000), &limits)
        .expect("it is not refused");
    support::settle(&mut rt);
    assert!(shows(&rt, "$z^2$"));
}

/// `DOC-034`: the same above 65,536 bytes of formulas. 200 formulas with 301 letters are 60,200 bytes, 230
/// of them 69,230.
#[test]
fn doc034_above_their_bytes_all_formulas_show_their_source() {
    let source = |count: usize| {
        let one = format!("$a{}$\n\n", "+b".repeat(150));
        format!("first $z^2$\n\n{}", one.repeat(count))
    };
    let rt = open(&source(200));
    assert!(!shows(&rt, "$z^2$"));
    let rt = open(&source(230));
    assert!(shows(&rt, "$z^2$"));
}
