//! Formulas (`math-typesetting@v1`) without a window. It also writes pictures to
//! `target/gallery/math/`.
#![cfg(feature = "math")]
// Helpers of a test are test code too. A test may write its pictures and measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::path::Path;

use rune_kit_extended::model::math::MathStyle;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Runtime, TextStyle, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{
    MathView, NOTICE, math, math_line, math_line_size, math_words,
};
use rune_kit_extended::view::messages::german;

const SHOWN: [&str; 12] = [
    r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
    r"\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}",
    r"\sum_{k=1}^{n} k = \frac{n(n+1)}{2}",
    r"\lim_{h \to 0} \frac{f(x+h) - f(x)}{h} = f'(x)",
    r"\begin{pmatrix} \cos\varphi & -\sin\varphi \\ \sin\varphi & \cos\varphi \end{pmatrix}",
    r"f(x) = \begin{cases} x^2 & \text{für } x \ge 0 \\ -x & \text{sonst} \end{cases}",
    r"\ce{2 H2 + O2 ->[\Delta] 2 H2O}",
    r"\nabla \times \vec{E} = -\frac{\partial \vec{B}}{\partial t}",
    r"\underbrace{a + a + \dots + a}_{n\text{-mal}} = n \cdot a",
    r"\sqrt[3]{1 + \sqrt{1 + \cfrac{1}{1 + \cfrac{1}{x}}}}",
    r"\text{Größe 日本 шар} \in \mathbb{R}^{n \times m},\; \mathcal{L}, \mathfrak{g}",
    r"\textcolor{red}{\boxed{E = mc^2}} \quad \cancel{x} \quad \begin{array}{c|c} 1 & 2 \\ \hline 3 & 4 \end{array}",
];

const TEXT: &str = r"Für $a \neq 0$ hat $ax^2 + bx + c = 0$ die Lösungen $x_{1,2} = \frac{-b \pm \sqrt{b^2-4ac}}{2a}$. Der Eintritt kostet $5 bis $10, und \(\int_0^1 x\,dx = \tfrac12\) steht mitten im Satz.";

struct App {
    dark: bool,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = german(Kit::neutral(app.dark));
    let style = TextStyle {
        line_height: 24.0,
        ..TextStyle::new(15.0, 400.0)
    };
    let formulas = SHOWN.iter().enumerate().map(|(at, tex)| {
        let formula = math(tex, MathStyle::Display).unwrap();
        MathView::new(&formula)
            .size(16.0)
            .build(format!("formula-{at}"), &kit)
    });
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(20.0)
        .gap(18.0)
        .child(
            math_line(TEXT, style, kit.c.text_strong, &kit)
                .wrap()
                .key("line"),
        )
        .children(formulas.collect::<Vec<_>>())
}

fn run(dark: bool, size: (u32, u32)) -> Runtime<App> {
    let mut rt = Runtime::new(
        App { dark },
        page,
        (size.0 as f32, size.1 as f32),
        Env::new(false, SHARP as f32),
    );
    (0..10).for_each(|_| {
        rt.frame(1.0 / 60.0);
    });
    rt
}

/// Two pixels for a point, as most screens have them.
const SHARP: u32 = 2;

/// What the window shows, as one value of blue, green, red and alpha for each pixel.
fn paint<S: 'static>(rt: &mut Runtime<S>, size: (u32, u32)) -> Vec<u8> {
    let size = (size.0 * SHARP, size.1 * SHARP);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        // Without these nothing that scrolls is clipped.
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    pixels
}

fn write(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
    let mut pixels = paint(rt, size);
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/math");
    std::fs::create_dir_all(&folder).unwrap();
    let size = (size.0 * SHARP, size.1 * SHARP);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(format!("{name}.png")), png.unwrap()).unwrap();
}

#[test]
fn pictures() {
    for (name, dark, size) in [
        ("light", false, (760, 1100)),
        ("dark", true, (760, 1100)),
        ("narrow", false, (360, 1200)),
    ] {
        write(&mut run(dark, size), name, size);
    }
}

fn spoken(tex: &str) -> [String; 2] {
    let formula = math(tex, MathStyle::Display).unwrap();
    [Kit::neutral(false), german(Kit::neutral(false))].map(|kit| math_words(&formula, &kit))
}

