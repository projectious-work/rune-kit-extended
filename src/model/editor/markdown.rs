//! What the buttons and keys of a Markdown editor do.

use std::ops::Range;

use super::change::{Edits, TextChange, clean, floor};
use super::inline::{Style, Words, word_at};
use super::lines::{Line, Sign, code_block, line, line_end, line_start, lines};
use super::source::code_spans;

/// A format that words or lines have or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkdownFormat {
    /// Bold words.
    Bold,
    /// Italic words.
    Italic,
    /// Words struck out.
    Strikethrough,
    /// Code within a line.
    Code,
    /// Headings of this level, 1 to 6.
    Heading(u8),
    /// A list with dots.
    BulletList,
    /// A list with numbers.
    NumberedList,
    /// A list with boxes to tick.
    TaskList,
    /// A quote.
    Quote,
    /// Lines of code.
    CodeBlock,
}

impl MarkdownFormat {
    fn style(self) -> Option<Style> {
        match self {
            MarkdownFormat::Bold => Some(Style::Bold),
            MarkdownFormat::Italic => Some(Style::Italic),
            MarkdownFormat::Strikethrough => Some(Style::Struck),
            MarkdownFormat::Code => Some(Style::Code),
            _ => None,
        }
    }

    /// Whether the sign of a line is the one of this format.
    fn is(self, sign: Sign) -> bool {
        match self {
            MarkdownFormat::Heading(level) => sign == Sign::Heading(level.clamp(1, 6)),
            MarkdownFormat::BulletList => sign == Sign::Bullet,
            MarkdownFormat::NumberedList => matches!(sign, Sign::Numbered(_)),
            MarkdownFormat::TaskList => matches!(sign, Sign::Task(_)),
            _ => false,
        }
    }

    /// The sign for the line with this number, from 1.
    fn sign(self, number: usize) -> String {
        match self {
            MarkdownFormat::Heading(level) => {
                format!("{} ", "#".repeat(usize::from(level.clamp(1, 6))))
            }
            MarkdownFormat::NumberedList => format!("{number}. "),
            MarkdownFormat::TaskList => "- [ ] ".into(),
            _ => "- ".into(),
        }
    }
}

/// The formats of a selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveFormats(Vec<MarkdownFormat>);

impl ActiveFormats {
    /// Whether all of the selection has this format.
    pub fn has(&self, format: MarkdownFormat) -> bool {
        self.0.contains(&format)
    }

    /// The level of the heading that is selected.
    pub fn heading(&self) -> Option<u8> {
        self.0.iter().find_map(|format| match format {
            MarkdownFormat::Heading(level) => Some(*level),
            _ => None,
        })
    }
}

/// The lines to format: those with words, or the only one.
fn meant(text: &str, select: &Range<usize>) -> Vec<Line> {
    let mut all = lines(text, select);
    if all.iter().any(|l| !l.is_blank(text)) {
        all.retain(|l| !l.is_blank(text));
    } else {
        all.truncate(1);
    }
    all
}

/// The words of each line that are selected, without spaces at their edges.
fn parts(text: &str, select: &Range<usize>) -> Vec<Words> {
    if select.is_empty() {
        let line = line(
            text,
            line_start(text, select.start)..line_end(text, select.start),
        );
        let words = line.words();
        let at = select.start.clamp(words.start, words.end);
        let word = word_at(text, at);
        let word = word.start.max(words.start)..word.end;
        return vec![Words::read(text, &word, &words)];
    }
    let all = lines(text, select);
    let parts = all.iter().filter_map(|line| {
        let words = line.words();
        let from = select.start.max(words.start).min(words.end);
        let to = select.end.clamp(from, words.end);
        let part = &text[from..to];
        let from = from + (part.len() - part.trim_start().len());
        let part = part.trim();
        let range = from..from + part.len();
        (!part.is_empty()).then(|| Words::read(text, &range, &words))
    });
    parts.collect()
}

/// The formats that all of the selection has.
pub fn active_formats(text: &str, select: Range<usize>) -> ActiveFormats {
    use MarkdownFormat as F;
    let select = clean(text, &select);
    if code_block(text, select.start).is_some() {
        return ActiveFormats(vec![F::CodeBlock]);
    }
    let mut out = Vec::new();
    let words = parts(text, &select);
    for format in [F::Bold, F::Italic, F::Strikethrough, F::Code] {
        let all = |style| !words.is_empty() && words.iter().all(|w| w.has(style));
        if format.style().is_some_and(all) {
            out.push(format);
        }
    }
    let lines = meant(text, &select);
    let first = match lines.first().map(|l| l.sign) {
        Some(Sign::Heading(level)) => Some(F::Heading(level)),
        Some(Sign::Bullet) => Some(F::BulletList),
        Some(Sign::Numbered(_)) => Some(F::NumberedList),
        Some(Sign::Task(_)) => Some(F::TaskList),
        _ => None,
    };
    out.extend(first.filter(|f| lines.iter().all(|l| f.is(l.sign))));
    if lines.iter().all(|l| !l.quote.is_empty()) {
        out.push(F::Quote);
    }
    ActiveFormats(out)
}

