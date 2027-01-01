//! Code of TikZ as people paste it, what is left out of it, and code that wants too much.

use super::super::parts::helps;
use super::super::tests::{measure, number};
use super::*;
use crate::model::drawing::{
    Dash, Drawing, MOST_NOTATION_BYTES, Mark, Picture, Sketch, Spacing, Tip, Tone,
};

const AUTOMATON: &str = r"
\documentclass{article}
\usepackage{tikz} % 100% needed
\usetikzlibrary{automata, positioning}
\begin{document}
It costs 5\,\$ } and more.
\begin{figure}
\centering
\begin{tikzpicture}[shorten >=1pt, node distance=2cm, on grid, auto]
  \node[state, initial] (q0) {$q_0$};
  \node[state] (q1) [above right=of q0] {$q_1$};
  \node[state, accepting] (q2) [below right=of q1] {$q_2$};
  \path[->]
    (q0) edge node {0} (q1)
         edge [bend right] node [swap] {1} (q2)
    (q1) edge [loop above] node {1} ()
         edge node {0} (q2);
\end{tikzpicture}
\end{figure}
\end{document}
";

fn drawn(tikz: &Tikz) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    tikz.sketch(&mut pen);
    pen.finish()
}

fn good(text: &str) -> Drawing {
    let tikz = Tikz::parse(text).unwrap();
    let left: Vec<_> = tikz
        .left_out()
        .iter()
        .map(|e| (&text[e.at.clone()], e.words))
        .collect();
    assert_eq!(left, [], "{text}");
    drawn(&tikz)
}

/// The lines of a drawing, each from its first to its last point.
fn ends(drawing: &Drawing) -> Vec<[i32; 4]> {
    let whole = |p: &[f32; 2]| p.map(|v| v.round() as i32);
    let lines = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Line { points, .. } => {
            let ([a, b], [c, d]) = (whole(&points[0]), whole(&points[points.len() - 1]));
            Some([a, b, c, d])
        }
        _ => None,
    });
    lines.collect()
}

fn names(drawing: &Drawing) -> Vec<&str> {
    drawing.parts().iter().map(|p| p.name.as_str()).collect()
}

fn left_out(text: &str) -> Vec<&str> {
    let tikz = Tikz::parse(text).unwrap();
    tikz.left_out()
        .iter()
        .map(|e| &text[e.at.clone()])
        .collect()
}

#[test]
fn a_document_shows_its_first_picture() {
    let text = AUTOMATON.replace("node {1} ()", "node {1} (q1)");
    let drawing = good(&text);
    let names = names(&drawing);
    for name in [
        "$q_0$",
        "start",
        "$q_0$ to $q_1$",
        "$q_1$ to $q_1$",
        "$q_1$ to $q_2$",
    ] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    assert!(
        drawing.summary().starts_with("Nodes: 8, lines: 4"),
        "{}",
        drawing.summary()
    );
}

#[test]
fn places_are_counted_as_tikz_does() {
    // One centimeter is 40 points.
    let cm = |text: &str, want: [i32; 4]| assert_eq!(ends(&good(text)), [want], "{text}");
    cm(r"\draw (0,0) -- (2,1);", [0, 40, 80, 0]);
    cm(r"\draw (0,0) -- ++(1,0) -- +(0,1);", [0, 40, 40, 0]);
    cm(r"\draw (0,0) -- (0:2cm);", [0, 0, 80, 0]);
    cm(r"\draw[scale=2] (0,0) -- (1,0);", [0, 0, 80, 0]);
    cm(r"\draw[rotate=90] (0,0) -- (1,0);", [0, 40, 0, 0]);
    cm(r"\draw[xshift=3cm,x=5mm] (0,0) -- (2,0);", [0, 0, 40, 0]);
    cm(r"\draw (0,0) -| (1,1);", [0, 40, 40, 0]);
    cm(r"\draw (0,0) arc (180:0:0.5);", [0, 20, 40, 20]);
    cm(
        r"\coordinate (a) at (0,0); \coordinate (b) at (2,0); \draw (a) -- ($(a)!0.5!(b)$);",
        [0, 0, 40, 0],
    );
    cm(
        r"\coordinate (a) at (0,1); \coordinate (b) at (2,0); \draw (b) -- (a |- b);",
        [80, 0, 0, 0],
    );
    cm(r"\def\r{2} \draw (0,0) -- (\r,0);", [0, 0, 80, 0]);
    cm(
        r"\pgfmathsetmacro{\r}{sqrt(4)} \draw (0,0) -- (\r/2,0);",
        [0, 0, 40, 0],
    );
    cm(
        r"\draw plot[domain=0:2, samples=3] (\x,{2*\x-2*\x});",
        [0, 0, 80, 0],
    );
}

