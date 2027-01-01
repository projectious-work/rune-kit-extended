//! Pieces of the text that remember where they stand in it, also after the values of variables were put
//! in, and the search for brackets that belong together.

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use super::{DEEPEST, Fault, Work};

const MACROS: &str = "These macros lie too deep within each other.";

/// A run of letters of a text that was put together, and the bytes of the first text that it comes from.
struct Stretch {
    out: usize,
    at: Range<usize>,
    /// Whether each byte comes from the one at the same distance; else all stand for the whole range.
    same: bool,
}

struct Source {
    text: String,
    /// Empty for the first text itself.
    from: Vec<Stretch>,
}

/// A piece of a text.
#[derive(Clone)]
pub(super) struct Bit {
    source: Rc<Source>,
    at: Range<usize>,
}

/// The variables with their values.
pub(super) type Values = BTreeMap<String, String>;

impl Bit {
    /// The whole of the first text.
    pub(super) fn new(text: String) -> Bit {
        let at = 0..text.len();
        let source = Source {
            text,
            from: Vec::new(),
        };
        Bit {
            source: Rc::new(source),
            at,
        }
    }

    pub(super) fn text(&self) -> &str {
        &self.source.text[self.at.clone()]
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text().trim().is_empty()
    }

    /// A part of it, by bytes of its own text.
    pub(super) fn part(&self, range: Range<usize>) -> Bit {
        Bit {
            source: Rc::clone(&self.source),
            at: self.at.start + range.start..self.at.start + range.end,
        }
    }

    /// It without spaces around it.
    pub(super) fn trim(&self) -> Bit {
        let text = self.text();
        let start = text.len() - text.trim_start().len();
        self.part(start..start + text.trim().len())
    }

    /// It without spaces and without the braces that hold all of it.
    pub(super) fn bare(&self) -> Bit {
        let mut own = self.trim();
        // Each round takes a pair away, so long rows of braces could cost much.
        for _ in 0..4 {
            let text = own.text();
            if !text.starts_with('{') || close(text, 0) != Some(text.len() - 1) {
                break;
            }
            own = own.part(1..text.len() - 1).trim();
        }
        own
    }

    /// Its bytes in the first text.
    pub(super) fn place(&self) -> Range<usize> {
        self.place_of(0..self.at.len())
    }

    /// The bytes in the first text of a part of it.
    pub(super) fn place_of(&self, range: Range<usize>) -> Range<usize> {
        let (start, end) = (self.at.start + range.start, self.at.start + range.end);
        let from = &self.source.from;
        if from.is_empty() {
            return start..end;
        }
        let find = |at: usize| &from[from.partition_point(|s| s.out <= at).max(1) - 1];
        let first = find(start);
        let begin = if first.same {
            first.at.start + (start - first.out).min(first.at.len())
        } else {
            first.at.start
        };
        if start == end {
            return begin..begin;
        }
        let last = find(end - 1);
        let stop = if last.same {
            last.at.start + (end - last.out).min(last.at.len())
        } else {
            last.at.end
        };
        begin..stop.max(begin)
    }

    /// The same with the values of the variables in place of their names, and with those in the values.
    pub(super) fn filled(&self, values: &Values, work: &mut Work) -> Result<Bit, Fault> {
        let mut own = self.clone();
        for _ in 0..DEEPEST {
            let next = own.filled_once(values, work)?;
            if Rc::ptr_eq(&next.source, &own.source) {
                return Ok(next);
            }
            own = next;
        }
        Err(Fault::ends(self.place(), MACROS))
    }

    fn filled_once(&self, values: &Values, work: &mut Work) -> Result<Bit, Fault> {
        let text = self.text();
        work.spend(text.len(), || self.place())?;
        if values.is_empty() || !text.contains('\\') {
            return Ok(self.clone());
        }
        let (mut out, mut from) = (String::new(), Vec::new());
        let (mut at, mut kept) = (0, 0);
        let (mut open, mut seen) = (Vec::new(), 0);
        let keep = |range: Range<usize>, out: &mut String, from: &mut Vec<Stretch>| {
            if !range.is_empty() {
                from.push(Stretch {
                    out: out.len(),
                    at: self.place_of(range.clone()),
                    same: self.source.from.is_empty(),
                });
                out.push_str(&text[range]);
            }
        };
        while let Some(found) = text[at..].find('\\') {
            let begin = at + found;
            let name = letters(&text[begin + 1..]);
            let end = begin + 1 + name.len();
            at = end.max(next(text, begin + 1));
            let Some(value) = values.get(name) else {
                continue;
            };
            // As in TeX, the spaces behind a name only end it.
            at = end + text[end..].len() - text[end..].trim_start_matches([' ', '\t']).len();
            for c in text[seen..begin].chars() {
                match c {
                    '[' | '{' => open.push(c),
                    ']' | '}' => drop(open.pop()),
                    _ => {}
                }
            }
            seen = begin;
            // Options are taken apart before their macros get values, so these words stay apart.
            let apart = ["of ", "and "]
                .iter()
                .any(|word| text[at..].starts_with(word));
            if apart && at > end && open.last() == Some(&'[') {
                at -= 1;
            }
            work.spend(value.len() + 1, || self.place())?;
            keep(kept..begin, &mut out, &mut from);
            from.push(Stretch {
                out: out.len(),
                at: self.place_of(begin..end),
                same: false,
            });
            out.push_str(value);
            kept = at;
        }
        if from.is_empty() {
            return Ok(self.clone());
        }
        keep(kept..text.len(), &mut out, &mut from);
        let at = 0..out.len();
        let source = Source { text: out, from };
        Ok(Bit {
            source: Rc::new(source),
            at,
        })
    }

