//! Gets the Markdown of a message ready for Rune, which takes some of it for something else.

use std::borrow::Cow;
use std::ops::Range;

use rune_markdown::{Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::model::mailbox::{bracket, write_signs};
use crate::view::document::slow_source;

/// The Markdown of a message as it is drawn.
pub(super) struct Ready<'s> {
    pub(super) source: Cow<'s, str>,
    /// The pictures that stand where none can show.
    pub(super) hidden: usize,
}

/// The same text with brackets and dollar signs that are no signs of a formula, and with each picture of a link before
/// the link, because a picture only shows outside of it.
pub(super) fn ready(source: &str) -> Ready<'_> {
    // The view shows a source like this from its beginning only, or not at all.
    if slow_source(source) {
        return Ready {
            source: Cow::Borrowed(source),
            hidden: 0,
        };
    }
    let signs = ["$", "\\(", "\\)", "\\[", "\\]"];
    let source = if signs.iter().any(|sign| source.contains(sign)) {
        Cow::Owned(edited(source, formulas(source)))
    } else {
        Cow::Borrowed(source)
    };
    if !source.contains("![") {
        return Ready { source, hidden: 0 };
    }
    let (edits, hidden) = pictures(&source);
    let source = if edits.is_empty() {
        source
    } else {
        Cow::Owned(edited(&source, edits))
    };
    Ready { source, hidden }
}

type Edit = (Range<usize>, String);

/// The source with other words in some places, which are in order and do not touch.
fn edited(source: &str, edits: Vec<Edit>) -> String {
    let (mut out, mut from) = (String::with_capacity(source.len() + 64), 0);
    for (range, words) in edits {
        out.push_str(&source[from..range.start]);
        out.push_str(&words);
        from = range.end;
    }
    out.push_str(&source[from..]);
    out
}

fn events(source: &str) -> impl Iterator<Item = (Event<'_>, Range<usize>)> {
    let options = Options::ENABLE_TABLES
        .union(Options::ENABLE_STRIKETHROUGH)
        .union(Options::ENABLE_TASKLISTS);
    Parser::new_ext(source, options).into_offset_iter()
}

/// Each dollar sign, and each bracket behind a backslash, except in code and the like, where they stand
/// for themselves.
fn formulas(source: &str) -> Vec<Edit> {
    let as_written = events(source).filter_map(|(event, range)| {
        matches!(
            event,
            Event::Code(_)
                | Event::Html(_)
                | Event::InlineHtml(_)
                | Event::Start(
                    Tag::CodeBlock(_)
                        | Tag::HtmlBlock
                        | Tag::Link {
                            link_type: LinkType::Autolink | LinkType::Email,
                            ..
                        }
                )
        )
        .then_some(range)
    });
    let (mut edits, mut at) = (Vec::new(), 0);
    let end = source.len()..source.len();
    for skipped in as_written.chain(std::iter::once(end)) {
        while at < skipped.start {
            let Some(found) = source[at..skipped.start].find(['\\', '$']) else {
                break;
            };
            let sign = at + found;
            if source.as_bytes()[sign] == b'$' {
                at = sign + 1;
                edits.push((sign..at, "\\$".to_owned()));
                continue;
            }
            let Some(c) = source[sign + 1..].chars().next() else {
                break;
            };
            at = sign + 1 + c.len_utf8();
            if let Some(code) = bracket(c) {
                edits.push((sign..at, code.to_owned()));
            }
        }
        at = at.max(skipped.end);
    }
    edits
}

/// A link, or words with a stress, that may hold pictures.
struct Around {
    range: Range<usize>,
    /// How many of these are open, the outer one included.
    depth: usize,
    /// Where its link leads, for a picture without a description.
    address: Option<String>,
    pictures: Vec<Picture>,
    /// Whether it says something besides its pictures.
    words: bool,
}

struct Picture {
    range: Range<usize>,
    place: String,
    says: String,
}

