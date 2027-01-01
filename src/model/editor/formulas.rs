//! Formulas within the words of a text (`block-editor`): where they stand, and which signs must be
//! written so that a reader does not take words for one.
//!
//! A formula stands in the text as it is written, with its dollar signs, so that every key and
//! every place in it works as in other words. `\$` in the text is a dollar sign that opens nothing.

use std::ops::Range;

use super::rich::{RichText, StyledRange, TextStyle};
use crate::model::math::{MathPart, math_parts};

impl RichText {
    /// The formulas in the text with the signs around them, such as `$a_1$`; none of them is code
    /// or goes over two lines.
    ///
    /// ```
    /// # use rune_kit_extended::model::editor::RichText;
    /// assert_eq!(RichText::new("Let $a_1$ cost $5.").formulas(), [4..9]);
    /// ```
    pub fn formulas(&self) -> Vec<Range<usize>> {
        let text = self.text();
        if !text.contains(['$', '\\']) {
            return Vec::new();
        }
        let codes = self.codes();
        let hidden = hide(text, &codes);
        let (mut out, mut from) = (Vec::new(), 0);
        for line in hidden.split('\n') {
            let mut at = 0;
            for part in math_parts(line) {
                let (source, tex) = match part {
                    MathPart::Words(words) => (words, None),
                    MathPart::Formula { tex, source, .. } => (source, Some(tex)),
                };
                // The backslash of `\$` is in no part.
                at += usize::from(!line[at..].starts_with(source));
                let range = at..at + source.len();
                at = range.end;
                let whole = from + range.start..from + range.end;
                if tex.is_some_and(|tex| stands(line, range, tex)) && !touches(&codes, &whole) {
                    out.push(whole);
                }
            }
            from += line.len() + 1;
        }
        out
    }

    fn codes(&self) -> Vec<Range<usize>> {
        let codes = self.styles().iter().filter(|s| s.style == TextStyle::Code);
        codes.map(|s| s.range.clone()).collect()
    }

    /// The same words after Markdown was read, where only `known` are formulas: what looks like
    /// another one gets the signs that say that it is none.
    pub(crate) fn with_formulas(self, known: &[Range<usize>]) -> RichText {
        if !self.text().contains(['$', '\\']) {
            return self;
        }
        let mut known = known.to_vec();
        // In what was read a backslash is one, so one before a dollar sign is doubled.
        let hidden = hide(self.text(), &self.codes());
        let escaped = |at: usize| {
            let before = hidden[..at].bytes().rev();
            before.take_while(|b| *b == b'\\').count() % 2 == 1
        };
        let literal = dollars(&hidden, &known);
        let literal = literal.iter().filter(|d| d.escaped && !d.within);
        let mut signs: Vec<_> = literal.map(|d| d.at).collect();
        let starts = known.iter().map(|k| k.start);
        signs.extend(starts.filter(|&at| escaped(at)));
        let mut out = self.with_signs(signs, &mut known);
        if out.formulas() == known {
            return out;
        }
        // So is one before a bracket that would open a formula.
        let hidden = hide(out.text(), &out.codes());
        let mut signs = Vec::new();
        let mut run = 0;
        for (at, byte) in hidden.bytes().enumerate() {
            if matches!(byte, b'(' | b'[')
                && run % 2 == 1
                && known.binary_search_by(|k| order(k, at)).is_err()
            {
                signs.push(at);
            }
            run = if byte == b'\\' { run + 1 } else { 0 };
        }
        out = out.with_signs(signs, &mut known);
        if out.formulas() == known {
            return out;
        }
        let hidden = hide(out.text(), &out.codes());
        let signs = openers(&hidden, &dollars(&hidden, &known), false, &[]);
        out.with_signs(signs, &mut known)
    }

