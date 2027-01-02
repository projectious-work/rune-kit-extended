//! Numbers in the user's locale, as exact decimals (`advanced-inputs`, ADV-010 to ADV-014).
//!
//! Nothing here uses binary floating point, and nothing guesses: text that the separators of the
//! locale cannot explain is no number.

use std::cmp::Ordering;
use std::fmt;

/// The most digits of a number. With [`MAX_PLACES`] it keeps every sum and comparison inside
/// `i128`.
const MAX_DIGITS: usize = 28;
/// The most decimal places of a number.
const MAX_PLACES: u32 = 10;

/// An exact decimal: `units` divided by ten to the power of `places`. Trailing zeros are kept, so
/// `1.50` stays `1.50`; comparisons look at the value only.
#[derive(Clone, Copy, Debug)]
pub struct Number {
    units: i128,
    places: u32,
}

impl Number {
    /// Zero without decimal places.
    pub const ZERO: Number = Number::whole(0);
    /// One without decimal places.
    pub const ONE: Number = Number::whole(1);

    /// A whole number.
    pub const fn whole(value: i64) -> Number {
        Number {
            units: value as i128,
            places: 0,
        }
    }

    /// Reads text with `.` as the decimal separator and no grouping, such as `-12.50`.
    ///
    /// ```
    /// # use rune_kit_extended::model::form::Number;
    /// let price = Number::parse("12.50").ok_or("no number")?;
    /// assert_eq!(price.to_string(), "12.50");
    /// # Ok::<(), &str>(())
    /// ```
    pub fn parse(text: &str) -> Option<Number> {
        let format = NumberFormat {
            decimal: '.',
            group: None,
        };
        read_plain(text, &format).ok()
    }

    /// How many decimal places it was written with.
    pub fn places(self) -> u32 {
        self.places
    }

    /// The units at a number of places that is not below its own; cannot overflow within the
    /// limits of digits and places.
    fn at(self, places: u32) -> i128 {
        self.units * 10_i128.pow(places - self.places)
    }

    /// The sum, or `None` if it has more than the allowed digits.
    fn add(self, other: Number) -> Option<Number> {
        let places = self.places.max(other.places);
        let units = self.at(places).checked_add(other.at(places))?;
        let fits = units.unsigned_abs() < 10_u128.pow(MAX_DIGITS as u32);
        fits.then_some(Number { units, places })
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Number) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Number {}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Number) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Number) -> Ordering {
        let places = self.places.max(other.places);
        self.at(places).cmp(&other.at(places))
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let format = NumberFormat {
            decimal: '.',
            group: None,
        };
        f.write_str(&format_number(*self, &format))
    }
}

/// The separators of a locale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberFormat {
    /// Between the whole part and the decimal places.
    pub decimal: char,
    /// Between groups of three digits of the whole part.
    pub group: Option<char>,
}

impl Default for NumberFormat {
    fn default() -> NumberFormat {
        NumberFormat {
            decimal: '.',
            group: Some(','),
        }
    }
}

impl NumberFormat {
    /// Whether `c` separates groups. Any space counts where the locale groups by a space, and both
    /// apostrophes where it groups by one, because a keyboard gives the plain one.
    fn groups(&self, c: char) -> bool {
        let apostrophe = |c| c == '\'' || c == '\u{2019}';
        self.group.is_some_and(|group| {
            c != self.decimal
                && (c == group
                    || (group.is_whitespace() && c.is_whitespace())
                    || (apostrophe(group) && apostrophe(c)))
        })
    }
}

/// What a number input allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberRules {
    /// The least value.
    pub min: Option<Number>,
    /// The greatest value.
    pub max: Option<Number>,
    /// What an arrow key adds or subtracts.
    pub step: Number,
    /// The most decimal places.
    pub places: Option<u32>,
    /// Whether an empty field is an error.
    pub required: bool,
}

impl Default for NumberRules {
    fn default() -> NumberRules {
        NumberRules {
            min: None,
            max: None,
            step: Number::ONE,
            places: None,
            required: false,
        }
    }
}

/// Why text gives no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberError {
    /// The field is required and empty.
    Required,
    /// The separators of the locale do not explain the text.
    Invalid,
    /// More digits or decimal places than a number can have.
    TooLong,
    /// More decimal places than the rules allow; `0` means whole numbers only.
    TooPrecise(u32),
    /// Below the least value.
    BelowMin(Number),
    /// Above the greatest value.
    AboveMax(Number),
}

