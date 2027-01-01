//! Reads the loose notation of data in JavaScript that WaveJSON files are written in: JSON whose names
//! may stand without quotes, with single quotes, comments and a comma after the last value.

use std::iter::Peekable;
use std::ops::Range;
use std::str::Chars;

use crate::model::base::ModelError;

/// The most bytes of a text.
pub const MOST_TEXT: usize = 1_048_576;
/// The most values, and how deep they lie in each other.
const MOST_VALUES: usize = 50_000;
const DEEPEST: usize = 16;

/// What is wrong with a text in WaveJSON.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum WaveFault {
    /// Something else than data stands there.
    Syntax,
    /// The text ends too early.
    End,
    /// It is larger than the limit with this name.
    Limit(&'static str),
    /// The value with this name is not there, or is not of its kind.
    Missing(&'static str),
    /// The text can be read, but its data are refused.
    Refused(ModelError),
}

/// Why a text in WaveJSON was not read. It holds nothing of the text itself.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[error("line {line}, column {column}: {}", match fault {
    WaveFault::Syntax => "not WaveJSON".to_owned(),
    WaveFault::End => "the text ends too early".to_owned(),
    WaveFault::Limit(name) => format!("the input exceeds the limit {name}"),
    WaveFault::Missing(name) => format!("{name} is missing"),
    WaveFault::Refused(error) => error.to_string(),
})]
pub struct WaveError {
    /// What is wrong.
    pub fault: WaveFault,
    /// The line, from 1. A fault of the data as a whole is told at the first one.
    pub line: usize,
    /// The character in the line, from 1.
    pub column: usize,
}

impl From<WaveFault> for WaveError {
    fn from(fault: WaveFault) -> WaveError {
        WaveError {
            fault,
            line: 1,
            column: 1,
        }
    }
}

impl From<ModelError> for WaveError {
    fn from(error: ModelError) -> WaveError {
        WaveFault::Refused(error).into()
    }
}

/// A value of the text.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Loose {
    Object(Vec<(String, Loose)>),
    List(Vec<Loose>),
    Text(String),
    /// A whole number from 0 on, which is exact, and its bytes in the text.
    Whole(u64, Range<usize>),
    Number(f64),
    Flag(bool),
    /// `null`.
    Other,
}

impl Loose {
    /// The value with a name; the last one if there are several.
    pub(super) fn get(&self, name: &str) -> Option<&Loose> {
        let Loose::Object(all) = self else {
            return None;
        };
        all.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    pub(super) fn list(&self) -> Option<&[Loose]> {
        match self {
            Loose::List(all) => Some(all),
            _ => None,
        }
    }

    pub(super) fn number(&self) -> Option<f64> {
        match self {
            Loose::Whole(n, _) => Some(*n as f64),
            Loose::Number(n) => Some(*n),
            Loose::Text(words) => words.trim().parse().ok(),
            _ => None,
        }
    }

    /// Whether it is `true`.
    pub(super) fn is_on(&self) -> bool {
        *self == Loose::Flag(true)
    }

    /// The words of a text, a number, or a list such as `['tspan', {..}, 'words']`, which WaveDrom
    /// takes for texts with a look of their own; the look is left out.
    pub(super) fn words(&self) -> String {
        match self {
            Loose::Text(words) => words.clone(),
            Loose::Whole(n, _) => n.to_string(),
            Loose::Number(n) => n.to_string(),
            Loose::List(all) => {
                let sign = |v: &&Loose| matches!(v, Loose::Text(t) if t == "tspan" || t == "text");
                let skip = usize::from(all.first().as_ref().is_some_and(sign));
                all[skip..].iter().map(Loose::words).collect()
            }
            Loose::Object(_) | Loose::Flag(_) | Loose::Other => String::new(),
        }
    }
}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
    /// The bytes that were read.
    at: usize,
    line: usize,
    column: usize,
    values: usize,
}

/// Reads a whole text.
pub(super) fn read(text: &str) -> Result<Loose, WaveError> {
    if text.len() > MOST_TEXT {
        return Err(WaveFault::Limit("bytes").into());
    }
    let mut reader = Reader {
        rest: text.chars().peekable(),
        at: 0,
        line: 1,
        column: 1,
        values: 0,
    };
    let read = reader.value(0).and_then(|value| {
        reader.space()?;
        // Many files end the value as a statement.
        while reader.rest.peek() == Some(&';') {
            reader.next();
            reader.space()?;
        }
        match reader.rest.peek() {
            None => Ok(value),
            Some(_) => Err(WaveFault::Syntax),
        }
    });
    read.map_err(|fault| WaveError {
        fault,
        line: reader.line,
        column: reader.column,
    })
}

