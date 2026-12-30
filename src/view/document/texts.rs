//! The texts of a document as Rune's reader numbers them, and where they stand in the source.

use std::borrow::Cow;
use std::ops::Range;

use rune_kit::markdown::{Block, Inline, Rendered, Style, Table};

/// One text of a document as Rune's reader numbers them.
#[derive(Clone, Copy)]
pub(super) enum Text<'a> {
    Line(&'a Inline),
    Code(&'a str),
}

/// Every text of the blocks, in the order of the source.
pub(super) fn texts<'a>(blocks: &'a [Block], out: &mut Vec<Text<'a>>) {
    for block in blocks {
        match block {
            Block::Para(inline) | Block::Heading(_, inline) => out.push(Text::Line(inline)),
            Block::Code(code) => out.push(Text::Code(code)),
            Block::Quote(inner) => texts(inner, out),
            Block::List { items, .. } => items.iter().for_each(|item| texts(item, out)),
            Block::Table(table) => out.extend(cells(table).map(Text::Line)),
            _ => {}
        }
    }
}

pub(super) fn cells(table: &Table) -> impl Iterator<Item = &Inline> {
    table.head.iter().chain(table.rows.iter().flatten())
}

/// The room that Rune puts around code in the text of a line.
fn pads(inline: &Inline) -> impl Iterator<Item = Range<usize>> + Clone {
    let pads = inline.spans.iter();
    pads.filter(|(_, _, style)| matches!(style, Style::CodePad))
        .map(|&(from, to, _)| from as usize..to as usize)
}

/// The text of a line without it, as Rune gives it for a search.
fn unpadded(inline: &Inline) -> Cow<'_, str> {
    let text = inline.text.as_str();
    if pads(inline).next().is_none() {
        return Cow::Borrowed(text);
    }
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for pad in pads(inline) {
        out.push_str(&text[from..pad.start]);
        from = pad.end;
    }
    out.push_str(&text[from..]);
    Cow::Owned(out)
}

/// How many further texts are looked at for one of the parsed ones. Rune leaves some out.
const AHEAD: usize = 64;

/// For each text its number among those that Rune draws, and its bytes there. `None` for one that
/// Rune leaves out.
pub(super) fn aligned(parsed: &[Text<'_>], rendered: &Rendered) -> Vec<Option<(usize, usize)>> {
    let drawn: Vec<&str> = rendered.texts().collect();
    let mut next = 0;
    let find = |text: &Text<'_>| {
        let words = match text {
            Text::Line(inline) => unpadded(inline),
            // Rune keeps the lines of code one behind the other, without their breaks.
            Text::Code(code) => Cow::Owned(code.replace('\n', "")),
        };
        let mut ahead = drawn.iter().skip(next).take(AHEAD);
        let at = next + ahead.position(|drawn| *drawn == &*words)?;
        next = at + 1;
        Some((at, words.len()))
    };
    parsed.iter().map(find).collect()
}

/// Places in the text of a line, in their order, as places in that text without the room around code.
pub(super) fn shifted(
    inline: &Inline,
    places: impl Iterator<Item = Range<usize>>,
) -> impl Iterator<Item = Range<usize>> {
    let mut pads = pads(inline).peekable();
    let mut before = 0;
    places.map(move |place| {
        while let Some(pad) = pads.next_if(|pad| pad.end <= place.start) {
            before += pad.len();
        }
        let within = pads.clone().take_while(|pad| pad.end <= place.end);
        let within: usize = within.map(|pad| pad.len()).sum();
        place.start - before..place.end - before - within
    })
}

/// Whether the code that begins at `start` stands between the signs of a formula, or in a fence for
/// one, and not in another one.
pub(super) fn stands_alone(source: &str, start: usize) -> bool {
    let Some(before) = source.get(..start) else {
        return false;
    };
    let line_start = |text: &str| text.rfind(['\n', '\r']).map_or(0, |at| at + 1);
    let here = before[line_start(before)..].trim_end_matches([' ', '\t']);
    // `$$x$$` as a paragraph.
    if here.ends_with("$$") || here.ends_with("\\[") {
        return true;
    }
    let above = &before[..line_start(before)];
    let above = above.strip_suffix('\n').unwrap_or(above);
    let above = above.strip_suffix('\r').unwrap_or(above);
    let line = above[line_start(above)..].trim_end();
    let Some(fence) = line.rfind("```").or_else(|| line.rfind("~~~")) else {
        // Before the sign that opens a formula stand only those of lists and quotes.
        let signs = |c: char| c.is_ascii_digit() || " \t>-*+.)[]xX".contains(c);
        return matches!(line.trim_start_matches(signs), "$$" | "$" | "\\[");
    };
    let word = line[fence + 3..].trim_start();
    let word = word.split(|c: char| c.is_whitespace() || c == ',').next();
    word.is_some_and(|w| {
        ["math", "latex"]
            .iter()
            .any(|own| w.eq_ignore_ascii_case(own))
    })
}
