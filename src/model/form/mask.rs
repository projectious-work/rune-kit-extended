//! Input masks: a pattern that puts separators into what the user types (`special-inputs`).

use thiserror::Error;

/// The most places of a mask.
pub const MASK_LIMIT: usize = 64;

/// Why a pattern is no mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MaskError {
    /// There is no place to type in.
    #[error("the pattern has no place for a letter or digit")]
    NoPlace,
    /// The pattern has more than [`MASK_LIMIT`] places.
    #[error("the pattern is too long")]
    TooLong,
    /// The pattern ends with `\`.
    #[error("nothing follows the last backslash")]
    LooseEscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Digit,
    Letter,
    Capital,
    Any,
    Fixed(char),
}

impl Place {
    /// What stands here whatever is typed.
    fn fixed(self) -> Option<char> {
        match self {
            Place::Fixed(letter) => Some(letter),
            _ => None,
        }
    }

    /// The letter as it stands here, or nothing if it does not fit.
    fn take(self, letter: char) -> Option<char> {
        let fits = match self {
            Place::Digit => letter.is_ascii_digit(),
            Place::Letter | Place::Capital => letter.is_alphabetic(),
            Place::Any => letter.is_alphanumeric(),
            Place::Fixed(_) => false,
        };
        let capital = self == Place::Capital;
        let mut upper = letter.to_uppercase();
        let one = upper.next().filter(|_| capital && upper.next().is_none());
        fits.then(|| one.unwrap_or(letter))
    }
}

/// A pattern such as `99.99.9999` or `AA99 9999 9999`.
///
/// `9` is a digit, `a` a letter, `A` a letter that becomes a capital, `*` a letter or digit.
/// Everything else stands for itself, and so does what follows a `\`.
///
/// Fixed digits need a sign beside them, such as the `+` and the space of `+4\9 999 999`. Without one
/// nothing tells them from the same digits that the user types.
///
/// ```
/// # use rune_kit_extended::model::form::Mask;
/// let time = Mask::new("99:99")?;
/// assert_eq!(time.apply("1230"), "12:30");
/// assert_eq!(time.typed("12:30"), "1230");
/// assert!(time.is_complete("12:30") && !time.is_complete("12:3"));
/// # Ok::<(), rune_kit_extended::model::form::MaskError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mask {
    places: Vec<Place>,
    /// How many letters and digits are enough.
    least: usize,
}

impl Mask {
    /// A mask of this pattern, complete when every place is filled.
    ///
    /// # Errors
    ///
    /// A [`MaskError`] if the pattern has no place to type in, too many places or ends with `\`.
    pub fn new(pattern: &str) -> Result<Mask, MaskError> {
        let mut places = Vec::new();
        let mut letters = pattern.chars();
        while let Some(letter) = letters.next() {
            if places.len() == MASK_LIMIT {
                return Err(MaskError::TooLong);
            }
            places.push(match letter {
                '9' => Place::Digit,
                'a' => Place::Letter,
                'A' => Place::Capital,
                '*' => Place::Any,
                '\\' => Place::Fixed(letters.next().ok_or(MaskError::LooseEscape)?),
                other => Place::Fixed(other),
            });
        }
        let open = places.iter().filter(|p| !matches!(p, Place::Fixed(_)));
        let least = open.count();
        if least == 0 {
            return Err(MaskError::NoPlace);
        }
        Ok(Mask { places, least })
    }

    /// Makes the value complete from this many letters and digits on, as an account number needs
    /// it whose length depends on the country.
    pub fn complete_from(mut self, least: usize) -> Mask {
        self.least = least.clamp(1, self.least);
        self
    }

    /// How many letters and digits the mask takes.
    pub fn len(&self) -> usize {
        let open = self.places.iter().filter(|p| !matches!(p, Place::Fixed(_)));
        open.count()
    }

