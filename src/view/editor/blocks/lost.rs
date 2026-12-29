//! Finds the addresses at the end of a Markdown text that no link uses, such as `[Todo]: Fix`. The
//! reader takes them for definitions and says nothing about them; the user would lose their words.

use std::collections::{HashSet, VecDeque};
use std::ops::Range;

use rune_markdown::{Event, LinkType, Tag, TagEnd};

/// Whether the event is about something that holds blocks, so that its signs belong to none.
pub(super) fn holds(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Start(Tag::List(_) | Tag::Item | Tag::BlockQuote(_) | Tag::FootnoteDefinition(_))
            | Event::End(
                TagEnd::List(_) | TagEnd::Item | TagEnd::BlockQuote(_) | TagEnd::FootnoteDefinition
            )
    )
}

/// A name as the reader compares it.
fn plain(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

/// The name in front of a definition.
fn name(line: &str) -> String {
    let mut escaped = false;
    let inner = line.trim_start_matches('[');
    let end = inner.find(|c| {
        let ends = c == ']' && !escaped;
        escaped = c == '\\' && !escaped;
        ends
    });
    plain(&inner[..end.unwrap_or(inner.len())])
}

/// A line without the signs of the lists and quotes that it stands in.
fn bare(mut line: &str) -> &str {
    loop {
        line = line.trim_start_matches([' ', '\t', '>']);
        let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let sign = match line[digits..].chars().next() {
            Some('.' | ')') if digits > 0 => digits + 1,
            Some('-' | '*' | '+') if digits == 0 => 1,
            _ => return line,
        };
        if !line[sign..].starts_with([' ', '\t']) {
            return line;
        }
        line = &line[sign..];
    }
}

/// The definitions without a link, each with its place.
pub(super) fn definitions(
    source: &str,
    events: &[(Event<'_>, Range<usize>)],
) -> VecDeque<(usize, String)> {
    if !source.contains("]:") {
        return VecDeque::new();
    }
    let mut used = HashSet::new();
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut seen = 0;
    let mut look = |from: usize, to: usize| {
        let mut at = from;
        let mut open = false;
        for full in source.get(from..to).unwrap_or_default().split('\n') {
            // The reader also takes a carriage return alone for the end of a line.
            let whole = full.strip_suffix('\r').unwrap_or(full);
            let mut inner = at;
            for line in whole.split('\r') {
                let words = bare(line).trim_end();
                if words.starts_with('[') && !words.starts_with("[^") {
                    found.push((inner, words.to_owned()));
                    open = true;
                } else if words.is_empty() {
                    open = false;
                } else if open && let Some((_, last)) = found.last_mut() {
                    last.push(' ');
                    last.push_str(words);
                }
                inner += line.len() + 1;
            }
            at += full.len() + 1;
        }
    };
    for (event, range) in events {
        if let Event::Start(Tag::Link { link_type, id, .. } | Tag::Image { link_type, id, .. }) =
            event
            && matches!(
                link_type,
                LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut
            )
        {
            used.insert(plain(id));
        }
        if !holds(event) {
            if range.start > seen {
                look(seen, range.start);
            }
            seen = seen.max(range.end);
        }
    }
    look(seen, source.len());
    // Only the first one with a name gives its links their address.
    found.retain(|(_, words)| !used.remove(&name(words)));
    found.into()
}
