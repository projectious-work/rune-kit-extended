//! A strict JSON reader with limits (RFC 8259): no comments, no trailing comma, no repeated
//! name, no number that is not finite.

use std::collections::HashSet;

use super::{BlockError, BlockFault, EmbedLimits};
use crate::model::base::effort::Sum;

/// A value and the byte where it starts.
pub(super) struct Node {
    pub(super) at: usize,
    pub(super) value: Json,
}

/// One JSON value.
pub(super) enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Node>),
    Object(Vec<(String, Node)>),
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    effort: Sum,
    items: usize,
    limits: EmbedLimits,
}

/// Reads the whole of `text` as one value.
pub(super) fn read(text: &str, limits: EmbedLimits) -> Result<Node, BlockError> {
    if text.len() > limits.embed_bytes {
        return Err(BlockError::new(BlockFault::Limit("embed_bytes"), "", 0));
    }
    let mut reader = Reader {
        text,
        at: 0,
        depth: 0,
        effort: Sum::default(),
        items: 0,
        limits,
    };
    let node = reader.value()?;
    reader.space();
    if reader.at < text.len() {
        return Err(reader.fail(BlockFault::NotJson));
    }
    Ok(node)
}

impl Reader<'_> {
    fn fail(&self, fault: BlockFault) -> BlockError {
        BlockError::new(fault, "", self.at)
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// Steps over `byte` after any space, if it is next.
    fn eat(&mut self, byte: u8) -> bool {
        self.space();
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, byte: u8) -> Result<(), BlockError> {
        if self.eat(byte) {
            Ok(())
        } else {
            Err(self.fail(BlockFault::NotJson))
        }
    }

    fn value(&mut self) -> Result<Node, BlockError> {
        self.space();
        let at = self.at;
        let value = match self.peek() {
            Some(b'{') => self.nested(Reader::object)?,
            Some(b'[') => self.nested(Reader::list)?,
            Some(b'"') => Json::Text(self.string()?),
            Some(b'-' | b'0'..=b'9') => Json::Number(self.number()?),
            _ => self.word()?,
        };
        Ok(Node { at, value })
    }

    fn nested(
        &mut self,
        inner: fn(&mut Self) -> Result<Json, BlockError>,
    ) -> Result<Json, BlockError> {
        if self.depth >= self.limits.embed_depth {
            return Err(self.fail(BlockFault::Limit("embed_depth")));
        }
        self.depth += 1;
        self.at += 1;
        let value = inner(self);
        self.depth -= 1;
        value
    }

    fn item(&mut self) -> Result<(), BlockError> {
        self.items += 1;
        if self.items > self.limits.embed_items {
            return Err(self.fail(BlockFault::Limit("embed_items")));
        }
        Ok(())
    }

    fn list(&mut self) -> Result<Json, BlockError> {
        let mut values = Vec::new();
        if self.eat(b']') {
            return Ok(Json::List(values));
        }
        loop {
            self.item()?;
            values.push(self.value()?);
            if !self.eat(b',') {
                self.expect(b']')?;
                return Ok(Json::List(values));
            }
        }
    }

    fn object(&mut self) -> Result<Json, BlockError> {
        let mut fields = Vec::new();
        let mut names = HashSet::new();
        if self.eat(b'}') {
            return Ok(Json::Object(fields));
        }
        loop {
            self.item()?;
            self.space();
            let at = self.at;
            if self.peek() != Some(b'"') {
                return Err(self.fail(BlockFault::NotJson));
            }
            let name = self.string()?;
            if !names.insert(name.clone()) {
                return Err(BlockError::new(BlockFault::RepeatedField, "", at));
            }
            self.expect(b':')?;
            fields.push((name, self.value()?));
            if !self.eat(b',') {
                self.expect(b'}')?;
                return Ok(Json::Object(fields));
            }
        }
    }

    fn word(&mut self) -> Result<Json, BlockError> {
        let words = [
            ("null", Json::Null),
            ("true", Json::Bool(true)),
            ("false", Json::Bool(false)),
        ];
        for (word, value) in words {
            if self.text[self.at..].starts_with(word) {
                self.at += word.len();
                return Ok(value);
            }
        }
        Err(self.fail(BlockFault::NotJson))
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Result<f64, BlockError> {
        let start = self.at;
        self.at += usize::from(self.peek() == Some(b'-'));
        let leading_zero = self.peek() == Some(b'0');
        let whole = self.digits();
        let mut ok = whole > 0 && !(leading_zero && whole > 1);
        if self.peek() == Some(b'.') {
            self.at += 1;
            ok &= self.digits() > 0;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            self.at += usize::from(matches!(self.peek(), Some(b'+' | b'-')));
            ok &= self.digits() > 0;
        }
        if !ok {
            return Err(self.fail(BlockFault::NotJson));
        }
        // The text is a number by the grammar above; it may still be too large to be finite.
        match self.text[start..self.at].parse::<f64>() {
            Ok(number) if number.is_finite() => Ok(number),
            _ => Err(BlockError::new(BlockFault::BadValue, "", start)),
        }
    }

    fn string(&mut self) -> Result<String, BlockError> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let rest = &self.text[self.at..];
            let plain = rest
                .find(|c: char| c == '"' || c == '\\' || c < ' ')
                .ok_or_else(|| self.fail(BlockFault::NotJson))?;
            out.push_str(&rest[..plain]);
            self.at += plain;
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    if self.effort.block_text(&out) {
                        return Err(self.fail(BlockFault::Limit("paragraph_effort")));
                    }
                    return Ok(out);
                }
                Some(b'\\') => out.push(self.escape()?),
                _ => return Err(self.fail(BlockFault::NotJson)),
            }
        }
    }

    fn escape(&mut self) -> Result<char, BlockError> {
        self.at += 1;
        let kind = self.peek().ok_or_else(|| self.fail(BlockFault::NotJson))?;
        self.at += 1;
        Ok(match kind {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => self.code_point()?,
            _ => return Err(self.fail(BlockFault::NotJson)),
        })
    }

    fn unit(&mut self) -> Result<u32, BlockError> {
        let hex = self.text.get(self.at..self.at + 4);
        let hex = hex.filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()));
        let unit = hex.and_then(|h| u32::from_str_radix(h, 16).ok());
        let unit = unit.ok_or_else(|| self.fail(BlockFault::NotJson))?;
        self.at += 4;
        Ok(unit)
    }

    /// The character of `\uXXXX`, also of the two halves of one beyond the first plane.
    fn code_point(&mut self) -> Result<char, BlockError> {
        let mut code = self.unit()?;
        if (0xd800..0xdc00).contains(&code) && self.text[self.at..].starts_with("\\u") {
            self.at += 2;
            let low = self.unit()?;
            if !(0xdc00..0xe000).contains(&low) {
                return Err(self.fail(BlockFault::NotJson));
            }
            code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
        }
        char::from_u32(code).ok_or_else(|| self.fail(BlockFault::NotJson))
    }
}
