//! The text within a line: words, formulas and names.

use super::{AlgorithmFault, MOST_DEPTH};
use crate::model::base::unseen::{code, is_unseen};

/// A piece of a line.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlgorithmPiece {
    /// Words as they stand.
    Words(String),
    /// A formula in the notation of TeX, without the dollar signs.
    Formula(String),
    /// The name of a procedure or a function.
    Name(String),
    /// Words that stand out.
    Strong(String),
    /// Words in the letters of source text.
    Code(String),
    /// The word that hands a result back.
    Return,
}

impl std::fmt::Debug for AlgorithmPiece {
    /// The kind only: the texts may be private.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            AlgorithmPiece::Words(_) => "Words",
            AlgorithmPiece::Formula(_) => "Formula",
            AlgorithmPiece::Name(_) => "Name",
            AlgorithmPiece::Strong(_) => "Strong",
            AlgorithmPiece::Code(_) => "Code",
            AlgorithmPiece::Return => "Return",
        })
    }
}

/// How the words of a group look.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Words,
    Name,
    Strong,
    Code,
}

struct Out {
    pieces: Vec<AlgorithmPiece>,
    words: String,
    look: Look,
}

impl Out {
    /// Ends the words before something else.
    fn flush(&mut self) {
        if self.words.is_empty() {
            return;
        }
        let words = std::mem::take(&mut self.words);
        self.pieces.push(match self.look {
            Look::Words => AlgorithmPiece::Words(words),
            Look::Name => AlgorithmPiece::Name(words),
            Look::Strong => AlgorithmPiece::Strong(words),
            Look::Code => AlgorithmPiece::Code(words),
        });
    }

    /// One space for any number of them.
    fn space(&mut self) {
        let after_piece = self.words.is_empty() && !self.pieces.is_empty();
        if after_piece || (!self.words.is_empty() && !self.words.ends_with(' ')) {
            self.words.push(' ');
        }
    }
}

/// The length of the group at the start of `rest`, which begins with a brace, with both braces.
/// Braces in a formula count as well, because they come in pairs there too.
pub(super) fn group(rest: &str) -> Result<usize, AlgorithmFault> {
    let mut depth = 0_usize;
    let mut escaped = false;
    for (at, c) in rest.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Ok(at + 1);
                }
            }
            _ => {}
        }
    }
    Err(AlgorithmFault::MissingBrace)
}

/// What stands in the braces after a command, and what follows them.
pub(super) fn argument(rest: &str) -> Result<(&str, &str), AlgorithmFault> {
    let rest = rest.trim_start();
    if !rest.starts_with('{') {
        return Err(AlgorithmFault::MissingArgument);
    }
    let end = group(rest)?;
    Ok((&rest[1..end - 1], &rest[end..]))
}

/// The name of the command at the start of `rest`, which follows a backslash: letters, or one sign.
pub(super) fn command(rest: &str) -> &str {
    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
    let sign = rest.chars().next().map_or(0, char::len_utf8);
    &rest[..letters.max(sign)]
}

/// The formula at the start of `rest`, which begins with `$` or `\(`, and what follows it.
pub(super) fn formula(rest: &str) -> Result<(&str, &str), AlgorithmFault> {
    let missing = AlgorithmFault::MissingBrace;
    if let Some(inner) = rest.strip_prefix("\\(") {
        return inner.split_once("\\)").ok_or(missing);
    }
    let sign = if rest.starts_with("$$") { "$$" } else { "$" };
    let inner = &rest[sign.len()..];
    let mut escaped = false;
    let end = inner.char_indices().find_map(|(at, c)| {
        let closes = c == '$' && !escaped;
        escaped = c == '\\' && !escaped;
        closes.then_some(at)
    });
    let end = end.ok_or(missing)?;
    let after = &inner[end..];
    let after = after.strip_prefix(sign).unwrap_or(&after[1..]);
    Ok((&inner[..end], after))
}

/// The most letters of a command that a fault names.
const NAME: usize = 40;

/// The fault for a command, whose name may be as long as the text.
pub(super) fn unknown(name: &str) -> AlgorithmFault {
    let mut shown: String = name.chars().take(NAME).collect();
    if shown.len() < name.len() {
        shown.push('…');
    }
    AlgorithmFault::UnknownCommand(format!("\\{shown}"))
}

/// What is wrong with the command at the start of `rest` or with what it applies to.
pub(super) fn check(rest: &str) -> Result<(), AlgorithmFault> {
    let mut out = Out {
        pieces: Vec::new(),
        words: String::new(),
        look: Look::Words,
    };
    escape(rest, &mut out, 0).map(|_| ())
}

