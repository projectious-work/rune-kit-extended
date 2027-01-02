//! `block-editor@v1`, writing, moving, saving and limits: `BLE-005` to `BLE-017`, `BLE-030` to `BLE-070`.

use rune_kit_extended::model::base::{Applied, RequestId};
use rune_kit_extended::model::editor::{BlockDocument, BlockKind, RichText, TextStyle};
use rune_kit_extended::rune::{Color, Key, Mods, Runtime};
use rune_kit_extended::view::editor::BlockEditorEvent;
use rune_kit_extended::view::tokens::{Design, EditorTokens};

use crate::block_host::{
    Host, blank, caret, caret_in, cell_key, host, id, limits, mark, menu, open, pick, rows,
    text_key, view, words,
};
use crate::common::{
    WIDE, built, command, controls_have_names, drawn_in, enabled, focus_in, limit, magenta,
    picture, says, shows, window, window_of,
};
use crate::support;

const ALT_SHIFT: Mods = Mods {
    alt: true,
    shift: true,
    ..Mods::NONE
};

fn saved(rt: &Runtime<Host>) -> (RequestId, &BlockDocument) {
    let found = rt.state.heard.iter().rev().find_map(|event| match event {
        BlockEditorEvent::Save { request, document } => Some((*request, document)),
        _ => None,
    });
    found.expect("the editor asked to save")
}

/// The first word of a name in small letters, as a user types it.
fn first_word(name: &str) -> String {
    let word = name.split_whitespace().next();
    word.expect("the name has a word").to_lowercase()
}

/// `BLE-005`: opening a document takes the steps of undo and the open requests away.
#[test]
fn ble005_opening_a_document_ends_undo_and_requests() {
    let mut rt = open("old");
    caret(&mut rt, 0, 3);
    support::type_text(&mut rt, "er");
    command(&mut rt, 's');
    let (request, document) = saved(&rt);
    assert!(document == rt.state.ed.document());
    rt.state.ed.open_markdown("new").unwrap();
    support::settle(&mut rt);
    rt.state.ed.undo();
    rt.state.ed.redo();
    assert_eq!(rows(&rt), ["p new"]);
    assert_eq!(rt.state.ed.saved(request), Applied::Stale);
    assert!(!rt.state.ed.is_changed());
}

/// `BLE-004`: the editor says that a document was simplified, and only then.
#[test]
fn ble004_the_editor_says_that_it_simplified() {
    let mut rt = open("a <b>word</b>");
    assert!(rt.state.ed.is_simplified());
    assert!(built(&rt, "ed/simplified") && says(&mut rt, &words().simplified));
    let rt = open("a **word**");
    assert!(!rt.state.ed.is_simplified() && !built(&rt, "ed/simplified"));
}

/// `BLE-010`, BJ1.1: Enter parts a block at the caret; the styles stay on their words.
#[test]
fn ble010_enter_parts_a_block() {
    let mut rt = open("say **hello** now");
    caret(&mut rt, 0, 6);
    support::press(&mut rt, Key::Enter);
    let blocks = rt.state.ed.document().blocks();
    let texts: Vec<&str> = blocks.iter().map(|b| b.text.text()).collect();
    assert_eq!(texts, ["say he", "llo now"]);
    let styles = blocks[1].text.styles();
    assert!(styles.len() == 1 && styles[0].range == (0..3) && styles[0].style == TextStyle::Bold);
    support::type_text(&mut rt, "X");
    assert!(
        rows(&rt)[1].ends_with("Xllo now"),
        "the caret is in the new block"
    );
    assert!(
        rt.state
            .heard
            .iter()
            .any(|e| matches!(e, BlockEditorEvent::Changed))
    );
}

/// `BLE-010`: in an item without words Enter lowers the level, and at the lowest it ends the list.
#[test]
fn ble010_enter_in_an_empty_item_ends_the_list() {
    for kind in [
        BlockKind::Bullet,
        BlockKind::Numbered,
        BlockKind::Task(false),
    ] {
        let mut s = host("x");
        let item = |depth, text: &str| (kind.clone(), depth, RichText::new(text));
        s.ed.open(BlockDocument::new([item(0, "one"), item(1, "")]))
            .unwrap();
        let mut rt = window(s, view);
        caret(&mut rt, 1, 0);
        support::press(&mut rt, Key::Enter);
        let block = rt.state.ed.document().blocks()[1].clone();
        assert_eq!(rows(&rt).len(), 2);
        assert!(block.depth == 0 && block.kind == kind);
        support::press(&mut rt, Key::Enter);
        assert_eq!(rows(&rt).len(), 2);
        assert_eq!(rows(&rt)[1], "p ");
    }
}

