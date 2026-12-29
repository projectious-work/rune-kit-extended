//! Links and pictures of a line. A sign that stands half in one, or in its address, would destroy
//! it, so formats have to know where they are.

use std::ops::Range;

use super::inline::Style;
use super::spans::Span;

/// The deepest brackets in an address that Markdown reads.
const DEPTH: usize = 32;

/// The links, pictures and plain addresses in the part `line` of a text, by their place. `code`
/// holds the inline code of the line; it loses what turns out to be part of an address.
pub(super) fn links(text: &str, line: &Range<usize>, code: &mut Vec<Span>) -> Vec<Span> {
    let part = &text[line.clone()];
    if !part.contains(['[', '<']) && !part.contains("://") && !part.contains("www.") {
        return Vec::new();
    }
    let mut out = bracketed(text, line, code);
    out.sort_by_key(|span| (span.outer.start, usize::MAX - span.outer.end));
    let mut holes = out.iter().filter(|l| l.style != Style::Link).peekable();
    let mut hidden = out.iter().filter(|l| l.style == Style::Link).peekable();
    code.retain(|code| {
        // Only what lies in a label, or in no link at all, is code.
        while holes.next_if(|l| l.outer.end <= code.outer.start).is_some() {}
        while hidden
            .next_if(|l| l.outer.end <= code.outer.start)
            .is_some()
        {}
        let clear = |l: &&Span| code.outer.end <= l.outer.start;
        holes.peek().is_none_or(|l| clear(l))
            && hidden.peek().is_none_or(|l| {
                clear(l) || (l.inner.start <= code.outer.start && code.outer.end <= l.inner.end)
            })
    });
    let mut plain = addresses(text, line, &out, code);
    out.append(&mut plain);
    out.sort_by_key(|span| (span.outer.start, usize::MAX - span.outer.end));
    out
}

/// A bracket that may begin a link.
struct Open {
    at: usize,
    image: bool,
    /// A link holds no other link.
    dead: bool,
}

fn bracketed(text: &str, line: &Range<usize>, code: &[Span]) -> Vec<Span> {
    let bytes = text.as_bytes();
    let mut code = code.iter().peekable();
    let mut out: Vec<Span> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    // Before this place every bracket for a link is dead already.
    let mut dead = 0;
    let mut at = line.start;
    while at < line.end {
        while code.next_if(|span| span.outer.start < at).is_some() {}
        if let Some(span) = code.next_if(|span| span.outer.start == at) {
            at = span.outer.end;
            continue;
        }
        match bytes[at] {
            b'\\' => at += 1 + usize::from(bytes.get(at + 1).is_some_and(u8::is_ascii_punctuation)),
            b'[' => {
                let image = at > line.start && bytes[at - 1] == b'!';
                let image = image && !escaped(bytes, at - 1, line.start);
                open.push(Open {
                    at,
                    image,
                    dead: false,
                });
                at += 1;
            }
            b'<' => match scheme_address(bytes, at, line.end) {
                Some(end) => {
                    out.push(Span {
                        style: Style::Address,
                        outer: at..end,
                        inner: at..at,
                    });
                    at = end;
                }
                None => at += 1,
            },
            b']' => {
                let found = open.pop().filter(|open| !open.dead);
                dead = dead.min(open.len());
                let end = found.as_ref().and_then(|_| target(bytes, at + 1, line.end));
                let (Some(from), Some(end)) = (found, end) else {
                    at += 1;
                    continue;
                };
                let label = from.at + 1..at;
                if from.image {
                    out.push(Span {
                        style: Style::Image,
                        outer: from.at - 1..end,
                        inner: from.at - 1..from.at - 1,
                    });
                } else {
                    for other in &mut open[dead..] {
                        other.dead |= !other.image;
                    }
                    dead = open.len();
                    out.push(Span {
                        style: Style::Link,
                        outer: from.at..end,
                        inner: label,
                    });
                }
                at = end;
            }
            _ => at += 1,
        }
    }
    out
}

fn escaped(bytes: &[u8], at: usize, start: usize) -> bool {
    let signs = bytes[start..at].iter().rev().take_while(|b| **b == b'\\');
    signs.count() % 2 == 1
}

