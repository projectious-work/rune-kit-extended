//! A look at the source of LaTeX without running it: what is open, and what stands at the caret.

use std::cell::OnceCell;
use std::collections::HashMap;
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
/// The environment of a drawing.
const PICTURE: &str = "tikzpicture";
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

/// Commands that say how drawings after them look, next to those that define a command.
const LOOKS: [&str; 6] = [
    "tikzset",
    "tikzstyle",
    "definecolor",
    "colorlet",
    "pgfmathsetmacro",
    "pgfmathtruncatemacro",
];
/// The most bytes of `\verb|…|` and of a name in braces, so that a dense text is not read again and again.
const SHORT: usize = 4_096;

/// What is open.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Open<'a> {
    Brace,
    Environment(&'a str),
    /// A formula, and what ends it.
    Formula(&'static str),
}

/// Something open, its bytes, and how many definitions stood before it.
struct Level<'a> {
    what: Open<'a>,
    at: Range<usize>,
    defined: usize,
}

/// A formula or drawing: its bytes, and those that are set.
struct Piece {
    kind: LatexPieceKind,
    outer: Range<usize>,
    inner: Range<usize>,
}

/// What a walk through the source finds.
#[derive(Default)]
struct Found<'a> {
    fault: Option<LatexFault>,
    /// What is still open at the end.
    open: Vec<Level<'a>>,
    pieces: Vec<Piece>,
    /// The definitions that count at the end, and those that count everywhere.
    defined: Vec<Range<usize>>,
    global: Vec<Range<usize>>,
}

/// The letters of a command at the start of a text.
fn command(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_alphabetic() && c != '@')
        .unwrap_or(text.len());
    &text[..end]
}

/// The brackets `{…}` and `[…]` of a text that are closed: where each begins and the byte after its end,
/// in the order of the text.
fn groups(text: &str) -> Vec<(usize, usize)> {
    let (mut open, mut all) = (Vec::new(), Vec::new());
    let (mut skips, mut remark) = (false, false);
    for (at, byte) in text.bytes().enumerate() {
        if std::mem::take(&mut skips) {
            continue;
        }
        if remark {
            remark = byte != b'\n';
            continue;
        }
        match byte {
            b'\\' => skips = true,
            b'%' => remark = true,
            b'{' | b'[' => open.push(at),
            b'}' | b']' => all.extend(open.pop().map(|from| (from, at + 1))),
            _ => {}
        }
    }
    all.sort_unstable();
    all
}

/// The start of a text, with at most [`SHORT`] bytes.
fn short(text: &str) -> &str {
    &text[..text.floor_char_boundary(SHORT)]
}

/// The name in `{name}` at the start of a text, and the bytes of both.
fn named(text: &str) -> Option<(&str, usize)> {
    let inner = short(text.strip_prefix('{')?);
    let end = inner.find(['}', '{', '\\', '\n'])?;
    inner[end..]
        .starts_with('}')
        .then(|| (&inner[..end], end + 2))
}

struct Walk<'a> {
    text: &'a str,
    at: usize,
    found: Found<'a>,
    /// The closed brackets, once something asks for them.
    groups: OnceCell<Vec<(usize, usize)>>,
    /// The places in `open` of the formulas that `$` began.
    dollars: Vec<usize>,
    /// How often an environment with this name is open.
    names: HashMap<&'a str, usize>,
    /// The next `{` or end of a line, as long as it is not passed.
    ahead: usize,
}