/// `BLE-010`, BJ1.1: Backspace at the start makes a paragraph and then joins it with the block above.
#[test]
fn ble010_backspace_at_the_start_joins_blocks() {
    for (markdown, kind) in [
        ("above\n\n## two", "heading"),
        ("above\n\n- two", "item"),
        ("above\n\n- [x] two", "task"),
        ("above\n\n> two", "quote"),
    ] {
        let mut rt = open(markdown);
        caret(&mut rt, 1, 0);
        support::press(&mut rt, Key::Backspace);
        assert_eq!(rows(&rt), ["p above", "p two"], "{kind}");
        support::press(&mut rt, Key::Backspace);
        assert_eq!(rows(&rt), ["p abovetwo"], "{kind}");
        support::type_text(&mut rt, "-");
        assert_eq!(rows(&rt), ["p above-two"], "{kind}");
    }
}

/// `BLE-010`: Shift and Enter begin a new line in the block.
#[test]
fn ble010_shift_and_enter_begin_a_line_in_the_block() {
    let mut rt = open("onetwo");
    caret(&mut rt, 0, 3);
    support::press_with(&mut rt, Key::Enter, Mods::SHIFT);
    assert_eq!(rows(&rt), ["p one\ntwo"]);
}

/// `BLE-011`, `BLE-017`, BJ1.1: a sign with a space at the start of a paragraph makes its block, also in front of
/// words; one step of undo gives the sign back.
#[test]
fn ble011_a_sign_and_a_space_make_a_block() {
    for (sign, kind) in [
        ("#", "h1 "),
        ("##", "h2 "),
        ("######", "h6 "),
        ("-", "-0 "),
        ("*", "-0 "),
        ("+", "-0 "),
        ("1.", "10 "),
        ("[]", "o0 "),
        ("[x]", "x0 "),
        (">", "> "),
    ] {
        for behind in ["", "words"] {
            let mut rt = if behind.is_empty() {
                blank()
            } else {
                open(behind)
            };
            caret(&mut rt, 0, 0);
            support::type_text(&mut rt, sign);
            support::type_text(&mut rt, " ");
            assert_eq!(rows(&rt), [format!("{kind}{behind}")], "{sign}");
            command(&mut rt, 'z');
            let back = rows(&rt);
            assert!(
                back.len() == 1
                    && back[0].starts_with(&format!("p {sign}"))
                    && back[0].ends_with(behind),
                "{back:?}"
            );
        }
    }
}

/// `BLE-011`: the signs count only at the start of a paragraph, and seven `#` are none.
#[test]
fn ble011_signs_elsewhere_stay_words() {
    for typed in ["a - b", "a # b", "####### b"] {
        let mut rt = blank();
        support::type_text(&mut rt, typed);
        assert_eq!(rows(&rt), [format!("p {typed}")]);
    }
}

/// `BLE-011`: three dashes, or three backticks with a language, and Enter make a divider and code.
#[test]
fn ble011_dashes_and_backticks_make_a_divider_and_code() {
    for (typed, made) in [
        ("---", "line"),
        ("```rust", "code rust "),
        ("```", "code  "),
    ] {
        let mut rt = blank();
        support::type_text(&mut rt, typed);
        support::press(&mut rt, Key::Enter);
        assert_eq!(rows(&rt)[0], made, "{typed}");
        command(&mut rt, 'z');
        assert_eq!(rows(&rt), [format!("p {typed}")]);
    }
}

/// `BLE-012`, BJ1.1: `/` shows the blocks, the letters behind it choose among them, and Enter makes one in
/// place of the letters.
#[test]
fn ble012_the_command_menu_makes_a_block() {
    let m = words();
    let mut rt = blank();
    assert!(!built(&rt, "ed/choice"));
    support::type_text(&mut rt, "/");
    assert!(built(&rt, "ed/choice"));
    let list = drawn_in(&rt, "ed/choice").concat();
    assert!(list.contains(&m.quote) && list.contains(&m.table));
    let quote = first_word(&m.quote);
    support::type_text(&mut rt, &quote);
    let list = drawn_in(&rt, "ed/choice").concat();
    assert!(list.contains(&m.quote) && !list.contains(&m.table));
    support::press(&mut rt, Key::Enter);
    assert_eq!(rows(&rt), ["> "]);
    assert!(!built(&rt, "ed/choice"));
    support::type_text(&mut rt, "said");
    assert_eq!(rows(&rt), ["> said"]);
}

/// `BLE-012`: a press on an entry makes its block too.
#[test]
fn ble012_a_press_makes_the_block() {
    let m = words();
    for (name, made) in [
        (&m.bullet_list, "-0 "),
        (&m.numbered_list, "10 "),
        (&m.task_list, "o0 "),
        (&m.code_block, "code  "),
        (&m.rule, "line"),
    ] {
        let mut rt = blank();
        support::type_text(&mut rt, "/");
        support::type_text(&mut rt, &first_word(name));
        pick(&mut rt, name);
        assert_eq!(rows(&rt)[0], made, "{name}");
    }
}

