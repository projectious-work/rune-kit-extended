//! Writes a document of blocks as Markdown that a reader of CommonMark and GitHub's tables, tasks
//! and strikethrough reads as the same document.

use std::ops::Range;

use super::super::rich::{RichText, StyledRange, TextStyle};
use super::{BlockDocument, BlockKind, BlockTable, CellAlign, DEEPEST, DocumentBlock};

/// What the address of a mention begins with in Markdown; its identity follows.
pub const MENTION: &str = "mention:";

impl BlockDocument {
    /// The document as Markdown, with a line break at its end. A mention is a link whose address
    /// begins with `mention:`. Empty paragraphs are left out, and so are spaces at the start and
    /// the end of a line.
    pub fn to_markdown(&self) -> String {
        let numbers = self.numbers();
        let mut out = String::new();
        // How far the text of an item of each level is moved in.
        let mut widths = [0_usize; DEEPEST as usize + 1];
        let mut before: Option<&DocumentBlock> = None;
        for (i, block) in self.blocks.iter().enumerate() {
            let inline = Inline::write(&block.text, matches!(block.kind, BlockKind::Heading(_)));
            if block.kind == BlockKind::Paragraph && inline.is_empty() {
                continue;
            }
            let depth = usize::from(block.depth.min(DEEPEST));
            let room = " ".repeat(widths[..depth].iter().sum());
            // An item without words cannot begin a list right below the words of another.
            let goes_on = before.is_none_or(|b| {
                let same = (b.kind == BlockKind::Numbered) == (block.kind == BlockKind::Numbered);
                !b.kind.is_item() || (b.depth == block.depth && same)
            });
            separate(&mut out, before, block, &room);
            before = Some(block);
            let marker = marker(block, numbers[i]);
            widths[depth] = match block.kind {
                BlockKind::Task(_) => 2,
                _ => marker.len(),
            };
            let body = match &block.kind {
                BlockKind::Code { language } => fenced(language, block.text.text()),
                BlockKind::Divider => "---".to_owned(),
                BlockKind::Image { address } => {
                    format!("![{inline}]({})", destination(address))
                }
                BlockKind::Table(table) => rows(table),
                kind if kind.is_item() && inline.is_empty() => {
                    // Something must stand there for a block below to belong to the item.
                    let next = self.blocks.get(i + 1);
                    let holds = next.is_some_and(|n| n.depth > block.depth && !n.kind.is_item());
                    let task = matches!(kind, BlockKind::Task(_));
                    if holds || task || !goes_on {
                        "&#32;"
                    } else {
                        ""
                    }
                    .to_owned()
                }
                _ => inline,
            };
            // Further lines of a quote carry its sign; those of an item stand below its words.
            let further = match block.kind {
                BlockKind::Quote => "> ".to_owned(),
                _ if block.kind.is_item() => " ".repeat(widths[depth]),
                _ => String::new(),
            };
            let from = out.len();
            out.push_str(&room);
            out.push_str(&marker);
            for (n, line) in body.split('\n').enumerate() {
                // A line of spaces would grow by the room each time that it is read.
                let line = if room.is_empty() || !line.trim_matches(' ').is_empty() {
                    line
                } else {
                    ""
                };
                if n > 0 {
                    out.push('\n');
                    if !line.is_empty() {
                        out.push_str(&room);
                        out.push_str(&further);
                    }
                }
                out.push_str(line);
            }
            let end = out.trim_end_matches(' ').len();
            out.truncate(end.max(from));
            out.push('\n');
        }
        out
    }
}

/// What stands between two blocks.
fn separate(out: &mut String, before: Option<&DocumentBlock>, block: &DocumentBlock, room: &str) {
    let Some(before) = before else {
        return;
    };
    let quotes = before.kind == BlockKind::Quote && block.kind == BlockKind::Quote;
    if quotes && before.depth == block.depth && !before.text.is_empty() && !block.text.is_empty() {
        out.push_str(room);
        out.push_str(">\n");
    } else if !(before.kind.is_item() && block.kind.is_item()) {
        out.push('\n');
    }
}

/// The signs before the words of a block.
fn marker(block: &DocumentBlock, number: usize) -> String {
    match block.kind {
        BlockKind::Heading(level) => format!("{} ", "#".repeat(usize::from(level.clamp(1, 6)))),
        BlockKind::Bullet => "- ".to_owned(),
        BlockKind::Numbered => format!("{number}. "),
        BlockKind::Task(done) => format!("- [{}] ", if done { 'x' } else { ' ' }),
        BlockKind::Quote => "> ".to_owned(),
        _ => String::new(),
    }
}

/// The longest row of backticks in a text.
fn ticks(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

fn fenced(language: &str, code: &str) -> String {
    let fence = "`".repeat(ticks(code).max(2) + 1);
    let language: String = language
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control() && *c != '`')
        .collect();
    let mut out = format!("{fence}{}\n", escaped_info(&language));
    if !code.is_empty() {
        out.extend(
            code.chars()
                .filter(|c| *c == '\n' || *c == '\t' || !c.is_control()),
        );
        out.push('\n');
    }
    out.push_str(&fence);
    out
}

