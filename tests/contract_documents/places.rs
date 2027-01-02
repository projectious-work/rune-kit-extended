//! `comments@v1`, places in both editors: `COM-030` to `COM-035`, CJ1.

use std::ops::Range;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::editor::{BlockDocument, BlockId, BlockKind, TextChange, TextPlace};
use rune_kit_extended::rune::{Color, Cx, El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, EditorLayout, MarkdownEditor,
    MarkdownEditorEvent, MarkdownEditorState,
};
use rune_kit_extended::view::tokens::EditorTokens;

use crate::common::{
    WIDE, command, enabled, focus_in, light, magenta, page, picture, rest, root, window,
};
use crate::support;

struct Host {
    md: MarkdownEditorState,
    bl: BlockEditorState,
    blocks: bool,
    wanted: Vec<TextPlace>,
    reached: Vec<Id>,
    kit: Kit,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let editor = if s.blocks {
        BlockEditor::new(|s: &Host| &s.bl, |s: &mut Host| &mut s.bl)
            .comment_button(true)
            .on_event(|s: &mut Host, event, _| match event {
                BlockEditorEvent::CommentWanted(place) => s.wanted.push(place),
                BlockEditorEvent::PlaceReached(id) => s.reached.push(id),
                _ => (),
            })
            .build(s, &s.kit, &mut layer)
    } else {
        MarkdownEditor::new(|s: &Host| &s.md, |s: &mut Host| &mut s.md)
            .comment_button(true)
            .on_event(|s: &mut Host, event, _| match event {
                MarkdownEditorEvent::CommentWanted(place) => s.wanted.push(place),
                MarkdownEditorEvent::PlaceReached(id) => s.reached.push(id),
                _ => (),
            })
            .build(s, &s.kit, &mut layer)
    };
    root(page(vec![rest(editor)]), layer)
}

fn host(text: &str, blocks: bool) -> Host {
    let mut md = MarkdownEditorState::new("ed");
    md.open(text).unwrap();
    md.set_layout(EditorLayout::Write);
    let mut bl = BlockEditorState::new("ed");
    bl.open_markdown(text).unwrap();
    Host {
        md,
        bl,
        blocks,
        wanted: Vec::new(),
        reached: Vec::new(),
        kit: light(),
    }
}

fn markdown(text: &str) -> Runtime<Host> {
    let mut rt = window(host(text, false), view);
    support::click(&mut rt, "ed/source");
    rt
}

fn blocks(text: &str) -> Runtime<Host> {
    window(host(text, true), view)
}

fn block(rt: &Runtime<Host>, n: usize) -> BlockId {
    rt.state.bl.document().blocks()[n].id
}

/// The place of these words in the block at `n`.
fn in_block(rt: &Runtime<Host>, n: usize, words: &str) -> TextPlace {
    let block = &rt.state.bl.document().blocks()[n];
    let start = block.text.text().find(words).expect("the words are there");
    let place = TextPlace::new(block.text.text(), start..start + words.len());
    place.expect("a place has words").within(block.id, None)
}

/// The focus in a block, with the caret behind `at` letters.
fn caret(rt: &mut Runtime<Host>, n: usize, at: usize) {
    let key = format!("ed/text/{}", block(rt, n).0);
    support::click(rt, &key);
    support::press(rt, Key::Home);
    for _ in 0..at {
        support::press(rt, Key::Right);
    }
}

/// The words that the place stands on now, or nothing if it is lost.
fn stands_on(rt: &Runtime<Host>, id: &str) -> Option<String> {
    let all = if rt.state.blocks {
        rt.state.bl.places()
    } else {
        rt.state.md.places()
    };
    let (_, place) = all.into_iter().find(|(own, _)| *own == Id::new(id))?;
    if place.is_lost() {
        return None;
    }
    let text = match place.block {
        Some(block) => {
            let block = rt
                .state
                .bl
                .document()
                .get(block)
                .expect("the block is there");
            block.text.text().to_owned()
        }
        None => rt.state.md.text().to_owned(),
    };
    Some(text[place.range].to_owned())
}

fn of(text: &str, range: Range<usize>) -> TextPlace {
    TextPlace::new(text, range).expect("a place has words")
}

/// `COM-030`: a place holds its words; without words there is none.
#[test]
fn com030_a_place_holds_its_words() {
    let place = of("say hello", 4..9);
    assert!(place.range == (4..9) && place.quote == "hello" && place.block.is_none());
    assert!(!place.is_lost());
    assert!(TextPlace::new("say hello", 4..4).is_none());
    assert!(TextPlace::new("say hello", 4..99).is_none());
    assert!(TextPlace::new("ä", 0..1).is_none(), "half a letter is none");
}