/// `BLE-012`: Escape leaves the letters, and within a word the sign is only a letter.
#[test]
fn ble012_escape_leaves_the_letters() {
    let mut rt = blank();
    support::type_text(&mut rt, "see /qu");
    assert!(built(&rt, "ed/choice"));
    support::press(&mut rt, Key::Escape);
    assert!(!built(&rt, "ed/choice"));
    assert_eq!(rows(&rt), ["p see /qu"]);
    let mut rt = blank();
    support::type_text(&mut rt, "and/or");
    assert!(!built(&rt, "ed/choice"));
    assert_eq!(rows(&rt), ["p and/or"]);
}

/// `BLE-014`, BJ1.2: Tab and Shift+Tab change the level of an item, and move the focus where they cannot.
#[test]
fn ble014_tab_changes_the_level_of_an_item() {
    let mut rt = open("- one\n- two");
    let second = text_key(&rt, 1);
    caret(&mut rt, 1, 1);
    support::press(&mut rt, Key::Tab);
    assert_eq!(rows(&rt), ["-0 one", "-1 two"]);
    assert!(focus_in(&rt, &second));
    support::press_with(&mut rt, Key::Tab, Mods::SHIFT);
    assert_eq!(rows(&rt), ["-0 one", "-0 two"]);
    assert!(focus_in(&rt, &second));
    support::press_with(&mut rt, Key::Tab, Mods::SHIFT);
    assert!(!focus_in(&rt, &second));
    for (markdown, mods) in [
        ("- one", Mods::NONE),
        ("plain", Mods::NONE),
        ("plain", Mods::SHIFT),
    ] {
        let mut rt = open(markdown);
        let before = rows(&rt);
        caret(&mut rt, 0, 1);
        let key = text_key(&rt, 0);
        support::press_with(&mut rt, Key::Tab, mods);
        assert!(!focus_in(&rt, &key), "{markdown}");
        assert_eq!(rows(&rt), before);
    }
}

/// `BLE-014`, BJ2.1: in a table Tab and Shift+Tab go to the next and the last cell, and leave it at its ends.
#[test]
fn ble014_tab_goes_through_the_cells() {
    let mut rt = open("| a | b |\n|---|---|\n| c | d |");
    let keys: Vec<String> = [(0, 0), (0, 1), (1, 0), (1, 1)]
        .iter()
        .map(|(row, column)| cell_key(&rt, 0, *row, *column))
        .collect();
    support::click(&mut rt, &keys[0]);
    for key in &keys {
        assert!(focus_in(&rt, key), "{key}");
        support::press(&mut rt, Key::Tab);
    }
    assert!(!keys.iter().any(|key| focus_in(&rt, key)));
    support::click(&mut rt, &keys[3]);
    for key in keys.iter().rev() {
        assert!(focus_in(&rt, key), "{key}");
        support::press_with(&mut rt, Key::Tab, Mods::SHIFT);
    }
    assert!(!keys.iter().any(|key| focus_in(&rt, key)));
    assert_eq!(rows(&rt), ["table a|b/c|d"]);
}

/// `BLE-015`, `BLE-017`, BJ1.2: each style applies to the selected words by button and by key, as one step.
#[test]
fn ble015_styles_apply_to_the_selected_words() {
    for (button, letter, style) in [
        ("bold", 'b', TextStyle::Bold),
        ("italic", 'i', TextStyle::Italic),
        ("code", 'e', TextStyle::Code),
        ("strike", 'x', TextStyle::Strikethrough),
    ] {
        for by_key in [true, false] {
            let mut rt = open("say hello now");
            mark(&mut rt, 0, 4..9);
            if !by_key {
                support::click(&mut rt, &format!("ed/tools/{button}"));
            } else if letter == 'x' {
                support::press_with(&mut rt, Key::Command(letter), Mods::CMD.union(Mods::SHIFT));
            } else {
                command(&mut rt, letter);
            }
            let text = &rt.state.ed.document().blocks()[0].text;
            assert_eq!(text.text(), "say hello now");
            let styles = text.styles();
            assert_eq!(styles.len(), 1, "{button}");
            assert!(
                styles[0].range == (4..9) && styles[0].style == style,
                "{button}"
            );
            rt.state.ed.undo();
            assert!(
                rt.state.ed.document().blocks()[0].text.styles().is_empty(),
                "{button}"
            );
        }
    }
}

/// `BLE-015`: code blocks hold no styles.
#[test]
fn ble015_code_holds_no_styles() {
    let mut rt = open("```rust\nlet a = 1;\n```");
    mark(&mut rt, 0, 0..3);
    for letter in ['b', 'i', 'e'] {
        command(&mut rt, letter);
    }
    assert_eq!(rows(&rt), ["code rust let a = 1;"]);
    assert!(rt.state.ed.document().blocks()[0].text.styles().is_empty());
}