    /// Whether the mask takes nothing, which no mask does.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether only digits can be typed, so that a phone may show its digits.
    pub fn is_numeric(&self) -> bool {
        let numeric = |place: &Place| matches!(place, Place::Digit | Place::Fixed(_));
        self.places.iter().all(numeric)
    }

    /// The text with the separators of the mask. What fits nowhere is left out. A separator comes
    /// with the letter after it, so that deleting never stops at one.
    pub fn apply(&self, text: &str) -> String {
        self.fill(text).0
    }

    /// The letters and digits of a text without the separators.
    pub fn typed(&self, text: &str) -> String {
        self.fill(text).1
    }

    /// Whether the text has all that the mask needs.
    pub fn is_complete(&self, text: &str) -> bool {
        self.typed(text).chars().count() >= self.least
    }

    /// The text with its separators, and the place in it that belongs to the byte `cursor` of
    /// the raw one.
    pub(crate) fn with_cursor(&self, text: &str, cursor: usize) -> (String, usize) {
        let before = text.get(..cursor).unwrap_or(text);
        let before = self.apply(before).len();
        let whole = self.apply(text);
        (whole, before)
    }

    /// The masked text and what was typed.
    fn fill(&self, text: &str) -> (String, String) {
        let (mut shown, mut typed) = (String::new(), String::new());
        let mut letters: Vec<char> = text.chars().take(MASK_LIMIT * 8).collect();
        let mut at = 0;
        let mut places = self.places.as_slice();
        while !places.is_empty() {
            let fixed: Vec<char> = places.iter().map_while(|p| p.fixed()).collect();
            places = &places[fixed.len()..];
            if at == 0 {
                bring_forward(&fixed, &mut letters);
            }
            at += fixed_at(&fixed, &letters[at..]);
            let Some((place, rest)) = places.split_first() else {
                break;
            };
            places = rest;
            let fitting = letters[at..].iter().enumerate();
            let mut fitting = fitting.filter_map(|(n, letter)| Some((n, place.take(*letter)?)));
            let Some((skipped, letter)) = fitting.next() else {
                break;
            };
            at += skipped + 1;
            shown.extend(&fixed);
            shown.push(letter);
            typed.push(letter);
        }
        (shown, typed)
    }
}

/// Puts the fixed start of a mask back to the start, where the user typed something before it.
fn bring_forward(fixed: &[char], letters: &mut [char]) {
    // Without a sign in front it cannot be told from what was typed.
    if fixed.first().is_none_or(|first| first.is_alphanumeric()) {
        return;
    }
    let found = letters.windows(fixed.len()).position(|part| part == fixed);
    if let Some(found) = found {
        letters[..found + fixed.len()].rotate_right(fixed.len());
    }
}

/// How many of these letters are the fixed part of the mask that stands here. A fixed digit is not
/// taken for a typed one: it counts only with the sign before it, or else as the whole part.
fn fixed_at(fixed: &[char], letters: &[char]) -> usize {
    let digits = fixed.iter().any(|c| c.is_alphanumeric());
    let sign = fixed.first().filter(|first| !first.is_alphanumeric());
    if digits && (sign.is_none() || sign != letters.first()) {
        return if letters.starts_with(fixed) {
            fixed.len()
        } else {
            0
        };
    }
    let mut at = 0;
    for letter in fixed {
        // A pasted separator is not a letter for the next place.
        at += usize::from(letters.get(at) == Some(letter));
    }
    at
}

