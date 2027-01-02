//! `block-editor@v1`, formulas: `BLE-080` to `BLE-083`, BJ6.

use rune_kit_extended::model::editor::{
    BlockDocument, BlockKind, BlockTable, RichText, StyledRange, TextStyle,
};
use rune_kit_extended::model::math::{Formula, MathStyle};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::editor::read_blocks;
use rune_kit_extended::view::math::math_words;

use crate::block_host::{Host, blank, caret, cell_key, open, text_key, words};
use crate::common::{command, drawn_in, light, shows};
use crate::support;

fn again(document: &BlockDocument) -> BlockDocument {
    let read = read_blocks(&document.to_markdown());
    assert!(!read.simplified, "{}", document.to_markdown());
    read.document
}

fn formulas(text: &RichText) -> Vec<&str> {
    let all = text.formulas().into_iter();
    all.map(|range| &text.text()[range]).collect()
}

fn is_formula(rt: &Runtime<Host>, n: usize, tex: &str) -> bool {
    let block = &rt.state.ed.document().blocks()[n];
    block.kind == BlockKind::Formula && block.text.text() == tex
}

/// `BLE-080`, BJ6.3: a formula in a line stands in the words with its dollar signs, and it is the same one after
/// writing and reading, in every kind of block and in a cell.
#[test]
fn ble080_a_formula_in_a_line_is_written_and_read_again() {
    for (words, found) in [
        ("so $a^2$ is", vec!["$a^2$"]),
        ("$a_1*b_2*c$ and $x$", vec!["$a_1*b_2*c$", "$x$"]),
        (
            "$\\frac{a}{b} \\\\ \\{x\\}$",
            vec!["$\\frac{a}{b} \\\\ \\{x\\}$"],
        ),
        ("$a<b$ &amp; *no* style", vec!["$a<b$"]),
    ] {
        let text = RichText::new(words);
        assert_eq!(formulas(&text), found);
        for kind in [
            BlockKind::Paragraph,
            BlockKind::Heading(2),
            BlockKind::Bullet,
            BlockKind::Task(true),
            BlockKind::Quote,
        ] {
            let document = BlockDocument::new([(kind, 0, text.clone())]);
            let read = again(&document);
            assert!(read == document, "{words}: {}", document.to_markdown());
            assert_eq!(formulas(&read.blocks()[0].text), found);
        }
        let table = BlockTable::new(vec![vec![text.clone()], vec![text]]);
        let document = BlockDocument::new([(BlockKind::Table(table), 0, RichText::new(""))]);
        assert!(again(&document) == document, "{}", document.to_markdown());
    }
}

/// `BLE-080`, BJ6.3: amounts and single dollar signs stay words, also after writing and reading.
#[test]
fn ble080_an_amount_stays_an_amount() {
    for words in [
        "$5",
        "$5 and $6",
        "costs 5$ or 6$",
        "a $ b $ c",
        "$",
        "$$",
        "$ x$",
    ] {
        let text = RichText::new(words);
        assert!(text.formulas().is_empty(), "{words}");
        let document = BlockDocument::new([(BlockKind::Bullet, 0, text)]);
        let read = again(&document);
        assert!(read == document, "{words}: {}", document.to_markdown());
        assert!(read.blocks()[0].text.formulas().is_empty());
    }
    let words = "say $x$";
    let style = StyledRange {
        range: 4..7,
        style: TextStyle::Code,
    };
    let code = RichText::with_styles(words, vec![style]);
    assert!(code.formulas().is_empty(), "code holds no formula");
    let document = BlockDocument::new([(BlockKind::Paragraph, 0, code)]);
    assert!(again(&document) == document);
}

/// `BLE-081`: `$$` or a block of `math` in Markdown makes a formula of its own, which holds only its TeX and no
/// styles, and is the same one after writing and reading.
#[test]
fn ble081_a_formula_of_its_own_is_a_block() {
    for markdown in ["$$\na*b*c\n$$", "$$a*b*c$$", "```math\na*b*c\n```"] {
        let read = read_blocks(markdown);
        let block = &read.document.blocks()[0];
        assert!(
            read.document.blocks().len() == 1 && block.kind == BlockKind::Formula,
            "{markdown}"
        );
        assert_eq!(block.text.text().trim(), "a*b*c");
        assert!(block.text.styles().is_empty());
        assert!(again(&read.document) == read.document);
    }
    assert!(BlockKind::Formula.is_plain() && BlockKind::Formula.has_text());
    let style = StyledRange {
        range: 0..1,
        style: TextStyle::Bold,
    };
    let bold = RichText::with_styles("x^2", vec![style]);
    let document = BlockDocument::new([(BlockKind::Formula, 0, bold)]);
    assert!(document.blocks()[0].text.styles().is_empty());
    for tex in [
        "x^2",
        "\\begin{matrix}\na & b \\\\\nc & d\n\\end{matrix}",
        "a\n\nb",
    ] {
        let document = BlockDocument::new([
            (BlockKind::Paragraph, 0, RichText::new("above")),
            (BlockKind::Formula, 0, RichText::new(tex)),
            (BlockKind::Paragraph, 0, RichText::new("below")),
        ]);
        assert!(again(&document) == document, "{}", document.to_markdown());
    }
}