impl Reader<'_> {
    fn next(&mut self) -> Option<char> {
        let c = self.rest.next()?;
        self.at += c.len_utf8();
        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(c)
    }

    /// Passes over spaces and comments.
    fn space(&mut self) -> Result<(), WaveFault> {
        while let Some(c) = self.rest.peek().copied() {
            if c == '/' {
                self.next();
                match self.next() {
                    Some('/') => while self.next().is_some_and(|c| c != '\n') {},
                    Some('*') => {
                        let mut star = false;
                        loop {
                            let c = self.next().ok_or(WaveFault::End)?;
                            if star && c == '/' {
                                break;
                            }
                            star = c == '*';
                        }
                    }
                    _ => return Err(WaveFault::Syntax),
                }
            } else if c.is_whitespace() || c == '\u{feff}' {
                self.next();
            } else {
                break;
            }
        }
        Ok(())
    }

    fn peek(&mut self) -> Result<char, WaveFault> {
        self.space()?;
        self.rest.peek().copied().ok_or(WaveFault::End)
    }

    /// The depth is limited, so the calls within each other are too.
    fn value(&mut self, depth: usize) -> Result<Loose, WaveFault> {
        self.values += 1;
        if self.values > MOST_VALUES {
            return Err(WaveFault::Limit("values"));
        }
        if depth > DEEPEST {
            return Err(WaveFault::Limit("depth"));
        }
        match self.peek()? {
            '{' => {
                self.next();
                let mut all = Vec::new();
                while self.peek()? != '}' {
                    let name = match self.peek()? {
                        '"' | '\'' => self.quoted()?,
                        _ => self.bare()?,
                    };
                    if self.peek()? != ':' {
                        return Err(WaveFault::Syntax);
                    }
                    self.next();
                    all.push((name, self.value(depth + 1)?));
                    self.comma('}')?;
                }
                self.next();
                Ok(Loose::Object(all))
            }
            '[' => {
                self.next();
                let mut all = Vec::new();
                while self.peek()? != ']' {
                    all.push(self.value(depth + 1)?);
                    self.comma(']')?;
                }
                self.next();
                Ok(Loose::List(all))
            }
            '"' | '\'' => self.quoted().map(Loose::Text),
            _ => {
                let from = self.at;
                let word = self.bare()?;
                match word.as_str() {
                    "true" => Ok(Loose::Flag(true)),
                    "false" => Ok(Loose::Flag(false)),
                    "null" | "undefined" => Ok(Loose::Other),
                    word => {
                        let whole = match word.strip_prefix("0x") {
                            Some(hex) => u64::from_str_radix(hex, 16).ok(),
                            None => word.parse().ok(),
                        };
                        if let Some(whole) = whole {
                            return Ok(Loose::Whole(whole, from..self.at));
                        }
                        let number = word.parse().ok().filter(|n: &f64| n.is_finite());
                        number.map(Loose::Number).ok_or(WaveFault::Syntax)
                    }
                }
            }
        }
    }

    /// Passes over a comma, which may be left out only before the end.
    fn comma(&mut self, end: char) -> Result<(), WaveFault> {
        match self.peek()? {
            ',' => {
                self.next();
                Ok(())
            }
            c if c == end => Ok(()),
            _ => Err(WaveFault::Syntax),
        }
    }

    /// A name or a number without quotes.
    fn bare(&mut self) -> Result<String, WaveFault> {
        let mut out = String::new();
        let fits = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '$' | '.' | '-' | '+');
        while let Some(c) = self.rest.peek().copied().filter(fits) {
            self.next();
            out.push(c);
        }
        if out.is_empty() {
            return Err(WaveFault::Syntax);
        }
        Ok(out)
    }

    fn quoted(&mut self) -> Result<String, WaveFault> {
        let quote = self.next();
        let mut out = String::new();
        loop {
            let c = self.next().ok_or(WaveFault::End)?;
            if Some(c) == quote {
                return Ok(out);
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            match self.next().ok_or(WaveFault::End)? {
                'n' | 'r' | 't' => out.push(' '),
                'u' => {
                    let mut code = 0;
                    for _ in 0..4 {
                        let digit = self.next().ok_or(WaveFault::End)?;
                        code = code * 16 + digit.to_digit(16).ok_or(WaveFault::Syntax)?;
                    }
                    // Half of a pair becomes the sign for a lost character.
                    out.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                }
                '\n' => {}
                c => out.push(c),
            }
        }
    }
}