/// The number that `text` says, without the rules.
fn read_plain(text: &str, format: &NumberFormat) -> Result<Number, NumberError> {
    let text = text.trim();
    let (negative, rest) = match text.strip_prefix(['-', '\u{2212}']) {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, fraction) = match rest.split_once(format.decimal) {
        Some((whole, fraction)) => (whole, fraction),
        None => (rest, ""),
    };
    let mut digits = String::new();
    // The digits since the last group separator, and whether there was one.
    let (mut run, mut grouped) = (0_usize, false);
    for c in whole.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            run += 1;
        } else if format.groups(c) {
            let fits = if grouped {
                run == 3
            } else {
                (1..=3).contains(&run)
            };
            if !fits {
                return Err(NumberError::Invalid);
            }
            (run, grouped) = (0, true);
        } else {
            return Err(NumberError::Invalid);
        }
    }
    if (grouped && run != 3) || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return Err(NumberError::Invalid);
    }
    digits.push_str(fraction);
    if digits.is_empty() {
        return Err(NumberError::Invalid);
    }
    let digits = digits.trim_start_matches('0');
    if digits.len() > MAX_DIGITS || fraction.len() > MAX_PLACES as usize {
        return Err(NumberError::TooLong);
    }
    let units = digits
        .bytes()
        .fold(0_i128, |n, d| n * 10 + i128::from(d - b'0'));
    Ok(Number {
        units: if negative { -units } else { units },
        places: fraction.len() as u32,
    })
}

/// The value of `text` under the rules; `Ok(None)` for an empty field that may be empty.
///
/// ```
/// # use rune_kit_extended::model::form::{NumberFormat, NumberRules, read_number};
/// let german = NumberFormat { decimal: ',', group: Some('.') };
/// let rules = NumberRules::default();
/// let value = read_number("1.234,50", &german, &rules);
/// assert_eq!(value.ok().flatten().map(|n| n.to_string()), Some("1234.50".into()));
/// assert!(read_number("1.5", &german, &rules).is_err());
/// ```
pub fn read_number(
    text: &str,
    format: &NumberFormat,
    rules: &NumberRules,
) -> Result<Option<Number>, NumberError> {
    if text.trim().is_empty() {
        return if rules.required {
            Err(NumberError::Required)
        } else {
            Ok(None)
        };
    }
    let value = read_plain(text, format)?;
    if let Some(places) = rules.places.filter(|p| value.places > *p) {
        return Err(NumberError::TooPrecise(places));
    }
    if let Some(min) = rules.min.filter(|min| value < *min) {
        return Err(NumberError::BelowMin(min));
    }
    if let Some(max) = rules.max.filter(|max| value > *max) {
        return Err(NumberError::AboveMax(max));
    }
    Ok(Some(value))
}

/// The value after `by` steps from the text, held within the bounds (`ADV-014`). `None` if the
/// text is not a number, which a key must not replace, or if the result has too many digits.
pub fn step_number(
    text: &str,
    format: &NumberFormat,
    rules: &NumberRules,
    by: i32,
) -> Option<Number> {
    let next = if text.trim().is_empty() {
        Number::ZERO
    } else {
        let current = read_plain(text, format).ok()?;
        let units = rules.step.units.checked_mul(i128::from(by))?;
        current.add(Number {
            units,
            places: rules.step.places,
        })?
    };
    let next = rules.min.map_or(next, |min| next.max(min));
    Some(rules.max.map_or(next, |max| next.min(max)))
}

