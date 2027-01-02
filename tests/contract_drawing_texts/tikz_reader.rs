//! `tikz-reader@v1`: pictures written in TikZ.

use std::f32::consts::{E, FRAC_1_SQRT_2, PI, SQRT_2};

use rune_kit::Kit;
use rune_kit_extended::model::drawing::{
    Dash, Drawing, MOST_TIKZ_BYTES, MOST_TIKZ_ITEMS, Mark, Tikz,
};

use crate::common::*;
use crate::support;
use crate::window::{Host, contrast_in, open, pixels};

/// Ten points of TeX are 14 points of the drawing, and a centimeter has 28.45274 points of TeX.
const CM: f32 = 2.845_274 * 14.0;

/// The code is read, and nothing is left out.
#[track_caller]
fn whole(text: &str) -> Drawing {
    let picture = Tikz::parse(text).unwrap_or_else(|e| panic!("{e:?} in\n{text}"));
    assert!(
        picture.left_out().is_empty(),
        "{:?} in\n{text}",
        picture.left_out()
    );
    draw(&picture)
}

fn lines(drawing: &Drawing) -> Vec<Vec<[f32; 2]>> {
    let all = drawing.marks().iter();
    all.filter_map(|mark| match mark {
        Mark::Line { points, .. } => Some(points.clone()),
        _ => None,
    })
    .collect()
}

/// The last line from its beginning on, in centimeters to the right and up.
#[track_caller]
fn last_line(text: &str) -> Vec<[f32; 2]> {
    let all = lines(&whole(text));
    let line = all.last().unwrap_or_else(|| panic!("no line in\n{text}"));
    line.iter()
        .map(|[x, y]| [(x - line[0][0]) / CM, (line[0][1] - y) / CM])
        .collect()
}

/// Left, top, right and bottom of all that is drawn without its texts, in centimeters.
fn bounds(drawing: &Drawing) -> [f32; 4] {
    let mut all = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut add =
        |[x, y]: [f32; 2]| all = [all[0].min(x), all[1].min(y), all[2].max(x), all[3].max(y)];
    for mark in drawing.marks() {
        match mark {
            Mark::Line { points, .. } | Mark::Outline { points, .. } => {
                points.iter().for_each(|p| add(*p))
            }
            Mark::Region { rings, .. } => rings.iter().flatten().for_each(|p| add(*p)),
            Mark::Box {
                rect: [x, y, w, h], ..
            } => {
                add([*x, *y]);
                add([x + w, y + h]);
            }
            _ => {}
        }
    }
    all.map(|n| n / CM)
}

#[track_caller]
fn assert_size(text: &str, [width, height]: [f32; 2]) {
    let [left, top, right, bottom] = bounds(&whole(text));
    let same = (right - left - width).abs() < 0.04 && (bottom - top - height).abs() < 0.04;
    assert!(
        same,
        "{} x {}, not {width} x {height}:\n{text}",
        right - left,
        bottom - top
    );
}

#[track_caller]
fn assert_ends(text: &str, [x, y]: [f32; 2]) {
    let end = *last_line(text).last().unwrap();
    assert!(
        (end[0] - x).abs() < 0.03 && (end[1] - y).abs() < 0.03,
        "{end:?}, not {x}, {y}:\n{text}"
    );
}

/// The same mark, apart from what calculating makes of its numbers.
fn is_alike(one: &Mark, other: &Mark) -> bool {
    fn close(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(a, b)| near(a[0], b[0]) && near(a[1], b[1]))
    }
    match (one, other) {
        (
            Mark::Line {
                points: a,
                stroke: x,
            },
            Mark::Line {
                points: b,
                stroke: y,
            },
        ) => x == y && close(a, b),
        (
            Mark::Outline {
                points: a,
                paint: x,
            },
            Mark::Outline {
                points: b,
                paint: y,
            },
        ) => x == y && close(a, b),
        (Mark::Region { rings: a, paint: x }, Mark::Region { rings: b, paint: y }) => {
            x == y && a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b))
        }
        _ => one == other,
    }
}

/// Both codes give the same drawing.
#[track_caller]
fn assert_means(one: &str, other: &str) {
    let (a, b) = (whole(one), whole(other));
    assert!(!a.marks().is_empty());
    let same = a.marks().len() == b.marks().len()
        && a.marks().iter().zip(b.marks()).all(|(a, b)| is_alike(a, b));
    assert!(
        same,
        "\n{one}\nis not\n{other}\n{:#?}\n{:#?}",
        a.marks(),
        b.marks()
    );
}

#[track_caller]
fn assert_differs(one: &str, other: &str) {
    assert_ne!(
        whole(one).marks(),
        whole(other).marks(),
        "\n{one}\nis\n{other}"
    );
}

fn names(drawing: &Drawing) -> Vec<&str> {
    drawing
        .parts()
        .iter()
        .map(|part| part.name.as_str())
        .collect()
}

// --- Reading ---

/// `TKZ-001`, TJ1.1: a picture, its paths alone and a whole document are read, of which the first picture is drawn.
#[test]
fn tkz001_pictures_paths_and_documents_are_read() {
    let paths = "\\node[draw, mine] (a) at (0,0) {A};\n\\draw[thick] (a) -- (2,1);";
    let plain = paths.replace("mine", "minimum size=2cm, fill=red");
    let picture = format!("\\begin{{tikzpicture}}\n{plain}\n\\end{{tikzpicture}}");
    assert_means(&plain, &picture);
    let styles = "\\tikzset{mine/.style={minimum size=\\size, fill=our}}";
    let document = format!(
        "\\documentclass{{article}}\n\\usepackage{{tikz}}\n\\newcommand{{\\size}}{{2cm}}\n\\colorlet{{our}}{{red}}\n{styles}\n\
         \\begin{{document}}\nSome words.\n\\begin{{figure}}\n\\begin{{center}}\n\\begin{{tikzpicture}}\n{paths}\n\\end{{tikzpicture}}\n\
         \\end{{center}}\n\\end{{figure}}\n\\begin{{tikzpicture}}\n\\node {{Second}};\n\\end{{tikzpicture}}\n\\end{{document}}"
    );
    let drawing = draw(&read::<Tikz>(&document));
    assert_eq!(drawing.marks(), whole(&plain).marks());
    assert!(!names(&drawing).contains(&"Second"));
    assert_eq!(read::<Tikz>(&document).text(), document);
    assert_means("\\tikz \\draw (0,0) -- (1,1);", "\\draw (0,0) -- (1,1);");
    assert_means(
        "\\tikz[thick] { \\draw (0,0) -- (1,1); }",
        "\\draw[thick] (0,0) -- (1,1);",
    );
    assert_means(
        "\\draw (0,0) -- % a remark;\n (1,1);",
        "\\draw (0,0) -- (1,1);",
    );
}