#[test]
fn mth030_a_formula_has_words_in_english_and_german() {
    for (tex, english, german) in [
        (r"\frac{1}{2}", "fraction 1 over 2", "Bruch 1 durch 2"),
        (
            r"x_1^{n+1}",
            "x sub 1 to the power of n plus 1 end power",
            "x Index 1 hoch n plus 1 Ende Exponent",
        ),
        (
            r"\sqrt[3]{x}",
            "root with index 3 of x",
            "Wurzel mit Exponent 3 aus x",
        ),
        (
            r"\sum_{k=1}^{n} k^2",
            "sum from k equals 1 to n of k squared",
            "Summe von k gleich 1 bis n über k Quadrat",
        ),
        (
            r"\lim_{x \to 0} f'",
            "limit for x to 0 of f prime",
            "Grenzwert für x nach 0 von f Strich",
        ),
        (
            r"\text{für } \alpha \in \mathbb{R}",
            "für alpha is in R",
            "für Alpha ist Element von R",
        ),
        (r"\ce{H2O}", "H sub 2 O", "H Index 2 O"),
        (r"12{,}5\,\%", "12,5 percent", "12,5 Prozent"),
        (r"a \not= b", "a is not equal to b", "a ungleich b"),
        (r"a \not\in M", "a is not in M", "a ist kein Element von M"),
        (
            r"a \not\approx b",
            "a not approximately equals b",
            "a nicht ungefähr gleich b",
        ),
        (r"\binom{n}{k}", "n choose k", "n über k"),
        (
            r"\binom{n+1}{k}",
            "binomial n plus 1 choose k end binomial",
            "Binomial n plus 1 über k Ende Binomial",
        ),
        (
            r"\overline{ab}",
            "line over a b end line",
            "Strich über a b Ende Strich",
        ),
        (r"\underline{x}", "line under x", "Strich unter x"),
        (r"|0\rangle", "ket 0", "Ket 0"),
        (r"\langle\phi|", "bra phi", "Bra Phi"),
        (
            r"\langle\phi|\psi\rangle",
            "bra phi ket psi",
            "Bra Phi Ket Psi",
        ),
        (
            r"\langle\phi|A|\psi\rangle",
            "bra phi A ket psi",
            "Bra Phi A Ket Psi",
        ),
        (
            r"\left\langle\phi\middle|A\middle|\psi\right\rangle",
            "bra phi A ket psi",
            "Bra Phi A Ket Psi",
        ),
        (r"\ket{01}", "ket 01", "Ket 01"),
        (
            r"|\psi_1\rangle",
            "ket psi sub 1 end ket",
            "Ket Psi Index 1 Ende Ket",
        ),
        (
            r"|x|",
            "vertical bar x vertical bar",
            "senkrechter Strich x senkrechter Strich",
        ),
        (
            r"|0\rangle^{\otimes n}",
            "ket 0 to the power of circled times n end power",
            "Ket 0 hoch Mal im Kreis n Ende Exponent",
        ),
        (
            r"\langle\phi|_A \psi",
            "bra phi sub A psi",
            "Bra Phi Index A Psi",
        ),
        (r"\braket{0|1}", "bra 0 ket 1", "Bra 0 Ket 1"),
        (
            r"|a|^2",
            "vertical bar a vertical bar squared",
            "senkrechter Strich a senkrechter Strich Quadrat",
        ),
        (r"\cancel{x}", "crossed out x", "durchgestrichen x"),
    ] {
        assert_eq!(spoken(tex), [english, german], "{tex}");
    }
}

#[test]
fn mth031_a_voice_reads_a_formula_as_a_picture_and_a_text_as_one_sentence() {
    let rt = run(false, (760, 1100));
    let all = rt.elements();
    let find = |key: &str| all.iter().find(|e| e.key.as_deref() == Some(key)).unwrap();
    let formula = find("formula-1");
    assert_eq!(formula.role, "img");
    let name = formula.accessible_name.clone().unwrap();
    assert!(name.starts_with("Integral von"), "{name}");
    let line = find("line").accessible_name.clone().unwrap();
    assert!(
        line.starts_with("Für a ungleich 0 hat a x Quadrat plus b x"),
        "{line}"
    );
    assert!(line.contains("kostet $5 bis $10, und Integral"), "{line}");
}

/// The size that a chart plans with is the one that the text takes.
#[test]
fn mth022_the_size_of_a_line_is_known_before() {
    let style = TextStyle {
        line_height: 20.0,
        ..TextStyle::new(14.0, 400.0)
    };
    for text in [r"Energie $E = mc^2$ in J", "ohne Formel", r"$\frac{a}{b}$"] {
        let [width, height] = math_line_size(text, style);
        let view = |(text, style): &(&str, TextStyle), _: &mut Cx<(&str, TextStyle)>| {
            let kit = Kit::neutral(false);
            let line = math_line(text, *style, kit.c.text_strong, &kit);
            col().items_start().child(line.key("line"))
        };
        let env = Env::new(false, 1.0);
        let mut rt = Runtime::new((text, style), view, (600.0, 200.0), env);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let all = rt.elements();
        let line = all
            .iter()
            .find(|e| e.key.as_deref() == Some("line"))
            .unwrap();
        let [_, _, w, h] = line.rect;
        assert!(
            (w - width).abs() <= 1.0 && (h - height).abs() <= 1.0,
            "{text}: {width} {height}, {:?}",
            line.rect
        );
    }
}

/// A formula that is wider than its room scrolls, and the page does not grow.
#[test]
fn mth023_a_wide_formula_stays_in_its_room() {
    let rt = run(false, (360, 1200));
    for element in rt.elements() {
        let key = element.key.as_deref().unwrap_or_default();
        if key.starts_with("formula-") {
            let [x, _, w, _] = element.rect;
            assert!(x + w <= 341.0, "{key}: {:?}", element.rect);
        }
    }
}

