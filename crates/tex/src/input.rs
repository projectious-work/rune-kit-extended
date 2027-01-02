//! Reads the next token, from a file or from a list of tokens.

use crate::engine::{Machine, Values};
use crate::host::{Run, Stop};
use crate::meaning::Meaning;
use crate::param::at;
use crate::prim::Prim;
use crate::token::{Token, Tokens, cat, frozen};
use std::rc::Rc;

/// What the engine is doing while it reads, so that it can say what the end of a file breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Normal,
    Skipping,
    /// Reads the preamble of a table.
    Aligning,
    Defining,
    Matching,
    Absorbing,
}

/// Whether the arguments of the macro may hold `\par`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LongState {
    Call,
    Long,
    /// The file ended or an outer macro came: the error was reported already.
    Outer,
}

/// Where in a line the reader stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    New,
    Middle,
    Skip,
}

pub(crate) struct File {
    /// Whether each byte is a sign of its own.
    pub bytes: bool,
    content: Rc<[u8]>,
    at: usize,
    pub line: Vec<char>,
    pub place: usize,
    state: State,
    pub number: i32,
    /// A file that the log names, and not the text of `\scantokens`.
    pub real: bool,
    /// A line of `\read`: it ends with the line.
    single: bool,
    pub ends: bool,
    eof_seen: bool,
}

pub(crate) struct List {
    tokens: Tokens,
    at: usize,
    /// The arguments, if it is the text of a macro that has some.
    arguments: Option<Rc<[Tokens]>>,
    role: Use,
}

/// What a list of tokens is for, as far as its end matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Plain,
    /// The text of `\output`.
    Output,
    /// The text before and after a cell of a table.
    Before,
    After,
}

pub(crate) enum Source {
    File(Box<File>),
    List(List),
    /// One token that was put back.
    One(Token),
    /// One token after `\noexpand`.
    Blocked(Token),
}

/// The files and lists that are being read, each from within the one before.
#[derive(Default)]
pub(crate) struct Input {
    pub sources: Vec<Source>,
}

impl Input {
    /// The file that is being read.
    pub fn file(&self) -> Option<&File> {
        self.sources.iter().rev().find_map(|s| match s {
            Source::File(f) if f.real => Some(&**f),
            _ => None,
        })
    }

    /// Whether the text after a cell was read to its end, and nothing else is open.
    pub fn is_after_done(&self) -> bool {
        for source in self.sources.iter().rev() {
            match source {
                Source::List(l) if l.at < l.tokens.len() => return false,
                Source::List(l) if l.role == Use::After => return true,
                Source::List(_) => {}
                Source::File(_) | Source::One(_) | Source::Blocked(_) => return false,
            }
        }
        false
    }

    pub fn file_mut(&mut self) -> Option<&mut File> {
        self.sources.iter_mut().rev().find_map(|s| match s {
            Source::File(f) => Some(&mut **f),
            _ => None,
        })
    }
}

/// The signs of a line, also of one that is not UTF-8.
fn decode(bytes: &[u8], single: bool) -> Vec<char> {
    if single {
        return bytes.iter().map(|b| char::from(*b)).collect();
    }
    std::str::from_utf8(bytes).map_or_else(
        |_| bytes.iter().map(|b| char::from(*b)).collect(),
        |s| s.chars().collect(),
    )
}

/// Ends a line in the text of `\scantokens`, where signs of any kind may stand.
pub(crate) const LINE_END: u8 = 0xFF;

/// The line at `at` without the spaces at its end, and where the next one begins.
pub(crate) fn split_line(content: &[u8], at: usize, single: bool) -> Option<(Vec<char>, usize)> {
    let rest = content.get(at..).filter(|r| !r.is_empty())?;
    // Lines end with a line feed, with a carriage return, or with both.
    let length = rest.iter().position(|b| matches!(b, b'\n' | b'\r'));
    Some(cut_line(rest, at, length, single))
}

fn cut_line(rest: &[u8], at: usize, length: Option<usize>, single: bool) -> (Vec<char>, usize) {
    let line = &rest[..length.unwrap_or(rest.len())];
    let end = line.iter().rposition(|b| *b != b' ').map_or(0, |p| p + 1);
    (
        decode(&line[..end], single),
        at + length.map_or(rest.len(), |l| {
            l + if rest[l..].starts_with(b"\r\n") { 2 } else { 1 }
        }),
    )
}

fn hex(c: Option<&char>) -> Option<u32> {
    c.filter(|c| !c.is_ascii_uppercase())?.to_digit(16)
}

