//! `co-editing@v2`, texts and documents of blocks without a window: `COE-020` to `COE-028`, `COE-034`, `COE-060`.

use rune_kit_extended::model::base::{Id, Received, Sent, Shared};
use rune_kit_extended::model::editor::{
    BlockChange, BlockDocument, BlockId, BlockKind, BlockLimits, BlockPlace, BlockTable, CellAlign,
    JointBlocks, JointText, RichDelta, RichText, StyledRange, TextChange, TextDelta, TextPart,
    TextStyle,
};
use rune_kit_extended::view::editor::BlockEditorState;

use crate::block_host::{limits, rows_of};
use crate::together::{Net, Window, has_messages_of_200, merged, same, shared};

/// Every change that replaces a range of this text, at whole letters, by one of some words.
fn all_changes(text: &str) -> Vec<TextDelta> {
    let places: Vec<usize> = (0..=text.len())
        .filter(|at| text.is_char_boundary(*at))
        .collect();
    let mut all = Vec::new();
    for (n, &start) in places.iter().enumerate() {
        for &end in &places[n..] {
            for word in ["", "x", "ÄÖ"] {
                if start == end && word.is_empty() {
                    continue;
                }
                let change = TextChange {
                    range: start..end,
                    insert: word.to_owned(),
                    select: 0..0,
                };
                all.push(TextDelta::of(&change, text));
            }
        }
    }
    all
}

/// `COE-020`: every two changes of a text with letters of one, two, three and four bytes lead to the same text in
/// either order.
#[test]
fn coe020_every_two_changes_lead_to_the_same_text() {
    let text = "aü漢🙂b";
    let all = all_changes(text);
    for one in &all {
        let after_one = one.apply(text).expect("it fits");
        for two in &all {
            let after_two = two.apply(text).expect("it fits");
            let late = two.after(one, true).expect("both are of one text");
            let early = one.after(two, false).expect("both are of one text");
            let left = late.apply(&after_one).expect("it fits");
            assert_eq!(Some(left), early.apply(&after_two), "{one:?} and {two:?}");
        }
    }
}

/// `COE-021`, CEJ1.1: what one person writes stays where another one deletes around it, and both words stay that two
/// write at one place.
#[test]
fn coe021_written_words_stay() {
    let text = "say hello now";
    let delta = |range: std::ops::Range<usize>, insert: &str| {
        let change = TextChange {
            range,
            insert: insert.to_owned(),
            select: 0..0,
        };
        TextDelta::of(&change, text)
    };
    let start = JointText::new(text, 100);
    let show = |data: &JointText| data.text().to_owned();
    for order in [[0, 1], [1, 0]] {
        let all = merged(&start, &[delta(3..13, ""), delta(6..6, "XY")], &order, show);
        assert_eq!(all, "sayXY");
        let all = merged(
            &start,
            &[delta(4..4, "one "), delta(4..4, "two ")],
            &order,
            show,
        );
        assert!(
            all == "say one two hello now" || all == "say two one hello now",
            "{all}"
        );
        let all = merged(&start, &[delta(4..9, "A"), delta(4..9, "B")], &order, show);
        assert!(all == "say AB now" || all == "say BA now", "{all}");
    }
}

/// `COE-022`: a change that does not fit the text changes nothing.
#[test]
fn coe022_a_change_that_does_not_fit_changes_nothing() {
    use TextPart::{Cut, Keep, Put};
    for parts in [
        vec![Keep(9)],
        vec![Cut(9), Put("x".into())],
        vec![Keep(2), Cut(1), Keep(1)],
        vec![Keep(usize::MAX), Keep(usize::MAX), Put("x".into())],
    ] {
        let delta = TextDelta::new(parts);
        assert!(delta.apply("aüb").is_none(), "{delta:?}");
        let mut window = Shared::new(Id::new("w"), JointText::new("aüb", 100));
        assert!(!window.change(delta.clone(), false));
        assert_eq!(window.data().text(), "aüb");
        let message = Sent {
            site: Id::new("stranger"),
            number: 1,
            base: 0,
            changes: vec![delta],
        };
        let _ = window.receive(message);
        assert_eq!(window.data().text(), "aüb");
    }
}

