//! `math-typesetting@v1`.

use rune_kit_extended::model::export::PdfWriter;
use rune_kit_extended::model::math::{
    Formula, MOST_BYTES, MathErrorKind, MathPart, MathStyle, math_parts,
};
use rune_kit_extended::rune::{Color, Runtime, TextStyle, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{
    MathView, NOTICE, math, math_line, math_line_size, math_line_words, math_words,
};
use rune_kit_extended::view::messages::MathMessages;

use crate::common::{Ink, Show, drawing, in_order, show};
use crate::support::{nodes, rect};

const SIZE: (f32, f32) = (700.0, 500.0);

fn set(tex: &str, style: MathStyle) -> Formula {
    Formula::parse(tex, style).unwrap_or_else(|e| panic!("{tex}: {e:?}"))
}

fn kind(tex: &str) -> MathErrorKind {
    let read = Formula::parse(tex, MathStyle::Display);
    read.err()
        .unwrap_or_else(|| panic!("{} bytes were set: {tex:.60}", tex.len()))
        .kind()
}

/// A formula of its own in black on light ground, with the key `f`.
fn draw(tex: &str, points: f32, size: (f32, f32)) -> Runtime<Show> {
    let formula = set(tex, MathStyle::Display);
    show(Kit::neutral(false), size, move |kit| {
        MathView::new(&formula)
            .size(points)
            .color(Color::BLACK)
            .build("f", kit)
    })
}

fn near(tex: &str, style: MathStyle, height: f32, depth: f32) {
    let extent = set(tex, style).extent();
    assert!(
        (extent.height - height).abs() < 0.01 && (extent.depth - depth).abs() < 0.01,
        "{tex} is {} high and {} deep, not {height} and {depth}",
        extent.height,
        extent.depth
    );
}

/// `MTH-001`: the notation of KaTeX and mhchem is set, in both styles, and the formula keeps its text and style.
#[test]
fn mth001_formulas_of_the_notation_are_set_in_both_styles() {
    let known = [
        r"x_{1,2} = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
        r"\sum_{i=1}^{n} i = \binom{n+1}{2}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\begin{cases} 1 & x > 0 \\ 0 & \text{else} \end{cases}",
        r"\lim_{x \to 0} \left( \int_0^\infty e^{-x} \, dx \right)",
        r"\ce{2H2 + O2 -> 2H2O}",
        r"\pu{9.81 m s-2}",
    ];
    for tex in known {
        for style in [MathStyle::Text, MathStyle::Display] {
            let formula = set(tex, style);
            assert_eq!((formula.tex(), formula.style()), (tex, style));
            assert!(formula.extent().width > 0.0, "{tex} has no width");
            let kept = math(tex, style).unwrap();
            assert_eq!(kept, formula, "math() and parse() differ for {tex}");
        }
    }
}

/// `MTH-002`, J1.1: each part stands where the rules of TeX put it. The numbers are the measures of Computer Modern and
/// the parameters of Appendix G, which KaTeX uses (em):
/// letters: x 0.4306 high, digits 0.6444; script size 0.7; `sup1` 0.413, `sup2` 0.363, `sub1` 0.15; axis 0.25.
#[test]
fn mth002_parts_stand_where_the_rules_of_tex_put_them() {
    use MathStyle::{Display, Text};
    near("x", Text, 0.4306, 0.0);
    // 0.363 + 0.7 * 0.6444 = 0.8141 within a line, 0.413 + 0.4511 = 0.8641 on its own.
    near("x^2", Text, 0.8141, 0.0);
    near("x^2", Display, 0.8641, 0.0);
    // The index goes down by 0.15 and the digit has no depth.
    near("x_1", Text, 0.4306, 0.15);
    // Numerator: 0.394 + 0.4511 = 0.8451 (num2), denominator: 0.345 (denom2).
    near(r"\frac{1}{2}", Text, 0.8451, 0.345);
    // Numerator: 0.677 + 0.6444 = 1.3214 (num1), denominator: 0.686 (denom1).
    near(r"\frac{1}{2}", Display, 1.3214, 0.686);
    // Two rows of 1.2 em around the axis: 1.2 + 0.25 and 1.2 - 0.25.
    near(
        r"\begin{matrix} a & b \\ c & d \end{matrix}",
        Text,
        1.45,
        0.95,
    );
    // The smallest sign of a root is 1 em: clearance (0.05 + 0.96 - 0.6444) / 2 = 0.1828, so the depth is
    // 1 - 0.6444 - 0.1828 - 0.04 = 0.1328 and the height 0.6444 + 0.1828 + 0.04 + 0.04 = 0.9072.
    near(r"\sqrt{2}", Text, 0.9072, 0.1328);
}

/// `MTH-002`: limits stand above and below the sum on its own line and beside it within a line.
#[test]
fn mth002_limits_stand_above_and_below_only_on_a_line_of_their_own() {
    let tex = r"\sum_{i=1}^{n}";
    let bare = |style| set(r"\sum", style).extent();
    let (own, inner) = (
        set(tex, MathStyle::Display).extent(),
        set(tex, MathStyle::Text).extent(),
    );
    // Above and below: higher and deeper than the sign by at least the script letters, and hardly wider.
    assert!(own.height > bare(MathStyle::Display).height + 0.3);
    assert!(own.depth > bare(MathStyle::Display).depth + 0.45);
    // Beside it: wider by "i=1" in script size, which is more than 0.7 em.
    assert!(inner.width > bare(MathStyle::Text).width + 0.7);
    assert!(inner.height < own.height && inner.depth < own.depth);
}

/// `MTH-002`: a bracket of `\left` and `\right` grows with what it holds.
#[test]
fn mth002_brackets_grow_with_what_they_hold() {
    let inner = r"\begin{matrix} a \\ b \\ c \\ d \end{matrix}";
    let held = set(inner, MathStyle::Display).extent();
    let around = set(&format!(r"\left( {inner} \right)"), MathStyle::Display).extent();
    // TeX covers at least 90.1 % of the height (`\delimiterfactor`).
    assert!(around.height + around.depth >= 0.901 * (held.height + held.depth));
    assert!(around.width > held.width + 0.5, "two brackets need room");
    let ink = Ink::of(&mut draw(
        &format!(r"\left( \textcolor{{red}}{{{inner}}} \right)"),
        30.0,
        SIZE,
    ));
    let red = ink.edges(|x, y| ink.is_red(x, y)).unwrap();
    let black = ink.edges(|x, y| ink.is_black(x, y)).unwrap();
    assert!(
        black[0] < red[0] && black[2] > red[2],
        "one bracket each side"
    );
    assert!(black[3] - black[1] >= 0.9 * (red[3] - red[1]));
}

/// `MTH-003`: width, height and depth in em.
#[test]
fn mth003_a_formula_tells_its_extent() {
    // Computer Modern: x is 0.5715 wide and has no depth, y goes 0.1944 below the line.
    let x = set("x", MathStyle::Text).extent();
    assert!((x.width - 0.5715).abs() < 0.01, "x is {} wide", x.width);
    assert!(x.depth.abs() < 0.01);
    let y = set("y", MathStyle::Text).extent();
    assert!((y.depth - 0.1944).abs() < 0.01, "y is {} deep", y.depth);
    let twice = set("xx", MathStyle::Text).extent();
    assert!((twice.width - 2.0 * x.width).abs() < 0.01);
}

/// `MTH-003`: letters that are pushed back, up or down still lie within the extent, so the view has room for them.
#[test]
fn mth003_moved_letters_lie_within_the_extent() {
    for tex in [
        r"x\hspace{-3em}H",
        r"\hspace{-2em}Hx",
        r"\llap{HHH}x",
        r"\rlap{HHH}x",
        r"x\raisebox{3em}{H}",
        r"x\raisebox{-3em}{H}",
    ] {
        let mut rt = draw(tex, 30.0, SIZE);
        let [left, top, width, height] = rect(&rt, "f");
        let ink = Ink::of(&mut rt)
            .all()
            .unwrap_or_else(|| panic!("{tex} is empty"));
        // The ink of an upright letter starts close to its origin; 0.1 em for what leans over.
        let air = 3.0 * 1.21;
        assert!(
            ink[0] >= left - air && ink[1] >= top - air,
            "{tex}: ink {ink:?} in {:?}",
            [left, top, width, height]
        );
        assert!(
            ink[2] <= left + width + air && ink[3] <= top + height + air,
            "{tex}: ink {ink:?} in {:?}",
            [left, top, width, height]
        );
    }
}

/// `MTH-004`: at every height the sign reaches from the line above to the foot of what is in it, without a gap.
#[test]
fn mth004_the_sign_of_a_root_reaches_from_line_to_foot_at_every_height() {
    for em in ["0.3", "0.9", "1.4", "2", "2.7", "3.5", "5", "9"] {
        let tex = format!(r"\sqrt{{\textcolor{{red}}{{\rule{{1em}}{{{em}em}}}}}}");
        let ink = Ink::of(&mut draw(&tex, 24.0, SIZE));
        let red = ink.edges(|x, y| ink.is_red(x, y)).expect("the content");
        let black = ink.edges(|x, y| ink.is_black(x, y)).expect("the sign");
        let before = |x: usize| (x as f32) < red[0] * 2.0 - 1.0;
        let sign = ink
            .edges(|x, y| before(x) && ink.strength(x, y) > 90)
            .unwrap();
        assert!(sign[1] <= black[1] + 1.0, "{em}: the sign misses the line");
        assert!(
            sign[3] >= red[3] - 1.0,
            "{em}: the sign ends above the foot"
        );
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let rows = (sign[1] * 2.0) as usize + 1..(red[3] * 2.0) as usize - 1;
        for y in rows {
            let any = (0..ink.width).any(|x| before(x) && ink.strength(x, y) > 60);
            assert!(any, "{em}: a gap in the sign at row {y}");
        }
    }
}

/// `MTH-006`: a letter that the fonts of KaTeX lack is drawn, with the room that it needs.
#[test]
fn mth006_letters_of_other_fonts_get_their_room() {
    let tex = r"\textcolor{blue}{\rule{0.2em}{1em}}\textcolor{red}{\text{ЖЩЖЩ}}\textcolor{blue}{\rule{0.2em}{1em}}";
    let ink = Ink::of(&mut draw(tex, 30.0, SIZE));
    let red = ink
        .edges(|x, y| ink.is_red(x, y))
        .expect("no letters drawn");
    let blue = ink.edges(|x, y| ink.is_blue(x, y)).expect("no bars drawn");
    // Four wide capitals need more than two em of the formula.
    assert!(red[2] - red[0] > 2.0 * 30.0, "{red:?}");
    // Bar, letters, bar: the letters lie between the bars, which are 0.2 em (7 points) wide.
    let bar = 0.2 * 30.0;
    assert!(red[0] >= blue[0] + bar - 1.0, "{red:?} over {blue:?}");
    assert!(red[2] <= blue[2] - bar + 1.0, "{red:?} over {blue:?}");
}

/// `MTH-007`: the color of the text around, except where the author wrote another.
#[test]
fn mth007_parts_take_the_color_of_the_text_unless_they_have_their_own() {
    let formula = set(r"HH \textcolor{blue}{HH}", MathStyle::Display);
    let mut rt = show(Kit::neutral(false), SIZE, move |kit| {
        MathView::new(&formula)
            .size(40.0)
            .color(Color::srgb(0x00ff_0000))
            .build("f", kit)
    });
    let ink = Ink::of(&mut rt);
    let red = ink.edges(|x, y| ink.is_red(x, y)).expect("the given color");
    let blue = ink.edges(|x, y| ink.is_blue(x, y)).expect("the own color");
    assert!(red[2] <= blue[0], "{red:?} before {blue:?}");
    assert!(ink.edges(|x, y| ink.is_black(x, y)).is_none());
}

fn nested(open: &str, inner: &str, close: &str, times: usize) -> String {
    format!("{}{inner}{}", open.repeat(times), close.repeat(times))
}

/// `MTH-010`: 16 parts within each other pass, 17 are refused; 4 tables pass, 5 are refused.
#[test]
fn mth010_depth_is_refused_one_above_the_limit() {
    for (open, close) in [("{", "}"), (r"\sqrt{", "}"), (r"\frac{1}{", "}")] {
        let fits = nested(open, "x", close, 16);
        assert!(Formula::parse(&fits, MathStyle::Display).is_ok(), "{fits}");
        assert_eq!(
            kind(&nested(open, "x", close, 17)),
            MathErrorKind::TooDeep,
            "{open}"
        );
    }
    let (open, close) = (r"\begin{matrix}", r"\end{matrix}");
    assert!(Formula::parse(&nested(open, "x", close, 4), MathStyle::Display).is_ok());
    assert_eq!(
        kind(&nested(open, "x", close, 5)),
        MathErrorKind::TooDeep,
        "five tables"
    );
}

/// `MTH-010`: what passes is set with a stack of 1 MB, and what is far too deep is refused with it.
#[test]
fn mth010_a_stack_of_one_megabyte_is_enough() {
    let small = std::thread::Builder::new().stack_size(1024 * 1024);
    let run = small.spawn(|| {
        for (open, close) in [
            ("{", "}"),
            (r"\sqrt{", "}"),
            (r"\frac{1}{", "}"),
            ("x^{", "}"),
            (r"\left(", r"\right)"),
            (r"\text{", "}"),
        ] {
            let fits = nested(open, "x", close, 16);
            Formula::parse(&fits, MathStyle::Display).map_err(|e| format!("{fits}: {e:?}"))?;
            let deep = nested(open, "x", close, 300);
            if Formula::parse(&deep, MathStyle::Display).is_ok() {
                return Err(format!("{open} 300 times was set"));
            }
        }
        let tables = nested(r"\begin{matrix}", "x", r"\end{matrix}", 4);
        Formula::parse(&nested("{", &tables, "}", 12), MathStyle::Display)
            .map_err(|e| format!("{e:?}"))?;
        Ok(())
    });
    let end: Result<(), String> = run.unwrap().join().expect("the stack was too small");
    end.unwrap();
}

/// `MTH-011`: every command of TeX and LaTeX that defines a command is refused.
#[test]
fn mth011_definitions_are_refused() {
    for tex in [
        r"\def\a{x}\a",
        r"\gdef\a{x}\a",
        r"\edef\a{x}\a",
        r"\xdef\a{x}\a",
        r"\let\a=x \a",
        r"\newcommand{\a}{x}\a",
        r"\renewcommand{\frac}{x}\frac",
        r"\providecommand{\a}{x}\a",
        r"\global\def\a{x}\a",
    ] {
        assert_eq!(kind(tex), MathErrorKind::Definition, "{tex}");
    }
}

/// `MTH-012`: 4,000 bytes and a side of 1,000 em pass; one more is refused.
#[test]
fn mth012_length_and_size_are_refused_one_above_the_limit() {
    assert_eq!(MOST_BYTES, 4000);
    let fits = format!("x{}", " ".repeat(3999));
    assert!(Formula::parse(&fits, MathStyle::Display).is_ok());
    assert_eq!(kind(&format!("{fits} ")), MathErrorKind::TooLong);
    // Bytes count, not letters: 2,001 letters of two bytes.
    assert_eq!(
        kind(&format!(r"\text{{{}}}", "ä".repeat(1998))),
        MathErrorKind::TooLong
    );
    for (fits, over) in [
        (r"\rule{999em}{1em}", r"\rule{1001em}{1em}"),
        (r"\rule{1em}{999em}", r"\rule{1em}{1001em}"),
    ] {
        assert!(Formula::parse(fits, MathStyle::Display).is_ok(), "{fits}");
        assert_eq!(kind(over), MathErrorKind::TooLarge, "{over}");
    }
    // 3,000 letters of more than 0.5 em each are wider than 1,000 em.
    assert_eq!(kind(&"m".repeat(3000)), MathErrorKind::TooLarge);
}

/// `MTH-013`: no text ends the program; each gives a formula or a mistake.
#[test]
fn mth013_no_text_ends_the_program() {
    let long = [
        "{".repeat(4000),
        "}".repeat(4000),
        "^".repeat(4000),
        "$".repeat(4000),
        "\\".repeat(3999),
        "&".repeat(4000),
        r"\left(".repeat(600),
        r"\begin{matrix}".repeat(280),
        r"\sqrt".repeat(790),
        r"\\".repeat(1990),
        "x^".repeat(2000),
        "'".repeat(3999),
        "\u{301}".repeat(2000),
    ];
    let short = [
        r"\rule{1e38em}{1em}",
        r"\rule{-99999999999999999999em}{1em}",
        r"\hspace{nanem}",
        r"\kern",
        r"\text{\u{0}}",
        "\0",
        "\u{202e}x",
        "👩‍👩‍👧",
        r"\char",
        r"\char99999999999",
        r"\begin{array}{",
        r"\begin{}",
        r"\end{matrix}",
        r"\verb|",
        r"\href{javascript:x}{y}",
        r"\includegraphics{x}",
        r"\color{",
        r"\color{#zz}{x}",
        r"\ce{",
        r"\ce{->[",
        r"\pu{",
        r"\genfrac{}{}{}{}{}{}",
        "%",
    ];
    for text in long.iter().map(String::as_str).chain(short) {
        for style in [MathStyle::Text, MathStyle::Display] {
            if let Ok(formula) = Formula::parse(text, style) {
                let extent = formula.extent();
                let sides = [extent.width, extent.height, extent.depth];
                // What is set keeps to the limit of a side (`limits.side_em`).
                assert!(
                    sides.iter().all(|s| s.is_finite() && *s <= 1000.5),
                    "{text:.60}: {sides:?}"
                );
            }
        }
    }
}

/// `MTH-014`, J3.2: each kind of mistake has its name.
#[test]
fn mth014_a_mistake_tells_its_kind() {
    for (tex, expected) in [
        ("", MathErrorKind::Empty),
        (r"a + \foobar", MathErrorKind::UnknownCommand),
        (r"\sqrt{2", MathErrorKind::MissingBrace),
        (r"2}", MathErrorKind::MissingBrace),
        (r"\frac{1}", MathErrorKind::MissingArgument),
        (r"\sqrt", MathErrorKind::MissingArgument),
        ("x^1^2", MathErrorKind::DoubleScript),
        ("x_1_2", MathErrorKind::DoubleScript),
        ("a & b", MathErrorKind::Syntax),
    ] {
        assert_eq!(kind(tex), expected, "{tex}");
    }
    let error = Formula::parse(r"a + \foobar b", MathStyle::Text).unwrap_err();
    assert_eq!(
        error.command().map(|c| c.trim_start_matches('\\')),
        Some("foobar")
    );
}

/// `MTH-014`: the place lies between whole letters, covers the mistake, and is empty at the end of a text that goes on.
#[test]
fn mth014_a_mistake_tells_its_place() {
    let text = r"\text{äöü€} + \foobar b";
    let at = Formula::parse(text, MathStyle::Text)
        .unwrap_err()
        .at()
        .expect("the place of an unknown command");
    let wrong = text.find(r"\foobar").unwrap();
    assert!(at.start < wrong + 7 && at.end > wrong, "{at:?} in {text}");

    let open = r"\sqrt{2";
    let at = Formula::parse(open, MathStyle::Text).unwrap_err().at();
    assert_eq!(at, Some(open.len()..open.len()));

    for text in [
        "ä^ä^ä",
        r"\text{€",
        r"\frac{€}",
        r"€}€",
        r"€\foo€",
        "€ & €",
        r"\ce{€",
        r"👩‍👩‍👧\x👩‍👩‍👧",
    ] {
        let error = Formula::parse(text, MathStyle::Text).unwrap_err();
        if let Some(at) = error.at() {
            assert!(at.start <= at.end && at.end <= text.len(), "{text}: {at:?}");
            assert!(
                text.is_char_boundary(at.start) && text.is_char_boundary(at.end),
                "{text}: {at:?}"
            );
        }
    }
}

/// The formulas of a text, and all its words in one.
fn split(text: &str) -> (Vec<(&str, MathStyle, &str)>, String) {
    let (mut formulas, mut words) = (Vec::new(), String::new());
    for part in math_parts(text) {
        match part {
            MathPart::Words(w) => words.push_str(w),
            MathPart::Formula { tex, style, source } => formulas.push((tex, style, source)),
        }
    }
    (formulas, words)
}

/// `MTH-020`, J2.1: the four pairs of signs.
#[test]
fn mth020_formulas_stand_between_their_signs() {
    use MathStyle::{Display, Text};
    for (source, style) in [
        ("$x+1$", Text),
        (r"\(x+1\)", Text),
        ("$$x+1$$", Display),
        (r"\[x+1\]", Display),
    ] {
        let text = format!("Let {source} be");
        let (formulas, words) = split(&text);
        assert_eq!(formulas, [("x+1", style, source)], "{source}");
        assert_eq!(words, "Let  be");
    }
}

/// `MTH-020`, J2.1: amounts stay amounts.
#[test]
fn mth020_amounts_are_no_formulas() {
    for text in [
        "It costs $5 or $8.",
        "from $5 to$10 each",
        "a $ x$ b",
        "a $x $ b",
        "only one $x here",
    ] {
        let (formulas, words) = split(text);
        assert!(formulas.is_empty(), "{text}: {formulas:?}");
        assert_eq!(words, text);
    }
    let (formulas, words) = split(r"\$x\$ is \$5");
    assert!(formulas.is_empty(), "{formulas:?}");
    assert_eq!(words, "$x$ is $5", "`\\$` is a dollar sign");
}

/// `MTH-021`: the 200 formulas of the limit are set, each further one stays as it is written.
#[test]
fn mth021_formulas_beyond_the_limit_stay_as_written() {
    let text = "a $x$ ".repeat(202);
    let (formulas, words) = split(&text);
    assert_eq!(formulas.len(), 200);
    assert_eq!(words.matches("$x$").count(), 2);
    assert_eq!(words.matches('a').count(), 202);
}

fn style() -> TextStyle {
    TextStyle::new(20.0, 400.0)
}

fn line(text: &'static str) -> Runtime<Show> {
    show(Kit::neutral(false), SIZE, move |kit| {
        math_line(text, style(), Color::BLACK, kit).key("line")
    })
}

/// `MTH-021`, J2.2: a formula that cannot be read stands in the line as it is written.
#[test]
fn mth021_a_formula_that_cannot_be_read_stays_as_written() {
    for text in [r"So $\frac{1$ is open", r"So $\foobar$ is open"] {
        let words = math_line_words(text, &Kit::neutral(false));
        assert_eq!(words, text);
        let mut rt = line(text);
        let all = nodes(&mut rt);
        assert!(all.iter().any(|n| n["name"] == text), "{text}: {all:#?}");
    }
}

/// `MTH-022`: a formula stands on the baseline of its line.
#[test]
fn mth022_a_formula_stands_on_the_baseline() {
    // The bar has no depth, as the letter H.
    let ink = Ink::of(&mut line(r"HHH $\textcolor{red}{\rule{1em}{2em}}$ HHH"));
    let red = ink.edges(|x, y| ink.is_red(x, y)).unwrap();
    let black = ink.edges(|x, y| ink.is_black(x, y)).unwrap();
    assert!((red[3] - black[3]).abs() <= 1.0, "{red:?} beside {black:?}");
    // `sizes.within_a_line`: the em is 1.1 times the text, so the bar is 2 * 1.1 * 20 points high.
    assert!((red[3] - red[1] - 44.0).abs() <= 1.5, "{red:?}");
}

/// `MTH-022`: `math_line_size` tells the size before the line is built.
#[test]
fn mth022_the_size_of_a_line_is_known_before_it_is_built() {
    let plain = math_line_size("Only words", style());
    for text in [
        "Only words",
        "Let $x$ be",
        r"Half is $\frac{\frac{1}{2}}{\frac{3}{4}}$ here",
        r"A root $\sqrt{\begin{matrix}a\\b\\c\end{matrix}}$",
    ] {
        let [wide, high] = math_line_size(text, style());
        let [_, _, width, height] = rect(&line(text), "line");
        assert!((wide - width).abs() <= 1.0, "{text}: {wide} and {width}");
        assert!((high - height).abs() <= 1.0, "{text}: {high} and {height}");
    }
    let tall = math_line_size(r"$\begin{matrix}a\\b\\c\end{matrix}$", style());
    // Three rows of 1.2 em of 22 points.
    assert!(tall[1] >= 79.0 && tall[1] > plain[1], "{tall:?}");
}

/// `MTH-023`, J1.3: a wide formula scrolls in its room, and its letters stay whole.
#[test]
fn mth023_a_wide_formula_scrolls_and_keeps_its_letters_whole() {
    let tex = r"\left\{ \int_a^b fgjy \right\} + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let held = |room: f32| {
        let formula = set(tex, MathStyle::Display);
        show(Kit::neutral(false), (room + 40.0, 300.0), move |kit| {
            let view = MathView::new(&formula).size(30.0).color(Color::BLACK);
            col().w(room).child(view.build("f", kit))
        })
    };
    let (mut narrow, mut wide) = (held(320.0), held(1600.0));
    let [left, _, width, _] = rect(&narrow, "f");
    assert!(left + width <= 341.0, "wider than the window");
    let below = narrow.elements();
    assert!(
        below.iter().any(|e| e.scroll_axes[0] && e.rect[2] <= 321.0),
        "nothing scrolls sideways"
    );
    // The bracket and the integral are the same in both: 100 points from the left, far from the cut.
    let start = |rt: &mut Runtime<Show>| {
        let ink = Ink::of(rt);
        ink.edges(|x, y| x < 200 && ink.strength(x, y) > 90)
            .unwrap()
    };
    let (cut, whole) = (start(&mut narrow), start(&mut wide));
    assert!(
        (cut[3] - cut[1] - (whole[3] - whole[1])).abs() <= 0.5,
        "{cut:?} is not as high as {whole:?}"
    );
    assert!((cut[0] - whole[0]).abs() <= 0.5, "{cut:?}, {whole:?}");
}

