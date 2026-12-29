//! Which words of a line stand between which signs. The rules are those of CommonMark for emphasis;
//! what a document means is still decided by the reader of the preview.

use std::ops::Range;

use super::inline::Style;
use super::links::links;
use super::source::code_spans;

/// Words between two signs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Span {
    pub(super) style: Style,
    /// With the signs.
    pub(super) outer: Range<usize>,
    /// Without them.
    pub(super) inner: Range<usize>,
}

impl Span {
    /// Whether it is a link of any kind.
    pub(super) fn link(&self) -> bool {
        matches!(self.style, Style::Link | Style::Image | Style::Address)
    }

    /// Whether signs can stand around all of it only.
    pub(super) fn whole(&self) -> bool {
        matches!(self.style, Style::Image | Style::Address)
    }
}

/// The most runs of signs in one line that are matched with each other.
const RUNS: usize = 400;

/// A row of the same sign.
struct Run {
    sign: u8,
    /// What of it has no partner yet.
    rest: Range<usize>,
    /// How long it was at first.
    count: usize,
    opens: bool,
    closes: bool,
}

/// The spans in the part `line` of a text, those outside before those within them. Signs that go
/// over the end of a line have none.
pub(super) fn spans(text: &str, line: &Range<usize>) -> Vec<Span> {
    let mut out = code(text, line);
    let links = links(text, line, &mut out);
    let labels: Vec<_> = links
        .iter()
        .filter(|link| link.style == Style::Link)
        .collect();
    out.extend(links.iter().cloned());
    out.sort_by_key(|span| (span.outer.start, usize::MAX - span.outer.end));
    let mut found = Vec::new();
    // Signs in a label have their partner there, too.
    pairs(text, line, line, &out, &mut found);
    for label in labels {
        let from = out.partition_point(|span| span.outer.start < label.inner.start);
        pairs(text, line, &label.inner, &out[from..], &mut found);
    }
    out.append(&mut found);
    out.sort_by_key(|span| (span.outer.start, usize::MAX - span.outer.end));
    out
}

/// Matches the signs in the `part` of a line with each other, except those in the `holes`.
fn pairs(
    text: &str,
    line: &Range<usize>,
    part: &Range<usize>,
    holes: &[Span],
    out: &mut Vec<Span>,
) {
    let mut open: Vec<Run> = Vec::new();
    for mut run in runs(text, line, part, holes) {
        while run.closes && !run.rest.is_empty() {
            let Some(at) = open.iter().rposition(|other| fits(other, &run)) else {
                break;
            };
            // What opened in between has no partner.
            open.truncate(at + 1);
            let other = &mut open[at];
            let count = match run.sign {
                b'~' => run.rest.len(),
                _ => 1 + usize::from(run.rest.len() >= 2 && other.rest.len() >= 2),
            };
            let style = match (run.sign, count) {
                (b'~', _) => Style::Struck,
                (_, 1) => Style::Italic,
                _ => Style::Bold,
            };
            out.push(Span {
                style,
                outer: other.rest.end - count..run.rest.start + count,
                inner: other.rest.end..run.rest.start,
            });
            other.rest.end -= count;
            run.rest.start += count;
            if other.rest.is_empty() {
                open.pop();
            }
        }
        if run.opens && !run.rest.is_empty() {
            open.push(run);
        }
    }
}

/// Inline code of the line. Its padding spaces belong to its signs.
fn code(text: &str, line: &Range<usize>) -> Vec<Span> {
    let mut out = Vec::new();
    code_spans(&text[line.clone()], |found| {
        let outer = line.start + found.start..line.start + found.end;
        let whole = &text[outer.clone()];
        let sign = whole.bytes().take_while(|b| *b == b'`').count();
        let words = &whole[sign..whole.len() - sign];
        let padded = words.starts_with(' ') && words.ends_with(' ') && !words.trim().is_empty();
        let sign = sign + usize::from(padded);
        out.push(Span {
            style: Style::Code,
            inner: outer.start + sign..outer.end - sign,
            outer,
        });
    });
    out
}

fn fits(open: &Run, close: &Run) -> bool {
    if open.sign != close.sign {
        return false;
    }
    if open.sign == b'~' {
        return open.rest.len() == close.rest.len();
    }
    let inside = open.closes || close.opens;
    let thirds = open.count.is_multiple_of(3) && close.count.is_multiple_of(3);
    !inside || !(open.count + close.count).is_multiple_of(3) || thirds
}

/// The runs of signs in the `part` of a line, outside the holes, that could stand around words.
fn runs(text: &str, line: &Range<usize>, part: &Range<usize>, holes: &[Span]) -> Vec<Run> {
    let bytes = text.as_bytes();
    let mut holes = holes.iter().peekable();
    let mut out = Vec::new();
    let mut at = part.start;
    while at < part.end && out.len() < RUNS {
        if let Some(span) = holes.next_if(|span| span.outer.start <= at) {
            at = at.max(span.outer.end);
            continue;
        }
        let sign = bytes[at];
        if sign == b'\\' {
            at += 1;
            // The sign behind it is a letter.
            at += usize::from(at < part.end && bytes[at].is_ascii_punctuation());
            continue;
        }
        if !matches!(sign, b'*' | b'_' | b'~') {
            at += 1;
            continue;
        }
        let same = bytes[at..part.end].iter().take_while(|b| **b == sign);
        let range = at..at + same.count();
        at = range.end;
        let before = text[line.start..range.start].chars().next_back();
        let after = text[range.end..line.end].chars().next();
        let (opens, closes) = sides(sign, before, after);
        if (opens || closes) && (sign != b'~' || range.len() <= 2) {
            out.push(Run {
                sign,
                count: range.len(),
                rest: range,
                opens,
                closes,
            });
        }
    }
    out
}

/// Whether a run between these letters can stand before words, and behind them.
fn sides(sign: u8, before: Option<char>, after: Option<char>) -> (bool, bool) {
    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
    let mark = |c: Option<char>| c.is_some_and(|c| !c.is_alphanumeric() && !c.is_whitespace());
    let left = !space(after) && (!mark(after) || space(before) || mark(before));
    let right = !space(before) && (!mark(before) || space(after) || mark(after));
    if sign == b'_' {
        (
            left && (!right || mark(before)),
            right && (!left || mark(after)),
        )
    } else {
        (left, right)
    }
}