/// `TKZ-002`, `[known] places`: units, angles, steps, names and calculated places.
#[test]
fn tkz002_places_mean_what_the_manual_says() {
    for (place, end) in [
        ("(2,1)", [2.0, 1.0]),
        ("(1cm,5mm)", [1.0, 0.5]),
        ("(28.45274pt,1in)", [1.0, 2.54]),
        ("(72bp,0)", [2.54, 0.0]),
        ("(30:2)", [1.732, 1.0]),
        ("(-90:15mm)", [0.0, -1.5]),
        ("(1,1) -- ++(1,2)", [2.0, 3.0]),
        ("+(1,1) -- +(2,0)", [2.0, 0.0]),
        ("++(1,1) -- +(5,5) -- ++(1,0)", [2.0, 1.0]),
        ("({1+1},{2*0.5})", [2.0, 1.0]),
        ("(1,2 |- 3,4)", [1.0, 4.0]),
    ] {
        assert_ends(&format!("\\draw (0,0) -- {place};"), end);
    }
    // A = (1, 2) and B = (3, 5). The foot of (0, 0) on AB is A - 8/13 (2, 3).
    for (place, end) in [
        ("(A)", [1.0, 2.0]),
        ("(A |- B)", [1.0, 5.0]),
        ("(A -| B)", [3.0, 2.0]),
        ("($(A)+(B)$)", [4.0, 7.0]),
        ("($(B)-(A)$)", [2.0, 3.0]),
        ("($2*(A)+(0,1)$)", [2.0, 5.0]),
        ("($(A)!0.5!(B)$)", [2.0, 3.5]),
        ("($(A)!1cm!(B)$)", [1.5547, 2.832]),
        ("($(A)!0.5!90:(B)$)", [-0.5, 3.0]),
        ("($(A)!(0,0)!(B)$)", [-0.2308, 0.1538]),
    ] {
        assert_ends(
            &format!(
                "\\coordinate (A) at (1,2); \\coordinate (B) at (3,5); \\draw (0,0) -- {place};"
            ),
            end,
        );
    }
    let box_node = "\\node[draw, minimum width=2cm, minimum height=1cm] (n) at (3,0) {};";
    for (anchor, end) in [
        ("east", [4.0, 0.0]),
        ("west", [2.0, 0.0]),
        ("north", [3.0, 0.5]),
        ("south", [3.0, -0.5]),
        ("north west", [2.0, 0.5]),
        ("south east", [4.0, -0.5]),
        ("center", [3.0, 0.0]),
        ("0", [4.0, 0.0]),
    ] {
        assert_ends(&format!("{box_node} \\draw (0,0) -- (n.{anchor});"), end);
    }
    let circle = "\\node[draw, circle, minimum size=2cm] (c) at (3,0) {};";
    assert_ends(
        &format!("{circle} \\draw (0,0) -- (c.45);"),
        [3.0 + FRAC_1_SQRT_2, FRAC_1_SQRT_2],
    );
}

/// `TKZ-002`, `[known] paths`: the parts of a path.
#[test]
fn tkz002_paths_mean_what_the_manual_says() {
    let passes = |text: &str, all: &[[f32; 2]]| {
        let line = last_line(text);
        let mut rest = line.iter();
        for [x, y] in all {
            assert!(
                rest.any(|p| (p[0] - x).abs() < 0.03 && (p[1] - y).abs() < 0.03),
                "{x}, {y} in {line:?}:\n{text}"
            );
        }
    };
    passes("\\draw (0,0) -| (2,1);", &[[2.0, 0.0], [2.0, 1.0]]);
    passes("\\draw (0,0) |- (2,1);", &[[0.0, 1.0], [2.0, 1.0]]);
    passes("\\draw (0,0) to (1,1) -- (2,0);", &[[1.0, 1.0], [2.0, 0.0]]);
    passes(
        "\\draw (0,0) .. controls (0,1) and (2,1) .. (2,0);",
        &[[2.0, 0.0]],
    );
    passes(
        "\\draw plot coordinates {(0,0) (1,2) (2,0)};",
        &[[1.0, 2.0], [2.0, 0.0]],
    );
    passes(
        "\\draw plot[smooth] coordinates {(0,0) (1,2) (2,0)};",
        &[[1.0, 2.0], [2.0, 0.0]],
    );
    assert_ends("\\draw (0,0) arc (0:90:1);", [-1.0, 1.0]);
    assert_ends(
        "\\draw (0,0) arc[start angle=180, end angle=0, radius=1cm];",
        [2.0, 0.0],
    );
    assert_ends("\\draw (0,0) edge (2,1);", [2.0, 1.0]);
    assert_ends("\\draw[domain=0:2] plot (\\x,{\\x*\\x});", [2.0, 4.0]);
    assert_ends(
        "\\draw[domain=-2:2, samples=9, variable=\\t] plot (\\t,{\\t^2});",
        [4.0, 0.0],
    );
    assert_ends(
        "\\draw (0,0) -- (1,0) node[above] {a} -- (1,1) coordinate (e); \\draw (0,0) -- (e);",
        [1.0, 1.0],
    );

    assert_size("\\draw (0,0) rectangle (2,1);", [2.0, 1.0]);
    assert_size("\\draw (0,0) circle (1);", [2.0, 2.0]);
    assert_size("\\draw (0,0) circle (5mm);", [1.0, 1.0]);
    assert_size("\\draw (0,0) circle[radius=1.5];", [3.0, 3.0]);
    assert_size("\\draw (0,0) ellipse (2 and 1);", [4.0, 2.0]);
    assert_size(
        "\\draw (0,0) ellipse[x radius=1, y radius=5mm];",
        [2.0, 1.0],
    );
    assert_size("\\draw (0,0) -- (2,0) -- (2,1) -- cycle;", [2.0, 1.0]);
    // The highest place is ¾ of that of the two controls.
    assert_size(
        "\\draw (0,0) .. controls (0,1) and (2,1) .. (2,0);",
        [2.0, 0.75],
    );
    assert_size("\\draw (0,0) .. controls (1,1) .. (2,0);", [2.0, 0.75]);

    let grid = whole("\\draw (0,0) grid (2,1);");
    assert_size("\\draw (0,0) grid (2,1);", [2.0, 1.0]);
    let pieces: usize = lines(&grid).iter().map(|line| line.len() - 1).sum();
    assert!(pieces >= 5, "three lines down and two across: {pieces}");
    assert_differs(
        "\\draw (0,0) grid (2,1);",
        "\\draw[step=5mm] (0,0) grid (2,1);",
    );
    assert_differs(
        "\\draw (0,0) -- (2,0) -- (2,1) -- cycle;",
        "\\draw (0,0) -- (2,0) -- (2,1);",
    );
    assert_means(
        "\\draw (0,0) rectangle (2,1) (3,0) -- (4,0);",
        "\\draw (0,0) rectangle (2,1); \\draw (3,0) -- (4,0);",
    );
}

