//! A look at the source of LaTeX without running it: what is open, and what stands at the caret.

use std::ops::Range;

use super::LATEX_SOURCE;

/// What is wrong in a source text.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LatexFaultKind {
    /// Nothing closes this `{`.
    OpenBrace,
    /// Nothing opens this `}`.
    LooseBrace,
    /// Nothing ends this environment.
    OpenEnvironment(String),
    /// This `\end` ends nothing.
    LooseEnd(String),
    /// This `\end` has another name than what is open.
    OtherEnd {
        /// What is open.
        open: String,
        /// What is ended.
        end: String,
    },
    /// Nothing ends this formula in its paragraph.
    OpenFormula,
}

/// Something in the source that LaTeX will refuse.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LatexFault {
    /// What is wrong.
    pub kind: LatexFaultKind,
    /// The bytes of the text that it is about.
    pub at: Range<usize>,
}

/// What a part of the source makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LatexPieceKind {
    /// A formula within a line.
    Formula,
    /// A formula on lines of its own.
    Display,
    /// A drawing of TikZ.
    Drawing,
}

/// A formula or a drawing in the source.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LatexPiece {
    /// What it makes.
    pub kind: LatexPieceKind,
    /// Its bytes, with the signs or the environment around it.
    pub at: Range<usize>,
    /// What is set: of a formula what is in it, of a drawing all of it. Labels are spaces, so that each
    /// byte has the place `start` and further in the text.
    pub code: String,
    /// The byte of the text at which `code` begins.
    pub start: usize,
}

/// Environments of formulas. `true` for those that are set with their name, such as for their columns.
const FORMULAS: [(&str, bool); 9] = [
    ("align", true),
    ("alignat", true),
    ("displaymath", false),
    ("eqnarray", true),
    ("equation", false),
    ("flalign", true),
    ("gather", true),
    ("math", false),
    ("multline", true),
];
/// Environments whose text is no source.
const PLAIN: [&str; 5] = [
    "verbatim",
    "lstlisting",
    "minted",
    "comment",
    "filecontents",
];
/// Commands whose arguments need not be whole by themselves.
const DEFINES: [&str; 10] = [
    "def",
    "gdef",
    "edef",
    "xdef",
    "newcommand",
    "renewcommand",
    "providecommand",
    "newenvironment",
    "renewenvironment",
    "DeclareRobustCommand",
];

/// What is open.
#[derive(Clone, Debug, PartialEq)]
enum Open {
    Brace,
    Environment(String),
    /// A formula, and what ends it.
    Formula(&'static str),
}

/// What a walk through the source finds.
#[derive(Default)]
struct Found {
    fault: Option<LatexFault>,
    /// What is still open at the end, with its bytes.
    open: Vec<(Open, Range<usize>)>,
    pieces: Vec<LatexPiece>,
}

/// The letters of a command at the start of a text.
fn command(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_alphabetic() && c != '@')
        .unwrap_or(text.len());
    &text[..end]
}

