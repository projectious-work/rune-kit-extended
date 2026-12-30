//! The page `formulas`: formulas in the notation of TeX (`math-typesetting@v1`).

use rune::{El, TextEdit, Tx, col, row, text};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::rune_kit::{Kit, TextInput};
use rune_kit_extended::view::math::{MathView, math, math_line, math_words};
use rune_kit_extended::view::messages::MathMessages;
use rune_kit_extended::view::tokens::Design;

use super::patterns::{note, words};
use super::{Gallery, export, phone, space};

/// What the field of the page holds at first.
const FIRST: &str = r"e^{i\pi} + 1 = 0";
/// How large formulas of their own are beside running text.
const LARGE: f32 = 17.0;

/// The name of a formula and its text.
type Known = (&'static str, &'static str);

const KNOWN: [Known; 12] = [
    (
        "Quadratic equation",
        r"x_{1,2} = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
    ),
    (
        "Normal distribution",
        r"f(x) = \frac{1}{\sigma\sqrt{2\pi}}\, e^{-\frac{1}{2}\left(\frac{x-\mu}{\sigma}\right)^2}",
    ),
    (
        "Fourier transform",
        r"\hat{f}(\xi) = \int_{-\infty}^{\infty} f(x)\, e^{-2\pi i x \xi}\, dx",
    ),
    (
        "Basel problem",
        r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}",
    ),
    (
        "Rotation",
        r"R = \begin{pmatrix} \cos\varphi & -\sin\varphi \\ \sin\varphi & \cos\varphi \end{pmatrix}",
    ),
    (
        "Absolute value",
        r"|x| = \begin{cases} x & \text{if } x \ge 0 \\ -x & \text{otherwise} \end{cases}",
    ),
    (
        "Maxwell's equations",
        r"\begin{aligned} \nabla \cdot \vec{E} &= \frac{\rho}{\varepsilon_0} & \nabla \times \vec{E} &= -\frac{\partial \vec{B}}{\partial t} \\ \nabla \cdot \vec{B} &= 0 & \nabla \times \vec{B} &= \mu_0 \vec{\jmath} + \mu_0 \varepsilon_0 \frac{\partial \vec{E}}{\partial t} \end{aligned}",
    ),
    (
        "Schr\u{f6}dinger equation",
        r"i\hbar\, \frac{\partial}{\partial t} \Psi = \left[ -\frac{\hbar^2}{2m} \nabla^2 + V \right] \Psi",
    ),
    (
        "Continued fraction",
        r"\varphi = 1 + \cfrac{1}{1 + \cfrac{1}{1 + \cfrac{1}{1 + \cdots}}}",
    ),
    (
        "Bayes' theorem",
        r"P(A \mid B) = \frac{P(B \mid A)\, P(A)}{P(B)}",
    ),
    (
        "Compound interest",
        r"K_n = K_0 \underbrace{(1 + p) \cdots (1 + p)}_{n \text{ years}} = K_0 (1 + p)^n",
    ),
    (
        "Combustion of methane",
        r"\ce{CH4 + 2 O2 ->[\Delta] CO2 + 2 H2O}",
    ),
];

const TEXT: [&str; 2] = [
    r"The area of a circle with the radius $r$ is $A = \pi r^2$, its circumference $U = 2\pi r$. So the ratio $\frac{A}{U} = \frac{r}{2}$ grows with the radius. Letters stand on the line of the text, and a tall formula such as $\sum_{k=1}^{n} \frac{1}{k}$ gets the room that it needs.",
    r"An amount is no formula: the ticket costs $5, or $8 with a seat. And what cannot be read stays as it is written: $\frac{1$.",
];

/// The state of the page.
pub struct Formulas {
    edit: TextEdit,
    /// The last text that was a formula.
    shown: Option<Formula>,
    wrong: Option<String>,
}