/// The number as the locale writes it, with groups of three.
pub fn format_number(value: Number, format: &NumberFormat) -> String {
    let places = value.places as usize;
    let digits = format!(
        "{:0>width$}",
        value.units.unsigned_abs(),
        width = places + 1
    );
    let (whole, fraction) = digits.split_at(digits.len() - places);
    let group = format.group.filter(|g| *g != format.decimal);
    let mut out = String::new();
    if value.units < 0 {
        out.push('-');
    }
    for (at, digit) in whole.chars().enumerate() {
        if at > 0
            && (whole.len() - at).is_multiple_of(3)
            && let Some(group) = group
        {
            out.push(group);
        }
        out.push(digit);
    }
    if places > 0 {
        out.push(format.decimal);
        out.push_str(fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: NumberFormat = NumberFormat {
        decimal: '.',
        group: Some(','),
    };
    const DE: NumberFormat = NumberFormat {
        decimal: ',',
        group: Some('.'),
    };

    fn read(text: &str, format: &NumberFormat) -> Result<Option<String>, NumberError> {
        let value = read_number(text, format, &NumberRules::default())?;
        Ok(value.map(|n| n.to_string()))
    }

    #[test]
    fn adv010_the_locale_decides_and_the_decimal_is_exact() {
        assert_eq!(read("1,234.50", &EN), Ok(Some("1234.50".into())));
        assert_eq!(read("1.234,50", &DE), Ok(Some("1234.50".into())));
        assert_eq!(read(" -0,10 ", &DE), Ok(Some("-0.10".into())));
        assert_eq!(read("\u{2212}3", &EN), Ok(Some("-3".into())));
        assert_eq!(read(".5", &EN), Ok(Some("0.5".into())));
        assert_eq!(read("5.", &EN), Ok(Some("5".into())));
        let french = NumberFormat {
            decimal: ',',
            group: Some('\u{202f}'),
        };
        assert_eq!(read("12 345,6", &french), Ok(Some("12345.6".into())));
        let swiss = NumberFormat {
            decimal: '.',
            group: Some('\u{2019}'),
        };
        assert_eq!(read("1'000", &swiss), Ok(Some("1000".into())));
        let long = "1234567890123456.0123456789";
        assert_eq!(read(long, &EN), Ok(Some(long.into())));
    }

    #[test]
    fn adv011_unclear_text_is_no_number() {
        for text in [
            "1,5", "1,23,456", "1234,567", ",123", "12,34", "1.2.3", "1.000,5", "abc", "1e3", "-",
            ".", "--1", "1 000", "１２", "NaN", "inf",
        ] {
            assert_eq!(read(text, &EN), Err(NumberError::Invalid), "{text}");
        }
        assert_eq!(read("1.5", &DE), Err(NumberError::Invalid));
    }

    #[test]
    fn adv012_too_many_digits_or_places_are_reported() {
        assert_eq!(read(&"9".repeat(29), &EN), Err(NumberError::TooLong));
        assert_eq!(read("0.12345678901", &EN), Err(NumberError::TooLong));
        let rules = NumberRules {
            places: Some(2),
            ..NumberRules::default()
        };
        assert_eq!(
            read_number("1.234", &EN, &rules),
            Err(NumberError::TooPrecise(2))
        );
    }

    #[test]
    fn adv013_bounds_and_required() {
        let rules = NumberRules {
            min: Some(Number::ONE),
            max: Number::parse("9.5"),
            required: true,
            ..NumberRules::default()
        };
        let read = |text| read_number(text, &EN, &rules);
        assert_eq!(read(""), Err(NumberError::Required));
        assert_eq!(read("0.9"), Err(NumberError::BelowMin(Number::ONE)));
        assert!(matches!(read("9.51"), Err(NumberError::AboveMax(_))));
        assert!(read("9.50").is_ok());
    }

    #[test]
    fn adv014_steps_are_exact_and_stay_within_the_bounds() {
        let rules = NumberRules {
            min: Some(Number::whole(-1)),
            max: Some(Number::ONE),
            step: Number::parse("0.1").unwrap_or(Number::ONE),
            ..NumberRules::default()
        };
        let step = |text, by| step_number(text, &EN, &rules, by).map(|n| n.to_string());
        assert_eq!(step("0.2", 1), Some("0.3".into()));
        assert_eq!(step("0.95", 1), Some("1".into()));
        assert_eq!(step("5", 1), Some("1".into()));
        assert_eq!(step("", -1), Some("0".into()));
        assert_eq!(step("0.05", -10), Some("-0.95".into()));
        assert_eq!(step("1,5", 1), None);
        let free = NumberRules::default();
        assert_eq!(step_number(&"9".repeat(28), &EN, &free, 1), None);
    }

    #[test]
    fn adv010_a_written_number_reads_back() {
        for text in ["0", "7", "-1234567.089", "1000", "0.50"] {
            let value = Number::parse(text).unwrap_or(Number::ZERO);
            assert_eq!(value.to_string(), text);
            let written = format_number(value, &DE);
            assert_eq!(read(&written, &DE), Ok(Some(text.into())), "{written}");
        }
    }
}
