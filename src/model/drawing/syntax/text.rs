//! Reads rules from the common forms of EBNF.

pub(super) mod signs;

use std::collections::BTreeSet;

use super::{
    Grammar, MOST_GRAMMAR_BYTES, MOST_SYNTAX_DEPTH, MOST_SYNTAX_LETTERS, MOST_SYNTAX_PARTS,
    MOST_SYNTAX_RULES, Syntax, SyntaxRule,
};
use crate::model::base::ModelError;
use signs::{Kind, Sign};

/// A place in a text, counted from one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrammarSpot {
    /// The line.
    pub line: usize,
    /// The character in its line.
    pub column: usize,
}

impl std::fmt::Display for GrammarSpot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

/// Why a text is no grammar. The text itself is not part of the error (`RKA-060`).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GrammarError {
    /// There is no rule.
    #[error("the text has no rule")]
    Empty,
    /// Something that cannot stand there, or an end where more is needed.
    #[error("the rules cannot be read from {at} on")]
    Unexpected {
        /// Where it is.
        at: GrammarSpot,
    },
    /// A quote, comment or bracket that nothing closes.
    #[error("nothing closes what begins at {at}")]
    Unclosed {
        /// Where it begins.
        at: GrammarSpot,
    },
    /// A second rule with the same name.
    #[error("the rule at {at} has the name of an earlier one")]
    SecondRule {
        /// Where it begins.
        at: GrammarSpot,
    },
    /// Too many parts within each other.
    #[error("the parts at {at} stand too deep within each other")]
    TooDeep {
        /// Where the limit is reached.
        at: GrammarSpot,
    },
    /// A name or text with too many letters.
    #[error("the text at {at} is too long")]
    LongText {
        /// Where it begins.
        at: GrammarSpot,
    },
    /// More text, rules or parts than a grammar may have.
    #[error("the grammar is too large")]
    TooLarge,
}

/// An error at a byte of the text, before its line and column are known.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    Unexpected(usize),
    Unclosed(usize),
    TooDeep(usize),
    LongText(usize),
    TooLarge,
}

pub(super) fn read(text: &str) -> Result<Grammar, GrammarError> {
    if text.len() > MOST_GRAMMAR_BYTES {
        return Err(GrammarError::TooLarge);
    }
    let found = signs::read(text).and_then(|signs| Reader::new(text, signs).rules());
    let rules = found.map_err(|fault| match fault {
        Fault::Unexpected(at) => GrammarError::Unexpected { at: spot(text, at) },
        Fault::Unclosed(at) => GrammarError::Unclosed { at: spot(text, at) },
        Fault::TooDeep(at) => GrammarError::TooDeep { at: spot(text, at) },
        Fault::LongText(at) => GrammarError::LongText { at: spot(text, at) },
        Fault::TooLarge => GrammarError::TooLarge,
    })?;
    if rules.is_empty() {
        return Err(GrammarError::Empty);
    }
    let mut names = BTreeSet::new();
    let second = rules.iter().find(|(_, rule)| !names.insert(rule.name()));
    if let Some((at, _)) = second {
        return Err(GrammarError::SecondRule {
            at: spot(text, *at),
        });
    }
    let deep = |rule: &SyntaxRule| rule.body().depth() > MOST_SYNTAX_DEPTH;
    if let Some((at, _)) = rules.iter().find(|(_, rule)| deep(rule)) {
        return Err(GrammarError::TooDeep {
            at: spot(text, *at),
        });
    }
    let rules = rules.into_iter().map(|(_, rule)| rule).collect();
    // The reader keeps to the limits already; a repetition put together can only be smaller.
    Grammar::new(rules).map_err(|_: ModelError| GrammarError::TooLarge)
}

fn spot(text: &str, at: usize) -> GrammarSpot {
    let before = text.get(..at).unwrap_or(text);
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    GrammarSpot {
        line: before.matches('\n').count() + 1,
        column: before[start..].chars().count() + 1,
    }
}

/// The most brackets within each other. One pair can make several levels of parts.
const MOST_BRACKETS: usize = MOST_SYNTAX_DEPTH / 2;