/// `COM-030`, CJ1.1: the button of the Markdown editor reports the selected words; without words it is disabled.
#[test]
fn com030_the_markdown_editor_reports_the_selected_words() {
    let mut rt = markdown("say hello now");
    assert!(rt.state.md.select(4..4));
    support::settle(&mut rt);
    assert!(!enabled(&rt, "ed/tools/comment"));
    assert!(rt.state.md.selected_place().is_none());
    assert!(rt.state.md.select(4..9));
    support::settle(&mut rt);
    assert!(rt.state.md.selected_place().is_some());
    support::click(&mut rt, "ed/tools/comment");
    let [place] = rt.state.wanted.as_slice() else {
        panic!("one wish is reported");
    };
    assert!(place.range == (4..9) && place.quote == "hello");
}

/// `COM-030`, CJ1.1: the same in the block editor, with the block of the words.
#[test]
fn com030_the_block_editor_reports_the_selected_words() {
    let mut rt = blocks("top\n\nsay hello now");
    caret(&mut rt, 1, 4);
    assert!(!enabled(&rt, "ed/tools/comment"));
    for _ in 0..5 {
        support::press_with(&mut rt, Key::Right, Mods::SHIFT);
    }
    support::click(&mut rt, "ed/tools/comment");
    let [place] = rt.state.wanted.as_slice() else {
        panic!("one wish is reported");
    };
    assert!(place.range == (4..9) && place.quote == "hello");
    assert_eq!(place.block, Some(block(&rt, 1)));
}

/// `COM-031`: a place is drawn behind its words in the color of the tokens, the open one in the stronger one, and the
/// Markdown stays the same.
#[test]
fn com031_a_place_is_drawn_and_no_part_of_the_text() {
    let pink = Color::srgb(0x00FF_00FF);
    for in_blocks in [false, true] {
        let shown = |change: fn(&mut EditorTokens, Color), open: bool| {
            let mut s = host("say hello now", in_blocks);
            let mut tokens = s.kit.ext::<EditorTokens>().into_owned();
            change(&mut tokens, pink);
            s.kit = s.kit.with_ext(tokens);
            let mut rt = window(s, view);
            let place = of("say hello now", 4..9);
            let place = if in_blocks {
                place.within(block(&rt, 0), None)
            } else {
                place
            };
            rt.state.md.add_place(Id::new("p"), place.clone());
            if in_blocks {
                rt.state.bl.add_place(Id::new("p"), place);
            }
            if open {
                show(&mut rt);
            }
            support::settle(&mut rt);
            assert_eq!(rt.state.md.text(), "say hello now");
            assert_eq!(rt.state.bl.document().to_markdown().trim(), "say hello now");
            magenta(&picture(&mut rt, WIDE))
        };
        assert!(shown(|t, c| t.place = c, false) > 50);
        assert_eq!(shown(|t, c| t.place_active = c, false), 0);
        assert!(shown(|t, c| t.place_active = c, true) > 50);
    }
}

fn show(rt: &mut Runtime<Host>) {
    rt.update(|s, tx| {
        let id = Id::new("p");
        assert!(if s.blocks {
            s.bl.show_place(&id, tx)
        } else {
            s.md.show_place(&id, tx)
        });
    });
    support::settle(rt);
}

/// `COM-032`, CJ1.3: in the Markdown editor a place stays at its words while the text before it changes, and after
/// undo.
#[test]
fn com032_a_place_stays_at_its_words_in_markdown() {
    let mut rt = markdown("say hello now");
    let place = of(rt.state.md.text(), 4..9);
    rt.state.md.add_place(Id::new("p"), place);
    assert!(rt.state.md.select(0..0));
    support::settle(&mut rt);
    support::type_text(&mut rt, "I ");
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    command(&mut rt, 'z');
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    assert!(rt.state.md.select(7..9));
    support::settle(&mut rt);
    support::press(&mut rt, Key::Backspace);
    assert_eq!(
        stands_on(&rt, "p").as_deref(),
        Some("hel"),
        "some words are left"
    );
}

