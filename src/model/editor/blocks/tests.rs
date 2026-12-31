//! Tests of the document of blocks.

use std::collections::BTreeSet;

use super::super::change::TextChange;
use super::super::rich::{RichText, StyledRange, TextStyle};
use super::*;

/// A document from lines such as `- a` or `  1. b`, two spaces for each level.
fn doc(lines: &[&str]) -> BlockDocument {
    BlockDocument::new(lines.iter().map(|line| {
        let text = line.trim_start();
        let depth = u8::try_from((line.len() - text.len()) / 2).unwrap_or(0);
        let kinds = [
            ("- [ ] ", BlockKind::Task(false)),
            ("- [x] ", BlockKind::Task(true)),
            ("- ", BlockKind::Bullet),
            ("1. ", BlockKind::Numbered),
            ("# ", BlockKind::Heading(1)),
            ("> ", BlockKind::Quote),
            ("---", BlockKind::Divider),
            ("|", BlockKind::Table(BlockTable::empty(2, 1))),
        ];
        let kind = kinds.into_iter().find(|(sign, _)| text.starts_with(sign));
        let (sign, kind) = kind.unwrap_or(("", BlockKind::Paragraph));
        (kind, depth, RichText::new(&text[sign.len()..]))
    }))
}

fn id(document: &BlockDocument, at: usize) -> BlockId {
    document.blocks()[at].id
}

/// The document as the lines that `doc` takes, and the caret as block and byte.
fn lines(document: &BlockDocument) -> Vec<String> {
    let line = |b: &std::sync::Arc<DocumentBlock>| {
        let sign = match b.kind {
            BlockKind::Task(false) => "- [ ] ",
            BlockKind::Task(true) => "- [x] ",
            BlockKind::Bullet => "- ",
            BlockKind::Numbered => "1. ",
            BlockKind::Heading(_) => "# ",
            BlockKind::Quote => "> ",
            BlockKind::Divider => "---",
            BlockKind::Table(_) => "|",
            _ => "",
        };
        format!("{}{sign}{}", "  ".repeat(b.depth.into()), b.text.text())
    };
    document.blocks().iter().map(line).collect()
}

fn caret(document: &BlockDocument, place: Option<BlockPlace>) -> Option<(usize, usize)> {
    place.map(|p| (document.position(p.block).unwrap_or(usize::MAX), p.at))
}

#[test]
fn enter_parts_a_block_and_goes_on_in_its_kind() {
    let mut d = doc(&["- [x] one two"]);
    let place = d.split(id(&d, 0), 3, 4);
    assert_eq!(lines(&d), ["- [x] one", "- [ ] two"]);
    assert_eq!(caret(&d, place), Some((1, 0)));

    let mut d = doc(&["# Title"]);
    let place = d.split(id(&d, 0), 5, 5);
    assert_eq!(lines(&d), ["# Title", ""]);
    assert_eq!(caret(&d, place), Some((1, 0)));

    // Room above keeps the words, and with them what hangs on them, in their block.
    let mut d = doc(&["# Title"]);
    let title = id(&d, 0);
    let place = d.split(title, 0, 0);
    assert_eq!(lines(&d), ["", "# Title"]);
    assert_eq!(place.map(|p| p.block), Some(title));
}

#[test]
fn enter_in_an_empty_item_leaves_the_list_step_by_step() {
    let mut d = doc(&["- a", "  - "]);
    let last = id(&d, 1);
    d.split(last, 0, 0);
    assert_eq!(lines(&d), ["- a", "- "]);
    d.split(last, 0, 0);
    assert_eq!(lines(&d), ["- a", ""]);
}

#[test]
fn backspace_takes_the_kind_and_then_joins() {
    let mut d = doc(&["one", "- two"]);
    let two = id(&d, 1);
    d.join_back(two);
    assert_eq!(lines(&d), ["one", "two"]);
    let place = d.join_back(two);
    assert_eq!(lines(&d), ["onetwo"]);
    assert_eq!(caret(&d, place), Some((0, 3)));
    assert_eq!(d.join_back(id(&d, 0)), None);
}

#[test]
fn a_table_never_goes_by_backspace() {
    let mut d = doc(&["|", "x"]);
    assert_eq!(d.join_back(id(&d, 1)), None);
    let mut d = doc(&["|", ""]);
    let place = d.join_back(id(&d, 1));
    assert_eq!(lines(&d), ["|"]);
    assert_eq!(caret(&d, place).map(|p| p.0), Some(0));
}

#[test]
fn items_move_with_what_belongs_to_them() {
    let mut d = doc(&["- a", "- b", "  - c", "- d"]);
    let b = id(&d, 1);
    d.indent(b, false);
    assert_eq!(lines(&d), ["- a", "  - b", "    - c", "- d"]);
    assert_eq!(d.indent(b, false), None, "no item above to belong to");
    d.indent(b, true);
    d.shift(b, true);
    assert_eq!(lines(&d), ["- b", "  - c", "- a", "- d"]);
    assert_eq!(d.shift(b, true), None);
    d.shift(b, false);
    assert_eq!(lines(&d), ["- a", "- b", "  - c", "- d"]);
    d.duplicate(b);
    assert_eq!(lines(&d), ["- a", "- b", "  - c", "- b", "  - c", "- d"]);
    d.remove(b);
    assert_eq!(lines(&d), ["- a", "- c", "- b", "  - c", "- d"]);
}

