//! `algorithms@v1`.

use rune_kit_extended::model::algorithm::{
    Algorithm, AlgorithmFault, AlgorithmPiece, MOST_BYTES, MOST_DEPTH, MOST_LINES, Step, StepKind,
};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::algorithm::AlgorithmView;
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::math::math_words;
use rune_kit_extended::view::messages::AlgorithmMessages;

use crate::common::{Ink, Show, drawing, in_order, show};
use crate::support::{names, rect};

const SIZE: (f32, f32) = (800.0, 600.0);

/// Euclid's algorithm in the notation of `algpseudocode`.
const EUCLID: &str = r"\begin{algorithm}
\caption{Euclid}
\begin{algorithmic}[1]
\Require $a, b$
\Ensure the divisor
\While{$b \neq 0$} \Comment{not done}
  \If{$a > b$}
    \State $a \gets a - b$ \Comment{step}
  \Else
    \State swap them
  \EndIf
\EndWhile
\State \Return $a$
\end{algorithmic}
\end{algorithm}";

fn read(text: &str) -> Algorithm {
    Algorithm::parse(text).unwrap_or_else(|e| panic!("{:?} on line {}", e.fault(), e.line()))
}

/// Pieces as kind and text, without white space at the ends and empty words.
fn pieces(all: &[AlgorithmPiece]) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for piece in all {
        let (kind, text) = match piece {
            AlgorithmPiece::Words(t) => ("words", t.as_str()),
            AlgorithmPiece::Formula(t) => ("formula", t.as_str()),
            AlgorithmPiece::Name(t) => ("name", t.as_str()),
            AlgorithmPiece::Strong(t) => ("strong", t.as_str()),
            AlgorithmPiece::Code(t) => ("code", t.as_str()),
            AlgorithmPiece::Return => ("return", ""),
            _ => panic!("a piece that the catalog does not name"),
        };
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if kind != "words" || !text.is_empty() {
            out.push((kind, text));
        }
    }
    out
}

fn kinds(a: &Algorithm) -> Vec<(StepKind, usize)> {
    a.lines().iter().map(|l| (l.kind(), l.depth())).collect()
}

fn fault(text: &str) -> (AlgorithmFault, usize) {
    let error = Algorithm::parse(text).err();
    let error = error.unwrap_or_else(|| panic!("read: {text:.80}"));
    (error.fault().clone(), error.line())
}

/// `ALG-001`, `ALG-002`, J1.1: kinds, depths and texts of a text, and the same lines from steps.
#[test]
fn alg001_a_text_and_steps_give_the_same_lines() {
    use StepKind::{Else, EndIf, EndWhile, If, Input, Output, State, While};
    let text = read(EUCLID);
    let expected = [
        (Input, 0),
        (Output, 0),
        (While, 0),
        (If, 1),
        (State, 2),
        (Else, 1),
        (State, 2),
        (EndIf, 1),
        (EndWhile, 0),
        (State, 0),
    ];
    assert_eq!(kinds(&text), expected);
    assert_eq!(pieces(text.title()), [("words", "Euclid".to_owned())]);

    let steps = Algorithm::new(
        "Euclid",
        &[
            Step::new(Input, "$a, b$"),
            Step::new(Output, "the divisor"),
            Step::new(While, r"$b \neq 0$").comment("not done"),
            Step::new(If, "$a > b$"),
            Step::new(State, r"$a \gets a - b$").comment("step"),
            Step::new(Else, ""),
            Step::new(State, "swap them"),
            Step::new(EndIf, ""),
            Step::new(EndWhile, ""),
            Step::new(State, r"\Return $a$"),
        ],
    )
    .unwrap();
    assert_eq!(pieces(steps.title()), pieces(text.title()));
    assert_eq!(kinds(&steps), kinds(&text));
    for (a, b) in steps.lines().iter().zip(text.lines()) {
        assert_eq!(pieces(a.text()), pieces(b.text()));
        assert_eq!(pieces(a.name()), pieces(b.name()));
        assert_eq!(pieces(a.comment()), pieces(b.comment()));
    }
    let step = &text.lines()[4];
    assert_eq!(pieces(step.text())[0].0, "formula");
    assert_eq!(pieces(step.comment()), [("words", "step".to_owned())]);
}