/// The name of a language as it stands behind a fence.
fn escaped_info(language: &str) -> String {
    language.replace('\\', "\\\\").replace('&', "\\&")
}

fn rows(table: &BlockTable) -> String {
    let mut out = String::new();
    for row in 0..table.rows() {
        if row > 0 {
            out.push('\n');
        }
        out.push('|');
        for column in 0..table.columns() {
            let cell = table.cell(row, column).map(|c| Inline::write(c, true));
            let cell = cell.unwrap_or_default().replace('|', "\\|");
            out.push(' ');
            out.push_str(&cell);
            out.push_str(if cell.is_empty() { "|" } else { " |" });
        }
        if row == 0 {
            out.push_str("\n|");
            for column in 0..table.columns() {
                out.push_str(match table.align(column) {
                    CellAlign::Start => " --- |",
                    CellAlign::Center => " :-: |",
                    CellAlign::End => " --: |",
                });
            }
        }
    }
    out
}

/// An address as it stands in a link.
fn destination(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    let mut plain = !address.is_empty();
    for c in address.chars().filter(|c| !c.is_control()) {
        if matches!(c, '<' | '>' | '\\' | '&' | '(' | ')') {
            out.push('\\');
        }
        plain &= !c.is_whitespace() && c != '<';
        out.push(c);
    }
    if plain || out.is_empty() {
        out
    } else {
        format!("<{out}>")
    }
}

/// Writes words with their styles.
struct Inline<'a> {
    text: &'a str,
    out: String,
    /// Where the line that is written begins.
    line: usize,
    /// Where the words within the innermost sign begin; its sign is not written yet.
    from: usize,
    /// Whether bold is open.
    bold: bool,
    /// Whether a link is open.
    linked: bool,
    /// The next letter must not touch the sign before it.
    guard: bool,
}

/// Whether a sign for emphasis works beside this letter whatever stands on its other side.
fn is_gap(c: char) -> bool {
    c.is_whitespace() || c.is_ascii_punctuation()
}

