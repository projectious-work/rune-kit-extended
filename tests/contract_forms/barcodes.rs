//! `barcodes@v1` (`BAR-001` to `BAR-005`, `BAR-010` to `BAR-013`). The codes are read by the
//! reader of `code_reader.rs`, which follows the standards and not the library.

use rune_kit_extended::model::form::{
    BarcodeModules, CodeError, LinearKind, QrLevel, linear_code, qr_code,
};
use rune_kit_extended::rune::{Cx, El, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::Barcode;
use rune_kit_extended::view::tokens::CodeTokens;

use crate::code_reader::{
    Modules, mask_is_preferred, read_39, read_128, read_qr, readings, smallest,
};
use crate::common::{Picture, bounds, count_of, light, of_role, page, window};

const LEVELS: [QrLevel; 4] = [
    QrLevel::Low,
    QrLevel::Medium,
    QrLevel::Quartile,
    QrLevel::High,
];

fn modules(code: &BarcodeModules) -> Modules {
    (0..code.height())
        .map(|y| (0..code.width()).map(|x| code.is_dark(x, y)).collect())
        .collect()
}

/// `BAR-001`: each text is read again, at the asked level and in the smallest version.
#[test]
fn bar001_codes_are_read_in_the_smallest_version() {
    let texts = [
        ("0123456789", 1),
        ("7", 1),
        ("HELLO WORLD", 2),
        ("A1:/$%*+-. Z", 2),
        ("https://example.org/ticket/4711", 4),
        ("Grüße aus Köln", 4),
        ("Ω", 4),
    ];
    for (text, mode) in texts {
        for (at, level) in LEVELS.into_iter().enumerate() {
            let code = qr_code(text, level).expect("a code");
            let read = read_qr(&modules(&code)).unwrap_or_else(|e| panic!("{text}: {e}"));
            assert_eq!((read.text.as_str(), read.mode), (text, mode));
            assert_eq!(read.level, at, "{text}");
            assert_eq!(Some(read.version), smallest(text, at), "{text}");
            assert_eq!(code.width(), 17 + 4 * read.version);
            assert_eq!(code.height(), code.width());
            // ISO/IEC 18004: four light modules around the symbol.
            assert_eq!(code.quiet_zone(), 4);
            assert_eq!(code.text(), text);
        }
    }
}

/// `BAR-001`: every version from 1 to 40, each with as many bytes as just fit it.
#[test]
fn bar001_all_versions_are_read() {
    let mut count = 0;
    for version in 1..=40 {
        // The levels take turns, so that each has ten versions.
        let level = version % 4;
        while smallest(&"x".repeat(count + 1), level).is_some_and(|v| v <= version) {
            count += 1;
        }
        while smallest(&"x".repeat(count), level) > Some(version) {
            count -= 1;
        }
        let text = "x".repeat(count);
        let code = qr_code(&text, LEVELS[level]).expect("a code");
        let read = read_qr(&modules(&code)).unwrap_or_else(|e| panic!("{version}: {e}"));
        assert_eq!((read.version, read.level), (version, level));
        assert_eq!(read.text, text);
    }
}

/// `BAR-001`: the mask has the smallest penalty. The standard leaves details of the penalty open,
/// so one reading of them has to fit all of these texts.
#[test]
fn bar001_the_mask_is_the_preferred_one() {
    let long = "lorem ipsum ".repeat(40);
    let texts = [
        ("01234567", QrLevel::Medium),
        ("HELLO WORLD", QrLevel::Quartile),
        ("0123456789012345", QrLevel::High),
        ("AC-42", QrLevel::High),
        ("RUNE KIT 2027", QrLevel::Low),
        ("hello", QrLevel::Low),
        ("Hello, world!", QrLevel::High),
        ("https://example.org/ticket/4711", QrLevel::Medium),
        (long.as_str(), QrLevel::Quartile),
    ];
    let codes = texts.map(|(text, level)| {
        let code = modules(&qr_code(text, level).expect("a code"));
        let read = read_qr(&code).expect("a readable code");
        (code, read)
    });
    let fits = readings().into_iter().any(|how| {
        codes
            .iter()
            .all(|(code, read)| mask_is_preferred(code, read, how))
    });
    let masks: Vec<_> = codes.iter().map(|(_, read)| read.mask).collect();
    assert!(fits, "{masks:?}");
}

/// `BAR-002`: the sizes of version 40 of ISO/IEC 18004, table 7, and one sign more.
#[test]
fn bar002_what_does_not_fit_version_40_is_refused() {
    let most = [
        (QrLevel::Low, "1", 7_089),
        (QrLevel::Low, "A", 4_296),
        (QrLevel::Low, "a", 2_953),
        (QrLevel::Medium, "a", 2_331),
        (QrLevel::Quartile, "a", 1_663),
        (QrLevel::High, "a", 1_273),
        (QrLevel::High, "1", 3_057),
    ];
    for (level, sign, count) in most {
        let code = qr_code(&sign.repeat(count), level).expect("it fits");
        assert_eq!(code.width(), 177);
        let over = qr_code(&sign.repeat(count + 1), level);
        assert_eq!(over.err(), Some(CodeError::TooLong), "{sign} {count}");
    }
}

fn line(kind: LinearKind, text: &str) -> Vec<bool> {
    let code = linear_code(kind, text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(code.height(), 1);
    modules(&code).remove(0)
}

fn shown(line: &[bool]) -> String {
    line.iter().map(|d| if *d { '1' } else { '0' }).collect()
}

/// `BAR-003`, journey 2: article numbers after ISO/IEC 15420, with and without their check digit.
///
/// `400638133393`: 4 + 3 * 0 + 0 + 3 * 6 + 3 + 3 * 8 + 1 + 3 * 3 + 3 + 3 * 3 + 9 + 3 * 3 = 89, so
/// 1 is missing to 90. `9638507`: 3 * (9 + 3 + 5 + 7) + 6 + 8 + 0 = 86, so 4. `03600029145`:
/// 3 * (0 + 6 + 0 + 2 + 1 + 5) + 3 + 0 + 0 + 9 + 4 = 58, so 2.
#[test]
fn bar003_journey2_article_numbers() {
    let cases = [
        (
            LinearKind::Ean13,
            "400638133393",
            "4006381333931",
            "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101",
            11,
        ),
        (
            LinearKind::Ean8,
            "9638507",
            "96385074",
            "1010001011010111101111010110111010101001110111001010001001011100101",
            7,
        ),
        (
            LinearKind::UpcA,
            "03600029145",
            "036000291452",
            "10100011010111101010111100011010001101000110101010110110011101001100110101110010011101101100101",
            9,
        ),
    ];
    for (kind, short, whole, bars, zone) in cases {
        assert_eq!(shown(&line(kind, short)), bars, "{short}");
        assert_eq!(shown(&line(kind, whole)), bars, "{whole}");
        let code = linear_code(kind, short).unwrap();
        assert_eq!(code.text(), whole);
        assert!(code.quiet_zone() >= zone, "{whole}");
    }
}

/// `BAR-003`: texts in Code 128 and Code 39 are read again; both need ten light modules.
#[test]
fn bar003_texts_in_bars() {
    for text in [
        "Hello 123456",
        "0123456789",
        "x",
        "ABC-abc ~",
        "12345",
        "a\tb",
    ] {
        assert_eq!(
            read_128(&line(LinearKind::Code128, text)).as_deref(),
            Ok(text)
        );
    }
    for text in ["RUNE-39", "0", "A B.$/+%"] {
        assert_eq!(
            read_39(&line(LinearKind::Code39, text)).as_deref(),
            Ok(text)
        );
    }
    for kind in [LinearKind::Code128, LinearKind::Code39] {
        assert!(linear_code(kind, "AB").unwrap().quiet_zone() >= 10);
    }
}

/// `BAR-004`, journey 2: each refusal with its reason, and the limit of 80 signs.
#[test]
fn bar004_wrong_texts_are_refused() {
    use LinearKind::{Code39, Code128, Ean8, Ean13, UpcA};
    for kind in [Code39, Code128, Ean8, Ean13, UpcA] {
        assert_eq!(linear_code(kind, "").err(), Some(CodeError::Empty));
    }
    assert_eq!(qr_code("", QrLevel::Low).err(), Some(CodeError::Empty));
    let letter = |index| Some(CodeError::Letter { index });
    assert_eq!(linear_code(Code39, "ABc").err(), letter(2));
    assert_eq!(linear_code(Code128, "Ωx").err(), letter(0));
    assert_eq!(linear_code(Ean13, "40063813339x").err(), letter(11));
    for (kind, text, digits) in [
        (Ean13, "40063813339", 13),
        (Ean13, "40063813339310", 13),
        (Ean8, "963850", 8),
        (UpcA, "0360002914", 12),
    ] {
        let wrong = linear_code(kind, text).err();
        // The number may be the one with or without the check digit.
        assert!(
            matches!(wrong, Some(CodeError::Digits { digits: d }) if d == digits || d + 1 == digits),
            "{text}: {wrong:?}"
        );
    }
    for (kind, text) in [
        (Ean13, "4006381333932"),
        (Ean8, "96385075"),
        (UpcA, "036000291453"),
    ] {
        assert_eq!(linear_code(kind, text).err(), Some(CodeError::CheckDigit));
    }
    for kind in [Code39, Code128] {
        let most = "A".repeat(80);
        assert!(linear_code(kind, &most).is_ok());
        let over = linear_code(kind, &format!("{most}A"));
        assert_eq!(over.err(), Some(CodeError::TooLong));
    }
}

/// `BAR-005`: the rectangles cover each dark module once and no light one.
#[test]
fn bar005_rectangles_cover_dark_modules_once() {
    let codes = [
        qr_code("https://example.org/ticket/4711", QrLevel::Medium).unwrap(),
        linear_code(LinearKind::Code128, "Hello 42").unwrap(),
    ];
    for code in codes {
        let mut count = vec![vec![0; code.width()]; code.height()];
        for [x, y, width, height] in code.rects() {
            for row in &mut count[y..y + height] {
                row[x..x + width].iter_mut().for_each(|n| *n += 1);
            }
        }
        for (y, row) in count.iter().enumerate() {
            for (x, times) in row.iter().enumerate() {
                assert_eq!(*times, usize::from(code.is_dark(x, y)), "{x}, {y}");
            }
        }
    }
}

struct App {
    code: BarcodeModules,
    kit: Kit,
    text: Option<bool>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut code = Barcode::new("Your ticket", &app.code);
    if let Some(shown) = app.text {
        code = code.text(shown);
    }
    page(code.build(&app.kit), Vec::new())
}

fn show(app: App, width: f32) -> Runtime<App> {
    window(app, view, (width, 400.0))
}

fn ticket() -> BarcodeModules {
    qr_code("https://example.org/ticket/4711", QrLevel::Medium).unwrap()
}

/// The smallest rectangle of pixels that holds all of this color: left, top, width, height.
fn ink_box(picture: &Picture, ink: [u8; 3]) -> [usize; 4] {
    let all: Vec<_> = (0..picture.height)
        .flat_map(|y| (0..picture.width).map(move |x| (x, y)))
        .filter(|&(x, y)| picture.at(x, y) == ink)
        .collect();
    let xs = || all.iter().map(|p| p.0);
    let ys = || all.iter().map(|p| p.1);
    let (left, top) = (xs().min().expect("no ink"), ys().min().unwrap());
    [
        left,
        top,
        xs().max().unwrap() + 1 - left,
        ys().max().unwrap() + 1 - top,
    ]
}

const BLACK: [u8; 3] = [0; 3];
const WHITE: [u8; 3] = [255; 3];

/// `BAR-010`, `BAR-011`, `BAR-013`, journey 1: in both themes each module is black or white from
/// edge to edge, 4 points wide, with four light modules around the code.
#[test]
fn bar010_journey1_each_module_is_at_its_place() {
    for dark in [false, true] {
        let code = ticket();
        let app = App {
            code: code.clone(),
            kit: Kit::neutral(dark),
            text: None,
        };
        let mut rt = show(app, 400.0);
        let picture = Picture::of(&mut rt, (400.0, 400.0));
        let node = of_role(&mut rt, "image");
        assert_eq!(node["name"], "Your ticket");
        // The first black pixel is the corner of a finder pattern, four modules behind the edge.
        let [left, top, wide, high] = ink_box(&picture, BLACK);
        assert_eq!((wide, high), (code.width() * 8, code.width() * 8));
        let (left, top) = (left.checked_sub(32), top.checked_sub(32));
        let (left, top) = left.zip(top).expect("room for the light zone");
        // 4 points are 8 pixels; the code begins behind the light zone.
        let size = code.width() + 2 * 4;
        for y in 0..size * 8 {
            for x in 0..size * 8 {
                let (column, row) = ((x / 8).wrapping_sub(4), (y / 8).wrapping_sub(4));
                let inside = column < code.width() && row < code.width();
                let wanted = if inside && code.is_dark(column, row) {
                    BLACK
                } else {
                    WHITE
                };
                let got = picture.at(left + x, top + y);
                assert_eq!(got, wanted, "{dark}: module {column}, {row}");
            }
        }
    }
}

/// `BAR-011`: the tokens are black and white in every theme, and the host can replace them.
#[test]
fn bar011_the_colors_come_from_the_tokens() {
    let (day, night) = (Kit::neutral(false), Kit::neutral(true));
    assert_eq!(day.ext::<CodeTokens>().ink, night.ext::<CodeTokens>().ink);
    assert_eq!(
        day.ext::<CodeTokens>().paper,
        night.ext::<CodeTokens>().paper
    );
    let mut own = day.ext::<CodeTokens>().into_owned();
    std::mem::swap(&mut own.ink, &mut own.paper);
    let app = App {
        code: ticket(),
        kit: day.with_ext(own),
        text: None,
    };
    let mut rt = show(app, 400.0);
    let [left, top, ..] = bounds(&of_role(&mut rt, "image"));
    let picture = Picture::of(&mut rt, (400.0, 400.0));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = |module: f32| {
        let place = |from: f32| ((from + module * 4.0 + 2.0) * 2.0) as usize;
        picture.at(place(left), place(top))
    };
    // The light zone has the paper, the corner of the finder pattern the ink.
    assert_eq!((at(0.0), at(4.0)), (BLACK, WHITE));
}

/// `BAR-011`, `BAR-012`: bars have their light zone and their text below them, within the width.
#[test]
fn bar012_the_text_stands_below_bars() {
    let code = linear_code(LinearKind::Ean13, "4006381333931").unwrap();
    for text in [None, Some(false)] {
        let app = App {
            code: code.clone(),
            kit: light(),
            text,
        };
        let mut rt = show(app, 400.0);
        assert_eq!(count_of(&mut rt, "image"), 1, "one picture");
        assert_eq!(of_role(&mut rt, "image")["name"], "Your ticket");
        let all = rt.elements();
        let digits = |e: &str| e.chars().filter(char::is_ascii_digit).collect::<String>();
        let below = all.iter().find(|e| {
            e.text
                .as_deref()
                .is_some_and(|t| digits(t) == "4006381333931")
        });
        assert_eq!(below.is_some(), text.is_none());
        let picture = Picture::of(&mut rt, (400.0, 400.0));
        let row = (0..picture.height).find(|&y| (0..800).any(|x| picture.at(x, y) == BLACK));
        let row = row.expect("bars") + 2;
        let ink: Vec<_> = (0..800).filter(|&x| picture.at(x, row) == BLACK).collect();
        let (first, last) = (ink[0], ink[ink.len() - 1]);
        // 95 modules of 2 points are 380 pixels (`BAR-013`).
        assert_eq!(last + 1 - first, 380);
        let node = bounds(&of_role(&mut rt, "image"));
        #[allow(clippy::cast_precision_loss)]
        let (first, last) = (first as f32 / 2.0, (last + 1) as f32 / 2.0);
        assert!(first - node[0] >= 11.0 * 2.0 - 0.5, "{node:?} {first}");
        // A reader needs 7 light modules to the right.
        assert!(
            node[0] + node[2] - last >= 7.0 * 2.0 - 0.5,
            "{node:?} {last}"
        );
        if let Some(below) = below {
            assert!(below.rect[0] >= node[0] - 0.5);
            assert!(below.rect[0] + below.rect[2] <= node[0] + node[2] + 0.5);
            #[allow(clippy::cast_precision_loss)]
            let bars = row as f32 / 2.0;
            assert!(below.rect[1] > bars);
        }
    }
}

/// `BAR-012`: the text of a QR code stands below it only on demand, broken within its width.
#[test]
fn bar012_the_text_below_a_qr_code_is_broken() {
    for shown in [false, true] {
        let app = App {
            code: ticket(),
            kit: light(),
            text: shown.then_some(true),
        };
        let mut rt = show(app, 400.0);
        let node = bounds(&of_role(&mut rt, "image"));
        let lines: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.text.is_some())
            .collect();
        let all: String = lines.iter().filter_map(|e| e.text.clone()).collect();
        let whole = all.replace(char::is_whitespace, "");
        assert_eq!(
            whole.contains("https://example.org/ticket/4711"),
            shown,
            "{all}"
        );
        for line in lines {
            assert!(line.rect[0] >= node[0] - 0.5, "{:?}", line.rect);
            assert!(line.rect[0] + line.rect[2] <= node[0] + node[2] + 0.5);
            // The code has 25 or more modules of 4 points.
            assert!(line.rect[1] >= node[1] + 100.0);
        }
    }
}

/// `BAR-013`: where there is no room, modules get narrower by half a point, down to one.
#[test]
fn bar013_modules_get_narrower() {
    let code = qr_code("7", QrLevel::Low).unwrap();
    // 21 modules and twice 4 light ones are 29: 116 points at 4, 101.5 at 3.5, 87 at 3, 72.5 at
    // 2.5, 58 at 2, 43.5 at 1.5 and 29 at 1.
    for (width, half_points) in [
        (117.0, 8),
        (115.0, 7),
        (80.0, 5),
        (44.0, 3),
        (30.0, 2),
        (20.0, 2),
    ] {
        let app = App {
            code: code.clone(),
            kit: light(),
            text: None,
        };
        // The window itself is wider, so that the whole code can be seen.
        let mut rt = window((app, width), narrow, (200.0, 200.0));
        let picture = Picture::of(&mut rt, (200.0, 200.0));
        let [_, _, wide, high] = ink_box(&picture, BLACK);
        assert_eq!(
            (wide, high),
            (21 * half_points, 21 * half_points),
            "{width}"
        );
    }
}

fn narrow((app, width): &(App, f32), _: &mut Cx<(App, f32)>) -> El {
    let code = Barcode::new("Your ticket", &app.code).build(&app.kit);
    page(
        rune_kit_extended::rune::col().w(*width).child(code),
        Vec::new(),
    )
}