/// `ALG-002`: every block is closed by its own end, and the line of a fault is that of its step.
#[test]
fn alg002_every_block_needs_its_own_end() {
    let opens = [
        (r"\If{x}", r"\EndIf", StepKind::If),
        (r"\For{x}", r"\EndFor", StepKind::For),
        (r"\ForAll{x}", r"\EndFor", StepKind::ForAll),
        (r"\While{x}", r"\EndWhile", StepKind::While),
        (r"\Repeat", r"\Until{x}", StepKind::Repeat),
        (r"\Loop", r"\EndLoop", StepKind::Loop),
        (r"\Procedure{P}{x}", r"\EndProcedure", StepKind::Procedure),
        (r"\Function{F}{x}", r"\EndFunction", StepKind::Function),
    ];
    for (open, close, kind) in opens {
        let whole = read(&format!("{open}\n\\State a\n{close}"));
        let depths: Vec<_> = whole.lines().iter().map(|l| l.depth()).collect();
        assert_eq!(depths, [0, 1, 0], "{open}");
        assert_eq!(whole.lines()[0].kind(), kind);
        assert_eq!(kind.end(), Some(whole.lines()[2].kind()));

        let left = fault(&format!("\\State a\n{open}\n\\State b"));
        assert!(
            matches!(left, (AlgorithmFault::NotClosed(k), 2) if k == kind),
            "{open}: {left:?}"
        );
        let end = whole.lines()[2].kind();
        let alone = fault(&format!("\\State a\n\\State b\n{close}"));
        assert!(
            matches!(alone, (AlgorithmFault::NotOpen(k), 3) if k == end),
            "{close}: {alone:?}"
        );
        // The end of another block closes nothing.
        let other = if kind == StepKind::Loop {
            r"\EndIf"
        } else {
            r"\EndLoop"
        };
        assert!(Algorithm::parse(&format!("{open}\n{other}")).is_err());
    }
}

/// `ALG-002`: `Else` and `ElseIf` stand in an `If` that has no `Else` yet, as deep as the `If`.
#[test]
fn alg002_else_stands_in_an_open_if_without_else() {
    let good =
        read("\\If{a}\n\\State x\n\\ElsIf{b}\n\\State y\n\\ElsIf{c}\n\\Else\n\\State z\n\\EndIf");
    let depths: Vec<_> = good.lines().iter().map(|l| l.depth()).collect();
    assert_eq!(depths, [0, 1, 0, 1, 0, 0, 1, 0]);
    for (text, kind, line) in [
        ("\\State a\n\\Else", StepKind::Else, 2),
        ("\\ElsIf{a}", StepKind::ElseIf, 1),
        ("\\If{a}\n\\Else\n\\Else\n\\EndIf", StepKind::Else, 3),
        ("\\If{a}\n\\Else\n\\ElsIf{b}\n\\EndIf", StepKind::ElseIf, 3),
        (
            "\\If{a}\n\\Loop\n\\Else\n\\EndLoop\n\\EndIf",
            StepKind::Else,
            3,
        ),
    ] {
        let found = fault(text);
        assert!(
            matches!(found, (AlgorithmFault::NotOpen(k), l) if k == kind && l == line),
            "{text}: {found:?}"
        );
    }
    let steps = [
        Step::new(StepKind::State, "a"),
        Step::new(StepKind::Else, ""),
    ];
    let error = Algorithm::new("T", &steps).unwrap_err();
    assert!(matches!(
        error.fault(),
        AlgorithmFault::NotOpen(StepKind::Else)
    ));
}

