//! `text-copying@v3` with the feature `math`: `TXC-001`, `TXC-002`, `TXC-006`, `TXC-007`, RJ1.

use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::rune::{Color, Cx, El, Runtime, el, tok};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::{DocumentLimits, DocumentState, DocumentView};
use rune_kit_extended::view::math::{MathView, math_line, math_line_words, math_words};

use crate::common::{
    WIDE, copied, copy_all, drag, drawing, light, page, picture, rest, triple_click, window,
};
use crate::support;

/// A formula of its own on white, or a text with formulas that the application makes selectable.
struct Sheet {
    source: &'static str,
    line: bool,
    kit: Kit,
}

const INK: u32 = 0x10_10_40;

fn view(s: &Sheet, _: &mut Cx<Sheet>) -> El {
    let ink = Color::srgb(INK);
    let shown = if s.line {
        math_line(s.source, tok::TextStyle::new(15.0, 400.0), ink, &s.kit)
            .selectable(true)
            .selection_color(s.kit.selection())
    } else {
        let formula = Formula::parse(s.source, MathStyle::Display)
            .unwrap_or_else(|_| panic!("{} is a formula", s.source));
        MathView::new(&formula)
            .size(40.0)
            .color(ink)
            .build("one", &s.kit)
    };
    el().w(WIDE.0)
        .h(WIDE.1)
        .fill(Color::srgb(0xFF_FF_FF))
        .child(el().w(60.0).h(60.0).key("swatch").fill(s.kit.selection()))
        .child(el().key("place").child(shown))
}

fn open(source: &'static str, line: bool) -> Runtime<Sheet> {
    window(
        Sheet {
            source,
            line,
            kit: light(),
        },
        view,
    )
}

/// The rectangle of the formula: that of the element with its key.
fn formula(rt: &Runtime<Sheet>) -> [f32; 4] {
    support::rect(rt, "one")
}

/// `TXC-001`, RJ1.1, RJ1.2: three clicks anywhere on a formula mark all of it, and the copy is its source without signs.
#[test]
fn txc001_a_formula_is_one_sign() {
    let source = "\\frac{a+b}{c^2} + \\sqrt{x}";
    let mut rt = open(source, false);
    let [left, top, width, height] = formula(&rt);
    for (across, down) in [(0.5, 0.5), (0.02, 0.5), (0.97, 0.5), (0.3, 0.1), (0.3, 0.9)] {
        triple_click(&mut rt, (left + width * across, top + height * down));
        assert_eq!(copied(&mut rt).trim(), source, "at {across}, {down}");
        // A press beside it ends the selection.
        triple_click(&mut rt, (900.0, 650.0));
        assert_eq!(copied(&mut rt), "", "nothing is selected");
    }
}

/// `TXC-001`: a drag over a part of a formula never takes a part of it.
#[test]
fn txc001_a_formula_has_no_parts() {
    let source = "\\frac{a+b}{c^2} + \\sqrt{x}";
    let mut rt = open(source, false);
    let [left, top, width, height] = formula(&rt);
    let middle = top + height / 2.0;
    for to in [0.3, 0.6, 0.9] {
        drag(&mut rt, (left + 1.0, middle), (left + width * to, middle));
        let copy = copied(&mut rt);
        assert!(copy.is_empty() || copy == source, "{copy}");
    }
    drag(&mut rt, (left + 1.0, middle), (left + width - 0.5, middle));
    assert_eq!(copied(&mut rt), source);
}

struct Reader {
    doc: DocumentState,
    kit: Kit,
}

fn read(source: &str) -> Runtime<Reader> {
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default())
        .expect("the source is within the limits");
    window(Reader { doc, kit: light() }, |s: &Reader, _| {
        let document: DocumentView<Reader> = DocumentView::new();
        page(vec![rest(document.build(&s.doc, &s.kit))])
    })
}

/// `TXC-001`: in a document the copy of a formula of its own has `$$` on lines of their own.
#[test]
fn txc001_a_formula_of_a_document_keeps_its_signs() {
    let mut rt = read("Before it.\n\n$$\\frac{a}{b}$$\n\nAfter it.\n");
    let all = copy_all(&mut rt, "Before it.");
    let lines: Vec<&str> = all
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let expected = ["Before it.", "$$", "\\frac{a}{b}", "$$", "After it."];
    assert_eq!(lines, expected);
}