/// `BLE-016`, `BLE-017`, BJ1.2 and BJ1.3: the menu moves, duplicates and deletes a block with what belongs to it, each
/// in one step of undo.
#[test]
fn ble016_the_menu_moves_copies_and_deletes_a_block() {
    let m = words();
    let all = ["p top", "-0 a", "-1 a1", "-0 b"];
    for (entry, after) in [
        (&m.move_down, vec!["p top", "-0 b", "-0 a", "-1 a1"]),
        (&m.move_up, vec!["-0 a", "-1 a1", "p top", "-0 b"]),
        (
            &m.duplicate,
            vec!["p top", "-0 a", "-1 a1", "-0 a", "-1 a1", "-0 b"],
        ),
        (&m.delete_block, vec!["p top", "-0 b"]),
    ] {
        let mut rt = open("top\n\n- a\n  - a1\n- b");
        assert_eq!(rows(&rt), all);
        caret(&mut rt, 1, 1);
        menu(&mut rt, entry);
        assert_eq!(rows(&rt), after, "{entry}");
        rt.state.ed.undo();
        assert_eq!(rows(&rt), all, "{entry}");
        rt.state.ed.redo();
        assert_eq!(rows(&rt), after, "{entry}");
    }
}

/// `BLE-016`: Alt, Shift and an arrow move a block too, and the focus goes with it.
#[test]
fn ble016_keys_move_a_block() {
    let mut rt = open("top\n\n- a\n  - a1\n- b");
    caret(&mut rt, 1, 1);
    support::press_with(&mut rt, Key::Down, ALT_SHIFT);
    assert_eq!(rows(&rt), ["p top", "-0 b", "-0 a", "-1 a1"]);
    support::press_with(&mut rt, Key::Up, ALT_SHIFT);
    support::press_with(&mut rt, Key::Up, ALT_SHIFT);
    assert_eq!(rows(&rt), ["-0 a", "-1 a1", "p top", "-0 b"]);
    support::type_text(&mut rt, "X");
    assert_eq!(rows(&rt)[0], "-0 aX");
}

/// `BLE-017`, BJ1.3: typed letters are one step of undo for each word.
#[test]
fn ble017_typed_letters_are_one_step_for_each_word() {
    let mut rt = blank();
    for letter in "one two".chars() {
        support::type_text(&mut rt, &letter.to_string());
    }
    assert_eq!(rows(&rt), ["p one two"]);
    rt.state.ed.undo();
    assert_eq!(rows(&rt)[0].trim_end(), "p one");
    rt.state.ed.undo();
    assert_eq!(rows(&rt), ["p "]);
    rt.state.ed.redo();
    rt.state.ed.redo();
    assert_eq!(rows(&rt), ["p one two"]);
}

const MIXED: &str = "first\n\n---\n\n| a | b |\n|---|---|\n| c | d |\n\n```\ncode\n```\n\n- item\n\n![words](a.png)\n\nlast";

/// `BLE-030`, BJ3.1: Down goes from the first block to the last through each one, also the divider, and Up back.
#[test]
fn ble030_up_and_down_go_through_every_block() {
    let mut rt = open(MIXED);
    let all: Vec<_> = rt
        .state
        .ed
        .document()
        .blocks()
        .iter()
        .map(|b| b.id)
        .collect();
    caret(&mut rt, 0, 0);
    for (key, mut order) in [
        (Key::Down, all.clone()),
        (Key::Up, all.iter().rev().copied().collect()),
    ] {
        let mut seen = vec![rt.state.ed.active().expect("a block has the focus")];
        for _ in 0..20 {
            support::press(&mut rt, key.clone());
            seen.push(rt.state.ed.active().expect("a block has the focus"));
        }
        seen.dedup();
        order.dedup();
        assert!(seen == order, "{key:?}");
    }
}

/// `BLE-030`, BJ3.1: Right goes from the end of a text to the next block and through the cells, and Left back.
#[test]
fn ble030_left_and_right_go_through_every_cell() {
    let mut rt = open(MIXED);
    let all: Vec<_> = rt
        .state
        .ed
        .document()
        .blocks()
        .iter()
        .map(|b| b.id)
        .collect();
    let cells: Vec<String> = [(0, 0), (0, 1), (1, 0), (1, 1)]
        .iter()
        .map(|(row, column)| cell_key(&rt, 2, *row, *column))
        .collect();
    caret(&mut rt, 0, 0);
    for (key, back) in [(Key::Right, false), (Key::Left, true)] {
        let (mut blocks, mut seen) = (Vec::new(), Vec::new());
        for _ in 0..50 {
            blocks.push(rt.state.ed.active().expect("a block has the focus"));
            seen.extend(cells.iter().position(|cell| focus_in(&rt, cell)));
            support::press(&mut rt, key.clone());
        }
        blocks.dedup();
        seen.dedup();
        let (mut order, mut through) = (all.clone(), vec![0, 1, 2, 3]);
        if back {
            order.reverse();
            through.reverse();
        }
        assert!(blocks == order, "{key:?}");
        assert_eq!(seen, through, "{key:?}");
    }
}

