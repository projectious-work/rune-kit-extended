//! The page `algorithms`: pseudocode with numbered lines, blocks and formulas (`algorithms@v1`).

use rune::{El, col};
use rune_kit_extended::model::algorithm::Algorithm;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::algorithm::AlgorithmView;
use rune_kit_extended::view::messages::AlgorithmMessages;

use super::patterns::{button, note, words};
use super::written::{self, COLUMN_ROWS, Kind, Written};
use super::{Gallery, export, layout, shell, space};

/// The two numbers of the walk.
const NUMBERS: (u32, u32) = (48, 18);

const EUCLID: &str = r"\caption{Greatest common divisor}
\Input two whole numbers $a$ and $b$
\While{$b \ne 0$}
  \State $r \gets a \bmod b$ \Comment{what is left of the division}
  \State $a \gets b$
  \State $b \gets r$
\EndWhile
\State \Return $a$";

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

static CODE: Kind<Algorithm> = Kind {
    label: "Algorithm",
    read: |text| {
        let words = AlgorithmMessages::default();
        Algorithm::parse(text).map_err(|error| error.mistake(text, words.reason(error.fault())))
    },
    suggest: |text, caret| Algorithm::suggest(text, caret, &str::to_owned),
    hints: |_| Algorithm::hints(&str::to_owned),
};

/// A text with the last algorithm that it was.
struct Shown {
    text: Written<Algorithm>,
    last: Option<Algorithm>,
}

impl Shown {
    fn new(mut text: Written<Algorithm>) -> Shown {
        let last = text.read();
        Shown { text, last }
    }

    fn draw(&mut self) {
        if let Some(algorithm) = self.text.read() {
            self.last = Some(algorithm);
        }
    }
}

/// The state of the page.
pub struct Algorithms {
    euclid: Shown,
    walked: usize,
    search: Shown,
    numbers: bool,
    ends: bool,
    own: Shown,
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
            euclid: Shown::new(Written::new(&CODE, EUCLID).with_help()),
            walked: 0,
            search: Shown::new(Written::new(&CODE, SEARCH)),
            numbers: true,
            ends: true,
            own: Shown::new(Written::new(&CODE, FIRST)),
        }
    }

    /// The steps of the walk. Only the algorithm of the page is run; another one is gone through line by
    /// line.
    fn steps(&self) -> Vec<(usize, String)> {
        match &self.euclid.last {
            Some(algorithm) if self.euclid.text.draft.is_changed() => {
                let count = algorithm.lines().len();
                let line = |at: usize| (at, format!("Line {} of {count}", at + 1));
                (0..count).map(line).collect()
            }
            _ => walk_steps(),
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
    let page = own(state);
    let steps = page.steps();
    let at = page.walked.min(steps.len() - 1);
    let (line, said) = &steps[at];
    let view = page.euclid.last.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm)
            .current(Some(*line))
            .build("algorithm-walk", k);
        export::on(
            state,
            k,
            "algorithm-walk",
            |g| drawn(own(g).euclid.last.as_ref()),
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
    let text = written::editor(
        state,
        k,
        ("algorithm-walk/source", COLUMN_ROWS),
        &page.euclid.text,
        |g| Some(&mut g.algorithms.euclid.text),
        |g| {
            g.algorithms.euclid.draw();
            g.algorithms.walked = 0;
        },
    );
    let said = note(k, "algorithm-walk/said", said);
    let view = col()
        .self_stretch()
        .gap(space::of(k).group)
        .children(view)
        .child(said);
    let both = layout::with_values(k, view, text);
    stacked(k, [words(k, lead), controls, both])
}

/// An algorithm with everything that a line can have.
pub fn search(state: &Gallery, k: &Kit) -> El {
    let page = own(state);
    let (numbers, ends) = (page.numbers, page.ends);
    let view = page.search.last.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm)
            .numbers(numbers)
            .ends(ends)
            .build("algorithm-search", k);
        export::on(
            state,
            k,
            "algorithm-search",
            |g| drawn(own(g).search.last.as_ref()),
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
    let text = written::editor(
        state,
        k,
        ("algorithm-search/source", COLUMN_ROWS),
        &page.search.text,
        |g| Some(&mut g.algorithms.search.text),
        |g| g.algorithms.search.draw(),
    );
    let view = col().self_stretch().children(view);
    let controls = layout::controls(k, [numbers, ends]);
    stacked(k, [controls, layout::with_values(k, view, text)])
}

/// A field for an algorithm of the user, and the algorithm.
pub fn yours(state: &Gallery, k: &Kit) -> El {
    let page = own(state);
    let field = written::editor(
        state,
        k,
        ("own-algorithm/source", COLUMN_ROWS),
        &page.own.text,
        |g| Some(&mut g.algorithms.own.text),
        |g| g.algorithms.own.draw(),
    );
    let lead = r"Known are \State, \If, \ElsIf, \Else, \For, \ForAll, \While, \Repeat, \Until, \Loop, \Function, \Procedure, \Return and \Comment.";
    let mut parts = vec![words(k, lead), field];
    let view = page.own.last.as_ref().map(|algorithm| {
        let view = AlgorithmView::new(algorithm).build("own-algorithm", k);
        export::on(
            state,
            k,
            "own-algorithm",
            |g| drawn(own(g).own.last.as_ref()),
            view,
        )
    });
    parts.extend(view);
    stacked(k, parts)
}