/// `ALG-003`, J2.2: numbers rise by one; some kinds have none; lines that are not shown are not counted.
#[test]
fn alg003_numbers_have_no_gaps() {
    let a = read(&EUCLID.replace(r"\State swap them", "\\Statex a note\n\\State swap"));
    // Input, Output, While, If, State, Else, Note, State, EndIf, EndWhile, State.
    let all: Vec<_> = a.numbered(true).collect();
    let numbers: Vec<_> = all.iter().map(|(_, n)| *n).collect();
    assert_eq!(
        numbers,
        [
            None,
            None,
            Some(1),
            Some(2),
            Some(3),
            Some(4),
            None,
            Some(5),
            Some(6),
            Some(7),
            Some(8)
        ]
    );
    assert!(all.iter().enumerate().all(|(i, (place, _))| i == *place));
    let short: Vec<_> = a.numbered(false).collect();
    assert_eq!(
        short,
        [
            (0, None),
            (1, None),
            (2, Some(1)),
            (3, Some(2)),
            (4, Some(3)),
            (5, Some(4)),
            (6, None),
            (7, Some(5)),
            (10, Some(6))
        ]
    );
    // `Until` closes a block too, but is no line of `ends`.
    let repeat = read("\\Repeat\n\\State a\n\\Until{b}");
    assert_eq!(repeat.numbered(false).count(), 3);
}

/// `ALG-010`, J1.1: every command of a line, in both packages.
#[test]
fn alg010_all_commands_of_a_line_are_read() {
    let text = r"\Require a \Ensure b \Input c \Output d \Statex n \State s
\If{1} \ElsIf{2} \Else \EndIf \For{3} \EndFor \ForAll{4} \EndFor \While{5} \EndWhile
\Repeat \Until{6} \Loop \EndLoop \Procedure{P}{7} \EndProcedure \Function{F}{8} \EndFunction";
    use StepKind as K;
    let expected = [
        K::Input,
        K::Output,
        K::Input,
        K::Output,
        K::Note,
        K::State,
        K::If,
        K::ElseIf,
        K::Else,
        K::EndIf,
        K::For,
        K::EndFor,
        K::ForAll,
        K::EndFor,
        K::While,
        K::EndWhile,
        K::Repeat,
        K::Until,
        K::Loop,
        K::EndLoop,
        K::Procedure,
        K::EndProcedure,
        K::Function,
        K::EndFunction,
    ];
    let of = |a: &Algorithm| a.lines().iter().map(|l| l.kind()).collect::<Vec<_>>();
    let new = read(text);
    assert_eq!(of(&new), expected);
    let procedure = &new.lines()[20];
    assert_eq!(pieces(procedure.name()).last().unwrap().1, "P");
    assert_eq!(pieces(procedure.text()).last().unwrap().1, "7");
    assert_eq!(pieces(new.lines()[10].text()), [("words", "3".to_owned())]);

    let old = read(
        r"\REQUIRE a \ENSURE b \INPUT c \OUTPUT d \STATE s \IF{1} \ELSIF{2} \ELSE \ENDIF \FOR{3} \ENDFOR
\FORALL{4} \ENDFOR \WHILE{5} \ENDWHILE \REPEAT \UNTIL{6} \LOOP \ENDLOOP",
    );
    let mut expected = expected[..20].to_vec();
    expected.remove(4);
    assert_eq!(of(&old), expected);
}

/// `ALG-010`: what is passed over, and line breaks that are spaces.
#[test]
fn alg010_remarks_of_tex_and_line_breaks_mean_nothing() {
    let a = read(
        "\\begin{algorithmic}\n\\label{alg:x} % a secret \\Foo\n\\State one\n\n  two % gone\n three\n\\end{algorithmic}",
    );
    assert_eq!(a.lines().len(), 1);
    let words: String = pieces(a.lines()[0].text())
        .into_iter()
        .map(|(_, t)| t)
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(words, "one two three");
}

/// `ALG-011`, J1.2: formulas, names, strong words, code and `\Return` are pieces of their own.
#[test]
fn alg011_parts_of_a_line_are_pieces_of_their_own() {
    let a = read(
        r"\State \Return \Call{Sort}{$A$} or \(b\) in \textbf{bold} and \texttt{code()} \textsc{Merge} \TRUE",
    );
    let all = pieces(a.lines()[0].text());
    let of = |kind: &str| -> Vec<&str> {
        let found = all.iter().filter(|(k, _)| *k == kind);
        found.map(|(_, t)| t.as_str()).collect()
    };
    assert_eq!(all[0].0, "return");
    assert_eq!(of("formula"), ["A", "b"]);
    assert!(of("name").starts_with(&["Sort"]), "{all:?}");
    assert!(of("strong").contains(&"bold"), "{all:?}");
    assert_eq!(of("code"), ["code()"]);
    let words = of("words").join(" ");
    assert!(words.contains("or") && words.contains("in") && words.contains("and"));
}

