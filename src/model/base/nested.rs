//! Where a caret stands in a text of values within each other, such as JSON and WaveJSON
//! (`notation-source`).

use std::ops::Range;

/// The most brackets within each other that help is given for.
const DEEPEST: usize = 64;

/// A list or an object that is open at the caret.
#[derive(Debug, Default)]
pub(crate) struct Level {
    /// Whether it holds values with names.
    pub(crate) object: bool,
    /// The names that it has so far.
    pub(crate) names: Vec<String>,
    /// How many values were read before the one at the caret.
    pub(crate) count: usize,
    /// The name of the value that is being read.
    pub(crate) name: Option<String>,
}

/// What can stand at the caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// The name of a value.
    Name,
    /// The colon behind a name.
    Colon,
    /// A value.
    Value,
    /// The end of a list or an object, or a comma.
    After,
}

/// The place of a caret.
#[derive(Debug)]
pub(crate) struct Nested {
    pub(crate) levels: Vec<Level>,
    pub(crate) slot: Slot,
    /// The bytes of what is being typed, without its quotation mark.
    pub(crate) typed: Range<usize>,
    /// The quotation mark of an open text.
    pub(crate) quote: Option<char>,
}

impl Nested {
    /// Reads what stands before the caret; `None` within a comment and where brackets lie too deep.
    pub(crate) fn read(before: &str) -> Option<Nested> {
        let mut out = Nested {
            levels: Vec::new(),
            slot: Slot::Value,
            typed: before.len()..before.len(),
            quote: None,
        };
        let mut at = 0;
        while let Some(c) = before[at..].chars().next() {
            let from = at;
            at += c.len_utf8();
            match c {
                '{' | '[' => {
                    if out.levels.len() == DEEPEST {
                        return None;
                    }
                    let object = c == '{';
                    out.levels.push(Level {
                        object,
                        ..Level::default()
                    });
                    out.slot = if object { Slot::Name } else { Slot::Value };
                }
                '}' | ']' => {
                    out.levels.pop();
                    out.slot = Slot::After;
                }
                ',' => out.comma(),
                ':' => out.slot = Slot::Value,
                '"' | '\'' => {
                    let end = closing(&before[at..], c);
                    let Some(end) = end else {
                        out.quote = Some(c);
                        out.typed = at..before.len();
                        return Some(out);
                    };
                    out.took(&before[at..at + end]);
                    at += end + 1;
                }
                '/' if before[at..].starts_with('/') => {
                    at += before[at..].find('\n')?;
                }
                '/' if before[at..].starts_with('*') => {
                    at += before[at..].find("*/")? + 2;
                }
                c if is_bare(c) => {
                    let rest = &before[from..];
                    at = from + rest.len() - rest.trim_start_matches(is_bare).len();
                    if at == before.len() {
                        out.typed = from..at;
                        return Some(out);
                    }
                    out.took(&before[from..at]);
                }
                _ => {}
            }
        }
        Some(out)
    }

    fn comma(&mut self) {
        let object = self.levels.last_mut().is_some_and(|level| {
            level.count += 1;
            level.name = None;
            level.object
        });
        self.slot = if object { Slot::Name } else { Slot::Value };
    }

    /// A whole word or text was read.
    fn took(&mut self, text: &str) {
        self.slot = match (self.slot, self.levels.last_mut()) {
            (Slot::Name, Some(level)) => {
                level.names.push(text.to_owned());
                level.name = Some(text.to_owned());
                Slot::Colon
            }
            _ => Slot::After,
        };
    }

    /// The names under which the open values stand, from the outside in; a list has none.
    pub(crate) fn path(&self) -> Vec<&str> {
        let names = self.levels.iter().filter_map(|level| level.name.as_deref());
        names.collect()
    }

    /// Whether the open list or object has a value with this name.
    pub(crate) fn has(&self, name: &str) -> bool {
        let level = self.levels.last();
        level.is_some_and(|level| level.names.iter().any(|n| n == name))
    }
}

/// A sign of a name or a number without quotes.
pub(crate) fn is_bare(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '$' | '.' | '-' | '+')
}

/// Where the text ends that this quotation mark opened.
fn closing(rest: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in rest.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return Some(at),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_place_of_the_caret_is_known() {
        let at = |text: &str| Nested::read(text).unwrap();
        let place = at("{ signal: [{ name: 'a b', wa");
        assert_eq!((place.slot, place.typed), (Slot::Name, 26..28));
        let place = at("{ signal: [{ name: 'a', wave: '01");
        assert_eq!((place.slot, place.quote), (Slot::Value, Some('\'')));
        assert_eq!(place.path(), ["signal", "wave"]);
        assert!(place.has("name"));
        assert_eq!(at("{\"a\": [1, 2").levels[1].count, 1);
        assert_eq!(at("{\"a\" ").slot, Slot::Colon);
        assert_eq!(at("{\"a\": {} ").slot, Slot::After);
        assert!(Nested::read("{ // word").is_none());
        assert!(Nested::read(&"[".repeat(99)).is_none());
        assert_eq!(at("]]}").slot, Slot::After);
    }
}
