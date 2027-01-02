//! Module `view.algorithm`: algorithms in pseudocode, with numbers, keywords and formulas
//! (`algorithms`).

mod compose;
#[cfg(feature = "file-export")]
mod export;
#[cfg(feature = "stories")]
mod story;

use std::rc::Rc;

use rune::{El, TextStyle, col, row, text};
use rune_kit::Kit;

use crate::model::algorithm::{Algorithm, AlgorithmLine};
use crate::model::base::effort::Room;
use crate::view::messages::{AlgorithmMessages, fill};
use crate::view::tokens::{caption, measures, text_roles};
use compose::Composed;
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_algorithm;

/// The sign before a remark, as LaTeX sets it.
const REMARK: &str = "▷";

/// An algorithm as a view of its own: a title between two lines, then the numbered steps, each as
/// deep as its block. Long lines wrap below their own start.
///
/// The words of the control flow come from [`AlgorithmMessages`] in the kit, so the same algorithm
/// reads in English or German.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::model::algorithm::{Algorithm, Step, StepKind};
/// # use rune_kit_extended::view::algorithm::AlgorithmView;
/// let kit = Kit::neutral(false);
/// let steps = [
///     Step::new(StepKind::If, "$x < 0$"),
///     Step::new(StepKind::State, r"$x \gets -x$"),
///     Step::new(StepKind::EndIf, ""),
/// ];
/// let algorithm = Algorithm::new("Absolute value", &steps)?;
/// let _view = AlgorithmView::new(&algorithm).ends(false).build("absolute", &kit);
/// # Ok::<(), rune_kit_extended::model::algorithm::AlgorithmError>(())
/// ```
#[must_use = "build gives the element"]
#[derive(Clone, Debug)]
pub struct AlgorithmView {
    algorithm: Algorithm,
    numbers: bool,
    ends: bool,
    current: Option<usize>,
}

impl AlgorithmView {
    /// The whole algorithm with numbers and with the lines that close a block.
    pub fn new(algorithm: &Algorithm) -> AlgorithmView {
        AlgorithmView {
            algorithm: algorithm.clone(),
            numbers: true,
            ends: true,
            current: None,
        }
    }

    /// Whether the lines have numbers.
    pub fn numbers(mut self, numbers: bool) -> Self {
        self.numbers = numbers;
        self
    }

    /// Whether lines such as `end if` are shown. Without them the depth alone tells where a block
    /// ends, and the numbers skip them.
    pub fn ends(mut self, ends: bool) -> Self {
        self.ends = ends;
        self
    }

    /// The line that stands out, as its place in [`Algorithm::lines`], to walk through an algorithm.
    pub fn current(mut self, line: Option<usize>) -> Self {
        self.current = line;
        self
    }

    /// The element, as wide as its parent. What cannot wrap, such as a wide formula, scrolls sideways.
    pub fn build(self, key: impl Into<String>, kit: &Kit) -> El {
        let key = key.into();
        let messages = kit.ext::<AlgorithmMessages>();
        let room = Room::new();
        let layout = measures(kit);
        let roles = text_roles(kit);
        let shown: Vec<_> = self.algorithm.numbered(self.ends).collect();
        let most = shown.iter().filter_map(|(_, number)| *number).max();
        let look = Look {
            kit,
            messages: &messages,
            room: &room,
            body: roles.style(roles.body),
            digits: most.filter(|_| self.numbers).map(digits),
        };
        let title = Composed::title(self.algorithm.title(), &look);
        let name = if title.said().is_empty() {
            messages.algorithm.clone()
        } else {
            title.said().to_owned()
        };
        let rule = |width: f32, ink| col().w_full().h(width).fill(ink);
        // As in a printed table: strong lines around the whole, a fine one below the title.
        let strong = || rule(layout.shape.line * 1.5, kit.c.text_muted);
        let count = shown.len();
        let lines = shown.iter().enumerate().map(|(place, (at, number))| {
            let line = &self.algorithm.lines()[*at];
            look.line(line, *number, self.current == Some(*at))
                .key(format!("{key}/line/{at}"))
                .position_in_set(place + 1, count)
        });
        let body = col()
            .role("list")
            .label(name)
            // Several lines are copied at once, without their numbers.
            .selection_group(true)
            .w_full()
            .py(layout.space.control)
            .children(lines);
        let mut whole = col().key(key.clone()).w_full().min_w(0.0).child(strong());
        if !title.is_empty() {
            whole = whole
                .child(
                    row()
                        .w_full()
                        .py(layout.space.related)
                        .child(title.element(&look, kit.c.text_strong)),
                )
                .child(rule(layout.shape.line, kit.c.border_strong));
        }
        whole.child(body).child(strong())
    }
}

