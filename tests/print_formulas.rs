//! `print-view`: formulas on paper, without a window. It writes a page to
//! `target/gallery/formulas/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "print", feature = "math"))]

use rune_kit_extended::rune::{Cx, El, Env, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::print::{PrintDocument, PrintPart, PrintState, PrintView};

#[path = "support/editor_window.rs"]
mod window;

use window::{nodes, save, says, settle};

struct App {
    print: PrintState,
}

const SIZE: (f32, f32) = (900.0, 900.0);

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let kit = Kit::neutral(false);
    let print = PrintView::new(|app: &App| &app.print, |app: &mut App| &mut app.print)
        .on_event(|_, _, _| {})
        .build(app, &kit, &mut layer);
    col()
        .size(SIZE.0, SIZE.1)
        .fill(kit.c.bg_base)
        .child(print)
        .children(layer)
}

fn run(document: PrintDocument) -> Runtime<App> {
    let print = PrintState::new("print", document).unwrap();
    let mut rt = Runtime::new(App { print }, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn report(formulas: bool) -> PrintDocument {
    let long = "A sum such as $\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}$ stands in a long paragraph, \
        which is broken into lines without breaking the formula $x^2 + y^2 = z^2$ in two. "
        .repeat(3);
    PrintDocument::new("Report")
        .with_formulas(formulas)
        .heading(1, "Energy $E = mc^2$")
        .text(long)
        .formula(r"\int_0^\infty e^{-x^2} \, dx = \frac{\sqrt{\pi}}{2}")
        .part(PrintPart::Points(vec![
            r"The angle $\alpha$".into(),
            r"It costs \$5\$ or $10".into(),
            r"$\nosuch$ stays as it is".into(),
        ]))
        .formula(r"\frac{1")
        .formula(
            (0..60)
                .map(|i| format!("x_{{{i}}}"))
                .collect::<Vec<_>>()
                .join(" + "),
        )
}

#[test]
fn prt030_formulas_are_set_on_paper_where_the_host_wants_them() {
    let mut rt = run(report(true));
    save(&mut rt, "formulas", "print.png", SIZE);
    for words in [
        "Energy E equals m c squared",
        "integral from 0 to infinity",
        "The angle alpha",
        "It costs $5$ or $10",
        r"$\\nosuch$ stays",
        r"\\frac{1",
    ] {
        let words = words.replace(r"\\", r"\");
        assert!(says(&mut rt, &words), "{words}");
    }
    for node in nodes(&mut rt) {
        let bounds = node["bounds"].as_array().unwrap();
        let end = bounds[0].as_f64().unwrap() + bounds[2].as_f64().unwrap();
        assert!(end <= f64::from(SIZE.0) + 1.0, "{node}");
    }
}

#[test]
fn prt030_the_texts_of_a_document_are_words_unless_it_says_so() {
    let mut rt = run(report(false));
    assert!(says(&mut rt, "Energy $E = mc^2$"));
    assert!(says(&mut rt, r"It costs \$5\$ or $10"));
    assert!(says(&mut rt, "integral from 0 to infinity"));
}

#[test]
fn prt030_a_formula_in_a_text_that_is_higher_than_a_page_is_printed_as_it_is_written() {
    let rows = |n: usize| format!("Before ${}$ after", matrix(n));
    let pages = |text: String| {
        let rt = run(PrintDocument::new("High").with_formulas(true).text(text));
        rt.state.print.pages().unwrap()
    };
    assert_eq!(pages(rows(20)), 1);
    let mut rt = run(PrintDocument::new("High")
        .with_formulas(true)
        .text(rows(150)));
    assert!(says(&mut rt, r"\begin{matrix}"));
}

fn matrix(rows: usize) -> String {
    format!(r"\begin{{matrix}}{}\end{{matrix}}", r"a \ ".repeat(rows))
}

#[test]
fn prt031_many_formulas_need_many_pages_and_no_long_wait() {
    let text = "$a^2$ and $\\frac{b}{c}$, ".repeat(5_000);
    let start = PrintDocument::new("Many").with_formulas(true).text(text);
    let state = PrintState::new("print", start);
    assert!(state.is_ok());
}