/// A formula that cannot be read stays in the text as it is written.
#[test]
fn mth021_what_is_no_formula_stays_in_the_text() {
    let kit = Kit::neutral(false);
    let style = TextStyle::new(14.0, 400.0);
    let line = math_line(r"a $\frac{1$ b $x$ \$c", style, kit.c.text_strong, &kit);
    let shown = line.text.as_ref().map(|t| t.content.to_string());
    // A formula that can be read is there with its source too, for a copy; its picture stands over it.
    assert_eq!(shown.as_deref(), Some(r"a $\frac{1$ b $x$ \$c"));
}

/// A voice reads no backslash before a dollar sign, also where there is no formula.
#[test]
fn txc002_a_voice_reads_what_is_drawn() {
    let view = |_: &(), _: &mut Cx<()>| {
        let kit = Kit::neutral(false);
        let style = TextStyle::new(14.0, 400.0);
        math_line(r"Only \$5 and \$\$ here", style, kit.c.text_strong, &kit)
    };
    let mut rt = Runtime::new((), view, (300.0, 60.0), Env::new(false, 1.0));
    rt.frame(1.0 / 60.0);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("Only $5 and $$ here"), "{tree}");
}

/// What a triple click at this place selects and Ctrl+C copies.
fn copied<S: 'static>(rt: &mut Runtime<S>, (x, y): (f32, f32)) -> String {
    for _ in 0..3 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    let mut keys = KeyEvent::from(Key::Command('c'));
    keys.mods.cmd = true;
    rt.key(keys);
    rt.frame(1.0 / 60.0);
    let copy = rt.take_copy_request();
    copy.map_or_else(String::new, |copy| copy.content().text().to_owned())
}

/// A formula of its own is copied as its source, wherever the user points at it.
#[test]
fn txc001_a_formula_is_copied_as_its_source() {
    let mut rt = run(false, (900, 1500));
    for (at, tex) in SHOWN.iter().enumerate() {
        let key = format!("formula-{at}");
        let all = rt.elements();
        let found = all.iter().find(|e| e.key.as_deref() == Some(&key));
        let [x, y, w, h] = found.unwrap().rect;
        for part in [0.2, 0.5, 0.8] {
            assert_eq!(copied(&mut rt, (x + w * part, y + h * part)), *tex);
        }
    }
}

/// A text with formulas is copied as it is written, whole or in part.
#[test]
fn txc002_a_line_is_copied_as_it_is_written() {
    const START: &str = "Energie $E = mc^2$";
    let text = "Energie $E = mc^2$ in J, $$a\n+ b$$ und \\$5$y$ \\$";
    let view = |text: &&str, _: &mut Cx<&str>| {
        let kit = Kit::neutral(false);
        let style = TextStyle::new(14.0, 400.0);
        let line = math_line(text, style, kit.c.text_strong, &kit);
        col()
            .items_start()
            .child(line.wrap().selectable(true).key("line"))
    };
    let open = || {
        let mut rt = Runtime::new(text, view, (600.0, 200.0), Env::new(false, 1.0));
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        rt
    };
    let mut rt = open();
    assert_eq!(copied(&mut rt, (10.0, 12.0)), text);
    let mut rt = open();
    // From the first letter to the end of the first formula.
    let style = TextStyle::new(14.0, 400.0);
    let [width, _] = math_line_size(START, style);
    rt.pointer_down(0.0, 12.0);
    rt.pointer_move(width, 12.0);
    rt.pointer_up(width, 12.0);
    rt.frame(1.0 / 60.0);
    let all = rt.elements();
    let line = all.iter().find(|e| e.key.as_deref() == Some("line"));
    assert_eq!(line.unwrap().selected.as_deref(), Some(START));
}

/// What is selected stands on another color, the whole height of a formula too.
#[test]
fn txc006_what_is_selected_stands_out() {
    let size = (900, 1500);
    let mut rt = run(false, size);
    let before = paint(&mut rt, size);
    let all = rt.elements();
    let found = all.iter().find(|e| e.text.as_deref() == Some(SHOWN[0]));
    let [x, y, _, h] = found.unwrap().rect;
    let [w, _] = found.unwrap().text_size.unwrap();
    let _ = copied(&mut rt, (x + w / 2.0, y + h / 2.0));
    let after = paint(&mut rt, size);
    let width = (size.0 * SHARP) as usize;
    let changed = (before.as_chunks::<4>().0.iter())
        .zip(after.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (before, after))| before != after)
        .map(|(at, _)| ((at % width) as f32, (at / width) as f32))
        .filter(|(px, py)| {
            let (px, py) = (px / SHARP as f32, py / SHARP as f32);
            (x..x + w).contains(&px) && (y..y + h).contains(&py)
        })
        .count() as f32;
    let whole = w * h * (SHARP * SHARP) as f32;
    assert!(changed > whole * 0.7, "{changed} of {whole}");
}

#[test]
fn mth041_the_host_gets_the_license_texts() {
    for part in [
        "Copyright (c) erweixin",
        "Khan Academy",
        "SIL OPEN FONT LICENSE",
    ] {
        assert!(NOTICE.contains(part), "{part}");
    }
}