fn said(tex: &str, kit: &Kit) -> String {
    math_words(&set(tex, MathStyle::Display), kit)
}

/// `MTH-030`, J1.2: a formula has words in English and German.
#[test]
fn mth030_a_formula_has_words_in_both_languages() {
    let english = Kit::neutral(false);
    let german = english.with_ext(MathMessages::german());
    for (kit, messages) in [
        (&english, MathMessages::default()),
        (&german, MathMessages::german()),
    ] {
        let half = said(r"\frac{1}{2}", kit);
        in_order(&half, &[&messages.fraction, "1", &messages.over, "2"]);
        in_order(&said(r"\sqrt{2}", kit), &[&messages.root, "2"]);
        in_order(&said("x_1", kit), &["x", &messages.index, "1"]);
        assert!(said("x^2", kit).contains(&messages.squared));
        assert_eq!(half, messages.say(&set(r"\frac{1}{2}", MathStyle::Display)));
    }
    // J1.2 gives these words.
    in_order(
        &said(r"x_{1,2} = \frac{-b \pm \sqrt{b^2-4ac}}{2a}", &english),
        &["x sub 1", "2", "equals fraction negative b plus or minus"],
    );
    for tex in [r"\frac{1}{2}", r"\sqrt{2}", "x_1", r"a \pm b"] {
        assert_ne!(said(tex, &english), said(tex, &german), "{tex}");
    }
}

