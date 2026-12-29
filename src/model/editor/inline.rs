//! Signs around words: bold, italic, struck out and code.

use std::ops::Range;

use super::change::Edits;
use super::spans::{Span, spans};

/// One kind of sign around words, from the inside out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layer {
    sign: u8,
    count: usize,
}

/// What a sign says about the words in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Bold,
    Italic,
    Struck,
    Code,
    /// A link; the words in it are its label.
    Link,
    /// A picture. It has no words: what stands in it is its description and address.
    Image,
    /// An address that stands for itself.
    Address,
}

impl Style {
    /// The sign on each side of words, except of code.
    fn sign(self) -> &'static str {
        match self {
            Style::Bold => "**",
            Style::Italic => "*",
            Style::Struck => "~~",
            Style::Code => "`",
            Style::Link | Style::Image | Style::Address => "",
        }
    }

    fn held_by(self, layer: Layer) -> bool {
        let star = matches!(layer.sign, b'*' | b'_');
        match self {
            Style::Bold => star && layer.count >= 2,
            Style::Italic => star && layer.count % 2 == 1,
            Style::Struck => layer.sign == b'~',
            Style::Code => layer.sign == b'`',
            Style::Link | Style::Image | Style::Address => false,
        }
    }
}

fn is_sign(b: u8) -> bool {
    matches!(b, b'*' | b'_' | b'~' | b'`')
}

/// Words with the signs around them.
pub(super) struct Words {
    /// The words without signs.
    pub(super) core: Range<usize>,
    /// Where the words of the line are.
    line: Range<usize>,
    spans: Vec<Span>,
    /// Signs that stand around no words yet.
    layers: Vec<Layer>,
}

/// Replacements in a line, in the bytes of the whole text.
type Changes = Vec<(Range<usize>, String)>;

