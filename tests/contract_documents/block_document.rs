//! `block-editor@v1`, the document of blocks: `BLE-002` to `BLE-004`, `BLE-016`, `BLE-023`, `BLE-050`,
//! `BLE-070`.

use std::ops::Range;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::{
    BlockDocument, BlockKind, BlockLimits, BlockTable, CellAlign, DEEPEST, RichText, StyledRange,
    TextStyle,
};
use rune_kit_extended::view::editor::read_blocks;

use crate::common::limit;

/// A document of these blocks.
fn of(blocks: &[(BlockKind, u8, &str)]) -> BlockDocument {
    let all = blocks.iter();
    BlockDocument::new(all.map(|(kind, depth, text)| (kind.clone(), *depth, RichText::new(*text))))
}

/// A document of one block.
fn one(kind: BlockKind, text: RichText) -> BlockDocument {
    BlockDocument::new([(kind, 0, text)])
}

fn styled(text: &str, styles: &[(Range<usize>, TextStyle)]) -> RichText {
    let styles = styles.iter().cloned();
    RichText::with_styles(
        text,
        styles
            .map(|(range, style)| StyledRange { range, style })
            .collect(),
    )
}

/// Every kind that holds words of its own.
fn kinds() -> Vec<BlockKind> {
    vec![
        BlockKind::Paragraph,
        BlockKind::Heading(1),
        BlockKind::Heading(2),
        BlockKind::Heading(6),
        BlockKind::Bullet,
        BlockKind::Numbered,
        BlockKind::Task(false),
        BlockKind::Task(true),
        BlockKind::Quote,
    ]
}

/// The document that its own Markdown gives, and whether something was simplified.
fn again(document: &BlockDocument) -> (BlockDocument, bool) {
    let read = read_blocks(&document.to_markdown());
    (read.document, read.simplified)
}

fn same(document: &BlockDocument) {
    let (read, simplified) = again(document);
    assert!(
        read == *document && !simplified,
        "{:?} gives {:?}\n{}",
        plain(document),
        plain(&read),
        document.to_markdown()
    );
}

fn plain(document: &BlockDocument) -> Vec<(u8, String)> {
    let all = document.blocks().iter();
    all.map(|b| (b.depth, b.text.text().to_owned())).collect()
}

/// The levels obey the rule: only items have one, at most one below the item above and at most `DEEPEST`.
fn levels_are_right(document: &BlockDocument) {
    let mut above = None;
    for block in document.blocks() {
        if block.kind.is_item() {
            let most = above.map_or(0, |depth: u8| (depth + 1).min(DEEPEST));
            assert!(block.depth <= most, "{:?}", plain(document));
            above = Some(block.depth);
        } else {
            assert_eq!(block.depth, 0);
        }
    }
}

/// `BLE-002`: each block has an identity of its own, its kind, its level and its words.
#[test]
fn ble002_a_document_is_a_row_of_blocks() {
    let document = of(&[
        (BlockKind::Heading(1), 0, "Title"),
        (BlockKind::Bullet, 0, "one"),
        (BlockKind::Bullet, 1, "below"),
        (BlockKind::Paragraph, 0, "words"),
    ]);
    let blocks = document.blocks();
    assert_eq!(blocks.len(), 4);
    assert!(blocks[0].kind == BlockKind::Heading(1));
    assert_eq!(blocks[2].depth, 1);
    assert_eq!(blocks[3].text.text(), "words");
    for (n, block) in blocks.iter().enumerate() {
        assert_eq!(document.position(block.id), Some(n));
        assert_eq!(
            document.get(block.id).map(|b| b.text.text()),
            Some(block.text.text())
        );
    }
}

