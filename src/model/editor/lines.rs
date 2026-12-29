//! The lines of a text and the signs at their start.

use std::ops::Range;

/// The sign that says what a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    None,
    Heading(u8),
    Bullet,
    Numbered(u32),
    Task(bool),
}

/// A line without its break.
#[derive(Clone, Debug)]
pub(super) struct Line {
    /// The whole line.
    pub(super) range: Range<usize>,
    /// The quote signs at its start, with the spaces around them.
    pub(super) quote: Range<usize>,
    /// Spaces between the quote signs and the sign.
    pub(super) indent: Range<usize>,
    /// The sign with the space after it.
    pub(super) mark: Range<usize>,
    pub(super) sign: Sign,
}

impl Line {
    /// What the line says, without signs.
    pub(super) fn words(&self) -> Range<usize> {
        self.mark.end..self.range.end
    }

    pub(super) fn is_blank(&self, text: &str) -> bool {
        text[self.range.clone()].trim().is_empty()
    }

    pub(super) fn is_item(&self) -> bool {
        matches!(self.sign, Sign::Bullet | Sign::Numbered(_) | Sign::Task(_))
    }

    /// How far what belongs to this item stands to the right of it.
    pub(super) fn step(&self, text: &str) -> usize {
        match self.sign {
            // The box of a task is part of its words.
            Sign::Task(_) | Sign::Bullet => 2,
            _ => text[self.mark.clone()].chars().count(),
        }
    }
}

/// The start of the line that `at` is in.
pub(super) fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |i| i + 1)
}

/// The end of the line that `at` is in, before its break.
pub(super) fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |i| at + i)
}

/// The sign at the start of `rest` and its length.
fn sign(rest: &str) -> (Sign, usize) {
    let bytes = rest.as_bytes();
    // A sign ends with a space or with the line.
    let ends = |at: usize| matches!(bytes.get(at), None | Some(b' '));
    let length = |at: usize| (at + 1).min(rest.len());
    let level = bytes.iter().take_while(|b| **b == b'#').count();
    if (1..=6).contains(&level) && ends(level) {
        let level_of = u8::try_from(level).unwrap_or(6);
        return (Sign::Heading(level_of), length(level));
    }
    if matches!(bytes.first(), Some(b'-' | b'*' | b'+')) && ends(1) {
        let task = match bytes.get(2..5) {
            Some(b"[ ]") => Some(false),
            Some(b"[x]" | b"[X]") => Some(true),
            _ => None,
        };
        return match task {
            Some(done) if ends(5) => (Sign::Task(done), length(5)),
            _ => (Sign::Bullet, length(1)),
        };
    }
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if (1..=9).contains(&digits)
        && matches!(bytes.get(digits), Some(b'.' | b')'))
        && ends(digits + 1)
    {
        let number = rest[..digits].parse().unwrap_or(1);
        return (Sign::Numbered(number), length(digits + 1));
    }
    (Sign::None, 0)
}

/// Reads the line from `start` to `end`.
pub(super) fn line(text: &str, range: Range<usize>) -> Line {
    let bytes = text.as_bytes();
    let spaces = |from: usize| {
        let more = bytes[from..range.end].iter();
        from + more.take_while(|b| matches!(b, b' ' | b'\t')).count()
    };
    let mut quote = range.start;
    loop {
        let at = spaces(quote);
        if at >= range.end || bytes[at] != b'>' {
            break;
        }
        quote = at + 1;
        if quote < range.end && bytes[quote] == b' ' {
            quote += 1;
        }
    }
    let indent = spaces(quote);
    let (sign, length) = sign(&text[indent..range.end]);
    Line {
        quote: range.start..quote,
        indent: quote..indent,
        mark: indent..indent + length,
        sign,
        range,
    }
}

/// The lines that a selection touches. One that ends at the start of a line does not touch it.
pub(super) fn lines(text: &str, select: &Range<usize>) -> Vec<Line> {
    let mut out = Vec::new();
    let mut at = line_start(text, select.start);
    loop {
        let end = line_end(text, at);
        out.push(line(text, at..end));
        if end >= select.end || end + 1 >= select.end || end == text.len() {
            return out;
        }
        at = end + 1;
    }
}

/// A fence that opens or closes code: its sign and how often it stands there, and whether words
/// follow, which only an opening one has.
pub(super) fn fence(line: &str) -> Option<(u8, usize, bool)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let sign = *rest.as_bytes().first()?;
    if !matches!(sign, b'`' | b'~') {
        return None;
    }
    let count = rest.bytes().take_while(|b| *b == sign).count();
    let words = rest[count..].trim();
    // Inline code may stand at the start of a line.
    let code = sign == b'`' && words.contains('`');
    (count >= 3 && !code).then_some((sign, count, !words.is_empty()))
}

/// The fences of code blocks in reading order.
#[derive(Default)]
pub(super) struct Fences {
    open: Option<(u8, usize)>,
}

/// What a line is to the code blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fenced {
    /// No code.
    No,
    /// The line that opens or closes a block.
    Edge,
    /// A line of code.
    Code,
}

impl Fences {
    /// Reads the next line of the text.
    pub(super) fn next(&mut self, line: &str) -> Fenced {
        match (self.open, fence(line)) {
            (None, None) => Fenced::No,
            (None, Some((sign, count, _))) => {
                self.open = Some((sign, count));
                Fenced::Edge
            }
            (Some((sign, least)), Some((closing, count, false)))
                if sign == closing && count >= least =>
            {
                self.open = None;
                Fenced::Edge
            }
            (Some(_), _) => Fenced::Code,
        }
    }
}

/// The code block that `at` is in: from its first to its last fence, or to the end of the text.
pub(super) fn code_block(text: &str, at: usize) -> Option<Range<usize>> {
    let mut fences = Fences::default();
    let (mut from, mut start) = (0, 0);
    for raw in text.split_inclusive('\n') {
        let line = raw.trim_end_matches('\n');
        let was_open = fences.open.is_some();
        let kind = fences.next(line);
        if kind == Fenced::Edge && !was_open {
            if start > at {
                return None;
            }
            from = start;
        }
        let end = start + line.len();
        if kind == Fenced::Edge && was_open && at <= end {
            return Some(from..end);
        }
        if fences.open.is_none() && at <= end {
            return None;
        }
        start += raw.len();
    }
    (fences.open.is_some() && at >= from).then_some(from..text.len())
}