/// What brings the pictures out of their links, and how many stay where none can show.
fn pictures(source: &str) -> (Vec<Edit>, usize) {
    let (mut edits, mut hidden, mut closed) = (Vec::new(), 0, 0_usize);
    let mut around: Option<Around> = None;
    let mut picture: Option<(Picture, usize)> = None;
    for (event, range) in events(source) {
        if let Some((inner, depth)) = &mut picture {
            match event {
                Event::Start(Tag::Image { .. }) => *depth += 1,
                Event::End(TagEnd::Image) if *depth > 1 => *depth -= 1,
                Event::End(TagEnd::Image) => {
                    if let Some((done, _)) = picture.take() {
                        match &mut around {
                            Some(around) => around.pictures.push(done),
                            None => hidden += usize::from(closed > 0),
                        }
                    }
                }
                Event::Text(words) | Event::Code(words) => inner.says.push_str(&words),
                Event::SoftBreak | Event::HardBreak => inner.says.push(' '),
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let place = dest_url.into_owned();
                let says = String::new();
                picture = Some((Picture { range, place, says }, 1));
            }
            Event::Start(Tag::Table(_) | Tag::Heading { .. }) => closed += 1,
            Event::End(TagEnd::Table | TagEnd::Heading(_)) => closed = closed.saturating_sub(1),
            Event::Start(
                ref tag @ (Tag::Link { .. } | Tag::Emphasis | Tag::Strong | Tag::Strikethrough),
            ) => {
                let around = around.get_or_insert_with(|| Around {
                    range,
                    depth: 0,
                    address: None,
                    pictures: Vec::new(),
                    words: false,
                });
                around.depth += 1;
                if let Tag::Link { dest_url, .. } = tag {
                    around.address = Some(dest_url.to_string());
                }
            }
            Event::End(
                TagEnd::Link | TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough,
            ) => {
                let Some(open) = &mut around else { continue };
                open.depth -= 1;
                if open.depth == 0
                    && let Some(done) = around.take()
                {
                    hidden += lift(done, closed > 0, &mut edits);
                }
            }
            Event::Text(words) | Event::Code(words) => {
                if let Some(around) = &mut around {
                    around.words |= !words.trim().is_empty();
                }
            }
            _ => {}
        }
    }
    (edits, hidden)
}

/// Puts the pictures before what they stand in, and their descriptions in their place. Returns how many
/// stay hidden.
fn lift(around: Around, closed: bool, edits: &mut Vec<Edit>) -> usize {
    let wrong = |picture: &Picture| picture.place.contains(char::is_control);
    let silent = !around.words && around.pictures.iter().all(|p| p.says.trim().is_empty());
    let instead = around.address.filter(|address| !address.is_empty());
    if closed || around.pictures.iter().any(wrong) || (silent && instead.is_none()) {
        return around.pictures.len();
    }
    let mut before = String::new();
    for picture in &around.pictures {
        before.push_str("![](<");
        for c in picture.place.chars() {
            match c {
                '<' | '>' | '\\' => before.extend(['\\', c]),
                '&' => before.push_str("&amp;"),
                _ => before.push(c),
            }
        }
        before.push_str(">)");
    }
    if !before.is_empty() {
        edits.push((around.range.start..around.range.start, before));
    }
    for (at, picture) in around.pictures.iter().enumerate() {
        let mut words = String::new();
        let instead = instead.as_deref().filter(|_| silent && at == 0);
        write_signs(&mut words, instead.unwrap_or(picture.says.trim()));
        edits.push((picture.range.clone(), words));
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mbx064_brackets_are_no_formula() {
        for (source, drawn) in [
            (r"a \[x\] \(y\)", "a &#91;x&#93; &#40;y&#41;"),
            (r"a \\[x](y)", r"a \\[x](y)"),
            (
                "`\\[` \\[\n\n```\n\\(\n```\n\\)",
                "`\\[` &#91;\n\n```\n\\(\n```\n&#41;",
            ),
            (
                r"[a\]b](https://x.example/\(1\))",
                "[a&#93;b](https://x.example/&#40;1&#41;)",
            ),
            ("end \\", "end \\"),
            (r"$5 \[net\] \$6 `$`", r"\$5 &#91;net&#93; \$6 `$`"),
        ] {
            assert_eq!(ready(source).source, drawn, "{source}");
        }
    }

    #[test]
    fn mbx072_pictures_come_out_of_their_links() {
        for (source, drawn, hidden) in [
            ("![a](x)", "![a](x)", 0),
            ("[![a](x)](y)", "![](<x>)[a](y)", 0),
            ("**[![a*](x) b](y)** c", "![](<x>)**[a\\* b](y)** c", 0),
            ("[![](x)![](z)](y)", "![](<x>)![](<z>)[y](y)", 0),
            ("[![a][p]](y)\n\n[p]: x", "![](<x>)[a](y)\n\n[p]: x", 0),
            ("*![](x)*", "*![](x)*", 1),
            ("# [![a](x)](y)", "# [![a](x)](y)", 1),
            ("# ![a](x)", "# ![a](x)", 1),
            (
                "|![a](x)|\n|---|\n|[![b](x)](y)|",
                "|![a](x)|\n|---|\n|[![b](x)](y)|",
                2,
            ),
        ] {
            let ready = ready(source);
            assert_eq!((&*ready.source, ready.hidden), (drawn, hidden), "{source}");
        }
    }
}