/// `MTH-030`: the words say where a part ends, so that two formulas never sound alike.
#[test]
fn mth030_words_say_where_each_part_ends() {
    for messages in [MathMessages::default(), MathMessages::german()] {
        let kit = Kit::neutral(false).with_ext(messages);
        for (one, other) in [
            (r"\frac{a}{b+c}", r"\frac{a}{b}+c"),
            (r"\sqrt{a+b}", r"\sqrt{a}+b"),
            ("x^{a+b}", "x^{a}+b"),
            ("x_{a+b}", "x_{a}+b"),
        ] {
            assert_ne!(said(one, &kit), said(other, &kit), "{one} and {other}");
        }
    }
}

/// `MTH-031`: a formula of its own is a picture whose name are its words; the host can give another.
#[test]
fn mth031_a_formula_of_its_own_is_a_picture_with_its_words() {
    let pictures = |rt: &mut Runtime<Show>| -> Vec<String> {
        let all = nodes(rt).into_iter();
        all.filter(|n| n["role"] == "image" || n["role"] == "img")
            .map(|n| n["name"].as_str().unwrap_or("").to_owned())
            .collect()
    };
    let tex = r"\frac{1}{2}";
    let words = said(tex, &Kit::neutral(false));
    assert_eq!(pictures(&mut draw(tex, 20.0, SIZE)), [words]);

    let formula = set(tex, MathStyle::Display);
    let mut named = show(Kit::neutral(false), SIZE, move |kit| {
        MathView::new(&formula).label("One half").build("f", kit)
    });
    assert_eq!(pictures(&mut named), ["One half"]);
}