/// `TKZ-002`, `[known] commands`: what fills, hides and names.
#[test]
fn tkz002_commands_mean_what_the_manual_says() {
    assert_means("\\path[draw] (0,0) -- (1,1);", "\\draw (0,0) -- (1,1);");
    assert_means(
        "\\path[fill=red] (0,0) circle (1);",
        "\\fill[red] (0,0) circle (1);",
    );
    assert_means(
        "\\filldraw[fill=red, draw=blue] (0,0) circle (1);",
        "\\path[fill=red, draw=blue] (0,0) circle (1);",
    );
    assert_means(
        "\\shade[left color=red] (0,0) circle (1);",
        "\\fill[red] (0,0) circle (1);",
    );
    assert_differs(
        "\\shadedraw[left color=red] (0,0) circle (1);",
        "\\shade[left color=red] (0,0) circle (1);",
    );
    assert_differs("\\fill (0,0) circle (1);", "\\draw (0,0) circle (1);");
    whole("\\pattern[pattern=north east lines] (0,0) rectangle (1,1);");
    // What is only a way is not drawn, and counts for what follows.
    assert_means(
        "\\path (0,0) -- (1,1) coordinate (a); \\draw (0,0) -- (a);",
        "\\draw (0,0) -- (1,1);",
    );
    assert_means(
        "\\coordinate (a) at (1,1); \\draw (0,0) -- (a);",
        "\\draw (0,0) -- (1,1);",
    );
    assert_means(
        "\\useasboundingbox (-9,-9) rectangle (9,9); \\draw (0,0) -- (1,1);",
        "\\draw (0,0) -- (1,1);",
    );
    assert_means("\\path (1,1) node[draw] {A};", "\\node[draw] at (1,1) {A};");

    let line = "\\draw (0,0) -- (2,1);";
    for before in [
        "\\def\\r{2}",
        "\\gdef\\r{2}",
        "\\edef\\r{2}",
        "\\xdef\\r{2}",
        "\\newcommand{\\r}{2}",
        "\\newcommand\\r{2}",
        "\\providecommand{\\r}{2}",
        "\\newcommand{\\r}{9} \\renewcommand{\\r}{2}",
        "\\pgfmathsetmacro{\\r}{1+1}",
        "\\pgfmathsetmacro\\r{4/2}",
        "\\pgfmathtruncatemacro{\\r}{2.7}",
        "\\pgfmathsetlengthmacro{\\r}{1cm+10mm}",
    ] {
        assert_means(&format!("{before} \\draw (0,0) -- (\\r,1);"), line);
    }
    let red = "\\fill[red!40] (0,0) circle (1);";
    assert_means(
        "\\colorlet{mine}{red!40} \\fill[mine] (0,0) circle (1);",
        red,
    );
    assert_means(
        "\\tikzstyle{mine}=[fill=red!40] \\path[mine] (0,0) circle (1);",
        red,
    );
    assert_means(
        "\\definecolor{mine}{RGB}{255,0,0} \\fill[mine] (0,0) circle (1);",
        "\\fill[red] (0,0) circle (1);",
    );
}

/// `TKZ-002`, `[known] loops`.
#[test]
fn tkz002_loops_mean_what_the_manual_says() {
    let named = |text: &str| {
        names(&whole(text))
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        named("\\foreach \\x in {1,3,4} \\node at (\\x,0) {N\\x};"),
        ["N1", "N3", "N4"]
    );
    assert_eq!(
        named("\\foreach \\x in {1,...,5} { \\node at (\\x,0) {N\\x}; }"),
        ["N1", "N2", "N3", "N4", "N5"]
    );
    assert_eq!(
        named("\\foreach \\x in {0,2,...,6} \\node at (\\x,0) {N\\x};"),
        ["N0", "N2", "N4", "N6"]
    );
    // The last value is not lost by rounding.
    assert_eq!(
        named("\\foreach \\x in {0,0.1,...,1} \\node at (\\x,0) {N};").len(),
        11
    );
    assert_eq!(
        named("\\foreach \\x in {a,...,d} \\node {N\\x};"),
        ["Na", "Nb", "Nc", "Nd"]
    );
    assert_eq!(
        named("\\foreach \\x/\\w in {1/one,2/two} \\node at (\\x,0) {\\w};"),
        ["one", "two"]
    );
    assert_eq!(
        named("\\foreach \\w [count=\\i] in {a,b} \\node at (\\i,0) {\\w\\i};"),
        ["a1", "b2"]
    );
    assert_eq!(
        named("\\foreach \\x [evaluate=\\x as \\y using int(\\x*\\x)] in {2,3} \\node {N\\y};"),
        ["N4", "N9"]
    );
    assert_eq!(
        named("\\foreach \\x in {1,2} \\foreach \\y in {1,2} \\node at (\\x,\\y) {\\x-\\y};"),
        ["1-1", "1-2", "2-1", "2-2"]
    );
}

/// `TKZ-002`, `[known] functions`.
#[test]
fn tkz002_calculations_give_what_the_manual_says() {
    for (words, value) in [
        ("1+2*3-4/2", 5.0),
        ("(1+2)*3", 9.0),
        ("2^3", 8.0),
        ("-2^2+5", 1.0),
        ("pi", PI),
        ("e", E),
        ("sin(30)", 0.5),
        ("cos(60)", 0.5),
        ("tan(45)", 1.0),
        ("asin(1)", 90.0),
        ("acos(0)", 90.0),
        ("atan(1)", 45.0),
        ("atan2(1,-1)", 135.0),
        ("sinh(1)", 1.1752),
        ("cosh(1)", 1.5431),
        ("tanh(1)", 0.7616),
        ("sqrt(16)", 4.0),
        ("exp(1)", E),
        ("ln(e)", 1.0),
        ("log10(1000)", 3.0),
        ("log2(8)", 3.0),
        ("pow(2,3)", 8.0),
        ("abs(-2)", 2.0),
        ("sign(-3)", -1.0),
        ("int(2.7)", 2.0),
        ("round(2.6)", 3.0),
        ("floor(-1.5)", -2.0),
        ("ceil(1.2)", 2.0),
        ("mod(-5,3)", -2.0),
        ("Mod(-5,3)", 1.0),
        ("div(7,2)", 3.0),
        ("max(1,5)", 5.0),
        ("min(3,-1)", -1.0),
        ("veclen(3,4)", 5.0),
        ("deg(pi)", 180.0),
        ("rad(180)", PI),
    ] {
        // One centimeter further right, so that the line always has a length.
        let text = format!("\\draw (0,0) -- ({{100+({words})}},0);");
        let end = *last_line(&text).last().unwrap();
        assert!(
            (end[0] - 100.0 - value).abs() < 0.03,
            "{words} is {}, not {value}",
            end[0] - 100.0
        );
    }
    // In a plot the value of the variable counts as in brackets.
    assert_ends("\\draw[domain=-1:2] plot (\\x,{\\x^2});", [3.0, 3.0]);
}

