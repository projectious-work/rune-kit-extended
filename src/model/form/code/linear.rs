//! The codes of bars: Code 128, Code 39 and the article numbers EAN-13, EAN-8 and UPC-A.

use super::{BarcodeModules, CodeError};

/// The most letters of a code of bars. A longer one no scanner reads in one pass.
const LETTER_LIMIT: usize = 80;

/// A kind of code of bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LinearKind {
    /// Code 128: any printable ASCII text, pairs of digits in half the width.
    Code128,
    /// Code 39: digits, capital letters, space and `-.$/+%`.
    Code39,
    /// EAN-13: 12 digits, or 13 with the check digit.
    Ean13,
    /// EAN-8: 7 digits, or 8 with the check digit.
    Ean8,
    /// UPC-A: 11 digits, or 12 with the check digit.
    UpcA,
}

/// Makes a code of bars from a text.
///
/// ```
/// # use rune_kit_extended::model::form::{LinearKind, linear_code};
/// let code = linear_code(LinearKind::Ean13, "400638133393")?;
/// assert_eq!(code.text(), "4006381333931");
/// assert_eq!(code.width(), 95);
/// # Ok::<(), rune_kit_extended::model::form::CodeError>(())
/// ```
///
/// # Errors
///
/// A [`CodeError`] if the text is empty, too long, holds a letter that the kind does not know, or
/// is no article number.
pub fn linear_code(kind: LinearKind, text: &str) -> Result<BarcodeModules, CodeError> {
    if text.is_empty() {
        return Err(CodeError::Empty);
    }
    if text.len() > LETTER_LIMIT {
        return Err(CodeError::TooLong);
    }
    let mut bars = Bars(Vec::new());
    let mut quiet = 10;
    let mut shown = text.to_owned();
    match kind {
        LinearKind::Code128 => code128(&mut bars, text)?,
        LinearKind::Code39 => code39(&mut bars, text)?,
        LinearKind::Ean13 | LinearKind::UpcA => {
            // An American article number is a European one that begins with 0.
            let american = kind == LinearKind::UpcA;
            let digits = article_number(text, if american { 12 } else { 13 })?;
            shown = written(&digits);
            let mut whole = vec![0; usize::from(american)];
            whole.extend(digits);
            ean13(&mut bars, &whole);
            quiet = 11;
        }
        LinearKind::Ean8 => {
            let digits = article_number(text, 8)?;
            shown = written(&digits);
            ean8(&mut bars, &digits);
        }
    }
    Ok(BarcodeModules {
        width: bars.0.len(),
        height: 1,
        quiet,
        dark: bars.0,
        text: shown,
    })
}

/// The modules from the start.
struct Bars(Vec<bool>);

impl Bars {
    /// Adds bars and gaps of these widths, a bar first.
    fn widths(&mut self, widths: impl IntoIterator<Item = usize>) {
        for (at, width) in widths.into_iter().enumerate() {
            self.0.extend(std::iter::repeat_n(at % 2 == 0, width));
        }
    }

    /// Adds the lowest `count` bits, the highest of them first.
    fn bits(&mut self, bits: u32, count: u32) {
        self.0
            .extend((0..count).rev().map(|at| bits >> at & 1 == 1));
    }
}

/// The widths of the bars and gaps of each sign of Code 128; the last one is the stop.
const SIGNS_128: [u32; 107] = [
    212222, 222122, 222221, 121223, 121322, 131222, 122213, 122312, 132212, 221213, 221312, 231212,
    112232, 122132, 122231, 113222, 123122, 123221, 223211, 221132, 221231, 213212, 223112, 312131,
    311222, 321122, 321221, 312212, 322112, 322211, 212123, 212321, 232121, 111323, 131123, 131321,
    112313, 132113, 132311, 211313, 231113, 231311, 112133, 112331, 132131, 113123, 113321, 133121,
    313121, 211331, 231131, 213113, 213311, 213131, 311123, 311321, 331121, 312113, 312311, 332111,
    314111, 221411, 431111, 111224, 111422, 121124, 121421, 141122, 141221, 112214, 112412, 122114,
    122411, 142112, 142211, 241211, 221114, 413111, 241112, 134111, 111242, 121142, 121241, 114212,
    124112, 124211, 411212, 421112, 421211, 212141, 214121, 412121, 111143, 111341, 131141, 114113,
    114311, 411113, 411311, 113141, 114131, 311141, 411131, 211412, 211214, 211232, 2331112,
];
const TO_PAIRS: usize = 99;
const TO_LETTERS: usize = 100;
const START_LETTERS: usize = 104;
const START_PAIRS: usize = 105;
const STOP: usize = 106;

fn digits_of(number: u32) -> impl Iterator<Item = usize> {
    let text = number.to_string();
    text.into_bytes().into_iter().map(|b| usize::from(b - b'0'))
}

