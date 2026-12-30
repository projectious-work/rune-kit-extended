//! The page `algorithms`: pseudocode with numbered lines, blocks and formulas (`algorithms@v1`).

use rune::{El, TextEdit, Tx, col};
use rune_kit_extended::model::algorithm::{Algorithm, Step, StepKind};
use rune_kit_extended::rune_kit::{Kit, TextArea};
use rune_kit_extended::view::algorithm::AlgorithmView;
use rune_kit_extended::view::messages::AlgorithmMessages;

use super::patterns::{button, note, words};
use super::{Gallery, export, layout, shell, space};

/// The two numbers of the walk.
const NUMBERS: (u32, u32) = (48, 18);

const SEARCH: &str = r"\caption{Binary search}
\Require a sorted list $A$ of $n$ numbers and a number $x$
\Ensure the place of $x$ in $A$, or $0$
\Function{Search}{$A, x$}
  \State $l \gets 1$, $r \gets n$
  \While{$l \le r$}
    \State $m \gets \left\lfloor \frac{l + r}{2} \right\rfloor$ \Comment{the middle}
    \If{$A[m] = x$}
      \State \Return $m$
    \ElsIf{$A[m] < x$}
      \State $l \gets m + 1$ \Comment{go on in the right half}
    \Else
      \State $r \gets m - 1$ \Comment{go on in the left half}
    \EndIf
  \EndWhile
  \State \Return $0$
\EndFunction";

/// What the field of the page holds at first.
const FIRST: &str = r"\caption{Sum of a list}
\State $s \gets 0$
\For{$i = 1$ to $n$}
  \State $s \gets s + a_i$
\EndFor
\State \Return $s$";

/// The state of the page.
pub struct Algorithms {
    euclid: Option<Algorithm>,
    walked: usize,
    search: Option<Algorithm>,
    numbers: bool,
    ends: bool,
    edit: TextEdit,
    /// The last text that was an algorithm.
    shown: Option<Algorithm>,
    wrong: Option<String>,
}

/// The algorithm as a host builds it from steps.
fn euclid() -> Option<Algorithm> {
    let steps = [
        Step::new(StepKind::Input, "two whole numbers $a$ and $b$"),
        Step::new(StepKind::While, r"$b \ne 0$"),
        Step::new(StepKind::State, r"$r \gets a \bmod b$").comment("what is left of the division"),
        Step::new(StepKind::State, r"$a \gets b$"),
        Step::new(StepKind::State, r"$b \gets r$"),
        Step::new(StepKind::EndWhile, ""),
        Step::new(StepKind::Return, "$a$"),
    ];
    Algorithm::new("Greatest common divisor", &steps).ok()
}

/// Every step of the walk: the line that runs next, and what is known before it runs.
fn walk_steps() -> Vec<(usize, String)> {
    let (mut a, mut b) = NUMBERS;
    let mut steps = Vec::new();
    while b != 0 {
        steps.push((
            1,
            format!("a = {a}, b = {b}: b is not 0, so the block runs."),
        ));
        let r = a % b;
        steps.push((
            2,
            format!("a = {a}, b = {b}: {a} divided by {b} leaves {r}."),
        ));
        steps.push((3, format!("a = {a}, b = {b}, r = {r}: a becomes {b}.")));
        steps.push((4, format!("a = {b}, b = {b}, r = {r}: b becomes {r}.")));
        (a, b) = (b, r);
    }
    steps.push((1, format!("a = {a}, b = 0: b is 0, so the block ends.")));
    steps.push((
        6,
        format!(
            "The greatest common divisor of {} and {} is {a}.",
            NUMBERS.0, NUMBERS.1
        ),
    ));
    steps
}

impl Algorithms {
    /// The page as it is first shown.
    pub fn new() -> Algorithms {
        Algorithms {
            euclid: euclid(),
            walked: 0,
            search: Algorithm::parse(SEARCH).ok(),
            numbers: true,
            ends: true,
            edit: TextEdit::new(FIRST),
            shown: Algorithm::parse(FIRST).ok(),
            wrong: None,
        }
    }