/// Reads signs from left to right.
struct Reader<'a> {
    text: &'a str,
    signs: Vec<Sign>,
    at: usize,
    /// Whether names can have several words, because commas stand between the parts.
    words: bool,
    /// Whether words without `< >` are letters, as in BNF.
    bare: bool,
    parts: usize,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str, signs: Vec<Sign>) -> Reader<'a> {
        let bare = matches!(
            signs.as_slice(),
            [
                Sign {
                    kind: Kind::Angled(_),
                    ..
                },
                Sign {
                    kind: Kind::Define { wide: true },
                    ..
                },
                ..
            ]
        );
        Reader {
            text,
            words: signs.iter().any(|s| s.kind == Kind::Comma),
            bare,
            signs,
            at: 0,
            parts: 0,
        }
    }

    fn kind(&self) -> Option<&Kind> {
        self.signs.get(self.at).map(|s| &s.kind)
    }

    /// Where the next sign begins.
    fn here(&self) -> usize {
        self.signs.get(self.at).map_or(self.text.len(), |s| s.from)
    }

    fn take(&mut self, kind: &Kind) -> bool {
        let found = self.kind() == Some(kind);
        self.at += usize::from(found);
        found
    }

    fn unexpected<T>(&self) -> Result<T, Fault> {
        Err(Fault::Unexpected(self.here()))
    }

    fn rules(mut self) -> Result<Vec<(usize, SyntaxRule)>, Fault> {
        let mut rules = Vec::new();
        while self.kind().is_some() {
            let from = self.here();
            let Some(name) = self.name_of_rule() else {
                return self.unexpected();
            };
            if name.chars().count() > MOST_SYNTAX_LETTERS {
                return Err(Fault::LongText(from));
            }
            let body = self.choice(1)?;
            let ended = self.take(&Kind::End);
            if !ended && self.kind().is_some() && !self.begins_rule() {
                return self.unexpected();
            }
            if rules.len() == MOST_SYNTAX_RULES {
                return Err(Fault::TooLarge);
            }
            rules.push((from, SyntaxRule::new(name, body)));
        }
        Ok(rules)
    }

    /// How many signs the name of a rule has that begins here, if one does.
    fn rule_name_len(&self) -> Option<usize> {
        let rest = self.signs.get(self.at..)?;
        if matches!(rest.first()?.kind, Kind::Angled(_)) {
            let next = rest.get(1).map(|s| &s.kind);
            return matches!(next, Some(Kind::Define { .. })).then_some(1);
        }
        // Several words are a name only from the begin of a line or after the end of a rule.
        let before = self.at.checked_sub(1).and_then(|at| self.signs.get(at));
        let whole = rest.first()?.first || before.is_none_or(|s| s.kind == Kind::End);
        let most = if whole { usize::MAX } else { 1 };
        let words = rest.iter().take(most);
        let words = words.enumerate();
        let words = words.take_while(|(at, s)| s.name().is_some() && (*at == 0 || !s.first));
        let count = words.count();
        let next = rest.get(count).map(|s| &s.kind);
        (count > 0 && matches!(next, Some(Kind::Define { .. }))).then_some(count)
    }

    fn begins_rule(&self) -> bool {
        matches!(self.kind(), Some(Kind::Name(_) | Kind::Angled(_)))
            && self.rule_name_len().is_some()
    }

    fn name_of_rule(&mut self) -> Option<String> {
        let count = self.rule_name_len()?;
        let words = self.signs.get(self.at..self.at + count)?;
        let words: Vec<&str> = words.iter().filter_map(Sign::name).collect();
        let name = words.join(" ");
        self.at += count + 1;
        Some(name)
    }

    /// Parts with bars between them.
    fn choice(&mut self, depth: usize) -> Result<Syntax, Fault> {
        if depth >= MOST_BRACKETS {
            return Err(Fault::TooDeep(self.here()));
        }
        let mut ways = vec![self.sequence(depth)?];
        while self.take(&Kind::Bar) {
            ways.push(self.sequence(depth)?);
        }
        Ok(Syntax::choice(ways))
    }

    fn sequence(&mut self, depth: usize) -> Result<Syntax, Fault> {
        let mut line = Vec::new();
        loop {
            let ends = matches!(self.kind(), None | Some(Kind::Bar | Kind::End))
                || matches!(self.kind(), Some(Kind::Close(_)))
                || self.begins_rule();
            if ends {
                break;
            }
            line.push(self.factor(depth)?);
            if self.take(&Kind::Comma) && !self.begins_part() {
                return self.unexpected();
            }
        }
        Ok(Syntax::sequence(line))
    }

    fn begins_part(&self) -> bool {
        matches!(
            self.kind(),
            Some(
                Kind::Name(_)
                    | Kind::Angled(_)
                    | Kind::Letters(_)
                    | Kind::Described(_)
                    | Kind::Number(_)
                    | Kind::Open(_)
            )
        )
    }

    /// One part with the signs after it.
    fn factor(&mut self, depth: usize) -> Result<Syntax, Fault> {
        let from = self.here();
        let mut part = self.single(depth)?;
        let mut signs = 0;
        loop {
            let next = match self.kind() {
                Some(Kind::Star) => part.repeated().optional(),
                Some(Kind::Plus) => part.repeated(),
                Some(Kind::Question) => part.optional(),
                _ => break,
            };
            part = next;
            self.at += 1;
            signs += 1;
            // Two signs after a part add up to two levels, more only add to the depth.
            if signs > 2 {
                return Err(Fault::Unexpected(from));
            }
        }
        if !self.take(&Kind::Minus) {
            return Ok(part);
        }
        if !self.begins_part() || self.begins_rule() {
            // ISO 14977: something without nothing, so at least once.
            return match part {
                Syntax::Optional(body) => Ok(*body),
                _ => self.unexpected(),
            };
        }
        self.single(depth)?;
        let to = self.at.checked_sub(1).and_then(|at| self.signs.get(at));
        let words = self.text.get(from..to.map_or(from, |s| s.to));
        let words = words.unwrap_or_default().split_whitespace();
        let words = words.collect::<Vec<_>>().join(" ");
        self.letters(words, from).map(Syntax::Described)
    }

    /// One part without the signs after it.
    fn single(&mut self, depth: usize) -> Result<Syntax, Fault> {
        self.parts += 1;
        if self.parts > MOST_SYNTAX_PARTS {
            return Err(Fault::TooLarge);
        }
        let from = self.here();
        let Some(sign) = self.signs.get(self.at) else {
            return self.unexpected();
        };
        let kind = sign.kind.clone();
        self.at += 1;
        match kind {
            Kind::Name(name) if self.bare => self.letters(name, from).map(Syntax::Literal),
            Kind::Name(mut name) => {
                while let (true, Some(sign)) = (self.words, self.signs.get(self.at))
                    && let (false, Kind::Name(word)) = (sign.first, &sign.kind)
                {
                    name.push(' ');
                    name.push_str(word);
                    self.at += 1;
                }
                self.letters(name, from).map(Syntax::Rule)
            }
            Kind::Angled(name) => self.letters(name, from).map(Syntax::Rule),
            Kind::Letters(text) if text.is_empty() => Ok(Syntax::Nothing),
            Kind::Letters(text) => self.letters(text, from).map(Syntax::Literal),
            Kind::Described(text) => self.letters(text, from).map(Syntax::Described),
            Kind::Number(text) => self.number(&text, from, depth),
            Kind::Open(open) => {
                let body = self.choice(depth + 1)?;
                if self.kind() != Some(&Kind::Close(open)) {
                    return match self.kind() {
                        None | Some(Kind::End) => Err(Fault::Unclosed(from)),
                        _ if self.begins_rule() => Err(Fault::Unclosed(from)),
                        _ => self.unexpected(),
                    };
                }
                self.at += 1;
                Ok(match open {
                    '[' => body.optional(),
                    '{' => body.repeated().optional(),
                    _ => body,
                })
            }
            _ => Err(Fault::Unexpected(from)),
        }
    }

    /// `3 * a`, or a digit without quotes in BNF.
    fn number(&mut self, text: &str, from: usize, depth: usize) -> Result<Syntax, Fault> {
        if self.kind() == Some(&Kind::Star) {
            self.at += 1;
            let times = text.parse().map_err(|_| Fault::Unexpected(from))?;
            if !self.begins_part() {
                return self.unexpected();
            }
            // `2 * 2 * a` reads one within the other.
            if depth >= MOST_BRACKETS {
                return Err(Fault::TooDeep(from));
            }
            return Ok(self.single(depth + 1)?.times(times));
        }
        if self.bare {
            return self.letters(text.to_owned(), from).map(Syntax::Literal);
        }
        Err(Fault::Unexpected(from))
    }

    fn letters(&self, text: String, from: usize) -> Result<String, Fault> {
        if text.chars().count() > MOST_SYNTAX_LETTERS {
            return Err(Fault::LongText(from));
        }
        Ok(text)
    }
}