/// The end of `(address "title")` or `[name]` behind the label of a link.
fn target(bytes: &[u8], at: usize, end: usize) -> Option<usize> {
    let of = |at: usize| (at < end).then(|| bytes[at]);
    let space = |mut at: usize| {
        while of(at).is_some_and(|b| b.is_ascii_whitespace()) {
            at += 1;
        }
        at
    };
    match of(at)? {
        b'[' => {
            let mut to = at + 1;
            while !matches!(of(to)?, b']') {
                if of(to)? == b'[' {
                    return None;
                }
                to += 1 + usize::from(of(to)? == b'\\');
            }
            return (to > at + 1).then_some(to + 1);
        }
        b'(' => {}
        _ => return None,
    }
    let mut to = space(at + 1);
    let from = to;
    if of(to)? == b'<' {
        to += 1;
        while of(to)? != b'>' {
            if of(to)? == b'<' {
                return None;
            }
            to += 1 + usize::from(of(to)? == b'\\');
        }
        to += 1;
    } else {
        let mut depth = 0;
        loop {
            match of(to)? {
                b'(' if depth == DEPTH => return None,
                b'(' => depth += 1,
                b')' if depth == 0 => break,
                b')' => depth -= 1,
                b'\\' if of(to + 1).is_some_and(|b| b.is_ascii_punctuation()) => to += 1,
                b if b.is_ascii_whitespace() || b.is_ascii_control() => break,
                _ => {}
            }
            to += 1;
        }
        if depth > 0 {
            return None;
        }
    }
    let gap = space(to);
    if gap > to && to > from {
        let close = match of(gap)? {
            b'"' => b'"',
            b'\'' => b'\'',
            b'(' => b')',
            b')' => return Some(gap + 1),
            _ => return None,
        };
        to = gap + 1;
        while of(to)? != close {
            if close == b')' && of(to)? == b'(' {
                return None;
            }
            to += 1 + usize::from(of(to)? == b'\\');
        }
        to = space(to + 1);
    } else {
        to = gap;
    }
    (of(to)? == b')').then_some(to + 1)
}

/// The end of `<scheme:address>`.
fn scheme_address(bytes: &[u8], at: usize, end: usize) -> Option<usize> {
    let rest = &bytes[at + 1..end];
    let scheme = rest
        .iter()
        .take(DEPTH + 1)
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        .count();
    let known = (2..=DEPTH).contains(&scheme) && rest[0].is_ascii_alphabetic();
    if !known || rest.get(scheme) != Some(&b':') {
        return None;
    }
    let stop = |b: &u8| matches!(b, b'<' | b'>') || b.is_ascii_whitespace();
    let len = rest.iter().position(stop)?;
    (rest[len] == b'>').then_some(at + len + 2)
}

/// Addresses that stand in the text without any sign.
fn addresses(text: &str, line: &Range<usize>, links: &[Span], code: &[Span]) -> Vec<Span> {
    let mut holes: Vec<_> = links.iter().chain(code).map(|span| &span.outer).collect();
    holes.sort_by_key(|hole| hole.start);
    let mut holes = holes.into_iter().peekable();
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = line.start;
    while at < line.end {
        if let Some(hole) = holes.next_if(|hole| hole.start <= at) {
            at = at.max(hole.end);
            continue;
        }
        let free = at == line.start
            || bytes[at - 1].is_ascii_whitespace()
            || matches!(bytes[at - 1], b'*' | b'_' | b'~' | b'(');
        let begins = |sign: &str| {
            let to = at + sign.len();
            to < line.end && bytes[at..to].eq_ignore_ascii_case(sign.as_bytes())
        };
        if !free || !["https://", "http://", "www."].iter().any(|s| begins(s)) {
            at += 1;
            continue;
        }
        let limit = holes.peek().map_or(line.end, |hole| hole.start);
        let rest = &text[at..limit];
        let len = rest.find(|c: char| c.is_whitespace() || c == '<');
        let mut rest = &rest[..len.unwrap_or(rest.len())];
        let next = at + rest.len();
        let count = |rest: &str, sign| rest.matches(sign).count();
        let mut over = count(rest, ')').saturating_sub(count(rest, '('));
        while let Some(last) = rest.chars().next_back() {
            match last {
                ')' if over > 0 => over -= 1,
                '?' | '!' | '.' | ',' | ':' | ';' | '*' | '_' | '~' | '\'' | '"' => {}
                _ => break,
            }
            rest = &rest[..rest.len() - last.len_utf8()];
        }
        out.push(Span {
            style: Style::Address,
            outer: at..at + rest.len(),
            inner: at..at,
        });
        at = next.max(at + 1);
    }
    out
}