/// `ALG-011`, J1.2: hidden signs show as their code, as `ACA-022` says.
#[test]
fn alg011_hidden_signs_show_their_code() {
    for (sign, code) in [
        ('\u{202E}', "‹U+202E›"),
        ('\u{200B}', "‹U+200B›"),
        ('\u{7}', "‹U+0007›"),
        ('\u{E0041}', "‹U+E0041›"),
    ] {
        let a = read(&format!(r"\State a{sign}b"));
        assert_eq!(
            pieces(a.lines()[0].text()),
            [("words", format!("a{code}b"))]
        );
        let steps = [Step::new(StepKind::State, format!("a{sign}b"))];
        let b = Algorithm::new(&format!("T{sign}"), &steps).unwrap();
        assert_eq!(pieces(b.lines()[0].text())[0].1, format!("a{code}b"));
        assert_eq!(pieces(b.title())[0].1, format!("T{code}"));
    }
}

/// `ALG-012`, J1.3: each fault comes with the line on which the wrong command begins.
#[test]
fn alg012_a_fault_comes_with_its_line() {
    assert!(matches!(fault("").0, AlgorithmFault::Empty));
    assert!(matches!(
        fault("  \n % only this\n").0,
        AlgorithmFault::Empty
    ));
    let (unknown, line) = fault("\\State a\n\n\\Foo b");
    let AlgorithmFault::UnknownCommand(name) = &unknown else {
        panic!("{unknown:?}");
    };
    assert_eq!((name.trim_start_matches('\\'), line), ("Foo", 3));
    let brace = fault("\\State a\n\\If{b\n\\State c");
    assert!(
        matches!(brace, (AlgorithmFault::MissingBrace, 2)),
        "{brace:?}"
    );
    let argument = fault("\\State a\n\\State b\n\\While");
    assert!(
        matches!(argument, (AlgorithmFault::MissingArgument, 3)),
        "{argument:?}"
    );
    let brace = fault("\\State a\n\\State \\textbf{b");
    assert!(
        matches!(brace, (AlgorithmFault::MissingBrace, 2)),
        "{brace:?}"
    );
}

/// `ALG-012`, `ALG-041`: the words of a fault name the line and hold nothing of the algorithm.
#[test]
fn alg012_the_words_of_a_fault_hold_nothing_of_the_algorithm() {
    for messages in [AlgorithmMessages::default(), AlgorithmMessages::german()] {
        let error = Algorithm::parse("\\State Geheimnis\n\\EndIf").unwrap_err();
        let says = messages.fault(&error);
        assert!(says.contains('2'), "{says}");
        assert!(!says.contains("Geheimnis"));
        assert!(!format!("{error:?}").contains("Geheimnis"));
        let error = Algorithm::parse("\\State Geheimnis\n\\Foo").unwrap_err();
        let says = messages.fault(&error);
        assert!(says.contains("Foo") && says.contains('2'), "{says}");
        assert!(!says.contains("Geheimnis"));
    }
}

/// `ALG-013`, J1.4: a value at its limit passes, one more is refused.
#[test]
fn alg013_limits_are_refused_one_above() {
    assert_eq!((MOST_BYTES, MOST_LINES, MOST_DEPTH), (32768, 500, 16));
    let fill = |bytes: usize| format!("{:<bytes$}", r"\State a");
    assert!(Algorithm::parse(&fill(32768)).is_ok());
    assert!(matches!(fault(&fill(32769)).0, AlgorithmFault::TooLong));
    // Two steps together: 20,000 + 12,768 bytes fit, one more does not.
    let steps = |last: usize| {
        let all = [
            Step::new(StepKind::State, "a".repeat(20000)),
            Step::new(StepKind::State, "b".repeat(last)),
        ];
        Algorithm::new("", &all)
    };
    assert!(steps(12768).is_ok());
    assert!(matches!(
        steps(12769).unwrap_err().fault(),
        AlgorithmFault::TooLong
    ));

    let lines = |n: usize| "\\State a\n".repeat(n);
    assert_eq!(read(&lines(500)).lines().len(), 500);
    assert!(matches!(fault(&lines(501)).0, AlgorithmFault::TooLong));

    let deep = |n: usize| format!("{}{}", "\\Loop ".repeat(n), "\\EndLoop ".repeat(n));
    assert_eq!(read(&deep(16)).lines()[15].depth(), 15);
    assert!(matches!(fault(&deep(17)).0, AlgorithmFault::TooDeep));
}

