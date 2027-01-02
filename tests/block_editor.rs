//! The block editor (`block-editor@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(feature = "editors")]

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::editor::{BlockKind, BlockLimits, BlockPlace};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, MentionChoice, read_blocks,
};
use rune_kit_extended::view::tokens::Design;

#[path = "support/spacing.rs"]
mod spacing;
#[path = "support/editor_window.rs"]
mod window;

use window::{COMMAND, chord, click, focused, has, nodes, press, save, says, settle, write};

const TEXT: &str = "# Delivery\n\nThe parts arrive on **12 May**.\n\n- [x] Room booked\n- [ ] Papers signed\n\n| Part | Number |\n| --- | ---: |\n| Desk | 4 |\n\n> Ask [Ben](https://a.example/ben) for the key.\n";

const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    ..COMMAND
};
const MOVE: Mods = Mods { alt: true, ..SHIFT };

struct App {
    kit: Kit,
    state: BlockEditorState,
    events: Vec<BlockEditorEvent>,
    listens: bool,
    stacked: bool,
    size: (f32, f32),
}

fn app(text: &str) -> App {
    let mut state = BlockEditorState::new("e");
    state.open_markdown(text).unwrap();
    App {
        kit: Kit::neutral(false),
        state,
        events: Vec::new(),
        listens: true,
        stacked: false,
        size: (1000.0, 700.0),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut editor = BlockEditor::new(|app: &App| &app.state, |app: &mut App| &mut app.state)
        .stacked(app.stacked)
        .mentions(true)
        .image_button(true);
    if app.listens {
        editor = editor.on_event(|app, event, _| app.events.push(event));
    }
    let editor = editor.build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(editor)
        .children(layer)
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// The element key of the text of the block at `at`.
fn text_key(rt: &Runtime<App>, at: usize) -> String {
    format!("e/text/{}", rt.state.state.document().blocks()[at].id.0)
}

fn cell_key(rt: &Runtime<App>, at: usize, row: usize, column: usize) -> String {
    let id = rt.state.state.document().blocks()[at].id.0;
    format!("e/cell/{id}/{row}/{column}")
}

/// Puts the caret at the end of the block at `at`, or at its start.
fn go(rt: &mut Runtime<App>, at: usize, end: bool) {
    let key = text_key(rt, at);
    click(rt, &key);
    press(rt, if end { Key::End } else { Key::Home });
}

fn markdown(rt: &Runtime<App>) -> String {
    rt.state.state.document().to_markdown()
}

/// An editor with this text and the caret at its end.
fn writing(text: &str) -> Runtime<App> {
    let mut rt = run(app(text));
    let last = rt.state.state.document().blocks().len() - 1;
    go(&mut rt, last, true);
    rt
}

fn letters(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        write(rt, &c.to_string());
    }
}

#[test]
fn ble010_enter_parts_a_block_and_backspace_joins_it() {
    let mut rt = writing("One two");
    for _ in 0..3 {
        press(&mut rt, Key::Left);
    }
    press(&mut rt, Key::Enter);
    assert_eq!(markdown(&rt), "One\n\ntwo\n");
    write(&mut rt, "New ");
    assert_eq!(markdown(&rt), "One\n\nNew two\n", "the caret went along");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.state.document().blocks().len(), 1);
    chord(&mut rt, Key::Enter, SHIFT);
    assert_eq!(
        rt.state.state.document().blocks().len(),
        1,
        "Shift and Enter begin a line in the same block"
    );
    assert!(
        rt.state
            .events
            .iter()
            .all(|e| *e == BlockEditorEvent::Changed),
        "{:?}",
        rt.state.events
    );
}