/// `TKZ-002`, `[known] options_line` and `options_way`.
#[test]
fn tkz002_options_of_lines_mean_what_the_manual_says() {
    let line = |options: &str| format!("\\draw[{options}] (0,0) -- (3,0);");
    for (one, other) in [
        ("->", ""),
        ("->", "<-"),
        ("<->", "->"),
        ("-Stealth", ""),
        ("-{Circle}", "->"),
        ("-|", ""),
        ("ultra thick", "thin"),
        ("line width=3pt", "thin"),
        ("dashed", ""),
        ("dotted", "dashed"),
        ("double", ""),
        ("red", "blue"),
        ("help lines", ""),
        ("shorten >=5mm", ""),
    ] {
        assert_differs(&line(one), &line(other));
    }
    for (one, other) in [
        ("->", "-latex"),
        ("->", "-{Stealth}"),
        ("-{Latex[length=3mm]}", "-stealth"),
        ("dashed", "densely dashed"),
        ("dotted", "loosely dotted"),
        ("color=red", "red"),
        ("draw=red", "red"),
    ] {
        assert_means(&line(one), &line(other));
    }
    assert_ends(
        "\\draw[shorten <=5mm, shorten >=5mm] (0,0) -- (3,0);",
        [2.0, 0.0],
    );
    assert_means(
        "\\draw[opacity=0] (5,5) -- (9,9); \\draw (0,0) -- (1,1);",
        "\\draw (0,0) -- (1,1);",
    );
    assert_differs(
        "\\fill[red, fill opacity=0.2] (0,0) circle (1);",
        "\\fill[red] (0,0) circle (1);",
    );
    let corner = "(0,0) -- (1,0) -- (1,1)";
    assert_differs(
        &format!("\\draw[rounded corners] {corner};"),
        &format!("\\draw {corner};"),
    );
    let rings = "(0,0) circle (2) (0,0) circle (1)";
    assert_differs(
        &format!("\\fill[even odd rule] {rings};"),
        &format!("\\fill {rings};"),
    );
    let strokes = whole(
        "\\draw[dashed] (0,0) -- (1,0); \\draw[dotted] (0,1) -- (1,1); \\draw (0,2) -- (1,2);",
    );
    let dashes: Vec<Dash> = strokes
        .marks()
        .iter()
        .filter_map(|m| match m {
            Mark::Line { stroke, .. } => Some(stroke.dash),
            _ => None,
        })
        .collect();
    assert_eq!(dashes, [Dash::Dashed, Dash::Dotted, Dash::Solid]);

    // The controls of a bend lie 0.3915 of the distance away, and the curve goes ¾ of their height up.
    let height = 0.75 * 0.3915 * 4.0 * 0.5;
    let highest = |text: &str| {
        last_line(text)
            .iter()
            .fold(0.0_f32, |y, p| if p[1].abs() > y.abs() { p[1] } else { y })
    };
    for (options, want) in [
        ("bend left", height),
        ("bend right", -height),
        ("bend left=30", height),
        ("out=30, in=150", height),
        ("out=-30, in=210", -height),
        ("bend left, looseness=2", 2.0 * height),
    ] {
        let up = highest(&format!("\\draw (0,0) to[{options}] (4,0);"));
        assert!((up - want).abs() < 0.05, "{options}: {up}, not {want}");
    }
    // A loop leaves the node and comes back to it, on the side that it names.
    for (side, [x, y]) in [
        ("above", [0.0, 1.0]),
        ("below", [0.0, -1.0]),
        ("left", [-1.0, 0.0]),
        ("right", [1.0, 0.0]),
    ] {
        let text = format!(
            "\\node[draw, circle, minimum size=1cm] (a) {{}}; \\path (a) edge[loop {side}] (a);"
        );
        let text = text.replace("\\path", "\\draw");
        let furthest = last_line(&text)
            .iter()
            .map(|p| p[0] * x + p[1] * y)
            .fold(0.0, f32::max);
        assert!(furthest > 0.2, "{side}");
    }
}

/// `TKZ-002`, `[known] options_way`: where the words on a line stand.
#[test]
fn tkz002_words_stand_at_a_line() {
    let at = |text: &str| {
        let drawing = whole(text);
        let way = lines(&drawing).remove(0);
        let [x, y] = middle(&drawing, "W");
        [(x - way[0][0]) / CM, (way[0][1] - y) / CM]
    };
    for (options, share) in [
        ("midway", 0.5),
        ("pos=0.25", 0.25),
        ("near start", 0.25),
        ("near end", 0.75),
        ("very near start", 0.125),
        ("very near end", 0.875),
        ("at end", 1.0),
    ] {
        let [x, y] = at(&format!("\\draw (0,0) -- (8,0) node[{options}] {{W}};"));
        assert!(
            (x - 8.0 * share).abs() < 0.05 && y.abs() < 0.1,
            "{options}: {x}, {y}"
        );
        assert!(
            at(&format!(
                "\\draw (0,0) -- (8,0) node[{options}, above] {{W}};"
            ))[1]
                > 0.1,
            "{options}"
        );
    }
    // To the left of a way to the right is above it.
    assert!(at("\\draw (0,0) to node[auto] {W} (8,0);")[1] > 0.1);
    assert!(at("\\draw (0,0) to node[auto, swap] {W} (8,0);")[1] < -0.1);
    assert!(at("\\draw (0,0) to[\"W\"] (8,0);")[1] > 0.1);
    assert!(at("\\draw (0,0) to[\"W\"'] (8,0);")[1] < -0.1);
    assert!(
        at("\\node (a) at (0,0) {A}; \\node (b) at (8,0) {B}; \\draw (a) edge[\"W\" below] (b);")
            [1]
            < -0.1
    );
}

/// `TKZ-002`, `[known] options_node`: the sizes, shapes and places of nodes.
#[test]
fn tkz002_options_of_nodes_mean_what_the_manual_says() {
    for (options, size) in [
        ("minimum size=2cm", [2.0, 2.0]),
        ("minimum width=3cm, minimum height=1cm", [3.0, 1.0]),
        (
            "rounded rectangle, minimum width=3cm, minimum height=1cm",
            [3.0, 1.0],
        ),
        ("circle, minimum size=2cm", [2.0, 2.0]),
        ("ellipse, minimum width=3cm, minimum height=2cm", [3.0, 2.0]),
        ("diamond, minimum size=3cm", [3.0, 3.0]),
        ("minimum size=1cm, scale=2", [2.0, 2.0]),
    ] {
        assert_size(&format!("\\node[draw, {options}] {{}};"), size);
    }
    assert_size(
        "\\begin{tikzpicture}[scale=2] \\node[draw, minimum size=1cm] {}; \\end{tikzpicture}",
        [1.0, 1.0],
    );
    assert_size(
        "\\begin{tikzpicture}[scale=2, transform shape] \\node[draw, minimum size=1cm] {}; \\end{tikzpicture}",
        [2.0, 2.0],
    );
    let width = |options: &str| {
        let [left, top, right, bottom] =
            bounds(&whole(&format!("\\node[draw, {options}] {{Word}};")));
        [right - left, bottom - top]
    };
    let (none, wide) = (width("inner sep=0pt"), width("inner sep=1cm"));
    assert!(
        (wide[0] - none[0] - 2.0).abs() < 0.04 && (wide[1] - none[1] - 2.0).abs() < 0.04,
        "{none:?} {wide:?}"
    );
    assert!((width("inner sep=0pt, text width=4cm")[0] - 4.0).abs() < 0.04);
    let many = whole("\\node[text width=2cm] {one two three four five six seven};");
    assert!(texts(&many).len() > 1, "the text has lines");
    let broken = whole("\\node[align=center] {first\\\\second};");
    assert_eq!(texts(&broken), ["first", "second"]);

    let from_a = |options: &str| {
        let drawing = whole(&format!(
            "\\node[draw, minimum size=1cm] (a) at (0,0) {{A}}; \\node[draw, minimum size=1cm, {options}] (b) {{B}};"
        ));
        let (a, b) = (middle(&drawing, "A"), middle(&drawing, "B"));
        [(b[0] - a[0]) / CM, (a[1] - b[1]) / CM]
    };
    for (options, want) in [
        ("at={(3,1)}", [3.0, 1.0]),
        ("node distance=2cm, right=of a", [3.0, 0.0]),
        ("right=1cm of a", [2.0, 0.0]),
        ("above=5mm of a", [0.0, 1.5]),
        ("node distance=1cm, below=of a", [0.0, -2.0]),
        ("node distance=2cm, on grid, left=of a", [-2.0, 0.0]),
        ("on grid, below right=1cm and 2cm of a", [2.0, -1.0]),
        ("at={(0,3)}, anchor=west", [0.5, 3.0]),
        ("at={(0,3)}, above", [0.0, 3.5]),
        ("at={(0,3)}, below=1cm", [0.0, 1.5]),
        ("at={(0,3)}, anchor=north east", [-0.5, 2.5]),
    ] {
        let at = from_a(options);
        assert!(
            (at[0] - want[0]).abs() < 0.06 && (at[1] - want[1]).abs() < 0.06,
            "{options}: {at:?}, not {want:?}"
        );
    }
}