/// `ALG-013`: formulas after the hundredth of a line stay as they are written.
#[test]
fn alg013_further_formulas_stay_as_written() {
    let a = read(&format!(r"\State {}", "$x$ a ".repeat(102)));
    let all = pieces(a.lines()[0].text());
    assert_eq!(all.iter().filter(|(k, _)| *k == "formula").count(), 100);
    let words: String = all
        .iter()
        .filter(|(k, _)| *k == "words")
        .map(|(_, t)| t.as_str())
        .collect();
    assert_eq!(words.matches("$x$").count(), 2);
}

/// `ALG-013`, J2.4: hostile texts at the limit are read or refused, and drawn.
#[test]
fn alg013_hostile_texts_are_drawn() {
    let most = |part: &str| {
        let times = (MOST_BYTES - 10) / part.len();
        format!("\\State {}", part.repeat(times))
    };
    for text in [
        most("$x$"),
        most("a\u{301}"),
        most("\u{202E}"),
        most(r"\textbf{a}"),
        format!("{}{}", "\\Loop ".repeat(16), "\\EndLoop ".repeat(16))
            + &"\\State $\\frac{1}{2}$ ".repeat(400),
    ] {
        let a = read(&text);
        let mut rt = draw(&a, Kit::neutral(false), SIZE, |v| v);
        assert_eq!(names(&mut rt, "list").len(), 1);
    }
}

/// `ALG-030`: no debug output holds a text of the algorithm.
#[test]
fn alg030_debug_output_holds_no_text() {
    let step = Step::new(StepKind::Procedure, "Geheim1")
        .name("Geheim2")
        .comment("Geheim3");
    let end = Step::new(StepKind::EndProcedure, "");
    let a = Algorithm::new("Geheim4", &[step.clone(), end]).unwrap();
    let line = &a.lines()[0];
    let all = format!("{step:?} {a:?} {line:?} {:?} {:?}", line.name(), a.title());
    assert!(!all.contains("Geheim"), "{all}");
}

fn draw(
    a: &Algorithm,
    kit: Kit,
    size: (f32, f32),
    set: fn(AlgorithmView) -> AlgorithmView,
) -> Runtime<Show> {
    let a = a.clone();
    show(kit, size, move |kit| {
        set(AlgorithmView::new(&a)).build("a", kit)
    })
}

fn light(a: &Algorithm) -> Runtime<Show> {
    draw(a, Kit::neutral(false), SIZE, |v| v)
}

fn line_rect(rt: &Runtime<Show>, place: usize) -> [f32; 4] {
    rect(rt, &format!("a/line/{place}"))
}

/// Where the strong ink of a line begins.
fn start(ink: &Ink, [left, top, width, height]: [f32; 4]) -> f32 {
    let inside = |x: usize, y: usize| {
        let (x, y) = (x as f32 / 2.0, y as f32 / 2.0);
        x >= left && x < left + width && y >= top && y < top + height
    };
    let found = ink.edges(|x, y| inside(x, y) && ink.is_black(x, y));
    found.expect("an empty line")[0]
}

