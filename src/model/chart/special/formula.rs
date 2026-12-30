//! A formula as people write it, such as `2 sin(x) / x`, read once and computed often.
//!
//! It knows numbers, the variables that the host names, the four operations, powers and a fixed
//! list of functions; nothing in it can reach anything else. Its length and depth are bounded.

use std::f64::consts::{E, PI};

/// The most characters of a formula.
const LONGEST: usize = 500;
/// The most parts within each other.
const DEEPEST: usize = 60;

/// Why a text is no formula. `at` counts the characters before the place. The text itself is not
/// part of the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FormulaError {
    /// There is nothing to compute.
    #[error("the formula is empty")]
    Empty,
    /// More than 500 characters.
    #[error("the formula is too long")]
    TooLong,
    /// More than 60 parts within each other.
    #[error("the formula has too many parts within each other")]
    TooDeep,
    /// A name that is neither a variable, a constant nor a function.
    #[error("the name at character {at} is unknown")]
    UnknownName {
        /// Where it begins.
        at: usize,
    },
    /// Something that cannot stand there, or an end where more is needed.
    #[error("the formula cannot be read from character {at} on")]
    Unexpected {
        /// Where it is.
        at: usize,
    },
}

/// The functions of one value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum One {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Exp,
    Ln,
    Log,
    Sqrt,
    Abs,
    Floor,
    Ceil,
    Round,
    Sign,
}

const ONE: [(&str, One); 18] = [
    ("sin", One::Sin),
    ("cos", One::Cos),
    ("tan", One::Tan),
    ("asin", One::Asin),
    ("acos", One::Acos),
    ("atan", One::Atan),
    ("sinh", One::Sinh),
    ("cosh", One::Cosh),
    ("tanh", One::Tanh),
    ("exp", One::Exp),
    ("ln", One::Ln),
    ("log", One::Log),
    ("sqrt", One::Sqrt),
    ("abs", One::Abs),
    ("floor", One::Floor),
    ("ceil", One::Ceil),
    ("round", One::Round),
    ("sign", One::Sign),
];

impl One {
    fn of(self, v: f64) -> f64 {
        match self {
            One::Sin => v.sin(),
            One::Cos => v.cos(),
            One::Tan => v.tan(),
            One::Asin => v.asin(),
            One::Acos => v.acos(),
            One::Atan => v.atan(),
            One::Sinh => v.sinh(),
            One::Cosh => v.cosh(),
            One::Tanh => v.tanh(),
            One::Exp => v.exp(),
            One::Ln => v.ln(),
            One::Log => v.log10(),
            One::Sqrt => v.sqrt(),
            One::Abs => v.abs(),
            One::Floor => v.floor(),
            One::Ceil => v.ceil(),
            One::Round => v.round(),
            // Zero has no sign; `signum` would give it one.
            One::Sign if v == 0.0 => 0.0,
            One::Sign => v.signum(),
        }
    }
}

/// What is computed with two values.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Two {
    Plus,
    Minus,
    Times,
    By,
    Power,
    Least,
    Most,
}

/// A step of the computation on a stack.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Number(f64),
    Variable(usize),
    Negative,
    One(One),
    Two(Two),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Number(f64),
    /// Where the name begins and ends.
    Name(usize, usize),
    Sign(char),
}

/// A formula that was read.
///
/// Between a number or a closing bracket and what follows it a `*` may be left out, so `2x` and
/// `3 sin(x)` are products. A power binds more than a sign before it: `-x^2` is never above zero.
///
/// ```
/// use rune_kit_extended::model::chart::Formula;
///
/// let wave = Formula::new("2 sin(x) + 1")?;
/// assert_eq!(wave.at(0.0), 1.0);
/// assert!(Formula::new("2 +").is_err());
/// # Ok::<(), rune_kit_extended::model::chart::FormulaError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    text: String,
    steps: Vec<Step>,
    /// How many values the computation holds at most.
    room: usize,
}

impl Formula {
    /// A formula of `x`.
    ///
    /// # Errors
    ///
    /// Every [`FormulaError`].
    pub fn new(text: &str) -> Result<Formula, FormulaError> {
        Formula::with(text, &["x"])
    }