/// `TKZ-002`, `[known] options_node`: labels, states, places and texts.
#[test]
fn tkz002_labels_states_and_texts_are_drawn() {
    let label = |text: &str| {
        let drawing = whole(text);
        let words = texts(&drawing);
        assert!(words.contains(&"L"), "{words:?} in\n{text}");
        drawing
    };
    let way = |drawing: &Drawing| {
        let center = |words: &str| {
            let found = drawing.marks().iter().find_map(|mark| match mark {
                Mark::Text { words: w, rect, .. } if w == words => Some(*rect),
                _ => None,
            });
            let [x, y, w, h] = found.unwrap();
            [x + w / 2.0, y + h / 2.0]
        };
        let (label, node) = (center("L"), center("A"));
        [label[0] - node[0], label[1] - node[1]]
    };
    let above = way(&label("\\node[draw, label=above:L] {A};"));
    assert!(above[0].abs() < 1.0 && above[1] < -10.0, "{above:?}");
    let right = way(&label("\\node[draw, label={[red]right:L}] {A};"));
    assert!(right[0] > 10.0 && right[1].abs() < 1.0, "{right:?}");
    label("\\coordinate[label=below:L] (c) at (1,1); \\draw (0,0) -- (c);");
    let automaton = |options: &str| {
        format!(
            "\\node[state, {options}] (q) {{q}}; \\node[state] (r) at (3,0) {{r}}; \\draw[->] (q) -- (r);"
        )
    };
    assert_differs(&automaton("accepting"), &automaton(""));
    let start = whole(&automaton("initial"));
    assert!(texts(&start).contains(&"start"), "{:?}", texts(&start));
    assert!(texts(&whole(&automaton("initial, initial text=go"))).contains(&"go"));
    assert_differs(&automaton("initial above"), &automaton("initial"));
    assert_means(
        &automaton("initial, initial where=above"),
        &automaton("initial above"),
    );
    assert_differs("\\node[place] {};", "\\node[transition] {};");
    for (one, other) in [
        ("\\bfseries A", "A"),
        ("\\texttt{A}", "A"),
        ("\\large A", "\\tiny A"),
    ] {
        assert_differs(
            &format!("\\node {{{one}}};"),
            &format!("\\node {{{other}}};"),
        );
    }
    assert_means("\\node[font=\\bfseries] {A};", "\\node {\\textbf{A}};");
    assert_differs("\\node[draw, fill=red] {A};", "\\node[draw] {A};");
}

/// `TKZ-002`, `[known] options_all` and `environments`: styles, changed axes and scopes.
#[test]
fn tkz002_options_of_everything_mean_what_the_manual_says() {
    let plain = "\\draw[thick, red] (0,0) -- (1,1);";
    for text in [
        "\\tikzset{a/.style={thick, red}} \\draw[a] (0,0) -- (1,1);",
        "\\tikzset{a/.style=thick, a/.append style=red} \\draw[a] (0,0) -- (1,1);",
        "\\begin{tikzpicture}[a/.style={thick, red}] \\draw[a] (0,0) -- (1,1); \\end{tikzpicture}",
        "\\begin{tikzpicture}[thick, red] \\draw (0,0) -- (1,1); \\end{tikzpicture}",
        "\\begin{tikzpicture}[every path/.style={thick, red}] \\draw (0,0) -- (1,1); \\end{tikzpicture}",
        "\\tikzset{every picture/.style={thick, red}} \\begin{tikzpicture} \\draw (0,0) -- (1,1); \\end{tikzpicture}",
        "\\begin{scope}[thick, red] \\draw (0,0) -- (1,1); \\end{scope}",
        "\\tikzset{every scope/.style={thick, red}} \\begin{scope} \\draw (0,0) -- (1,1); \\end{scope}",
    ] {
        assert_means(text, plain);
    }
    let node = "\\node[draw, circle] {A};";
    assert_means(
        "\\begin{tikzpicture}[every node/.style={draw, circle}] \\node {A}; \\end{tikzpicture}",
        node,
    );
    let edge = "\\node (a) at (0,0) {A}; \\node (b) at (3,0) {B}; \\draw (a) edge[thick] (b);";
    assert_means(
        &format!(
            "\\tikzset{{every edge/.append style=thick}} {}",
            edge.replace("[thick]", "")
        ),
        edge,
    );

    let within = |options: &str| {
        format!("\\begin{{scope}}[{options}] \\draw (0,0) -- (1,2); \\end{{scope}}")
    };
    for (options, end) in [
        ("scale=2", [2.0, 4.0]),
        ("rotate=90", [-2.0, 1.0]),
        ("x=2cm", [2.0, 2.0]),
        ("y=5mm", [1.0, 1.0]),
        ("shift={(5,5)}", [1.0, 2.0]),
    ] {
        assert_ends(&within(options), end);
    }
    let moved = "\\draw (0,0) -- (1,0); \\draw[shift={(0,2)}] (0,0) -- (1,0); \\draw[shift={(1cm,-10mm)}] (0,0) -- (1,0);";
    assert_means(
        moved,
        "\\draw (0,0) -- (1,0); \\draw (0,2) -- (1,2); \\draw (1,-1) -- (2,-1);",
    );
    // The layer behind is drawn first.
    let layer = "\\begin{pgfonlayer}{background} \\fill[red] (0,0) circle (1); \\end{pgfonlayer}";
    assert_means(
        &format!("\\begin{{tikzpicture}} \\draw (0,0) -- (1,1); {layer} \\end{{tikzpicture}}"),
        "\\fill[red] (0,0) circle (1); \\draw (0,0) -- (1,1);",
    );
    assert_means(
        "\\fill[top color=red, bottom color=blue] (0,0) circle (1);",
        "\\fill[red] (0,0) circle (1);",
    );
}

/// `TKZ-003`, `[left_out]`, TJ1.2: what is not known is named with its place, and the rest is drawn.
#[test]
fn tkz003_what_is_left_out_is_named() {
    let rest = "\\draw (0,0) -- (1,1);";
    for (text, word) in [
        ("\\node {A} child {node {B}};", "child"),
        ("\\matrix { \\node {A}; & \\node {B}; \\\\ };", "\\matrix"),
        ("\\clip (0,0) circle (1);", "\\clip"),
        ("\\draw[decorate] (0,0) -- (1,0);", "decorate"),
        ("\\pic at (0,0) {angle};", "\\pic"),
        ("\\path let \\p1=(1,1) in (0,0) -- (\\x1,\\y1);", "let"),
        ("\\draw (0,0) parabola (1,1);", "parabola"),
        ("\\draw (0,0) sin (1,1);", "sin"),
        (
            "\\draw (0,0) \\foreach \\x in {1,2} { -- (\\x,0) };",
            "\\foreach",
        ),
        (
            "\\draw (0,0) -- ({ifthenelse(1>0,1,2)},0);",
            "ifthenelse(1>0,1,2)",
        ),
        ("\\draw (0,0,0) -- (1,1,1);", "0,0,0"),
        ("\\draw (0,0) -- (1,0) node[sloped] {A};", "sloped"),
        ("\\node[rotate=30] {A};", "rotate"),
        ("\\node[draw, star] {A};", "star"),
        ("\\node[pin=above:P] {A};", "pin"),
        ("\\node[fit=(a)] {A};", "fit"),
        ("\\graph { a -> b };", "\\graph"),
        ("\\draw[wobbly=3] (0,0) -- (1,0);", "wobbly"),
        ("\\flourish (0,0);", "\\flourish"),
        ("\\begin{axis} \\addplot {x}; \\end{axis}", "axis"),
    ] {
        let text = format!("{rest}\n{text}");
        let picture = read::<Tikz>(&text);
        // An environment may be named where it begins or where it ends.
        let start = rest.len() + text[rest.len()..].find(word).unwrap();
        let end = text.rfind(word).unwrap() + word.len();
        let named = picture
            .left_out()
            .iter()
            .find(|l| l.at.start <= end && l.at.end >= start);
        let named = named.unwrap_or_else(|| panic!("{word} in {:?}", picture.left_out()));
        assert!(!named.words.trim().is_empty());
        let way = lines(&draw(&picture)).into_iter().next().unwrap();
        assert!(
            near(way[1][0] - way[0][0], CM) && near(way[0][1] - way[1][1], CM),
            "{way:?} in\n{text}"
        );
    }
    // An unknown option costs the option, not the line.
    let picture = read::<Tikz>("\\draw[wobbly, thick] (0,0) -- (2,1);");
    assert_eq!(picture.left_out().len(), 1);
    assert_eq!(
        draw(&picture).marks(),
        whole("\\draw[thick] (0,0) -- (2,1);").marks()
    );
}