/// `ALG-020`, J2.1: the title between two lines, then the lines in their order.
#[test]
fn alg020_the_title_stands_between_two_lines() {
    let mut rt = light(&read(EUCLID));
    let ink = Ink::of(&mut rt);
    let [left, _, width, _] = rect(&rt, "a");
    let first = line_rect(&rt, 0);
    // A row of pixels that is inked over nearly the whole width is a line.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (from, to) = ((left * 2.0) as usize, ((left + width) * 2.0) as usize);
    let rules: Vec<f32> = (0..ink.height)
        .filter(|y| {
            let inked = (from..to).filter(|x| ink.strength(*x, *y) > 20).count();
            inked * 10 >= (to - from) * 9
        })
        .map(|y| y as f32 / 2.0)
        .collect();
    let above: Vec<f32> = rules.into_iter().filter(|y| *y < first[1] + 2.0).collect();
    let (top, bottom) = (above[0], *above.last().unwrap());
    assert!(bottom - top > 12.0, "no room for a title: {above:?}");
    let title = ink.within([left, top + 3.0, width, bottom - top - 6.0]);
    assert!(title.is_some(), "nothing between the lines");
    for place in 1..10 {
        assert!(line_rect(&rt, place)[1] >= line_rect(&rt, place - 1)[1] + 10.0);
    }
}

/// `ALG-020`: a line is indented by its depth, with a fine line for each block around it.
#[test]
fn alg020_lines_are_indented_with_a_fine_line_for_each_block() {
    let a = read("\\State H\n\\Loop\n\\State H\n\\Loop\n\\State H\n\\EndLoop\n\\EndLoop");
    let mut rt = draw(&a, Kit::neutral(false), SIZE, |v| v.numbers(false));
    let ink = Ink::of(&mut rt);
    let mut starts = Vec::new();
    for (depth, place) in [(0, 0), (1, 2), (2, 4)] {
        let at = line_rect(&rt, place);
        let begin = start(&ink, at);
        starts.push(begin);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (xs, ys) = (
            (at[0].max(1.0) * 2.0) as usize..(begin * 2.0) as usize - 1,
            ((at[1] + 2.0) * 2.0) as usize..((at[1] + at[3] - 2.0) * 2.0) as usize,
        );
        let mut lines = 0;
        let mut before = false;
        for x in xs {
            let now = ys.clone().all(|y| ink.strength(x, y) > 12);
            lines += usize::from(now && !before);
            before = now;
        }
        assert_eq!(lines, depth, "fine lines beside line {place}");
    }
    assert!(
        starts[1] > starts[0] + 6.0 && starts[2] > starts[1] + 6.0,
        "{starts:?}"
    );
    assert!((starts[2] - starts[1] - (starts[1] - starts[0])).abs() < 2.0);
}

/// `ALG-020`: a keyword is stronger than the same word of the author, so it differs by more than color.
#[test]
fn alg020_keywords_are_stronger_than_words() {
    let word = AlgorithmMessages::default()
        .words(StepKind::Loop)
        .0
        .to_owned();
    let a = read(&format!("\\State {word}\n\\Loop\n\\EndLoop"));
    let mut rt = draw(&a, Kit::neutral(false), SIZE, |v| v.numbers(false));
    let ink = Ink::of(&mut rt);
    let mass = |place: usize| -> u32 {
        let [_, top, _, height] = line_rect(&rt, place);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let ys = (top * 2.0) as usize..((top + height) * 2.0) as usize;
        ys.flat_map(|y| (0..ink.width).map(move |x| (x, y)))
            .map(|(x, y)| ink.strength(x, y))
            .sum()
    };
    let (plain, strong) = (mass(0), mass(1));
    assert!(strong * 100 > plain * 105, "{strong} and {plain}");
}

/// `ALG-020`, J2.1: at 360 points a long line goes on below its own start, and its remark goes below it.
#[test]
fn alg020_a_long_line_goes_on_below_its_start() {
    let text = "\\Loop\n\\State HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH \\Comment{$M$ remark}\n\\EndLoop";
    let a = read(text);
    let wide = draw(&a, Kit::neutral(false), (1200.0, 400.0), |v| v);
    let mut narrow = draw(&a, Kit::neutral(false), (360.0, 400.0), |v| v);
    let (one, more) = (line_rect(&wide, 1), line_rect(&narrow, 1));
    // At least two rows of text and the row of the remark.
    assert!(more[3] >= 2.5 * one[3], "{more:?} and {one:?}");
    assert!(more[0] + more[2] <= 360.0);
    let ink = Ink::of(&mut narrow);
    let begin = start(&ink, line_rect(&narrow, 0));
    // The number stands left of the text; the second half of the line has no number.
    let half = [more[0], more[1] + more[3] / 2.0, more[2], more[3] / 2.0];
    let goes_on = start(&ink, half);
    let number = start(&ink, more);
    assert!(
        goes_on > begin.max(number) + 4.0,
        "{goes_on}, {begin}, {number}"
    );
    assert!(ink.all().unwrap()[2] <= 360.0);
}