impl Formulas {
    /// The page as it is first shown.
    pub fn new() -> Formulas {
        Formulas {
            edit: TextEdit::new(FIRST),
            shown: math(FIRST, MathStyle::Display).ok(),
            wrong: None,
        }
    }

    fn read(&mut self) {
        match math(&self.edit.text, MathStyle::Display) {
            Ok(formula) => {
                self.shown = Some(formula);
                self.wrong = None;
            }
            Err(error) => self.wrong = Some(MathMessages::default().fault(&error)),
        }
    }
}

fn card(k: &Kit, at: usize, (name, tex): Known) -> El {
    let gap = space::of(k);
    let line = k.ext::<Design>().shape.line;
    let formula = math(tex, MathStyle::Display).ok();
    let view = formula.map(|formula| {
        let view = MathView::new(&formula).size(LARGE);
        view.build(format!("formulas/{at}"), k)
    });
    col()
        .self_stretch()
        .min_w(0.0)
        .gap(gap.group)
        .padding(gap.panel)
        .radius(k.radius.lg)
        .border(line, k.c.border_muted)
        .child(words(k, name))
        .child(row().grow(1.0).items_center().max_w_full().children(view))
        .child(
            text(tex)
                .wrap()
                .self_stretch()
                .font(k.ty.mono)
                .color(k.c.text_muted),
        )
}

/// Formulas of several fields with the text that makes them.
pub fn known(_: &Gallery, k: &Kit) -> El {
    let columns = if phone::compact(k).on { 1 } else { 2 };
    let gap = space::of(k).group;
    let cards = KNOWN.iter().enumerate();
    let cards: Vec<_> = cards.map(|(at, known)| card(k, at, *known)).collect();
    let mut rows = Vec::new();
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let cells = cards.by_ref().take(columns);
        let cells = cells.map(|card| {
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .child(card.grow(1.0))
        });
        rows.push(
            row()
                .self_stretch()
                .items_stretch()
                .gap(gap)
                .children(cells.collect::<Vec<_>>()),
        );
    }
    col().self_stretch().gap(gap).children(rows)
}

/// Formulas within sentences.
pub fn within(_: &Gallery, k: &Kit) -> El {
    let body = space::heading(k, |roles| roles.body);
    let lines = TEXT.map(|line| {
        math_line(line, body, k.c.text_strong, k)
            .wrap()
            .self_stretch()
    });
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .children(lines.into_iter().collect::<Vec<_>>())
}

fn own(g: &Gallery) -> &Formulas {
    &g.formulas
}

/// A field for a formula of the user, the formula, and its words.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let own_ = own(state);
    let mut field = TextInput::new(&own_.edit)
        .label("Formula")
        .width(None)
        .on_edit(|g: &mut Gallery| &mut g.formulas.edit)
        .on_change(|g: &mut Gallery, _: &mut Tx| g.formulas.read());
    if let Some(wrong) = &own_.wrong {
        field = field.invalid(true).description(wrong.clone());
    }
    let page = col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            r"Commands begin with a backslash, as in \frac{1}{2}, \sqrt{x} or \alpha. A voice reads the words below the formula.",
        ))
        .child(field.build(k).self_stretch().key("formulas/field"));
    let Some(formula) = &own_.shown else {
        return page;
    };
    let view = MathView::new(formula)
        .size(LARGE * 1.5)
        .build("formulas/own", k);
    // The button that exports it stands beside the formula, so that the picture fits closely.
    let view = row()
        .max_w_full()
        .items_center()
        .gap(space::of(k).group)
        .child(view)
        .child(row().role("toolbar").label("Formula"));
    let view = export::on(
        state,
        k,
        "formulas/own-export",
        |g| own(g).shown.as_ref().unwrap_or_else(|| unreachable!()),
        view,
    );
    let said = own_.wrong.clone();
    let said = said.unwrap_or_else(|| math_words(formula, k));
    page.child(view.self_start())
        .child(note(k, "formulas/said", &said))
}