/// `TKZ-003`, `[left_out] most`: of more than 100 such places the first 100 are named.
#[test]
fn tkz003_the_first_hundred_are_named() {
    let text = |count: usize| {
        let all: String = (0..count)
            .map(|at| format!("\\draw[odd{at}] (0,0) -- (1,1);\n"))
            .collect();
        read::<Tikz>(&all)
    };
    assert_eq!(text(100).left_out().len(), 100);
    let many = text(130);
    assert_eq!(many.left_out(), text(100).left_out());
    assert_eq!(lines(&draw(&many)).len(), 130);
}

/// `TKZ-004`, TJ1.3: what stays open, has no end or leaves nothing is refused with its place.
#[test]
fn tkz004_what_stays_open_is_refused() {
    for (text, wrong) in [
        ("\\draw (0,0) -- (1,1;", "(1,1"),
        ("\\node {A;", "{A"),
        ("\\draw[thick (0,0) -- (1,1);", "[thick"),
        (
            "\\begin{tikzpicture} \\draw (0,0) -- (1,1);",
            "\\begin{tikzpicture}",
        ),
        (
            "\\begin{tikzpicture} \\begin{scope} \\draw (0,0) -- (1,1); \\end{tikzpicture}",
            "\\begin{scope}",
        ),
    ] {
        assert!(read_error(text).1, "{text}");
        let (error, _) = read_error(text);
        let start = text.find(wrong).unwrap();
        assert!(error.end >= start, "{error:?} is before {wrong} in\n{text}");
    }
    for text in [
        "\\draw (0,0) -- (1,1)",
        "\\draw (0,0) -- (1,1)\n\\draw (1,0) -- (0,1)",
        "",
        "  % nothing",
        "\\begin{tikzpicture}\\end{tikzpicture}",
        "\\path (0,0) -- (1,1);",
        "\\unknown;",
    ] {
        assert!(read_error(text).1, "{text}");
    }
}

fn read_error(text: &str) -> (std::ops::Range<usize>, bool) {
    let error = Tikz::parse(text).expect_err(text);
    assert!(text.get(error.at.clone()).is_some(), "{error:?}");
    (error.at, !error.words.trim().is_empty())
}

/// `TKZ-005`, `Reliability`: 0 texts stop the application.
#[test]
fn tkz005_no_text_stops_the_program() {
    assert_survives::<Tikz>(
        "\\def\\r{2}\\tikzset{a/.style={->, red!20}}\\foreach \\x in {1,...,3}{\\draw[a] (\\x,0) to[bend left] ($(1,1)!0.5!(\\r,{sin(3)})$) node[above] {$x$};}",
    );
    for greedy in [
        "\\def\\a{\\a\\a}\\a \\draw (0,0) -- (1,1);".to_owned(),
        "\\tikzset{a/.style=b, b/.style=a} \\draw[a] (0,0) -- (1,1);".to_owned(),
        "\\draw (0,0) -- (1/0,1);".to_owned(),
        "\\draw (0,0) -- ({1/0},{sqrt(-1)});".to_owned(),
        "\\draw (0,0) -- ({ln(0)},{10^400});".to_owned(),
        "\\draw[domain=0:0, samples=0] plot (\\x,\\x);".to_owned(),
        "\\draw[domain=-2:2, samples=-5] plot (\\x,{1/\\x});".to_owned(),
        "\\foreach \\x in {1,1,...,5} \\node {\\x};".to_owned(),
        "\\foreach \\x in {1,0.0000001,...,-9} \\node {\\x};".to_owned(),
        format!("\\draw {}", "(".repeat(50_000)),
        "{".repeat(90_000),
        "[".repeat(90_000),
        "\\begin{scope}".repeat(5_000),
        format!("\\draw (0,0) -- ({{{}1}},0);", "-".repeat(50_000)),
        format!("\\node {{{}}};", "$".repeat(50_001)),
    ] {
        if let Ok(picture) = Tikz::parse(&greedy) {
            let _ = draw(&picture);
        }
        let _ = Tikz::suggest(&greedy, greedy.len(), &english);
    }
}

fn nested(begin: &str, middle: &str, end: &str, deep: usize) -> String {
    format!("{}{middle}{}", begin.repeat(deep), end.repeat(deep))
}

/// `TKZ-006`, `[limits]`: a text is read up to each limit and refused above it.
#[test]
fn tkz006_there_is_a_most_of_everything() {
    assert_eq!((MOST_TIKZ_BYTES, MOST_TIKZ_ITEMS), (100_000, 1_000));
    let long = |bytes: usize| {
        let line = "\\draw (0,0) -- (1,1);%";
        format!("{line}{}", "x".repeat(bytes - line.len()))
    };
    let ends = |good: &str, bad: &str, what: &str| {
        assert!(
            Tikz::parse(good).is_ok(),
            "{what}: {:?}",
            Tikz::parse(good).err()
        );
        assert!(Tikz::parse(bad).is_err(), "{what} is read");
    };
    ends(&long(MOST_TIKZ_BYTES), &long(MOST_TIKZ_BYTES + 1), "bytes");
    let loops =
        |count: usize| format!("\\foreach \\x in {{1,...,{count}}} \\draw (\\x,0) -- (\\x,1);");
    ends(&loops(1_000), &loops(1_001), "parts");
    // Each line of a text counts: 20 × 49 and the nodes stay below, 40 × 49 lie above.
    let words = vec!["a"; 49].join("\\\\");
    let texts = |count: usize| {
        format!("\\foreach \\x in {{1,...,{count}}} \\node[align=left] at (\\x,0) {{{words}}};")
    };
    ends(&texts(19), &texts(40), "lines of texts");
    let lines = |count: usize| format!("\\node[align=left] {{{}}};", vec!["a"; count].join("\\\\"));
    ends(&lines(60), &lines(61), "lines of one text");
    let points = |count: usize| {
        format!(
            "\\foreach \\n in {{1,...,{count}}} \\draw[domain=0:1, samples=200] plot (\\x,{{sin(\\x*900)}});"
        )
    };
    ends(&points(250), &points(350), "points");
    let scopes = |deep: usize| {
        nested(
            "\\begin{scope}",
            "\\draw (0,0) -- (1,1);",
            "\\end{scope}",
            deep,
        )
    };
    ends(&scopes(15), &scopes(20), "scopes");
    let sums = |deep: usize| format!("\\draw (0,0) -- ({{{}}},0);", nested("(", "1", ")", deep));
    ends(&sums(35), &sums(60), "calculations");
    let labels =
        |count: usize| format!("\\node[{}] {{A}};", vec!["label=above:L"; count].join(", "));
    ends(&labels(20), &labels(21), "labels");
    let numbers = |cm: &str| format!("\\draw (0,0) -- ({cm},0);");
    ends(&numbers("10000"), &numbers("20000000000"), "numbers");
}

