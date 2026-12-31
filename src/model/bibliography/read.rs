//! Reads the notation of BibTeX and BibLaTeX.
//!
//! Such files are written by many programs and by hand. A mistake in one entry is told with its line,
//! and the others are read.

use std::collections::HashMap;

use super::entry::{Bibliography, Entry, EntryKind};
use crate::model::base::ModelError;
use crate::model::base::unseen::is_unseen;

/// The largest file that is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BibliographyLimits {
    /// Bytes of the file.
    pub bibliography_bytes: usize,
    /// Works in it.
    pub entries: usize,
    /// Fields of one work.
    pub fields: usize,
    /// Bytes of one value, with the words that stand for others put in.
    pub field_bytes: usize,
}

impl Default for BibliographyLimits {
    fn default() -> BibliographyLimits {
        BibliographyLimits {
            bibliography_bytes: 8_388_608,
            entries: 20_000,
            fields: 200,
            field_bytes: 65_536,
        }
    }
}

/// What is wrong at a place of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BibliographyProblem {
    /// The entry has no name for citations; it is left out.
    NoKey,
    /// The name is there already; the first entry counts.
    KeyTwice,
    /// A brace or quotation mark does not end, or the value is above its limit; the entry is left out.
    Open,
    /// A sign is missing between the fields; what follows is read as the next field.
    Separator,
    /// The entry goes on with something that is no field; the entry ends before it.
    Field,
    /// A word stands for no text; the word itself is shown.
    UnknownWord,
    /// A field is there twice; the first one counts.
    FieldTwice,
    /// The entry has more fields than the limit; the others are left out.
    TooManyFields,
    /// The file has too many mistakes; the rest was not read.
    TooMany,
}

/// A mistake in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BibliographyFault {
    /// What is wrong.
    pub problem: BibliographyProblem,
    /// The line, from 1.
    pub line: usize,
    /// The entry, if its name is known.
    pub key: Option<String>,
}

/// What a file holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BibliographyReading {
    /// The works that could be read.
    pub bibliography: Bibliography,
    /// The mistakes, in the order of the file.
    pub faults: Vec<BibliographyFault>,
}

/// From this many mistakes on, a file is no bibliography.
const FAULTS: usize = 1_000;
/// The most bytes of a key.
const KEY: usize = 200;

impl Bibliography {
    /// Reads a file. Only one above `bibliography_bytes` or `entries` is refused.
    ///
    /// ```
    /// # use rune_kit_extended::model::bibliography::{Bibliography, BibliographyLimits};
    /// let file = "@book{knuth84, author = {Donald E. Knuth}, title = {The {\\TeX}book}, year = 1984}";
    /// let read = Bibliography::read(file, &BibliographyLimits::default())?;
    /// let book = &read.bibliography.entries()[0];
    /// assert_eq!(book.authors()[0].family, "Knuth");
    /// assert_eq!(book.field("title"), Some("The TeXbook"));
    /// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
    /// ```
    pub fn read(
        source: &str,
        limits: &BibliographyLimits,
    ) -> Result<BibliographyReading, ModelError> {
        if source.len() > limits.bibliography_bytes {
            return Err(ModelError::LimitExceeded {
                limit: "bibliography_bytes",
            });
        }
        let mut reader = Reader {
            source,
            at: 0,
            counted: (0, 1),
            limits: *limits,
            words: HashMap::new(),
            // Words that stand for long texts must not make a small file large.
            budget: limits.bibliography_bytes.saturating_mul(2),
            out: BibliographyReading::default(),
        };
        reader.file()?;
        Ok(reader.out)
    }
}

struct Reader<'a> {
    source: &'a str,
    at: usize,
    /// A place and its line, from which later lines are counted.
    counted: (usize, usize),
    limits: BibliographyLimits,
    /// The texts that `@string` gives a name.
    words: HashMap<String, String>,
    budget: usize,
    out: BibliographyReading,
}

