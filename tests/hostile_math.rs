//! Formulas that ask for too much (`MTH-010` to `MTH-013`): none may stop the program, and each is
//! read or refused in a moment, with a small stack as a browser has it.
#![cfg(feature = "math")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
// The rule against clocks protects the library; a test may measure.
#![allow(clippy::disallowed_methods)]

use std::time::{Duration, Instant};

use rune_kit_extended::model::math::{Formula, MathErrorKind, MathStyle, math_parts};

/// What a program in a browser has. Without optimization, as here, a step needs far more of it.
const STACK: usize = 1024 * 1024;
/// The most that `MTH-013` allows, and what a build without optimization may take.
const MOMENT: Duration = Duration::from_millis(if cfg!(debug_assertions) { 1_500 } else { 100 });

fn read(tex: String) -> Result<Formula, MathErrorKind> {
    let thread = std::thread::Builder::new().stack_size(STACK);
    let start = Instant::now();
    let shown: String = tex.chars().take(60).collect();
    let read = thread
        .spawn(move || {
            let read = Formula::parse(&tex, MathStyle::Display);
            if let Err(error) = &read
                && let Some(at) = error.at()
            {
                assert!(tex.get(at).is_some(), "a place within a letter: {tex}");
            }
            read.map_err(|e| e.kind())
        })
        .unwrap()
        .join();
    let read = read.unwrap_or_else(|_| panic!("{shown}"));
    assert!(start.elapsed() < MOMENT, "{shown}: {:?}", start.elapsed());
    read
}

fn nested(open: &str, close: &str, times: usize) -> String {
    format!("{}x{}", open.repeat(times), close.repeat(times))
}

#[test]
fn mth010_deep_formulas_are_refused_and_the_deepest_allowed_ones_fit_the_stack() {
    let pairs = [
        ("{", "}"),
        ("x^{", "}"),
        ("x_{", "}"),
        (r"\sqrt{", "}"),
        (r"\sqrt[3]{", "}"),
        (r"\frac{", "}{y}"),
        (r"\frac{y}{", "}"),
        (r"\left(", r"\right)"),
        (r"\underbrace{", "}"),
        (r"\overset{a}{", "}"),
        (r"\mathbf{", "}"),
        (r"\boldsymbol{", "}"),
        (r"\text{$", "$}"),
        (r"\hat{", "}"),
        (r"\begin{matrix}", r"\end{matrix}"),
        (r"\begin{cases}", r"\end{cases}"),
        (r"\begin{aligned}", r"\end{aligned}"),
        (
            r"\begin{matrix}\left(\frac{\sqrt{",
            r"}}{y}\right)\end{matrix}",
        ),
        (r"\substack{", "}"),
        (r"\ce{", "}"),
        (r"\ce{$", "$}"),
        (r"\cancel{", "}"),
        (r"\xrightarrow{", "}"),
        (r"\mathchoice{", "}{}{}{}"),
        (r"\color{red}{", "}"),
        (r"\Huge{", "}"),
        (r"\raisebox{1em}{", "}"),
        (r"\hbox{", "}"),
        (r"\pmb{", "}"),
        (r"\cfrac{", "}{y}"),
        (r"\binom{", "}{y}"),
        (r"\middle|", ""),
        ("%\\end{matrix}\n\\begin{matrix}", r"\end{matrix}"),
    ];
    for (open, close) in pairs {
        for times in (1..=26).chain([60, 130]) {
            let _ = read(nested(open, close, times));
        }
        let most = 3_900 / (open.len() + close.len());
        let deep = read(nested(open, close, most));
        assert!(deep.is_err(), "{open} was read {most} times deep");
    }
    for one in [
        r"\sqrt",
        r"\hat",
        r"\mathbf",
        r"\frac1",
        r"\displaystyle",
        r"\left(",
        "x^",
    ] {
        let _ = read(one.repeat(3_900 / one.len()) + "x");
    }
}

#[test]
fn mth011_commands_cannot_be_defined_so_no_short_text_grows() {
    for tex in [
        r"\def\a{\a\a}\a",
        r"\newcommand{\a}{x}\a",
        r"\let\a=\b",
        r"\gdef\a{x}",
        r"\global\def\a{x}",
        r"\expandafter\a\b",
    ] {
        assert_eq!(read(tex.into()), Err(MathErrorKind::Definition), "{tex}");
    }
}

