//! Signs around words: bold, italic, struck out and code.

use std::ops::Range;

use super::change::Edits;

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
}

impl Style {
    fn held_by(self, layer: Layer) -> bool {
        let star = matches!(layer.sign, b'*' | b'_');
        match self {
            Style::Bold => star && layer.count >= 2,
            Style::Italic => star && layer.count % 2 == 1,
            Style::Struck => layer.sign == b'~',
            Style::Code => layer.sign == b'`',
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
    layers: Vec<Layer>,
}

impl Words {
    /// Reads the signs around and at the edges of `range`, but none outside `line`.
    pub(super) fn read(text: &str, range: &Range<usize>, line: &Range<usize>) -> Words {
        let bytes = text.as_bytes();
        let mut core = range.clone();
        // Signs that are selected with the words belong to the layers.
        while core.len() >= 3
            && is_sign(bytes[core.start])
            && bytes[core.start] == bytes[core.end - 1]
        {
            core = core.start + 1..core.end - 1;
        }
        let mut layers = Vec::new();
        let (mut from, mut to) = (core.start, core.end);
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
            // An `_` within a word is a letter.
            let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let before = letter(text[line.start..from - count].chars().next_back());
            if sign == b'_' && (before || letter(text[to + count..line.end].chars().next())) {
                break;
            }
            layers.push(Layer { sign, count });
            (from, to) = (from - count, to + count);
            if left != right {
                break;
            }
        }
        Words { core, layers }
    }

    pub(super) fn has(&self, style: Style) -> bool {
        self.layers.iter().any(|layer| style.held_by(*layer))
    }

    /// How many bytes of signs stand on each side within the first `layers`.
    fn width(&self, layers: usize) -> usize {
        self.layers[..layers].iter().map(|l| l.count).sum()
    }

    pub(super) fn add(&self, text: &str, style: Style, edits: &mut Edits) {
        let sign = match style {
            Style::Bold => "**",
            Style::Italic => "*",
            Style::Struck => "~~",
            Style::Code => return self.add_code(text, edits),
        };
        // In code every sign is a letter, so the others stand outside.
        let width = self.width(self.layers.len());
        edits.insert(self.core.start - width, sign);
        edits.insert(self.core.end + width, sign);
    }

    fn add_code(&self, text: &str, edits: &mut Edits) {
        let words = &text[self.core.clone()];
        let longest = words
            .split(|c| c != '`')
            .map(str::len)
            .max()
            .unwrap_or_default();
        let sign = "`".repeat(longest + 1);
        let space = if words.starts_with('`') || words.ends_with('`') {
            " "
        } else {
            ""
        };
        edits.insert(self.core.start, format!("{sign}{space}"));
        edits.insert(self.core.end, format!("{space}{sign}"));
    }

    pub(super) fn remove(&self, style: Style, edits: &mut Edits) {
        let Some(at) = self.layers.iter().position(|l| style.held_by(*l)) else {
            return;
        };
        let inside = self.width(at);
        let gone = match style {
            Style::Bold => 2,
            Style::Italic => 1,
            Style::Struck | Style::Code => self.layers[at].count,
        };
        let (left, right) = (self.core.start - inside, self.core.end + inside);
        edits.replace(left - gone..left, "");
        edits.replace(right..right + gone, "");
    }
}

/// The word that a caret touches; empty between two spaces.
pub(super) fn word_at(text: &str, at: usize) -> Range<usize> {
    let part = |c: char| c.is_alphanumeric() || c == '\'' || c == '’';
    let before = text[..at].chars().rev().take_while(|c| part(*c));
    let after = text[at..].chars().take_while(|c| part(*c));
    let start = at - before.map(char::len_utf8).sum::<usize>();
    start..at + after.map(char::len_utf8).sum::<usize>()
}