/// Whether the place after a brace or quotation mark was found.
enum Value {
    Read(String),
    Unknown(String),
    Open,
    None,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.at..]
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.at).copied()
    }

    fn spaces(&mut self) {
        self.at = self.source.len() - self.rest().trim_start().len();
    }

    /// A name of a type, field or word.
    fn name(&mut self) -> &'a str {
        let rest = self.rest();
        let ends = |c: char| !(c.is_alphanumeric() || "_-:.+/".contains(c));
        let end = rest.find(ends).unwrap_or(rest.len());
        self.at += end;
        &rest[..end]
    }

    fn fault(&mut self, problem: BibliographyProblem, at: usize, key: Option<&str>) {
        let (from, line) = self.counted;
        let line = if at >= from {
            line + self.source[from..at].matches('\n').count()
        } else {
            line - self.source[at..from].matches('\n').count()
        };
        self.counted = (at, line);
        self.out.faults.push(BibliographyFault {
            problem,
            line,
            key: key.map(str::to_owned),
        });
    }

    fn file(&mut self) -> Result<(), ModelError> {
        while let Some(sign) = self.rest().find('@') {
            let start = self.at + sign;
            if self.out.faults.len() >= FAULTS {
                self.fault(BibliographyProblem::TooMany, start, None);
                break;
            }
            self.at = start + 1;
            let kind = self.name();
            self.spaces();
            let open = self.peek();
            if kind.is_empty() || !matches!(open, Some(b'{' | b'(')) {
                // An address of mail or a remark: everything outside of an entry is one.
                continue;
            }
            self.at += 1;
            let close = if open == Some(b'{') { b'}' } else { b')' };
            match kind.to_ascii_lowercase().as_str() {
                "comment" | "preamble" => {
                    if self.braced(close).is_none() {
                        self.fault(BibliographyProblem::Open, start, None);
                    }
                }
                "string" => self.word(start, close),
                _ => self.entry(start, kind, close),
            }
            if self.out.bibliography.entries().len() > self.limits.entries {
                return Err(ModelError::LimitExceeded { limit: "entries" });
            }
        }
        Ok(())
    }

    /// The text up to the sign that closes the brace before it. Without one, or above the limit, the
    /// place stays and there is none.
    fn braced(&mut self, close: u8) -> Option<&'a str> {
        let rest = self.rest();
        let mut depth = 0_usize;
        // As BibTeX does, a brace after a backslash counts too.
        let bytes = rest.bytes().take(self.limits.field_bytes).enumerate();
        for (at, byte) in bytes {
            match byte {
                byte if byte == close && depth == 0 => {
                    self.at += at + 1;
                    return Some(&rest[..at]);
                }
                b'{' => depth += 1,
                b'}' => depth = depth.checked_sub(1)?,
                _ => {}
            }
        }
        None
    }

    /// One part of a value, before or after a `#`.
    fn part(&mut self) -> Value {
        match self.peek() {
            Some(open @ (b'{' | b'"')) => {
                self.at += 1;
                let close = if open == b'{' { b'}' } else { b'"' };
                match self.braced(close) {
                    Some(text) => Value::Read(text.into()),
                    None => Value::Open,
                }
            }
            _ => {
                let word = self.name();
                if word.is_empty() {
                    Value::None
                } else if let Some(text) = self.words.get(&word.to_ascii_lowercase()) {
                    Value::Read(text.clone())
                } else if word.starts_with(|c: char| c.is_ascii_digit())
                    || super::date::month(word).is_some()
                {
                    Value::Read(word.into())
                } else {
                    Value::Unknown(word.into())
                }
            }
        }
    }

    /// A whole value. `None` if it does not end or is too long.
    fn value(&mut self, key: Option<&str>) -> Option<String> {
        let mut out = String::new();
        loop {
            self.spaces();
            let start = self.at;
            let text = match self.part() {
                Value::Read(text) => text,
                Value::Unknown(word) => {
                    self.fault(BibliographyProblem::UnknownWord, start, key);
                    word
                }
                Value::None => String::new(),
                Value::Open => return None,
            };
            self.budget = self.budget.checked_sub(text.len())?;
            out.push_str(&text);
            if out.len() > self.limits.field_bytes {
                return None;
            }
            self.spaces();
            if self.peek() != Some(b'#') {
                return Some(out);
            }
            self.at += 1;
        }
    }

    /// Whether the sign at a place is that of an entry.
    fn starts_entry(&self, at: usize) -> bool {
        let Some(rest) = self.source[at..].strip_prefix('@') else {
            return false;
        };
        let brace = rest.trim_start_matches(char::is_alphanumeric);
        brace.len() < rest.len() && brace.trim_start().starts_with(['{', '('])
    }

    /// Goes on at the next line that starts an entry, after one that does not end.
    fn recover(&mut self, start: usize) {
        self.at = start;
        let rest = self.rest();
        let mut from = 0;
        while let Some(line) = rest[from..].find('\n') {
            from += line + 1;
            let inner = rest[from..].trim_start_matches([' ', '\t']);
            if inner.starts_with('@') {
                self.at += from;
                return;
            }
        }
        self.at = self.source.len();
    }

    /// `@string{name = value}`.
    fn word(&mut self, start: usize, close: u8) {
        self.spaces();
        let name = self.name().to_ascii_lowercase();
        self.spaces();
        if name.is_empty() || self.peek() != Some(b'=') {
            self.fault(BibliographyProblem::Field, start, None);
            return self.recover(start);
        }
        self.at += 1;
        let Some(text) = self.value(None) else {
            self.fault(BibliographyProblem::Open, start, None);
            return self.recover(start);
        };
        if self.peek() == Some(close) {
            self.at += 1;
        }
        self.words.insert(name, text);
    }

    fn entry(&mut self, start: usize, kind: &str, close: u8) {
        self.spaces();
        let rest = self.rest();
        let near = rest.char_indices().take(KEY + 1);
        // In an entry with braces, `)` is a sign of the key like others.
        let ends =
            |c: char| matches!(c, ',' | '{' | '}' | '=' | '"' | '\n') || c == ')' && close == b')';
        let mut ends = near.filter(|(_, c)| ends(*c));
        let end = ends.next().map_or(0, |(at, _)| at);
        let key = rest[..end].trim();
        let bad = |c: char| c.is_whitespace() || is_unseen(c);
        if key.is_empty() || key.contains(bad) {
            self.fault(BibliographyProblem::NoKey, start, None);
            return self.recover(start);
        }
        self.at += end;
        let mut entry = Entry::new(key, EntryKind::read(kind));
        entry.type_name = kind.to_ascii_lowercase();
        if !self.fields(start, key, close, &mut entry) {
            self.fault(BibliographyProblem::Open, start, Some(key));
            return self.recover(start);
        }
        if entry.kind() == EntryKind::Thesis && entry.field("type").is_none() {
            let degree = match entry.type_name.as_str() {
                "phdthesis" => "phdthesis",
                "mastersthesis" => "mathesis",
                _ => "",
            };
            entry = entry.with("type", degree);
        }
        if self.out.bibliography.add(entry).is_err() {
            self.fault(BibliographyProblem::KeyTwice, start, Some(key));
        }
    }

    /// The fields up to the end of the entry. Whether it ends.
    fn fields(&mut self, start: usize, key: &str, close: u8, entry: &mut Entry) -> bool {
        let (mut count, mut month, mut first) = (0, None, true);
        loop {
            self.spaces();
            let mut comma = false;
            while self.peek() == Some(b',') {
                self.at += 1;
                self.spaces();
                comma = true;
            }
            let here = self.at;
            match self.peek() {
                None => return false,
                Some(sign) if sign == close => {
                    self.at += 1;
                    break;
                }
                // The entry before it never ended; the fault below says so.
                Some(b'@') => {}
                Some(_) if !comma => {
                    self.fault(BibliographyProblem::Separator, here, Some(key));
                }
                Some(_) => {}
            }
            let name = self.name().to_ascii_lowercase();
            self.spaces();
            if name.is_empty() || self.peek() != Some(b'=') {
                if first {
                    return false;
                }
                self.fault(BibliographyProblem::Field, here, Some(key));
                if self.starts_entry(here) {
                    self.at = here;
                } else {
                    self.recover(here.max(start));
                }
                break;
            }
            first = false;
            self.at += 1;
            let Some(value) = self.value(Some(key)) else {
                return false;
            };
            count += 1;
            if count == self.limits.fields + 1 {
                self.fault(BibliographyProblem::TooManyFields, here, Some(key));
            }
            if count <= self.limits.fields && !entry.take(&name, value, &mut month) {
                self.fault(BibliographyProblem::FieldTwice, here, Some(key));
            }
            if self.out.faults.len() >= FAULTS {
                return true;
            }
        }
        if entry.date.month.is_none() {
            entry.date.month = month;
        }
        true
    }
}