/// The bytes of the group `{…}` or `[…]` at the start of a text, if it is closed.
fn group(text: &str) -> Option<usize> {
    let (mut deep, mut skips) = (0_usize, false);
    for (at, c) in text.char_indices() {
        if std::mem::take(&mut skips) {
            continue;
        }
        match c {
            '\\' => skips = true,
            '{' | '[' => deep += 1,
            '}' | ']' => {
                deep = deep.checked_sub(1)?;
                if deep == 0 {
                    return Some(at + c.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

/// The name in `{name}` at the start of a text, and the bytes of both.
fn named(text: &str) -> Option<(&str, usize)> {
    let inner = text.strip_prefix('{')?;
    let end = inner.find(['}', '{', '\\', '\n'])?;
    inner[end..]
        .starts_with('}')
        .then(|| (&inner[..end], end + 2))
}

struct Walk<'a> {
    text: &'a str,
    at: usize,
    found: Found,
}

impl<'a> Walk<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn fault(&mut self, kind: LatexFaultKind, at: Range<usize>) {
        self.found.fault.get_or_insert(LatexFault { kind, at });
    }

    fn open(&mut self, what: Open, len: usize) {
        self.found.open.push((what, self.at..self.at + len));
        self.at += len;
    }

    fn piece(&mut self, kind: LatexPieceKind, outer: Range<usize>, inner: Range<usize>) {
        let mut code = self.text[inner.clone()].to_owned();
        if kind != LatexPieceKind::Drawing {
            for name in ["\\label{", "\\tag{"] {
                while let Some(from) = code.find(name) {
                    let len = group(&code[from + name.len() - 1..]);
                    let end = len.map_or(code.len(), |len| from + name.len() - 1 + len);
                    let gap = " ".repeat(end - from);
                    code.replace_range(from..end, &gap);
                }
            }
        }
        let start = inner.start;
        self.found.pieces.push(LatexPiece {
            kind,
            at: outer,
            code,
            start,
        });
    }

    /// A sign that begins or ends a formula.
    fn formula(&mut self, sign: &'static str, ends: &'static str) {
        let last = self.found.open.last();
        if let Some((Open::Formula(end), from)) = last
            && *end == sign
        {
            let from = from.clone();
            self.found.open.pop();
            let kind = match sign {
                "$" | "\\)" => LatexPieceKind::Formula,
                _ => LatexPieceKind::Display,
            };
            self.piece(kind, from.start..self.at + sign.len(), from.end..self.at);
            self.at += sign.len();
        } else if ends.is_empty() {
            // `\)` without `\(`.
            self.fault(LatexFaultKind::OpenFormula, self.at..self.at + sign.len());
            self.at += sign.len();
        } else {
            self.open(Open::Formula(ends), sign.len());
        }
    }

    fn begin(&mut self, len: usize) {
        let Some((name, own)) = named(&self.rest()[len..]) else {
            self.at += len;
            return;
        };
        let bare = name.trim_end_matches('*');
        let all = len + own;
        if PLAIN.contains(&bare) {
            let end = format!("\\end{{{name}}}");
            match self.rest().find(&end) {
                Some(at) => self.at += at + end.len(),
                None => {
                    let kind = LatexFaultKind::OpenEnvironment(name.to_owned());
                    self.fault(kind, self.at..self.at + all);
                    self.at = self.text.len();
                }
            }
            return;
        }
        self.open(Open::Environment(name.to_owned()), all);
    }

    fn end(&mut self, len: usize) {
        let Some((name, own)) = named(&self.rest()[len..]) else {
            self.at += len;
            return;
        };
        let here = self.at..self.at + len + own;
        self.at = here.end;
        let top = self.found.open.last().cloned();
        match top {
            Some((Open::Environment(open), from)) if open == name => {
                self.found.open.pop();
                let bare = name.trim_end_matches('*');
                let formula = FORMULAS.iter().find(|(own, _)| *own == bare);
                if let Some((_, whole)) = formula {
                    let inner = if *whole {
                        from.start..here.end
                    } else {
                        from.end..here.start
                    };
                    self.piece(LatexPieceKind::Display, from.start..here.end, inner);
                } else if name == "tikzpicture" {
                    let all = from.start..here.end;
                    self.piece(LatexPieceKind::Drawing, all.clone(), all);
                }
            }
            Some((Open::Environment(open), _)) => {
                let end = name.to_owned();
                // What is open stays so, unless the name belongs to something further out.
                let out = self
                    .found
                    .open
                    .iter()
                    .rposition(|(own, _)| matches!(own, Open::Environment(own) if *own == end));
                if let Some(out) = out {
                    self.found.open.truncate(out);
                }
                self.fault(LatexFaultKind::OtherEnd { open, end }, here);
            }
            Some((Open::Brace, from)) => self.fault(LatexFaultKind::OpenBrace, from),
            Some((Open::Formula(_), from)) => self.fault(LatexFaultKind::OpenFormula, from),
            None => self.fault(LatexFaultKind::LooseEnd(name.to_owned()), here),
        }
    }

    /// Goes past the arguments of a command that defines another one.
    fn skip_definition(&mut self) {
        let first = self.rest().find(['{', '\n']).unwrap_or(0);
        if self.rest()[first..].starts_with('{') {
            self.at += first;
        }
        loop {
            let gap = self.rest().len() - self.rest().trim_start_matches([' ', '\t']).len();
            let next = self.rest()[gap..].starts_with(['{', '[']);
            let Some(len) = next.then(|| group(&self.rest()[gap..])).flatten() else {
                return;
            };
            self.at += gap + len;
        }
    }

    fn backslash(&mut self) {
        let rest = self.rest();
        let name = command(&rest[1..]);
        match name {
            "" => match rest[1..].chars().next() {
                Some('(') => self.formula("\\(", "\\)"),
                Some(')') => self.formula("\\)", ""),
                Some('[') => self.formula("\\[", "\\]"),
                Some(']') => self.formula("\\]", ""),
                next => self.at += 1 + next.map_or(0, char::len_utf8),
            },
            "begin" => self.begin(6),
            "end" => self.end(4),
            "verb" => {
                let after = rest[5..].trim_start_matches('*');
                let from = rest.len() - after.len();
                let mark = after.chars().next();
                let end = mark.and_then(|mark| {
                    let inner = &after[mark.len_utf8()..];
                    Some(from + 2 * mark.len_utf8() + inner.find(mark)?)
                });
                self.at += end.unwrap_or(5);
            }
            _ => {
                self.at += 1 + name.len();
                if DEFINES.contains(&name) {
                    self.skip_definition();
                }
            }
        }
    }

    fn step(&mut self) {
        let rest = self.rest();
        let Some(next) = rest.find(['\\', '%', '{', '}', '$', '\n']) else {
            self.at = self.text.len();
            return;
        };
        self.at += next;
        let rest = &rest[next..];
        match rest.as_bytes()[0] {
            b'\\' => self.backslash(),
            b'%' => self.at += rest.find('\n').unwrap_or(rest.len()),
            b'{' => self.open(Open::Brace, 1),
            b'}' => {
                match self.found.open.last() {
                    Some((Open::Brace, _)) => {
                        self.found.open.pop();
                    }
                    _ => self.fault(LatexFaultKind::LooseBrace, self.at..self.at + 1),
                }
                self.at += 1;
            }
            b'$' if rest.starts_with("$$") && self.inline().is_none() => self.formula("$$", "$$"),
            b'$' => self.formula("$", "$"),
            _ => {
                self.at += 1;
                // A paragraph ends a formula within a line.
                let blank = self.rest().split('\n').next();
                let blank = blank.is_some_and(|line| line.trim().is_empty());
                if let Some(from) = self.inline().filter(|_| blank) {
                    self.fault(LatexFaultKind::OpenFormula, from);
                    while let Some((open, _)) = self.found.open.pop() {
                        if matches!(open, Open::Formula(_)) {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// The start of the formula within a line that is open.
    fn inline(&self) -> Option<Range<usize>> {
        let mut open = self.found.open.iter().rev();
        open.find_map(|(open, at)| (*open == Open::Formula("$")).then(|| at.clone()))
    }
}

fn walk(text: &str) -> Found {
    let mut walk = Walk {
        text,
        at: 0,
        found: Found::default(),
    };
    while walk.at < text.len() {
        walk.step();
    }
    walk.found
}

/// The first place at which LaTeX will stop, as far as it can be seen without running it: brackets,
/// environments and formulas that stay open or end twice. `None` for a text above [`LATEX_SOURCE`].
pub fn check_latex(text: &str) -> Option<LatexFault> {
    if text.len() > LATEX_SOURCE {
        return None;
    }
    let found = walk(text);
    found.fault.or_else(|| {
        let (open, at) = found.open.into_iter().next_back()?;
        let kind = match open {
            Open::Brace => LatexFaultKind::OpenBrace,
            Open::Environment(name) => LatexFaultKind::OpenEnvironment(name),
            Open::Formula(_) => LatexFaultKind::OpenFormula,
        };
        Some(LatexFault { kind, at })
    })
}

/// The formula or drawing in which the byte `caret` of a source text is. `None` for a text above
/// [`LATEX_SOURCE`].
pub fn latex_piece(text: &str, caret: usize) -> Option<LatexPiece> {
    if text.len() > LATEX_SOURCE {
        return None;
    }
    let around = |piece: &LatexPiece| piece.at.start <= caret && caret <= piece.at.end;
    // The outer one is complete, such as a drawing with a formula in it.
    let all = walk(text).pieces.into_iter().filter(around);
    all.max_by_key(|piece| piece.at.len())
}

/// Where something stands in the source.
pub(super) enum Within {
    /// In the text.
    Text,
    /// In a formula, with the byte at which it begins.
    Formula(usize),
    /// In a comment.
    Comment,
}

/// Where the end of a text is, and the environments that are open there, the inner ones last.
pub(super) fn end_of(text: &str) -> (Within, Vec<String>) {
    let line = text.rsplit('\n').next().unwrap_or_default();
    let mut letters = line.chars();
    while let Some(c) = letters.next() {
        match c {
            '\\' => {
                letters.next();
            }
            '%' => return (Within::Comment, Vec::new()),
            _ => {}
        }
    }
    let found = walk(text);
    let mut within = Within::Text;
    let mut names = Vec::new();
    for (open, at) in found.open {
        match open {
            Open::Brace => {}
            Open::Formula(_) => within = Within::Formula(at.end),
            Open::Environment(name) => {
                let bare = name.trim_end_matches('*');
                if FORMULAS.iter().any(|(own, _)| *own == bare) {
                    within = Within::Formula(at.end);
                }
                names.push(name);
            }
        }
    }
    (within, names)
}
