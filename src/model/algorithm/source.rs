//! The statements of a text in the notation of LaTeX's `algpseudocode`, which also takes that of the
//! older `algorithmic` with its capital letters.

use super::inline::{argument, check, command, formula, group, pieces, unknown};
use super::{AlgorithmError, AlgorithmFault, MOST_LINES, Step, StepKind, at};

/// A text as steps, each with the line that it begins on.
pub(super) struct Read {
    pub(super) title: String,
    pub(super) steps: Vec<(usize, Step)>,
}

/// What stands in braces after a statement.
pub(super) enum Takes {
    /// Nothing: its text goes on to the next statement.
    Text,
    /// A condition or a range.
    One,
    /// A name and arguments.
    Two,
}

/// The statement that a command stands for. Commands of text begin with a small letter, so that
/// `\text` or `\input` are never taken for one.
pub(super) fn statement(name: &str) -> Option<(StepKind, Takes)> {
    if !name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    Some(match name.to_ascii_lowercase().as_str() {
        "require" | "input" => (StepKind::Input, Takes::Text),
        "ensure" | "output" => (StepKind::Output, Takes::Text),
        "state" => (StepKind::State, Takes::Text),
        "statex" => (StepKind::Note, Takes::Text),
        "if" => (StepKind::If, Takes::One),
        "elsif" | "elseif" => (StepKind::ElseIf, Takes::One),
        "else" => (StepKind::Else, Takes::Text),
        "endif" => (StepKind::EndIf, Takes::Text),
        "for" => (StepKind::For, Takes::One),
        "forall" => (StepKind::ForAll, Takes::One),
        "endfor" => (StepKind::EndFor, Takes::Text),
        "while" => (StepKind::While, Takes::One),
        "endwhile" => (StepKind::EndWhile, Takes::Text),
        "repeat" => (StepKind::Repeat, Takes::Text),
        "until" => (StepKind::Until, Takes::One),
        "loop" => (StepKind::Loop, Takes::Text),
        "endloop" => (StepKind::EndLoop, Takes::Text),
        "procedure" => (StepKind::Procedure, Takes::Two),
        "endprocedure" => (StepKind::EndProcedure, Takes::Text),
        "function" => (StepKind::Function, Takes::Two),
        "endfunction" => (StepKind::EndFunction, Takes::Text),
        _ => return None,
    })
}

/// Whether text goes on with a statement, and does not begin another after a condition or an end.
fn takes_text(kind: StepKind) -> bool {
    matches!(
        kind,
        StepKind::Input | StepKind::Output | StepKind::State | StepKind::Note | StepKind::Return
    )
}

/// The text without what a percent sign takes out of it. The line breaks stay, so that the lines
/// keep their numbers.
fn uncommented(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let mut escaped = false;
        let sign = line.char_indices().find_map(|(at, c)| {
            let starts = c == '%' && !escaped;
            escaped = c == '\\' && !escaped;
            starts.then_some(at)
        });
        out.push_str(&line[..sign.unwrap_or(line.len())]);
        if sign.is_some() && line.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

/// The text after a choice in square brackets, if there is one.
fn past_choice(rest: &str) -> &str {
    let inner = rest.trim_start().strip_prefix('[');
    let end = inner.and_then(|inner| inner.split_once(']'));
    end.map_or(rest, |(_, after)| after)
}

struct Reader<'a> {
    text: &'a str,
    /// Where the line was counted, and its number.
    counted: (usize, usize),
    out: Read,
}

impl<'a> Reader<'a> {
    /// The number of the line on which `rest` begins. It is asked for from the start to the end.
    fn line(&mut self, rest: &str) -> usize {
        let place = self.text.len() - rest.len();
        let (from, number) = self.counted;
        let breaks = self.text[from..place].matches('\n').count();
        self.counted = (place, number + breaks);
        self.counted.1
    }

    /// Adds text to the open statement. Where none takes text, it is a statement of its own.
    fn words(&mut self, rest: &str, words: &str) {
        let last = self.out.steps.last().map(|(_, step)| step.kind);
        if !last.is_some_and(takes_text) {
            if words.trim().is_empty() {
                return;
            }
            // The empty lines before it do not belong to it.
            let line = self.line(rest.trim_start());
            let step = Step::new(StepKind::State, "");
            self.out.steps.push((line, step));
        }
        if let Some((_, step)) = self.out.steps.last_mut() {
            step.text.push_str(words);
        }
    }