/// Gives the selection a format, or takes it away where all of the selection has it. Without a
/// selection it is the word or line at the caret. `None` where the format has no meaning, such as
/// bold within lines of code.
pub fn apply_format(
    text: &str,
    select: Range<usize>,
    format: MarkdownFormat,
) -> Option<TextChange> {
    let select = clean(text, &select);
    let code = code_block(text, select.start);
    if format == MarkdownFormat::CodeBlock {
        return Some(match code {
            Some(block) => without_fences(text, &block, &select),
            None => with_fences(text, &select),
        });
    }
    if code.is_some() {
        return None;
    }
    let mut edits = Edits::default();
    match (format.style(), format) {
        (Some(style), _) => {
            let words = parts(text, &select);
            let on = !words.iter().all(|w| w.has(style));
            for part in &words {
                match (on, part.has(style)) {
                    (true, false) => part.add(text, style, &mut edits),
                    (false, _) => part.remove(text, style, &mut edits),
                    (true, true) => {}
                }
            }
        }
        (None, MarkdownFormat::Quote) => quote(text, &select, &mut edits),
        (None, _) => {
            let lines = meant(text, &select);
            let on = !lines.iter().all(|l| format.is(l.sign));
            for (at, line) in lines.iter().enumerate() {
                let sign = if on {
                    format.sign(at + 1)
                } else {
                    String::new()
                };
                edits.replace(line.mark.clone(), sign);
            }
        }
    }
    let mut change = edits.into_change(text, &select)?;
    if select.is_empty() && format.style().is_none() {
        // The caret stays behind the sign that came in before it.
        let caret = behind_sign(&change, select.start);
        change.select = caret..caret;
    } else if select.is_empty() && parts(text, &select).iter().all(|w| w.core.is_empty()) {
        // Between the signs, where the words will be.
        let (new, old) = (change.insert.len(), change.range.len());
        let caret = (select.start + new / 2).saturating_sub(old / 2);
        change.select = caret..caret;
    }
    Some(change)
}

/// Where the caret is after the sign of its line changed: as far from the end of the line as before.
fn behind_sign(change: &TextChange, at: usize) -> usize {
    let after = change.range.start + change.insert.len();
    if at <= change.range.end {
        after
    } else {
        after + (at - change.range.end)
    }
}

fn quote(text: &str, select: &Range<usize>, edits: &mut Edits) {
    // Blank lines count too: without a sign they would end the quote.
    let lines = lines(text, select);
    let on = !lines.iter().all(|l| !l.quote.is_empty());
    for line in &lines {
        if on {
            edits.insert(line.range.start, "> ");
        } else {
            let signs = &text[line.quote.clone()];
            let first = signs.find('>').map_or(0, |i| i + 1);
            let space = usize::from(signs[first..].starts_with(' '));
            let from = line.quote.start;
            edits.replace(from..from + first + space, "");
        }
    }
}

fn with_fences(text: &str, select: &Range<usize>) -> TextChange {
    let range = line_start(text, select.start)..line_end(text, select.end);
    let code = &text[range.clone()];
    // A longer fence than any within the code.
    let longest = code.split(|c| c != '`').map(str::len).max();
    let fence = "`".repeat(longest.unwrap_or_default().max(2) + 1);
    let before = fence.len() + 1;
    TextChange {
        insert: format!("{fence}\n{code}\n{fence}"),
        select: select.start + before..select.end + before,
        range,
    }
}

fn without_fences(text: &str, block: &Range<usize>, select: &Range<usize>) -> TextChange {
    let whole = &text[block.clone()];
    let first = whole.find('\n').map_or(whole.len(), |i| i + 1);
    let rest = &whole[first..];
    let last = rest.rfind('\n').map_or(0, |i| i + 1);
    let closed = super::lines::fence(&rest[last..]).is_some();
    let code = if closed {
        rest[..last].strip_suffix('\n').unwrap_or_default()
    } else {
        rest
    };
    let place = |at: usize| {
        let at = at.saturating_sub(first).max(block.start);
        at.min(block.start + code.len())
    };
    let place = |at| {
        let at = place(at);
        block.start + floor(code, at - block.start)
    };
    TextChange {
        range: block.clone(),
        insert: code.to_owned(),
        select: place(select.start)..place(select.end),
    }
}