/// Replaces `^^M`, `^^0d` and, if signs are more than bytes, `^^^^00e4` at `at` by the sign they
/// name.
fn shorten(line: &mut Vec<char>, at: usize, bytes: bool) -> bool {
    let Some(hat) = line.get(at).copied() else {
        return false;
    };
    if line.get(at + 1) != Some(&hat) {
        return false;
    }
    let hats = line[at..]
        .iter()
        .take_while(|c| **c == hat)
        .take(if bytes { 2 } else { 4 })
        .count();
    for (count, digits) in [(4, 4), (2, 2)] {
        if hats < count {
            continue;
        }
        let first = at + count;
        let value = (first..first + digits).try_fold(0, |v, i| Some(v * 16 + hex(line.get(i))?));
        if let Some(c) = value.and_then(char::from_u32) {
            line.splice(at..first + digits, [c]);
            return true;
        }
    }
    let Some(c) = line.get(at + 2).map(|c| u32::from(*c)).filter(|c| *c < 128) else {
        return false;
    };
    let Some(c) = char::from_u32(if c < 64 { c + 64 } else { c - 64 }) else {
        return false;
    };
    line.splice(at..at + 3, [c]);
    true
}

impl Machine<'_> {
    pub fn push_list(&mut self, tokens: Tokens) -> Run<()> {
        self.push_list_as(tokens, None, Use::Plain, false)
    }

    /// A list whose end matters.
    pub fn push_use(&mut self, tokens: Tokens, role: Use) -> Run<()> {
        self.push_list_as(tokens, None, role, false)
    }

    pub fn push_call(&mut self, tokens: Tokens, arguments: Option<Rc<[Tokens]>>) -> Run<()> {
        self.push_list_as(tokens, arguments, Use::Plain, true)
    }

    /// Takes away a list that was read to its end.
    fn end_list(&mut self) -> Run<()> {
        if let Some(Source::List(List {
            role: Use::Before, ..
        })) = self.input.sources.pop()
        {
            if self.braces <= crate::align::NO_CELL / 2 {
                return Err(Stop::Fatal(
                    "(interwoven alignment preambles are not allowed)".to_string(),
                ));
            }
            self.braces = 0;
        }
        Ok(())
    }

    /// `drop` also ends the text before a cell, if it was read.
    fn push_list_as(
        &mut self,
        tokens: Tokens,
        arguments: Option<Rc<[Tokens]>>,
        role: Use,
        drop: bool,
    ) -> Run<()> {
        let list = List {
            tokens,
            at: 0,
            arguments,
            role,
        };
        self.push_source(Source::List(list), drop)
    }

    fn push_source(&mut self, source: Source, drop: bool) -> Run<()> {
        // A list that is read to its end goes first, so that a macro may end with itself.
        while let Some(Source::List(l)) = self.input.sources.last() {
            let keep = l.role == Use::After || (l.role == Use::Before && !drop);
            if l.at < l.tokens.len() || keep {
                break;
            }
            self.end_list()?;
        }
        if self.input.sources.len() >= self.limits.depth {
            return Err(Stop::Limit("lists in each other"));
        }
        self.input.sources.push(source);
        Ok(())
    }

    /// Whether the text of `\output` is not read to its end.
    pub fn is_output_open(&self) -> bool {
        let is_open = |s: &Source| matches!(s, Source::List(l) if l.role == Use::Output && l.at < l.tokens.len());
        self.input.sources.iter().rev().any(is_open)
    }

    /// Puts a token back, so that it is read next.
    pub fn back(&mut self, token: Token) -> Run<()> {
        self.push_source(Source::One(token), true)
    }

    /// Puts a token back that is not to be expanded when it is read next.
    pub fn back_blocked(&mut self, token: Token) -> Run<()> {
        self.push_source(Source::Blocked(token), false)
    }

    /// Puts a token that was read back, as if it had not been.
    pub fn unread(&mut self, token: Token) -> Run<()> {
        self.back(token)?;
        if token.has_cat(cat::BEGIN) {
            self.braces = self.braces.wrapping_sub(1);
        } else if token.has_cat(cat::END) {
            self.braces = self.braces.wrapping_add(1);
        }
        Ok(())
    }

    /// Puts the token that was read last back.
    pub fn back_input(&mut self) -> Run<()> {
        // As in TeX, `\noexpand` holds for one look at the token only.
        self.unread(self.tok)
    }

    pub fn push_file(&mut self, content: Vec<u8>, real: bool, single: bool) -> Run<()> {
        if self.input.sources.len() >= self.limits.depth {
            return Err(Stop::Limit("files in each other"));
        }
        let mut file = Box::new(File {
            bytes: real && self.bytes,
            content: Rc::from(content),
            at: 0,
            line: Vec::new(),
            place: 0,
            state: State::New,
            number: 0,
            real,
            single,
            ends: false,
            eof_seen: false,
        });
        if single {
            file.line = decode(&file.content, file.bytes);
            file.at = file.content.len();
            file.line.extend(self.end_of_line());
        }
        self.input.sources.push(Source::File(file));
        Ok(())
    }

    fn end_of_line(&self) -> Option<char> {
        self.sign_at(at::ENDLINECHAR)
    }

    /// Reads the next token into `tok` and what it stands for into `now`, without regard to tables.
    pub fn next_plain(&mut self) -> Run<()> {
        self.blocked = false;
        loop {
            self.step()?;
            match self.input.sources.last_mut() {
                None => return Err(Stop::NoEnd),
                Some(Source::File(_)) => {
                    if self.next_of_file()? {
                        return Ok(());
                    }
                }
                Some(Source::One(token)) => {
                    let token = *token;
                    self.input.sources.pop();
                    return self.take(token);
                }
                Some(Source::Blocked(token)) => {
                    let token = *token;
                    self.input.sources.pop();
                    self.take(token)?;
                    if self.now.is_expandable() {
                        self.now = Meaning::Prim(Prim::Relax);
                        self.blocked = true;
                    }
                    return Ok(());
                }
                Some(Source::List(list)) => {
                    let Some(token) = list.tokens.get(list.at).copied() else {
                        self.end_list()?;
                        continue;
                    };
                    list.at += 1;
                    if let Some((cat::OUT_PARAM, n)) = token.as_sign() {
                        let index = (n as usize).wrapping_sub(1);
                        if let Some(argument) = list.arguments.as_ref().and_then(|a| a.get(index)) {
                            let argument = argument.clone();
                            self.push_list(argument)?;
                        }
                        continue;
                    }
                    return self.take(token);
                }
            }
        }
    }

    /// Skips what the list that is being read says plainly, without looking at each token's
    /// meaning twice, and hands each token to `each`, which ends it with false. Everything that
    /// needs more care is left for [`Machine::next`]: names of the engine itself, places of
    /// arguments, outer macros and the cells of tables.
    pub fn run_through(&mut self, mut each: impl FnMut(Token, &Values) -> bool) {
        let Some(Source::List(list)) = self.input.sources.last_mut() else {
            return;
        };
        if self.values.outer_known {
            return;
        }
        let start = list.at;
        let room =
            usize::try_from(self.limits.steps.saturating_sub(self.steps)).unwrap_or(usize::MAX);
        let rest = list.tokens.get(start..).unwrap_or_default();
        for token in rest.iter().take(room) {
            if self.braces == 0 || token.is_special() || !each(*token, &self.values) {
                break;
            }
            list.at += 1;
            if token.has_cat(cat::BEGIN) {
                self.braces = self.braces.wrapping_add(1);
            } else if token.has_cat(cat::END) {
                self.braces = self.braces.wrapping_sub(1);
            }
        }
        self.steps += (list.at - start) as u64;
    }

    fn take(&mut self, token: Token) -> Run<()> {
        self.tok = token;
        if let Some(cs) = token.as_control() {
            self.now = self.values.cs(cs);
            if self.status != Status::Normal && self.now.is_outer() {
                self.forbidden(true)?;
            }
        } else if let Some((kind, sign)) = token.as_sign() {
            self.now = Meaning::Sign(kind, sign);
            match kind {
                cat::BEGIN => self.braces = self.braces.wrapping_add(1),
                cat::END => self.braces = self.braces.wrapping_sub(1),
                _ => {}
            }
        }
        Ok(())
    }

    /// Reads from the file; false if the line or the file ended and the search goes on.
    fn next_of_file(&mut self) -> Run<bool> {
        let Some(Source::File(file)) = self.input.sources.last_mut() else {
            return Ok(false);
        };
        let Some(sign) = file.line.get(file.place).copied() else {
            return self.next_line();
        };
        let kind = self.values.cat(sign);
        file.place += 1;
        match kind {
            cat::SUP if shorten(&mut file.line, file.place - 1, self.bytes) => {
                file.place -= 1;
                return Ok(false);
            }
            cat::ESCAPE => return self.control().map(|()| true),
            cat::IGNORE => return Ok(false),
            cat::COMMENT => {
                file.place = file.line.len();
                return Ok(false);
            }
            cat::INVALID => {
                self.error("Text line contains an invalid character")?;
                return Ok(false);
            }
            cat::SPACE => {
                let middle = file.state == State::Middle;
                if middle {
                    file.state = State::Skip;
                    self.take(Token::SPACE)?;
                }
                return Ok(middle);
            }
            cat::LINE_END => {
                file.place = file.line.len();
                let state = file.state;
                match state {
                    State::New => self.take(Token::control(frozen::PAR))?,
                    State::Middle => self.take(Token::SPACE)?,
                    State::Skip => {}
                }
                return Ok(state != State::Skip);
            }
            _ => file.state = State::Middle,
        }
        let token = if kind == cat::ACTIVE {
            Token::control(self.names.active(sign))
        } else {
            Token::sign(kind, sign)
        };
        self.take(token)?;
        Ok(true)
    }

    /// Reads the name of a control sequence; the sign before it was read.
    fn control(&mut self) -> Run<()> {
        let Some(Source::File(file)) = self.input.sources.last_mut() else {
            return Ok(());
        };
        let values = &self.values;
        let start = file.place;
        let mut end = start;
        while let Some(sign) = file.line.get(end).copied() {
            let kind = values.cat(sign);
            if kind == cat::SUP && shorten(&mut file.line, end, self.bytes) {
                continue;
            }
            if kind == cat::LETTER {
                end += 1;
                continue;
            }
            if end == start {
                end += 1;
                file.state = if kind == cat::SPACE {
                    State::Skip
                } else {
                    State::Middle
                };
            } else {
                file.state = State::Skip;
            }
            break;
        }
        if end == file.line.len() && end > start && values.cat(file.line[end - 1]) == cat::LETTER {
            file.state = State::Skip;
        }
        file.place = end;
        let word: String = file.line[start..end].iter().collect();
        let cs = self.names.word(&word);
        self.take(Token::control(cs))
    }

    /// Goes to the next line, or out of the file.
    fn next_line(&mut self) -> Run<bool> {
        let end = self.end_of_line();
        let Some(Source::File(file)) = self.input.sources.last_mut() else {
            return Ok(false);
        };
        if file.single {
            self.now = Meaning::LineDone;
            return Ok(true);
        }
        file.state = State::New;
        let next = if file.ends {
            None
        } else if file.real {
            split_line(&file.content, file.at, file.bytes)
        } else {
            let rest = file.content.get(file.at..).filter(|r| !r.is_empty());
            rest.map(|rest| {
                let length = rest.iter().position(|b| *b == LINE_END);
                cut_line(rest, file.at, length, file.bytes)
            })
        };
        if let Some((line, at)) = next {
            file.line = line;
            file.line.extend(end);
            file.at = at;
            file.place = 0;
            file.number += 1;
            return Ok(false);
        }
        if !file.eof_seen {
            file.eof_seen = true;
            file.ends = true;
            file.line.clear();
            if let Some(every) = self.values.toks(at::EVERY_EOF) {
                self.push_list(every)?;
            }
            return Ok(false);
        }
        let real = file.real;
        if self.status != Status::Normal {
            // The repair goes below the file, which is over.
            self.input.sources.pop();
            self.forbidden(false)?;
        } else {
            self.input.sources.pop();
        }
        if real {
            self.streams.log.push(')');
        }
        Ok(false)
    }

    /// An outer macro, or the end of a file, where neither may stand. Puts in what is missing.
    fn forbidden(&mut self, outer: bool) -> Run<()> {
        let status = std::mem::replace(&mut self.status, Status::Normal);
        if outer {
            self.unread(self.tok)?;
            self.tok = Token::SPACE;
            self.now = Meaning::Sign(cat::SPACE, ' ');
        }
        let what = if outer {
            "Forbidden control sequence found"
        } else {
            "File ended"
        };
        let (doing, repair) = match status {
            Status::Skipping => {
                let message = self.incomplete_condition();
                self.back(Token::control(frozen::FI))?;
                self.error(&message)?;
                self.status = status;
                return Ok(());
            }
            Status::Defining => ("definition", Token::sign(cat::END, '}')),
            Status::Matching => {
                self.long = LongState::Outer;
                ("use", Token::control(frozen::PAR))
            }
            Status::Aligning => {
                self.back(Token::sign(cat::END, '}'))?;
                self.braces = -1_000_000;
                ("preamble", Token::control(frozen::CR))
            }
            Status::Absorbing | Status::Normal => ("text", Token::sign(cat::END, '}')),
        };
        self.back(repair)?;
        let name = self.cs_text(self.about);
        self.error(&format!("{what} while scanning {doing} of {name}"))?;
        self.status = status;
        Ok(())
    }
}