/// `MTH-031`: a text with formulas is read as one sentence.
#[test]
fn mth031_a_text_with_formulas_is_one_sentence() {
    let mut rt = line(r"Let $\frac{1}{2}$ be half");
    let half = math_words(&set(r"\frac{1}{2}", MathStyle::Text), &Kit::neutral(false));
    let all = nodes(&mut rt);
    let read: Vec<&str> = all
        .iter()
        .filter_map(|n| n["name"].as_str())
        .filter(|n| n.contains("Let"))
        .collect();
    assert!(!read.is_empty(), "{all:#?}");
    for sentence in &read {
        in_order(sentence, &["Let", &half, "be half"]);
    }
    let twice = all
        .iter()
        .filter(|n| n["name"].as_str().is_some_and(|n| n == half));
    assert_eq!(twice.count(), 0, "the formula is read a second time");
}

/// `MTH-040`, J3.3: a file of SVG or PDF holds curves, no letters and no picture.
#[test]
fn mth040_files_hold_curves() {
    let mut rt = draw(r"\frac{x+1}{\sqrt{2}}", 20.0, SIZE);
    let drawn = drawing(&mut rt, [300.0, 200.0]);
    let svg = String::from_utf8(drawn.svg("Formula")).unwrap();
    assert!(svg.contains("<path"), "{svg:.400}");
    assert!(
        !svg.contains("<text") && !svg.contains("<image"),
        "{svg:.400}"
    );
    let mut writer = PdfWriter::new("Formula");
    writer.add_drawing(&drawn).unwrap();
    let pdf = writer.finish().expect("one page");
    let holds = |word: &[u8]| pdf.windows(word.len()).any(|w| w == word);
    assert!(!holds(b"/BaseFont"), "the file holds letters");
    assert!(!holds(b"/Subtype /Image") && !holds(b"/Subtype/Image"));
}

