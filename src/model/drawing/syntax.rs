//! Rules of a language and their syntax diagrams (`syntax-diagrams`): what a rule is made of, the reader
//! of EBNF and where the boxes and tracks of a diagram stand.

mod aid;
mod draw;
mod place;
#[cfg(test)]
mod tests;
mod text;
mod write;

use std::collections::BTreeMap;

use crate::model::base::{Id, ModelError};

pub use draw::SyntaxDiagram;
pub use place::{SyntaxBox, SyntaxBoxKind, SyntaxNote, SyntaxPlaces, SyntaxTrack};
pub use text::{GrammarError, GrammarSpot};

/// The most rules of a [`Grammar`].
pub const MOST_SYNTAX_RULES: usize = 1_000;

/// The most parts of all rules of a [`Grammar`] together. A drawing has room for all their marks.
pub const MOST_SYNTAX_PARTS: usize = 7_000;

/// The most parts of a rule within each other.
pub const MOST_SYNTAX_DEPTH: usize = 64;

/// The most letters in one box of a diagram, and in the name of a rule.
pub const MOST_SYNTAX_LETTERS: usize = 200;

/// The most bytes of a text that [`Grammar::parse`] reads.
pub const MOST_GRAMMAR_BYTES: usize = 500_000;

/// What stands on the right side of a rule.
///
/// The functions put parts together in the simplest form that means the same: `a, { ",", a }` becomes
/// one repetition with a comma between.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Syntax {
    /// Nothing at all: a track without a box.
    Nothing,
    /// Letters that stand there exactly so.
    Literal(String),
    /// The name of another rule.
    Rule(String),
    /// Letters described in words or as a range, such as `0-9`.
    Described(String),
    /// Parts that follow each other.
    Sequence(Vec<Syntax>),
    /// Parts of which one is taken.
    Choice(Vec<Syntax>),
    /// A part that may be left out.
    Optional(Box<Syntax>),
    /// A part once or more often.
    Repeat {
        /// What is repeated.
        body: Box<Syntax>,
        /// What stands between two of them.
        between: Option<Box<Syntax>>,
    },
    /// A part exactly this many times.
    Times {
        /// How many times.
        times: u32,
        /// What is repeated.
        body: Box<Syntax>,
    },
}

impl Syntax {
    /// Letters that stand there exactly so.
    pub fn literal(text: impl Into<String>) -> Syntax {
        Syntax::Literal(text.into())
    }

    /// The name of another rule.
    pub fn rule(name: impl Into<String>) -> Syntax {
        Syntax::Rule(name.into())
    }

    /// Letters described in words or as a range.
    pub fn described(text: impl Into<String>) -> Syntax {
        Syntax::Described(text.into())
    }

    /// Parts that follow each other.
    pub fn sequence(parts: impl IntoIterator<Item = Syntax>) -> Syntax {
        let mut line = Vec::new();
        for part in parts {
            match part {
                Syntax::Nothing => {}
                Syntax::Sequence(parts) => {
                    parts.into_iter().for_each(|p| follow(&mut line, p));
                }
                part => follow(&mut line, part),
            }
        }
        match line.len() {
            0 => Syntax::Nothing,
            1 => line.remove(0),
            _ => Syntax::Sequence(line),
        }
    }

    /// Parts of which one is taken. If one of them is [`Syntax::Nothing`], the others are optional.
    pub fn choice(parts: impl IntoIterator<Item = Syntax>) -> Syntax {
        let (mut ways, mut optional) = (Vec::new(), false);
        for part in parts {
            match part {
                Syntax::Nothing => optional = true,
                Syntax::Choice(parts) => ways.extend(parts),
                part => ways.push(part),
            }
        }
        let choice = match ways.len() {
            0 => Syntax::Nothing,
            1 => ways.remove(0),
            _ => Syntax::Choice(ways),
        };
        if optional { choice.optional() } else { choice }
    }

