//! `formula-input@v1`: the button for formulas in the Markdown and the block editor.

use rune_kit_extended::model::editor::{BlockKind, TextChange};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorState, MarkdownEditor, MarkdownEditorState,
};
use rune_kit_extended::view::messages::MathInputMessages;

use crate::common::{keyed, press_named, select_all, window};
use crate::support::{click, focused, press, press_with, settle, type_text};

const SIZE: (f32, f32) = (900.0, 800.0);

struct Page<E> {
    kit: Kit,
    editor: E,
}

fn stack(editor: El, layer: Vec<El>) -> El {
    let mut all = col().w_full().h_full().child(editor);
    for el in layer {
        all = all.child(el);
    }
    all
}

fn markdown_page(s: &Page<MarkdownEditorState>, _: &mut Cx<Page<MarkdownEditorState>>) -> El {
    let mut layer = Vec::new();
    let editor = MarkdownEditor::new(
        |s: &Page<MarkdownEditorState>| &s.editor,
        |s: &mut Page<MarkdownEditorState>| &mut s.editor,
    )
    .on_event(|_, _, _| {})
    .build(s, &s.kit, &mut layer);
    stack(editor, layer)
}

fn block_page(s: &Page<BlockEditorState>, _: &mut Cx<Page<BlockEditorState>>) -> El {
    let mut layer = Vec::new();
    let editor = BlockEditor::new(
        |s: &Page<BlockEditorState>| &s.editor,
        |s: &mut Page<BlockEditorState>| &mut s.editor,
    )
    .on_event(|_, _, _| {})
    .build(s, &s.kit, &mut layer);
    stack(editor, layer)
}

type Markdown = Runtime<Page<MarkdownEditorState>>;
type Blocks = Runtime<Page<BlockEditorState>>;

/// A Markdown editor with this text and this selection; `|` stands for its ends.
fn markdown(text: &str) -> Markdown {
    let plain = text.replace('|', "");
    let start = text.find('|').expect("a caret");
    let end = text[start + 1..].find('|').map_or(start, |at| start + at);
    let mut editor = MarkdownEditorState::new("m");
    editor.open(plain).unwrap();
    assert!(editor.select(start..end));
    let kit = Kit::neutral(false);
    window(Page { kit, editor }, markdown_page, SIZE)
}

fn blocks(markdown: &str) -> Blocks {
    let mut editor = BlockEditorState::new("b");
    editor.open_markdown(markdown).unwrap();
    let kit = Kit::neutral(false);
    window(Page { kit, editor }, block_page, SIZE)
}

/// Opens the box and writes this formula into it instead of what it holds.
fn write<S: 'static>(rt: &mut Runtime<S>, editor: &str, tex: &str) {
    click(rt, &format!("{editor}/tools/formula"));
    fill(rt, editor, tex);
}

fn fill<S: 'static>(rt: &mut Runtime<S>, editor: &str, tex: &str) {
    click(rt, &format!("{editor}/formula-box/input/tex"));
    select_all(rt);
    type_text(rt, tex);
}

fn insert<S: 'static>(rt: &mut Runtime<S>, editor: &str) {
    click(rt, &format!("{editor}/formula-box/insert"));
    assert!(
        rt.find(&format!("{editor}/formula-box/insert")).is_none(),
        "the box stays open"
    );
}

fn own_line<S: 'static>(rt: &mut Runtime<S>, editor: &str) {
    let place = format!("{editor}/formula-box/place");
    press_named(rt, &place, &MathInputMessages::default().own_line);
}

fn in_line<S: 'static>(rt: &mut Runtime<S>, editor: &str) {
    let place = format!("{editor}/formula-box/place");
    press_named(rt, &place, &MathInputMessages::default().in_line);
}

/// `FOI-050`, FJ4.1: a formula in a sentence stands between dollar signs, as one step of undo.
#[test]
fn foi050_a_formula_in_a_sentence() {
    let mut rt = markdown("Let | be");
    write(&mut rt, "m", "x^2");
    in_line(&mut rt, "m");
    insert(&mut rt, "m");
    assert_eq!(rt.state.editor.text(), "Let $x^2$ be");
    rt.state.editor.undo();
    assert_eq!(rt.state.editor.text(), "Let  be", "one step of undo");
}

/// `FOI-050`: beside a letter, a digit, a dollar sign or a backslash the formula gets a space.
#[test]
fn foi050_a_formula_keeps_away_from_letters_and_digits() {
    for (before, after) in [
        ("a|b", "a $x$ b"),
        ("1|2", "1 $x$ 2"),
        ("5$|", "5$ $x$"),
        (r"\|)", r"\ $x$)"),
        ("(|)", "($x$)"),
        ("a | b", "a $x$ b"),
    ] {
        let mut rt = markdown(before);
        write(&mut rt, "m", "x");
        in_line(&mut rt, "m");
        insert(&mut rt, "m");
        assert_eq!(rt.state.editor.text(), after, "{before}");
    }
}