/// `COE-010`, `COE-023`, CEJ3.2: three writers whose messages come slowly get the same text. The order is a fixed pattern.
#[test]
fn coe023_three_writers_get_the_same_text() {
    for pattern in 1..30_usize {
        let mut net = shared(&JointText::new("Grüße 漢字", 10_000), 3);
        for step in 0..80_usize {
            let window = (step * pattern + step / 5) % 3;
            let text = net.windows[window].data().text().to_owned();
            let places: Vec<usize> = (0..=text.len())
                .filter(|at| text.is_char_boundary(*at))
                .collect();
            let start = (step * 7 + pattern) % places.len();
            let end = (start + step % 4).min(places.len() - 1);
            let word = ["a", "ß", "", "🙂 x"][step % 4];
            let change = TextChange {
                range: places[start]..places[end],
                insert: word.to_owned(),
                select: 0..0,
            };
            match step % 13 {
                11 => Window::undo(&mut net.windows[window]),
                12 => Window::redo(&mut net.windows[window]),
                _ => assert!(
                    net.windows[window].change(TextDelta::of(&change, &text), step % 3 == 0)
                ),
            }
            net.send((step + pattern) % 3);
            net.bring((step * 2 + pattern) % 3, step % 5);
        }
        net.finish(&[2, 1, 0]);
        same(&net, |data: &JointText| data.text().to_owned());
    }
}

/// `COE-027`: a caret keeps its words when a text before it changes.
#[test]
fn coe027_a_caret_stays_at_its_words() {
    let text = "say hello now";
    let change = TextChange {
        range: 0..4,
        insert: "I say ".into(),
        select: 0..0,
    };
    let delta = TextDelta::of(&change, text);
    assert_eq!(delta.map(9, false), 11);
    assert_eq!(delta.map(4, true), 6);
}

/// `COE-060`: the debug output of texts, blocks and their changes holds no words.
#[test]
fn coe060_no_words_in_the_debug_output() {
    let secret = "topsecret";
    let document = BlockDocument::new([(BlockKind::Paragraph, 0, RichText::new(secret))]);
    let blocks = JointBlocks::new(document.clone(), BlockLimits::default());
    let empty = BlockDocument::new([(BlockKind::Paragraph, 0, RichText::new(""))]);
    let changes = JointBlocks::new(empty, BlockLimits::default()).changes_to(&document);
    assert!(!changes.is_empty());
    let delta = TextDelta::new([TextPart::Put(secret.into())]);
    let bold = RichText::with_styles(
        secret,
        vec![StyledRange {
            range: 0..3,
            style: TextStyle::Link(secret.into()),
        }],
    );
    let rich = RichDelta::between(&RichText::new(""), &bold);
    let text = JointText::new(secret, 100);
    let said = format!(
        "{text:?} {delta:?} {:?} {blocks:?} {changes:?} {rich:?}",
        delta.parts()
    );
    assert!(!said.contains("topsec"), "{said}");
}

// ---- Blocks, as both editors of a shared document change them ----

impl Window for BlockEditorState {
    type Change = BlockChange;

    fn out(&mut self) -> Option<Sent<BlockChange>> {
        self.outgoing()
    }

    fn take(&mut self, message: Sent<BlockChange>) -> Received<BlockChange> {
        self.receive(message).expect("the document is shared")
    }

    fn undo(&mut self) {
        BlockEditorState::undo(self);
    }

    fn redo(&mut self) {
        BlockEditorState::redo(self);
    }
}

fn editors(document: &BlockDocument, count: usize, limits: BlockLimits) -> Net<BlockEditorState> {
    let first = Shared::new(
        Id::new("window-0"),
        JointBlocks::new(document.clone(), limits),
    );
    let mut all = Vec::new();
    for n in 1..count {
        all.push(Shared::join(
            Id::new(format!("window-{n}")),
            first.snapshot(),
        ));
    }
    all.insert(0, first);
    let editor = |shared| {
        let mut editor = BlockEditorState::new("ed");
        editor.set_limits(limits);
        editor
            .share(shared)
            .expect("the document is within the limits");
        editor
    };
    Net::new(all.into_iter().map(editor).collect())
}