/// `BLE-002`: only items have a level, at most one below the item above and at most `DEEPEST`, which is 6,
/// whatever the host gives.
#[test]
fn ble002_levels_have_a_rule() {
    assert_eq!(DEEPEST, 6);
    let all = [
        BlockKind::Bullet,
        BlockKind::Numbered,
        BlockKind::Task(false),
        BlockKind::Paragraph,
        BlockKind::Quote,
    ];
    for first in &all {
        for second in &all {
            for (a, b) in [(0, 2), (3, 1), (9, 200), (1, 1)] {
                let blocks = [
                    (first.clone(), a, "one"),
                    (second.clone(), b, "two"),
                    (first.clone(), b, "three"),
                ];
                levels_are_right(&of(&blocks));
            }
        }
    }
    let stairs: Vec<(BlockKind, u8, &str)> =
        (0..10).map(|n| (BlockKind::Bullet, n, "step")).collect();
    let mut document = of(&stairs);
    levels_are_right(&document);
    assert_eq!(document.blocks()[6].depth, 6);
    let ids: Vec<_> = document.blocks().iter().map(|b| b.id).collect();
    for id in &ids {
        document.indent(*id, false);
        levels_are_right(&document);
    }
    document.set_kind(ids[3], BlockKind::Paragraph);
    levels_are_right(&document);
    document.indent(ids[1], true);
    levels_are_right(&document);
    document.remove(ids[0]);
    levels_are_right(&document);
}

/// `BLE-003`: words that look like signs of Markdown stay words in every kind of block.
#[test]
fn ble003_words_that_look_like_signs_stay_words() {
    let texts = [
        "plain words",
        "a*b*c *d* **e** ***f***",
        "a_b_c _d_ __e__",
        "~~gone~~ ~x~ ~",
        "# no heading",
        "- no item",
        "+ no item",
        "* no item",
        "1. no item",
        "1) no item",
        "> no quote",
        "[ ] no task",
        "[x] no task",
        "---",
        "***",
        "===",
        "one\n---",
        "one\n===",
        "one\n- two",
        "one\n1. two",
        "one\n> two",
        "one\n# two",
        "one\ntwo",
        "```",
        "~~~",
        "`code` and ``more`` `",
        "[words](https://x.org)",
        "![words](https://x.org)",
        "[words][ref] [words]",
        "[words]: https://x.org",
        "<b>bold</b> <!-- x --> <br>",
        "<https://x.org>",
        "&amp; &#65; & &nbsp;",
        "back\\slash \\* \\\\ \\",
        "| a | b |\n|---|---|\n| c | d |",
        "a | b",
        "$5 and $6",
        "@ada mention:ada",
        "Grüße 漢字 🙂",
        "(a) \"b\" 'c' {d} ^e^ =f= :g:",
    ];
    for kind in kinds() {
        for text in texts {
            same(&one(kind.clone(), RichText::new(text)));
        }
    }
    for text in texts.iter().filter(|text| !text.contains('\n')) {
        let table = BlockTable::new(vec![
            vec![RichText::new(*text), RichText::new("head")],
            vec![RichText::new("cell"), RichText::new(*text)],
        ]);
        same(&one(BlockKind::Table(table), RichText::new("")));
        let address = "https://x.org/a(b)c".to_owned();
        same(&one(BlockKind::Image { address }, RichText::new(*text)));
    }
}

/// `BLE-003`: every two kinds of block beside each other, and each with a third between, stay as they are.
#[test]
fn ble003_neighbours_stay_apart() {
    let table = BlockTable::new(vec![
        vec![RichText::new("a"), RichText::new("b"), RichText::new("c")],
        vec![RichText::new("1"), RichText::new(""), RichText::new("3")],
    ])
    .aligned(&[CellAlign::Start, CellAlign::Center, CellAlign::End]);
    let mut all = kinds();
    all.push(BlockKind::Code {
        language: "rust".into(),
    });
    all.push(BlockKind::Divider);
    all.push(BlockKind::Table(table));
    all.push(BlockKind::Image {
        address: "a.png".into(),
    });
    let words = |kind: &BlockKind, words: &'static str| {
        if kind.has_text() || matches!(kind, BlockKind::Image { .. }) {
            words
        } else {
            ""
        }
    };
    for first in &all {
        for second in &all {
            for third in &all {
                same(&of(&[
                    (first.clone(), 0, words(first, "one")),
                    (second.clone(), 1, words(second, "two")),
                    (third.clone(), 2, words(third, "three")),
                ]));
            }
        }
    }
}