    fn read(&mut self) {
        match Algorithm::parse(&self.edit.text) {
            Ok(algorithm) => {
                self.shown = Some(algorithm);
                self.wrong = None;
            }
            Err(error) => self.wrong = Some(AlgorithmMessages::default().fault(&error)),
        }
    }
}

fn own(g: &Gallery) -> &Algorithms {
    &g.algorithms
}

/// What the view was just drawn from.
fn drawn(algorithm: Option<&Algorithm>) -> &Algorithm {
    algorithm.unwrap_or_else(|| unreachable!())
}

fn stacked(k: &Kit, parts: impl IntoIterator<Item = El>) -> El {
    let parts: Vec<_> = parts.into_iter().collect();
    col().self_stretch().gap(space::of(k).group).children(parts)
}

/// An algorithm that a visitor walks through, line by line.
pub fn walk(state: &Gallery, k: &Kit) -> El {
    let steps = walk_steps();
    let page = own(state);
    let at = page.walked.min(steps.len() - 1);
    let (line, said) = &steps[at];
    let view = page.euclid.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm)
            .current(Some(*line))
            .build("algorithm-walk", k);
        export::on(
            state,
            k,
            "algorithm-walk",
            |g| drawn(own(g).euclid.as_ref()),
            view,
        )
    });
    let last = steps.len() - 1;
    let controls = layout::controls(
        k,
        [
            button(
                k,
                "algorithm-walk/on",
                "Next step",
                move |g: &mut Gallery| {
                    g.algorithms.walked = (g.algorithms.walked + 1).min(last);
                },
            ),
            button(k, "algorithm-walk/back", "Step back", |g| {
                g.algorithms.walked = g.algorithms.walked.saturating_sub(1);
            }),
            button(k, "algorithm-walk/again", "Start again", |g| {
                g.algorithms.walked = 0;
            }),
        ],
    );
    let lead = "The host names the line that runs. The marked line is said to a screen reader too.";
    let mut parts = vec![words(k, lead), controls];
    parts.extend(view);
    parts.push(note(k, "algorithm-walk/said", said));
    stacked(k, parts)
}

/// An algorithm with everything that a line can have.
pub fn search(state: &Gallery, k: &Kit) -> El {
    let page = own(state);
    let (numbers, ends) = (page.numbers, page.ends);
    let view = page.search.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm)
            .numbers(numbers)
            .ends(ends)
            .build("algorithm-search", k);
        export::on(
            state,
            k,
            "algorithm-search",
            |g| drawn(own(g).search.as_ref()),
            view,
        )
    });
    let numbers = shell::switch(k, numbers)
        .label("Numbers")
        .on_toggle(|g: &mut Gallery| g.algorithms.numbers ^= true)
        .build(k)
        .key("algorithm-search/numbers");
    let ends = shell::switch(k, ends)
        .label("Lines that close a block")
        .on_toggle(|g: &mut Gallery| g.algorithms.ends ^= true)
        .build(k)
        .key("algorithm-search/ends");
    let mut parts = vec![layout::controls(k, [numbers, ends])];
    parts.extend(view);
    stacked(k, parts)
}

/// A field for an algorithm of the user, and the algorithm.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let page = own(state);
    let mut field = TextArea::new(&page.edit)
        .label("Algorithm")
        .auto_grow(6, 14)
        .width(None)
        .on_edit(|g: &mut Gallery| &mut g.algorithms.edit)
        .on_change(|g: &mut Gallery, _: &mut Tx| g.algorithms.read());
    if page.wrong.is_some() {
        field = field.invalid(true);
    }
    let said = page
        .wrong
        .as_deref()
        .unwrap_or("The algorithm is complete.");
    let lead = r"Known are \State, \If, \ElsIf, \Else, \For, \ForAll, \While, \Repeat, \Until, \Loop, \Function, \Procedure, \Return and \Comment.";
    let mut parts = vec![
        words(k, lead),
        field.build(k).self_stretch().key("own-algorithm/field"),
        note(k, "own-algorithm/said", said),
    ];
    let view = page.shown.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm).build("own-algorithm", k);
        export::on(
            state,
            k,
            "own-algorithm",
            |g| drawn(own(g).shown.as_ref()),
            view,
        )
    });
    parts.extend(view);
    stacked(k, parts)
}