/// `COM-032`: a place whose words are gone is lost and keeps what they were, and does not go to words that are alike;
/// undo gives it back where it stood.
#[test]
fn com032_a_lost_place_does_not_go_to_other_words() {
    let mut rt = markdown("hello and hello");
    let place = of(rt.state.md.text(), 0..5);
    rt.state.md.add_place(Id::new("p"), place);
    assert!(rt.state.md.select(0..6));
    support::settle(&mut rt);
    support::press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.md.text(), "and hello");
    assert_eq!(stands_on(&rt, "p"), None);
    let (_, lost) = rt
        .state
        .md
        .places()
        .pop()
        .expect("the place is still there");
    assert!(lost.is_lost() && lost.quote == "hello");
    rt.state.md.undo();
    support::settle(&mut rt);
    let (_, back) = rt
        .state
        .md
        .places()
        .pop()
        .expect("the place is still there");
    assert!(!back.is_lost() && back.range == (0..5));
    rt.state.md.redo();
    support::settle(&mut rt);
    assert_eq!(stands_on(&rt, "p"), None);
}

/// `COM-032`, CJ1.3: in the block editor a place stays at its words in a block that is written in, parted, joined
/// and moved.
#[test]
fn com032_a_place_stays_at_its_words_in_blocks() {
    let mut rt = blocks("top\n\nsay hello now");
    let place = in_block(&rt, 1, "hello");
    rt.state.bl.add_place(Id::new("p"), place);
    caret(&mut rt, 1, 0);
    support::type_text(&mut rt, "I ");
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    caret(&mut rt, 1, 4);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.bl.document().blocks().len(), 3);
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    caret(&mut rt, 2, 0);
    support::press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.bl.document().blocks().len(), 2);
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    let moved = Mods {
        alt: true,
        shift: true,
        ..Mods::NONE
    };
    support::press_with(&mut rt, Key::Up, moved);
    assert!(rt.state.bl.document().blocks()[1].text.text() == "top");
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    for _ in 0..8 {
        rt.state.bl.undo();
        support::settle(&mut rt);
        assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    }
    assert_eq!(
        rt.state.bl.document().to_markdown().trim(),
        "top\n\nsay hello now"
    );
}

/// `COM-032`: after 1,000 steps of undo a place whose words were gone stands where it stood, in both editors.
#[test]
fn com032_a_place_comes_back_over_a_thousand_steps() {
    let mut rt = markdown("say hello now");
    rt.state
        .md
        .add_place(Id::new("p"), of("say hello now", 4..9));
    let change = |range: Range<usize>, insert: &str| TextChange {
        range,
        insert: insert.to_owned(),
        select: 0..0,
    };
    assert!(rt.state.md.apply(&change(4..9, "")));
    for _ in 1..1_000 {
        assert!(rt.state.md.apply(&change(0..0, "x")));
    }
    assert_eq!(stands_on(&rt, "p"), None);
    for _ in 0..1_000 {
        rt.state.md.undo();
    }
    assert_eq!(rt.state.md.text(), "say hello now");
    let (_, place) = rt.state.md.places().pop().expect("the place is there");
    assert!(!place.is_lost() && place.range == (4..9));

    let mut rt = blocks("say hello\n\nother");
    let (gone, other) = (block(&rt, 0), block(&rt, 1));
    let place = in_block(&rt, 0, "hello");
    rt.state.bl.add_place(Id::new("p"), place);
    assert!(rt.state.bl.change(|document| document.remove(gone)));
    for n in 1..1_000 {
        let kind = if n % 2 == 0 {
            BlockKind::Paragraph
        } else {
            BlockKind::Bullet
        };
        let change = |document: &mut BlockDocument| document.set_kind(other, kind);
        assert!(rt.state.bl.change(change));
    }
    assert_eq!(stands_on(&rt, "p"), None);
    for _ in 0..1_000 {
        rt.state.bl.undo();
    }
    assert_eq!(rt.state.bl.document().blocks().len(), 2);
    let (_, place) = rt.state.bl.places().pop().expect("the place is there");
    assert!(!place.is_lost() && place.range == (4..9) && place.block == Some(gone));
}

/// `COM-032`: a place in a deleted block is lost; undo gives it back.
#[test]
fn com032_a_place_in_a_deleted_block_is_lost() {
    let mut rt = blocks("say hello\n\nalso hello");
    let place = in_block(&rt, 0, "hello");
    rt.state.bl.add_place(Id::new("p"), place);
    let gone = block(&rt, 0);
    assert!(rt.state.bl.change(|document| document.remove(gone)));
    support::settle(&mut rt);
    assert_eq!(stands_on(&rt, "p"), None);
    rt.state.bl.undo();
    support::settle(&mut rt);
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    let (_, place) = rt
        .state
        .bl
        .places()
        .pop()
        .expect("the place is still there");
    assert_eq!(place.block, Some(gone));
}