fn start() -> BlockDocument {
    let cells = ["a", "b", "c", "d"].map(RichText::new);
    let [a, b, c, d] = cells;
    let table = BlockTable::new(vec![vec![a, b], vec![c, d]]);
    let bold = StyledRange {
        range: 4..9,
        style: TextStyle::Bold,
    };
    BlockDocument::new([
        (
            BlockKind::Paragraph,
            0,
            RichText::with_styles("say hello now", vec![bold]),
        ),
        (BlockKind::Bullet, 0, RichText::new("item one")),
        (BlockKind::Bullet, 0, RichText::new("item two")),
        (BlockKind::Table(table), 0, RichText::new("")),
    ])
}

/// `COE-037`, `COE-038`, for a text: a letter at the end of it, again and again.
#[test]
fn coe038_messages_of_a_text_have_a_limit() {
    let letter = |n: usize| TextDelta::new([TextPart::Keep(5 + n), TextPart::Put("x".into())]);
    let show = |data: &JointText| data.text().to_owned();
    has_messages_of_200(&JointText::new("start", 10_000), letter, show);
}

/// `COE-037`, `COE-038`, for blocks: a new one below the first, again and again.
#[test]
fn coe038_messages_of_a_document_have_a_limit() {
    let mut document = start();
    let first = document.blocks()[0].id;
    let mut changes = Vec::new();
    for _ in 0..450 {
        let before = document.clone();
        let new = document.insert_below(first, BlockKind::Paragraph);
        assert!(new.is_some());
        let mut change = before.changes_to(&document);
        assert_eq!(change.len(), 1, "one block is one change");
        changes.append(&mut change);
    }
    let data = JointBlocks::new(start(), BlockLimits::default());
    let show = |data: &JointBlocks| format!("{:?}", ids(data));
    has_messages_of_200(&data, |n| changes[n].clone(), show);
}

fn ids(data: &JointBlocks) -> Vec<u64> {
    data.blocks().iter().map(|block| block.id.0).collect()
}

/// What a document holds, with styles, sides and identities.
fn whole(document: &BlockDocument) -> String {
    let all = document.blocks().iter().zip(rows_of(document));
    let rows: Vec<String> = all
        .map(|(block, row)| {
            let styles = block.text.styles().iter();
            let styles: Vec<String> = styles
                .map(|s| {
                    let name = match &s.style {
                        TextStyle::Bold => "b",
                        TextStyle::Italic => "i",
                        TextStyle::Code => "c",
                        _ => "other",
                    };
                    format!("{name}{:?}", s.range)
                })
                .collect();
            let sides = match &block.kind {
                BlockKind::Table(table) => {
                    let sides = (0..table.columns()).map(|n| match table.align(n) {
                        CellAlign::Start => 's',
                        CellAlign::Center => 'c',
                        CellAlign::End => 'e',
                    });
                    sides.collect()
                }
                _ => String::new(),
            };
            format!("{}:{row} {} {sides}", block.id.0, styles.join(","))
        })
        .collect();
    rows.join("\n")
}

fn same_document(net: &Net<BlockEditorState>) -> Vec<String> {
    let first = net.windows[0].document();
    for window in &net.windows {
        assert_eq!(whole(window.document()), whole(first));
    }
    let mut ids: Vec<u64> = first.blocks().iter().map(|b| b.id.0).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(
        ids.len(),
        first.blocks().len(),
        "each block has an identity of its own"
    );
    rows_of(first)
}

type Step = fn(&mut BlockDocument, BlockId) -> Option<BlockPlace>;