    /// A formula of these variables.
    ///
    /// # Errors
    ///
    /// Every [`FormulaError`].
    pub fn with(text: &str, variables: &[&str]) -> Result<Formula, FormulaError> {
        // One more than allowed is enough to know, however long the text is.
        let signs: Vec<char> = text.chars().take(LONGEST + 1).collect();
        if signs.len() > LONGEST {
            return Err(FormulaError::TooLong);
        }
        let tokens = tokens(&signs)?;
        if tokens.is_empty() {
            return Err(FormulaError::Empty);
        }
        let mut reader = Reader {
            signs: &signs,
            tokens: &tokens,
            next: 0,
            variables,
            steps: Vec::new(),
        };
        reader.sum(0)?;
        if reader.next < tokens.len() {
            return Err(reader.unexpected());
        }
        let mut held = 0_usize;
        let mut room = 0;
        for step in &reader.steps {
            match step {
                Step::Number(_) | Step::Variable(_) => held += 1,
                Step::Two(_) => held = held.saturating_sub(1),
                Step::Negative | Step::One(_) => {}
            }
            room = room.max(held);
        }
        Ok(Formula {
            text: text.trim().to_owned(),
            steps: reader.steps,
            room,
        })
    }

    /// The text as it was given.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The value for one variable. Where the formula has none, it is not finite.
    pub fn at(&self, x: f64) -> f64 {
        self.value(&[x])
    }

    /// The value for these variables, in their order; a missing one gives a value that is not
    /// finite.
    pub fn value(&self, variables: &[f64]) -> f64 {
        let mut held: Vec<f64> = Vec::with_capacity(self.room);
        for step in &self.steps {
            match *step {
                Step::Number(v) => held.push(v),
                Step::Variable(n) => held.push(variables.get(n).copied().unwrap_or(f64::NAN)),
                Step::Negative => {
                    if let Some(v) = held.last_mut() {
                        *v = -*v;
                    }
                }
                Step::One(f) => {
                    if let Some(v) = held.last_mut() {
                        *v = f.of(*v);
                    }
                }
                Step::Two(f) => {
                    let (Some(b), Some(a)) = (held.pop(), held.last_mut()) else {
                        return f64::NAN;
                    };
                    // The comparisons and the power of zero would make a number out of none.
                    if a.is_nan() || b.is_nan() {
                        return f64::NAN;
                    }
                    *a = match f {
                        Two::Plus => *a + b,
                        Two::Minus => *a - b,
                        Two::Times => *a * b,
                        Two::By => *a / b,
                        Two::Power => a.powf(b),
                        Two::Least => a.min(b),
                        Two::Most => a.max(b),
                    };
                }
            }
        }
        held.pop().unwrap_or(f64::NAN)
    }
}

/// The parts of the text, each with the place where it begins.
fn tokens(signs: &[char]) -> Result<Vec<(usize, Token)>, FormulaError> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = signs.get(i) {
        let start = i;
        let run = |from: usize, of: &dyn Fn(char) -> bool| {
            from + signs[from..].iter().take_while(|&&c| of(c)).count()
        };
        i += 1;
        let token = match c {
            c if c.is_whitespace() => continue,
            '0'..='9' | '.' => {
                let digits = |c: char| c.is_ascii_digit() || c == '.';
                i = run(start, &digits);
                // `2e3` is a number, but `2e` is two times the constant.
                let after = match signs.get(i) {
                    Some('e' | 'E') => match signs.get(i + 1) {
                        Some('+' | '-') => i + 2,
                        _ => i + 1,
                    },
                    _ => signs.len(),
                };
                if signs.get(after).is_some_and(char::is_ascii_digit) {
                    i = run(after, &|c| c.is_ascii_digit());
                }
                let text: String = signs[start..i].iter().collect();
                let number = text.parse::<f64>().ok().filter(|v| v.is_finite());
                Token::Number(number.ok_or(FormulaError::Unexpected { at: start })?)
            }
            c if c.is_alphabetic() => {
                i = run(start, &|c| {
                    c.is_alphabetic() || c.is_ascii_digit() || c == '_'
                });
                Token::Name(start, i)
            }
            '+' | '*' | '/' | '^' | '(' | ')' | ',' => Token::Sign(c),
            '-' | '\u{2212}' => Token::Sign('-'),
            '\u{b7}' | '\u{d7}' => Token::Sign('*'),
            '\u{b2}' | '\u{b3}' => {
                out.push((start, Token::Sign('^')));
                Token::Number(if c == '\u{b2}' { 2.0 } else { 3.0 })
            }
            _ => return Err(FormulaError::Unexpected { at: start }),
        };
        out.push((start, token));
    }
    Ok(out)
}

