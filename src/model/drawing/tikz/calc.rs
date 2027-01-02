//! Calculations as PGF writes them: `2*sin(30) + 1cm`. Angles are in degrees.

use super::SIZE;

/// The points of TeX in a centimeter.
const CENTIMETER: f64 = 28.452_74;
/// The points of the drawing in a centimeter.
pub(super) const CM: f64 = CENTIMETER * SIZE;
const DEEPEST: usize = 40;
/// No picture has larger numbers.
const MOST: f64 = 1e9;

pub(super) const NUMBER: &str = "Write a number or a calculation, such as: 2*sin(30)";
const UNKNOWN: &str = "This function is not known here.";

/// A number, and whether it is a length with a unit. Lengths are in points of TeX.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Value {
    pub(super) number: f64,
    pub(super) unit: bool,
}

impl Value {
    /// A length in points of the drawing; a number without a unit counts as so many of `one`.
    pub(super) fn long(self, one: f64) -> f64 {
        if self.unit {
            self.number * SIZE
        } else {
            self.number * one
        }
    }
}

struct Reader<'t> {
    rest: &'t str,
    unit: bool,
    depth: usize,
}

type Number = Result<f64, &'static str>;

/// The value of a calculation.
pub(super) fn value(text: &str) -> Result<Value, &'static str> {
    let mut reader = Reader {
        rest: text,
        unit: false,
        depth: 0,
    };
    let number = reader.sum()?;
    reader.skip();
    if number.abs() > MOST {
        return Err("This number is too large.");
    }
    if reader.rest.is_empty() && number.is_finite() {
        Ok(Value {
            number,
            unit: reader.unit,
        })
    } else {
        Err(NUMBER)
    }
}

/// A number for what has no unit, such as an angle.
pub(super) fn plain(text: &str) -> Number {
    value(text).map(|v| v.number)
}

/// How long a unit is.
fn unit(name: &str) -> Option<f64> {
    Some(match name {
        "pt" | "px" => 1.0,
        "bp" => 1.003_75,
        "cm" => CENTIMETER,
        "mm" => CENTIMETER / 10.0,
        "in" => 72.27,
        "em" => 10.0,
        "ex" => 4.3,
        _ => return None,
    })
}