/// `BLE-003`: headings, items and quotes without words, and code with its own signs, lines and language, stay.
#[test]
fn ble003_empty_blocks_and_code_stay() {
    for kind in kinds() {
        if kind == BlockKind::Paragraph {
            continue;
        }
        same(&of(&[
            (kind.clone(), 0, "one"),
            (kind.clone(), 0, ""),
            (kind.clone(), 0, "three"),
        ]));
    }
    for text in [
        "let a = 1;",
        "```\ninner\n```",
        "~~~\n````",
        "  two\n\n    four",
        "# *x* <b> &amp; \\",
    ] {
        for language in ["", "rust", "c++"] {
            let language = language.to_owned();
            same(&one(BlockKind::Code { language }, RichText::new(text)));
        }
    }
}

/// `BLE-003`: every style stays on its words: within a word, beside each other, in each other, and across.
#[test]
fn ble003_styles_stay_on_their_words() {
    use TextStyle::{Bold, Code, Italic, Link, Mention, Strikethrough};
    let link = |to: &str| Link(to.to_owned());
    let all = [
        styled("one two three", &[(4..7, Bold)]),
        styled("one two three", &[(4..7, Italic)]),
        styled("one two three", &[(4..7, Strikethrough)]),
        styled("one two three", &[(4..7, Code)]),
        styled(
            "one two three",
            &[(4..7, link("https://x.org/a?b=c&d=(e)"))],
        ),
        styled("one two three", &[(4..7, link("https://x.org/a b"))]),
        styled("one two three", &[(0..13, Bold), (4..7, Italic)]),
        styled("one two three", &[(0..7, Bold), (4..13, Italic)]),
        styled("one two three", &[(0..3, Bold), (4..7, Italic)]),
        styled("onetwothree", &[(3..6, Bold)]),
        styled("onetwothree", &[(3..6, Italic)]),
        styled(
            "onetwothree",
            &[(0..3, Bold), (3..6, Italic), (6..11, Strikethrough)],
        ),
        styled("say (two) now", &[(4..9, Bold)]),
        styled(
            "one two three",
            &[(0..13, link("https://x.org")), (4..7, Bold), (8..13, Code)],
        ),
        styled("a * b", &[(0..5, Bold)]),
        styled("a ` b", &[(0..5, Code)]),
        styled("one\ntwo", &[(0..7, Bold)]),
        styled(
            "hi Ada and Ada",
            &[
                (3..6, Mention(Id::new("ada/1"))),
                (11..14, Mention(Id::new("ada 2"))),
            ],
        ),
    ];
    for text in all {
        for kind in kinds() {
            same(&one(kind, text.clone()));
        }
        if !text.text().contains('\n') {
            let row = vec![text.clone(), RichText::new("x")];
            let table = BlockTable::new(vec![row.clone(), row]);
            same(&one(BlockKind::Table(table), RichText::new("")));
        }
    }
}

/// `BLE-003`: a name is written as a link with the scheme `mention:`, as the catalog says.
#[test]
fn ble003_a_name_is_a_link_with_its_own_scheme() {
    assert_eq!(rune_kit_extended::model::editor::MENTION, "mention:");
    let text = styled("hi Ada", &[(3..6, TextStyle::Mention(Id::new("ada")))]);
    let written = one(BlockKind::Paragraph, text).to_markdown();
    assert!(written.contains("[Ada](mention:ada)"), "{written}");
}

/// `BLE-004`: what blocks cannot say stays as words, and the reader says so.
#[test]
fn ble004_what_blocks_cannot_say_stays_as_words() {
    let all_words = |markdown: &str| {
        let read = read_blocks(markdown);
        assert!(read.simplified, "{markdown}");
        let words = plain(&read.document).into_iter().map(|(_, text)| text);
        words.collect::<Vec<_>>().join("\n")
    };
    assert!(all_words("a <b>bold</b> word").contains("<b>bold</b>"));
    assert!(all_words("<div>\nwords\n</div>").contains("words"));
    assert!(all_words("> - item in a quote").contains("item in a quote"));
    assert!(all_words("- item\n\n      code in an item\n").contains("code in an item"));
    let unused = all_words("words\n\n[place]: https://x.org/unused\n");
    assert!(unused.contains("place") && unused.contains("https://x.org/unused"));
}