/// `MTH-040`: no line is thinner than `sizes.least_line`, 1 point.
#[test]
fn mth040_no_line_is_thinner_than_a_point() {
    // Nothing but the line of the fraction. At 6 points TeX would draw it 0.04 * 6 * 1.21 = 0.3 points thick.
    let ink = Ink::of(&mut draw(
        r"\frac{\hspace{9em}}{\hspace{9em}}",
        6.0,
        (200.0, 100.0),
    ));
    let found = ink.edges(|x, y| ink.strength(x, y) > 30).expect("the line");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let middle = (found[0] + found[2]) as usize;
    let full: u32 = ink.ground().iter().map(|v| u32::from(*v)).sum();
    let covered: u32 = (0..ink.height).map(|y| ink.strength(middle, y)).sum();
    // Two pixels are a point; blending may take a little.
    #[allow(clippy::cast_precision_loss)]
    let points = covered as f32 / full as f32 / 2.0;
    assert!(points >= 0.9, "the line is {points} points thick");
}

/// `MTH-041`: the host gets the license texts of engine and fonts.
#[test]
fn mth041_the_license_texts_are_there() {
    assert!(NOTICE.contains("RaTeX") && NOTICE.contains("KaTeX"));
    for word in ["license", "font", "copyright"] {
        assert!(NOTICE.to_lowercase().contains(word), "{word} is missing");
    }
}
