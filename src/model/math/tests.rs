use super::*;

fn ok(tex: &str) -> Formula {
    Formula::parse(tex, MathStyle::Display).unwrap_or_else(|e| panic!("{tex}: {e}"))
}

fn letters(formula: &Formula) -> Vec<(char, [f32; 2], f32)> {
    let letter = |mark: &MathMark| match mark {
        MathMark::Letter { sign, at, size, .. } => Some((*sign, *at, *size)),
        _ => None,
    };
    formula.marks().iter().filter_map(letter).collect()
}

fn letter(formula: &Formula, sign: char) -> ([f32; 2], f32) {
    let found = letters(formula).into_iter().find(|(s, ..)| *s == sign);
    let (_, at, size) = found.unwrap_or_else(|| panic!("no {sign}"));
    (at, size)
}

/// The rules of TeX: exponents stand higher and smaller, the parts of a fraction above and below
/// its line, limits above and below a sum.
#[test]
fn mth002_parts_stand_where_tex_puts_them() {
    let power = ok("x^2_i");
    let base = letter(&power, 'x');
    let up = letter(&power, '2');
    assert!(up.0[1] < base.0[1] - 0.3 && up.1 < 0.8 * base.1);
    let half = ok(r"\frac{1}{2}");
    let line = half.marks().iter().find_map(|m| match m {
        MathMark::Area([_, top, _, _], _) => Some(*top),
        _ => None,
    });
    let line = line.unwrap();
    assert!(letter(&half, '1').0[1] < line && letter(&half, '2').0[1] > line);
    let sum = r"\sum_{1}^{2}";
    let (own, within) = (ok(sum), Formula::parse(sum, MathStyle::Text).unwrap());
    let left = |f: &Formula| letter(f, '2').0[0];
    assert!(left(&own) < 1.0 && left(&within) > 1.0, "beside the sign");
    assert!(own.extent().height > within.extent().height);
}

/// Nothing is drawn outside of the size that a formula says.
#[test]
fn mth003_the_size_holds_every_letter() {
    for tex in [
        r"\frac{-b\pm\sqrt{b^2-4ac}}{2a}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\sqrt[3]{1 + \cfrac{1}{1 + \cfrac{1}{1 + x}}}",
    ] {
        let one = ok(tex);
        let extent = one.extent();
        for (sign, [x, y], _) in letters(&one) {
            let inside = (-0.01..=extent.width).contains(&x)
                && (0.0..=extent.height + extent.depth).contains(&y);
            assert!(inside, "{sign} of {tex} at {x}, {y} in {extent:?}");
        }
    }
}

/// The sign of a root over something tall reaches its foot.
#[test]
fn mth004_a_tall_root_is_as_high_as_what_is_in_it() {
    let one = ok(r"\sqrt{\begin{matrix} 1 \\ 2 \\ 3 \\ 4 \\ 5 \end{matrix}}");
    let foot = one.marks().iter().find_map(|m| match m {
        MathMark::Outline { steps, .. } => steps.iter().fold(None, |low: Option<f32>, s| {
            let y = match s {
                MathStep::Move(a) | MathStep::Line(a) => a[1],
                _ => 0.0,
            };
            Some(low.map_or(y, |l| l.max(y)))
        }),
        _ => None,
    });
    let foot = foot.unwrap();
    let last = letter(&one, '5').0[1];
    assert!(foot >= last - 0.1, "foot {foot}, last line {last}");
}

#[test]
fn mth014_a_mistake_has_a_kind_and_a_place() {
    use MathErrorKind::{
        Definition, DoubleScript, Empty, MissingArgument, MissingBrace, Syntax, UnknownCommand,
    };
    let cases: [(&str, MathErrorKind, Option<Range<usize>>); 12] = [
        ("", Empty, None),
        (" ", Empty, None),
        (r"\frac{1", MissingBrace, Some(5..6)),
        ("a}b", MissingBrace, Some(1..2)),
        ("\u{e4}}", MissingBrace, Some(2..3)),
        (r"\foo x", UnknownCommand, Some(0..4)),
        ("x^1^2", DoubleScript, Some(3..4)),
        (r"\frac{1}", MissingArgument, Some(8..8)),
        ("x^", MissingArgument, Some(1..2)),
        (r"\left( x", MissingBrace, Some(8..8)),
        ("1 & 2", Syntax, Some(2..3)),
        (r"\def\a{b}", Definition, Some(0..4)),
    ];
    for (tex, kind, at) in cases {
        let error = Formula::parse(tex, MathStyle::Text).unwrap_err();
        assert_eq!((error.kind(), error.at()), (kind, at), "{tex}");
    }
    let error = Formula::parse(r"1 + \foo", MathStyle::Text).unwrap_err();
    assert_eq!(error.command(), Some(r"\foo"));
    assert_eq!(error.to_string(), r"unknown command: \foo (at byte 4)");
}

#[test]
fn mth020_formulas_are_found_in_a_text_and_amounts_are_not() {
    let shown = |text: &str| -> Vec<String> {
        let show = |part: &MathPart| match part {
            MathPart::Words(words) => (*words).to_owned(),
            MathPart::Formula { tex, style, .. } => format!("<{tex}|{style:?}>"),
        };
        math_parts(text).iter().map(show).collect()
    };
    assert_eq!(shown("a $x$ b"), ["a ", "<x|Text>", " b"]);
    assert_eq!(shown(r"\(x\)\[y\]"), ["<x|Text>", "<y|Display>"]);
    assert_eq!(shown("$$x$$"), ["<x|Display>"]);
    for text in [
        "It costs $5 or $10.",
        "$ x$",
        "100$",
        "$x",
        "",
        "a $5 $6",
        "$$",
    ] {
        assert_eq!(shown(text).concat(), text);
    }
    assert_eq!(shown(r"\$x\$").concat(), "$x$");
}

/// Together the parts are the text, whatever stands in it.
#[test]
fn mth021_no_word_of_a_text_is_lost() {
    let signs = [
        "$", "$$", r"\(", r"\)", r"\[", r"\]", "x", " ", "5", "\u{df}", r"\\",
    ];
    let mut seed = 7_usize;
    for _ in 0..3_000 {
        let mut text = String::new();
        for _ in 0..12 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            text.push_str(signs[(seed >> 33) % signs.len()]);
        }
        let whole: String = (math_parts(&text).iter())
            .map(|part| match part {
                MathPart::Words(words) => *words,
                MathPart::Formula { source, .. } => *source,
            })
            .collect();
        assert_eq!(whole, text);
    }
}

#[test]
fn a_copy_is_the_same_formula() {
    let one = ok("x");
    assert_eq!(one, one.clone());
    assert_eq!(one, ok("x"));
    assert_ne!(one, ok("y"));
    assert_ne!(one, Formula::parse("x", MathStyle::Text).unwrap());
    // A letter from another font can take more room.
    let foreign = |width| {
        let measure = move |_| Some([width, 0.7, 0.0]);
        Formula::parse_among("x\u{416}y", MathStyle::Text, measure).unwrap()
    };
    assert_eq!(foreign(1.0), foreign(1.0));
    assert_ne!(foreign(1.0), foreign(2.0));
}