    /// The text with a backslash before each of these places; the ranges move along.
    fn with_signs(self, mut places: Vec<usize>, ranges: &mut [Range<usize>]) -> RichText {
        if places.is_empty() {
            return self;
        }
        places.sort_unstable();
        let text = self.text();
        let mut out = String::with_capacity(text.len() + places.len());
        let mut from = 0;
        for &at in &places {
            out.push_str(&text[from..at]);
            out.push('\\');
            from = at;
        }
        out.push_str(&text[from..]);
        let moved = |at: usize| at + places.partition_point(|&place| place < at);
        for range in ranges {
            // The sign before the start is not part of it.
            range.start = moved(range.start + 1) - 1;
            range.end = moved(range.end);
        }
        let styles = self.styles().iter().map(|s| StyledRange {
            range: moved(s.range.start)..moved(s.range.end),
            style: s.style.clone(),
        });
        let styles = styles.collect();
        RichText::with_styles(out, styles)
    }
}

/// Whether a range holds a place, for a search in ordered ones.
fn order(range: &Range<usize>, at: usize) -> std::cmp::Ordering {
    if range.end <= at {
        std::cmp::Ordering::Less
    } else if range.start > at {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

/// The text with dots instead of its code, in which no sign counts.
fn hide(text: &str, codes: &[Range<usize>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for code in codes {
        out.push_str(&text[from..code.start]);
        out.extend(
            text[code.clone()]
                .bytes()
                .map(|b| if b == b'\n' { '\n' } else { '.' }),
        );
        from = code.end;
    }
    out.push_str(&text[from..]);
    out
}

fn touches(ranges: &[Range<usize>], range: &Range<usize>) -> bool {
    let next = ranges.partition_point(|r| r.end <= range.start);
    ranges.get(next).is_some_and(|r| r.start < range.end)
}

/// Whether readers of Markdown see the formula too. They are stricter with a dollar sign beside a
/// letter, as in `US$5-$x`.
fn stands(line: &str, range: Range<usize>, tex: &str) -> bool {
    // Code, a link and a tag count more, and `\)` ends a formula that is written with it.
    if ["`", "](", "\\)"].iter().any(|sign| tex.contains(sign))
        || is_tag(&line[range.start..], tex.len())
    {
        return false;
    }
    // Such a backslash belongs to the sign that seems to close it.
    if tex.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1 {
        return false;
    }
    let word = |c: char| c.is_ascii_alphanumeric();
    match line.as_bytes().get(range.start..range.start + 2) {
        Some(b"$$") => !tex.contains('$'),
        Some([b'$', _]) => {
            !line[..range.start].ends_with(word)
                && !line[range.end..].starts_with(|c| word(c) || c == '_')
        }
        _ => true,
    }
}

/// Whether a tag or address between `<` and `>` begins before this place, which counts more than a
/// formula.
fn is_tag(text: &str, before: usize) -> bool {
    // Looking further would read the rest of the line again for each formula.
    let bytes = text.bytes().take(before).enumerate();
    let mut starts = bytes.filter(|(_, byte)| *byte == b'<').map(|(at, _)| at);
    starts.any(|at| {
        let name = &text[at + 1..];
        let end = name.find(|c: char| c == '>' || c == '<' || c.is_whitespace());
        name.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
            && end.is_some_and(|end| name[end..].starts_with('>'))
    })
}

/// A dollar sign of a text.
struct Dollar {
    at: usize,
    /// Whether an odd number of backslashes stands before it.
    escaped: bool,
    /// Whether it belongs to a formula.
    within: bool,
}

fn dollars(text: &str, formulas: &[Range<usize>]) -> Vec<Dollar> {
    let mut out = Vec::new();
    let mut run = 0;
    for (at, byte) in text.bytes().enumerate() {
        if byte == b'$' {
            out.push(Dollar {
                at,
                escaped: run % 2 == 1,
                within: formulas.binary_search_by(|f| order(f, at)).is_ok(),
            });
        }
        run = if byte == b'\\' { run + 1 } else { 0 };
    }
    out
}

/// The dollar signs of no formula that a reader could take for the start of one, the last first.
/// `escapes` says whether a backslash before one takes its meaning away, and `edges` are the places
/// where a sign for a style may stand, which counts as a letter beside a dollar sign.
fn openers(text: &str, dollars: &[Dollar], escapes: bool, edges: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    let edge = |from: usize, to: usize| {
        let first = edges.partition_point(|&at| at < from);
        edges.get(first).is_some_and(|&at| at <= to)
    };
    // Whether there is a next one that could end a formula and gets no backslash.
    let mut closes = false;
    for dollar in dollars.iter().rev() {
        let at = dollar.at;
        if dollar.escaped && (escapes || dollar.within) {
            continue;
        }
        let rest = &text[at + 1..];
        let gap = rest.len() - rest.trim_start().len();
        let starts = !rest.is_empty() && (gap == 0 || edge(at + 1, at + 1 + gap));
        if !dollar.within && ((closes && starts) || alone(text, at)) {
            out.push(at);
            continue;
        }
        let before = text[..at].trim_end().len();
        closes = before > 0 && (before == at || edge(before, at));
    }
    out
}

/// Whether nothing but this dollar sign, or two of them, stands on the line: that opens a formula
/// of several lines.
fn alone(text: &str, at: usize) -> bool {
    let mut signs = 1;
    let mut goes_on = |c: char| {
        signs += usize::from(c == '$');
        matches!(c, '$' | ' ' | '\t') && signs <= 2
    };
    let before = text[..at].trim_end_matches(&mut goes_on);
    let after = text[at + 1..].trim_start_matches(&mut goes_on);
    (before.is_empty() || before.ends_with('\n')) && (after.is_empty() || after.starts_with('\n'))
}

/// How the words of a text are written: its formulas as they stand, and which signs say that a
/// dollar sign is one.
#[derive(Default)]
pub(super) struct Written {
    formulas: Vec<Range<usize>>,
    /// The dollar signs that need a backslash.
    signs: Vec<usize>,
    /// The backslashes that are one already.
    signs_there: Vec<usize>,
    brackets: bool,
}

impl Written {
    /// Finds them, and the styles, which begin and end beside a formula and not in it.
    pub(super) fn new(text: &RichText) -> (Written, Vec<StyledRange>) {
        let words = text.text();
        if !words.contains(['$', '\\']) {
            return (Written::default(), text.styles().to_vec());
        }
        let mut out = Written {
            formulas: text.formulas(),
            ..Written::default()
        };
        out.brackets = out
            .formulas
            .iter()
            .any(|f| words[f.clone()].contains("\\]"));
        let hidden = hide(words, &text.codes());
        let dollars = dollars(&hidden, &out.formulas);
        let there = dollars.iter().filter(|d| d.escaped && !d.within);
        out.signs_there = there.map(|d| d.at - 1).collect();
        let edges = text.styles().iter();
        let mut edges: Vec<_> = edges.flat_map(|s| [s.range.start, s.range.end]).collect();
        edges.sort_unstable();
        out.signs = openers(&hidden, &dollars, true, &edges);
        out.signs.reverse();
        // A backslash stays beside its dollar sign.
        let beside = |at: usize| {
            let parted = at > 0 && out.is_sign(at - 1);
            if parted { at - 1 } else { at }
        };
        let inside = |at: usize| {
            let found = out.formulas.binary_search_by(|f| order(f, at));
            let found = found.ok().map(|i| &out.formulas[i]);
            found.filter(|f| f.start < at)
        };
        let styles = text.styles().iter().filter_map(|s| {
            let start = inside(s.range.start).map_or(beside(s.range.start), |f| f.end);
            let end = inside(s.range.end).map_or(beside(s.range.end), |f| f.start);
            (start < end).then(|| StyledRange {
                range: start..end,
                style: s.style.clone(),
            })
        });
        let styles = styles.collect();
        (out, styles)
    }

    /// Whether a formula holds `\]`.
    pub(super) fn brackets(&self) -> bool {
        self.brackets
    }

    /// The end of the formula that begins here.
    pub(super) fn formula(&self, at: usize) -> Option<usize> {
        let found = self.formulas.binary_search_by_key(&at, |f| f.start);
        found.ok().map(|i| self.formulas[i].end)
    }

    /// Whether the dollar sign here needs a backslash.
    pub(super) fn needs_sign(&self, at: usize) -> bool {
        self.signs.binary_search(&at).is_ok()
    }

    /// Whether the backslash here says that the dollar sign behind it is one.
    pub(super) fn is_sign(&self, at: usize) -> bool {
        self.signs_there.binary_search(&at).is_ok()
    }
}