/// `BLE-004`: titles of links and the first number of a list go, and the reader says so.
#[test]
fn ble004_titles_and_first_numbers_go() {
    let read = read_blocks("[page](https://x.org \"The title\")");
    assert!(read.simplified);
    assert!(!read.document.to_markdown().contains("The title"));
    let style = &read.document.blocks()[0].text.styles()[0].style;
    assert!(*style == TextStyle::Link("https://x.org".into()));
    let read = read_blocks("7. one\n8. two\n");
    assert!(read.simplified);
    assert!(
        read.document
            == of(&[
                (BlockKind::Numbered, 0, "one"),
                (BlockKind::Numbered, 0, "two")
            ])
    );
}

/// `BLE-004`: what blocks can say is read without a notice.
#[test]
fn ble004_what_blocks_can_say_gives_no_notice() {
    let markdown = "# Title\n\nSome **bold** [page][p].\n\n- one\n  1. two\n\n- [x] done\n\n> quote\n\n\
                    ```rust\nlet a;\n```\n\n---\n\n| a | b |\n|:--|--:|\n| 1 | 2 |\n\n[p]: https://x.org\n";
    let read = read_blocks(markdown);
    assert!(!read.simplified);
    let text = &read.document.blocks()[1].text;
    assert_eq!(text.text(), "Some bold page.");
    let styles: Vec<&TextStyle> = text.styles().iter().map(|s| &s.style).collect();
    assert!(styles.contains(&&TextStyle::Link("https://x.org".into())));
    assert!(styles.contains(&&TextStyle::Bold));
}

/// `BLE-016`: an item moves with the items below it, and a copy of it too.
#[test]
fn ble016_an_item_moves_with_what_belongs_to_it() {
    let list = [
        (BlockKind::Bullet, 0, "a"),
        (BlockKind::Bullet, 1, "a1"),
        (BlockKind::Bullet, 2, "a2"),
        (BlockKind::Bullet, 0, "b"),
        (BlockKind::Bullet, 1, "b1"),
    ];
    let words = |document: &BlockDocument| -> Vec<String> {
        plain(document).into_iter().map(|(_, text)| text).collect()
    };
    let mut document = of(&list);
    let first = document.blocks()[0].id;
    assert!(document.shift(first, false).is_some());
    assert_eq!(words(&document), ["b", "b1", "a", "a1", "a2"]);
    levels_are_right(&document);
    assert!(document.shift(first, false).is_none(), "it is the last one");
    assert!(document.shift(first, true).is_some());
    assert!(document == of(&list));
    assert!(document.duplicate(first).is_some());
    assert_eq!(
        words(&document),
        ["a", "a1", "a2", "a", "a1", "a2", "b", "b1"]
    );
    let mut ids: Vec<u64> = document.blocks().iter().map(|b| b.id.0).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 8, "a copy has identities of its own");
}

/// `BLE-023`: rows and columns come and go; the last row and the last column stay.
#[test]
fn ble023_the_last_row_and_column_stay() {
    let cell = |t: &BlockTable, r, c| t.cell(r, c).map(|text| text.text().to_owned());
    let mut table = BlockTable::new(vec![
        vec![RichText::new("a"), RichText::new("b")],
        vec![RichText::new("1"), RichText::new("2")],
    ]);
    table.insert_row(1);
    table.insert_column(1);
    assert_eq!((table.rows(), table.columns()), (3, 3));
    assert_eq!(cell(&table, 0, 2).as_deref(), Some("b"));
    assert_eq!(cell(&table, 1, 1).as_deref(), Some(""));
    assert_eq!(cell(&table, 2, 0).as_deref(), Some("1"));
    table.set_align(2, CellAlign::End);
    assert!(table.align(2) == CellAlign::End);
    assert!(table.remove_column(1) && table.remove_row(1));
    assert!(
        table.align(1) == CellAlign::End,
        "the column keeps its side"
    );
    assert!(table.remove_column(0) && table.remove_row(1));
    assert!(!table.remove_column(0) && !table.remove_row(0));
    assert_eq!((table.rows(), table.columns()), (1, 1));
}

