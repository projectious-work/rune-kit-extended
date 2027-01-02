//! `special-inputs@v1`, the models (`SPI-004`, `SPI-020` to `SPI-023`, `SPI-030`, `SPI-031`,
//! `SPI-040`).

use rune_kit_extended::model::form::{Mask, MaskError, Signature};

fn mask(pattern: &str) -> Mask {
    Mask::new(pattern).expect("a mask")
}

/// A German account number: 20 digits behind the country.
pub const ACCOUNT: &str = "DE99 9999 9999 9999 9999 99";

/// `SPI-004`: separators come together with the sign behind them, and not before.
#[test]
fn spi004_separators_come_with_the_next_sign() {
    let account = mask(ACCOUNT);
    let cases = [
        ("", ""),
        ("89", "DE89"),
        ("893", "DE89 3"),
        ("8937", "DE89 37"),
        ("893704", "DE89 3704"),
        ("89370400440532013000", "DE89 3704 0044 0532 0130 00"),
        ("DE89 3704 0044 0532 0130 00", "DE89 3704 0044 0532 0130 00"),
        ("DE89370400440532013000", "DE89 3704 0044 0532 0130 00"),
    ];
    for (given, wanted) in cases {
        assert_eq!(account.apply(given), wanted, "{given}");
    }
    assert_eq!(account.typed("DE89 3704 0"), "8937040");
    assert_eq!(account.len(), 20);
    assert!(!account.is_empty() && account.is_numeric());
    assert!(!mask("A9").is_numeric());
}

/// `SPI-004`: complete is the full form, or what the host takes for it.
#[test]
fn spi004_a_text_is_complete_or_not() {
    let date = mask("99.99.9999");
    assert!(date.is_complete("24.12.2026"));
    assert!(!date.is_complete("24.12.202"));
    assert!(!date.is_complete(""));
    let short = mask("99.99.9999").complete_from(6);
    assert!(short.is_complete("24.12.26"));
    assert!(!short.is_complete("24.12.2"));
}

/// `SPI-020`: signs that do not fit are left out, and small letters become capitals.
#[test]
fn spi020_signs_that_do_not_fit_are_left_out() {
    let plate = mask("AA-99/*");
    assert_eq!(
        plate.apply("ab12x"),
        "AB-12/X".replace('X', &plate_end("x"))
    );
    // "1" is no letter, "c" and "-" are no digits.
    assert_eq!(plate.apply("a1b c-1 2"), "AB-12");
    assert_eq!(plate.apply("AB-12/7"), "AB-12/7");
    assert_eq!(plate.apply("AB-12/7999"), "AB-12/7", "no more places");
    assert_eq!(plate.apply("?!"), "");
}

/// What the mask makes of a letter where both kinds of signs fit. The contract does not say
/// whether it becomes a capital, so the test takes either.
fn plate_end(letter: &str) -> String {
    let got = mask("*").apply(letter);
    assert!(got.eq_ignore_ascii_case(letter), "{got}");
    got
}

/// `SPI-021`: fixed digits of a whole number are not taken twice.
#[test]
fn spi021_fixed_digits_are_not_taken_twice() {
    let phone = mask(r"+\4\9 999 9999");
    assert_eq!(phone.len(), 7);
    assert_eq!(phone.apply("+49 170 1234"), "+49 170 1234");
    assert_eq!(phone.apply("+491701234"), "+49 170 1234");
    assert_eq!(phone.apply("1701234"), "+49 170 1234");
    assert_eq!(phone.typed("+49 170 1234"), "1701234");
    // A backslash makes a letter of the pattern a sign of its own.
    assert_eq!(mask(r"\A-99").apply("12"), "A-12");
}

/// `SPI-023`: patterns that are refused, and the limit of 64 signs.
#[test]
fn spi023_wrong_patterns_are_refused() {
    let refused = |pattern: &str| Mask::new(pattern).err();
    assert_eq!(refused(""), Some(MaskError::NoPlace));
    assert_eq!(refused("---"), Some(MaskError::NoPlace));
    assert_eq!(refused(r"\9"), Some(MaskError::NoPlace));
    assert_eq!(refused("99\\"), Some(MaskError::LooseEscape));
    assert_eq!(rune_kit_extended::model::form::MASK_LIMIT, 64);
    assert_eq!(mask(&"9".repeat(64)).len(), 64);
    assert_eq!(refused(&"9".repeat(65)), Some(MaskError::TooLong));
}

/// `SPI-023`: of a very long text only the start is read.
#[test]
fn spi023_only_the_start_of_a_long_text_is_read() {
    let two = mask("99");
    let long = format!("{}12", "x".repeat(2_000_000));
    assert_eq!(two.apply(&long), "");
    let long = format!("12{}", "3".repeat(2_000_000));
    assert_eq!(two.apply(&long), "12");
}

fn lines(count: usize, points: usize) -> Vec<Vec<[f32; 2]>> {
    // A zigzag, in which no point can be left out.
    let point = |at: usize| {
        let side = if at.is_multiple_of(2) { 0.1 } else { 0.3 };
        let share = f32::from(u16::try_from(at % 1_000).unwrap()) / 1_000.0;
        [share, side]
    };
    vec![(0..points).map(point).collect(); count]
}

fn size(signature: &Signature) -> (usize, usize) {
    let all = signature.lines();
    (all.len(), all.iter().map(Vec::len).sum())
}

/// `SPI-031`: 200 lines and 10,000 points are kept; more is refused or cut, but never held.
#[test]
fn spi031_a_signature_has_limits() {
    let most = Signature::from_lines(lines(200, 50)).expect("the limit itself");
    assert_eq!(size(&most), (200, 10_000));
    for (count, points) in [(201, 2), (1, 10_001), (200, 51)] {
        // The contract does not say whether a stored signature beyond the limit is an error.
        if let Ok(kept) = Signature::from_lines(lines(count, points)) {
            let (lines, points) = size(&kept);
            assert!(lines <= 200 && points <= 10_000, "{lines} {points}");
        }
    }
}

/// `SPI-006`, `SPI-030`: the last line is taken back; the picture scales with the width.
#[test]
fn spi030_lines_are_shares_of_the_width() {
    let drawn = vec![vec![[0.0, 0.0], [0.5, 0.25]], vec![[0.1, 0.1], [0.2, 0.3]]];
    let mut signature = Signature::from_lines(drawn.clone()).unwrap();
    assert_eq!(signature.lines(), drawn);
    let path = signature.svg_path(200.0);
    // Half of 200 and a quarter of 200.
    assert!(
        path.starts_with('M') && path.contains("100") && path.contains("50"),
        "{path}"
    );
    signature.undo();
    assert_eq!(signature.lines(), &drawn[..1]);
    signature.undo();
    assert!(signature.is_empty());
}

/// `SPI-040`: debug output of a signature names no point.
#[test]
fn spi040_debug_output_has_no_lines() {
    let drawn = vec![vec![[0.123, 0.456], [0.789, 0.321]]];
    let signature = Signature::from_lines(drawn).unwrap();
    let out = format!("{signature:?}");
    for secret in ["123", "456", "789", "321"] {
        assert!(!out.contains(secret), "{out}");
    }
}