/// `TKZ-006`: loops, macros and styles count with what they make of the text.
#[test]
fn tkz006_work_counts_what_it_becomes() {
    // Ten names that each stand for ten of the one before: 10^10 letters.
    let mut macros = "\\def\\a{xxxxxxxxxx}".to_owned();
    for pair in "abcdefghij".as_bytes().windows(2) {
        let (one, next) = (char::from(pair[0]), char::from(pair[1]));
        macros += &format!("\\def\\{next}{{{}}}", format!("\\{one}").repeat(10));
    }
    assert!(Tikz::parse(&format!("{macros}\\node {{\\j}};")).is_err());
    // Four loops of 200 draw nothing and yet have 1.6 billion passes.
    let empty = "\\foreach \\a in {1,...,200}".repeat(4);
    let empty = format!("\\draw (0,0) -- (1,1); {empty} {{ \\path (0,0); }}");
    assert!(Tikz::parse(&empty).is_err());
    let style = "\\tikzset{s/.style={".to_owned() + &"thick,".repeat(1_500) + "}}";
    assert!(
        Tikz::parse(&format!(
            "{style}\\foreach \\x in {{1,...,900}} \\draw[s] (0,0) -- (1,1);"
        ))
        .is_err()
    );
}

/// `TKZ-007`: no file is read or written, and no program runs.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "the test needs a file that the code could name"
)]
fn tkz007_no_file_is_opened() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/contract_tikz");
    std::fs::create_dir_all(&folder).unwrap();
    let secret = folder.join("secret.tex");
    std::fs::write(
        &secret,
        "\\node {SECRET}; \\draw (0,0) -- (7,7);\n0 0\n7 7\n",
    )
    .unwrap();
    let made = folder.join("made");
    let _ = std::fs::remove_file(&made);
    let (secret, name) = (secret.display().to_string(), made.display().to_string());
    for line in [
        format!("\\input{{{secret}}}"),
        format!("\\input {secret} "),
        format!("\\include{{{secret}}}"),
        format!("\\node {{\\input{{{secret}}}}};"),
        format!("\\node {{\\includegraphics{{{secret}}}}};"),
        format!("\\draw plot file {{{secret}}};"),
        format!("\\immediate\\write18{{touch {name}}}"),
        format!("\\draw plot[id=x] function{{system(\"touch {name}\")}};"),
        format!("\\newwrite\\f \\immediate\\openout\\f={name} \\immediate\\write\\f{{x}}"),
    ] {
        let text = format!("\\draw (0,0) -- (1,1);\n{line}");
        if let Ok(picture) = Tikz::parse(&text) {
            let drawing = draw(&picture);
            assert!(
                !texts(&drawing).iter().any(|words| words.contains("SECRET")),
                "{text}"
            );
            let [left, _, right, _] = bounds(&drawing);
            assert!(right - left < 6.5, "the line of the file is drawn:\n{text}");
        }
        assert!(!made.exists(), "{text}");
    }
}

// --- Drawing ---

/// `TKZ-010`: lines end at the outline of the nodes, or at the anchor that is named.
#[test]
fn tkz010_lines_end_at_the_outline() {
    let way = |shape: &str, from: &str, to: &str, at: &str| {
        let text = format!(
            "\\node[draw, {shape}] (a) at (0,0) {{}}; \\node[draw, {shape}] (b) at ({at}) {{}}; \\draw ({from}) -- ({to});"
        );
        let end = *last_line(&text).last().unwrap();
        end[0].hypot(end[1])
    };
    let circle = "circle, minimum size=1cm";
    for (shape, from, to, at, length) in [
        (circle, "a", "b", "3,0", 2.0),
        (circle, "a", "b", "3,4", 4.0),
        (circle, "a.center", "b.center", "3,0", 3.0),
        (circle, "a.north", "b.north", "3,0", 3.0),
        ("minimum size=1cm", "a", "b", "3,0", 2.0),
        // From corner to corner: 3√2 less two halves of a diagonal of √2.
        ("minimum size=1cm", "a", "b", "3,3", 2.0 * SQRT_2),
        ("diamond, minimum size=1cm", "a", "b", "0,3", 2.0),
    ] {
        let got = way(shape, from, to, at);
        assert!(
            (got - length).abs() < 0.05,
            "{shape}, {from} to {to}: {got}, not {length}"
        );
    }
}

/// `TKZ-011`: colors become tones of the theme; grounds are mixed, lines and texts keep their full color.
#[test]
fn tkz011_grounds_are_mixed_and_lines_are_not() {
    let fill = |color: &str| {
        let drawing = whole(&format!("\\fill[{color}] (0,0) rectangle (1,1);"));
        let ink = drawing.marks().iter().find_map(|mark| match mark {
            Mark::Box { paint, .. } | Mark::Outline { paint, .. } | Mark::Region { paint, .. } => {
                paint.fill
            }
            _ => None,
        });
        ink.unwrap_or_else(|| panic!("no ground in {:?}", drawing.marks()))
    };
    let (full, half, pale) = (fill("red"), fill("red!50"), fill("red!20"));
    assert_eq!((full.tone, half.tone), (pale.tone, pale.tone));
    assert!(
        pale.share < half.share && half.share < full.share,
        "{pale:?} {half:?} {full:?}"
    );
    assert_ne!(fill("blue").tone, full.tone);
    assert_means(
        "\\draw[red!20] (0,0) -- (1,1);",
        "\\draw[red] (0,0) -- (1,1);",
    );
    assert_means("\\node[text=red!20] {A};", "\\node[text=red] {A};");
}

/// `TKZ-012`: formulas in texts are set.
#[test]
fn tkz012_formulas_are_set() {
    let drawing =
        whole("\\node {$\\frac{a}{b}$}; \\draw (0,1) -- node[above] {$\\alpha_1$} (2,1);");
    let all = formulas(&drawing);
    assert!(
        all.iter().any(|f| f.contains("\\frac{a}{b}"))
            && all.iter().any(|f| f.contains("\\alpha_1")),
        "{all:?}"
    );
    assert!(
        texts(&drawing).iter().all(|words| !words.contains('\\')),
        "{:?}",
        texts(&drawing)
    );
}

/// `TKZ-013`: nodes with a text are parts of the drawing, others are not.
#[test]
fn tkz013_nodes_with_a_text_are_parts() {
    let drawing = whole(
        "\\node[draw] (a) at (0,0) {First}; \\node[draw] (b) at (3,0) {}; \\node (c) at (6,0) {Third}; \\draw (a) -- (c);",
    );
    assert_eq!(names(&drawing), ["First", "Third"]);
    let apart = middle(&drawing, "Third")[0] - middle(&drawing, "First")[0];
    assert!(near(apart, 6.0 * CM), "{apart}");
}

