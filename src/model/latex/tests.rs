use super::*;

fn kinds(log: &str) -> Vec<(LatexNoteKind, Option<String>, Option<usize>, String)> {
    let notes = read_latex_log(log).into_iter();
    notes.map(|n| (n.kind, n.file, n.line, n.words)).collect()
}

#[test]
fn ltx001_a_log_gives_errors_and_warnings_with_their_places() {
    let log = "\
This is pdfTeX, Version 3.14 (TeX Live 2026) (preloaded format=pdflatex)
(./main.tex
LaTeX2e <2025-11-01>
(/usr/share/texlive/article.cls
Document Class: article 2025/01/22 v1.4n Standard LaTeX document class
) (./parts/one.tex
! Undefined control sequence.
l.7 We \\hope
           that it works.
The control sequence at the end of the top line

Overfull \\hbox (12.3pt too wide) in paragraph at lines 10--12
[]\\OT1/cmr/m/n/10 words
) [1{/var/map}]

LaTeX Warning: Reference `eq:one' on page 1 undefined on input line 20.

Package hyperref Warning: Token not allowed in a PDF string (Unicode):
(hyperref)                removing `math shift' on input line 22.

./main.tex:31: LaTeX Error: Environment itemise undefined.

See the LaTeX manual or LaTeX Companion for explanation.
l.31 \\begin{itemise}

LaTeX Warning: There were undefined references.
)";
    let text = |words: &str| Some(words.to_owned());
    use LatexNoteKind::{Error, Layout, Warning};
    let found = kinds(log);
    let places: Vec<_> = found.iter().map(|n| (n.0, n.1.clone(), n.2)).collect();
    assert_eq!(
        places,
        [
            (Error, text("parts/one.tex"), Some(7)),
            (Layout, text("parts/one.tex"), Some(10)),
            (Warning, text("main.tex"), Some(20)),
            (Warning, text("main.tex"), Some(22)),
            (Error, text("main.tex"), Some(31)),
            (Warning, text("main.tex"), None),
        ]
    );
    assert_eq!(found[0].3, "Undefined control sequence.");
    assert!(
        found[3]
            .3
            .ends_with("removing `math shift' on input line 22.")
    );
    let notes = read_latex_log(log);
    assert_eq!(notes[0].near.as_deref(), Some("\\hope"));
    assert_eq!(notes[4].near.as_deref(), Some("\\begin{itemise}"));
}

#[test]
fn ltx002_broken_lines_are_joined_and_any_text_is_a_log() {
    let name = "a".repeat(70);
    let whole = format!("LaTeX Warning: Reference `{name}' on page 1 undefined on input line 123.");
    let (first, second) = whole.split_at(79);
    assert_eq!(kinds(&format!("{first}\n{second}\n"))[0].2, Some(123));
    for odd in [
        "",
        ")))(((",
        "! ",
        "l.",
        "é:1:",
        "a.tex:1",
        ":::",
        "! x\nl.99999999999999999999999",
    ] {
        let _ = read_latex_log(odd);
    }
    let many: String = (0..3_000)
        .map(|n| format!("x.tex:{n}: bad {n}\n"))
        .collect();
    assert_eq!(read_latex_log(&many).len(), LATEX_NOTES);
}

/// Two pages with two lines of text on the first one; a unit is a point of the page.
fn sync() -> PageSync {
    let text = "\
SyncTeX Version:1
Input:1:/work/./main.tex
Input:2:/work/parts/one.tex
Output:pdf
Magnification:1000
Unit:65782
X Offset:0
Y Offset:0
Content:
!100
{1
[1,1:0,800:600,800,0
(1,5:100,100:200,10,2
x1,4:110,=
g1,5:200,100
)
(1,5:100,120:200,10,2
x1,5:110,120
x2,3:250,120
)
]
}1
{2
[1,9:0,800:600,800,0
(2,8:100,400:200,10,2
h2,8:100,400:50,10,0
)
]
}2
Postamble:
Count:8
";
    PageSync::parse(text).unwrap()
}