/// `BLE-030`: Up and Down keep the distance from the side, also over a shorter block. The first and the last
/// block have the same words, so the caret is behind the same letter.
#[test]
fn ble030_up_and_down_keep_the_distance_from_the_side() {
    let mut rt = open("some words here\n\na\n\nsome words here");
    caret(&mut rt, 0, 9);
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Down);
    support::type_text(&mut rt, "X");
    assert_eq!(rows(&rt)[2], "p some wordXs here");
    support::press(&mut rt, Key::Backspace);
    support::press(&mut rt, Key::Up);
    support::press(&mut rt, Key::Up);
    support::type_text(&mut rt, "X");
    assert_eq!(rows(&rt)[0], "p some wordXs here");
}

/// `BLE-031`: of 1,800 blocks only those near the view are drawn, and a key works in the last ones too.
#[test]
fn ble031_only_blocks_near_the_view_are_drawn() {
    let text = (0..1_800).fold(String::new(), |all, n| all + &format!("Paragraph {n}\n\n"));
    let mut rt = open(&text);
    let built_blocks = |rt: &Runtime<Host>| {
        let all = rt.elements().into_iter();
        all.filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|key| key.starts_with("ed/text/"))
        })
        .count()
    };
    assert!(shows(&rt, "Paragraph 0") && !shows(&rt, "Paragraph 1799"));
    assert!((10..300).contains(&built_blocks(&rt)));
    let [left, top, width, height] = support::rect(&rt, "ed/scroll");
    rt.wheel(left + width / 2.0, top + height / 2.0, 200_000.0);
    support::settle(&mut rt);
    if !shows(&rt, "Paragraph 1799") {
        rt.wheel(left + width / 2.0, top + height / 2.0, -400_000.0);
        support::settle(&mut rt);
    }
    assert!(shows(&rt, "Paragraph 1799") && !shows(&rt, "Paragraph 20"));
    assert!((5..300).contains(&built_blocks(&rt)));
    caret(&mut rt, 1_799, 0);
    support::type_text(&mut rt, "X");
    assert_eq!(rows(&rt)[1_799], "p XParagraph 1799");
}

/// `BLE-032`, `BLE-017`, BJ3.2: several pasted lines become blocks as Markdown, in one step of undo.
#[test]
fn ble032_pasted_lines_become_blocks() {
    let mut rt = blank();
    rt.paste("# Title\n\n- one\n- **two**\n\nwords");
    support::settle(&mut rt);
    assert_eq!(rows(&rt), ["h1 Title", "-0 one", "-0 two", "p words"]);
    let two = &rt.state.ed.document().blocks()[2].text;
    assert!(two.styles().len() == 1 && two.styles()[0].style == TextStyle::Bold);
    rt.state.ed.undo();
    assert_eq!(rows(&rt), ["p "]);
}

/// `BLE-032`: in code pasted lines stay lines, and a cell takes one line.
#[test]
fn ble032_code_keeps_lines_and_a_cell_takes_one() {
    let mut rt = open("```\nab\n```");
    caret(&mut rt, 0, 1);
    rt.paste("# x\n- y\n");
    support::settle(&mut rt);
    assert_eq!(rows(&rt), ["code  a# x\n- y\nb"]);
    let mut rt = open("| a | b |\n|---|---|\n| c | d |");
    let cell = cell_key(&rt, 0, 1, 1);
    caret_in(&mut rt, &cell, 1);
    rt.paste("one\ntwo");
    support::settle(&mut rt);
    let row = rows(&rt);
    assert_eq!(row.len(), 1);
    assert!(row[0].starts_with("table a|b/c|d") && !row[0].contains('\n'));
    assert!(row[0].contains("one"));
}