/// How many digits a number has.
fn digits(number: usize) -> usize {
    number.checked_ilog10().map_or(1, |log| log as usize + 1)
}

/// What all lines of a view share.
struct Look<'a> {
    kit: &'a Kit,
    messages: &'a AlgorithmMessages,
    room: &'a Room,
    body: TextStyle,
    /// The digits of the largest number; `None` without numbers.
    digits: Option<usize>,
}

impl Look<'_> {
    /// Small text that stands on the same line as running text.
    fn small(&self) -> TextStyle {
        TextStyle {
            line_height: self.body.line_height,
            ..caption(self.kit)
        }
    }

    fn line(&self, line: &AlgorithmLine, number: Option<usize>, current: bool) -> El {
        let kit = self.kit;
        let layout = measures(kit);
        let statement = Composed::line(line, self);
        let remark = Composed::remark(line.comment(), self);
        let said = self.said(line, number, current, &[statement.said(), remark.said()]);
        let depth: Rc<str> = "    ".repeat(line.depth()).into();
        let mut words = row()
            .grow(1.0)
            .min_w(0.0)
            .flex_wrap()
            .justify_between()
            .items_start()
            .py(layout.space.hairline)
            .child(
                statement
                    .element(self, kit.c.text_base)
                    .copy_prefix(depth.clone()),
            );
        if !remark.is_empty() {
            // Its room is no gap, so that nothing opens between the two where they wrap.
            // Where it stands below, a copy has it on a line of its own, as far in as the statement.
            let remark = remark.element(self, kit.c.text_muted).copy_prefix(depth);
            words = words.child(row().max_w_full().pl(layout.space.group).child(remark));
        }
        // The lines beside a block show how far it goes; they touch from row to row.
        let step = self.body.size * 1.5;
        let guides = (0..line.depth()).map(|_| {
            row().w(step).shrink_by(0.0).self_stretch().child(
                col()
                    .w(layout.shape.line)
                    .self_stretch()
                    .fill(kit.c.border_base),
            )
        });
        let mut whole = row()
            .role("listitem")
            .label(said)
            .w_full()
            .items_start()
            .px(layout.space.control)
            .radius(layout.shape.small)
            .border(layout.shape.line, kit.c.border_focus.alpha(0.0));
        if current {
            whole = whole
                .fill(kit.c.hover)
                .border(layout.shape.line, kit.c.border_focus);
        }
        if let Some(digits) = self.digits {
            let small = self.small();
            let shown = number.map(|n| n.to_string()).unwrap_or_default();
            // A digit is little more than half as wide as the letters are high.
            #[allow(clippy::cast_precision_loss)] // A few digits.
            let width = digits as f32 * small.size * 0.65;
            let ink = if current {
                kit.c.text_strong
            } else {
                kit.c.text_muted
            };
            whole = whole.child(
                row()
                    .w(width)
                    .shrink_by(0.0)
                    .justify_end()
                    .py(layout.space.hairline)
                    .mr(layout.space.related)
                    .child(
                        text(shown)
                            .font(small)
                            .color(ink)
                            .font_features([(*b"tnum", 1)]),
                    ),
            );
        }
        whole.children(guides).child(words)
    }

    /// What a voice says for a line.
    fn said(
        &self,
        line: &AlgorithmLine,
        number: Option<usize>,
        current: bool,
        words: &[&str],
    ) -> String {
        let m = self.messages;
        let mut said = Vec::new();
        if let Some(number) = number {
            said.push(fill(&m.line, &[("number", &number.to_string())]));
        }
        if line.depth() > 0 {
            said.push(fill(&m.level, &[("depth", &line.depth().to_string())]));
        }
        if current {
            said.push(m.current.clone());
        }
        let words = words.iter().filter(|words| !words.is_empty());
        said.extend(words.map(|words| (*words).to_owned()));
        said.join(", ")
    }
}
