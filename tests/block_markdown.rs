//! `block-editor`: a document of blocks and its Markdown are the same document.
#![cfg(feature = "editors")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::{
    BlockDocument, BlockKind, BlockTable, CellAlign, RichText, StyledRange, TextStyle,
};
use rune_kit_extended::view::editor::read_blocks;

/// A small source of numbers that gives the same ones each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }

    fn text(&mut self, line_breaks: bool) -> RichText {
        const PARTS: &[&str] = &[
            "a",
            "Wort",
            " ",
            " ",
            "*",
            "_",
            "**",
            "~~",
            "~",
            "`",
            "``",
            "[",
            "]",
            "(",
            ")",
            "<",
            ">",
            "&",
            "&amp;",
            "&#42;",
            "#",
            "# ",
            "-",
            "- ",
            "+ ",
            "1.",
            "1. ",
            "2) ",
            "|",
            "\\",
            "!",
            "ä",
            "😀",
            ".",
            "\"",
            "=",
            "---",
            "```",
            "snake_case",
            "http://a.b/?c=d&e",
            "<br>",
            ":",
            "$",
            "\u{a0}",
            "“",
            "x",
            "日本",
            "e\u{301}",
            "[ ] ",
            "[x]: y",
            "\n",
            "\n",
        ];
        let mut text = String::new();
        for _ in 0..self.roll(9) {
            let part = PARTS[self.roll(PARTS.len())];
            if part != "\n" || line_breaks {
                text.push_str(part);
            }
        }
        let mut styles = Vec::new();
        for _ in 0..self.roll(5) {
            let (a, b) = (self.roll(text.len() + 1), self.roll(text.len() + 1));
            let style = match self.roll(6) {
                0 => TextStyle::Bold,
                1 => TextStyle::Italic,
                2 => TextStyle::Strikethrough,
                3 => TextStyle::Code,
                4 => TextStyle::Link(
                    ["https://a.b/c_d", "x (y) <z>", "a&amp;b\\"][self.roll(3)].into(),
                ),
                _ => TextStyle::Mention(Id::new(["ben", "a b/c%"][self.roll(2)])),
            };
            styles.push(StyledRange {
                range: a.min(b)..a.max(b),
                style,
            });
        }
        RichText::with_styles(text, styles)
    }

    fn block(&mut self) -> (BlockKind, u8, RichText) {
        let depth = u8::try_from(self.roll(4)).unwrap_or(0);
        let kind = match self.roll(12) {
            0..=2 => BlockKind::Paragraph,
            3 => BlockKind::Heading(u8::try_from(self.roll(6)).unwrap_or(0) + 1),
            4 | 5 => BlockKind::Bullet,
            6 => BlockKind::Numbered,
            7 => BlockKind::Task(self.roll(2) == 0),
            8 => BlockKind::Quote,
            9 => BlockKind::Code {
                language: ["", "rust", "c++"][self.roll(3)].into(),
            },
            10 => match self.roll(2) {
                0 => BlockKind::Divider,
                _ => BlockKind::Image {
                    address: ["", "bild.png", "a b(c).png"][self.roll(3)].into(),
                },
            },
            _ => {
                let columns = self.roll(3) + 1;
                let row = |dice: &mut Dice| (0..columns).map(|_| dice.text(false)).collect();
                let rows = (0..self.roll(3) + 1).map(|_| row(self)).collect();
                let align = [CellAlign::End, CellAlign::Center, CellAlign::Start];
                BlockKind::Table(BlockTable::new(rows).aligned(&align))
            }
        };
        let text = self.text(true);
        (kind, depth, text)
    }
}

/// The letters of all blocks and cells with their styles, without spaces.
fn letters(document: &BlockDocument) -> Vec<Vec<(char, Vec<String>)>> {
    let of = |text: &RichText| -> Vec<(char, Vec<String>)> {
        let seen = |c: &(usize, char)| !c.1.is_whitespace();
        let styles = |at: usize| {
            let on = text.styles().iter().filter(|s| s.range.contains(&at));
            let mut names: Vec<_> = on
                .map(|s| match &s.style {
                    TextStyle::Link(address) => format!("Link {address}"),
                    TextStyle::Mention(id) => format!("Mention {id}"),
                    other => format!("{other:?}"),
                })
                .collect();
            names.sort();
            names
        };
        let letters = text.text().char_indices().filter(seen);
        letters.map(|(at, c)| (c, styles(at))).collect()
    };
    let mut out = Vec::new();
    for block in document.blocks() {
        out.push(of(&block.text));
        if let BlockKind::Table(t) = &block.kind {
            for row in 0..t.rows() {
                out.extend((0..t.columns()).filter_map(|c| t.cell(row, c)).map(of));
            }
        }
    }
    out.retain(|t| !t.is_empty());
    out
}

/// Whether a text holds a formula, in which no other style stands.
#[cfg(feature = "math")]
fn has_formulas(document: &BlockDocument) -> bool {
    document.blocks().iter().any(|block| {
        let cells = match &block.kind {
            BlockKind::Table(t) => {
                let places = (0..t.rows()).flat_map(|r| (0..t.columns()).map(move |c| (r, c)));
                places.filter_map(|(r, c)| t.cell(r, c)).collect()
            }
            _ => vec![&block.text],
        };
        cells.iter().any(|text| !text.formulas().is_empty())
    })
}

