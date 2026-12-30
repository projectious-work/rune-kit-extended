//! Formulas (`math-typesetting@v1`) without a window. It also writes pictures to
//! `target/gallery/math/`.
#![cfg(feature = "math")]
// Helpers of a test are test code too. A test may write its pictures and measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::path::Path;

use rune_kit_extended::model::math::MathStyle;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Runtime, TextStyle, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{MathView, math, math_line};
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

fn write(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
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
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/math");
    std::fs::create_dir_all(&folder).unwrap();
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