    /// Its parts between signs that stand in no bracket.
    pub(super) fn split(&self, sign: char) -> Vec<Bit> {
        let (mut out, mut from) = (Vec::new(), 0);
        for at in free(self.text()) {
            if self.text()[at..].starts_with(sign) {
                out.push(self.part(from..at));
                from = at + sign.len_utf8();
            }
        }
        out.push(self.part(from..self.at.len()));
        out
    }

    /// What stands before and behind the first of these words that stands in no bracket.
    pub(super) fn cut(&self, word: &str) -> Option<(Bit, Bit)> {
        let text = self.text();
        let at = free(text).find(|at| text[*at..].starts_with(word))?;
        Some((self.part(0..at), self.part(at + word.len()..text.len())))
    }
}

/// The letters at the beginning.
pub(super) fn letters(text: &str) -> &str {
    let end = text.find(|c: char| !c.is_ascii_alphabetic());
    &text[..end.unwrap_or(text.len())]
}

/// The byte behind the letter at `at`.
pub(super) fn next(text: &str, at: usize) -> usize {
    at + text[at..].chars().next().map_or(0, char::len_utf8)
}

/// The places of the letters that stand in no bracket and no quotes.
fn free(text: &str) -> impl Iterator<Item = usize> {
    let (mut depth, mut quoted, mut escaped) = (0_usize, false, false);
    text.char_indices().filter_map(move |(at, c)| {
        if std::mem::take(&mut escaped) {
            return None;
        }
        match c {
            '\\' => escaped = true,
            '"' if depth == 0 => quoted = !quoted,
            _ if quoted => return None,
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth = depth.saturating_sub(1),
            _ => return (depth == 0).then_some(at),
        }
        None
    })
}

/// The place of the bracket that closes the one at `open`. What stands in braces is skipped, so that a
/// text may have any bracket there.
pub(super) fn close(text: &str, open: usize) -> Option<usize> {
    let begin = text[open..].chars().next()?;
    let end = match begin {
        '{' => '}',
        '[' => ']',
        _ => ')',
    };
    let (mut depth, mut braces, mut escaped) = (0_usize, 0_usize, false);
    for (at, c) in text[open..].char_indices() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        if c == '\\' {
            escaped = true;
        } else if begin != '{' && c == '{' {
            braces += 1;
        } else if begin != '{' && c == '}' {
            braces = braces.checked_sub(1)?;
        } else if braces == 0 && c == begin {
            depth += 1;
        } else if braces == 0 && c == end {
            depth -= 1;
            if depth == 0 {
                return Some(open + at);
            }
        }
    }
    None
}

/// The text with spaces in place of its comments, so that all other bytes keep their place.
pub(super) fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut comment, mut escaped) = (false, false);
    for c in text.chars() {
        if c == '\n' || c == '\r' {
            comment = false;
        } else if c == '%' && !escaped {
            comment = true;
        }
        escaped = c == '\\' && !escaped;
        if comment {
            out.extend(std::iter::repeat_n(' ', c.len_utf8()));
        } else {
            out.push(c);
        }
    }
    out
}

/// A piece that is read from its beginning to its end.
pub(super) struct Walk {
    pub(super) bit: Bit,
    pub(super) at: usize,
}

impl Walk {
    pub(super) fn new(bit: Bit) -> Walk {
        Walk { bit, at: 0 }
    }

    pub(super) fn rest(&self) -> &str {
        &self.bit.text()[self.at..]
    }

    pub(super) fn skip(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start().len();
    }

    /// The next letter that is no space.
    pub(super) fn peek(&mut self) -> Option<char> {
        self.skip();
        self.rest().chars().next()
    }

    /// Takes these signs if they come next.
    pub(super) fn takes(&mut self, signs: &str) -> bool {
        self.skip();
        let there = self.rest().starts_with(signs);
        if there {
            self.at += signs.len();
        }
        there
    }

    /// The word that comes next, without taking it.
    pub(super) fn word(&mut self) -> &str {
        self.skip();
        letters(self.rest())
    }

    /// Takes a word if it comes next as a whole.
    pub(super) fn takes_word(&mut self, word: &str) -> bool {
        let there = self.word() == word;
        if there {
            self.at += word.len();
        }
        there
    }

    /// What stands between this bracket, if it comes next, and the one that closes it.
    pub(super) fn group(&mut self, open: char) -> Result<Option<Bit>, Fault> {
        if self.peek() != Some(open) {
            return Ok(None);
        }
        let end = close(self.bit.text(), self.at).ok_or_else(|| {
            let at = self.at..self.at + 1;
            Fault::ends(self.bit.place_of(at), "Nothing closes this bracket.")
        })?;
        let inside = self.bit.part(self.at + 1..end);
        self.at = end + 1;
        Ok(Some(inside))
    }

    /// The bytes of the word or sign that comes next, for a mistake there.
    pub(super) fn here(&mut self) -> Range<usize> {
        self.skip();
        let rest = self.rest();
        let long = match rest.strip_prefix('\\') {
            Some(name) => 1 + letters(name).len(),
            None => letters(rest).len(),
        };
        let long = long.max(next(rest, 0));
        self.bit.place_of(self.at..self.at + long)
    }

    pub(super) fn wrong(&mut self, words: &'static str) -> Fault {
        Fault::new(self.here(), words)
    }
}