#[cfg(test)]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{MASK_LIMIT, Mask, MaskError};

    fn mask(pattern: &str) -> Mask {
        Mask::new(pattern).unwrap()
    }

    /// `SPI-020`: separators come with the next letter, and what does not fit is left out.
    #[test]
    fn spi020_a_mask_puts_separators_in() {
        let iban = mask("AA99 9999 9999 9999 9999 99");
        let whole = "DE89 3704 0044 0532 0130 00";
        assert_eq!(iban.apply("de89370400440532013000"), whole);
        assert_eq!(iban.apply("DE89-3704-0044 0532 0130 00 11"), whole);
        assert_eq!(iban.typed(whole), "DE89370400440532013000");
        assert_eq!(iban.apply("de89"), "DE89");
        assert_eq!(iban.apply("de893"), "DE89 3");
        assert!(iban.is_complete(whole) && !iban.is_complete("DE89 3704"));
        assert!(iban.clone().complete_from(8).is_complete("DE89 3704"));
        assert_eq!((iban.len(), iban.is_numeric()), (22, false));
        assert_eq!(mask("(999) 99-99").apply("1234567"), "(123) 45-67");
        assert_eq!(mask("a-*").apply("9x9"), "x-9");
        assert_eq!(mask("A").apply("ß"), "ß", "it has no single capital");
        assert_eq!(mask("99").apply("٣1"), "1", "only the digits 0 to 9");
    }

    /// `SPI-021`: a fixed digit is not taken for a typed one twice.
    #[test]
    fn spi021_fixed_letters_of_a_paste() {
        let phone = mask("+4\\9 999 999");
        assert_eq!(phone.apply("+49 123 456"), "+49 123 456");
        assert!(phone.is_numeric());
        for text in ["", "+", "x"] {
            assert_eq!(phone.apply(text), "");
        }
        let again = phone.apply(&phone.apply("+49123456"));
        assert_eq!(again, "+49 123 456", "a masked text stays");
    }

    /// `SPI-021`: digits that are like the fixed ones are not lost.
    #[test]
    fn spi021_typed_letters_like_the_fixed_ones() {
        // As a field does it: each key joins the text that is there.
        let keys = |mask: &Mask, typed: &str| {
            let step = |text: String, key| mask.apply(&format!("{text}{key}"));
            typed.chars().fold(String::new(), step)
        };
        let phone = mask("+4\\9 999 999");
        assert_eq!(keys(&phone, "471234"), "+49 471 234");
        let after = mask("4\\9 999 999");
        let middle = mask("99 (4) 99");
        for typed in ["471234", "941234", "491234", "449999", "4", "49", "494"] {
            for mask in [&phone, &after, &middle] {
                let wanted: String = typed.chars().take(mask.len()).collect();
                let shown = mask.apply(typed);
                assert_eq!(mask.typed(&shown), wanted, "{shown}");
                assert_eq!(mask.apply(&shown), shown, "a masked text stays");
                assert_eq!(keys(mask, typed), shown);
                assert_eq!(mask.apply(&mask.typed(&shown)), shown, "from the host");
            }
        }
        assert_eq!(phone.apply("+49471234"), "+49 471 234", "without the space");
        assert_eq!(phone.apply("5+49 123"), "+49 512 3", "typed at the start");
        assert_eq!(
            phone.apply("+4 123"),
            "+49 123",
            "a fixed digit was deleted"
        );
        assert_eq!(middle.apply("12 (4) 34"), "12 (4) 34");
    }

    /// `SPI-022`: the cursor keeps its place among the letters.
    #[test]
    fn spi022_the_cursor() {
        let date = mask("99.99.9999");
        assert_eq!(date.with_cursor("123", 3), ("12.3".into(), 4));
        // A digit was put in after the first one.
        assert_eq!(date.with_cursor("192.3", 2), ("19.23".into(), 2));
        assert_eq!(date.with_cursor("12.3x", 5), ("12.3".into(), 4));
        assert_eq!(date.with_cursor("ä", 1), (String::new(), 0));
    }

    /// `SPI-023`: patterns that are no mask, and a huge text.
    #[test]
    fn spi023_refused_patterns() {
        assert_eq!(Mask::new(""), Err(MaskError::NoPlace));
        assert_eq!(Mask::new("--"), Err(MaskError::NoPlace));
        assert_eq!(Mask::new("9\\"), Err(MaskError::LooseEscape));
        let long = "9".repeat(MASK_LIMIT + 1);
        assert_eq!(Mask::new(&long), Err(MaskError::TooLong));
        assert_eq!(mask("99").apply(&"x".repeat(5_000_000)), "");
    }
}