/// Reads the parts from left to right into steps.
struct Reader<'a> {
    signs: &'a [char],
    tokens: &'a [(usize, Token)],
    next: usize,
    variables: &'a [&'a str],
    steps: Vec<Step>,
}

impl Reader<'_> {
    fn unexpected(&self) -> FormulaError {
        let at = self.tokens.get(self.next).map(|t| t.0);
        FormulaError::Unexpected {
            at: at.unwrap_or(self.signs.len()),
        }
    }

    fn token(&self) -> Option<Token> {
        self.tokens.get(self.next).map(|t| t.1)
    }

    /// Whether this sign is next, which is then read.
    fn takes(&mut self, sign: char) -> bool {
        let there = self.token() == Some(Token::Sign(sign));
        self.next += usize::from(there);
        there
    }

    fn sum(&mut self, depth: usize) -> Result<(), FormulaError> {
        if depth > DEEPEST {
            return Err(FormulaError::TooDeep);
        }
        self.product(depth)?;
        loop {
            let two = if self.takes('+') {
                Two::Plus
            } else if self.takes('-') {
                Two::Minus
            } else {
                return Ok(());
            };
            self.product(depth)?;
            self.steps.push(Step::Two(two));
        }
    }

    fn product(&mut self, depth: usize) -> Result<(), FormulaError> {
        self.signed(depth)?;
        loop {
            let two = if self.takes('*') {
                Two::Times
            } else if self.takes('/') {
                Two::By
            } else if matches!(self.token(), Some(Token::Name(..) | Token::Sign('('))) {
                // The sign of the product is left out. Two numbers beside each other are a slip.
                self.power(depth)?;
                self.steps.push(Step::Two(Two::Times));
                continue;
            } else {
                return Ok(());
            };
            self.signed(depth)?;
            self.steps.push(Step::Two(two));
        }
    }

    fn signed(&mut self, depth: usize) -> Result<(), FormulaError> {
        let mut negative = false;
        loop {
            if self.takes('-') {
                negative = !negative;
            } else if !self.takes('+') {
                break;
            }
        }
        self.power(depth)?;
        if negative {
            self.steps.push(Step::Negative);
        }
        Ok(())
    }

    /// A power of a power is read from the right: `2^3^2` is 512.
    fn power(&mut self, depth: usize) -> Result<(), FormulaError> {
        if depth > DEEPEST {
            return Err(FormulaError::TooDeep);
        }
        self.atom(depth)?;
        if self.takes('^') {
            self.signed(depth + 1)?;
            self.steps.push(Step::Two(Two::Power));
        }
        Ok(())
    }

    fn atom(&mut self, depth: usize) -> Result<(), FormulaError> {
        match self.token() {
            Some(Token::Number(v)) => {
                self.next += 1;
                self.steps.push(Step::Number(v));
                Ok(())
            }
            Some(Token::Name(from, to)) => {
                self.next += 1;
                let name: String = self.signs[from..to].iter().collect();
                self.name(&name, from, depth)
            }
            Some(Token::Sign('(')) => {
                self.next += 1;
                self.sum(depth + 1)?;
                self.closed()
            }
            _ => Err(self.unexpected()),
        }
    }

    fn closed(&mut self) -> Result<(), FormulaError> {
        if self.takes(')') {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn name(&mut self, name: &str, at: usize, depth: usize) -> Result<(), FormulaError> {
        // The names of the host go first.
        if let Some(n) = self.variables.iter().position(|v| *v == name) {
            self.steps.push(Step::Variable(n));
            return Ok(());
        }
        let step = match name {
            "pi" | "π" => Step::Number(PI),
            "e" => Step::Number(E),
            "min" | "max" => {
                let two = if name == "min" { Two::Least } else { Two::Most };
                if !self.takes('(') {
                    return Err(self.unexpected());
                }
                self.sum(depth + 1)?;
                while self.takes(',') {
                    self.sum(depth + 1)?;
                    self.steps.push(Step::Two(two));
                }
                return self.closed();
            }
            _ => {
                let one = ONE.iter().find(|(n, _)| *n == name);
                let (_, one) = one.ok_or(FormulaError::UnknownName { at })?;
                if !self.takes('(') {
                    return Err(self.unexpected());
                }
                self.sum(depth + 1)?;
                self.closed()?;
                Step::One(*one)
            }
        };
        self.steps.push(step);
        Ok(())
    }
}