#[test]
fn mth012_long_and_large_formulas_are_refused() {
    let wide = |part: &str| part.repeat(3_900 / part.len());
    assert_eq!(read("x+".repeat(3_000)), Err(MathErrorKind::TooLong));
    for tex in [
        wide("x+"),
        wide("x'"),
        wide(r"\sum_a^b"),
        wide(r"\boxed{x}"),
        wide("ü"),
        format!(r"\text{{{}}}", wide("日")),
        format!(r"\begin{{matrix}}{}\end{{matrix}}", wide("&")),
        format!(r"\begin{{matrix}}{}\end{{matrix}}", wide(r"x\\")),
        format!(
            r"\begin{{matrix}}{}{}\end{{matrix}}",
            "&".repeat(1_900),
            r"\\".repeat(900)
        ),
        format!(r"\begin{{array}}{{{}}}x\end{{array}}", wide("|c")),
        format!(r"\ce{{{}}}", wide("A->")),
        format!(r"\ce{{{}}}", wide("(")),
        format!(r"\ce{{{}}}", wide("1/")),
        format!(r"\ce{{{}}}", wide("H2+")),
        format!(r"\ce{{{}}}", wide("^")),
        format!(r"\pu{{{}}}", wide("1.")),
        format!(r"\left(\rule{{1em}}{{90em}}{}\right)", wide(r"\middle|")),
    ] {
        let _ = read(tex);
    }
    for tex in [
        r"\rule{1e30em}{1e30em}",
        r"\kern{99999999em}x",
        r"\kern-99999999em x",
        r"x\hspace{1e9em}y",
        r"\raisebox{1e9em}{x}",
        r"\rule{NaNem}{1em}",
    ] {
        assert!(
            read(tex.into()).is_err_and(|kind| kind != MathErrorKind::TooLong)
                || read(tex.into()).unwrap().extent().width < 1_001.0,
            "{tex}"
        );
    }
}

/// A simple generator, so that a failure comes back with the same number.
fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 16) as usize
}

#[test]
fn mth013_no_mixture_of_commands_stops_the_reader() {
    const PIECES: [&str; 78] = [
        "{",
        "}",
        "{",
        "}",
        "x",
        "2",
        "+",
        "=",
        "^",
        "_",
        "^",
        "_",
        "'",
        "&",
        "\\\\",
        "$",
        " ",
        "%",
        "\n",
        "#1",
        "~",
        "[",
        "]",
        "(",
        ")",
        "|",
        "<",
        "é",
        "日",
        "\u{301}",
        "\u{202e}",
        "\0",
        "😀",
        "\\",
        r"\frac",
        r"\sqrt",
        r"\sum",
        r"\int",
        r"\left",
        r"\right",
        r"\middle",
        r"\begin{matrix}",
        r"\end{matrix}",
        r"\begin{array}{c|c}",
        r"\end{array}",
        r"\begin{CD}",
        r"\end{CD}",
        "@>>>",
        r"\hline",
        r"\text",
        r"\ce",
        r"\pu",
        "->",
        r"\over",
        r"\limits",
        r"\hat",
        r"\underbrace",
        r"\color{red}",
        r"\Large",
        r"\displaystyle",
        r"\operatorname",
        r"\char`",
        r"\kern1em",
        r"\rule{1em}{2em}",
        r"\verb|a|",
        r"\tag{1}",
        r"\substack",
        r"\genfrac",
        r"\cancel",
        r"\mathbb",
        r"\not",
        r"\vec",
        r"\xrightarrow",
        r"\href{a}",
        r"\phantom",
        r"\cr",
        r"\relax",
        "1e9",
    ];
    let start = Instant::now();
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    while start.elapsed() < Duration::from_secs(8) {
        let mut tex = String::new();
        for _ in 0..next(&mut seed) % 24 + 1 {
            tex.push_str(PIECES[next(&mut seed) % PIECES.len()]);
        }
        let _ = read(tex);
    }
}

#[test]
fn mth013_text_with_many_signs_of_formulas_is_read_in_a_moment() {
    for part in ["$", "$$", r"\(", r"\[", "$x", r"\$", "$ a", r"\\(", "$x$1"] {
        let text = part.repeat(200_000 / part.len());
        let start = Instant::now();
        let parts = math_parts(&text).len();
        assert!(
            start.elapsed() < MOMENT,
            "{part}: {parts} in {:?}",
            start.elapsed()
        );
    }
}