#[test]
fn lines_end_at_the_outline_of_nodes() {
    let text = r"\node[draw, minimum size=1cm] (a) {}; \node[draw, circle, minimum size=1cm] (b) at (3,0) {};
        \draw[->] (a) -- (b);";
    let drawing = good(text);
    assert_eq!(ends(&drawing), [[40, 20, 120, 20]]);
    let Some(Mark::Line { stroke, .. }) = drawing.marks().last() else {
        panic!("no line");
    };
    assert_eq!(stroke.tips, [Tip::None, Tip::Arrow]);
    // A node beside another one begins where the distance ends.
    let text = r"\node[draw, minimum size=1cm] (a) {}; \node[draw, minimum size=1cm] [right=1cm of a] (b) {};
        \draw (a.east) -- (b.west);";
    assert_eq!(ends(&good(text)), [[40, 20, 80, 20]]);
}

#[test]
fn a_loop_repeats_with_all_its_values() {
    let count = |text: &str| ends(&good(text)).len();
    assert_eq!(
        count(r"\foreach \x in {0,0.5,...,2} \draw (\x,0) -- (\x,1);"),
        5
    );
    assert_eq!(
        count(r"\foreach \x in {3,...,1} { \draw (\x,0) -- (\x,1); }"),
        3
    );
    assert_eq!(
        count(r"\foreach \x in {1,2} \foreach \y in {1,...,3} { \draw (\x,\y) -- +(1,0); }"),
        6
    );
    let text = r"\foreach \n/\t [count=\i, evaluate=\i as \y using \i*2] in {a/One, b/Two}
        \node (\n) at (\i,\y) {\t\ \y}; \draw (a) -- (b);";
    assert_eq!(names(&good(text)), ["One 2", "Two 4", "One 2 to Two 4"]);
    let text = r"\foreach \p in {(0,0),(1,1)} \fill \p circle (2pt);";
    assert_eq!(good(text).marks().len(), 2);
    let text = r"\foreach \c in {a,...,d} \node at (0,0) {\c};";
    assert_eq!(names(&good(text)), ["a", "b", "c", "d"]);
}

#[test]
fn styles_and_colors_become_those_of_the_library() {
    let text = r"\begin{tikzpicture}[box/.style={draw=blue!50!black, fill=blue!20}, every node/.style={box}]
        \tikzset{wire/.style={red, dashed, very thick}}
        \node (a) {A}; \begin{scope}[green] \draw[wire] (0,1) -- (2,1); \draw (0,2) -- (2,2); \end{scope}
        \end{tikzpicture}";
    let drawing = good(text);
    let strokes = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Line { stroke, .. } => Some((stroke.tone, stroke.dash)),
        _ => None,
    });
    let strokes: Vec<_> = strokes.collect();
    assert_eq!(
        strokes,
        [(Tone::Bad, Dash::Dashed), (Tone::Good, Dash::Solid)]
    );
    let Some(Mark::Box { paint, .. }) = drawing.marks().first() else {
        panic!("no node");
    };
    let fill = paint.fill.unwrap();
    assert_eq!(
        (fill.tone, fill.share, fill.clear),
        (Tone::Series(0), 0.2, false)
    );
    assert_eq!(
        paint.outline.unwrap().tone,
        Tone::Toward { series: 0, ink: 50 }
    );
}

