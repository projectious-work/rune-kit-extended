//! Tests of the barcodes (`barcodes`).
//!
//! The expected codes were compared module by module with another encoder (python-qrcode 8) for all
//! 40 versions at every level, and read by another reader (ZXing-C++ 3) in all kinds. What is kept
//! of them here is a checksum.

use super::{BarcodeModules, CodeError, LinearKind, QrLevel, linear_code, qr_code};

fn checksum(code: &BarcodeModules) -> u64 {
    let places = (0..code.height()).flat_map(|y| (0..code.width()).map(move |x| (x, y)));
    places.fold(0xcbf2_9ce4_8422_2325, |sum, (x, y)| {
        (sum ^ u64::from(code.is_dark(x, y))).wrapping_mul(0x100_0000_01b3)
    })
}

/// `BAR-001`: QR codes of each mode, a small version with version bits and the largest.
#[test]
fn bar001_qr_codes_are_those_of_another_encoder() {
    let cases = [
        ("0123456", QrLevel::Low, 21, 0x189f_1845_0753_dc2b),
        (
            "HELLO WORLD 1$%",
            QrLevel::Medium,
            21,
            0x39bc_7ceb_95bf_d077,
        ),
        ("Grüße aus Köln €", QrLevel::High, 29, 0xd88a_af96_7304_1b31),
    ];
    for (text, level, width, sum) in cases {
        let code = qr_code(text, level).unwrap();
        assert_eq!((code.width(), code.height()), (width, width), "{text}");
        assert_eq!(checksum(&code), sum, "{text}");
        assert_eq!((code.text(), code.quiet_zone()), (text, 4));
    }
    let long = (0..2_304_usize).map(|i| char::from(b'a' + (i * 7 % 26) as u8));
    let code = qr_code(&long.collect::<String>(), QrLevel::Medium).unwrap();
    assert_eq!(
        (code.width(), checksum(&code)),
        (177, 0x57e2_8470_ebad_486b)
    );
}

/// `BAR-002`: the largest text of each mode fits, one letter more does not.
#[test]
fn bar002_the_limits_of_a_qr_code() {
    let widest = |text: String| qr_code(&text, QrLevel::Low).map(|c| c.width());
    for (letter, most) in [("7", 7_089), ("A", 4_296), ("a", 2_953)] {
        assert_eq!(widest(letter.repeat(most)), Ok(177), "{letter}");
        assert_eq!(widest(letter.repeat(most + 1)), Err(CodeError::TooLong));
    }
    assert_eq!(widest("é".repeat(5_000_000)), Err(CodeError::TooLong));
    assert_eq!(widest(String::new()), Err(CodeError::Empty));
}

/// `BAR-003`: codes of bars, with the check digit that is missing.
#[test]
fn bar003_codes_of_bars_are_those_of_another_encoder() {
    use LinearKind::{Code39, Code128, Ean8, Ean13, UpcA};
    let cases = [
        (
            Code128,
            "Hello World 1234 x 56789012",
            None,
            299,
            0xd9c1_6721_c684_3d79,
        ),
        (Code39, "ABC-123 $/+%.", None, 239, 0x78df_7746_c5b1_7f70),
        (
            Ean13,
            "412345678903",
            Some("4123456789032"),
            95,
            0xc0eb_afdf_b0d3_d9e4,
        ),
        (Ean8, "9123456", Some("91234568"), 67, 0xf32e_5770_f7cf_eee3),
        (
            UpcA,
            "01234567890",
            Some("012345678905"),
            95,
            0x1c4b_1a40_684b_23d9,
        ),
    ];
    for (kind, text, shown, width, sum) in cases {
        let code = linear_code(kind, text).unwrap();
        assert_eq!(code.text(), shown.unwrap_or(text));
        assert_eq!((code.width(), code.height()), (width, 1), "{text}");
        assert_eq!(checksum(&code), sum, "{text}");
        let again = linear_code(kind, code.text()).unwrap();
        assert_eq!(again, code, "the check digit may be given");
    }
}

/// `BAR-004`: what a kind cannot hold is refused with the place of the letter.
#[test]
fn bar004_refused_texts() {
    let refused = |kind, text: &str| linear_code(kind, text).unwrap_err();
    let letter = |index| CodeError::Letter { index };
    assert_eq!(refused(LinearKind::Code128, "aé"), letter(1));
    assert_eq!(refused(LinearKind::Code128, "a\n"), letter(1));
    assert_eq!(refused(LinearKind::Code39, "Ab"), letter(1));
    assert_eq!(refused(LinearKind::Code39, "A*"), letter(1));
    assert_eq!(refused(LinearKind::Ean13, "40063813339x"), letter(11));
    let digits = CodeError::Digits { digits: 13 };
    assert_eq!(refused(LinearKind::Ean13, "4006"), digits);
    let check = refused(LinearKind::Ean13, "4006381333932");
    assert_eq!(check, CodeError::CheckDigit);
    assert_eq!(refused(LinearKind::Code39, ""), CodeError::Empty);
    let long = "A".repeat(81);
    assert_eq!(refused(LinearKind::Code128, &long), CodeError::TooLong);
}

/// `BAR-005`: the rectangles cover the dark modules and nothing else, each once.
#[test]
fn bar005_rectangles_cover_the_dark_modules() {
    let code = qr_code("https://example.com/a/long/address", QrLevel::Quartile).unwrap();
    let mut covered = vec![0; code.width() * code.height()];
    let rects = code.rects();
    for [x, y, w, h] in &rects {
        for row in *y..y + h {
            for column in *x..x + w {
                covered[row * code.width() + column] += 1;
            }
        }
    }
    let places = covered.iter().enumerate();
    for (at, count) in places {
        let dark = code.is_dark(at % code.width(), at / code.width());
        assert_eq!(*count, i32::from(dark), "{at}");
    }
    let dark = covered.iter().filter(|count| **count > 0).count();
    assert!(rects.len() * 2 < dark, "{} for {dark}", rects.len());
    assert!(!code.is_dark(code.width(), 0) && !code.is_dark(0, code.height()));
    assert!(!format!("{code:?}").contains("example"));
}
