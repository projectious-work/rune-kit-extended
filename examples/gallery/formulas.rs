//! The page `formulas`: formulas in the notation of TeX (`math-typesetting@v1`).

use rune::{El, col, row, text};
use rune_kit_extended::model::base::{SourceHint, SourceOption};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{MathView, math, math_line, math_words};
use rune_kit_extended::view::messages::MathMessages;
use rune_kit_extended::view::tokens::Design;

use super::patterns::{note, words};
use super::written::{self, Kind, LINE, Several, Written};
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

/// Two paragraphs with formulas between dollar signs.
const TEXT: &str = r"The area of a circle with the radius $r$ is $A = \pi r^2$, its circumference $U = 2\pi r$. So the ratio $\frac{A}{U} = \frac{r}{2}$ grows with the radius. Letters stand on the line of the text, and a tall formula such as $\sum_{k=1}^{n} \frac{1}{k}$ gets the room that it needs.

An amount is no formula: the ticket costs $5, or $8 with a seat. And what cannot be read stays as it is written: $\frac{1$.";
/// The most paragraphs that are shown.
const PARAGRAPHS: usize = 50;

static FORMULA: Kind<Formula> = Kind {
    label: "Formula in LaTeX",
    read: |tex| {
        let read = math(tex, MathStyle::Display);
        read.map_err(|error| error.mistake(MathMessages::default().fault(&error)))
    },
    suggest: |tex, caret| Formula::suggest(tex, caret, &str::to_owned),
    hints: |_| Formula::hints(&str::to_owned),
};
/// A text in which everything can stand: what is no formula stays as it is written.
static SENTENCES: Kind<Vec<String>> = Kind {
    label: "Text with formulas",
    read: |text| {
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        Ok(lines.take(PARAGRAPHS).map(str::to_owned).collect())
    },
    suggest: among,
    hints: |_| {
        let mut hints = vec![SourceHint::new("$5", "an amount, which is no formula")];
        let formulas = Formula::hints(&str::to_owned).into_iter();
        hints.extend(formulas.map(|hint| {
            let tex = format!("${}$", hint.write);
            SourceHint::new(tex, hint.means)
        }));
        hints
    },
};

/// What can stand at the caret: within dollar signs what a formula takes, elsewhere a formula.
fn among(text: &str, caret: usize) -> Vec<SourceOption> {
    let Some(before) = text.get(..caret) else {
        return Vec::new();
    };
    let line = before.rfind('\n').map_or(0, |at| at + 1);
    let signs = before[line..].matches('$').count();
    let from = before.rfind('$').filter(|_| signs % 2 == 1);
    let Some(from) = from.map(|at| at + 1) else {
        return vec![SourceOption::new("$…$", "a formula", caret..caret, "$$").back(1)];
    };
    let mut options = Formula::suggest(&before[from..], caret - from, &str::to_owned);
    for option in &mut options {
        option.replace = option.replace.start + from..option.replace.end + from;
    }
    options
}

/// The state of the page.
pub struct Formulas {
    known: Option<Several<Formula>>,
    sentences: Written<Vec<String>>,
    lines: Vec<String>,
    edit: Written<Formula>,
    /// The last text that was a formula.
    shown: Option<Formula>,
}

impl Formulas {
    /// The page as it is first shown.
    pub fn new() -> Formulas {
        let known = Several::new(&FORMULA, KNOWN.map(|(_, tex)| tex));
        let mut sentences = Written::new(&SENTENCES, TEXT);
        let mut edit = Written::new(&FORMULA, FIRST);
        Formulas {
            known: known.map(Several::with_help),
            lines: sentences.read().unwrap_or_default(),
            sentences,
            shown: edit.read(),
            edit,
        }
    }

    /// Draws the formula of the user.
    fn read(&mut self) {
        if let Some(formula) = self.edit.read() {
            self.shown = Some(formula);
        }
    }
}

fn known_mut(g: &mut Gallery) -> &mut Several<Formula> {
    let known = g.formulas.known.as_mut();
    known.unwrap_or_else(|| unreachable!())
}

fn card(state: &Gallery, k: &Kit, known: &Several<Formula>, at: usize) -> El {
    let gap = space::of(k);
    let line = k.ext::<Design>().shape.line;
    let name = KNOWN[at].0;
    let view = MathView::new(known.value(at))
        .size(LARGE)
        .build(format!("formulas/{at}"), k);
    let key = format!("formula-{at}");
    let source = known.parts(state, k, (&key, name), at, known_mut, |_, _| {});
    let closed = (!known.is_open(at)).then(|| {
        text(known.text(at).to_owned())
            .wrap()
            .self_stretch()
            .font(k.ty.mono)
            .color(k.c.text_muted)
            .selectable(true)
            .selection_color(k.selection())
    });
    col()
        .self_stretch()
        .min_w(0.0)
        .gap(gap.group)
        .padding(gap.panel)
        .radius(k.radius.lg)
        .border(line, k.c.border_muted)
        .child(words(k, name))
        .child(row().items_center().max_w_full().child(view))
        .children(closed)
        .children(source)
}

/// Formulas of several fields with the text that makes them.
pub fn known(state: &Gallery, k: &Kit) -> El {
    // Nothing shows only if a formula in this file were wrong.
    let Some(known) = &own(state).known else {
        return col();
    };
    let columns = if phone::compact(k).on { 1 } else { 2 };
    let gap = space::of(k).group;
    let cards = (0..KNOWN.len()).map(|at| card(state, k, known, at));
    let cards: Vec<_> = cards.collect();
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
pub fn within(state: &Gallery, k: &Kit) -> El {
    let body = space::heading(k, |roles| roles.body);
    let page = own(state);
    let lines = page.lines.iter().map(|line| {
        math_line(line, body, k.c.text_strong, k)
            .wrap()
            .self_stretch()
            .selectable(true)
            .selection_color(k.selection())
            .copy_breaks(2, 2)
    });
    let text = written::editor(
        state,
        k,
        ("sentences/source", (4, 14)),
        &page.sentences,
        |g| Some(&mut g.formulas.sentences),
        |g| {
            if let Some(lines) = g.formulas.sentences.read() {
                g.formulas.lines = lines;
            }
        },
    );
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .selection_group(true)
        .children(lines.collect::<Vec<_>>())
        .child(text)
}

fn own(g: &Gallery) -> &Formulas {
    &g.formulas
}

/// A field for a formula of the user, the formula, and its words.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let own_ = own(state);
    let field = written::editor(
        state,
        k,
        ("formulas/source", LINE),
        &own_.edit,
        |g| Some(&mut g.formulas.edit),
        |g| g.formulas.read(),
    );
    let page = col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            r"Commands begin with a backslash, as in \frac{1}{2}, \sqrt{x} or \alpha. A voice reads the words below the formula.",
        ))
        .child(field);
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
    page.child(view.self_start())
        .child(note(k, "formulas/said", &math_words(formula, k)))
}
