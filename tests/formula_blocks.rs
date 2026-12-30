//! `block-editor`: formulas in a document of blocks and in its Markdown.
#![cfg(all(feature = "editors", feature = "math"))]

use rune_kit_extended::model::editor::{
    BlockDocument, BlockKind, BlockTable, RichText, StyledRange, TextStyle,
};
use rune_kit_extended::view::editor::read_blocks;

/// The kinds and texts of all blocks.
fn read(markdown: &str) -> Vec<(BlockKind, String)> {
    let read = read_blocks(markdown);
    let blocks = read.document.blocks().iter();
    blocks
        .map(|b| (b.kind.clone(), b.text.text().to_owned()))
        .collect()
}

fn set(text: &RichText) -> Vec<&str> {
    let formulas = text.formulas().into_iter();
    formulas.map(|range| &text.text()[range]).collect()
}

#[test]
fn ble080_formulas_of_a_line_stand_in_the_text_as_they_are_written() {
    for (markdown, formulas) in [
        ("Let $a_1$ and $b_1$ be *so*", vec!["$a_1$", "$b_1$"]),
        (r"\(x_1\) and \(y_1\)", vec![r"\(x_1\)", r"\(y_1\)"]),
        (r"$\{a, b\}$, $a\\b$", vec![r"$\{a, b\}$", r"$a\\b$"]),
        (
            "**$x$** *$y$* ~~$z$~~ [$w$](a)",
            vec!["$x$", "$y$", "$z$", "$w$"],
        ),
        ("a $$x_1 * y_1$$ b", vec!["$$x_1 * y_1$$"]),
        ("$5 and $10, US$5, $ 3 $", vec![]),
        (r"\$a\$ and \$b\$", vec![]),
        ("`$a$` and `b$`$c$", vec!["$c$"]),
        ("5 $a<b$ and $c>d$", vec!["$a<b$", "$c>d$"]),
        ("$[a](b)$", vec![]),
        ("# $E = mc^2$ #", vec!["$E = mc^2$"]),
        ("- $x*y*z$", vec!["$x*y*z$"]),
    ] {
        let first = read_blocks(markdown);
        assert!(!first.simplified, "{markdown}");
        let text = &first.document.blocks()[0].text;
        assert_eq!(set(text), formulas, "{markdown}");
        let written = first.document.to_markdown();
        let again = read_blocks(&written);
        assert_eq!(first.document, again.document, "{markdown}\n{written}");
    }
}

#[test]
fn ble081_formulas_of_their_own_are_blocks() {
    let tex = "a + b\n= c";
    for markdown in [
        "$$\na + b\n= c\n$$",
        "\\[\na + b\n= c\n\\]",
        "$\na + b\n= c\n$",
        "```math\na + b\n= c\n```",
        "- x\n\n  $$\n  a + b\n  = c\n  $$",
        "> $$\n> a + b\n> = c\n> $$",
        "Before\n$$\na + b\n= c\n$$\nafter",
    ] {
        let blocks = read(markdown);
        let formula = blocks.iter().find(|b| b.0 == BlockKind::Formula);
        assert_eq!(formula.map(|b| b.1.as_str()), Some(tex), "{markdown}");
        assert!(
            blocks
                .iter()
                .all(|b| b.0 == BlockKind::Formula || !b.1.contains('$'))
        );
    }
    let around = read("Before\n$$\na + b\n= c\n$$\nafter");
    assert_eq!(around.len(), 3);
    assert_eq!((&*around[0].1, &*around[2].1), ("Before", "after"));
    assert_eq!(
        read("$$x_1$$\n\n$$y_1$$"),
        [
            (BlockKind::Formula, "x_1".to_owned()),
            (BlockKind::Formula, "y_1".to_owned())
        ]
    );
}

#[test]
fn ble081_a_formula_is_written_so_that_it_is_read_again() {
    for tex in [
        "x",
        "",
        "a\n\nb",
        "a $$ b",
        "- a\n- b",
        "# a",
        "= b\n===",
        "> a\n---",
        "```\na",
        "  a\n    b",
        "\\begin{aligned}\na &= b \\\\\n  &= c\n\\end{aligned}",
        "$",
        "<div>\n&amp;",
        "1. a\n2. b",
        "[a]: b",
        "\\alpha\tx",
        "a\n\t\\beta\ty",
    ] {
        for (above, depth) in [(BlockKind::Paragraph, 0), (BlockKind::Bullet, 1)] {
            let start = BlockDocument::new([
                (above, 0, "over".into()),
                (BlockKind::Formula, depth, tex.into()),
                (BlockKind::Paragraph, depth, "under".into()),
            ]);
            let markdown = start.to_markdown();
            let again = read_blocks(&markdown);
            assert_eq!(start, again.document, "{markdown}");
        }
    }
    let one = BlockDocument::new([(BlockKind::Formula, 0, "x^2".into())]);
    assert_eq!(one.to_markdown(), "$$\nx^2\n$$\n");
    let one = BlockDocument::new([(BlockKind::Formula, 0, "\\alpha\u{b}x".into())]);
    assert_eq!(one.to_markdown(), "$$\n\\alpha x\n$$\n");
}