#[test]
fn texts_of_tex_are_read() {
    let said = |text: &str| names(&good(&format!("\\node {{{text}}};"))).join("|");
    assert_eq!(said(r"\textbf{A} \& B~--- 5\,\%"), "A & B\u{a0}— 5 %");
    assert_eq!(said(r#"M\"uller \'{e}"#), "Müller é");
    assert_eq!(said(r"costs \$5"), "costs $5");
    assert_eq!(said(r"\textcolor{red}{A}"), "A");
    assert_eq!(said(r"costs \$5 or $x$"), r"costs \$5 or $x$");
    let lines = good(r"\node[align=left] {one \\ two};");
    assert_eq!(lines.marks().len(), 2);
    let lines = good(r"\node[draw, text width=1cm] {one two three};");
    assert_eq!(lines.marks().len(), 4);
}

#[test]
fn what_is_not_known_is_named_and_the_rest_is_drawn() {
    let line = r"\draw (0,0) -- (1,0);";
    for (code, place) in [
        (r"\draw[wobbly, thick] (0,1) -- (1,1);", "wobbly"),
        (r"\draw (0,1) sin (1,1);", "sin"),
        (r"\clip (0,0) rectangle (1,1);", "\\clip"),
        (r"\darw (0,0) -- (1,1);", "\\darw"),
        (r"\draw (nowhere) -- (1,1);", "nowhere"),
        (r"\node[star, draw] {A};", "star"),
        (r"\begin{axis} \addplot {x}; \end{axis}", "axis"),
        (r"\draw (1,1", ""),
    ] {
        let text = format!("{line} {code}");
        if place.is_empty() {
            assert!(Tikz::parse(&text).is_err());
            continue;
        }
        assert_eq!(left_out(&text), [place], "{code}");
    }
    let picture = format!(r"\begin{{tikzpicture}} {line} \end{{tikzpicture}} Text.");
    assert_eq!(left_out(&picture), [""; 0]);
    assert_eq!(
        left_out(&(picture.clone() + &picture)),
        ["\\begin{tikzpicture}"]
    );
    // A loop names it once, where it stands.
    let text = r"\foreach \x in {1,2,3} { \draw[odd=\x] (\x,0) -- (\x,1); }";
    assert_eq!(left_out(text), ["odd=\\x"]);
    let tikz = Tikz::parse(text).unwrap();
    assert_eq!(drawn(&tikz).summary(), "Nodes: 0, lines: 3, left out: 1");
}

#[test]
fn a_mistake_has_its_place() {
    for (text, at, words) in [
        (
            r"\draw (0,0) -- (1,1)",
            5..5,
            "A path ends with a semicolon.",
        ),
        (
            r"\draw (0,0 -- (1,1);",
            6..7,
            "Nothing closes this bracket.",
        ),
        (
            r"\begin{scope} \draw (0,0) -- (1,1);",
            7..12,
            "Nothing ends this environment.",
        ),
        ("", 0..0, NOTHING),
    ] {
        let error = Tikz::parse(text).unwrap_err();
        assert_eq!((error.at, error.words), (at, words), "{text}");
    }
    let long = " ".repeat(MOST_TIKZ_BYTES + 1);
    assert!(Tikz::parse(&long).is_err());
    const { assert!(MOST_TIKZ_BYTES <= MOST_NOTATION_BYTES) };
}

/// Each of these asks for more than a picture needs, in another way.
pub(super) fn greedy() -> Vec<String> {
    let nested = |depth: usize, inner: &str| {
        let mut text = String::new();
        for at in 0..depth {
            let name = char::from(b'a' + at as u8);
            text.push_str(&format!("\\foreach \\{name} in {{1,...,1000}} "));
        }
        text + inner
    };
    let chain = |first: &str, next: &dyn Fn(char, char) -> String| {
        let steps = ('a'..='y').zip('b'..='z');
        first.to_owned() + &steps.map(|(a, b)| next(a, b)).collect::<String>()
    };
    vec![
        r"\foreach \x in {1,...,1000000000} \draw (0,0) -- (1,1);".into(),
        nested(5, r"\draw (0,0) -- (1,1);"),
        nested(3, r"\path (0,0);"),
        nested(2, "{}"),
        chain(r"\def\a{xxxxxxxxxx}", &|a, b| {
            format!(r"\def\{b}{{\{a}\{a}\{a}}}")
        }) + r"\node {\z};",
        chain(r"\tikzset{a/.style={draw}}", &|a, b| {
            format!(r"\tikzset{{{b}/.style={{{a},{a},{a}}}}}")
        }) + r"\draw[z] (0,0) -- (1,1);",
        r"\tikzset{a/.style={a}} \draw[a] (0,0) -- (1,1);".into(),
        r"\tikzset{a/.style={b}, b/.style={a}} \draw[a] (0,0) -- (1,1);".into(),
        r"\draw[step=0.000001] (0,0) grid (10000,10000);".into(),
        r"\foreach \x in {1,...,900} \draw plot[samples=2000] (\x,{sin(\x)});".into(),
        r"\foreach \x in {1,...,900} \draw (0,0) circle (1000);".into(),
        "{".repeat(50_000) + &"}".repeat(50_000),
        r"\begin{scope}".repeat(3_000) + &r"\end{scope}".repeat(3_000),
        r"\foreach \x in {1} ".repeat(5_000) + r"\draw (0,0) -- (1,1);",
        format!(r"\draw (0,0) -- ({}1,1);", "(".repeat(90_000)),
        format!(r"\draw {};", "[".repeat(90_000)),
        format!(r"\draw {};", "($".repeat(40_000)),
        format!(r"\draw (0,0) -- {};", "([a]".repeat(20_000)),
        format!(r"\node {{{}}};", r"a\\".repeat(30_000)),
    ]
}

/// Without limits none of them would end.
#[test]
fn greedy_code_ends_soon() {
    for text in greedy() {
        if let Ok(tikz) = Tikz::parse(&text) {
            let _ = drawn(&tikz);
        }
    }
}

#[test]
fn the_drawing_says_when_it_is_too_much() {
    for (text, words) in [
        (
            r"\foreach \x in {1,...,1001} \draw (0,0) -- (1,1);",
            TOO_MUCH,
        ),
        (
            r"\tikzset{a/.style={a}} \draw[a] (0,0) -- (1,1);",
            "These styles lie too deep within each other.",
        ),
    ] {
        assert_eq!(Tikz::parse(text).unwrap_err().words, words, "{text}");
    }
    assert!(Tikz::parse(r"\foreach \x in {1,...,1000} \draw (0,0) -- (1,1);").is_ok());
}

/// Changes texts at places that a simple series of numbers gives.
#[test]
fn no_text_stops_the_reader() {
    let text = AUTOMATON.to_owned()
        + &greedy()[0].replace("1000000000", "3")
        + r#"\draw (0,0) .. controls (1,1) and +(1,0) .. ($(1,2)!0.3!90:(3,4)$) to["é"', out=30] (a.30);"#;
    let parts = [
        "\\",
        "{",
        "}",
        "[",
        "]",
        "(",
        ")",
        ";",
        ",",
        "$",
        "\"",
        "é",
        "\\x",
        "%",
        "!",
        "/",
        ":",
        "=",
        "-",
        "...",
        "0",
        "1e9",
        "node",
        " of ",
        "++",
        "\\foreach",
        "\\begin{scope}",
        "\r",
        "'",
        "#",
    ];
    let mut seed = 7_u64;
    let mut next = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below as u64) as usize
    };
    for _ in 0..3_000 {
        let mut text = text.clone();
        if next(2) == 0 {
            // Without the document around it, the picture is read by another way.
            text = text[text.find("\\node").unwrap()..text.find("\\end").unwrap()].to_owned();
        }
        for _ in 0..1 + next(4) {
            let a = text.floor_char_boundary(next(text.len() + 1));
            let b = text.floor_char_boundary((a + next(12)).min(text.len()));
            let part = parts[next(parts.len())];
            text.replace_range(a..b.max(a), part);
        }
        match Tikz::parse(&text) {
            Ok(tikz) => {
                for error in tikz.left_out() {
                    assert!(text.get(error.at.clone()).is_some(), "{error:?} in {text}");
                }
                let _ = drawn(&tikz);
            }
            Err(error) => assert!(text.get(error.at.clone()).is_some(), "{error:?} in {text}"),
        }
        let caret = text.floor_char_boundary(next(text.len() + 1));
        let _ = Tikz::suggest(&text, caret, &str::to_owned);
    }
}