/// `FOI-050`: a formula on a line of its own is a paragraph, and a blank line in it is left out.
#[test]
fn foi050_a_formula_on_a_line_of_its_own() {
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    let mut rt = markdown("Before.|\n\nAfter.");
    write(&mut rt, "m", "a");
    press_with(&mut rt, Key::Enter, shift);
    press_with(&mut rt, Key::Enter, shift);
    type_text(&mut rt, "+b");
    own_line(&mut rt, "m");
    insert(&mut rt, "m");
    let text = rt.state.editor.text().trim_end();
    assert_eq!(text, "Before.\n\n$$\na\n+b\n$$\n\nAfter.");
    rt.state.editor.undo();
    assert_eq!(rt.state.editor.text(), "Before.\n\nAfter.");
}

/// `FOI-050`: what dollar signs cannot hold becomes a code block of the language `math`.
#[test]
fn foi050_what_dollar_signs_cannot_hold_becomes_a_code_block() {
    let tex = r"\text{a $b$ c}";
    for own in [true, false] {
        let mut rt = markdown("Before.\n\n|");
        write(&mut rt, "m", tex);
        if own {
            own_line(&mut rt, "m");
        } else {
            in_line(&mut rt, "m");
        }
        insert(&mut rt, "m");
        let text = rt.state.editor.text().to_owned();
        assert!(text.contains(&format!("```math\n{tex}\n```")), "{text}");
        assert!(text.starts_with("Before.\n\n"), "{text}");
    }
}

/// `FOI-051`, FJ4.1: a formula at the caret opens in the box and is changed in place; it can get a line of its own.
#[test]
fn foi051_the_formula_at_the_caret_is_changed_in_place() {
    let mut rt = markdown("Let $a|b$ be $c$.");
    click(&mut rt, "m/tools/formula");
    click(&mut rt, "m/formula-box/input/tex");
    press(&mut rt, Key::End);
    type_text(&mut rt, "+1");
    insert(&mut rt, "m");
    assert_eq!(rt.state.editor.text(), "Let $ab+1$ be $c$.");

    let mut rt = markdown("Let $a|b$ be.");
    click(&mut rt, "m/tools/formula");
    own_line(&mut rt, "m");
    insert(&mut rt, "m");
    let text = rt.state.editor.text();
    assert!(text.contains("\n\n$$\nab\n$$\n\n"), "{text}");
    assert!(!text.contains("$ab$"), "{text}");

    let mut rt = markdown("One.\n\n$$\na|b\n$$\n\nTwo.");
    write(&mut rt, "m", "c");
    insert(&mut rt, "m");
    assert_eq!(rt.state.editor.text(), "One.\n\n$$\nc\n$$\n\nTwo.");
}

/// `FOI-051`: selected words are the start of a new formula.
#[test]
fn foi051_selected_words_start_a_formula() {
    let mut rt = markdown("Let |x+y| be");
    click(&mut rt, "m/tools/formula");
    in_line(&mut rt, "m");
    insert(&mut rt, "m");
    assert_eq!(rt.state.editor.text(), "Let $x+y$ be");
}

/// `FOI-052`, FJ4.2: the button is off in code, except in a code block of the language `math`.
#[test]
fn foi052_the_button_is_off_in_code() {
    for (text, off) in [
        ("Some `a|b` code", true),
        ("```\na|b\n```", true),
        ("```rust\na|b\n```", true),
        ("```math\na|b\n```", false),
        ("Some a|b words", false),
    ] {
        let rt = markdown(text);
        assert_eq!(keyed(&rt, "m/tools/formula").disabled, off, "{text}");
    }
    let mut rt = markdown("```math\na|b\n```");
    write(&mut rt, "m", "c");
    insert(&mut rt, "m");
    assert_eq!(rt.state.editor.text(), "```math\nc\n```");
}

/// `FOI-052`, FJ4.2: Escape closes the box and leaves the document as it was.
#[test]
fn foi052_escape_leaves_the_document_as_it_was() {
    for before in ["Let | be", "Let $a|b$ be"] {
        let mut rt = markdown(before);
        write(&mut rt, "m", "z");
        press(&mut rt, Key::Escape);
        assert!(rt.find("m/formula-box/insert").is_none());
        assert_eq!(rt.state.editor.text(), before.replace('|', ""));
        assert!(!rt.state.editor.is_changed());
    }
}

/// `FOI-053`: if the document changed under the open box, the formula is added and replaces nothing.
#[test]
fn foi053_a_changed_document_loses_nothing() {
    for before in [
        "Let $a|b$ be",
        "Let |words| be",
        "One.\n\n$$\na|b\n$$\n\nTwo.",
    ] {
        let mut rt = markdown(before);
        write(&mut rt, "m", "z");
        let text = rt.state.editor.text().to_owned();
        let change = TextChange::between(&text, &format!("New. {text}")).unwrap();
        assert!(rt.state.editor.apply(&change));
        settle(&mut rt);
        insert(&mut rt, "m");
        let after = rt.state.editor.text();
        assert!(after.contains('z'), "{after}");
        // Every word and sign of the changed document is still there, in its order.
        let mut left = after.chars();
        for sign in format!("New. {text}").chars() {
            assert!(
                left.any(|c| c == sign),
                "{before}: {sign:?} is gone in {after}"
            );
        }
    }
}