#[test]
fn ltx010_a_line_leads_to_its_place_and_back() {
    let (sync, sizes) = (sync(), [[600.0, 800.0]; 2]);
    assert_eq!(sync.files(), ["/work/main.tex", "/work/parts/one.tex"]);
    let place = sync.place("main.tex", 4, &sizes).unwrap();
    assert_eq!((place.page, place.areas.len()), (0, 1));
    let [x, y, w, h] = place.areas[0];
    assert!((x * 600.0 - 100.0).abs() < 0.1 && (y * 800.0 - 90.0).abs() < 0.1);
    assert!((w * 600.0 - 200.0).abs() < 0.1 && (h * 800.0 - 12.0).abs() < 0.1);
    // Both lines of text have words of this one.
    assert_eq!(sync.place("./main.tex", 5, &sizes).unwrap().areas.len(), 2);
    // A comment before line 4 leads to what comes next.
    assert_eq!(sync.place("main.tex", 2, &sizes), Some(place));
    assert_eq!(sync.place("parts/one.tex", 8, &sizes).unwrap().page, 1);
    assert_eq!(sync.place("ain.tex", 4, &sizes), None);
    let at = |page: usize, x: f32, y: f32| {
        let found = sync
            .source(page, [x / 600.0, y / 800.0], [600.0, 800.0])
            .unwrap();
        (found.file, found.line)
    };
    let (main, one) = (
        "/work/main.tex".to_owned(),
        "/work/parts/one.tex".to_owned(),
    );
    assert_eq!(at(0, 130.0, 98.0), (main.clone(), 4));
    assert_eq!(at(0, 260.0, 118.0), (one.clone(), 3));
    assert_eq!(at(0, 20.0, 700.0), (main, 5));
    assert_eq!(at(1, 120.0, 396.0), (one, 8));
    assert_eq!(sync.source(7, [0.5, 0.5], [600.0, 800.0]), None);
}

#[test]
fn ltx011_another_file_is_refused_and_odd_lines_are_left_out() {
    assert!(PageSync::parse("%PDF-1.7").is_err());
    let odd = "SyncTeX Version:1\nInput:x:\nContent:\n{1\n(1,2\n(\n)\n)\n)\nx9,9:1,1\n(9,9:1,1:1,1,1\nx-1,-1:5,5\n}é\n";
    let sync = PageSync::parse(odd).unwrap();
    assert_eq!(sync.source(0, [0.5, 0.5], [600.0, 800.0]), None);
    assert_eq!(sync.place("a.tex", 1, &[[600.0, 800.0]]), None);
    assert_eq!(sync.place("a.tex", 1, &[]), None);
}

#[test]
fn ltx020_what_stays_open_is_found() {
    use LatexFaultKind::{LooseBrace, LooseEnd, OpenBrace, OpenEnvironment, OpenFormula, OtherEnd};
    let good = [
        r"\documentclass{article} \begin{document} Cost: 5\$ \{ % } $ \end",
        "\\newenvironment{box}{\\begin{center}}{\\end{center}}\n\\def\\a#1{\\begin{b}} x",
        "\\begin{verbatim} } $ \\end{x} \\end{verbatim} \\verb|}$| \\verb*+{+",
        "$a$ $$b\n\nc$$ \\(d\\) \\[e\\] \\begin{align*} a &= b \\\\ \\end{align*}",
    ];
    for text in &good[1..] {
        assert_eq!(check_latex(text), None, "{text}");
    }
    let name = |words: &str| words.to_owned();
    for (text, kind, at) in [
        (good[0], OpenEnvironment(name("document")), 24..40),
        ("a {b", OpenBrace, 2..3),
        ("a} b", LooseBrace, 1..2),
        ("\\begin{x} {a \\end{x}", OpenBrace, 10..11),
        ("\\end{x}", LooseEnd(name("x")), 0..7),
        ("one $a\n\ntwo $b$", OpenFormula, 4..5),
        ("\\[ x", OpenFormula, 0..2),
        ("\\) x", OpenFormula, 0..2),
        (
            "\\begin{a}\\end{b}",
            OtherEnd {
                open: name("a"),
                end: name("b"),
            },
            9..16,
        ),
    ] {
        let fault = check_latex(text).unwrap();
        assert_eq!((fault.kind, fault.at), (kind, at), "{text}");
    }
}

#[test]
fn ltx021_the_piece_at_the_caret_keeps_its_places() {
    let text = "Let $x^2$ be\n\\begin{equation}\n  y = 1 \\label{eq:y}\n\\end{equation}\n\\begin{tikzpicture}\\node {$a$};\\end{tikzpicture}";
    let at = |words: &str| latex_piece(text, text.find(words).unwrap() + 1);
    let inline = at("$x").unwrap();
    assert_eq!(
        (inline.kind, &*inline.code),
        (LatexPieceKind::Formula, "x^2")
    );
    let display = at("y = 1").unwrap();
    assert_eq!(display.kind, LatexPieceKind::Display);
    assert_eq!(display.code.trim(), "y = 1");
    assert_eq!(
        text[display.start..].find("y = 1"),
        display.code.find("y = 1")
    );
    assert_eq!(at("$a$").unwrap().kind, LatexPieceKind::Drawing);
    assert_eq!(at("be"), None);
    assert_eq!(latex_piece(text, 99_999), None);
}