/// `ALG-021`, J2.3: a formula that cannot be read stays as it is written, with its signs.
#[test]
fn alg021_a_wrong_formula_stays_as_written() {
    let a = read(
        r"\State so $\foobar$ it is
\State and \(\foobar\) too",
    );
    let mut rt = light(&a);
    let items = names(&mut rt, "listitem");
    assert!(items[0].contains(r"so $\foobar$ it is"), "{items:?}");
    assert!(
        items[1].contains(r"\(\foobar\)") || items[1].contains(r"$\foobar$"),
        "{items:?}"
    );
}

/// `ALG-022`, J3.3: a table with all lines, and a picture.
#[test]
fn alg022_an_algorithm_gives_a_table_and_a_picture() {
    let a = read(EUCLID);
    let kit = Kit::neutral(false);
    let sheet = a.export_sheet(&Zone::utc(), &kit).expect("a table");
    let m = AlgorithmMessages::default();
    let titles: Vec<&str> = sheet.columns.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            &m.column_line,
            &m.column_level,
            &m.column_step,
            &m.column_remark
        ]
    );
    assert_eq!(sheet.rows.len(), 10);
    let cell = |row: usize, column: usize| sheet.rows[row][column].words();
    let numbers: Vec<String> = (0..10).map(|r| cell(r, 0)).collect();
    assert_eq!(numbers, ["", "", "1", "2", "3", "4", "5", "6", "7", "8"]);
    let level = |row: usize| cell(row, 1).parse::<i64>().unwrap();
    assert_eq!((level(3) - level(2), level(4) - level(2)), (1, 2));
    assert_eq!(cell(4, 3), "step");
    assert!(cell(6, 2).contains("swap them"));
    assert!(a.export_name(&kit).contains("Euclid"));

    let mut rt = light(&a);
    let drawn = drawing(&mut rt, [500.0, 400.0]);
    let svg = String::from_utf8(drawn.svg("Euclid")).unwrap();
    assert!(svg.contains("<path"), "an empty picture");
}

/// `ALG-023`, J2.2: numbers and the lines that only close a block can be left out.
#[test]
fn alg023_numbers_and_ends_can_be_left_out() {
    let a = read(EUCLID);
    let mut with = light(&a);
    let mut without = draw(&a, Kit::neutral(false), SIZE, |v| v.numbers(false));
    let inked = |rt: &mut Runtime<Show>| {
        let ink = Ink::of(rt);
        let all = (0..ink.height).flat_map(|y| (0..ink.width).map(move |x| (x, y)));
        all.filter(|(x, y)| ink.strength(*x, *y) > 90).count()
    };
    assert!(inked(&mut without) < inked(&mut with));
    let short = draw(&a, Kit::neutral(false), SIZE, |v| v.ends(false));
    for place in 0..10 {
        let shown = short.find(&format!("a/line/{place}")).is_some();
        assert_eq!(shown, place != 7 && place != 8, "line {place}");
    }
}

/// `ALG-023`, `ALG-040`, J3.1: one line is marked by a frame and a ground, and its name says so.
#[test]
fn alg023_one_line_is_marked_by_frame_and_ground() {
    let a = read(EUCLID);
    let mut marked = draw(&a, Kit::neutral(false), SIZE, |v| v.current(Some(6)));
    let mut plain = light(&a);
    let (one, other) = (Ink::of(&mut marked), Ink::of(&mut plain));
    let [left, top, width, height] = line_rect(&marked, 6);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let column = ((left + width * 0.9) * 2.0) as usize;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let row = ((top + height / 2.0) * 2.0) as usize;
    assert_ne!(one.at(column, row), other.at(column, row), "no ground");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let edge = ((top - 3.0) * 2.0) as usize..((top + 4.0) * 2.0) as usize;
    let frame = edge.clone().any(|y| {
        one.at(column, y) != one.at(column, row) && one.at(column, y) != other.at(column, y)
    });
    assert!(frame, "no frame");

    let says = AlgorithmMessages::default().current;
    let items = names(&mut marked, "listitem");
    let with: Vec<usize> = (0..items.len())
        .filter(|i| items[*i].contains(&says))
        .collect();
    assert_eq!(with, [6], "{items:?}");
}

