//! `Decimal`: exact decimal numbers.

use std::cmp::Ordering;
use std::fmt;

use crate::model::base::ModelError;

/// The largest scale; 10 to its power still fits an `i128`.
const MAX_SCALE: u8 = 38;

/// `mantissa` divided by 10 to the power of `scale`. It keeps its scale: 12.50 stays 12.50. `==`
/// compares the parts; [`Decimal::compare`] compares the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Decimal {
    mantissa: i128,
    scale: u8,
}

/// 10 to the power of `scale`, which is at most [`MAX_SCALE`].
fn power(scale: u8) -> i128 {
    10_i128.pow(u32::from(scale))
}

impl Decimal {
    /// The number, or `Overflow` for a scale above 38.
    pub fn new(mantissa: i128, scale: u8) -> Result<Decimal, ModelError> {
        if scale > MAX_SCALE {
            return Err(ModelError::Overflow);
        }
        Ok(Decimal { mantissa, scale })
    }

    /// The number times 10 to the power of its scale.
    pub fn mantissa(self) -> i128 {
        self.mantissa
    }

    /// How many digits follow the full stop.
    pub fn scale(self) -> u8 {
        self.scale
    }

    /// Compares the numbers exactly: 9.99 equals 9.990.
    pub fn compare(self, other: Decimal) -> Ordering {
        let whole = |d: Decimal| d.mantissa / power(d.scale);
        // Both remainders stay below 10 to the power of 38 after they get the same scale.
        let top = self.scale.max(other.scale);
        let rest = |d: Decimal| d.mantissa % power(d.scale) * power(top - d.scale);
        whole(self)
            .cmp(&whole(other))
            .then_with(|| rest(self).cmp(&rest(other)))
    }

    /// The exact sum with the larger scale, or `Overflow`.
    pub fn checked_add(self, other: Decimal) -> Result<Decimal, ModelError> {
        let scale = self.scale.max(other.scale);
        let lift = |d: Decimal| d.mantissa.checked_mul(power(scale - d.scale));
        let sum = lift(self)
            .zip(lift(other))
            .and_then(|(a, b)| a.checked_add(b));
        let mantissa = sum.ok_or(ModelError::Overflow)?;
        Ok(Decimal { mantissa, scale })
    }

    /// Reads digits with an optional minus sign and full stop, such as `-12.50`.
    pub fn parse(text: &str) -> Option<Decimal> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let numeric = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !numeric(whole) || (digits.contains('.') && !numeric(fraction)) {
            return None;
        }
        let scale = u8::try_from(fraction.len())
            .ok()
            .filter(|s| *s <= MAX_SCALE)?;
        // The sign goes in front of the digits, because the lowest i128 has no positive partner.
        let sign = if negative { "-" } else { "" };
        let mantissa = format!("{sign}{whole}{fraction}").parse().ok()?;
        Some(Decimal { mantissa, scale })
    }
}

impl From<i64> for Decimal {
    fn from(value: i64) -> Decimal {
        Decimal {
            mantissa: value.into(),
            scale: 0,
        }
    }
}

impl fmt::Display for Decimal {
    /// Exactly `scale` digits after the full stop.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.mantissa < 0 { "-" } else { "" };
        let digits = self.mantissa.unsigned_abs();
        if self.scale == 0 {
            return write!(f, "{sign}{digits}");
        }
        let unit = power(self.scale).unsigned_abs();
        let width = usize::from(self.scale);
        write!(f, "{sign}{}.{:0width$}", digits / unit, digits % unit)
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;
    use crate::model::base::ModelError;
    use std::cmp::Ordering;

    fn d(text: &str) -> Decimal {
        Decimal::parse(text).unwrap()
    }

    #[test]
    fn dgr001_text_and_scale_survive() {
        let lowest = i128::MIN.to_string();
        for text in ["0", "-0.05", "12.50", "-12.50", "0.000", lowest.as_str()] {
            assert_eq!(d(text).to_string(), text);
        }
        let tiny = Decimal::new(i128::MIN, 38).unwrap();
        assert_eq!(d(&tiny.to_string()), tiny);
        for bad in [
            "", "-", ".5", "5.", "1,5", "+1", "1e3", "1.2.3", "--1", "1.-2", " 1", "٣",
        ] {
            assert_eq!(Decimal::parse(bad), None, "{bad}");
        }
        assert_eq!(Decimal::new(1, 39), Err(ModelError::Overflow));
    }

    #[test]
    fn dgr003_sums_are_exact_or_an_error() {
        assert_eq!(d("0.1").checked_add(d("0.20")).unwrap().to_string(), "0.30");
        let top = Decimal::new(i128::MAX, 0).unwrap();
        assert_eq!(top.checked_add(d("1")), Err(ModelError::Overflow));
        assert_eq!(top.checked_add(d("0.1")), Err(ModelError::Overflow));
    }

    #[test]
    fn dgr003_comparison_is_exact_at_the_limits() {
        let all = [
            Decimal::new(i128::MIN, 0).unwrap(),
            d("-10"),
            d("-9.99"),
            d("-0.5"),
            Decimal::new(-1, 38).unwrap(),
            d("0"),
            Decimal::new(1, 38).unwrap(),
            d("0.5"),
            d("9.99"),
            d("10"),
            Decimal::new(i128::MAX, 0).unwrap(),
        ];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                assert_eq!(a.compare(*b), i.cmp(&j), "{a} {b}");
            }
        }
        assert_eq!(d("9.99").compare(d("9.990")), Ordering::Equal);
        assert_eq!(d("0").compare(d("-0.00")), Ordering::Equal);
    }
}