fn first(rt: &Blocks) -> u64 {
    rt.state.editor.document().blocks()[0].id.0
}

/// The kinds and texts of a document, without the last empty paragraph that an editor may keep.
fn content(rt: &Blocks) -> Vec<(BlockKind, String)> {
    let all = rt.state.editor.document().blocks().iter();
    let mut all: Vec<_> = all
        .map(|b| (b.kind.clone(), b.text.text().to_owned()))
        .collect();
    while all
        .last()
        .is_some_and(|(k, t)| *k == BlockKind::Paragraph && t.is_empty())
    {
        all.pop();
    }
    all
}

/// `FOI-054`, FJ4.3: a formula in a sentence of the block editor, and one of its own as a block.
#[test]
fn foi054_formulas_in_the_block_editor() {
    let mut rt = blocks("Let be");
    let id = first(&rt);
    click(&mut rt, &format!("b/text/{id}"));
    press(&mut rt, Key::End);
    write(&mut rt, "b", "x^2");
    in_line(&mut rt, "b");
    insert(&mut rt, "b");
    assert_eq!(
        content(&rt),
        [(BlockKind::Paragraph, "Let be $x^2$".to_owned())]
    );

    let mut rt = blocks("Let be");
    let id = first(&rt);
    click(&mut rt, &format!("b/text/{id}"));
    press(&mut rt, Key::End);
    write(&mut rt, "b", "x^2");
    own_line(&mut rt, "b");
    insert(&mut rt, "b");
    assert_eq!(
        content(&rt),
        [
            (BlockKind::Paragraph, "Let be".to_owned()),
            (BlockKind::Formula, "x^2".to_owned())
        ]
    );
    rt.state.editor.undo();
    assert_eq!(content(&rt).len(), 1, "one step of undo");
}

/// `FOI-054`, FJ4.3: a formula of its own goes below the table of the caret, one in the line into the cell.
#[test]
fn foi054_a_formula_from_a_cell() {
    let table = "| A | B |\n| --- | --- |\n| one | two |\n\nAfter";
    let mut rt = blocks(table);
    let id = first(&rt);
    click(&mut rt, &format!("b/cell/{id}/1/0"));
    press(&mut rt, Key::End);
    write(&mut rt, "b", "x^2");
    own_line(&mut rt, "b");
    insert(&mut rt, "b");
    let all = content(&rt);
    assert!(matches!(all[0].0, BlockKind::Table(_)), "{all:?}");
    assert_eq!(all[1], (BlockKind::Formula, "x^2".to_owned()));
    assert_eq!(all[2], (BlockKind::Paragraph, "After".to_owned()));

    let mut rt = blocks(table);
    let id = first(&rt);
    click(&mut rt, &format!("b/cell/{id}/1/0"));
    press(&mut rt, Key::End);
    write(&mut rt, "b", "x^2");
    in_line(&mut rt, "b");
    insert(&mut rt, "b");
    let BlockKind::Table(table) = &content(&rt)[0].0 else {
        panic!("the table is gone");
    };
    assert_eq!(table.cell(1, 0).unwrap().text(), "one $x^2$");
}

/// `FOI-054`: the button opens a block of a formula in the box, and makes it a sentence if the user chooses the line.
#[test]
fn foi054_a_block_of_a_formula_opens_and_becomes_a_sentence() {
    let open = || {
        let mut rt = blocks("$$\nab\n$$");
        assert_eq!(content(&rt), [(BlockKind::Formula, "ab".to_owned())]);
        let id = first(&rt);
        click(&mut rt, &format!("b/block/{id}"));
        click(&mut rt, "b/tools/formula");
        rt
    };
    let mut rt = open();
    click(&mut rt, "b/formula-box/input/tex");
    press(&mut rt, Key::End);
    type_text(&mut rt, "+1");
    assert_eq!(focused(&rt), "b/formula-box/input/tex");
    insert(&mut rt, "b");
    assert_eq!(content(&rt), [(BlockKind::Formula, "ab+1".to_owned())]);

    let mut rt = open();
    in_line(&mut rt, "b");
    insert(&mut rt, "b");
    assert_eq!(content(&rt), [(BlockKind::Paragraph, "$ab$".to_owned())]);
}

/// `FOI-052` in the block editor: off in code, and Escape changes nothing.
#[test]
fn foi052_code_and_escape_in_the_block_editor() {
    let mut rt = blocks("```rust\nab\n```");
    let id = first(&rt);
    click(&mut rt, &format!("b/text/{id}"));
    assert!(keyed(&rt, "b/tools/formula").disabled);

    let mut rt = blocks("Let be");
    let before = rt.state.editor.document().clone();
    let id = first(&rt);
    click(&mut rt, &format!("b/text/{id}"));
    write(&mut rt, "b", "z");
    press(&mut rt, Key::Escape);
    assert!(rt.find("b/formula-box/insert").is_none());
    assert_eq!(rt.state.editor.document(), &before);
}