    /// This part, which may be left out.
    #[must_use]
    pub fn optional(self) -> Syntax {
        match self {
            Syntax::Nothing | Syntax::Optional(_) => self,
            part => Syntax::Optional(Box::new(part)),
        }
    }

    /// This part once or more often.
    #[must_use]
    pub fn repeated(self) -> Syntax {
        match self {
            Syntax::Nothing | Syntax::Repeat { between: None, .. } => self,
            body => Syntax::Repeat {
                body: Box::new(body),
                between: None,
            },
        }
    }

    /// This part once or more often, with another one between two of them.
    #[must_use]
    pub fn repeated_with(self, between: Syntax) -> Syntax {
        if between == Syntax::Nothing {
            return self.repeated();
        }
        Syntax::Repeat {
            body: Box::new(self),
            between: Some(Box::new(between)),
        }
    }

    /// This part exactly so many times.
    #[must_use]
    pub fn times(self, times: u32) -> Syntax {
        match (times, self) {
            (0, _) | (_, Syntax::Nothing) => Syntax::Nothing,
            (1, part) => part,
            (times, part) => Syntax::Times {
                times,
                body: Box::new(part),
            },
        }
    }

    /// The parts directly within this one.
    fn inner(&self) -> Vec<&Syntax> {
        match self {
            Syntax::Nothing | Syntax::Literal(_) | Syntax::Rule(_) | Syntax::Described(_) => {
                Vec::new()
            }
            Syntax::Sequence(parts) | Syntax::Choice(parts) => parts.iter().collect(),
            Syntax::Optional(body) | Syntax::Times { body, .. } => vec![body],
            Syntax::Repeat { body, between } => {
                let between = between.as_deref();
                std::iter::once(&**body).chain(between).collect()
            }
        }
    }

    /// The letters of a box.
    fn letters(&self) -> Option<&str> {
        match self {
            Syntax::Literal(text) | Syntax::Rule(text) | Syntax::Described(text) => Some(text),
            _ => None,
        }
    }

    /// How many parts stand within each other at most.
    fn depth(&self) -> usize {
        let mut deepest = 0;
        self.walk(|_, depth| deepest = deepest.max(depth));
        deepest
    }

    /// Every part, this one first, each with how deep it stands.
    fn walk(&self, mut each: impl FnMut(&Syntax, usize)) {
        let mut open = vec![(self, 1)];
        while let Some((part, depth)) = open.pop() {
            each(part, depth);
            open.extend(part.inner().into_iter().rev().map(|p| (p, depth + 1)));
        }
    }
}

/// Adds a part to a sequence. `a` followed by any number of `, a` becomes one repetition of `a` with a
/// comma between.
fn follow(line: &mut Vec<Syntax>, part: Syntax) {
    if let Syntax::Optional(inner) = &part
        && let Syntax::Repeat {
            body,
            between: None,
        } = &**inner
    {
        let parts = match &**body {
            Syntax::Sequence(parts) => parts.as_slice(),
            one => std::slice::from_ref(one),
        };
        let same = (0..parts.len()).find(|&from| line.ends_with(&parts[from..]));
        if let Some(from) = same {
            let body = line.split_off(line.len() - (parts.len() - from));
            let between = Syntax::sequence(parts[..from].iter().cloned());
            line.push(Syntax::sequence(body).repeated_with(between));
            return;
        }
    }
    line.push(part);
}

/// One rule of a [`Grammar`]: a name and what it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxRule {
    name: String,
    body: Syntax,
}

impl SyntaxRule {
    /// A rule.
    pub fn new(name: impl Into<String>, body: Syntax) -> SyntaxRule {
        SyntaxRule {
            name: name.into(),
            body,
        }
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What it stands for.
    pub fn body(&self) -> &Syntax {
        &self.body
    }
}

/// The rules of a language, in the host's order. Its text form is EBNF.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grammar {
    rules: Vec<SyntaxRule>,
    by_name: BTreeMap<String, usize>,
}