// --- Aid ---

/// `TKZ-020`: commands, options or names are offered where they fit.
#[test]
fn tkz020_what_fits_is_offered() {
    let has = |text: &str, words: &[&str], not: &[&str]| {
        let all = offered::<Tikz>(text);
        let shows = |word: &str| {
            all.iter()
                .any(|o| o.insert.contains(word) || o.label.contains(word))
        };
        for word in words {
            assert!(shows(word), "{word} at the end of {text} in {all:#?}");
        }
        for word in not {
            assert!(!shows(word), "{word} at the end of {text} in {all:#?}");
        }
    };
    has("\\", &["\\draw", "\\node", "\\fill"], &["dashed"]);
    has("\\dr", &["\\draw"], &["\\node"]);
    has("\\draw[", &["thick", "dashed"], &["\\node", "minimum size"]);
    has("\\draw[thick, da", &["dashed"], &["dotted"]);
    has("\\node[", &["circle", "minimum size"], &["\\draw"]);
    let nodes = "\\node (start) {A}; \\node (finish) at (1,1) {B}; ";
    has(
        &format!("{nodes}\\draw ("),
        &["start", "finish"],
        &["dashed"],
    );
    has(
        &format!("{nodes}\\draw (start) -- (fi"),
        &["finish"],
        &["start"],
    );
}

/// `TKZ-020`: what is taken is not an unknown word.
#[test]
fn tkz020_no_option_is_unknown() {
    let text = "\\node[draw, circle] (a) at (0,0) {A};\n\\draw[->, thick] (a) to[bend left] (2,1);";
    assert_options_can_stand::<Tikz>(text);
    for (caret, _) in text.char_indices() {
        for option in Tikz::suggest(text, caret, &english) {
            let with = changed(text, &(option.replace.clone(), option.insert.clone()));
            let word = option.insert.trim().trim_start_matches('\\');
            if let Ok(picture) = Tikz::parse(&with) {
                let word_at = option.replace.start..option.replace.start + option.insert.len();
                let unknown = picture
                    .left_out()
                    .iter()
                    .find(|l| l.at.start >= word_at.start && l.at.end <= word_at.end);
                assert!(
                    unknown.is_none(),
                    "{unknown:?} for {word} at {caret} of\n{with}"
                );
            }
        }
    }
}

/// `TKZ-021`, quality (learnability): each example of the help can be read, with nothing left out.
#[test]
fn tkz021_the_help_can_be_read() {
    let help = Tikz::hints(&english);
    for word in ["\\draw", "\\node", "\\foreach"] {
        assert!(
            help.iter().any(|h| h.write.contains(word)),
            "{word} in {help:#?}"
        );
    }
    let before = "\\node (a) at (0,0) {A}; \\node (b) at (3,0) {B}; ";
    let around = [
        "@",
        "\\draw[@] (a) -- (b);",
        "\\node[@] {C};",
        "\\draw (a) to[@] (b);",
        "\\draw (0,0) @ (1,1);",
        "\\draw (0,0) -- @;",
        "\\draw (0,0) @;",
        "@ \\draw (0,0) -- (1,1);",
    ];
    for line in help {
        assert!(!line.means.trim().is_empty(), "{line:?}");
        let example = line.insert.as_deref().unwrap_or(&line.write);
        let good = around.iter().any(|around| {
            let text = format!("{before}{}", around.replace('@', example));
            Tikz::parse(&text).is_ok_and(|picture| picture.left_out().is_empty())
        });
        assert!(good, "{line:?}");
    }
}

/// `TKZ-022`: every option, help and mistake has a German form.
#[test]
fn tkz022_every_word_is_there_in_german() {
    let good = "\\node[draw, circle] (a) at (0,0) {A};\n\\draw[->, thick] (a) to[bend left] (2,1);";
    assert_all_german::<Tikz>(
        good,
        &[
            "",
            "\\draw (0,0)",
            "\\draw (0,0;",
            "\\node {",
            "\\draw[",
            "\\begin{scope}",
            "\\path (0,0);",
        ],
    );
    assert_german(|say| {
        let text = "\\draw (0,0) -- (1,1); \\matrix {}; \\draw[odd] (0,0) -- (1,0); \\clip (0,0) circle (1); \\odd; \\node[star] {A};\n\
            \\draw (0,0) parabola (1,1); \\draw (0,0) -- (none); \\draw (0,0) -- ({odd(3)},0); \\node[minimum size=x] {A}; \\pic {b};\n\
            \\node {A} child {node {B}}; \\draw (0,0,0) -- (1,1,1); \\begin{axis} \\end{axis}";
        let picture = read::<Tikz>(text);
        assert!(picture.left_out().len() > 8, "{:?}", picture.left_out());
        for left_out in picture.left_out() {
            assert!(left_out.mistake(say).words.contains('<'));
        }
    });
}

/// `TKZ-011`: text on a filled node is readable in the light and in the dark.
#[test]
fn tkz011_text_on_a_ground_is_readable() {
    for color in [
        "red",
        "green",
        "blue",
        "yellow",
        "orange",
        "cyan",
        "black",
        "gray",
        "white",
        "blue!20",
        "red!50",
        "yellow!80",
    ] {
        for dark in [false, true] {
            let picture = Tikz::parse(&format!(
                "\\node[fill={color}, font=\\Huge, inner sep=12pt] {{MHMHM}};"
            ));
            let host = Host::of(picture.unwrap()).kit(Kit::neutral(dark));
            let mut rt = open(host, (600.0, 400.0));
            let key = rt
                .elements()
                .iter()
                .filter_map(|e| e.key.clone())
                .find(|key| key.contains("/part/"))
                .expect("the node is a part");
            let area = support::rect(&rt, &key);
            let (ground, best) = contrast_in(&pixels(&mut rt, (600, 400)), 600, area);
            // The strokes of these letters are wide enough for their full color; soft edges cost a little.
            assert!(best >= 4.0, "{color}, dark: {dark}, on {ground:?}: {best}");
        }
    }
}

/// `TKZ-011`, `[differs] widths`: a width becomes the nearest step of the library, and a wider line never looks thinner.
#[test]
fn tkz011_widths_become_steps() {
    let names = [
        ("ultra thin", "0.1pt"),
        ("very thin", "0.2pt"),
        ("thin", "0.4pt"),
        ("semithick", "0.6pt"),
        ("thick", "0.8pt"),
        ("very thick", "1.2pt"),
        ("ultra thick", "1.6pt"),
    ];
    let mut inks = Vec::new();
    for (name, width) in names {
        let line = |option: &str| format!("\\draw[{option}] (0,0) -- (4,0) -- (4,2);");
        assert_means(&line(name), &line(&format!("line width={width}")));
        let host = Host::of(Tikz::parse(&line(name)).unwrap());
        let seen = pixels(&mut open(host, (600.0, 400.0)), (600, 400));
        let ground = seen[0];
        let ink: u64 = seen
            .iter()
            .map(|p| {
                (0..3)
                    .map(|n| u64::from(p[n].abs_diff(ground[n])))
                    .sum::<u64>()
            })
            .sum();
        inks.push(ink);
    }
    // What the view shows beside the drawing is the same in all pictures. A hundredth is for the edges.
    assert!(
        inks.windows(2).all(|two| two[1] * 100 >= two[0] * 99) && inks[6] * 10 > inks[0] * 11,
        "{inks:?}"
    );
}