fn limits(blocks: usize, text_bytes: usize, table_cells: usize) -> BlockLimits {
    BlockLimits {
        blocks,
        text_bytes,
        table_cells,
    }
}

/// `BLE-050`: the limits of the catalog, each exactly and one above.
#[test]
fn ble050_each_limit_holds_exactly() {
    let normal = BlockLimits::default();
    assert_eq!(
        (normal.blocks, normal.text_bytes, normal.table_cells),
        (2_000, 1_048_576, 1_000)
    );
    let rows = |n: usize| {
        let all = vec![(BlockKind::Paragraph, 0, "x"); n];
        of(&all)
    };
    assert!(rows(2_000).check(&normal).is_ok());
    assert_eq!(limit(rows(2_001).check(&normal)), "blocks");
    let table = |columns, rows| {
        one(
            BlockKind::Table(BlockTable::empty(columns, rows)),
            RichText::new(""),
        )
    };
    assert!(table(10, 100).check(&normal).is_ok());
    assert_eq!(limit(table(7, 143).check(&normal)), "table_cells");
    let text = of(&[
        (BlockKind::Paragraph, 0, "abcd"),
        (BlockKind::Quote, 0, "ä"),
    ]);
    assert!(text.check(&limits(9, 6, 9)).is_ok());
    assert_eq!(limit(text.check(&limits(9, 5, 9))), "text_bytes");
}

/// `BLE-050`: addresses, identities and names of languages count as text. Each document has four bytes of
/// words and ten bytes of the other.
#[test]
fn ble050_addresses_and_names_count_as_text() {
    let ten = "0123456789";
    let language = ten.to_owned();
    let address = ten.to_owned();
    for document in [
        one(
            BlockKind::Paragraph,
            styled("abcd", &[(0..4, TextStyle::Link(ten.into()))]),
        ),
        one(
            BlockKind::Paragraph,
            styled("abcd", &[(0..4, TextStyle::Mention(Id::new(ten)))]),
        ),
        one(BlockKind::Code { language }, RichText::new("abcd")),
        one(BlockKind::Image { address }, RichText::new("abcd")),
        one(
            BlockKind::Table(BlockTable::new(vec![vec![RichText::new("abcd0123456789")]])),
            RichText::new(""),
        ),
    ] {
        assert!(document.check(&limits(9, 14, 9)).is_ok());
        assert_eq!(limit(document.check(&limits(9, 13, 9))), "text_bytes");
    }
}

/// `BLE-050`: a text that takes the layout too much work is refused: 200,000 letters in one line, where
/// code may have 75,000, or 5,000 joined marks.
#[test]
fn ble050_a_text_that_costs_too_much_is_refused() {
    let normal = BlockLimits::default();
    for text in ["ä".repeat(200_000), "\u{20d0}".repeat(5_000)] {
        let document = one(BlockKind::Paragraph, RichText::new(text.clone()));
        assert_eq!(limit(document.check(&normal)), "paragraph_effort");
        let table = BlockTable::new(vec![vec![RichText::new(text)]]);
        let document = one(BlockKind::Table(table), RichText::new(""));
        assert_eq!(limit(document.check(&normal)), "paragraph_effort");
    }
}

/// `BLE-070`: the debug output of a document holds no text, no address and no identity.
#[test]
fn ble070_a_document_shows_no_text_in_its_debug_output() {
    let address = "topsecret".to_owned();
    let text = styled(
        "topsecret",
        &[
            (0..3, TextStyle::Link("topsecret".into())),
            (3..9, TextStyle::Mention(Id::new("topsecret"))),
        ],
    );
    let table = BlockTable::new(vec![vec![text.clone()]]);
    let language = "topsecret".to_owned();
    let document = BlockDocument::new([
        (BlockKind::Paragraph, 0, text.clone()),
        (BlockKind::Image { address }, 0, text.clone()),
        (BlockKind::Code { language }, 0, RichText::new("topsecret")),
        (BlockKind::Table(table), 0, RichText::new("")),
    ]);
    assert!(!format!("{document:?} {text:?}").contains("topsecret"));
    for block in document.blocks() {
        for range in block.text.styles() {
            assert!(!format!("{:?}", range.style).contains("topsecret"));
        }
    }
}