/// `ALG-040`: a list with the title as name; an item says number, level, words, formulas and remark.
#[test]
fn alg040_a_voice_reads_every_line() {
    let kit = Kit::neutral(false);
    let mut rt = light(&read(EUCLID));
    assert_eq!(names(&mut rt, "list"), ["Euclid"]);
    let items = names(&mut rt, "listitem");
    assert_eq!(items.len(), 10);
    let formula = Formula::parse(r"a \gets a - b", MathStyle::Text).unwrap();
    let step = &items[4];
    assert!(step.contains('3'), "the number: {step}");
    assert!(step.contains(&math_words(&formula, &kit)), "{step}");
    assert!(step.contains("step"), "the remark: {step}");
    assert!(items[6].contains("swap them"));
    // A note has no number, so the same note reads differently only because of its level.
    let mut rt = light(&read("\\Statex same\n\\Loop\n\\Statex same\n\\EndLoop"));
    let items = names(&mut rt, "listitem");
    assert_ne!(items[0], items[2], "the level is not said");
}

/// `ALG-041`, J2.1: the keywords are English or German, the words of the author stay.
#[test]
fn alg041_keywords_come_from_the_messages() {
    let a = read("\\While{while it runs}\n\\State stop\n\\EndWhile");
    let (english, german) = (AlgorithmMessages::default(), AlgorithmMessages::german());
    assert_ne!(english.while_, german.while_);
    assert_ne!(english.missing_brace, german.missing_brace);
    for messages in [english, german] {
        let kit = Kit::neutral(true).with_ext(messages.clone());
        let mut rt = draw(&a, kit, (360.0, 400.0), |v| v);
        let items = names(&mut rt, "listitem");
        let (before, after) = messages.words(StepKind::While);
        crate::common::in_order(&items[0], &[before, "while it runs", after]);
        assert!(items[1].contains("stop"));
        assert!(items[2].contains(messages.words(StepKind::EndWhile).0));
    }
}

/// `ALG-010`: every command that stands within a line is read, and none of them stays as it is written.
#[test]
fn alg010_commands_within_a_line_are_read() {
    let shown = |text: &str| -> String {
        let all = pieces(read(text).lines()[0].text());
        all.into_iter()
            .map(|(_, t)| t)
            .collect::<Vec<_>>()
            .join(" ")
    };
    for name in [
        "text",
        "mbox",
        "textrm",
        "textnormal",
        "textbf",
        "emph",
        "textit",
        "texttt",
        "textsc",
        "textproc",
    ] {
        let words = shown(&format!("\\State before \\{name}{{held}} after"));
        in_order(&words, &["before", "held", "after"]);
        assert!(
            !words.contains('\\') && !words.contains(name),
            "{name}: {words}"
        );
    }
    for name in [
        "ldots", "dots", "TRUE", "FALSE", "AND", "OR", "NOT", "TO", "True", "And", "To",
    ] {
        let words = shown(&format!("\\State before \\{name} after"));
        in_order(&words, &["before", "after"]);
        let between = words.replace("before", "").replace("after", "");
        assert!(!between.trim().is_empty(), "{name} shows nothing");
        assert!(!words.contains('\\'), "{name}: {words}");
    }
}

/// `ALG-012`: a fault in an argument that begins on a later line has the line of its command.
#[test]
fn alg012_an_argument_counts_to_its_command() {
    let brace = fault("\\State a\n\\If\n{b\n\\State c");
    assert!(
        matches!(brace, (AlgorithmFault::MissingBrace, 2)),
        "{brace:?}"
    );
}
