//! A formula in one variable, as a text describes a curve. It holds numbers, x, `+ - * / ^`, parentheses
//! and a few functions, and nothing else can be called.

use std::f64::consts::{E, PI};
use std::ops::Range;

/// The most bytes of a formula, which also limits how deep it goes.
pub(super) const MOST_FORMULA: usize = 200;

/// The functions, each of one number. Angles are in radians.
pub(in crate::model::drawing) const FUNCTIONS: [&str; 11] = [
    "sin", "cos", "tan", "asin", "acos", "atan", "sqrt", "abs", "exp", "ln", "log",
];

const LONG: &str = "This formula is too long.";
const SIGN: &str = "This sign cannot stand here in a formula.";
const NAME: &str = "A formula knows x, pi, e and functions such as sin(x).";
const CLOSE: &str = "A closing parenthesis is missing.";
const OPEN: &str = "Write what the function takes in parentheses, such as: sin(x)";
const MORE: &str = "The formula goes on here.";

/// The mistakes that a user can see.
#[cfg(test)]
pub(super) const SAID: [&str; 6] = [LONG, SIGN, NAME, CLOSE, OPEN, MORE];

#[derive(Clone, Debug, PartialEq)]
enum Part {
    X,
    Number(f64),
    Two(char, Box<[Part; 2]>),
    /// The position in [`FUNCTIONS`].
    Call(usize, Box<Part>),
}

/// A formula that was read.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Formula(Part);

impl Formula {
    /// Reads a formula. A mistake comes with its bytes.
    pub(super) fn read(text: &str) -> Result<Formula, (Range<usize>, &'static str)> {
        if text.len() > MOST_FORMULA {
            return Err((0..text.len(), LONG));
        }
        let mut reader = Reader { text, at: 0 };
        let part = reader.sum()?;
        match reader.next() {
            None => Ok(Formula(part)),
            Some(_) => Err(reader.wrong(SIGN)),
        }
    }

    /// Its value; no finite number where it has none.
    pub(super) fn at(&self, x: f64) -> f64 {
        value(&self.0, x)
    }
}

fn value(part: &Part, x: f64) -> f64 {
    match part {
        Part::X => x,
        Part::Number(number) => *number,
        Part::Two(sign, parts) => {
            let [a, b] = [value(&parts[0], x), value(&parts[1], x)];
            match sign {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => a / b,
                _ => a.powf(b),
            }
        }
        Part::Call(function, inside) => {
            let v = value(inside, x);
            match FUNCTIONS[*function] {
                "sin" => v.sin(),
                "cos" => v.cos(),
                "tan" => v.tan(),
                "asin" => v.asin(),
                "acos" => v.acos(),
                "atan" => v.atan(),
                "sqrt" => v.sqrt(),
                "abs" => v.abs(),
                "exp" => v.exp(),
                "ln" => v.ln(),
                _ => v.log10(),
            }
        }
    }
}

