//! Finds the citations in a Markdown text.
//!
//! Two notations count: that of Pandoc, `[see @knuth84, p. 12; @lamport94]` and `@knuth84 [p. 12]`, and
//! the commands of LaTeX, `\cite[12]{knuth84}`. Code is left alone. The work grows with the length of
//! the text and not with its brackets.

use std::ops::Range;

/// Where a citation stands and what it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// In brackets, beside a sentence.
    Beside,
    /// As a part of the sentence: `Knuth (1984)`.
    Inside,
    /// The names alone.
    Names,
    /// The year alone.
    Year,
    /// Only in the list.
    Silent,
}

/// One work of a citation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Item<'a> {
    pub(super) key: &'a str,
    pub(super) before: &'a str,
    pub(super) after: &'a str,
    /// The names stand in the sentence already: `[-@knuth84]`.
    pub(super) year_only: bool,
}

/// A citation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Found<'a> {
    pub(super) span: Range<usize>,
    pub(super) form: Form,
    pub(super) items: Vec<Item<'a>>,
}

/// The names of the commands; those of natbib and of BibLaTeX.
fn command(name: &str) -> Option<Form> {
    Some(match name {
        "cite" | "citep" | "parencite" | "autocite" => Form::Beside,
        "citet" | "textcite" => Form::Inside,
        "citeauthor" => Form::Names,
        "citeyear" => Form::Year,
        "nocite" => Form::Silent,
        _ => return None,
    })
}

pub(super) fn in_key(c: char) -> bool {
    c.is_alphanumeric() || ":.#$%&-+?<>~/_".contains(c)
}

/// The key at the start of a text behind its `@`, and the length with braces around it.
fn key(text: &str) -> Option<(&str, usize)> {
    if let Some(inner) = text.strip_prefix('{') {
        let end = inner.find(['}', '{', '\n'])?;
        let whole = inner[end..].starts_with('}') && end > 0;
        return whole.then(|| (&inner[..end], end + 2));
    }
    if !text.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let end = text.find(|c| !in_key(c)).unwrap_or(text.len());
    // A sign at the end belongs to the sentence.
    let key = text[..end].trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_');
    Some((key, key.len()))
}

/// Whether a key may start behind this text: `a@b` is an address of mail.
pub(super) fn starts(before: &str) -> bool {
    let last = before.chars().next_back();
    last.is_none_or(|c| c.is_whitespace() || "([{\"'“„‘‚«»–—-*".contains(c))
}

/// One part of a citation in brackets.
fn item(part: &str) -> Option<Item<'_>> {
    let places = part.match_indices('@').map(|(at, _)| at);
    let mut found = places.filter(|&at| starts(&part[..at]));
    let at = found.find(|&at| key(&part[at + 1..]).is_some())?;
    let (key, length) = key(&part[at + 1..])?;
    let before = &part[..at];
    let shorter = before.strip_suffix('-');
    let year_only = shorter.is_some_and(|b| b.is_empty() || b.ends_with(char::is_whitespace));
    let before = if year_only {
        shorter.unwrap_or(before)
    } else {
        before
    };
    let after = part[at + 1 + length..].trim_start();
    Some(Item {
        key,
        before: before.trim(),
        after: after.strip_prefix(',').unwrap_or(after).trim(),
        year_only,
    })
}

/// The text in brackets that starts here, if none of them stands inside and no paragraph ends in it.
fn bracket(text: &str, open: char, close: char) -> Option<(&str, usize)> {
    let inner = text.strip_prefix(open)?;
    let end = inner.find([open, close, '`'])?;
    let content = &inner[..end];
    let whole = inner[end..].starts_with(close) && !ends_paragraph(content);
    whole.then_some((content, end + 2))
}

fn ends_paragraph(text: &str) -> bool {
    let mut lines = text.split('\n').skip(1);
    lines.any(|line| line.trim().is_empty())
}

/// `[…]` with citations.
fn brackets(text: &str) -> Option<(Vec<Item<'_>>, usize)> {
    let (content, length) = bracket(text, '[', ']')?;
    // The words of a link.
    if !content.contains('@') || text[length..].starts_with(['(', '[']) {
        return None;
    }
    let items: Option<Vec<_>> = content.split(';').map(item).collect();
    Some((items?, length))
}

/// `\cite[before][after]{keys}`, from behind the backslash.
fn latex(text: &str) -> Option<(Form, Vec<Item<'_>>, usize)> {
    let end = text.find(|c: char| !c.is_ascii_alphabetic())?;
    let form = command(&text[..end].to_ascii_lowercase())?;
    let mut at = end + usize::from(text[end..].starts_with('*'));
    let mut notes = Vec::new();
    while notes.len() < 2
        && let Some((note, length)) = bracket(&text[at..], '[', ']')
    {
        notes.push(note.trim());
        at += length;
    }
    let (keys, length) = bracket(&text[at..], '{', '}')?;
    at += length;
    let (before, after) = match notes[..] {
        [before, after] => (before, after),
        [after] => ("", after),
        _ => ("", ""),
    };
    let keys: Vec<&str> = keys
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .collect();
    let last = keys.len().checked_sub(1)?;
    let items = keys.iter().enumerate().map(|(at, key)| Item {
        key,
        before: if at == 0 { before } else { "" },
        after: if at == last { after } else { "" },
        year_only: false,
    });
    Some((form, items.collect(), at))
}