impl Inline<'_> {
    fn write(text: &RichText, one_line: bool) -> String {
        let flat = text.text();
        let mut inline = Inline {
            text: flat,
            out: String::new(),
            line: 0,
            from: 0,
            bold: false,
            linked: false,
            guard: false,
        };
        let styles: Vec<_> = text.styles().to_vec();
        let mut at = 0;
        let ends = [' ', '\t'];
        for (n, line) in flat.split('\n').enumerate() {
            if n > 0 {
                inline.out.push_str(if one_line { " " } else { "\\\n" });
                inline.guard = false;
                inline.line = inline.out.len();
                inline.from = inline.line;
            }
            let start = at + line.len() - line.trim_start_matches(ends).len();
            let end = start + line.trim_matches(ends).len();
            inline.spans(start, end, clipped(&styles, start, end));
            at += line.len() + 1;
        }
        let Inline { mut out, line, .. } = inline;
        // A break at the end is one only if something follows.
        if out.ends_with("\\\n") && line == out.len() {
            out.push_str("&#32;");
        }
        if one_line
            && let Some(rest) = out.strip_suffix('#')
            && !rest.ends_with('\\')
        {
            out.truncate(out.len() - 1);
            out.push_str("\\#");
        }
        out
    }

    fn spans(&mut self, start: usize, end: usize, styles: Vec<StyledRange>) {
        let mut at = start;
        let mut rest = styles;
        loop {
            // Code is the innermost, since nothing in it has a style.
            let first = rest
                .iter()
                .enumerate()
                .filter(|(_, s)| s.style != TextStyle::Code)
                .min_by_key(|(_, s)| (s.range.start, usize::MAX - s.range.end, s.style.rank()))
                .map(|(i, _)| i);
            let Some(first) = first else {
                self.code_and_words(at, end, &rest);
                return;
            };
            let mut outer = rest.swap_remove(first);
            // A link stays whole, so a style that ends within one is parted before it.
            let whole = |s: &TextStyle| matches!(s, TextStyle::Link(_) | TextStyle::Mention(_));
            let Range { start, end: to } = outer.range;
            let crossed = rest.iter().find(|s| {
                whole(&s.style) && s.range.start > start && s.range.start < to && s.range.end > to
            });
            if let Some(link) = crossed.map(|s| s.range.start) {
                rest.push(StyledRange {
                    range: link..to,
                    style: outer.style.clone(),
                });
                outer.range.end = link;
            }
            let words = &self.text[outer.range.clone()];
            let from = outer.range.start + words.len() - words.trim_start().len();
            let to = from + words.trim().len();
            if from >= to {
                continue;
            }
            self.code_and_words(at, from, &clipped(&rest, at, from));
            // Signs of the same letter side by side would be read as one.
            let bold = |s: &StyledRange| {
                s.style == TextStyle::Bold && s.range.start <= to && s.range.end >= from
            };
            let beside = self.bold || rest.iter().any(bold) || self.out[self.from..].ends_with('*');
            let sign = match &outer.style {
                TextStyle::Bold => "**",
                TextStyle::Strikethrough => "~~",
                TextStyle::Italic if beside => "_",
                _ => "*",
            };
            let inside = clipped(&rest, from, to);
            match &outer.style {
                TextStyle::Link(address) => self.link(from, to, address, inside),
                TextStyle::Mention(id) => {
                    self.link(from, to, &format!("{MENTION}{}", id.as_str()), inside);
                }
                _ => self.emphasis(from, to, sign, inside),
            }
            rest = clipped(&rest, to, end);
            at = to;
        }
    }

    fn link(&mut self, from: usize, to: usize, address: &str, inside: Vec<StyledRange>) {
        if address.is_empty() {
            self.spans(from, to, inside);
            return;
        }
        if self.out[self.from..].ends_with('!') {
            self.out.pop();
            self.out.push_str("\\!");
        }
        self.guard = false;
        self.out.push('[');
        self.linked = true;
        self.spans(from, to, inside);
        self.linked = false;
        self.guard = false;
        self.out.push_str("](");
        self.out.push_str(&destination(address));
        self.out.push(')');
    }

    /// The signs count only beside a gap or a letter, so a letter that would spoil them is written
    /// by its number.
    fn emphasis(&mut self, from: usize, to: usize, sign: &str, inside: Vec<StyledRange>) {
        self.guard = false;
        let at = self.out.len();
        let outer = (self.from, self.bold);
        (self.from, self.bold) = (at, self.bold || sign == "**");
        self.spans(from, to, inside);
        (self.from, self.bold) = outer;
        let inner = self.out.split_off(at);
        let strict = |c: Option<char>| sign == "_" || !c.is_some_and(char::is_alphanumeric);
        if strict(inner.chars().next())
            && let Some(last) = self.out[self.from..].chars().next_back()
            && !is_gap(last)
        {
            self.out.pop();
            self.numbered(last);
        }
        self.out.push_str(sign);
        self.out.push_str(&inner);
        self.out.push_str(sign);
        self.guard = strict(inner.chars().next_back());
    }

    fn numbered(&mut self, c: char) {
        self.out.push_str(&format!("&#{};", u32::from(c)));
    }

    fn code_and_words(&mut self, start: usize, end: usize, codes: &[StyledRange]) {
        let mut at = start;
        let mut codes: Vec<_> = codes.iter().map(|s| s.range.clone()).collect();
        codes.sort_by_key(|r| r.start);
        for range in codes {
            let words = &self.text[range.clone()];
            let from = (range.start + words.len() - words.trim_start().len()).max(at);
            let to = range.start + words.trim_end().len();
            // `[a]: b` would define the address of `a`, also within code.
            if from >= to || (self.linked && self.text[from..to].contains("]:")) {
                continue;
            }
            self.words(at, from);
            self.guard = false;
            let words = &self.text[from..to];
            let sign = "`".repeat(ticks(words) + 1);
            let room = if words.starts_with('`') || words.ends_with('`') {
                " "
            } else {
                ""
            };
            let words = words.replace(char::is_control, " ");
            self.out
                .push_str(&format!("{sign}{room}{words}{room}{sign}"));
            at = to;
        }
        self.words(at, end);
    }

    /// Words without a style, so that no letter of them is a sign.
    fn words(&mut self, start: usize, end: usize) {
        let text = self.text;
        for (i, c) in text[start..end].char_indices() {
            let at = start + i;
            if c.is_control() && c != '\t' {
                continue;
            }
            if std::mem::take(&mut self.guard) && !is_gap(c) {
                self.numbered(c);
                continue;
            }
            let next = text[at + c.len_utf8()..]
                .chars()
                .next()
                .filter(|c| *c != '\n');
            let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let sign = match c {
                '\\' | '`' | '*' | '[' | ']' | '<' | '~' => true,
                // Within a word it is none, if no sign stands beside it.
                '_' => {
                    let inner = i > 0 && at + 1 < end;
                    !(inner && letter(text[..at].chars().next_back()) && letter(next))
                }
                '&' => letter(next) || next == Some('#'),
                _ => self.starts_block(c, next),
            };
            if sign {
                self.out.push('\\');
            }
            self.out.push(c);
        }
    }

    /// Whether a letter would make the line that it stands in something else.
    fn starts_block(&self, c: char, next: Option<char>) -> bool {
        let before = &self.out[self.line..];
        match c {
            '>' | '=' | '|' => before.is_empty(),
            '#' => before.is_empty() && next.is_none_or(|n| n == '#' || n.is_whitespace()),
            '-' | '+' | ':' => before.is_empty() && !next.is_some_and(char::is_alphanumeric),
            '.' | ')' => {
                (1..=9).contains(&before.len())
                    && before.bytes().all(|b| b.is_ascii_digit())
                    && next.is_none_or(char::is_whitespace)
            }
            _ => false,
        }
    }
}

/// The parts of the styles within a range.
fn clipped(styles: &[StyledRange], start: usize, end: usize) -> Vec<StyledRange> {
    let part = |s: &StyledRange| {
        let range = s.range.start.max(start)..s.range.end.min(end);
        (range.start < range.end).then(|| StyledRange {
            range,
            style: s.style.clone(),
        })
    };
    styles.iter().filter_map(part).collect()
}