/// Reads the text of a line.
pub(super) fn pieces(text: &str) -> Result<Vec<AlgorithmPiece>, AlgorithmFault> {
    let mut out = Out {
        pieces: Vec::new(),
        words: String::new(),
        look: Look::Words,
    };
    read(text.trim(), &mut out, 0)?;
    let end = out.words.trim_end_matches(' ').len();
    out.words.truncate(end);
    out.flush();
    Ok(out.pieces)
}

/// Reads a group whose words look like `look`.
fn within(text: &str, look: Look, out: &mut Out, depth: usize) -> Result<(), AlgorithmFault> {
    out.flush();
    let before = std::mem::replace(&mut out.look, look);
    read(text, out, depth + 1)?;
    out.flush();
    out.look = before;
    Ok(())
}

fn read(text: &str, out: &mut Out, depth: usize) -> Result<(), AlgorithmFault> {
    if depth > MOST_DEPTH {
        return Err(AlgorithmFault::TooDeep);
    }
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let after = &rest[c.len_utf8()..];
        match c {
            '$' => {
                let (tex, next) = formula(rest)?;
                out.flush();
                out.pieces.push(AlgorithmPiece::Formula(tex.trim().into()));
                rest = next;
                continue;
            }
            '{' => {
                let end = group(rest)?;
                read(&rest[1..end - 1], out, depth + 1)?;
                rest = &rest[end..];
                continue;
            }
            '}' => return Err(AlgorithmFault::MissingBrace),
            '\\' => {
                rest = escape(rest, out, depth)?;
                continue;
            }
            '~' => out.words.push('\u{a0}'),
            '`' if after.starts_with('`') => {
                out.words.push('“');
                rest = &after[1..];
                continue;
            }
            '\'' if after.starts_with('\'') => {
                out.words.push('”');
                rest = &after[1..];
                continue;
            }
            '-' if after.starts_with("--") => {
                out.words.push('—');
                rest = &after[2..];
                continue;
            }
            '-' if after.starts_with('-') => {
                out.words.push('–');
                rest = &after[1..];
                continue;
            }
            '\u{a0}' => out.words.push(c),
            c if c.is_whitespace() => out.space(),
            c if is_unseen(c) => out.words.push_str(&code(c)),
            c => out.words.push(c),
        }
        rest = after;
    }
    Ok(())
}

/// Reads the command at the start of `rest` and gives what follows it.
fn escape<'a>(rest: &'a str, out: &mut Out, depth: usize) -> Result<&'a str, AlgorithmFault> {
    if rest.starts_with("\\(") {
        let (tex, next) = formula(rest)?;
        out.flush();
        out.pieces.push(AlgorithmPiece::Formula(tex.trim().into()));
        return Ok(next);
    }
    let name = command(&rest[1..]);
    let after = &rest[1 + name.len()..];
    let look = match name {
        "_" | "%" | "&" | "#" | "$" | "{" | "}" => {
            out.words.push_str(name);
            return Ok(after);
        }
        "" | " " | "," | ";" | "\\" | "\n" | "quad" | "qquad" => {
            out.space();
            return Ok(after);
        }
        "ldots" | "dots" => {
            out.words.push('…');
            return Ok(after);
        }
        "textbackslash" => {
            out.words.push('\\');
            return Ok(after);
        }
        "Return" | "RETURN" => {
            out.flush();
            out.pieces.push(AlgorithmPiece::Return);
            return Ok(after);
        }
        "TRUE" | "FALSE" | "AND" | "OR" | "NOT" | "TO" => {
            out.flush();
            let word = name.to_ascii_lowercase();
            out.pieces.push(AlgorithmPiece::Strong(word));
            return Ok(after);
        }
        "Call" | "CALL" => {
            let (name, next) = argument(after)?;
            within(name, Look::Name, out, depth)?;
            let (arguments, next) = argument(next)?;
            out.words.push('(');
            read(arguments, out, depth + 1)?;
            out.words.push(')');
            return Ok(next);
        }
        "label" => return Ok(argument(after)?.1),
        "text" | "mbox" | "textrm" | "textnormal" => out.look,
        "textbf" | "emph" | "textit" => Look::Strong,
        "textsc" | "textproc" => Look::Name,
        "texttt" => Look::Code,
        _ => return Err(unknown(name)),
    };
    let (inner, next) = argument(after)?;
    within(inner, look, out, depth)?;
    Ok(next)
}