#[test]
fn ble011_signs_at_the_start_make_blocks() {
    for (typed, now) in [
        ("# A", "# A\n"),
        ("### A", "### A\n"),
        ("- A", "- A\n"),
        ("1. A", "1. A\n"),
        ("[] A", "- [ ] A\n"),
        ("- [ ] A", "- [ ] A\n"),
        ("> A", "> A\n"),
        ("#A", "#A\n"),
    ] {
        let mut rt = writing("");
        letters(&mut rt, typed);
        assert_eq!(markdown(&rt), now, "{typed}");
    }
    // One step of undo gives the sign back.
    let mut rt = writing("");
    letters(&mut rt, "# ");
    assert_eq!(
        rt.state.state.document().blocks()[0].kind,
        BlockKind::Heading(1)
    );
    chord(&mut rt, Key::Command('z'), COMMAND);
    let block = rt.state.state.document().blocks()[0].clone();
    assert_eq!(
        (&block.kind, block.text.text()),
        (&BlockKind::Paragraph, "# ")
    );
    // Lines of signs become a divider and code.
    let mut rt = writing("");
    letters(&mut rt, "---");
    press(&mut rt, Key::Enter);
    write(&mut rt, "A");
    assert_eq!(markdown(&rt), "---\n\nA\n");
    let mut rt = writing("");
    letters(&mut rt, "```rust");
    press(&mut rt, Key::Enter);
    write(&mut rt, "  a");
    press(&mut rt, Key::Enter);
    write(&mut rt, "b");
    assert_eq!(markdown(&rt), "```rust\n  a\n  b\n```\n");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Enter);
    write(&mut rt, "Behind");
    assert_eq!(markdown(&rt), "```rust\n  a\n  b\n```\n\nBehind\n");
}

#[test]
fn ble012_the_command_menu_makes_every_kind_of_block() {
    let mut rt = writing("Words");
    write(&mut rt, " ");
    write(&mut rt, "/");
    assert!(has(&mut rt, "option", "Quote") || says(&mut rt, "Quote"));
    letters(&mut rt, "tab");
    press(&mut rt, Key::Enter);
    let kinds = |rt: &Runtime<App>| {
        let blocks = rt.state.state.document().blocks();
        blocks.iter().map(|b| b.kind.clone()).collect::<Vec<_>>()
    };
    assert!(matches!(
        kinds(&rt)[..],
        [BlockKind::Paragraph, BlockKind::Table(_), ..]
    ));
    write(&mut rt, "X");
    assert!(markdown(&rt).starts_with("Words"), "{}", markdown(&rt));
    assert!(
        markdown(&rt).contains('X'),
        "the caret is in the first cell"
    );
    chord(&mut rt, Key::Command('z'), COMMAND);
    chord(&mut rt, Key::Command('z'), COMMAND);
    assert_eq!(
        rt.state.state.document().blocks()[0].text.text(),
        "Words /tab"
    );
    // Escape leaves the letters as they are, and a slash in a word opens nothing.
    let mut rt = writing("");
    write(&mut rt, "/");
    press(&mut rt, Key::Escape);
    assert!(!says(&mut rt, "Quote"));
    letters(&mut rt, "x a/b");
    assert!(!says(&mut rt, "Numbered list"));
    assert_eq!(rt.state.state.document().blocks()[0].text.text(), "/x a/b");
    // With the arrows.
    let mut rt = writing("");
    write(&mut rt, "/");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    write(&mut rt, "A");
    assert_eq!(markdown(&rt), "# A\n");
}

