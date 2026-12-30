//! Tests of algorithms (`algorithms`).

use super::*;

fn fault(text: &str) -> (usize, AlgorithmFault) {
    let error = Algorithm::parse(text).unwrap_err();
    (error.line(), error.fault().clone())
}

fn words(pieces: &[AlgorithmPiece]) -> String {
    let word = |piece: &AlgorithmPiece| match piece {
        AlgorithmPiece::Words(words) => words.clone(),
        AlgorithmPiece::Formula(tex) => format!("<{tex}>"),
        AlgorithmPiece::Name(name) => format!("@{name}"),
        AlgorithmPiece::Strong(words) => format!("*{words}*"),
        AlgorithmPiece::Code(words) => format!("`{words}`"),
        AlgorithmPiece::Return => "RETURN".into(),
    };
    pieces.iter().map(word).collect()
}

const SORT: &str = r"\begin{algorithm}[htbp]
\caption{Insertion sort}\label{alg:sort}
\begin{algorithmic}[1]
  \Require a list $A$ of $n$ numbers % not sorted
  \Ensure $A$ in rising order
  \Procedure{Sort}{$A$}
    \For{$i \gets 2$ to $n$}
      \State $x \gets A[i]$ \Comment{the next number}
      \If{$x < A[1]$}
        \State \Call{Insert}{$A, 1, x$}
      \ElsIf{$x = A[1]$} \State keep it
      \Else
        \State look 100\% further
      \EndIf
    \EndFor
    \State \Return $A$
  \EndProcedure
\end{algorithmic}
\end{algorithm}";

#[test]
fn alg010_the_notation_of_algpseudocode_is_read() {
    let sort = Algorithm::parse(SORT).unwrap();
    assert_eq!(words(sort.title()), "Insertion sort");
    let lines = sort.lines().iter();
    let lines = lines.map(|l| (l.kind(), l.depth(), words(l.name()), words(l.text())));
    let lines: Vec<_> = lines.collect();
    let expected = [
        (StepKind::Input, 0, "", "a list <A> of <n> numbers"),
        (StepKind::Output, 0, "", "<A> in rising order"),
        (StepKind::Procedure, 0, "Sort", "<A>"),
        (StepKind::For, 1, "", r"<i \gets 2> to <n>"),
        (StepKind::State, 2, "", r"<x \gets A[i]>"),
        (StepKind::If, 2, "", "<x < A[1]>"),
        (StepKind::State, 3, "", "@Insert(<A, 1, x>)"),
        (StepKind::ElseIf, 2, "", "<x = A[1]>"),
        (StepKind::State, 3, "", "keep it"),
        (StepKind::Else, 2, "", ""),
        (StepKind::State, 3, "", "look 100% further"),
        (StepKind::EndIf, 2, "", ""),
        (StepKind::EndFor, 1, "", ""),
        (StepKind::Return, 1, "", "<A>"),
        (StepKind::EndProcedure, 0, "", ""),
    ];
    let expected =
        expected.map(|(kind, depth, name, text)| (kind, depth, name.into(), text.into()));
    assert_eq!(lines, expected);
    assert_eq!(words(sort.lines()[4].comment()), "the next number");
}

#[test]
fn alg010_the_older_notation_with_capital_letters_is_read() {
    let text =
        r"\REQUIRE $n$ \STATE $s \gets 0$ \WHILE{\NOT done} \STATE $s$ \ENDWHILE \RETURN $s$";
    let read = Algorithm::parse(text).unwrap();
    let kinds: Vec<_> = read.lines().iter().map(AlgorithmLine::kind).collect();
    let expected = [
        StepKind::Input,
        StepKind::State,
        StepKind::While,
        StepKind::State,
        StepKind::EndWhile,
        StepKind::Return,
    ];
    assert_eq!(kinds, expected);
    assert_eq!(words(read.lines()[2].text()), "*not* done");
}

#[test]
fn alg011_text_within_a_line_keeps_its_parts() {
    for (text, expected) in [
        (r"\textbf{stop}  if\ \emph{done}", "*stop* if *done*"),
        (r"\texttt{x\_1} --- \textsc{Run}", "`x_1` — @Run"),
        (r"``a'' costs \$5~now\ldots", "“a” costs $5\u{a0}now…"),
        (r"{\(a\)} and $\{b\}$", r"<a> and <\{b\}>"),
        (r"\Call{F}{\Call{G}{x}, $y$}", "@F(@G(x), <y>)"),
        ("one \\Return{} two", "one RETURN two"),
        ("a\u{202e}b", "a‹U+202E›b"),
    ] {
        let read = Algorithm::new("", &[Step::new(StepKind::State, text)]).unwrap();
        assert_eq!(words(read.lines()[0].text()), expected, "{text}");
    }
}