/// `@key` with a place in brackets behind it, from behind the `@`.
fn bare(text: &str) -> Option<(Item<'_>, usize)> {
    let (key, mut length) = key(text)?;
    let mut after = "";
    let rest = &text[length..];
    let gap = usize::from(rest.starts_with(' '));
    if let Some((note, more)) = bracket(&rest[gap..], '[', ']')
        && !note.contains('@')
        && !rest[gap + more..].starts_with(['(', '['])
        && !note.starts_with('^')
    {
        after = note.trim();
        length += gap + more;
    }
    let item = Item {
        key,
        before: "",
        after,
        year_only: false,
    };
    Some((item, length))
}

/// The longest row of backticks that starts code in a line.
const TICKS: usize = 8;

/// The parts of a text that are code of their own lines.
#[derive(Default)]
struct Blocks {
    /// The sign and the length of the open fence.
    fence: Option<(char, usize)>,
    /// Whether the last line was empty, a list goes on, and indented code goes on.
    blank: bool,
    list: bool,
    indented: bool,
}

impl Blocks {
    fn new() -> Blocks {
        Blocks {
            blank: true,
            ..Blocks::default()
        }
    }

    /// Whether a line is code or starts or ends it.
    fn is_code(&mut self, line: &str) -> bool {
        let inner = line.trim_start_matches([' ', '\t', '>']);
        let inner = inner.strip_prefix("- ").unwrap_or(inner).trim_start();
        let sign = inner.chars().next().filter(|c| matches!(c, '`' | '~'));
        let length = sign.map_or(0, |sign| inner.chars().take_while(|c| *c == sign).count());
        if let Some((open, least)) = self.fence {
            let ends = inner[length..].trim().is_empty();
            if sign == Some(open) && length >= least && ends {
                self.fence = None;
            }
            return true;
        }
        if let Some(sign) = sign
            && length >= 3
            && !(sign == '`' && inner[length..].contains('`'))
        {
            self.fence = Some((sign, length));
            self.indented = false;
            return true;
        }
        let was_blank = std::mem::replace(&mut self.blank, line.trim().is_empty());
        if self.blank {
            return self.indented;
        }
        let deep = line.starts_with("    ") || line.starts_with('\t');
        self.indented = deep && !self.list && (was_blank || self.indented);
        let start = line.trim_start();
        let number = start.trim_start_matches(|c: char| c.is_ascii_digit());
        let marker = ["- ", "* ", "+ "].iter().any(|m| start.starts_with(m))
            || number.len() < start.len() && (number.starts_with(". ") || number.starts_with(") "));
        if marker && !self.indented {
            self.list = true;
        } else if was_blank && !line.starts_with([' ', '\t']) {
            self.list = false;
        }
        self.indented
    }
}

/// The citations of a text in their order.
pub(super) fn citations(text: &str) -> Vec<Found<'_>> {
    let (mut out, mut blocks) = (Vec::new(), Blocks::new());
    // Paragraphs, headings and items together are read up to the next code.
    let (mut from, mut at) = (0, 0);
    for line in text.split_inclusive('\n') {
        if blocks.is_code(line) {
            inline(text, from..at, &mut out);
            from = at + line.len();
        }
        at += line.len();
    }
    inline(text, from..at, &mut out);
    out
}

/// How long code in a line is that starts here: a row of backticks, and the same row again before the
/// paragraph ends. The length of the row alone, if there is no second one.
fn code(text: &str, open: &mut [usize; TICKS + 1], here: usize) -> usize {
    let row = text.len() - text.trim_start_matches('`').len();
    // No second row was found up to there.
    if row > TICKS || here < open[row] {
        return row;
    }
    let mut at = row;
    while let Some(next) = text[at..].find(['`', '\n']) {
        at += next;
        let rest = &text[at..];
        if let Some(line) = rest.strip_prefix('\n') {
            let end = line.find('\n').unwrap_or(line.len());
            if line[..end].trim().is_empty() {
                break;
            }
            at += 1;
            continue;
        }
        let length = rest.len() - rest.trim_start_matches('`').len();
        at += length;
        if length == row {
            return at;
        }
    }
    open[row] = here + at.max(row);
    row
}

fn inline<'a>(whole: &'a str, range: Range<usize>, out: &mut Vec<Found<'a>>) {
    let end = range.end;
    let text = &whole[..end];
    let (mut at, mut open) = (range.start, [0; TICKS + 1]);
    while let Some(next) = text[at..].find(['`', '\\', '[', '@']) {
        at += next;
        let rest = &text[at..];
        let sign = rest.as_bytes()[0];
        let (form, items, length) = match sign {
            b'`' => {
                at += code(rest, &mut open, at);
                continue;
            }
            b'\\' => match latex(&rest[1..]) {
                Some((form, items, length)) => (form, items, length + 1),
                None => {
                    // The sign behind it means itself.
                    let next = rest[1..].chars().next().filter(char::is_ascii_punctuation);
                    at += 1 + next.map_or(0, char::len_utf8);
                    continue;
                }
            },
            b'[' => match brackets(rest) {
                // What stands in the words of a link is no citation.
                None if let Some((_, length)) = bracket(rest, '[', ']')
                    && rest[length..].starts_with('(') =>
                {
                    at += length;
                    continue;
                }
                Some((items, length)) => (Form::Beside, items, length),
                None => {
                    at += 1;
                    continue;
                }
            },
            _ => match bare(&rest[1..]).filter(|_| starts(&text[..at])) {
                Some((item, length)) => (Form::Inside, vec![item], length + 1),
                None => {
                    at += 1;
                    continue;
                }
            },
        };
        out.push(Found {
            span: at..at + length,
            form,
            items,
        });
        at += length;
    }
}