/// `BLE-040`, `BLE-041`, BJ4.1: each save has a new request and cancels the open one; `Saved` shows only for the
/// present document.
#[test]
fn ble040_a_save_cancels_the_open_one() {
    let m = words();
    let mut rt = open("one");
    caret(&mut rt, 0, 3);
    support::type_text(&mut rt, "!");
    command(&mut rt, 's');
    let first = saved(&rt).0;
    support::type_text(&mut rt, "?");
    support::click(&mut rt, "ed/save");
    let (second, document) = saved(&rt);
    assert!(document == rt.state.ed.document());
    assert_ne!(first, second);
    assert!(
        rt.state
            .heard
            .iter()
            .any(|e| matches!(e, BlockEditorEvent::Cancelled(id) if *id == first))
    );
    assert_eq!(rt.state.ed.saved(first), Applied::Stale);
    caret(&mut rt, 0, 0);
    support::type_text(&mut rt, "X");
    assert_eq!(rt.state.ed.saved(second), Applied::Accepted);
    support::settle(&mut rt);
    assert!(rt.state.ed.is_changed() && !drawn_in(&rt, "ed/status").contains(&m.saved));
    support::press(&mut rt, Key::Backspace);
    assert!(!rt.state.ed.is_changed(), "it is equal to the saved one");
    support::type_text(&mut rt, "Y");
    command(&mut rt, 's');
    let third = saved(&rt).0;
    assert_eq!(rt.state.ed.saved(third), Applied::Accepted);
    support::settle(&mut rt);
    assert!(!rt.state.ed.is_changed() && drawn_in(&rt, "ed/status").contains(&m.saved));
}

/// `BLE-041`, BJ4.1: after a failure the reason of the host shows, and saving goes on.
#[test]
fn ble041_a_failure_shows_its_reason() {
    let mut rt = open("one");
    caret(&mut rt, 0, 3);
    support::type_text(&mut rt, "!");
    command(&mut rt, 's');
    let first = saved(&rt).0;
    let answer = rt.state.ed.save_failed(first, "The disk is full");
    assert_eq!(answer, Applied::Accepted);
    assert_eq!(rt.state.ed.save_failed(first, "Again"), Applied::Stale);
    support::settle(&mut rt);
    assert!(built(&rt, "ed/save-failed") && says(&mut rt, "The disk is full"));
    assert!(rt.state.ed.is_changed());
    command(&mut rt, 's');
    let second = saved(&rt).0;
    assert_ne!(first, second);
    assert_eq!(rt.state.ed.saved(second), Applied::Accepted);
    support::settle(&mut rt);
    assert!(!says(&mut rt, "The disk is full"));
}

/// `BLE-050`, BJ5.1: a document above a limit is refused and changes nothing; one exactly at it opens.
#[test]
fn ble050_a_document_above_a_limit_does_not_open() {
    let mut s = host("old");
    s.ed.set_limits(limits(2, 6, 4));
    assert_eq!(limit(s.ed.open_markdown("a\n\nb\n\nc")), "blocks");
    assert_eq!(limit(s.ed.open_markdown("1234567")), "text_bytes");
    let table = "| a | b | c |\n|---|---|---|\n| d | e | f |";
    assert_eq!(limit(s.ed.open_markdown(table)), "table_cells");
    s.ed.set_limits(limits(2_000, 1_048_576, 1_000));
    assert_eq!(
        limit(s.ed.open_markdown(&"ä".repeat(200_000))),
        "paragraph_effort"
    );
    assert_eq!(s.ed.document().to_markdown().trim(), "old");
    s.ed.set_limits(limits(2, 6, 4));
    s.ed.open_markdown("123\n\n456")
        .expect("it is at both limits");
}

/// `BLE-051`, BJ5.1: a letter, a paste and an action above a limit leave the document and the caret, and the
/// editor says so.
#[test]
fn ble051_what_exceeds_a_limit_is_taken_back() {
    let m = words();
    let mut rt = open("12345678");
    rt.state.ed.set_limits(limits(1, 10, 4));
    caret(&mut rt, 0, 4);
    support::type_text(&mut rt, "ab");
    assert_eq!(rows(&rt), ["p 1234ab5678"]);
    assert!(!built(&rt, "ed/refused"));
    support::type_text(&mut rt, "c");
    assert_eq!(rows(&rt), ["p 1234ab5678"]);
    assert!(built(&rt, "ed/refused") && says(&mut rt, &m.too_large));
    support::press(&mut rt, Key::Backspace);
    support::type_text(&mut rt, "X");
    assert_eq!(rows(&rt), ["p 1234aX5678"], "the caret is where it was");
    rt.paste("long");
    support::settle(&mut rt);
    assert_eq!(rows(&rt), ["p 1234aX5678"]);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rows(&rt), ["p 1234aX5678"], "a second block is too many");
    assert!(built(&rt, "ed/refused"));
    let same = rt.state.ed.change(|document| {
        let id = document.blocks()[0].id;
        document.duplicate(id)
    });
    assert!(!same);
    assert_eq!(rows(&rt).len(), 1);
}