#[cfg(not(feature = "math"))]
fn has_formulas(_: &BlockDocument) -> bool {
    false
}

/// With formulas a backslash before a dollar sign says that it is one, and goes if nothing else
/// needs it; `formula_blocks.rs` looks at those.
fn without_signs(mut letters: Vec<Vec<(char, Vec<String>)>>) -> Vec<Vec<(char, Vec<String>)>> {
    if cfg!(feature = "math") {
        for text in &mut letters {
            text.retain(|(c, _)| *c != '\\');
        }
        letters.retain(|text| !text.is_empty());
    }
    letters
}

#[test]
fn a_document_that_was_read_is_written_and_read_the_same() {
    let mut dice = Dice(0x5eed_1234_9876_4321);
    for round in 0..20_000 {
        let count = dice.roll(5) + 1;
        let start = BlockDocument::new((0..count).map(|_| dice.block()).collect::<Vec<_>>());
        let first = start.to_markdown();
        let once = read_blocks(&first);
        let second = once.document.to_markdown();
        let twice = read_blocks(&second);
        assert_eq!(
            letters(&once.document),
            letters(&twice.document),
            "round {round}\n{first}\n-----\n{second}"
        );
        assert!(!once.simplified, "round {round}\n{first}");
        // Every letter keeps its style. The text `]:` may lose the look of code in a link.
        if !first.contains("]:") && !first.contains("&#93;:") && !has_formulas(&start) {
            assert_eq!(
                without_signs(letters(&start)),
                without_signs(letters(&once.document)),
                "round {round}\n{first}"
            );
        }
        // So are kinds and levels.
        let shape = |d: &BlockDocument| -> Vec<(BlockKind, u8)> {
            let kept = d
                .blocks()
                .iter()
                .filter(|b| b.kind != BlockKind::Paragraph || !b.text.text().trim().is_empty());
            let table = |k: &BlockKind| match k {
                BlockKind::Table(t) => {
                    let align: Vec<_> = (0..t.columns()).map(|c| t.align(c)).collect();
                    BlockKind::Table(BlockTable::empty(t.columns(), t.rows()).aligned(&align))
                }
                other => other.clone(),
            };
            kept.map(|b| (table(&b.kind), b.depth)).collect()
        };
        assert_eq!(
            shape(&start),
            shape(&once.document),
            "round {round}\n{first}"
        );
    }
}

#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn ble003_many_styles_are_written_quickly() {
    let part = [
        "**a** b ",
        "**a _b_** `c` ~~d~~ ",
        "[a](b) **c** ",
        "**a**\\\n",
    ];
    for part in part {
        let text = part.repeat(20_000);
        let document = read_blocks(&text).document;
        let start = std::time::Instant::now();
        let written = document.to_markdown();
        assert!(
            start.elapsed().as_secs() < 5,
            "{part}: {:?}",
            start.elapsed()
        );
        println!("{:?}", start.elapsed());
        assert_eq!(read_blocks(&written).document.to_markdown(), written);
    }
}

/// The words of all blocks.
fn words(markdown: &str) -> (Vec<String>, bool) {
    let read = read_blocks(markdown);
    let blocks = read.document.blocks().iter();
    let words = blocks.map(|b| b.text.text().to_owned()).collect();
    (words, read.simplified)
}

#[test]
fn ble004_words_that_look_like_an_address_of_a_link_stay() {
    for (text, now) in [
        ("[Todo]: Fix\n\nfoo", vec!["[Todo]: Fix", "foo"]),
        ("foo\n\n[Todo]: Fix", vec!["foo", "[Todo]: Fix"]),
        (
            "a\n\n[b]: c\n[d]: e\n\nf",
            vec!["a", "[b]: c", "[d]: e", "f"],
        ),
        ("a\n\n\r[b]: c\n", vec!["a", "[b]: c"]),
        ("[a]:\r\nb\r\n\r\nd", vec!["[a]: b", "d"]),
        ("- [Todo]: Fix\n- b", vec!["[Todo]: Fix", "b"]),
        ("> [Todo]: Fix\n>\n> b", vec!["[Todo]: Fix", "b"]),
        ("[a]: b\n[a]: c\n\n[a]", vec!["[a]: c", "a"]),
        ("[a]:\n  b\n  'c'\n\nd", vec!["[a]: b 'c'", "d"]),
    ] {
        let (found, simplified) = words(text);
        assert_eq!(found, now, "{text}");
        assert!(simplified, "{text}");
        let written = read_blocks(text).document.to_markdown();
        assert_eq!(words(&written), (found, false), "{text}\n{written}");
    }
    let (found, simplified) = words("[The a]\n\n[the  A]: b");
    assert_eq!((found, simplified), (vec!["The a".to_owned()], false));
}

#[test]
fn ble004_numbers_and_titles_that_go_are_said() {
    assert!(words("5. a").1 && !words("1. a").1);
    assert!(words("[a](b 'c')").1 && !words("[a](b)").1);
    assert!(words("![a](b 'c')").1);
}

#[test]
fn ble003_blank_lines_of_code_in_a_list_do_not_grow() {
    let code = BlockKind::Code {
        language: String::new(),
    };
    let start = BlockDocument::new([
        (BlockKind::Bullet, 0, "a".into()),
        (code, 1, "b\n\t \nc".into()),
    ]);
    let once = start.to_markdown();
    let twice = read_blocks(&once).document.to_markdown();
    assert_eq!(once, twice);
}
