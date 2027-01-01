//! Module `model.algorithm`: algorithms in pseudocode, as steps or as the text that LaTeX's
//! `algpseudocode` takes (`algorithms`).
//!
//! An [`Algorithm`] is always well formed: every block that opens closes, and an `else` stands in the
//! `if` that it belongs to. So a view never has to guess how deep a line stands.

mod aid;
mod inline;
mod source;
#[cfg(test)]
mod tests;

use std::fmt;

pub use inline::AlgorithmPiece;
use inline::pieces;

/// The most bytes of a text that is read, and of the texts of all steps together.
pub const MOST_BYTES: usize = 32_768;
/// The most lines.
pub const MOST_LINES: usize = 500;
/// The most blocks within each other.
pub const MOST_DEPTH: usize = 16;

/// What a line does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StepKind {
    /// What the algorithm is given.
    Input,
    /// What it gives.
    Output,
    /// A statement.
    State,
    /// A remark without a number.
    Note,
    /// Ends with a result.
    Return,
    /// Opens a block that runs if a condition holds.
    If,
    /// The same, if none before it in the block held.
    ElseIf,
    /// What runs if none held.
    Else,
    /// Closes [`StepKind::If`].
    EndIf,
    /// Opens a block that runs for a range.
    For,
    /// Opens a block that runs for each member of something.
    ForAll,
    /// Closes [`StepKind::For`] and [`StepKind::ForAll`].
    EndFor,
    /// Opens a block that runs as long as a condition holds.
    While,
    /// Closes [`StepKind::While`].
    EndWhile,
    /// Opens a block that runs again and again until a condition holds.
    Repeat,
    /// Closes [`StepKind::Repeat`] with its condition.
    Until,
    /// Opens a block that runs again and again.
    Loop,
    /// Closes [`StepKind::Loop`].
    EndLoop,
    /// Opens a procedure with a name and arguments.
    Procedure,
    /// Closes [`StepKind::Procedure`].
    EndProcedure,
    /// Opens a function with a name and arguments.
    Function,
    /// Closes [`StepKind::Function`].
    EndFunction,
}

impl StepKind {
    /// Whether the lines after it stand deeper.
    pub fn opens(self) -> bool {
        self.end().is_some()
    }

    /// The kind that closes the block which this one opens.
    pub fn end(self) -> Option<StepKind> {
        Some(match self {
            StepKind::If => StepKind::EndIf,
            StepKind::For | StepKind::ForAll => StepKind::EndFor,
            StepKind::While => StepKind::EndWhile,
            StepKind::Repeat => StepKind::Until,
            StepKind::Loop => StepKind::EndLoop,
            StepKind::Procedure => StepKind::EndProcedure,
            StepKind::Function => StepKind::EndFunction,
            _ => return None,
        })
    }

    /// Whether it only closes a block. Such a line can be left out, because the depth says the same.
    /// [`StepKind::Until`] holds a condition and is none of them.
    pub fn only_closes(self) -> bool {
        matches!(
            self,
            StepKind::EndIf
                | StepKind::EndFor
                | StepKind::EndWhile
                | StepKind::EndLoop
                | StepKind::EndProcedure
                | StepKind::EndFunction
        )
    }

    /// Whether lines of this kind are counted.
    pub fn is_counted(self) -> bool {
        !matches!(self, StepKind::Input | StepKind::Output | StepKind::Note)
    }
}

/// A step as the host writes it. Its debug output does not contain its texts.
#[derive(Clone, PartialEq, Eq)]
pub struct Step {
    /// What it does.
    pub kind: StepKind,
    /// The name of a procedure or a function; not used by others.
    pub name: String,
    /// The statement, the condition or the arguments, with formulas between dollar signs.
    pub text: String,
    /// A remark at the end of the line.
    pub comment: String,
}

impl fmt::Debug for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Step")
            .field("kind", &self.kind)
            .field("bytes", &self.bytes())
            .finish_non_exhaustive()
    }
}

impl Step {
    /// A step with its text, which is empty for one that only closes a block.
    pub fn new(kind: StepKind, text: impl Into<String>) -> Step {
        Step {
            kind,
            name: String::new(),
            text: text.into(),
            comment: String::new(),
        }
    }