// The rule against clocks protects the library; a test may measure.
#[allow(clippy::disallowed_methods)]
#[test]
fn ble080_a_line_full_of_formulas_and_signs_is_read_in_a_moment() {
    for part in ["$a$< ", "$a$<b ", "$a<b$ ", "$a$ <b", "\\(a\\)< "] {
        let text = RichText::new(part.repeat(60_000 / part.len()));
        let start = std::time::Instant::now();
        let formulas = text.formulas().len();
        let took = start.elapsed();
        assert!(took.as_millis() < 1_500, "{part} {formulas} {took:?}");
    }
}

#[test]
fn ble080_what_only_looks_like_a_formula_stays_words() {
    // Two signs of the document that Markdown would read together get a sign before them.
    for text in ["US$5-$x", "$x$y", "$\nx\n$", r"\$a$b\$", "$5/$x$"] {
        let text = RichText::new(text);
        let start = BlockDocument::new([(BlockKind::Paragraph, 0, text.clone())]);
        let markdown = start.to_markdown();
        let again = read_blocks(&markdown).document;
        assert_eq!(again.blocks().len(), 1, "{markdown}");
        assert_eq!(set(&again.blocks()[0].text), set(&text), "{markdown}");
    }
    // One that stands alone is left as it is.
    let start = BlockDocument::new([(BlockKind::Paragraph, 0, "5 $ and $10".into())]);
    assert_eq!(start.to_markdown(), "5 $ and $10\n");
}

#[test]
fn ble080_a_line_in_a_formula_does_not_end_a_cell() {
    let table = BlockTable::new(vec![
        vec!["a".into(), "b".into()],
        vec!["$|x|$".into(), r"$\|y\|$".into()],
    ]);
    let start = BlockDocument::new([(BlockKind::Table(table), 0, RichText::default())]);
    let read = read_blocks(&start.to_markdown()).document;
    let BlockKind::Table(table) = &read.blocks()[0].kind else {
        panic!("no table");
    };
    let cell = |column| table.cell(1, column).map(RichText::text);
    assert_eq!(cell(0), Some(r"${\vert}x{\vert}$"));
    assert_eq!(cell(1), Some(r"${\Vert}y{\Vert}$"));
}

/// A small source of numbers that gives the same ones each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }

    fn text(&mut self) -> RichText {
        const PARTS: &[&str] = &[
            "$", "$", "$$", "\\$", "\\", "\\(", "\\)", "\\[", "\\]", "x", "5", " ", " ", "a_1",
            "*", "_", "`", "$x$", "$a_b_c$", "$$y$$", "\\(z\\)", "\n", "|", "[a](b)", "<b>", "~~",
            ",", "ä",
        ];
        let count = self.roll(9);
        let text: String = (0..count).map(|_| PARTS[self.roll(PARTS.len())]).collect();
        let mut styles = Vec::new();
        for _ in 0..self.roll(4) {
            let (a, b) = (self.roll(text.len() + 1), self.roll(text.len() + 1));
            let style = match self.roll(5) {
                0 => TextStyle::Bold,
                1 => TextStyle::Italic,
                2 => TextStyle::Strikethrough,
                3 => TextStyle::Code,
                _ => TextStyle::Link("a".into()),
            };
            styles.push(StyledRange {
                range: a.min(b)..a.max(b),
                style,
            });
        }
        RichText::with_styles(text, styles)
    }
}

/// The TeX of the formulas, whatever signs stand around them.
fn tex(document: &BlockDocument) -> Vec<String> {
    let bare = |f: &str| {
        let f = f.trim_start_matches(['$', '(', '[', '\\']);
        f.trim_end_matches(['$', ')', ']', '\\']).to_owned()
    };
    let blocks = document.blocks().iter();
    blocks
        .flat_map(|b| match b.kind {
            BlockKind::Formula => vec![bare(b.text.text())],
            _ => set(&b.text).into_iter().map(bare).collect(),
        })
        .collect()
}

#[test]
fn ble080_random_texts_keep_their_formulas() {
    let mut dice = Dice(0x0dd5_eed1_2345_6789);
    let mut formulas = 0;
    for round in 0..20_000 {
        let kind = match dice.roll(5) {
            0 => BlockKind::Bullet,
            1 => BlockKind::Heading(2),
            2 => BlockKind::Quote,
            _ => BlockKind::Paragraph,
        };
        let start = BlockDocument::new([(kind, 0, dice.text())]);
        let first = start.to_markdown();
        let once = read_blocks(&first);
        assert_eq!(
            tex(&start),
            tex(&once.document),
            "round {round}\n{:?}\n{first}",
            start.blocks()[0].text.text()
        );
        formulas += tex(&start).len();
        let second = once.document.to_markdown();
        let twice = read_blocks(&second).document;
        assert_eq!(tex(&once.document), tex(&twice), "round {round}\n{second}");
        // Beside a `_` the dollar signs of a formula become others.
        if second.contains("\\(") {
            continue;
        }
        assert_eq!(
            once.document, twice,
            "round {round}\n{first}\n-----\n{second}"
        );
    }
    assert!(formulas > 5_000, "{formulas}");
}