#[test]
fn the_help_and_the_options_can_be_read() {
    let text = "\\begin{tikzpicture}[thick]\n  \\node[draw=red] (a) at (0,0) {A};\n  \\draw[->] (a) -- (2,1) node[above] {b};\n\\end{tikzpicture}\n";
    helps(text, str::to_owned, Tikz::suggest, Tikz::hints, |text| {
        Tikz::parse(text).map(|_| ())
    });
    for hint in Tikz::hints(&str::to_owned) {
        assert_eq!(left_out(&hint.insert.unwrap()), [""; 0]);
    }
}

#[test]
fn the_caret_gets_what_fits_there() {
    let offered = |marked: &str| super::super::parts::offered(marked, Tikz::suggest);
    assert!(offered("¦").contains(&"\\draw".to_owned()));
    assert!(offered("\\draw (0,0) -- (1,1);\n\\no¦").contains(&"\\node".to_owned()));
    assert!(offered("\\draw (0,0) ¦").contains(&"--".to_owned()));
    assert!(offered("\\draw[thick, da¦").contains(&"dashed".to_owned()));
    assert_eq!(offered("\\draw[fill=b¦")[0], "black");
    assert_eq!(offered("\\node (one) {A}; \\draw (¦"), ["one"]);
    assert_eq!(offered("\\node (one) {A}; \\node[right=of ¦"), ["one"]);
    assert!(offered("\\node {A ¦").is_empty());
    assert!(offered("% \\dr¦").is_empty());
}