/// What a user can do with the block at a place of the document.
fn steps() -> Vec<(usize, Step)> {
    fn write(
        document: &mut BlockDocument,
        id: BlockId,
        range: std::ops::Range<usize>,
        words: &str,
    ) {
        let text = document.get(id).expect("the block is there").text.clone();
        let change = TextChange {
            range,
            insert: words.to_owned(),
            select: 0..0,
        };
        assert!(document.set_text(id, text.changed(&change)));
    }
    fn table(
        document: &mut BlockDocument,
        id: BlockId,
        edit: impl FnOnce(&mut BlockTable),
    ) -> Option<BlockPlace> {
        document
            .edit_table(id, edit)
            .then(|| BlockPlace::new(id, 0))
    }
    vec![
        (0, |d, id| d.split(id, 6, 6)),
        (0, |d, id| d.split(id, 2, 11)),
        (0, |d, id| {
            write(d, id, 13..13, " XX");
            Some(BlockPlace::new(id, 16))
        }),
        (0, |d, id| {
            write(d, id, 5..10, "YY");
            Some(BlockPlace::new(id, 7))
        }),
        (0, |d, id| d.set_kind(id, BlockKind::Heading(2))),
        (0, |d, id| d.set_kind(id, BlockKind::Quote)),
        (0, BlockDocument::remove),
        (0, |d, id| d.shift(id, false)),
        (0, BlockDocument::join_next),
        (1, BlockDocument::join_next),
        (2, |d, id| d.indent(id, false)),
        (2, |d, id| d.shift(id, true)),
        (2, BlockDocument::duplicate),
        (2, |d, id| d.insert_below(id, BlockKind::Divider)),
        (3, |d, id| table(d, id, |t| t.insert_row(1))),
        (3, |d, id| table(d, id, |t| t.insert_column(0))),
        (3, |d, id| table(d, id, |t| assert!(t.remove_row(1)))),
        (3, |d, id| table(d, id, |t| t.set_align(1, CellAlign::End))),
        (3, |d, id| {
            table(d, id, |t| t.set_cell(1, 1, &RichText::new("dd")))
        }),
        (3, BlockDocument::remove),
    ]
}

fn act(window: &mut BlockEditorState, (place, step): (usize, Step)) {
    let id = window.document().blocks()[place].id;
    assert!(
        window.change(|document| step(document, id)),
        "the step at {place} counts"
    );
}

/// `COE-024`, `COE-026`: every two steps that two people make at once lead to the same document, and each takes its own back.
#[test]
fn coe024_every_two_steps_lead_to_the_same_document() {
    for one in steps() {
        for two in steps() {
            let mut net = editors(&start(), 2, BlockLimits::default());
            act(&mut net.windows[0], one);
            act(&mut net.windows[1], two);
            net.finish(&[0, 1]);
            same_document(&net);
            net.windows[0].undo();
            net.finish(&[1, 0]);
            same_document(&net);
            net.windows[1].undo();
            net.finish(&[1, 0]);
            same_document(&net);
        }
    }
}

/// `COE-026`: every step has a way back, which gives the same document, with its identities.
#[test]
fn coe026_every_step_has_a_way_back() {
    for step in steps() {
        let mut net = editors(&start(), 2, BlockLimits::default());
        let before = whole(net.windows[0].document());
        act(&mut net.windows[0], step);
        let after = whole(net.windows[0].document());
        assert_ne!(before, after);
        net.finish(&[0, 1]);
        net.windows[0].undo();
        net.finish(&[0, 1]);
        assert_eq!(whole(net.windows[1].document()), before);
        net.windows[0].redo();
        net.finish(&[0, 1]);
        assert_eq!(whole(net.windows[1].document()), after);
    }
}

/// `COE-010`, `COE-024`: three windows, slow messages and undo; all documents are the same in the end.
#[test]
fn coe024_three_slow_windows_hold_the_same_document() {
    let all = steps();
    for pattern in 1..25_usize {
        let mut net = editors(&start(), 3, BlockLimits::default());
        for step in 0..40_usize {
            let window = (step * pattern + step / 4) % 3;
            let blocks = net.windows[window].document().blocks();
            let (_, edit) = all[(step * 7 + pattern) % 14];
            let block = &blocks[(step * 5 + pattern) % blocks.len()];
            let long = block.text.text().len() >= 13 && block.text.text().is_ascii();
            let id = block.id;
            match step % 9 {
                7 => net.windows[window].undo(),
                8 => net.windows[window].redo(),
                _ if long || (step * 7 + pattern) % 14 > 3 => {
                    net.windows[window].change(|document| edit(document, id));
                }
                _ => {}
            }
            net.send((step + pattern) % 3);
            net.bring((step * 2 + pattern) % 3, step % 4);
        }
        net.finish(&[0, 1, 2]);
        same_document(&net);
    }
}

