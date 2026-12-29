//! Reads JSON (RFC 8259) into a flat list of its values, in the order of the text (`json-tree`).
//!
//! The reader calls itself nowhere, so no text can exhaust the stack.

use std::borrow::Cow;
use std::fmt;
use std::ops::Range;

/// The most that is read of one text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonLimits {
    /// Bytes of the text.
    pub bytes: usize,
    /// Values, counted with the lists and objects that hold others.
    pub values: usize,
    /// How deep lists and objects lie in each other.
    pub depth: usize,
}

impl Default for JsonLimits {
    fn default() -> JsonLimits {
        JsonLimits {
            bytes: 16_777_216,
            values: 500_000,
            depth: 256,
        }
    }
}

/// What is wrong with a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum JsonFault {
    /// Something else than JSON stands there.
    Syntax,
    /// The text ends too early.
    End,
    /// It is larger than the limit with this name.
    Limit(&'static str),
}

/// Where a text is no JSON. It holds nothing of the text itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("line {line}, column {column}: {}", match fault {
    JsonFault::Syntax => "not JSON",
    JsonFault::End => "the text ends too early",
    JsonFault::Limit(name) => name,
})]
pub struct JsonError {
    /// What is wrong.
    pub fault: JsonFault,
    /// The line, from 1.
    pub line: usize,
    /// The character in the line, from 1.
    pub column: usize,
}

/// The kind of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonKind {
    /// Values with names.
    Object,
    /// Values in an order.
    List,
    /// A text.
    Text,
    /// A number, kept as it is written.
    Number,
    /// `true` or `false`.
    Bool,
    /// `null`.
    Null,
}

impl JsonKind {
    /// Whether it holds other values.
    pub fn is_branch(self) -> bool {
        matches!(self, JsonKind::Object | JsonKind::List)
    }
}

/// One value. Its children follow it, up to `end`.
pub(super) struct Node {
    pub(super) kind: JsonKind,
    /// The value in the text, with its quotes or brackets.
    pub(super) value: Range<usize>,
    /// The name in the text, with its quotes; empty in a list.
    pub(super) name: Range<usize>,
    pub(super) parent: usize,
    /// The place among the values of its parent.
    pub(super) place: usize,
    /// How many values it holds itself.
    pub(super) count: usize,
    /// The index after the last value inside it.
    pub(super) end: usize,
    pub(super) depth: usize,
}

/// A JSON text with the place of each of its values. Its debug output leaves the content out.
pub struct JsonDocument {
    text: String,
    pub(super) nodes: Vec<Node>,
}

impl fmt::Debug for JsonDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonDocument")
            .field("values", &self.nodes.len())
            .finish_non_exhaustive()
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    limits: &'a JsonLimits,
    nodes: Vec<Node>,
}

impl JsonDocument {
    /// Reads a whole text. A name that occurs twice in an object is kept twice, and a number keeps
    /// all of its digits.
    pub fn parse(text: impl Into<String>, limits: &JsonLimits) -> Result<JsonDocument, JsonError> {
        let text = text.into();
        let mut reader = Reader {
            text: &text,
            at: 0,
            limits,
            nodes: Vec::new(),
        };
        match reader.read() {
            Ok(()) => {
                let nodes = reader.nodes;
                Ok(JsonDocument { text, nodes })
            }
            Err(fault) => {
                let before = text.get(..reader.at).unwrap_or_default();
                let line = before.rfind('\n').map_or(0, |at| at + 1);
                Err(JsonError {
                    fault,
                    line: before.matches('\n').count() + 1,
                    column: before[line..].chars().count() + 1,
                })
            }
        }
    }

    /// The text as the host gave it.
    pub fn source(&self) -> &str {
        &self.text
    }

    /// How many values there are.
    #[allow(
        clippy::len_without_is_empty,
        reason = "a document has at least one value"
    )]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// The kind of a value.
    pub fn kind(&self, value: usize) -> Option<JsonKind> {
        self.nodes.get(value).map(|n| n.kind)
    }

    /// How many values it holds itself, not counting what those hold.
    pub fn count(&self, value: usize) -> usize {
        self.nodes.get(value).map_or(0, |n| n.count)
    }

    /// The value as it stands in the text, such as a text with its quotes.
    pub fn raw(&self, value: usize) -> &str {
        self.nodes
            .get(value)
            .and_then(|n| self.text.get(n.value.clone()))
            .unwrap_or_default()
    }

    /// The name of a value in its object.
    pub fn name(&self, value: usize) -> Option<Cow<'_, str>> {
        let name = &self.nodes.get(value)?.name;
        (!name.is_empty()).then(|| decode(&self.text[name.clone()]))
    }

    /// A text without its quotes and with its escapes read; any other value as it is written.
    pub fn shown(&self, value: usize) -> Cow<'_, str> {
        let raw = self.raw(value);
        match self.kind(value) {
            Some(JsonKind::Text) => decode(raw),
            _ => raw.into(),
        }
    }

    /// The way to a value as a JSONPath (RFC 9535), such as `$.orders[3]['due date']`.
    pub fn path(&self, value: usize) -> String {
        let mut parts = Vec::new();
        let mut at = value;
        while let Some(node) = self.nodes.get(at).filter(|_| at > 0) {
            parts.push(match self.name(at) {
                None => format!("[{}]", node.place),
                Some(name) if plain(&name) => format!(".{name}"),
                Some(name) => format!("['{}']", quoted(&name)),
            });
            at = node.parent;
        }
        parts.reverse();
        format!("${}", parts.concat())
    }
}