#[test]
fn alg012_what_is_wrong_is_told_with_its_line() {
    use AlgorithmFault as F;
    let command = |name: &str| F::UnknownCommand(name.into());
    for (text, line, expected) in [
        ("", 1, F::Empty),
        ("% only a remark", 1, F::Empty),
        ("\\State a\n\\State \\foo", 2, command(r"\foo")),
        (
            "\\State a\n\n\\begin{figure}",
            3,
            command(r"\begin{figure}"),
        ),
        ("\\State a\n\\State {b", 2, F::MissingBrace),
        ("\\State a}", 1, F::MissingBrace),
        ("\\State a\n\\State $b", 2, F::MissingBrace),
        ("\\If a \\EndIf", 1, F::MissingArgument),
        ("\\State a\n\\EndIf", 2, F::NotOpen(StepKind::EndIf)),
        ("\\If{a}\n\\EndFor", 2, F::NotOpen(StepKind::EndFor)),
        (
            "\\If{a}\\Else\n\\Else\\EndIf",
            2,
            F::NotOpen(StepKind::Else),
        ),
        ("\\Loop\\State a\\ElsIf{b}", 1, F::NotOpen(StepKind::ElseIf)),
        ("\\Loop\n\\If{a}", 2, F::NotClosed(StepKind::If)),
    ] {
        assert_eq!(fault(text), (line, expected), "{text}");
    }
}

#[test]
fn alg012_a_mistake_is_told_where_it_stands() {
    for (text, line) in [
        ("\\State a\n\\caption{\\bad}", 2),
        ("\\If{$a$}\n\n\n  text \\bad\n\\EndIf", 4),
        ("\\State a\n b\n c \\bad", 3),
        ("\\State a\n b {c \\bad}", 2),
        ("\\State a\n\n\\Comment{\\bad}", 3),
        ("\\State a\n \\textbf b", 2),
        ("\\If{$a$}\n\n text\n\\EndFor", 4),
    ] {
        let error = Algorithm::parse(text).unwrap_err();
        assert_eq!(error.line(), line, "{text}");
    }
    let secret = format!("\\State \\{}", "secret".repeat(50));
    let error = Algorithm::parse(&secret).unwrap_err();
    assert_eq!(
        error.to_string(),
        "line 1 of the algorithm: a command is not known"
    );
    let AlgorithmFault::UnknownCommand(name) = error.fault() else {
        panic!("{error}");
    };
    assert_eq!(name.chars().count(), 42);
    let read = Algorithm::parse("\\caption[short]{A long one}\\State a---b--c").unwrap();
    assert_eq!(read.title(), [AlgorithmPiece::Words("A long one".into())]);
    let words = [AlgorithmPiece::Words("a—b–c".into())];
    assert_eq!(read.lines()[0].text(), words);
}

#[test]
fn alg013_too_much_is_refused() {
    assert_eq!(
        fault(&"a".repeat(MOST_BYTES + 1)),
        (1, AlgorithmFault::TooLong)
    );
    let lines = r"\State a ".repeat(MOST_LINES);
    assert_eq!(Algorithm::parse(&lines).unwrap().lines().len(), MOST_LINES);
    assert_eq!(
        fault(&format!("{lines}\\State b")).1,
        AlgorithmFault::TooLong
    );
    let nested = |deep| r"\Loop ".repeat(deep) + &r"\EndLoop ".repeat(deep);
    assert!(Algorithm::parse(&nested(MOST_DEPTH)).is_ok());
    assert_eq!(fault(&nested(MOST_DEPTH + 1)).1, AlgorithmFault::TooDeep);
    let braces = "\\State ".to_owned() + &"{".repeat(9_000) + &"}".repeat(9_000);
    assert_eq!(fault(&braces).1, AlgorithmFault::TooDeep);
    let calls = "\\State ".to_owned() + &r"\Call{".repeat(4_000);
    assert_eq!(fault(&calls).1, AlgorithmFault::MissingBrace);
}

#[test]
fn alg003_numbers_skip_what_is_not_counted_or_not_shown() {
    let sort = Algorithm::parse(SORT).unwrap();
    let whole: Vec<_> = sort.numbered(true).collect();
    assert_eq!(whole[0], (0, None));
    assert_eq!(whole[2], (2, Some(1)));
    assert_eq!(whole.last(), Some(&(14, Some(13))));
    let short: Vec<_> = sort.numbered(false).collect();
    assert_eq!(short.last(), Some(&(13, Some(10))));
}

#[test]
fn alg030_the_debug_output_holds_no_text() {
    let step = Step::new(StepKind::State, "secret").comment("secret");
    let read = Algorithm::new("secret", std::slice::from_ref(&step)).unwrap();
    assert!(!format!("{step:?} {read:?} {:?}", read.lines()[0].text()).contains("secret"));
}