/// `TXC-001`, `TXC-002`: the formula alone, chosen in the document.
#[test]
fn txc001_a_formula_of_a_document_is_chosen_alone() {
    let mut rt = read("Before it.\n\n$$\\frac{a}{b}$$\n\nAfter it.\n");
    let parsed = Formula::parse("\\frac{a}{b}", MathStyle::Display);
    let words = math_words(&parsed.unwrap_or_else(|_| panic!("a formula")), &light());
    let all = rt.elements().into_iter().filter(|e| {
        let name = e.accessible_name.as_deref().map(str::trim);
        name == Some(words.as_str()) && e.rect[2] > 0.0
    });
    let found = all.min_by(|a, b| a.rect[2].total_cmp(&b.rect[2]));
    let [left, top, width, height] = found.expect("the formula has its words as name").rect;
    triple_click(&mut rt, (left + width / 2.0, top + height / 2.0));
    assert_eq!(copied(&mut rt).trim(), "$$\n\\frac{a}{b}\n$$");
}

/// `TXC-002`, RJ1.3: a sentence with two formulas copies both as they are written; the dollar of an amount has its backslash.
#[test]
fn txc002_a_text_copies_as_it_is_written() {
    let source = "With $a^2$ and \\(b_1\\) it costs \\$5 in all.";
    let mut rt = open(source, true);
    let [left, top, width, height] = support::rect(&rt, "place");
    triple_click(&mut rt, (left + 6.0, top + height / 2.0));
    assert!(width > 0.0);
    assert_eq!(copied(&mut rt), source);
}

/// `TXC-002`: a part of the text begins like the text and never cuts a formula.
#[test]
fn txc002_a_part_keeps_its_formulas_whole() {
    let source = "At $\\frac{a}{b}$ then follow many other words, and $x^2$ stands at the end.";
    let mut rt = open(source, true);
    let [left, top, _, height] = drawing(&rt, "then follow")[0];
    let middle = top + height / 2.0;
    let whole = rt
        .text_selection()
        .map_or(0, |(_, range)| range.end - range.start);
    assert_eq!(whole, 0, "nothing is selected at first");
    let mut lengths = Vec::new();
    for to in [40.0, 80.0, 160.0, 240.0] {
        drag(&mut rt, (left + 1.0, middle), (left + to, middle));
        let copy = copied(&mut rt);
        assert!(source.starts_with(&copy), "{copy}");
        // A formula that began also ended: the signs around it come in pairs.
        assert_eq!(copy.matches('$').count() % 2, 0, "{copy}");
        lengths.push(copy.len());
    }
    assert!(lengths.is_sorted());
    assert!(
        lengths[3] > "At $\\frac{a}{b}$".len(),
        "more than the formula"
    );
    assert!(lengths[3] < source.len(), "not the whole text");
}

/// `TXC-002`: a voice reads what is drawn and not the source.
#[test]
fn txc002_a_voice_reads_what_is_drawn() {
    let source = "With $a^2$ it costs \\$5.";
    let mut rt = open(source, true);
    let words = math_line_words(source, &light());
    let said: Vec<String> = support::nodes(&mut rt)
        .iter()
        .filter_map(|n| n["name"].as_str().map(str::to_owned))
        .collect();
    assert!(said.iter().any(|name| name.contains(words.trim())));
    assert!(!said.iter().any(|name| name.contains("$a^2$")));
}

fn pixel(picture: &[u8], x: f32, y: f32) -> [u8; 3] {
    let (x, y) = ((x * 2.0) as usize, (y * 2.0) as usize);
    let at = (y * (WIDE.0 as usize * 2) + x) * 4;
    [picture[at], picture[at + 1], picture[at + 2]]
}

/// `TXC-006`, RJ1.1: a selected formula stands on the selection color of the theme, over its whole height. The swatch has the
/// same color on the same ground, drawn by Rune.
#[test]
fn txc006_a_formula_is_marked_over_its_height() {
    let mut rt = open("\\frac{a+b}{c+d}", false);
    let [left, top, width, height] = formula(&rt);
    let before = picture(&mut rt, WIDE);
    triple_click(&mut rt, (left + width / 2.0, top + height / 2.0));
    rt.pointer_move(900.0, 650.0);
    support::settle(&mut rt);
    let after = picture(&mut rt, WIDE);
    let [swatch_left, swatch_top, ..] = support::rect(&rt, "swatch");
    let color = pixel(&after, swatch_left + 30.0, swatch_top + 30.0);
    let near = |a: [u8; 3]| a.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 3);
    // The rows of the picture, half a point each, where the ground took the color. The numerator and the denominator are
    // as wide as the formula, but the letters leave gaps, so each row has some ground.
    let rows = (height * 2.0) as usize;
    let marked = (0..rows)
        .filter(|row| {
            let y = top + *row as f32 / 2.0 + 0.1;
            let places = (0..(width * 2.0) as usize).map(|n| left + n as f32 / 2.0);
            let mut places = places;
            places.any(|x| near(pixel(&after, x, y)) && !near(pixel(&before, x, y)))
        })
        .count();
    // The bar of the fraction may fill a few rows, and the edge may be rounded.
    assert!(
        marked + 10 >= rows,
        "{marked} of {rows} rows of the formula are marked"
    );
}