/// Where a link or picture leads, as it is written between its brackets.
fn target(address: &str) -> String {
    let address: String = address.chars().filter(|c| !c.is_control()).collect();
    // A reader makes a letter of `&colon;` and of `\:`, and so another address.
    let address = address.replace('\\', "\\\\");
    let mut parts = address.split('&');
    let mut address = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let name = part.split_once(';').map(|(name, _)| name);
        let letter = |c: char| c.is_ascii_alphanumeric() || c == '#';
        let sign = name.is_some_and(|name| !name.is_empty() && name.chars().all(letter));
        address.push_str(if sign { "&amp;" } else { "&" });
        address.push_str(part);
    }
    if address.is_empty() || address.contains([' ', '(', ')', '<', '>']) {
        let inside = address.replace('<', "%3C").replace('>', "%3E");
        format!("<{inside}>")
    } else {
        address
    }
}

/// Words within square brackets.
fn label(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    for c in words.chars() {
        match c {
            '[' | ']' | '\\' => out.extend(['\\', c]),
            '\n' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Selected words as the words of a link. Their signs stay, but a bracket without a partner would
/// end the link.
fn link_words(words: &str) -> String {
    let words = words.replace(['\n', '\r'], " ");
    let mut code = Vec::new();
    code_spans(&words, |range| code.push(range));
    let mut code = code.into_iter().peekable();
    let mut alone = Vec::new();
    let mut open = Vec::new();
    let mut escaped = false;
    for (at, c) in words.char_indices() {
        while code.next_if(|range| range.end <= at).is_some() {}
        if code.peek().is_some_and(|range| range.contains(&at)) {
            escaped = false;
            continue;
        }
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '[' => open.push(at),
            ']' if open.pop().is_none() => alone.push(at),
            _ => {}
        }
    }
    alone.append(&mut open);
    if escaped {
        // It would take the bracket behind the words for a letter.
        alone.push(words.len() - 1);
    }
    alone.sort_unstable();
    let mut out = String::with_capacity(words.len() + alone.len());
    let mut from = 0;
    for at in alone {
        out.push_str(&words[from..at]);
        out.push('\\');
        from = at;
    }
    out.push_str(&words[from..]);
    out
}

/// Makes a link of the selected words, or of the address itself where nothing is selected. `None`
/// within lines of code and for words of several paragraphs, lists or other parts.
pub fn insert_link(text: &str, select: Range<usize>, address: &str) -> Option<TextChange> {
    let range = clean(text, &select);
    if code_block(text, range.start).is_some() {
        return None;
    }
    let words = if range.is_empty() {
        label(address)
    } else {
        let lines = lines(text, &range);
        let one = |l: &Line| l.sign == Sign::None && !l.is_blank(text);
        if lines.len() > 1 && !lines.iter().skip(1).all(one) {
            return None;
        }
        link_words(&text[range.clone()])
    };
    let insert = format!("[{words}]({})", target(address));
    let start = range.start + 1;
    Some(TextChange {
        select: start..start + words.len(),
        insert,
        range,
    })
}

/// Puts a picture with this description in the place of the selection. `None` within lines of
/// code.
pub fn insert_image(
    text: &str,
    select: Range<usize>,
    description: &str,
    address: &str,
) -> Option<TextChange> {
    let range = clean(text, &select);
    if code_block(text, range.start).is_some() {
        return None;
    }
    let insert = format!("![{}]({})", label(description), target(address));
    let caret = range.start + insert.len();
    Some(TextChange {
        range,
        insert,
        select: caret..caret,
    })
}

/// Puts lines of their own below the line of the caret, with the blank lines that Markdown needs
/// around them. An empty line is replaced. The caret stands behind them.
pub fn insert_block(text: &str, at: usize, block: &str) -> TextChange {
    let at = floor(text, at);
    let at = code_block(text, at).map_or(at, |code| code.end);
    let (start, end) = (line_start(text, at), line_end(text, at));
    let blank = text[start..end].trim().is_empty();
    let from = if blank { start } else { end };
    let before = &text[..from];
    let gap = match () {
        () if before.is_empty() || before.ends_with("\n\n") => "",
        () if before.ends_with('\n') => "\n",
        () => "\n\n",
    };
    let after = &text[end..];
    let rest = match () {
        () if after.trim().is_empty() || after.starts_with("\n\n") => "",
        () => "\n",
    };
    let caret = from + gap.len() + block.len();
    TextChange {
        range: from..end,
        insert: format!("{gap}{block}{rest}"),
        select: caret..caret,
    }
}

/// Puts an empty table with these column names below the line of the caret, and selects the name of
/// the first column.
pub fn insert_table(text: &str, at: usize, columns: &[String], rows: usize) -> TextChange {
    let names: Vec<String> = columns
        .iter()
        .map(|c| label(c).replace('|', "\\|"))
        .collect();
    let line = |cells: &mut dyn Iterator<Item = &str>| {
        let cells: Vec<&str> = cells.collect();
        format!("| {} |", cells.join(" | "))
    };
    let mut all = vec![
        line(&mut names.iter().map(String::as_str)),
        line(&mut names.iter().map(|_| "---")),
    ];
    let empty = line(&mut names.iter().map(|_| " "));
    all.extend(std::iter::repeat_n(empty, rows));
    let table = all.join("\n");
    let mut change = insert_block(text, at, &table);
    let gap = change.insert.find('|').unwrap_or_default();
    let start = change.range.start + gap + 2;
    change.select = start..start + names.first().map_or(0, String::len);
    change
}

/// What Return does in a list or quote: the next line begins with the same sign, and one without
/// words ends the list. `None` where Return is only a line break.
pub fn continue_line(text: &str, select: Range<usize>) -> Option<TextChange> {
    let range = clean(text, &select);
    let start = line_start(text, range.start);
    let line = line(text, start..line_end(text, range.start));
    let quoted = !line.quote.is_empty();
    if !(line.is_item() || quoted)
        || range.start < line.mark.end
        || code_block(text, range.start).is_some()
    {
        return None;
    }
    if range.is_empty() && text[line.words()].trim().is_empty() {
        // The sign goes first, then the quote.
        let gone = if line.is_item() {
            line.indent.start..line.range.end
        } else {
            line.range.clone()
        };
        return Some(TextChange {
            select: gone.start..gone.start,
            range: gone,
            insert: String::new(),
        });
    }
    let sign = match line.sign {
        Sign::Task(_) => format!("{} [ ] ", &text[line.mark.start..=line.mark.start]),
        Sign::Numbered(number) => {
            let sign = text[line.mark.clone()].trim_end();
            let end = &sign[sign.len() - 1..];
            format!("{}{end} ", number.saturating_add(1))
        }
        Sign::Bullet => text[line.mark.clone()].to_owned(),
        _ => String::new(),
    };
    let insert = format!(
        "\n{}{}{sign}",
        &text[line.quote.clone()],
        &text[line.indent.clone()]
    );
    let caret = range.start + insert.len();
    Some(TextChange {
        range,
        insert,
        select: caret..caret,
    })
}

/// Moves the selected list items one level in, or `out`. `None` where that is not possible, so
/// that the Tab key can do what it does elsewhere.
pub fn indent_lines(text: &str, select: Range<usize>, out: bool) -> Option<TextChange> {
    let select = clean(text, &select);
    if code_block(text, select.start).is_some() {
        return None;
    }
    let items = meant(text, &select);
    let first = items.first()?;
    if !items.iter().all(Line::is_item) {
        return None;
    }
    let depth = first.indent.len();
    let mut above = Vec::new();
    let mut end = first.range.start;
    // The items above this one, up to the next line that is none.
    while end > 0 && above.len() < ITEMS_ABOVE {
        let start = line_start(text, end - 1);
        let before = line(text, start..end - 1);
        let done = !before.is_item() || before.indent.is_empty();
        if before.is_item() {
            above.push(before);
        }
        if done {
            break;
        }
        end = start;
    }
    let to = if out {
        if depth == 0 {
            return None;
        }
        let parent = above.iter().find(|l| l.indent.len() < depth);
        parent.map_or(0, |l| l.indent.len())
    } else {
        // An item goes below the one before it, or below that one's children.
        let before = above.iter().find(|l| l.indent.len() <= depth)?;
        let to = before.indent.len() + before.step(text);
        if to <= depth {
            return None;
        }
        to
    };
    let mut edits = Edits::default();
    for line in &items {
        let is = line.indent.len();
        let new = if to >= depth {
            is + (to - depth)
        } else {
            is.saturating_sub(depth - to)
        };
        edits.replace(line.indent.clone(), " ".repeat(new));
    }
    edits.into_change(text, &select)
}

/// How many items above are looked at for the one that holds the selected items.
const ITEMS_ABOVE: usize = 1_000;