fn code128(bars: &mut Bars, text: &str) -> Result<(), CodeError> {
    if let Some(index) = text.chars().position(|c| !matches!(c, ' '..='~')) {
        return Err(CodeError::Letter { index });
    }
    let bytes = text.as_bytes();
    let run = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let mut signs = Vec::new();
    let mut at = 0;
    // Pairs of digits pay off from four at the start or the end, and from six in the middle.
    let mut pairs = run(0) >= 4 || (bytes.len() == 2 && run(0) == 2);
    signs.push(if pairs { START_PAIRS } else { START_LETTERS });
    while at < bytes.len() {
        let digits = run(at);
        if pairs && digits >= 2 {
            signs.push(usize::from(bytes[at] - b'0') * 10 + usize::from(bytes[at + 1] - b'0'));
            at += 2;
            continue;
        }
        if pairs {
            signs.push(TO_LETTERS);
            pairs = false;
        } else if digits % 2 == 0 && (digits >= 6 || digits >= 4 && at + digits == bytes.len()) {
            signs.push(TO_PAIRS);
            pairs = true;
            continue;
        }
        signs.push(usize::from(bytes[at] - b' '));
        at += 1;
    }
    let sum = signs.iter().enumerate();
    let sum: usize = sum.map(|(place, sign)| place.max(1) * sign).sum();
    signs.push(sum % 103);
    signs.push(STOP);
    for sign in signs {
        bars.widths(digits_of(SIGNS_128[sign]));
    }
    Ok(())
}

const LETTERS_39: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%*";
/// Which of the nine bars and gaps of each letter of Code 39 are wide.
const WIDE_39: [u32; 44] = [
    0x034, 0x121, 0x061, 0x160, 0x031, 0x130, 0x070, 0x025, 0x124, 0x064, 0x109, 0x049, 0x148,
    0x019, 0x118, 0x058, 0x00D, 0x10C, 0x04C, 0x01C, 0x103, 0x043, 0x142, 0x013, 0x112, 0x052,
    0x007, 0x106, 0x046, 0x016, 0x181, 0x0C1, 0x1C0, 0x091, 0x190, 0x0D0, 0x085, 0x184, 0x0C4,
    0x0A8, 0x0A2, 0x08A, 0x02A, 0x094,
];

fn code39(bars: &mut Bars, text: &str) -> Result<(), CodeError> {
    let known = |c: char| LETTERS_39.find(c).filter(|_| c != '*');
    let mut letters = vec![WIDE_39.len() - 1];
    for (index, letter) in text.chars().enumerate() {
        letters.push(known(letter).ok_or(CodeError::Letter { index })?);
    }
    letters.push(WIDE_39.len() - 1);
    for (place, letter) in letters.into_iter().enumerate() {
        if place > 0 {
            bars.0.push(false);
        }
        let wide = |at: u32| if WIDE_39[letter] >> at & 1 == 1 { 3 } else { 1 };
        bars.widths((0..9).rev().map(wide));
    }
    Ok(())
}

/// The digits of an article number with its check digit, which is added if it is missing.
fn article_number(text: &str, digits: usize) -> Result<Vec<u32>, CodeError> {
    let mut number = Vec::with_capacity(digits);
    for (index, letter) in text.chars().enumerate() {
        number.push(letter.to_digit(10).ok_or(CodeError::Letter { index })?);
    }
    let given = match number.len() {
        n if n == digits => number.pop(),
        n if n + 1 == digits => None,
        _ => return Err(CodeError::Digits { digits }),
    };
    let sum = number.iter().rev().enumerate();
    let sum: u32 = sum
        .map(|(at, d)| if at % 2 == 0 { d * 3 } else { *d })
        .sum();
    let check = (10 - sum % 10) % 10;
    if given.is_some_and(|given| given != check) {
        return Err(CodeError::CheckDigit);
    }
    number.push(check);
    Ok(number)
}

fn written(digits: &[u32]) -> String {
    digits
        .iter()
        .filter_map(|d| char::from_digit(*d, 10))
        .collect()
}

/// The seven modules of each digit on the left with an odd count of dark ones.
const ODD: [u32; 10] = [
    0b000_1101, 0b001_1001, 0b001_0011, 0b011_1101, 0b010_0011, 0b011_0001, 0b010_1111, 0b011_1011,
    0b011_0111, 0b000_1011,
];
/// Which of the six digits on the left have an even count, by the first digit of the number.
const EVEN_PLACES: [u32; 10] = [
    0b00_0000, 0b00_1011, 0b00_1101, 0b00_1110, 0b01_0011, 0b01_1001, 0b01_1100, 0b01_0101,
    0b01_0110, 0b01_1010,
];
const GUARD: (u32, u32) = (0b101, 3);
const MIDDLE: (u32, u32) = (0b0_1010, 5);

fn right(digit: u32) -> u32 {
    !ODD[digit as usize] & 0b111_1111
}

/// The digit on the left with an even count of dark modules: the one on the right, reversed.
fn even(digit: u32) -> u32 {
    let bits = right(digit);
    (0..7).fold(0, |out, at| out << 1 | bits >> at & 1)
}

fn ean13(bars: &mut Bars, digits: &[u32]) {
    let places = EVEN_PLACES[digits[0] as usize];
    bars.bits(GUARD.0, GUARD.1);
    for (at, digit) in digits[1..7].iter().enumerate() {
        let is_even = places >> (5 - at) & 1 == 1;
        bars.bits(
            if is_even {
                even(*digit)
            } else {
                ODD[*digit as usize]
            },
            7,
        );
    }
    bars.bits(MIDDLE.0, MIDDLE.1);
    for digit in &digits[7..] {
        bars.bits(right(*digit), 7);
    }
    bars.bits(GUARD.0, GUARD.1);
}

fn ean8(bars: &mut Bars, digits: &[u32]) {
    bars.bits(GUARD.0, GUARD.1);
    for digit in &digits[..4] {
        bars.bits(ODD[*digit as usize], 7);
    }
    bars.bits(MIDDLE.0, MIDDLE.1);
    for digit in &digits[4..] {
        bars.bits(right(*digit), 7);
    }
    bars.bits(GUARD.0, GUARD.1);
}