    /// The name of a procedure or a function.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Step {
        self.name = name.into();
        self
    }

    /// A remark at the end of the line.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Step {
        self.comment = comment.into();
        self
    }

    fn bytes(&self) -> usize {
        self.name.len() + self.text.len() + self.comment.len()
    }
}

/// A line of an [`Algorithm`]. Its debug output does not contain its texts.
#[derive(Clone, PartialEq, Eq)]
pub struct AlgorithmLine {
    kind: StepKind,
    depth: usize,
    name: Vec<AlgorithmPiece>,
    text: Vec<AlgorithmPiece>,
    comment: Vec<AlgorithmPiece>,
}

impl fmt::Debug for AlgorithmLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlgorithmLine")
            .field("kind", &self.kind)
            .field("depth", &self.depth)
            .finish_non_exhaustive()
    }
}

impl AlgorithmLine {
    /// What it does.
    pub fn kind(&self) -> StepKind {
        self.kind
    }

    /// How many blocks it stands in. The line that opens or closes a block stands outside it.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// The name of a procedure or a function.
    pub fn name(&self) -> &[AlgorithmPiece] {
        &self.name
    }

    /// The statement, the condition or the arguments.
    pub fn text(&self) -> &[AlgorithmPiece] {
        &self.text
    }

    /// The remark at its end.
    pub fn comment(&self) -> &[AlgorithmPiece] {
        &self.comment
    }
}

/// Why something is no algorithm.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlgorithmFault {
    /// There is no line in it.
    Empty,
    /// It has more bytes than [`MOST_BYTES`] or more lines than [`MOST_LINES`].
    TooLong,
    /// Blocks or braces lie deeper in each other than [`MOST_DEPTH`].
    TooDeep,
    /// The command, with its backslash, is not known. A long name is cut.
    UnknownCommand(String),
    /// A brace or a dollar sign has no partner.
    MissingBrace,
    /// A command stands without what it applies to.
    MissingArgument,
    /// The line closes or goes on with a block that is not open there.
    NotOpen(StepKind),
    /// The block that the line opens is never closed.
    NotClosed(StepKind),
}

impl AlgorithmFault {
    /// The reason for a log, which holds nothing of the text.
    fn reason(&self) -> &'static str {
        match self {
            AlgorithmFault::Empty => "there is nothing in it",
            AlgorithmFault::TooLong => "it is too long",
            AlgorithmFault::TooDeep => "its parts lie too deep in each other",
            AlgorithmFault::UnknownCommand(_) => "a command is not known",
            AlgorithmFault::MissingBrace => "a brace or a dollar sign has no partner",
            AlgorithmFault::MissingArgument => "a command stands without its argument",
            AlgorithmFault::NotOpen(_) => "it closes a block that is not open",
            AlgorithmFault::NotClosed(_) => "a block is not closed",
        }
    }
}

/// Why something is no algorithm, and where.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("line {line} of the algorithm: {}", fault.reason())]
pub struct AlgorithmError {
    line: usize,
    fault: AlgorithmFault,
}

impl AlgorithmError {
    /// The line, from 1: that of the text, or the number of the step.
    pub fn line(&self) -> usize {
        self.line
    }

    /// What is wrong there.
    pub fn fault(&self) -> &AlgorithmFault {
        &self.fault
    }
}

/// An algorithm in pseudocode. Its debug output does not contain its texts.
///
/// ```
/// use rune_kit_extended::model::algorithm::Algorithm;
/// let euclid = Algorithm::parse(
///     r"\Function{Gcd}{$a, b$}
///         \While{$b \neq 0$}
///           \State $(a, b) \gets (b, a \bmod b)$ \Comment{the rest gets smaller}
///         \EndWhile
///         \State \Return $a$
///       \EndFunction",
/// )?;
/// assert_eq!(euclid.lines().len(), 6);
/// assert_eq!(euclid.lines()[2].depth(), 2);
/// # Ok::<(), rune_kit_extended::model::algorithm::AlgorithmError>(())
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Algorithm {
    title: Vec<AlgorithmPiece>,
    lines: Vec<AlgorithmLine>,
}

impl fmt::Debug for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Algorithm")
            .field("lines", &self.lines)
            .finish_non_exhaustive()
    }
}