/// `BLE-081`: the keys for styles change nothing in a formula of its own.
#[test]
fn ble081_a_formula_takes_no_style() {
    let mut rt = open("$$\nabc\n$$");
    caret(&mut rt, 0, 0);
    for letter in ['a', 'b', 'i'] {
        command(&mut rt, letter);
    }
    assert!(is_formula(&rt, 0, "abc"));
    assert!(rt.state.ed.document().blocks()[0].text.styles().is_empty());
}

/// `BLE-082`, BJ6.1: a formula in a line is set while the focus is elsewhere; the block that has it shows the source.
#[test]
fn ble082_a_formula_is_set_where_the_focus_is_not() {
    let mut rt = open("so $a^2$ is\n\nother\n\n| $b^3$ | x |\n|---|---|\n| y | z |");
    let (first, other) = (text_key(&rt, 0), text_key(&rt, 1));
    let cell = cell_key(&rt, 2, 0, 0);
    support::click(&mut rt, &other);
    assert!(!shows(&rt, "$a^2$") && !shows(&rt, "$b^3$"));
    assert!(shows(&rt, "so") && shows(&rt, "is"));
    support::press(&mut rt, Key::Up);
    assert!(shows(&rt, "$a^2$") && !shows(&rt, "$b^3$"));
    support::press(&mut rt, Key::Down);
    assert!(!shows(&rt, "$a^2$"));
    support::click(&mut rt, &cell);
    assert!(shows(&rt, "$b^3$") && !shows(&rt, "$a^2$"));
    support::click(&mut rt, &first);
    assert!(shows(&rt, "$a^2$") && !shows(&rt, "$b^3$"));
}

/// `BLE-082`: a formula that cannot be read stays as it is written, and one of its own says what is wrong.
#[test]
fn ble082_a_formula_with_a_mistake_stays_as_it_is_written() {
    let mut rt = open("so $\\frac{a$ is\n\nother\n\n$$\n\\frac{a\n$$");
    let other = text_key(&rt, 1);
    support::click(&mut rt, &other);
    assert!(shows(&rt, "$\\frac{a$") && shows(&rt, "\\frac{a"));
    let last = format!("ed/block/{}", rt.state.ed.document().blocks()[2].id.0);
    let said = |rt: &Runtime<Host>| {
        let all = drawn_in(rt, &last).into_iter();
        all.filter(|text| !text.trim().is_empty() && !text.contains("\\frac{a"))
            .count()
    };
    assert!(said(&rt) > 0, "the mistake is named");
}

/// `BLE-081`, `BLE-082`, `BLE-083`, BJ6.2: `$$` and Enter begin a formula of its own; the set formula below follows each
/// letter.
#[test]
fn ble083_dollar_signs_and_enter_begin_a_formula() {
    let mut rt = blank();
    support::type_text(&mut rt, "$$");
    support::press(&mut rt, Key::Enter);
    assert!(is_formula(&rt, 0, ""));
    support::type_text(&mut rt, "x");
    assert!(is_formula(&rt, 0, "x"));
    let block = format!("ed/block/{}", rt.state.ed.document().blocks()[0].id.0);
    let said = |rt: &mut Runtime<Host>, tex: &str| {
        let formula = Formula::parse(tex, MathStyle::Display).unwrap_or_else(|_| panic!("{tex}"));
        let words = math_words(&formula, &light());
        let all = support::nodes(rt).into_iter();
        all.filter(|node| node["role"] != "textbox").any(|node| {
            node["name"]
                .as_str()
                .is_some_and(|name| name.contains(&words))
        })
    };
    assert!(
        said(&mut rt, "x"),
        "the set formula has its words as a name"
    );
    support::type_text(&mut rt, "+y");
    assert!(is_formula(&rt, 0, "x+y"));
    assert!(
        drawn_in(&rt, &block).iter().any(|text| text == "x+y"),
        "the source"
    );
    assert!(said(&mut rt, "x+y"));
}

/// `BLE-083`: the command menu has an entry for a formula of its own.
#[test]
fn ble083_the_command_menu_makes_a_formula() {
    let mut rt = blank();
    support::type_text(&mut rt, "/");
    crate::block_host::pick(&mut rt, &words().formula);
    assert!(is_formula(&rt, 0, ""));
}