#[test]
fn ble022_mentions_come_from_the_host() {
    let mut rt = writing("Ask");
    write(&mut rt, " ");
    write(&mut rt, "@");
    write(&mut rt, "b");
    let wanted: Vec<_> = rt
        .state
        .events
        .iter()
        .filter_map(|event| match event {
            BlockEditorEvent::MentionsWanted { request, query } => Some((*request, query.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(wanted.len(), 2);
    assert_eq!(wanted[1].1, "b");
    assert!(
        rt.state
            .events
            .contains(&BlockEditorEvent::Cancelled(wanted[0].0))
    );
    let ben = MentionChoice {
        id: Id::new("u-7"),
        name: "Ben [Berg]".into(),
        detail: "Workshop".into(),
    };
    let found = Loadable::Ready(vec![ben]);
    assert_eq!(
        rt.state.state.mentions(wanted[0].0, found.clone()),
        Applied::Stale
    );
    assert!(says(&mut rt, "Loading") || !says(&mut rt, "Workshop"));
    assert_eq!(
        rt.state.state.mentions(wanted[1].0, found),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(says(&mut rt, "Workshop"));
    press(&mut rt, Key::Enter);
    write(&mut rt, "now");
    let block = &rt.state.state.document().blocks()[0];
    assert_eq!(block.text.text(), "Ask @Ben [Berg] now");
    let again = rune_kit_extended::view::editor::read_blocks(&markdown(&rt)).document;
    assert_eq!(
        again.blocks()[0].text,
        block.text,
        "Markdown keeps who it is"
    );
    // Backspace takes a name as a whole.
    for _ in 0..5 {
        press(&mut rt, Key::Backspace);
    }
    let left = rt.state.state.document().blocks()[0].text.text().to_owned();
    assert!(left == "Ask " || left == "Ask", "{left:?}");
}

#[test]
fn ble015_formats_and_links_work_with_keys_and_buttons() {
    let mut rt = writing("One two");
    for _ in 0..3 {
        chord(&mut rt, Key::Left, SHIFT);
    }
    chord(&mut rt, Key::Command('b'), COMMAND);
    assert_eq!(markdown(&rt), "One **two**\n");
    click(&mut rt, "e/tools/italic");
    assert_eq!(markdown(&rt), "One **_two_**\n");
    chord(&mut rt, Key::Command('z'), COMMAND);
    chord(&mut rt, Key::Command('z'), COMMAND);
    assert_eq!(markdown(&rt), "One two\n", "each format is one step");
    press(&mut rt, Key::End);
    for _ in 0..3 {
        chord(&mut rt, Key::Left, SHIFT);
    }
    chord(&mut rt, Key::Command('k'), COMMAND);
    write(&mut rt, "javascript:x");
    press(&mut rt, Key::Enter);
    assert_eq!(
        markdown(&rt),
        "One two\n",
        "a refused address changes nothing"
    );
    chord(&mut rt, Key::Command('a'), COMMAND);
    write(&mut rt, "https://a.example/(b)");
    press(&mut rt, Key::Enter);
    let link = rune_kit_extended::view::editor::read_blocks(&markdown(&rt)).document;
    assert_eq!(
        link.blocks()[0].text,
        rt.state.state.document().blocks()[0].text
    );
    assert!(markdown(&rt).contains("[two](") || markdown(&rt).contains("[two](<"));
    // The box reports the address and removes it.
    chord(&mut rt, Key::Command('k'), COMMAND);
    click(&mut rt, "e/link-box/open");
    assert!(matches!(
        rt.state.events.last(),
        Some(BlockEditorEvent::Link(LinkTarget::Address(_)))
    ));
    chord(&mut rt, Key::Command('k'), COMMAND);
    click(&mut rt, "e/link-box/remove");
    assert_eq!(markdown(&rt), "One two\n");
}

#[test]
fn ble014_and_ble016_blocks_move_and_change_their_level() {
    let mut rt = run(app("- a\n- b\n- c\n"));
    go(&mut rt, 1, true);
    press(&mut rt, Key::Tab);
    assert_eq!(markdown(&rt), "- a\n  - b\n- c\n");
    chord(&mut rt, Key::Tab, SHIFT);
    assert_eq!(markdown(&rt), "- a\n- b\n- c\n");
    chord(&mut rt, Key::Up, MOVE);
    assert_eq!(markdown(&rt), "- b\n- a\n- c\n");
    write(&mut rt, "!");
    assert_eq!(markdown(&rt), "- b!\n- a\n- c\n", "the caret went along");
    click(&mut rt, "e/tools/block");
    click(&mut rt, "e/block-menu/duplicate");
    assert_eq!(rt.state.state.document().blocks().len(), 4);
    click(&mut rt, "e/tools/block");
    click(&mut rt, "e/block-menu/delete");
    assert_eq!(rt.state.state.document().blocks().len(), 3);
    click(&mut rt, "e/tools/kind");
    click(&mut rt, "e/kind/quote");
    assert!(markdown(&rt).contains("> "), "{}", markdown(&rt));
    // Tab leaves the text where there is no level to change.
    let mut rt = writing("Words");
    let before = focused(&mut rt);
    press(&mut rt, Key::Tab);
    assert_ne!(focused(&mut rt), before);
    assert_eq!(markdown(&rt), "Words\n");
}

#[test]
fn ble023_tables_are_written_in_place() {
    let mut rt = run(app(TEXT));
    let key = cell_key(&rt, 4, 1, 0);
    click(&mut rt, &key);
    press(&mut rt, Key::End);
    write(&mut rt, "s");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::End);
    write(&mut rt, "2");
    assert!(
        markdown(&rt).contains("| Desks | 42 |"),
        "{}",
        markdown(&rt)
    );
    for (entry, now) in [
        ("row-insert", "| Desks | 42 |\n| | |"),
        ("row-delete", "| Desks | 42 |\n\n"),
        ("column-insert", "| Desks | 42 | |"),
        ("column-delete", "| Desks | 42 |\n"),
        ("align-center", ":-:"),
    ] {
        click(&mut rt, "e/tools/block");
        click(&mut rt, &format!("e/block-menu/{entry}"));
        assert!(markdown(&rt).contains(now), "{entry}: {}", markdown(&rt));
    }
    // Enter goes down, and out of the last row.
    let key = cell_key(&rt, 4, 0, 0);
    click(&mut rt, &key);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::End);
    write(&mut rt, " Now");
    let blocks = rt.state.state.document().blocks();
    assert!(blocks[5].text.text().ends_with(" Now"), "{}", markdown(&rt));
}

#[test]
fn ble030_the_arrows_cross_all_blocks() {
    let mut rt = run(app(
        "One\n\n---\n\n- two\n\n| a | b |\n| --- | --- |\n| c | d |\n\nEnd\n",
    ));
    go(&mut rt, 0, true);
    let mut seen = vec![focused(&mut rt)];
    for _ in 0..6 {
        press(&mut rt, Key::Down);
        seen.push(focused(&mut rt));
    }
    assert!(seen.iter().all(|name| !name.is_empty()), "{seen:?}");
    press(&mut rt, Key::End);
    write(&mut rt, "!");
    assert!(
        markdown(&rt).ends_with("End!\n"),
        "{seen:?} {}",
        markdown(&rt)
    );
    for _ in 0..6 {
        press(&mut rt, Key::Up);
    }
    press(&mut rt, Key::End);
    write(&mut rt, "!");
    assert!(markdown(&rt).starts_with("One!\n"), "{}", markdown(&rt));
    // The divider can be reached and removed.
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Delete);
    assert!(!markdown(&rt).contains("\n---\n"), "{}", markdown(&rt));
}

#[test]
fn ble032_a_paste_of_lines_becomes_blocks() {
    let mut rt = writing("Start");
    write(&mut rt, " ");
    write(&mut rt, "one\n\n- two\n- three\n\n## Four");
    assert_eq!(markdown(&rt), "Start one\n\n- two\n- three\n\n## Four\n");
    chord(&mut rt, Key::Command('z'), COMMAND);
    assert_eq!(rt.state.state.document().blocks().len(), 1, "one step");
    // In code every line stays as it is.
    let mut rt = writing("```\na\n```");
    write(&mut rt, "\n- b\n# c");
    assert_eq!(markdown(&rt), "```\na\n- b\n# c\n```\n");
}

#[test]
fn ble021_a_picture_comes_from_the_host() {
    let mut rt = writing("Plan");
    click(&mut rt, "e/tools/image");
    let Some(BlockEditorEvent::ImageWanted(request)) = rt.state.events.last().cloned() else {
        panic!("{:?}", rt.state.events);
    };
    assert_eq!(
        rt.state.state.insert_image(RequestId(999), "x", "y"),
        Applied::Stale
    );
    assert_eq!(
        rt.state.state.insert_image(request, "The plan", "plan.png"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert_eq!(markdown(&rt), "Plan\n\n![The plan](plan.png)\n");
    assert_eq!(
        rt.state.state.insert_image(request, "x", "y"),
        Applied::Stale
    );
}

/// The open request for a picture.
fn wanted(rt: &Runtime<App>) -> RequestId {
    let events = rt.state.events.iter().rev();
    let mut wanted = events.filter_map(|event| match event {
        BlockEditorEvent::ImageWanted(request) => Some(*request),
        _ => None,
    });
    wanted.next().unwrap()
}

#[test]
fn ble021_a_picture_is_never_replaced_by_another_block() {
    for (button, there) in [("image", "![]()"), ("table", "|"), ("rule", "---")] {
        let mut rt = run(app("![](a.png)"));
        go(&mut rt, 0, true);
        click(&mut rt, &format!("e/tools/{button}"));
        let now = markdown(&rt);
        assert!(now.starts_with("![](a.png)\n\n"), "{now}");
        assert!(now.contains(there), "{now}");
    }
    let mut document = read_blocks("![](a.png)").document;
    let id = document.blocks()[0].id;
    document.set_kind(id, BlockKind::Heading(1)).unwrap();
    assert!(document.to_markdown().starts_with("![](a.png)"));
}

#[test]
fn ble021_the_picture_comes_to_the_words_that_were_typed_meanwhile() {
    let mut rt = writing("Plan");
    click(&mut rt, "e/tools/image");
    let request = wanted(&rt);
    write(&mut rt, "Ours");
    let answer = rt.state.state.insert_image(request, "The plan", "a.png");
    assert_eq!(answer, Applied::Accepted);
    assert_eq!(markdown(&rt), "Plan\n\n![Ours](a.png)\n");
}

#[test]
fn ble051_a_paste_that_fits_is_taken_after_one_that_did_not() {
    let mut rt = writing("```\na\n```");
    rt.state.state.set_limits(BlockLimits {
        text_bytes: 20,
        ..BlockLimits::default()
    });
    write(&mut rt, &"x\n".repeat(50));
    assert_eq!(markdown(&rt), "```\na\n```\n");
    write(&mut rt, "\nb\nc");
    assert_eq!(markdown(&rt), "```\na\nb\nc\n```\n");
}

#[test]
fn ble032_a_paste_that_begins_with_a_line_break_parts_the_block() {
    let mut rt = writing("One");
    write(&mut rt, "\n- b\n- c");
    assert_eq!(markdown(&rt), "One\n\n- b\n- c\n");
}

#[test]
fn ble022_undo_cancels_the_open_question_for_names() {
    let mut rt = writing("One");
    write(&mut rt, " @");
    write(&mut rt, "b");
    let events = rt.state.events.iter().rev();
    let mut asked = events.filter_map(|event| match event {
        BlockEditorEvent::MentionsWanted { request, .. } => Some(*request),
        _ => None,
    });
    let asked = asked.next().unwrap();
    chord(&mut rt, Key::Command('z'), COMMAND);
    let cancelled = BlockEditorEvent::Cancelled(asked);
    assert!(rt.state.events.contains(&cancelled));
}

#[test]
fn ble050_addresses_and_languages_count() {
    let limits = BlockLimits {
        text_bytes: 20,
        ..BlockLimits::default()
    };
    let long = "x".repeat(30);
    for text in [
        format!("[a]({long})"),
        format!("[a](mention:{long})"),
        format!("![a]({long})"),
        format!("```{long}\na\n```"),
        format!("|[a]({long})|\n|---|"),
    ] {
        let document = read_blocks(&text).document;
        assert!(document.check(&limits).is_err(), "{text}");
    }
}

#[test]
fn ble040_the_host_answers_when_it_has_saved() {
    let mut rt = writing("# Title\n\nOne");
    write(&mut rt, "!");
    assert!(says(&mut rt, "Not saved yet"));
    chord(&mut rt, Key::Command('s'), COMMAND);
    let first = saves(&rt)[0];
    write(&mut rt, "!");
    chord(&mut rt, Key::Command('s'), COMMAND);
    let second = saves(&rt)[1];
    assert!(
        rt.state
            .events
            .contains(&BlockEditorEvent::Cancelled(first))
    );
    assert_eq!(rt.state.state.saved(first), Applied::Stale);
    assert_eq!(
        rt.state.state.save_failed(second, "The disk is full."),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(says(&mut rt, "The disk is full."));
    click(&mut rt, "e/save");
    let third = saves(&rt)[2];
    let here = text_key(&rt, 1);
    let name = nodes(&mut rt)
        .iter()
        .find(|n| n["key"] == here.as_str())
        .map(|n| n["name"].clone());
    assert_eq!(
        name.unwrap(),
        focused(&mut rt).as_str(),
        "the caret stays where it was"
    );
    write(&mut rt, "?");
    assert_eq!(rt.state.state.saved(third), Applied::Accepted);
    assert!(rt.state.state.is_changed(), "what came later is not saved");
    press(&mut rt, Key::Backspace);
    assert!(!rt.state.state.is_changed());
}

fn saves(rt: &Runtime<App>) -> Vec<RequestId> {
    let events = rt.state.events.iter();
    let saves = events.filter_map(|event| match event {
        BlockEditorEvent::Save { request, .. } => Some(*request),
        _ => None,
    });
    saves.collect()
}

#[test]
fn ble050_nothing_goes_above_the_limits() {
    let mut rt = writing("One");
    rt.state.state.set_limits(BlockLimits {
        text_bytes: 8,
        blocks: 2,
        ..BlockLimits::default()
    });
    write(&mut rt, " and more");
    assert_eq!(markdown(&rt), "One\n");
    assert!(nodes(&mut rt).iter().any(|n| n["role"] == "alert") || says(&mut rt, "too large"));
    write(&mut rt, "!");
    assert_eq!(markdown(&rt), "One!\n");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.document().blocks().len(), 2);
    assert!(rt.state.state.open_markdown("A long text").is_err());
    assert_eq!(rt.state.state.document().blocks().len(), 2);
    // Joined and invisible characters would stop the window.
    let mut rt = writing("One");
    write(&mut rt, &"\u{200d}".repeat(200_000));
    assert_eq!(markdown(&rt), "One\n");
    assert!(
        rt.state
            .state
            .open_markdown(&"\u{200d}".repeat(200_000))
            .is_err()
    );
}

/// Opened, drawn and pasted: it is refused, or shown at once.
#[test]
fn sec006_no_repeated_sign_takes_long() {
    for (part, bytes) in [
        ("$a$ ", 780_000),
        ("$$5 ", 780_000),
        ("| $$5", 390_000),
        ("*$$", 390_000),
        ("-> ", 400_000),
        ("->", 400_000),
        ("-->\\($", 400_000),
        ("\r5 ", 1_000_000),
        ("a $x$ b\n", 1_000_000),
        ("[a](b) $x$\n", 1_000_000),
        ("$a$\n:", 1_000_000),
        (">a\n>b $x$\n", 1_000_000),
        ("> a\n", 1_000_000),
        ("$<a$ ", 1_000_000),
    ] {
        let text = part.repeat(bytes / part.len());
        let begun = std::time::Instant::now();
        let mut state = BlockEditorState::new("e");
        if state.open_markdown(&text).is_ok() {
            let mut opened = app("One");
            opened.state = state;
            run(opened);
        }
        let mut rt = writing("One");
        write(&mut rt, &format!("\n{text}"));
        settle(&mut rt);
        let _ = read_blocks(&text.repeat(4));
        let took = begun.elapsed().as_secs_f32();
        println!("{part:?}: {took:.1} s");
        // Without optimization everything takes longer, and the tests of other programs run beside this one.
        let most = if cfg!(debug_assertions) { 30.0 } else { 10.0 };
        assert!(took < most, "{part:?} took {took} s");
    }
}

/// Dense texts that are each within the limit are not when they stand together.
#[test]
fn sec006_blocks_near_each_other_count_together() {
    let one = "->".repeat(6_000);
    let mut state = BlockEditorState::new("e");
    state.open_markdown(&one).unwrap();
    assert!(state.open_markdown(&vec![one; 40].join("\n\n")).is_err());
}

#[test]
fn sec006_everyday_texts_of_any_script_open() {
    for sentence in [
        "The office -> see https://example.com/a_(b), or (c); it costs $5. ",
        "السلام عليكم ورحمة الله وبركاته. ",
        "我们明天上午在办公室见面，请带上文件。",
        "मैं कल सुबह कार्यालय में आपसे मिलूँगा। ",
        "เราจะพบกันที่สำนักงานพรุ่งนี้เช้า ",
        "Мы встретимся завтра утром в офисе. ",
    ] {
        let paragraph = sentence.repeat(600 / sentence.chars().count());
        let text = vec![paragraph; 300].join("\n\n");
        let mut state = BlockEditorState::new("e");
        state.open_markdown(&text).expect(sentence);
        assert_eq!(state.document().blocks().len(), 300);
    }
}

#[test]
fn ble063_without_a_listener_the_document_is_only_read() {
    let mut read = app(TEXT);
    read.listens = false;
    let mut rt = run(read);
    assert!(!has(&mut rt, "toolbar", "Formatting"));
    let before = markdown(&rt);
    let key = text_key(&rt, 1);
    click(&mut rt, &key);
    write(&mut rt, "x");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Backspace);
    assert_eq!(markdown(&rt), before);
    assert!(says(&mut rt, "The parts arrive on 12 May."));
}

#[test]
fn ble070_no_debug_output_shows_the_text() {
    let mut rt = writing("Secret word");
    write(&mut rt, "!");
    chord(&mut rt, Key::Command('s'), COMMAND);
    let shown = format!("{:?} {:?}", rt.state.state, rt.state.events);
    assert!(!shown.contains("Secret"), "{shown}");
}

#[test]
fn ble060_the_pictures_and_the_distances() {
    for (dark, wide, name) in [
        (false, true, "light"),
        (true, true, "dark"),
        (false, false, "light-phone"),
        (true, false, "dark-phone"),
    ] {
        let mut one = app(TEXT);
        one.kit = Kit::neutral(dark);
        if !wide {
            one.stacked = true;
            one.size = (390.0, 760.0);
        }
        let size = one.size;
        let mut rt = run(one);
        rt.set_srgb_blend(true);
        rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
        go(&mut rt, 1, true);
        save(&mut rt, "editors", &format!("blocks-{name}.png"), size);
        let near = spacing::too_close(&rt, rt.state.kit.ext::<Design>().spacing(), |a, b| {
            a.contains("/text/") && b.contains("/text/")
        });
        assert!(near.is_empty(), "{name}: {near:?}");
        write(&mut rt, " /");
        save(&mut rt, "editors", &format!("blocks-{name}-menu.png"), size);
    }
}

#[test]
fn ble060_a_finger_finds_every_control() {
    let mut app = app(TEXT);
    app.kit = app.kit.with_touch_controls(true);
    let mut rt = run(app);
    go(&mut rt, 1, true);
    let mut found = 0;
    for menu in ["", "e/tools/kind", "e/tools/block"] {
        if !menu.is_empty() {
            click(&mut rt, menu);
        }
        for node in nodes(&mut rt) {
            let role = node["role"].as_str().unwrap_or_default();
            if !matches!(role, "button" | "checkbox" | "check-box")
                && !role.starts_with("menu-item")
            {
                continue;
            }
            found += 1;
            let height = node["bounds"][3].as_f64().unwrap();
            assert!(height >= 44.0, "{} is {height} points high", node["key"]);
        }
        press(&mut rt, Key::Escape);
    }
    assert!(found > 20, "{found}");
}

/// Without a limit on the time, which depends on the machine; `--nocapture` shows it.
#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn ble031_a_key_in_a_large_document() {
    let text = TEXT.repeat(300);
    let start = std::time::Instant::now();
    let mut rt = run(app(&text));
    println!("open: {:?}", start.elapsed());
    go(&mut rt, 1, true);
    let start = std::time::Instant::now();
    for _ in 0..5 {
        rt.key(rune_kit_extended::rune::KeyEvent::from(Key::Text(
            "a".into(),
        )));
        rt.frame(1.0 / 60.0);
    }
    println!("a key: {:?}", start.elapsed() / 5);
    let start = std::time::Instant::now();
    press(&mut rt, Key::Enter);
    println!("Enter and 40 frames: {:?}", start.elapsed());
    let last = rt.state.state.document().blocks().last().unwrap().id;
    assert!(rt.state.state.change(|_| Some(BlockPlace::new(last, 0))));
}
/// Texts that nobody writes, but that a file may hold. The limit is far above what any machine needs.
#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn ble051_no_document_stops_the_application() {
    for (name, text) in [
        ("signs", "!".repeat(400_000)),
        ("arabic", "\u{0628}\u{0633}".repeat(50_000)),
        ("bold", "**a** b ".repeat(20_000)),
        ("mentions", "[@a](mention:b) ".repeat(10_000)),
        ("blocks", "- a **b** c\n".repeat(2_000)),
        (
            "cells",
            format!(
                "|{}\n|{}\n|{}",
                "a|".repeat(500),
                "---|".repeat(500),
                "b|".repeat(500)
            ),
        ),
    ] {
        let mut a = app("");
        let start = std::time::Instant::now();
        if a.state.open_markdown(&text).is_err() {
            println!("{name} refused {:?}", start.elapsed());
            continue;
        }
        let read = start.elapsed();
        let start = std::time::Instant::now();
        let mut rt = run(a);
        let first = start.elapsed();
        let start = std::time::Instant::now();
        let key = if name == "cells" {
            cell_key(&rt, 0, 0, 0)
        } else {
            text_key(&rt, 0)
        };
        rt.click(&key);
        rt.frame(1.0 / 60.0);
        rt.key(rune_kit_extended::rune::KeyEvent::from(Key::Text(
            "a".into(),
        )));
        rt.frame(1.0 / 60.0);
        assert!(start.elapsed().as_secs() < 20, "{name}");
        let start_write = std::time::Instant::now();
        let written = rt.state.state.document().to_markdown().len();
        assert!(start_write.elapsed().as_secs() < 5, "{name}: {written}");
        println!(
            "{name}: read {read:?}, draw {first:?}, click and key {:?}",
            start.elapsed()
        );
    }
}

#[test]
fn ble004_and_ble005_a_new_document_begins_anew() {
    let mut rt = writing("One");
    write(&mut rt, "!");
    chord(&mut rt, Key::Command('s'), COMMAND);
    let request = saves(&rt)[0];
    let html = "Two\n\n<div>\nThree\n</div>\n";
    rt.state.state.open_markdown(html).unwrap();
    settle(&mut rt);
    assert!(rt.state.state.is_simplified());
    assert!(has(&mut rt, "status", "") || says(&mut rt, "Three"));
    assert_eq!(rt.state.state.saved(request), Applied::Stale);
    let before = markdown(&rt);
    rt.state.state.undo();
    assert_eq!(markdown(&rt), before, "there is nothing to take back");
    assert!(!rt.state.state.is_changed());
}