/// Whether a name can stand after a dot in a path.
fn plain(name: &str) -> bool {
    let first = |c: char| c == '_' || c.is_alphabetic();
    name.starts_with(first) && name.chars().all(|c| first(c) || c.is_ascii_digit())
}

fn quoted(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '\'' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out
}

/// The content of a text in quotes. A half of a pair of units becomes the sign for a lost character.
fn decode(raw: &str) -> Cow<'_, str> {
    let inner = raw
        .strip_prefix('"')
        .and_then(|raw| raw.strip_suffix('"'))
        .unwrap_or(raw);
    if !inner.contains('\\') {
        return inner.into();
    }
    let mut out = String::with_capacity(inner.len());
    let mut units: Vec<u16> = Vec::new();
    let mut rest = inner;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let escape = if c == '\\' { rest.chars().next() } else { None };
        if let (Some('u'), Some(unit)) = (
            escape,
            rest.get(1..5)
                .and_then(|hex| u16::from_str_radix(hex, 16).ok()),
        ) {
            units.push(unit);
            rest = &rest[5..];
            continue;
        }
        out.push_str(&String::from_utf16_lossy(&units));
        units.clear();
        let Some(escape) = escape else {
            out.push(c);
            continue;
        };
        rest = &rest[escape.len_utf8()..];
        out.push(match escape {
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            other => other,
        });
    }
    out.push_str(&String::from_utf16_lossy(&units));
    out.into()
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// The fault of the byte that is next.
    fn wrong(&self) -> JsonFault {
        if self.at >= self.text.len() {
            JsonFault::End
        } else {
            JsonFault::Syntax
        }
    }

    fn read(&mut self) -> Result<(), JsonFault> {
        if self.text.len() > self.limits.bytes {
            return Err(JsonFault::Limit("bytes"));
        }
        if self.text.starts_with('\u{feff}') {
            self.at = '\u{feff}'.len_utf8();
        }
        // The lists and objects that are open, the innermost last.
        let mut open: Vec<usize> = Vec::new();
        self.value(&mut open, 0..0)?;
        while let Some(&holder) = open.last() {
            self.space();
            let object = self.nodes[holder].kind == JsonKind::Object;
            let close = if object { b'}' } else { b']' };
            if self.peek() == Some(close) {
                self.at += 1;
                let end = self.nodes.len();
                let node = &mut self.nodes[holder];
                (node.value.end, node.end) = (self.at, end);
                open.pop();
                continue;
            }
            if self.nodes[holder].count > 0 {
                self.expect(b',')?;
                self.space();
            }
            let name = if object {
                let name = self.string()?;
                self.space();
                self.expect(b':')?;
                name
            } else {
                0..0
            };
            self.value(&mut open, name)?;
        }
        self.space();
        if self.at < self.text.len() {
            return Err(JsonFault::Syntax);
        }
        Ok(())
    }

    fn expect(&mut self, byte: u8) -> Result<(), JsonFault> {
        if self.peek() != Some(byte) {
            return Err(self.wrong());
        }
        self.at += 1;
        Ok(())
    }

    /// Reads a single value, or the opening bracket of one that holds others.
    fn value(&mut self, open: &mut Vec<usize>, name: Range<usize>) -> Result<(), JsonFault> {
        self.space();
        if self.nodes.len() >= self.limits.values {
            return Err(JsonFault::Limit("values"));
        }
        let from = self.at;
        let kind = match self.peek() {
            Some(b'{') => JsonKind::Object,
            Some(b'[') => JsonKind::List,
            Some(b'"') => JsonKind::Text,
            Some(b'-' | b'0'..=b'9') => JsonKind::Number,
            Some(b't' | b'f') => JsonKind::Bool,
            Some(b'n') => JsonKind::Null,
            _ => return Err(self.wrong()),
        };
        match kind {
            JsonKind::Object | JsonKind::List => {
                if open.len() >= self.limits.depth {
                    return Err(JsonFault::Limit("depth"));
                }
                self.at += 1;
            }
            JsonKind::Text => {
                self.string()?;
            }
            JsonKind::Number => self.number()?,
            JsonKind::Bool | JsonKind::Null => {
                let rest = &self.text[from..];
                let word = ["true", "false", "null"]
                    .into_iter()
                    .find(|word| rest.starts_with(word))
                    .ok_or(JsonFault::Syntax)?;
                self.at += word.len();
            }
        }
        let at = self.nodes.len();
        let parent = open.last().copied().unwrap_or(0);
        let mut place = 0;
        if let Some(holder) = open.last().and_then(|&holder| self.nodes.get_mut(holder)) {
            place = holder.count;
            holder.count += 1;
        }
        self.nodes.push(Node {
            kind,
            value: from..self.at,
            name,
            parent,
            place,
            count: 0,
            end: at + 1,
            depth: open.len(),
        });
        if kind.is_branch() {
            open.push(at);
        }
        Ok(())
    }

    /// Reads a text and gives its place with the quotes.
    fn string(&mut self) -> Result<Range<usize>, JsonFault> {
        let from = self.at;
        self.expect(b'"')?;
        loop {
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(from..self.at);
                }
                Some(b'\\') => {
                    self.at += 1;
                    match self.peek() {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                            self.at += 1;
                        }
                        Some(b'u') => {
                            self.at += 1;
                            for _ in 0..4 {
                                if !self.peek().is_some_and(|b| b.is_ascii_hexdigit()) {
                                    return Err(self.wrong());
                                }
                                self.at += 1;
                            }
                        }
                        _ => return Err(self.wrong()),
                    }
                }
                Some(byte) if byte >= b' ' => {
                    // The bytes of one character stay together, so that an error has a place.
                    self.at += 1;
                    while !self.text.is_char_boundary(self.at) {
                        self.at += 1;
                    }
                }
                _ => return Err(self.wrong()),
            }
        }
    }

    fn digits(&mut self) -> Result<(), JsonFault> {
        let from = self.at;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.at += 1;
        }
        if self.at == from {
            Err(self.wrong())
        } else {
            Ok(())
        }
    }

    fn number(&mut self) -> Result<(), JsonFault> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        if self.peek() == Some(b'0') {
            self.at += 1;
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<JsonDocument, JsonError> {
        JsonDocument::parse(text, &JsonLimits::default())
    }

    #[test]
    fn jst001_values_keep_their_order_and_their_text() {
        let text = r#" {"b": [1, -0.50e+3, "a\u00e9\n"], "a": {}, "a": null, "due date": true} "#;
        let read = read(text).unwrap();
        assert_eq!(read.len(), 8);
        assert_eq!(read.count(0), 4);
        assert_eq!(read.raw(3), "-0.50e+3");
        assert_eq!(read.shown(4), "aé\n");
        assert_eq!(read.raw(1), r#"[1, -0.50e+3, "a\u00e9\n"]"#);
        assert_eq!(read.name(5).unwrap(), "a");
        assert_eq!(read.name(6).unwrap(), "a", "a repeated name is not lost");
        assert_eq!(read.path(4), "$.b[2]");
        assert_eq!(read.path(7), "$['due date']");
        assert_eq!(read.path(0), "$");
        assert!(!format!("{read:?}").contains("due"));
    }

    #[test]
    fn jst002_pairs_of_units_and_halves() {
        let read = read(r#"["\ud83d\ude00", "\ud83d", "\"\\\/"]"#).unwrap();
        assert_eq!(read.shown(1), "😀");
        assert_eq!(read.shown(2), "\u{fffd}");
        assert_eq!(read.shown(3), "\"\\/");
    }

    #[test]
    fn jst003_faults_have_their_place() {
        for (text, fault, line, column) in [
            ("", JsonFault::End, 1, 1),
            ("{\n  \"ä\": 01}", JsonFault::Syntax, 2, 9),
            ("[1,]", JsonFault::Syntax, 1, 4),
            ("[1 2]", JsonFault::Syntax, 1, 4),
            ("[1", JsonFault::End, 1, 3),
            ("{\"a\" 1}", JsonFault::Syntax, 1, 6),
            ("{a: 1}", JsonFault::Syntax, 1, 2),
            ("\"\\x\"", JsonFault::Syntax, 1, 3),
            ("\"a\nb\"", JsonFault::Syntax, 1, 3),
            ("nul", JsonFault::Syntax, 1, 1),
            ("1.", JsonFault::End, 1, 3),
            ("[] []", JsonFault::Syntax, 1, 4),
        ] {
            let error = read(text).unwrap_err();
            assert_eq!(
                error,
                JsonError {
                    fault,
                    line,
                    column
                },
                "{text}"
            );
        }
    }

    #[test]
    fn jst004_limits_end_the_reading() {
        let limits = JsonLimits {
            bytes: 100,
            values: 5,
            depth: 3,
        };
        let fault = |text: &str| JsonDocument::parse(text, &limits).unwrap_err().fault;
        assert_eq!(fault("[[[[]]]]"), JsonFault::Limit("depth"));
        assert_eq!(fault("[1,2,3,4,5]"), JsonFault::Limit("values"));
        assert_eq!(fault(&" ".repeat(101)), JsonFault::Limit("bytes"));
        // The default depth is far below what a reader that calls itself could stand.
        assert_eq!(
            read(&"[".repeat(1_000_000)).unwrap_err().fault,
            JsonFault::Limit("depth")
        );
    }
}