/// `BLE-051`: a paste that costs the layout too much is taken back, and so is a row above `table_cells`.
#[test]
fn ble051_effort_and_cells_have_limits_too() {
    let mut rt = open("ab");
    caret(&mut rt, 0, 1);
    rt.paste("\u{20d0}".repeat(5_000));
    support::settle(&mut rt);
    assert_eq!(rows(&rt), ["p ab"]);
    assert!(built(&rt, "ed/refused"));
    let mut rt = open("| a | b |\n|---|---|\n| c | d |");
    rt.state.ed.set_limits(limits(9, 100, 4));
    let cell = cell_key(&rt, 0, 1, 1);
    caret_in(&mut rt, &cell, 1);
    menu(&mut rt, &words().row_insert);
    assert_eq!(rows(&rt), ["table a|b/c|d"]);
    assert!(built(&rt, "ed/refused"));
}

/// `BLE-050`, BJ5.1: long signs, joined letters, and hard names and cells within the limits are drawn.
#[test]
fn ble050_hostile_documents_within_the_limits_are_drawn() {
    let joined = "a".to_owned() + &"\u{20d0}".repeat(480);
    for markdown in [
        "#".repeat(5_000),
        "*".repeat(5_000),
        "> ".repeat(30) + "x",
        "`".repeat(5_000),
        joined.clone(),
        format!("| {joined} | b |\n|---|---|\n| c | {} |", "w".repeat(5_000)),
        format!("[{}](mention:{})", "n".repeat(5_000), "i".repeat(5_000)),
        "\u{202e}abc\u{0}\u{7}\u{200d}".to_owned(),
    ] {
        let mut rt = open(&markdown);
        support::type_text(&mut rt, "x");
        assert!(!rows(&rt).is_empty());
    }
}

/// `BLE-060`: each control is at least 44 points high where the kit asks for touch.
#[test]
fn ble060_controls_are_high_enough_for_a_finger() {
    let mut s = host("words\n\n- [ ] task");
    s.kit = s.kit.with_touch_controls(true);
    let mut rt = window(s, view);
    caret(&mut rt, 0, 0);
    let mut seen = 0;
    for e in rt.elements() {
        let control = ["button", "checkbox", "combobox", "menuitem"].contains(&e.role);
        if control && !e.exiting && !e.inert && e.visible[3] > 0.5 {
            let height = e.rect[3].max(e.target[3]);
            assert!(height >= 43.9, "{:?} is {height} high", e.key);
            seen += 1;
        }
    }
    assert!(seen > 10);
}

/// `BLE-060`: the divider has the color of `EditorTokens`, and distances follow the design layer.
#[test]
fn ble060_colors_and_distances_come_from_the_tokens() {
    let shown = |color: Option<Color>, by: f32| {
        let mut s = host("one\n\n---\n\ntwo");
        let mut tokens = s.kit.ext::<EditorTokens>().into_owned();
        tokens.divider = color.unwrap_or(tokens.divider);
        let mut design = s.kit.ext::<Design>().into_owned();
        for space in [
            &mut design.space.related,
            &mut design.space.group,
            &mut design.space.control,
        ] {
            *space *= by;
        }
        s.kit = s.kit.with_ext(tokens).with_ext(design);
        let mut rt = window(s, view);
        let place = support::rect(&rt, &text_key(&rt, 2));
        (magenta(&picture(&mut rt, WIDE)), place)
    };
    let (none, place) = shown(None, 1.0);
    assert_eq!(none, 0);
    assert!(shown(Some(Color::srgb(0x00FF_00FF)), 1.0).0 > 50);
    assert_ne!(shown(None, 4.0).1, place);
}

/// `BLE-061`: each block, cell and control has a name.
#[test]
fn ble061_each_block_and_control_has_a_name() {
    let mut rt = open(MIXED);
    controls_have_names(&rt);
    let mut keys: Vec<String> = [0, 3, 4, 5, 6].iter().map(|n| text_key(&rt, *n)).collect();
    keys.extend([cell_key(&rt, 2, 0, 0), cell_key(&rt, 2, 1, 1)]);
    let nodes = support::nodes(&mut rt);
    for key in keys {
        let node = nodes.iter().find(|node| node["key"] == key.as_str());
        let node = node.unwrap_or_else(|| panic!("{key} is not said"));
        assert!(
            node["name"].as_str().is_some_and(|name| !name.is_empty()),
            "{key}"
        );
    }
    let divider = format!("ed/block/{}", id(&rt, 1).0);
    let named = nodes.iter().any(|node| {
        node["key"] == divider.as_str()
            && node["name"].as_str().is_some_and(|name| !name.is_empty())
    });
    assert!(named, "the divider has a name");
    caret(&mut rt, 0, 0);
    support::click(&mut rt, "ed/tools/block");
    controls_have_names(&rt);
}