/// `TXC-006`: a text with a formula in it: the middle of the selected line has the color, on the words and between them.
#[test]
fn txc006_a_text_is_marked_in_the_color_of_the_theme() {
    let mut rt = open("Words and $\\frac{a}{b}$ here.", true);
    let [left, top, width, height] = drawing(&rt, "Words and")[0];
    triple_click(&mut rt, (left + 6.0, top + height / 2.0));
    rt.pointer_move(900.0, 650.0);
    support::settle(&mut rt);
    let after = picture(&mut rt, WIDE);
    let [swatch_left, swatch_top, ..] = support::rect(&rt, "swatch");
    let color = pixel(&after, swatch_left + 30.0, swatch_top + 30.0);
    let places = (0..(width * 2.0) as usize).map(|n| left + n as f32 / 2.0);
    let same = places
        .filter(|x| {
            let found = pixel(&after, *x, top + height / 2.0);
            found.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 3)
        })
        .count();
    assert!(same > 10, "{same} places of the middle have the color");
}

/// `TXC-007`: two ways to write the same formula give the same picture, so the source is nowhere to be seen.
#[test]
fn txc007_a_picture_never_shows_the_source() {
    let drawn = |source| picture(&mut open(source, false), WIDE);
    let short = drawn("x^2");
    assert!(short == drawn("{{{x}}}^{{2}}"), "the pictures are the same");
    assert!(short != drawn("x^3"), "another formula has another picture");
}

#[cfg(feature = "export")]
mod export {
    use rune_kit_extended::model::export::{Drawing, PdfWriter};
    use rune_kit_extended::view::export::{PictureEvent, PictureStage, PictureState};

    use super::{
        Color, Cx, El, Formula, Kit, MathStyle, MathView, Runtime, el, light, math_line, support,
        tok, window,
    };

    struct Maker {
        source: &'static str,
        picture: PictureState,
        drawn: Option<Drawing>,
        kit: Kit,
    }

    fn view(s: &Maker, _: &mut Cx<Maker>) -> El {
        let stage = PictureStage::new(|s: &mut Maker| &mut s.picture).on_picture(
            |s: &mut Maker, event, _| {
                if let PictureEvent::Drawn { drawing, .. } = event {
                    s.drawn = Some(drawing);
                }
            },
        );
        let stage = stage.build(&s.picture, &s.kit, |_| {
            let ink = Color::srgb(0);
            let formula = Formula::parse(s.source, MathStyle::Display)
                .unwrap_or_else(|_| panic!("a formula"));
            let line = format!("Say ${}$ now", s.source);
            el().child(MathView::new(&formula).color(ink).build("own", &s.kit))
                .child(
                    math_line(&line, tok::TextStyle::new(15.0, 400.0), ink, &s.kit)
                        .selectable(true),
                )
        });
        el().w_full().h_full().children(stage)
    }

    fn drawing(source: &'static str) -> Drawing {
        let state = Maker {
            source,
            picture: PictureState::new("picture"),
            drawn: None,
            kit: light(),
        };
        let mut rt: Runtime<Maker> = window(state, view);
        let request = rt.state.picture.request_drawing([300.0, 200.0]);
        assert!(request.is_ok());
        for _ in 0..5 {
            support::settle(&mut rt);
        }
        rt.state.drawn.take().expect("the drawing is made")
    }

    fn pdf(drawing: &Drawing) -> Vec<u8> {
        let mut writer = PdfWriter::new("One page");
        writer.add_drawing(drawing).expect("one page is allowed");
        writer.finish().expect("there is a page")
    }

    /// `TXC-007`: an SVG and a PDF have nothing of the source either. Another way to write the same formula gives the same
    /// file, and the command is not in it.
    #[test]
    fn txc007_an_svg_and_a_pdf_never_hold_the_source() {
        let (short, long) = (drawing("\\alpha"), drawing("{{\\alpha}}"));
        let svg = String::from_utf8(short.svg("name")).expect("an SVG is text");
        assert!(!svg.contains("\\alpha"));
        assert_eq!(svg.as_bytes(), long.svg("name"), "the SVG is the same");
        let file = pdf(&short);
        assert!(!file.windows(6).any(|part| part == b"\\alpha"));
        assert!(file == pdf(&long), "the PDF is the same");
        let other = drawing("\\beta").svg("name");
        assert_ne!(svg.as_bytes(), other, "another formula has another file");
    }
}