/// `COE-025`, CEJ2.1 and CEJ2.2: what one writes goes along when another one parts, joins or moves the block.
#[test]
fn coe025_written_words_go_along() {
    let all = steps();
    let write = all[2];
    for order in [[0, 1], [1, 0]] {
        let merge = |one: (usize, Step)| {
            let mut net = editors(&start(), 2, BlockLimits::default());
            act(&mut net.windows[0], one);
            act(&mut net.windows[1], write);
            net.finish(&order);
            same_document(&net)
        };
        let parted = merge(all[0]);
        assert!(
            parted[0] == "p say he" && parted[1].ends_with("llo now XX"),
            "{parted:?}"
        );
        let joined = merge(all[8]);
        assert_eq!(joined[0], "p say hello now XXitem one");
        let moved = merge(all[7]);
        assert_eq!(moved[1], "p say hello now XX");
    }
}

/// `COE-025`: what replaces words on both sides of a new edge stands where the first of them stood.
#[test]
fn coe025_words_across_a_new_edge_stand_in_front_of_it() {
    let all = steps();
    for order in [[0, 1], [1, 0]] {
        let mut net = editors(&start(), 2, BlockLimits::default());
        act(&mut net.windows[0], all[0]);
        act(&mut net.windows[1], all[3]);
        net.finish(&order);
        let rows = same_document(&net);
        assert!(
            rows[0] == "p say hYY" && rows[1].ends_with("now"),
            "{rows:?}"
        );
    }
}

/// `COE-027`: a caret goes along with its words into the new block.
#[test]
fn coe027_a_caret_goes_into_the_other_block() {
    let document = start();
    let id = document.blocks()[0].id;
    let new = BlockId(u64::MAX / 2);
    let split = BlockChange::Split {
        block: id,
        at: 6,
        new,
        kind: BlockKind::Paragraph,
        depth: 0,
    };
    let to = split
        .follow(BlockPlace::new(id, 10))
        .expect("its words are there");
    assert!(to.block == new && to.at == 4);
    let stays = split
        .follow(BlockPlace::new(id, 3))
        .expect("its words are there");
    assert!(stays.block == id && stays.at == 3);
    let second = document.blocks()[1].id;
    let join = BlockChange::Join {
        block: second,
        into: id,
        at: 13,
        size: 8,
    };
    let to = join
        .follow(BlockPlace::new(second, 2))
        .expect("its words are there");
    assert!(to.block == id && to.at == 15);
}

/// `COE-028`: a change that leads above a limit has no effect for anyone; the own changes after it stay as far as they
/// fit. Here five blocks are allowed, four are there, and both add one.
#[test]
fn coe028_a_block_above_the_limit_has_no_effect() {
    let all = steps();
    let mut net = editors(&start(), 2, limits(5, 1_000, 100));
    act(&mut net.windows[0], all[13]);
    act(&mut net.windows[1], all[12]);
    act(&mut net.windows[1], all[4]);
    net.finish(&[0, 1]);
    let rows = same_document(&net);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0], "h2 say hello now");
    assert!(rows.contains(&"line".to_owned()));
}

/// `COE-034`, CEJ2.3: both add a block at the end; both stay and have different identities.
#[test]
fn coe034_new_blocks_never_have_the_same_identity() {
    let mut net = editors(&start(), 2, BlockLimits::default());
    for _ in 0..20 {
        for window in &mut net.windows {
            let last = window.document().blocks().len() - 1;
            act(window, (last, |d, id| d.insert_below(id, BlockKind::Quote)));
        }
    }
    let ids = |window: &BlockEditorState| -> Vec<u64> {
        let all = window.document().blocks().iter().skip(4);
        all.map(|b| b.id.0).collect()
    };
    let first = ids(&net.windows[0]);
    assert!(ids(&net.windows[1]).iter().all(|id| !first.contains(id)));
    net.finish(&[0, 1]);
    assert_eq!(same_document(&net).len(), 44);
}