/// `BLE-061`, BJ1 with the keyboard alone: a heading, bold words, a list with two levels, a moved and a deleted
/// block.
#[test]
fn ble061_a_document_is_written_with_the_keyboard_alone() {
    let m = words();
    let mut s = host("x");
    s.ed.open(BlockDocument::new([(BlockKind::Paragraph, 0, "".into())]))
        .unwrap();
    let mut rt = window(s, view);
    let first = text_key(&rt, 0);
    support::tab_to(&mut rt, &first);
    support::type_text(&mut rt, "# ");
    support::type_text(&mut rt, "Title");
    support::press(&mut rt, Key::Enter);
    support::type_text(&mut rt, "- ");
    support::type_text(&mut rt, "one");
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Tab);
    support::type_text(&mut rt, "two");
    assert_eq!(rows(&rt), ["h1 Title", "-0 one", "-1 two"]);
    let second = text_key(&rt, 2);
    for _ in 0..20 {
        support::press_with(&mut rt, Key::Tab, Mods::SHIFT);
        if support::focused(&rt).starts_with("ed/tools") {
            break;
        }
    }
    for _ in 0..20 {
        if support::focused(&rt) == "ed/tools/block" {
            break;
        }
        support::press(&mut rt, Key::Right);
    }
    assert_eq!(support::focused(&rt), "ed/tools/block");
    support::press(&mut rt, Key::Enter);
    let on = |rt: &Runtime<Host>| {
        let all = rt.elements();
        let found = all.into_iter().find(|e| e.focused);
        found.and_then(|e| e.accessible_name).unwrap_or_default()
    };
    for _ in 0..30 {
        if on(&rt) == m.delete_block {
            break;
        }
        support::press(&mut rt, Key::Down);
    }
    assert_eq!(on(&rt), m.delete_block);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rows(&rt).len(), 2);
    assert!(!built(&rt, &second));
}

/// `BLE-062`: in the narrow form the toolbar is one line that scrolls.
#[test]
fn ble062_the_narrow_toolbar_is_one_line() {
    let mut s = host("words");
    s.stacked = true;
    let rt = window_of(s, view, (360.0, 640.0));
    let middle = |key: &str| {
        let r = support::rect(&rt, key);
        r[1] + r[3] / 2.0
    };
    let first = middle("ed/tools/undo");
    for key in ["bold", "link", "table", "rule"] {
        assert!(
            (middle(&format!("ed/tools/{key}")) - first).abs() < 3.0,
            "{key}"
        );
    }
    let scrolls = rt
        .elements()
        .into_iter()
        .any(|e| e.scroll_axes[0] && e.rect[1] <= first && e.rect[1] + e.rect[3] >= first);
    assert!(scrolls);
}

/// `BLE-063`: without a handler the document shows, without tools, and nothing changes it.
#[test]
fn ble063_without_a_handler_nothing_changes() {
    let mut s = host("words\n\n- [ ] task\n\n| a | b |\n|---|---|\n| c | d |");
    s.handler = false;
    let mut rt = window(s, view);
    let before = rows(&rt);
    assert!(shows(&rt, "words") && shows(&rt, "task") && shows(&rt, "d"));
    for tool in ["undo", "bold", "link", "table", "image", "block"] {
        assert!(!enabled(&rt, &format!("ed/tools/{tool}")), "{tool}");
    }
    let task = format!("ed/task/{}", id(&rt, 1).0);
    for key in [text_key(&rt, 0), task, cell_key(&rt, 2, 1, 1)] {
        if built(&rt, &key) {
            rt.click(&key);
            support::settle(&mut rt);
        }
        support::type_text(&mut rt, "x/");
        support::press(&mut rt, Key::Enter);
        support::press(&mut rt, Key::Backspace);
        support::press_with(&mut rt, Key::Down, ALT_SHIFT);
        command(&mut rt, 'b');
    }
    assert_eq!(rows(&rt), before);
    assert!(rt.state.heard.is_empty());
}

/// `BLE-002`: a press on the box of a task changes whether it is done.
#[test]
fn ble002_the_box_of_a_task_is_its_kind() {
    let mut rt = open("- [ ] task");
    let task = format!("ed/task/{}", id(&rt, 0).0);
    support::click(&mut rt, &task);
    assert_eq!(rows(&rt), ["x0 task"]);
    rt.state.ed.undo();
    assert_eq!(rows(&rt), ["o0 task"]);
}

/// `BLE-070`: the debug output of state and events holds no text, no address and no letters of a search.
#[test]
fn ble070_state_and_events_show_no_text_in_their_debug_output() {
    let mut rt = open("topsecret [topsecret](https://topsecret.org)");
    caret(&mut rt, 0, 0);
    support::type_text(&mut rt, "@topsecret");
    command(&mut rt, 's');
    assert!(rt.state.heard.len() > 3);
    let said = format!("{:?} {:?}", rt.state.ed, rt.state.heard);
    assert!(!said.contains("topsecret") && !said.contains("topsec"));
}