/// `COM-033`: a place whose range does not hold its words any more goes to the nearest same words, and is lost
/// without any. Here the words stand at 0 and at 20, and the old range at 14 is nearer to 20.
#[test]
fn com033_an_old_place_looks_for_the_nearest_words() {
    let text = "hello 78901234567890hello";
    let mut old = of("01234567890123hello", 14..19);
    let mut rt = markdown(text);
    rt.state.md.add_place(Id::new("p"), old.clone());
    let (_, found) = rt.state.md.places().pop().unwrap();
    assert_eq!(found.range, 20..25);
    old.quote = "nowhere".into();
    rt.state.md.add_place(Id::new("q"), old);
    assert_eq!(stands_on(&rt, "q"), None);
    let mut rt = blocks("other words\n\nand hello");
    let wrong = of("hello", 0..5).within(block(&rt, 0), None);
    rt.state.bl.add_place(Id::new("p"), wrong);
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
    let place = in_block(&rt, 1, "hello");
    rt.state.bl.remove_place(&Id::new("p"));
    assert!(rt.state.bl.places().is_empty());
    rt.state.bl.add_place(Id::new("p"), place);
    assert_eq!(stands_on(&rt, "p").as_deref(), Some("hello"));
}

/// `COM-034`, CJ1.4: the caret that reaches a place is reported once, and again only after it left.
#[test]
fn com034_a_reached_place_is_reported_once() {
    for in_blocks in [false, true] {
        let mut rt = window(host("say hello now", in_blocks), view);
        let place = of("say hello now", 4..9);
        if in_blocks {
            let own = place.within(block(&rt, 0), None);
            rt.state.bl.add_place(Id::new("p"), own);
            caret(&mut rt, 0, 0);
        } else {
            rt.state.md.add_place(Id::new("p"), place);
            support::click(&mut rt, "ed/source");
            support::press(&mut rt, Key::Home);
        }
        rt.state.reached.clear();
        support::press(&mut rt, Key::Right);
        support::press(&mut rt, Key::Right);
        assert!(rt.state.reached.is_empty());
        for _ in 0..5 {
            support::press(&mut rt, Key::Right);
        }
        assert_eq!(rt.state.reached, [Id::new("p")]);
        support::press(&mut rt, Key::Home);
        for _ in 0..7 {
            support::press(&mut rt, Key::Right);
        }
        assert_eq!(rt.state.reached.len(), 2);
    }
}

/// `COM-035`, CJ1.4: the editor scrolls to a shown place and leaves the focus and the caret.
#[test]
fn com035_a_shown_place_leaves_the_focus() {
    let text =
        (0..300).fold(String::new(), |all, n| all + &format!("Paragraph {n}.\n\n")) + "the end";
    let visible = |rt: &Runtime<Host>| {
        let all = rt.elements();
        all.iter().any(|e| {
            e.key.as_deref() == Some("ed/place/p") && e.visible[2] > 0.5 && e.visible[3] > 0.5
        })
    };
    let mut rt = markdown(&text);
    assert!(rt.state.md.select(3..3));
    support::settle(&mut rt);
    let end = text.len() - 7;
    rt.state
        .md
        .add_place(Id::new("p"), of(&text, end..text.len()));
    support::settle(&mut rt);
    assert!(!visible(&rt));
    show(&mut rt);
    assert!(visible(&rt));
    assert!(focus_in(&rt, "ed/source") && rt.state.md.selection() == (3..3));
    let mut rt = blocks(&text);
    caret(&mut rt, 0, 3);
    let place = in_block(&rt, 300, "the end");
    rt.state.bl.add_place(Id::new("p"), place);
    support::settle(&mut rt);
    assert!(!visible(&rt));
    show(&mut rt);
    assert!(visible(&rt));
    support::type_text(&mut rt, "X");
    assert!(
        rt.state.bl.document().blocks()[0]
            .text
            .text()
            .starts_with("ParX")
    );
    rt.update(|s, tx| assert!(!s.bl.show_place(&Id::new("nobody"), tx)));
}

/// `COM-060`: the debug output of a place holds no words.
#[test]
fn com060_a_place_shows_no_words_in_its_debug_output() {
    assert!(!format!("{:?}", of("topsecret", 0..9)).contains("topsecret"));
}