#[test]
fn ltx022_the_caret_gets_what_can_stand_there() {
    let say = |text: &str| text.to_owned();
    let labels = |text: &str| -> Vec<String> {
        let caret = text.find('‸').unwrap();
        let text = text.replace('‸', "");
        let all = suggest_latex(&text, caret, &say);
        for option in &all {
            assert!(text.get(option.replace.clone()).is_some());
        }
        all.into_iter().map(|option| option.label).collect()
    };
    assert!(labels("\\sec‸").contains(&"\\section{…}".to_owned()));
    assert_eq!(
        labels("\\label{fig:a} \\label{fig:b} \\ref{fi‸"),
        ["fig:a", "fig:b"]
    );
    assert_eq!(labels("\\bibitem{knuth} \\cite{a, ‸}"), ["knuth"]);
    assert_eq!(labels("\\begin{quote} x \\end{‸"), ["quote"]);
    assert!(labels("\\begin{ite‸").contains(&"itemize".to_owned()));
    assert!(labels("$\\al‸").contains(&"\\alpha".to_owned()));
    assert!(labels("\\begin{align} \\al‸").contains(&"\\alpha".to_owned()));
    assert!(labels("% \\sec‸").is_empty());
    let all = suggest_latex("\\begin{", 7, &say);
    let list = all.iter().find(|option| option.label == "itemize").unwrap();
    assert_eq!(list.insert, "itemize}\n  \\item \n\\end{itemize}");
    assert_eq!(list.caret, 17);
    // What is offered is whole by itself.
    for option in suggest_latex("", 0, &say) {
        assert_eq!(check_latex(&option.insert), None, "{}", option.insert);
    }
    for hint in latex_hints(&say) {
        assert_eq!(check_latex(&hint.write), None, "{}", hint.write);
    }
}

/// `LTX-033`: a picture within a line is a drawing too, with a path or a group.
#[test]
fn ltx033_a_small_picture_is_a_drawing() {
    let text = "A \\tikz[red] \\draw (0,0) node {a; b} -- (1,0); and \\tikz{\\fill (0,0);} or \\tikz none.";
    let at = |word: &str| text.find(word).unwrap();
    let code = |caret| latex_piece(text, caret).map(|piece| (piece.kind, piece.code));
    let small = |code: &str| Some((LatexPieceKind::Drawing, code.to_owned()));
    let first = small("\\tikz[red] \\draw (0,0) node {a; b} -- (1,0);");
    assert_eq!(code(at("(1,0)")), first);
    assert_eq!(code(at("\\fill")), small("\\tikz{\\fill (0,0);}"));
    assert_eq!(code(at("none")), None);
}

/// `LTX-033`: the styles, colors and commands that count at a place, as TeX does with its groups.
#[cfg(feature = "drawings")]
#[test]
fn ltx033_what_is_defined_before_a_drawing() {
    let text = r"\newcommand{\logo}{\begin{tikzpicture}\node {L};\end{tikzpicture}}
% \begin{document} \def\no{1}
\tikzstyle{box}=[draw]
\begin{document}
\tikzset{a/.style={red}} {\def\in{1} \gdef\out{2}}
\begin{center}\def\r{3}\end{center}
\begin{tikzpicture}\def\own{4}\end{tikzpicture}
\newcommand\s[1]{5} HERE \def\late{6}";
    let found = definitions(text, text.find("HERE").unwrap());
    let found: Vec<&str> = found.lines().collect();
    assert_eq!(
        found,
        [
            r"\tikzstyle{box}=[draw]",
            r"\tikzset{a/.style={red}}",
            r"\gdef\out{2}",
            r"\newcommand\s[1]{5}",
        ]
    );
}

/// `LTX-020`: dense texts are read at once, also where nothing that opens is closed.
#[test]
fn ltx020_dense_texts_are_read_at_once() {
    const LONG: usize = 200_000;
    let dense = [
        "{\n",
        "$\n{",
        "\\def{",
        "\\def",
        "\\newcommand{\\a}[",
        "\\verb",
        "\\tikz a",
        "\\tikz[",
        "\\begin{tikzpicture}",
        "\\begin{a}",
        "\\label{",
    ];
    let texts = dense.iter().map(|part| part.repeat(LONG / part.len()));
    let turned = [
        ("\\begin{tikzpicture}", "\\end{tikzpicture}"),
        ("\\begin{a}", "\\end{b}"),
    ];
    let twice = turned.map(|(a, b)| a.repeat(LONG / 2 / a.len()) + &b.repeat(LONG / 2 / b.len()));
    let labels = format!("$${}$$", "\\label{a}".repeat(LONG / 9));
    let say = |words: &str| words.to_owned();
    for text in texts.chain(twice).chain([labels]) {
        let begun = std::time::Instant::now();
        let _ = (check_latex(&text), latex_piece(&text, text.len() / 2));
        let asks = format!("{text}\\ref{{");
        let _ = suggest_latex(&asks, asks.len(), &say);
        let took = begun.elapsed();
        assert!(took.as_secs() < 5, "{}: {took:?}", &text[..12]);
    }
}