impl<'a> Walk<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn fault(&mut self, at: Range<usize>, kind: impl FnOnce() -> LatexFaultKind) {
        let fault = &mut self.found.fault;
        fault.get_or_insert_with(|| LatexFault { kind: kind(), at });
    }

    fn open(&mut self, what: Open<'a>, len: usize) {
        match what {
            Open::Formula("$") => self.dollars.push(self.found.open.len()),
            Open::Environment(name) => *self.names.entry(name).or_default() += 1,
            _ => {}
        }
        self.found.open.push(Level {
            what,
            at: self.at..self.at + len,
            defined: self.found.defined.len(),
        });
        self.at += len;
    }

    /// Closes what was opened last. What was defined in it counts no more.
    fn close(&mut self) -> Option<Level<'a>> {
        let level = self.found.open.pop()?;
        self.found.defined.truncate(level.defined);
        if self.dollars.last() == Some(&self.found.open.len()) {
            self.dollars.pop();
        }
        if let Open::Environment(name) = level.what
            && let Some(count) = self.names.get_mut(name)
        {
            *count -= 1;
        }
        Some(level)
    }

    fn last(&self) -> Option<(Open<'a>, Range<usize>)> {
        let level = self.found.open.last()?;
        Some((level.what, level.at.clone()))
    }

    /// The byte after the bracket that begins at a byte, if it is closed.
    fn group(&self, at: usize) -> Option<usize> {
        let all = self.groups.get_or_init(|| groups(self.text));
        let found = all.binary_search_by_key(&at, |(from, _)| *from).ok()?;
        Some(all[found].1)
    }

    fn piece(&mut self, kind: LatexPieceKind, outer: Range<usize>, inner: Range<usize>) {
        self.found.pieces.push(Piece { kind, outer, inner });
    }

    /// A sign that begins or ends a formula.
    fn formula(&mut self, sign: &'static str, ends: &'static str) {
        match self.last() {
            Some((Open::Formula(end), from)) if end == sign => {
                self.close();
                let kind = match sign {
                    "$" | "\\)" => LatexPieceKind::Formula,
                    _ => LatexPieceKind::Display,
                };
                self.piece(kind, from.start..self.at + sign.len(), from.end..self.at);
                self.at += sign.len();
            }
            _ if ends.is_empty() => {
                // `\)` without `\(`.
                let here = self.at..self.at + sign.len();
                self.fault(here, || LatexFaultKind::OpenFormula);
                self.at += sign.len();
            }
            _ => self.open(Open::Formula(ends), sign.len()),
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
                    self.fault(self.at..self.at + all, || {
                        LatexFaultKind::OpenEnvironment(name.to_owned())
                    });
                    self.at = self.text.len();
                }
            }
            return;
        }
        self.open(Open::Environment(name), all);
    }

    fn end(&mut self, len: usize) {
        let Some((name, own)) = named(&self.rest()[len..]) else {
            self.at += len;
            return;
        };
        let here = self.at..self.at + len + own;
        self.at = here.end;
        match self.last() {
            Some((Open::Environment(open), from)) if open == name => {
                self.close();
                let bare = name.trim_end_matches('*');
                let formula = FORMULAS.iter().find(|(own, _)| *own == bare);
                if let Some((_, whole)) = formula {
                    let inner = if *whole {
                        from.start..here.end
                    } else {
                        from.end..here.start
                    };
                    self.piece(LatexPieceKind::Display, from.start..here.end, inner);
                } else if name == PICTURE {
                    let all = from.start..here.end;
                    self.piece(LatexPieceKind::Drawing, all.clone(), all);
                }
            }
            Some((Open::Environment(open), _)) => {
                // What is open stays so, unless the name belongs to something further out.
                if self.names.get(name).is_some_and(|count| *count > 0) {
                    while let Some(level) = self.close() {
                        if level.what == Open::Environment(name) {
                            break;
                        }
                    }
                }
                self.fault(here, || LatexFaultKind::OtherEnd {
                    open: open.to_owned(),
                    end: name.to_owned(),
                });
            }
            Some((Open::Brace, from)) => self.fault(from, || LatexFaultKind::OpenBrace),
            Some((Open::Formula(_), from)) => self.fault(from, || LatexFaultKind::OpenFormula),
            None => self.fault(here, || LatexFaultKind::LooseEnd(name.to_owned())),
        }
    }

    /// Goes past the arguments of a command that defines something.
    fn definition(&mut self, name: &str) {
        let begun = self.at - name.len() - 1;
        if self.ahead < self.at {
            let next = self.rest().find(['{', '\n']);
            self.ahead = next.map_or(self.text.len(), |next| self.at + next);
        }
        if self.text[self.ahead..].starts_with('{') {
            self.at = self.ahead;
        }
        let first = self.at;
        // How many arguments in braces there are; a name without braces is none of them.
        let bare = self.text[begun + 1 + name.len()..]
            .trim_start()
            .starts_with('\\');
        let mut more = match name {
            "tikzset" | "def" | "gdef" | "edef" | "xdef" => 1,
            "definecolor" | "newenvironment" | "renewenvironment" => 3,
            _ if bare => 1,
            _ => 2,
        };
        while more > 0 {
            let rest = self.rest();
            // As in `\tikzstyle{name}+=[…]`.
            let gap = rest.len() - rest.trim_start_matches([' ', '\t', '+', '=']).len();
            let Some(end) = self.group(self.at + gap) else {
                break;
            };
            let counts = name == "tikzstyle" || rest[gap..].starts_with('{');
            more -= usize::from(counts);
            self.at = end;
        }
        // Those within a picture are its own, and a picture in a command is another one.
        let own = self.names.get(PICTURE).is_some_and(|count| *count > 0);
        let all = &self.text[begun..self.at];
        let reads = self.at > first && !own && !name.ends_with("environment");
        if !reads || all.contains("\\begin{tikzpicture}") {
            return;
        }
        let all = match name {
            "gdef" | "xdef" => &mut self.found.global,
            _ => &mut self.found.defined,
        };
        all.push(begun..self.at);
    }

    /// `\tikz[…]{…}` or `\tikz[…] …;`, which is a drawing within a line.
    fn small_drawing(&mut self) {
        let begun = self.at - "\\tikz".len();
        let space = |at: usize| {
            let rest = &self.text[at..];
            at + rest.len() - rest.trim_start().len()
        };
        let mut at = space(self.at);
        if self.text[at..].starts_with('[') {
            let Some(end) = self.group(at) else {
                return;
            };
            at = space(end);
        }
        let body = self.text[at..].starts_with('{').then(|| self.group(at));
        let end = body.unwrap_or_else(|| self.path_end(at));
        if let Some(end) = end {
            self.at = end;
            self.piece(LatexPieceKind::Drawing, begun..end, begun..end);
        }
    }

    /// The byte after the `;` of a path that stands in the text, if it ends in its paragraph.
    fn path_end(&self, mut at: usize) -> Option<usize> {
        loop {
            at += self.text[at..].find([';', '{', '[', '}', '\\', '\n'])?;
            let rest = &self.text[at..];
            match rest.as_bytes()[0] {
                b';' => return Some(at + 1),
                b'{' | b'[' => at = self.group(at)?,
                b'\\' if matches!(command(&rest[1..]), "tikz" | "begin" | "end") => return None,
                b'\\' => at += 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
                b'\n' => {
                    let line = rest[1..].split('\n').next()?;
                    if line.trim().is_empty() {
                        return None;
                    }
                    at += 1;
                }
                _ => return None,
            }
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
                    let inner = short(&after[mark.len_utf8()..]);
                    Some(from + 2 * mark.len_utf8() + inner.find(mark)?)
                });
                self.at += end.unwrap_or(5);
            }
            _ => {
                self.at += 1 + name.len();
                if DEFINES.contains(&name) || LOOKS.contains(&name) {
                    self.definition(name);
                } else if name == "tikz" {
                    self.small_drawing();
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
                if matches!(self.last(), Some((Open::Brace, _))) {
                    self.close();
                } else {
                    self.fault(self.at..self.at + 1, || LatexFaultKind::LooseBrace);
                }
                self.at += 1;
            }
            b'$' if rest.starts_with("$$") && self.dollars.is_empty() => self.formula("$$", "$$"),
            b'$' => self.formula("$", "$"),
            _ => {
                self.at += 1;
                // A paragraph ends a formula within a line.
                let Some(level) = self.dollars.last().map(|at| &self.found.open[*at]) else {
                    return;
                };
                let from = level.at.clone();
                let line = self.rest().split('\n').next();
                if line.is_some_and(|line| line.trim().is_empty()) {
                    self.fault(from, || LatexFaultKind::OpenFormula);
                    while let Some(level) = self.close() {
                        if matches!(level.what, Open::Formula(_)) {
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn walk(text: &str) -> Found<'_> {
    let mut walk = Walk {
        text,
        at: 0,
        found: Found::default(),
        groups: OnceCell::new(),
        dollars: Vec::new(),
        names: HashMap::new(),
        ahead: 0,
    };
    while walk.at < text.len() {
        walk.step();
    }
    walk.found
}

/// What is set of a piece. Labels and numbers of a formula are spaces.
fn code(text: &str, piece: &Piece) -> String {
    let source = &text[piece.inner.clone()];
    if piece.kind == LatexPieceKind::Drawing {
        return source.to_owned();
    }
    let all = OnceCell::new();
    let (mut code, mut at) = (String::with_capacity(source.len()), 0);
    while let Some(next) = source[at..].find('\\') {
        let from = at + next;
        code.push_str(&source[at..from]);
        let name = command(&source[from + 1..]);
        let begin = from + 1 + name.len();
        if matches!(name, "label" | "tag") && source[begin..].starts_with('{') {
            let all = all.get_or_init(|| groups(source));
            let end = all.binary_search_by_key(&begin, |(from, _)| *from);
            at = end.map_or(source.len(), |found| all[found].1);
            code.extend(std::iter::repeat_n(' ', at - from));
        } else {
            at = match source[from + 1..].chars().next() {
                // A backslash behind a backslash begins no command.
                Some(sign) if name.is_empty() => from + 1 + sign.len_utf8(),
                _ => begin,
            };
            code.push_str(&source[from..at]);
        }
    }
    code.push_str(&source[at..]);
    code
}

/// The definitions of commands, styles and colors that count at the byte `at` of a source text, as
/// source. Those within another picture or a group that is closed do not.
#[cfg(feature = "drawings")]
pub(crate) fn definitions(text: &str, at: usize) -> String {
    let before = &text[..at];
    let found = walk(before);
    let mut all = found.defined;
    all.extend(found.global);
    all.sort_unstable_by_key(|place| place.start);
    let mut code = String::new();
    for place in all {
        code.push_str(&before[place]);
        code.push('\n');
    }
    code
}

/// The first place at which LaTeX will stop, as far as it can be seen without running it: brackets,
/// environments and formulas that stay open or end twice. `None` for a text above [`LATEX_SOURCE`].
pub fn check_latex(text: &str) -> Option<LatexFault> {
    if text.len() > LATEX_SOURCE {
        return None;
    }
    let found = walk(text);
    found.fault.or_else(|| {
        let level = found.open.into_iter().next_back()?;
        let at = level.at;
        let kind = match level.what {
            Open::Brace => LatexFaultKind::OpenBrace,
            Open::Environment(name) => LatexFaultKind::OpenEnvironment(name.to_owned()),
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
    let around = |piece: &Piece| piece.outer.start <= caret && caret <= piece.outer.end;
    // The outer one is complete, such as a drawing with a formula in it.
    let all = walk(text).pieces.into_iter().filter(around);
    let piece = all.max_by_key(|piece| piece.outer.len())?;
    Some(LatexPiece {
        kind: piece.kind,
        code: code(text, &piece),
        start: piece.inner.start,
        at: piece.outer,
    })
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
    for Level { what, at, .. } in found.open {
        match what {
            Open::Brace => {}
            Open::Formula(_) => within = Within::Formula(at.end),
            Open::Environment(name) => {
                let bare = name.trim_end_matches('*');
                if FORMULAS.iter().any(|(own, _)| *own == bare) {
                    within = Within::Formula(at.end);
                }
                names.push(name.to_owned());
            }
        }
    }
    (within, names)
}