#[test]
fn a_divider_leaves_a_place_to_write_on() {
    let mut d = doc(&["text"]);
    let place = d.set_kind(id(&d, 0), BlockKind::Divider);
    assert_eq!(lines(&d), ["text", "---", ""]);
    assert_eq!(caret(&d, place), Some((2, 0)));
    let mut d = doc(&[""]);
    d.set_kind(id(&d, 0), BlockKind::Divider);
    assert_eq!(lines(&d), ["---", ""]);
}

#[test]
fn a_paste_goes_on_in_the_block_and_the_rest_follows_it() {
    let mut d = doc(&["start end"]);
    let place = d.paste(id(&d, 0), 6, 6, &doc(&["one", "- two"]));
    assert_eq!(lines(&d), ["start one", "- twoend"]);
    assert_eq!(caret(&d, place), Some((1, 3)));
    let mut d = doc(&[""]);
    d.paste(id(&d, 0), 0, 0, &doc(&["# T", "|"]));
    assert_eq!(lines(&d), ["# T", "|", ""]);
}

#[test]
fn numbers_count_within_their_list() {
    let d = doc(&["1. a", "  1. b", "  1. c", "1. d", "  1. e", "x", "1. f"]);
    assert_eq!(d.numbers(), [1, 1, 2, 2, 1, 0, 1]);
}

#[test]
fn limits_name_what_is_too_large() {
    let limits = BlockLimits {
        blocks: 2,
        text_bytes: 5,
        table_cells: 3,
    };
    let limit = |d: &BlockDocument| d.check(&limits).err().map(|e| e.to_string());
    assert_eq!(limit(&doc(&["ab", "c"])), None);
    for (lines, name) in [
        (&["a", "b", "c"][..], "blocks"),
        (&["abcdef"], "text_bytes"),
        (&["|"], "table_cells"),
    ] {
        assert!(
            limit(&doc(lines)).is_some_and(|e| e.contains(name)),
            "{name}"
        );
    }
}

#[test]
fn styles_move_with_a_change_and_mentions_stay_apart() {
    let bold = |range| StyledRange {
        range,
        style: TextStyle::Bold,
    };
    let text = RichText::with_styles("one two", vec![bold(4..7)]);
    let change = TextChange {
        range: 0..3,
        insert: "a".into(),
        select: 1..1,
    };
    assert_eq!(text.changed(&change).styles(), [bold(2..5)]);
    assert!(!format!("{text:?}").contains("one"));
}

#[test]
fn letters_are_taken_back_word_by_word() {
    let mut d = doc(&[""]);
    let block = id(&d, 0);
    let mut history = BlockHistory::default();
    let mut text = String::new();
    for c in "one two".chars() {
        let mut next = text.clone();
        next.push(c);
        let Some(change) = TextChange::between(&text, &next) else {
            continue;
        };
        history.before_writing(&d, BlockPlace::new(block, text.len()), &text, &change);
        d.set_text(block, RichText::new(next.as_str()));
        text = next;
    }
    assert!(history.undo(&mut d, None).is_some());
    assert_eq!(lines(&d), ["one "]);
    history.undo(&mut d, None);
    assert_eq!(lines(&d), [""]);
    assert!(!history.can_undo());
    history.redo(&mut d, None);
    history.redo(&mut d, None);
    assert_eq!(lines(&d), ["one two"]);
}

#[test]
fn any_order_of_actions_keeps_a_whole_document_that_can_be_taken_back() {
    let mut seed = 0x1234_5678_9abc_def1_u64;
    let mut roll = move |sides: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % sides as u64).unwrap_or(0)
    };
    let start = [
        "# ä",
        "- one",
        "  - [ ] two",
        "    - ",
        "1. x",
        "",
        "> q",
        "---",
        "|",
        "end",
    ];
    for _ in 0..500 {
        let mut d = doc(&start);
        let mut history = BlockHistory::default();
        for _ in 0..40 {
            let block = id(&d, roll(d.blocks().len()));
            let (a, b) = (roll(5), roll(5));
            history.before(&d, None);
            let place = match roll(11) {
                0 => d.split(block, a, b),
                1 => d.join_back(block),
                2 => d.join_next(block),
                3 => d.indent(block, a > 2),
                4 => d.shift(block, a > 2),
                5 => d.duplicate(block),
                6 => d.remove(block),
                7 => d.paste(block, a, b, &doc(&start[a..a + b + 1])),
                8 => d.insert_below(block, BlockKind::Divider),
                9 => d.set_kind(block, d.blocks()[a.min(d.blocks().len() - 1)].kind.clone()),
                _ => d.neighbour(block, a > 2),
            };
            let ids: BTreeSet<_> = d.blocks().iter().map(|b| b.id).collect();
            assert_eq!(ids.len(), d.blocks().len());
            assert!(!ids.is_empty());
            let mut settled = d.clone();
            settled.settle();
            assert_eq!(settled, d, "levels are whole");
            if let Some(place) = place {
                let block = d.get(place.block);
                assert!(block.is_some());
                if place.cell.is_none() {
                    assert!(block.is_some_and(|b| b.text.text().is_char_boundary(place.at)));
                }
            }
            if d.blocks().len() > 60 {
                break;
            }
        }
        while history.can_undo() {
            history.undo(&mut d, None);
        }
        assert_eq!(d, doc(&start));
    }
}