    /// Reads the command at the start of `rest` and gives what follows it.
    fn command(&mut self, rest: &'a str) -> Result<&'a str, AlgorithmFault> {
        let name = command(&rest[1..]);
        let after = &rest[1 + name.len()..];
        if let Some((kind, takes)) = statement(name) {
            let line = self.line(rest);
            let mut step = Step::new(kind, "");
            let next = match takes {
                Takes::Text => after,
                Takes::One => {
                    let (text, next) = argument(after)?;
                    text.clone_into(&mut step.text);
                    next
                }
                Takes::Two => {
                    let (name, next) = argument(after)?;
                    let (arguments, next) = argument(next)?;
                    name.clone_into(&mut step.name);
                    arguments.clone_into(&mut step.text);
                    next
                }
            };
            self.out.steps.push((line, step));
            return Ok(next);
        }
        match name {
            "begin" | "end" => {
                let (what, next) = argument(after)?;
                match what.trim_end_matches('*') {
                    "algorithm" | "algorithmic" => {}
                    other => {
                        return Err(unknown(&format!("{name}{{{other}}}")));
                    }
                }
                Ok(if name == "begin" {
                    past_choice(next)
                } else {
                    next
                })
            }
            "caption" => {
                let (title, next) = argument(past_choice(after))?;
                // Read here too, so that a mistake is told with this line.
                pieces(title)?;
                title.clone_into(&mut self.out.title);
                Ok(next)
            }
            "centering" => Ok(after),
            "Comment" | "COMMENT" => {
                let (comment, next) = argument(after)?;
                pieces(comment)?;
                if self.out.steps.is_empty() {
                    let line = self.line(rest);
                    self.out.steps.push((line, Step::new(StepKind::Note, "")));
                }
                if let Some((_, step)) = self.out.steps.last_mut() {
                    if !step.comment.is_empty() {
                        step.comment.push(' ');
                    }
                    step.comment.push_str(comment);
                }
                Ok(next)
            }
            "Return" | "RETURN" => {
                // `\State \Return` is one statement; the older package has `\RETURN` alone.
                let alone = name == "RETURN";
                match self.out.steps.last_mut() {
                    Some((_, step))
                        if step.kind == StepKind::State && step.text.trim().is_empty() =>
                    {
                        step.kind = StepKind::Return;
                    }
                    Some((_, step)) if !alone && step.kind == StepKind::State => {
                        step.text.push_str("\\Return ");
                    }
                    _ => {
                        let line = self.line(rest);
                        self.out.steps.push((line, Step::new(StepKind::Return, "")));
                    }
                }
                Ok(after)
            }
            "label" => Ok(argument(after)?.1),
            // A command of the text. What it applies to follows as text, in its braces.
            _ => {
                check(rest)?;
                self.words(rest, &rest[..=name.len()]);
                Ok(after)
            }
        }
    }
}

pub(super) fn read(text: &str) -> Result<Read, AlgorithmError> {
    let text = uncommented(text);
    let mut reader = Reader {
        text: &text,
        counted: (0, 1),
        out: Read {
            title: String::new(),
            steps: Vec::new(),
        },
    };
    let mut rest = text.as_str();
    while let Some(place) = rest.find(['\\', '$', '{', '}']) {
        reader.words(rest, &rest[..place]);
        let here = &rest[place..];
        let line = reader.line(here);
        let next = match here.as_bytes()[0] {
            b'\\' if !here.starts_with("\\(") => reader.command(here),
            b'{' => group(here).and_then(|end| {
                pieces(&here[..end])?;
                Ok(&here[end..])
            }),
            b'}' => Err(AlgorithmFault::MissingBrace),
            _ => formula(here).map(|(_, next)| next),
        };
        let next = next.map_err(at(line))?;
        // What is no command goes to the statement as it stands.
        if !here.starts_with('\\') || here.starts_with("\\(") {
            reader.words(here, &here[..here.len() - next.len()]);
        }
        if reader.out.steps.len() > MOST_LINES {
            return Err(at(line)(AlgorithmFault::TooLong));
        }
        rest = next;
    }
    reader.words(rest, rest);
    Ok(reader.out)
}