type Done = Result<Part, (Range<usize>, &'static str)>;

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    /// The next sign that is no space.
    fn next(&mut self) -> Option<char> {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start().len();
        self.text[self.at..].chars().next()
    }

    fn takes(&mut self, sign: char) -> bool {
        let there = self.next() == Some(sign);
        self.at += if there { sign.len_utf8() } else { 0 };
        there
    }

    /// A mistake at the next sign, or at the end.
    fn wrong(&mut self, words: &'static str) -> (Range<usize>, &'static str) {
        let long = self.next().map_or(0, char::len_utf8);
        (self.at..self.at + long, words)
    }

    /// How many bytes of the rest are of this kind.
    fn run(&self, inside: impl Fn(char) -> bool) -> &str {
        let rest = &self.text[self.at..];
        &rest[..rest.find(|c| !inside(c)).unwrap_or(rest.len())]
    }

    fn sum(&mut self) -> Done {
        let mut all = self.product()?;
        loop {
            let sign = match self.next() {
                Some('+') => '+',
                Some('-' | '−') => '-',
                _ => return Ok(all),
            };
            let _ = self.takes('+') || self.takes('-') || self.takes('−');
            all = Part::Two(sign, Box::new([all, self.product()?]));
        }
    }

    fn product(&mut self) -> Done {
        let mut all = self.signed()?;
        loop {
            let sign = match self.next() {
                Some('/') => '/',
                Some('*' | '·') => '*',
                // Two factors side by side, such as 2x.
                Some(c) if c == '(' || c == '.' || c.is_alphanumeric() => {
                    all = Part::Two('*', Box::new([all, self.power()?]));
                    continue;
                }
                _ => return Ok(all),
            };
            let _ = self.takes('/') || self.takes('*') || self.takes('·');
            all = Part::Two(sign, Box::new([all, self.signed()?]));
        }
    }

    fn signed(&mut self) -> Done {
        if self.takes('-') || self.takes('−') {
            let minus = Part::Number(-1.0);
            return Ok(Part::Two('*', Box::new([minus, self.signed()?])));
        }
        self.power()
    }

    fn power(&mut self) -> Done {
        let base = self.single()?;
        if !self.takes('^') {
            return Ok(base);
        }
        // From the right, and with a sign: 2^-x^2.
        Ok(Part::Two('^', Box::new([base, self.signed()?])))
    }

    fn single(&mut self) -> Done {
        let Some(first) = self.next() else {
            return Err(self.wrong(MORE));
        };
        if self.takes('(') {
            return self.closed();
        }
        if first.is_ascii_digit() || first == '.' {
            let word = self.run(|c| c.is_ascii_digit() || c == '.');
            let (long, number) = (word.len(), word.parse());
            let at = self.at..self.at + long;
            self.at = at.end;
            return number.map(Part::Number).map_err(|_| (at, SIGN));
        }
        if !first.is_alphabetic() {
            return Err(self.wrong(SIGN));
        }
        let word = self.run(char::is_alphabetic).to_owned();
        let at = self.at..self.at + word.len();
        self.at = at.end;
        match word.as_str() {
            "x" => return Ok(Part::X),
            "pi" | "π" => return Ok(Part::Number(PI)),
            "e" => return Ok(Part::Number(E)),
            _ => {}
        }
        let function = FUNCTIONS.iter().position(|name| *name == word);
        let function = function.ok_or((at, NAME))?;
        if !self.takes('(') {
            return Err(self.wrong(OPEN));
        }
        Ok(Part::Call(function, Box::new(self.closed()?)))
    }

    /// What stands in parentheses, of which the first is read already.
    fn closed(&mut self) -> Done {
        let inside = self.sum()?;
        if self.takes(')') {
            Ok(inside)
        } else {
            Err(self.wrong(CLOSE))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_formula_has_the_value_that_is_usual() {
        for (text, x, wanted) in [
            ("0.5*(x - 1)^2 - 1", 3.0, 1.0),
            ("0.5(x-1)^2-1", 3.0, 1.0),
            ("-x^2", 3.0, -9.0),
            ("2^3^2", 0.0, 512.0),
            ("2^-1", 0.0, 0.5),
            ("8/2/2", 0.0, 2.0),
            ("1 - 2 - 3", 0.0, -4.0),
            ("2x sin(pi/2) + abs(−3)", 4.0, 11.0),
            ("ln(e) + log(100) + sqrt(4)", 0.0, 5.0),
            ("2 (x)(x)", 3.0, 18.0),
        ] {
            let value = Formula::read(text).unwrap().at(x);
            assert!((value - wanted).abs() < 1e-12, "{text}: {value}");
        }
        assert!(!Formula::read("1/x").unwrap().at(0.0).is_finite());
    }

    #[test]
    fn a_mistake_has_its_place() {
        for (text, at, words) in [
            ("", 0..0, MORE),
            ("x +", 3..3, MORE),
            ("(x", 2..2, CLOSE),
            ("sin x", 4..5, OPEN),
            ("2 foo", 2..5, NAME),
            ("x)", 1..2, SIGN),
            ("1.2.3", 0..5, SIGN),
            ("x = 2", 2..3, SIGN),
        ] {
            assert_eq!(Formula::read(text).unwrap_err(), (at, words), "{text}");
        }
        let deep = "(".repeat(MOST_FORMULA);
        assert!(Formula::read(&deep).is_err());
        assert!(Formula::read(&"-".repeat(MOST_FORMULA + 1)).is_err());
    }
}