impl Algorithm {
    /// An algorithm from its steps. The title may be empty.
    ///
    /// # Errors
    ///
    /// The steps do not close every block, a text cannot be read, or it is all too much.
    pub fn new(title: &str, steps: &[Step]) -> Result<Algorithm, AlgorithmError> {
        let bytes = steps.iter().map(Step::bytes).sum::<usize>();
        if title.len().saturating_add(bytes) > MOST_BYTES {
            return Err(at(1)(AlgorithmFault::TooLong));
        }
        let steps = steps.iter().enumerate();
        Algorithm::of(title, steps.map(|(n, step)| (n + 1, step)))
    }

    /// Reads the text that LaTeX's packages `algpseudocode` and `algorithmic` take, with or without
    /// its environments. The caption becomes the title.
    ///
    /// # Errors
    ///
    /// A command is not known, a brace has no partner, a block is not closed, or it is all too much.
    pub fn parse(text: &str) -> Result<Algorithm, AlgorithmError> {
        if text.len() > MOST_BYTES {
            return Err(at(1)(AlgorithmFault::TooLong));
        }
        let read = source::read(text)?;
        Algorithm::of(&read.title, read.steps.iter().map(|(n, step)| (*n, step)))
    }

    fn of<'a>(
        title: &str,
        steps: impl Iterator<Item = (usize, &'a Step)>,
    ) -> Result<Algorithm, AlgorithmError> {
        let mut lines = Vec::new();
        // The blocks that are open: what opened them, on which line, and whether an `else` came.
        let mut open: Vec<(StepKind, usize, bool)> = Vec::new();
        for (line, step) in steps {
            let wrong = at(line);
            if lines.len() == MOST_LINES {
                return Err(wrong(AlgorithmFault::TooLong));
            }
            let kind = step.kind;
            let depth = match kind {
                StepKind::ElseIf | StepKind::Else => {
                    let count = open.len();
                    match open.last_mut() {
                        Some((StepKind::If, _, done)) if !*done => {
                            *done = kind == StepKind::Else;
                            count - 1
                        }
                        _ => return Err(wrong(AlgorithmFault::NotOpen(kind))),
                    }
                }
                _ if kind.only_closes() || kind == StepKind::Until => {
                    let opener = open.pop().map(|(opener, ..)| opener);
                    if opener.and_then(StepKind::end) != Some(kind) {
                        return Err(wrong(AlgorithmFault::NotOpen(kind)));
                    }
                    open.len()
                }
                _ => open.len(),
            };
            if kind.opens() {
                if open.len() == MOST_DEPTH {
                    return Err(wrong(AlgorithmFault::TooDeep));
                }
                open.push((kind, line, false));
            }
            let read = |text: &str| pieces(text).map_err(at(line));
            lines.push(AlgorithmLine {
                kind,
                depth,
                name: read(&step.name)?,
                text: read(&step.text)?,
                comment: read(&step.comment)?,
            });
        }
        if let Some((kind, line, _)) = open.pop() {
            return Err(at(line)(AlgorithmFault::NotClosed(kind)));
        }
        if lines.is_empty() {
            return Err(at(1)(AlgorithmFault::Empty));
        }
        let title = pieces(title).map_err(at(1))?;
        Ok(Algorithm { title, lines })
    }

    /// The title; empty without one.
    pub fn title(&self) -> &[AlgorithmPiece] {
        &self.title
    }

    /// The lines, also those that only close a block.
    pub fn lines(&self) -> &[AlgorithmLine] {
        &self.lines
    }

    /// The places of the lines that are shown, each with its number if it is counted. Without `ends`,
    /// the lines that only close a block are left out and not counted.
    pub fn numbered(&self, ends: bool) -> impl Iterator<Item = (usize, Option<usize>)> {
        let mut number = 0;
        let shown = self.lines.iter().enumerate();
        let shown = shown.filter(move |(_, line)| ends || !line.kind.only_closes());
        shown.map(move |(at, line)| {
            let counted = line.kind.is_counted();
            number += usize::from(counted);
            (at, counted.then_some(number))
        })
    }
}

/// Puts a line to what is wrong on it.
fn at(line: usize) -> impl Fn(AlgorithmFault) -> AlgorithmError {
    move |fault| AlgorithmError { line, fault }
}