impl Grammar {
    /// Checks the rules. A rule may name others that are not there; [`Grammar::unknown`] tells them.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a name that two rules have, and [`ModelError::LimitExceeded`] above
    /// [`MOST_SYNTAX_RULES`], [`MOST_SYNTAX_PARTS`], [`MOST_SYNTAX_DEPTH`] or [`MOST_SYNTAX_LETTERS`].
    pub fn new(rules: Vec<SyntaxRule>) -> Result<Grammar, ModelError> {
        let above = |limit| Err(ModelError::LimitExceeded { limit });
        if rules.len() > MOST_SYNTAX_RULES {
            return above("syntax_rules");
        }
        let (mut parts, mut deepest, mut longest) = (0, 0, 0);
        let mut by_name = BTreeMap::new();
        for (at, rule) in rules.iter().enumerate() {
            longest = longest.max(rule.name.chars().count());
            deepest = deepest.max(rule.body.depth());
            rule.body.walk(|part, _| {
                parts += 1;
                longest = longest.max(part.letters().map_or(0, |l| l.chars().count()));
            });
            if by_name.insert(rule.name.clone(), at).is_some() {
                let id = Id::new(rule.name.clone());
                return Err(ModelError::DuplicateId { id });
            }
        }
        if parts > MOST_SYNTAX_PARTS {
            return above("syntax_parts");
        }
        if deepest > MOST_SYNTAX_DEPTH {
            return above("syntax_depth");
        }
        if longest > MOST_SYNTAX_LETTERS {
            return above("syntax_letters");
        }
        Ok(Grammar { rules, by_name })
    }

    /// Reads rules from EBNF, in the forms of ISO 14977, of the W3C and of Wirth, or from BNF.
    ///
    /// A rule is a name, one of `=`, `::=`, `:=` or `:`, and its parts; it ends with `;`, with `.` or where
    /// the next one begins. Known are `"a"` and `'a'`, `|`, `,` or a space between parts, `( )`, `[ ]`,
    /// `{ }`, `*`, `+` and `?` after a part, `3 * a`, `a - b`, `? in words ?`, ranges such as `[a-z]`, and
    /// comments in `(* *)` and `/* */` and after `//`. Where the first rule has its name in `< >`, words
    /// without them are letters.
    ///
    /// # Errors
    ///
    /// Every [`GrammarError`], with the line and column where it is.
    pub fn parse(text: &str) -> Result<Grammar, GrammarError> {
        text::read(text)
    }

    /// The rules in their order.
    pub fn rules(&self) -> &[SyntaxRule] {
        &self.rules
    }

    /// The rule of this name.
    pub fn rule(&self, name: &str) -> Option<&SyntaxRule> {
        self.by_name.get(name).and_then(|&at| self.rules.get(at))
    }

    /// Whether a rule has this name.
    pub fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// The names that rules use and that no rule has, each once, in the order of their first use.
    pub fn unknown(&self) -> Vec<&str> {
        let (mut names, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
        for rule in &self.rules {
            let mut open = vec![&rule.body];
            while let Some(part) = open.pop() {
                if let Syntax::Rule(name) = part
                    && !self.has(name)
                    && seen.insert(name.as_str())
                {
                    names.push(name.as_str());
                }
                open.extend(part.inner().into_iter().rev());
            }
        }
        names
    }

    /// Where the boxes and tracks of all rules stand, one rule below the other. Longer rules continue in
    /// another row so that they fit into `room` points, if each of their boxes does.
    ///
    /// `measure` tells how wide a text is in a box of a kind.
    pub fn places(
        &self,
        room: Option<f64>,
        measure: impl Fn(&str, SyntaxBoxKind) -> f64,
    ) -> SyntaxPlaces {
        place::places(self, room, &measure)
    }
}