impl Reader<'_> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn takes(&mut self, sign: char) -> bool {
        self.skip();
        let rest = self.rest.strip_prefix(sign);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    fn sum(&mut self) -> Number {
        self.depth += 1;
        if self.depth > DEEPEST {
            return Err("There are too many brackets within each other.");
        }
        let mut sum = self.product()?;
        loop {
            if self.takes('+') {
                sum += self.product()?;
            } else if self.takes('-') {
                sum -= self.product()?;
            } else {
                self.depth -= 1;
                return Ok(sum);
            }
        }
    }

    fn product(&mut self) -> Number {
        let mut product = self.signed()?;
        loop {
            if self.takes('*') {
                product *= self.signed()?;
            } else if self.takes('/') {
                product /= self.signed()?;
            } else {
                return Ok(product);
            }
        }
    }

    fn signed(&mut self) -> Number {
        let mut sign = 1.0;
        loop {
            if self.takes('-') {
                sign = -sign;
            } else if !self.takes('+') {
                return Ok(sign * self.power()?);
            }
        }
    }

    fn power(&mut self) -> Number {
        let mut base = self.atom()?;
        while self.takes('^') {
            let negative = self.takes('-');
            let by = self.atom()?;
            base = base.powf(if negative { -by } else { by });
        }
        Ok(base)
    }

    fn atom(&mut self) -> Number {
        self.skip();
        let value = if self.takes('(') {
            let inside = self.sum()?;
            self.closed(')')?;
            inside
        } else if self.takes('{') {
            let inside = self.sum()?;
            self.closed('}')?;
            inside
        } else if self.rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            self.function()?
        } else {
            let digits = |c: char| c.is_ascii_digit() || c == '.';
            let end = self.rest.find(|c| !digits(c)).unwrap_or(self.rest.len());
            let (number, rest) = self.rest.split_at(end);
            self.rest = rest;
            number.parse().map_err(|_| NUMBER)?
        };
        self.skip();
        let name = super::bit::letters(self.rest);
        if name.is_empty() {
            return Ok(value);
        }
        // `r` says that an angle is a part of a circle with the radius one.
        if name == "r" {
            self.rest = &self.rest[1..];
            return Ok(value.to_degrees());
        }
        let long = unit(name).ok_or(NUMBER)?;
        self.rest = &self.rest[name.len()..];
        self.unit = true;
        Ok(value * long)
    }

    fn closed(&mut self, sign: char) -> Result<(), &'static str> {
        self.takes(sign).then_some(()).ok_or(NUMBER)
    }

    fn function(&mut self) -> Number {
        let end = self.rest.find(|c: char| !c.is_ascii_alphanumeric());
        let (name, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        match name {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            _ => {}
        }
        if !self.takes('(') {
            return Err(UNKNOWN);
        }
        let a = self.sum()?;
        let mut all = vec![a];
        while self.takes(',') {
            all.push(self.sum()?);
        }
        self.closed(')')?;
        let b = all.get(1).copied();
        let two = b.ok_or("This function needs two numbers.");
        Ok(match name {
            "sin" => a.to_radians().sin(),
            "cos" => a.to_radians().cos(),
            "tan" => a.to_radians().tan(),
            "asin" => a.asin().to_degrees(),
            "acos" => a.acos().to_degrees(),
            "atan" => a.atan().to_degrees(),
            "atan2" => a.atan2(two?).to_degrees(),
            "sinh" => a.sinh(),
            "cosh" => a.cosh(),
            "tanh" => a.tanh(),
            "sqrt" => a.sqrt(),
            "exp" => a.exp(),
            "ln" => a.ln(),
            "log10" => a.log10(),
            "log2" => a.log2(),
            "abs" => a.abs(),
            "sign" if a == 0.0 => 0.0,
            "sign" => a.signum(),
            "int" => a.trunc(),
            "round" => a.round(),
            "floor" => a.floor(),
            "ceil" => a.ceil(),
            "deg" => a.to_degrees(),
            "rad" => a.to_radians(),
            "pow" => a.powf(two?),
            "mod" => a % two?,
            "Mod" => a.rem_euclid(two?),
            "div" => (a / two?).trunc(),
            "veclen" => a.hypot(two?),
            "max" => all.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            "min" => all.iter().copied().fold(f64::INFINITY, f64::min),
            _ => return Err(UNKNOWN),
        })
    }
}

/// A number as a variable holds it, without the last digits that only come from the calculation.
pub(super) fn written(number: f64) -> String {
    let text = format!("{number:.5}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculations_are_those_of_pgf() {
        let same = |text: &str, number: f64| {
            let got = plain(text).unwrap();
            assert!((got - number).abs() < 1e-9, "{text}: {got}");
        };
        same("1 + 2*3", 7.0);
        same("2*-1", -2.0);
        same("-2^2", -4.0);
        same("{(1+1)}/4", 0.5);
        same("2*sin(30)", 1.0);
        same("atan2(1,1)", 45.0);
        same("max(1,3,2)", 3.0);
        same("pi r", 180.0);
        same(".5", 0.5);
        same("Mod(-1,3)", 2.0);
        assert_eq!(value("1cm").unwrap().long(1.0), CM);
        // As in TeX, a number beside a length counts as points.
        same("1cm + 20", CENTIMETER + 20.0);
        same("2cm/1cm", 2.0);
        assert!(value("2*3mm").unwrap().unit);
        for wrong in [
            "", "1+", "(1", "foo(2)", "1/0", "3 apples", "pow(2)", "ln(-1)", "é",
        ] {
            assert!(value(wrong).is_err(), "{wrong}");
        }
        assert!(value("10^300").is_err() && value("1e9*2").is_err());
        assert!(value(&"(".repeat(100_000)).is_err());
        assert_eq!([0.1 + 0.2, -0.0, 3.0].map(written), ["0.3", "0", "3"]);
    }
}