/// Whether the ranges have a byte in common.
fn meet(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn holds(outer: &Range<usize>, inner: &Range<usize>) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

fn both(a: &Range<usize>, b: &Range<usize>) -> Range<usize> {
    a.start.min(b.start)..a.end.max(b.end)
}

impl Words {
    /// Reads the signs that say how `range` of the line `line` looks.
    pub(super) fn read(text: &str, range: &Range<usize>, line: &Range<usize>) -> Words {
        let spans = spans(text, line);
        let signs = |span: &Span| {
            [
                span.outer.start..span.inner.start,
                span.inner.end..span.outer.end,
            ]
        };
        let marked = spans.iter().filter(|span| !span.whole());
        let signs: Vec<_> = marked.flat_map(signs).collect();
        let mut core = range.clone();
        // Signs and spaces at the edges are no words. Beside a space a sign would be a letter.
        let mut before = None;
        while core.start < core.end && before.as_ref() != Some(&core) {
            before = Some(core.clone());
            for sign in &signs {
                if sign.contains(&core.start) {
                    core.start = sign.end;
                }
                if sign.start < core.end && core.end <= sign.end {
                    core.end = sign.start;
                }
            }
            if core.start < core.end {
                let words = &text[core.clone()];
                let (front, back) = (words.trim_start().len(), words.trim_end().len());
                core = core.end - front..core.start + back;
            }
        }
        if core.start >= core.end {
            core = range.clone();
        }
        let layers = if core.is_empty() {
            empty_layers(text, core.start, line)
        } else {
            Vec::new()
        };
        Words {
            core,
            line: line.clone(),
            spans,
            layers,
        }
    }

    /// Whether signs around `range` would destroy a link or picture, or change where it leads.
    fn breaks(&self, range: &Range<usize>, style: Style) -> bool {
        self.spans.iter().any(|span| {
            let (outer, inner) = (&span.outer, &span.inner);
            let met = if range.is_empty() {
                outer.start < range.start && range.start < outer.end
            } else {
                meet(range, outer)
            };
            met && match span.style {
                // In bold words a picture is only its description.
                Style::Image => true,
                Style::Address => range.is_empty() || style == Style::Code,
                Style::Link => {
                    !holds(inner, range) && (style == Style::Code || !holds(range, outer))
                }
                _ => false,
            }
        })
    }

    /// Whether the words are part of the address of a link.
    fn hidden(&self) -> bool {
        let mut links = self.spans.iter().filter(|span| span.style == Style::Link);
        links.any(|span| {
            let behind = span.inner.end..span.outer.end;
            holds(&behind, &self.core)
                && self.core.start > behind.start
                && self.core.start < behind.end
        })
    }

    pub(super) fn has(&self, style: Style) -> bool {
        self.holding(style).next().is_some() || self.layers.iter().any(|l| style.held_by(*l))
    }

    /// The spans of this style that all of the words are in.
    fn holding(&self, style: Style) -> impl Iterator<Item = &Span> {
        let of = self.spans.iter().filter(move |span| span.style == style);
        of.filter(|span| holds(&span.inner, &self.core))
    }

    /// The least range around the words that signs may stand around: it cuts no other span and lies
    /// in no code. A span of `style` that it touches is part of it, and so are, if `outside` is
    /// set, the signs that stand right around it.
    fn around(&self, style: Style, outside: bool) -> Range<usize> {
        let mut out = self.core.clone();
        loop {
            let mut next = out.clone();
            for span in &self.spans {
                let outer = &span.outer;
                let cut = meet(&next, outer)
                    && !holds(&next, outer)
                    && (!holds(&span.inner, &next)
                        || (span.style == Style::Code && style != Style::Code));
                let same = outside && !span.whole() && span.inner == next && !next.is_empty();
                let beside = span.style == style
                    && (outer.end == next.start || outer.start == next.end)
                    && !next.is_empty();
                if cut || same || beside {
                    next = both(&next, outer);
                }
            }
            if next == out {
                return out;
            }
            out = next;
        }
    }

    pub(super) fn add(&self, text: &str, style: Style, edits: &mut Edits) {
        if !self.layers.is_empty() {
            let width: usize = self.layers.iter().map(|l| l.count).sum();
            let sign = style.sign();
            edits.insert(self.core.start - width, sign);
            edits.insert(self.core.end + width, sign);
            return;
        }
        // Signs of several styles stand next to each other, code innermost. Before a letter only
        // one order may be readable.
        let orders = [style != Style::Code, style == Style::Code];
        let out = orders.map(|outside| self.signs(text, style, outside));
        if self.hidden() || out.iter().all(Option::is_none) {
            return;
        }
        let works = |out: &&Changes| self.core.is_empty() || self.works(text, out, style, true);
        if let Some(out) = out.iter().flatten().find(works) {
            edits.extend(out.clone());
        }
    }

    /// What gives the words this style.
    fn signs(&self, text: &str, style: Style, outside: bool) -> Option<Changes> {
        let range = self.around(style, outside);
        if self.breaks(&range, style) {
            return None;
        }
        let mut out = Changes::new();
        for span in &self.spans {
            // Code has no signs in it but its own.
            let gone = span.style == style || (style == Style::Code && !span.whole());
            if gone && holds(&range, &span.outer) {
                out.push((span.outer.start..span.inner.start, String::new()));
                out.push((span.inner.end..span.outer.end, String::new()));
            }
        }
        let (open, close) = match style {
            Style::Code => code_signs(&after(text, &range, &out)),
            _ => (style.sign().to_owned(), style.sign().to_owned()),
        };
        out.push((range.start..range.start, open));
        out.push((range.end..range.end, close));
        Some(out)
    }

    pub(super) fn remove(&self, text: &str, style: Style, edits: &mut Edits) {
        if let Some(at) = self.layers.iter().position(|l| style.held_by(*l)) {
            let inside: usize = self.layers[..at].iter().map(|l| l.count).sum();
            let gone = match style {
                Style::Bold => 2,
                Style::Italic => 1,
                _ => self.layers[at].count,
            };
            let (left, right) = (self.core.start - inside, self.core.end + inside);
            edits.replace(left - gone..left, "");
            edits.replace(right..right + gone, "");
            return;
        }
        let mut whole = Changes::new();
        let mut parted = Changes::new();
        for span in self.holding(style) {
            let signs = [
                span.outer.start..span.inner.start,
                span.inner.end..span.outer.end,
            ];
            whole.extend(signs.iter().map(|sign| (sign.clone(), String::new())));
            self.part(text, span, &mut parted);
        }
        // Between some letters a sign would be read as a letter. Then all of the words lose it.
        if self.works(text, &parted, style, false) {
            edits.extend(parted);
        } else if self.works(text, &whole, style, false) {
            edits.extend(whole);
        }
    }

    /// Takes the words out of a span, so that what stands before and after them keeps its style.
    fn part(&self, text: &str, span: &Span, out: &mut Changes) {
        let mut range = self.core.clone();
        for other in &self.spans {
            if holds(&span.inner, &other.outer) && (meet(&range, &other.outer)) {
                let cut = !holds(&range, &other.outer) && !holds(&other.inner, &range);
                if cut || other.link() || other.inner == range {
                    range = both(&range, &other.outer);
                }
            }
        }
        let left = text[span.inner.start..range.start].trim_end().len();
        let right = text[range.end..span.inner.end].trim_start().len();
        let own = &text[span.outer.start..span.inner.start];
        // Beside a letter `_` is a letter too.
        let sign = own.replace('_', "*");
        let mut edge = |keep: bool, old: Range<usize>, new: usize| {
            if keep {
                out.push((old, sign.clone()));
                out.push((new..new, sign.clone()));
            } else {
                out.push((old, String::new()));
            }
        };
        edge(
            left > 0,
            span.outer.start..span.inner.start,
            span.inner.start + left,
        );
        edge(
            right > 0,
            span.inner.end..span.outer.end,
            span.inner.end - right,
        );
    }

    /// Whether the words have the style or not after these changes, and no sign became a letter.
    /// Beside some letters and signs, a sign cannot begin or end anything.
    fn works(&self, text: &str, changes: &Changes, style: Style, on: bool) -> bool {
        let line = after(text, &self.line, changes);
        // Where a place is afterwards: behind or before what comes in there.
        let moved = |at: usize, behind: bool| {
            // With the start of the line, so that nothing falls below zero.
            let mut out = at;
            for (gone, new) in changes {
                if gone.start < at || (gone.start == at && behind) {
                    out += new.len();
                    out -= gone.end.min(at) - gone.start;
                }
            }
            out - self.line.start
        };
        let core = moved(self.core.start, true)..moved(self.core.end, self.core.is_empty());
        let new = spans(&line, &(0..line.len()));
        let has = new
            .iter()
            .any(|s| s.style == style && holds(&s.inner, &core));
        // What leaves code is read anew, so its signs may say something now.
        let read = style == Style::Code && !on;
        has == on && (read || plain(&line) == plain(&text[self.line.clone()]))
    }
}

/// A part of the text with these changes in it.
fn after(text: &str, range: &Range<usize>, changes: &Changes) -> String {
    let mut changes: Vec<_> = changes.iter().collect();
    changes.sort_by_key(|(range, _)| (range.start, range.end));
    let mut out = String::new();
    let mut at = range.start;
    for (gone, new) in changes {
        if gone.start < range.start || gone.end > range.end {
            continue;
        }
        out.push_str(&text[at..gone.start.max(at)]);
        out.push_str(new);
        at = at.max(gone.end);
    }
    out.push_str(&text[at..range.end]);
    out
}

/// The words of a line without its signs.
fn plain(line: &str) -> String {
    let mut gone = Changes::new();
    // The signs of links stay, so that a lost link is seen.
    let all = spans(line, &(0..line.len()));
    for span in all.iter().filter(|span| !span.link()) {
        gone.push((span.outer.start..span.inner.start, String::new()));
        gone.push((span.inner.end..span.outer.end, String::new()));
    }
    after(line, &(0..line.len()), &gone)
}

/// The signs that make `words` code, whatever signs are in them.
fn code_signs(words: &str) -> (String, String) {
    let longest = words.split(|c| c != '`').map(str::len).max();
    let sign = "`".repeat(longest.unwrap_or_default() + 1);
    let space = if words.starts_with('`') || words.ends_with('`') {
        " "
    } else {
        ""
    };
    (format!("{sign}{space}"), format!("{space}{sign}"))
}

/// The signs on both sides of a caret, as they stand after a button was pressed between words.
fn empty_layers(text: &str, at: usize, line: &Range<usize>) -> Vec<Layer> {
    let bytes = text.as_bytes();
    let mut layers = Vec::new();
    let (mut from, mut to) = (at, at);
    while from > line.start && to < line.end {
        let sign = bytes[from - 1];
        if !is_sign(sign) || bytes[to] != sign {
            break;
        }
        let left = bytes[line.start..from].iter().rev();
        let left = left.take_while(|b| **b == sign).count();
        let right = bytes[to..line.end].iter().take_while(|b| **b == sign);
        let right = right.count();
        let count = left.min(right);
        layers.push(Layer { sign, count });
        (from, to) = (from - count, to + count);
        if left != right {
            break;
        }
    }
    layers
}

/// The word that a caret touches; empty between two spaces.
pub(super) fn word_at(text: &str, at: usize) -> Range<usize> {
    let part = |c: char| c.is_alphanumeric() || c == '\'' || c == '’';
    let before = text[..at].chars().rev().take_while(|c| part(*c));
    let after = text[at..].chars().take_while(|c| part(*c));
    let start = at - before.map(char::len_utf8).sum::<usize>();
    start..at + after.map(char::len_utf8).sum::<usize>()
}
