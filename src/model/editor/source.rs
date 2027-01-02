//! What the source of a document looks like while it is written, and how long it is.

use std::ops::Range;

use super::lines::{Fenced, Fences, line};

/// What a part of the source is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceSign {
    /// The words of a heading with their sign.
    Heading,
    /// The sign of a list, a task or a quote.
    Marker,
    /// Code, with its fences or signs.
    Code,
}

/// A part of the source that is drawn in its own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceMark {
    /// Its bytes.
    pub range: Range<usize>,
    /// What it is.
    pub sign: SourceSign,
}

/// The parts of a Markdown source to draw in their own way, in order and without overlap. It takes
/// time in proportion to the length of the text. The signs are found line by line; what the
/// document means is decided by the reader of the preview.
pub fn source_signs(text: &str) -> Vec<SourceMark> {
    let mut out = Vec::new();
    let mut push = |range: Range<usize>, sign| {
        if !range.is_empty() {
            out.push(SourceMark { range, sign });
        }
    };
    let mut fences = Fences::default();
    let mut start = 0;
    for raw in text.split_inclusive('\n') {
        let range = start..start + raw.trim_end_matches('\n').len();
        start += raw.len();
        if fences.next(&text[range.clone()]) != Fenced::No {
            push(range, SourceSign::Code);
            continue;
        }
        let line = line(text, range);
        let quote = &text[line.quote.clone()];
        push(
            line.quote.start..line.quote.start + quote.trim_end().len(),
            SourceSign::Marker,
        );
        if matches!(line.sign, super::lines::Sign::Heading(_)) {
            push(line.mark.start..line.range.end, SourceSign::Heading);
            continue;
        }
        push(line.mark.clone(), SourceSign::Marker);
        let words = line.words();
        code_spans(&text[words.clone()], |code| {
            push(
                words.start + code.start..words.start + code.end,
                SourceSign::Code,
            );
        });
    }
    out
}

/// The most runs of `` ` `` in one line that are matched with each other.
const RUNS: usize = 200;

/// The inline code of one line: from a run of signs to the next run of the same length.
pub(super) fn code_spans(line: &str, mut found: impl FnMut(Range<usize>)) {
    if !line.contains('`') {
        return;
    }
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (at, b) in line.bytes().enumerate() {
        if b != b'`' {
            continue;
        }
        let full = runs.len() == RUNS;
        match runs.last_mut() {
            Some(run) if run.end == at => run.end += 1,
            _ if full => break,
            _ => runs.push(at..at + 1),
        }
    }
    let mut at = 0;
    while at < runs.len() {
        let open = &runs[at];
        let close = runs[at + 1..].iter().position(|r| r.len() == open.len());
        if let Some(more) = close {
            let close = &runs[at + 1 + more];
            found(open.start..close.end);
            at += more + 2;
        } else {
            at += 1;
        }
    }
}

/// How long a text is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextCounts {
    /// Parts between spaces that hold a letter or digit.
    pub words: usize,
    /// Characters, line breaks not counted.
    pub characters: usize,
}

/// Counts the words and characters of a text.
pub fn count_text(text: &str) -> TextCounts {
    let letters = |word: &&str| word.contains(char::is_alphanumeric);
    TextCounts {
        words: text.split_whitespace().filter(letters).count(),
        characters: text.chars().filter(|c| !matches!(c, '\n' | '\r')).count(),
    }
}
