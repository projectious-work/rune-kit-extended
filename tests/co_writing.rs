//! Two windows that write in the same text (`co-editing`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "editors")]

#[path = "support/window.rs"]
mod window;

use rune_kit_extended::model::base::{Id, People, Person, Sent, Shared, Spot};
use rune_kit_extended::model::editor::{
    BlockChange, BlockDocument, BlockKind, BlockLimits, BlockTable, JointBlocks, JointText,
    RichText, TextChange, TextDelta,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{
    BlockEditor, BlockEditorState, EditorLayout, MarkdownEditor, MarkdownEditorState,
};
use rune_kit_extended::view::messages::EditorMessages;
use window::{click, focused, has, names, press, press_with, save, settle, type_text};

const SIZE: (f32, f32) = (900.0, 460.0);
const TEXT: &str = "# Delivery\n\nThe parts arrive on Monday.\n\nAsk Theo about the crane.\n";

fn id(text: &str) -> Id {
    Id::new(text)
}

struct App {
    kit: Kit,
    size: (f32, f32),
    blocks: bool,
    text: MarkdownEditorState,
    document: BlockEditorState,
}

fn people(me: &str) -> People {
    let all = [
        ("ann", "Ann Berg"),
        ("heron", "Blue Heron"),
        ("theo", "Theo Brandt"),
    ];
    let all = all.into_iter().enumerate();
    let all = all.map(|(at, (key, name))| Person::new(id(key), name).tinted(at + 1));
    People::new(id(me), all.collect()).unwrap()
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let _ = cx;
    let mut layer = Vec::new();
    let place = col().size(app.size.0, app.size.1).fill(app.kit.c.bg_base);
    let narrow = app.size.0 < 600.0;
    let element = if app.blocks {
        BlockEditor::new(|a: &App| &a.document, |a: &mut App| &mut a.document)
            .stacked(narrow)
            .on_event(|_, _, _| {})
            .build(app, &app.kit, &mut layer)
    } else {
        MarkdownEditor::new(|a: &App| &a.text, |a: &mut App| &mut a.text)
            .stacked(narrow)
            .on_event(|_, _, _| {})
            .build(app, &app.kit, &mut layer)
    };
    place.child(element).children(layer)
}

fn blocks() -> BlockDocument {
    let cell = |text: &str| RichText::new(text);
    let table = BlockTable::new(vec![
        vec![cell("Part"), cell("Count")],
        vec![cell("Cage"), cell("4")],
        vec![cell("Roller"), cell("8")],
    ]);
    BlockDocument::new([
        (BlockKind::Heading(1), 0, "Delivery".into()),
        (
            BlockKind::Paragraph,
            0,
            "The parts arrive on Monday.".into(),
        ),
        (BlockKind::Bullet, 0, "Ask Theo about the crane".into()),
        (BlockKind::Table(table), 0, RichText::default()),
        (BlockKind::Paragraph, 0, "The end".into()),
    ])
}

fn app(me: &str, blocks_too: bool) -> App {
    let mut text = MarkdownEditorState::new("text");
    let start = JointText::new(TEXT, 100_000);
    text.share(Shared::new(id(me), start)).unwrap();
    text.set_layout(EditorLayout::Write);
    let mut document = BlockEditorState::new("doc");
    let start = JointBlocks::new(blocks(), BlockLimits::default());
    document.share(Shared::new(id(me), start)).unwrap();
    text.presence_mut().set_people(people(me));
    document.presence_mut().set_people(people(me));
    App {
        kit: Kit::neutral(false),
        size: SIZE,
        blocks: blocks_too,
        text,
        document,
    }
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    rt.set_srgb_blend(true);
    settle(&mut rt);
    rt
}

/// The server: every message goes to both windows in the same order, and then where each one is.
fn exchange(ann: &mut Runtime<App>, heron: &mut Runtime<App>) {
    loop {
        let mut texts: Vec<Sent<TextDelta>> = Vec::new();
        let mut documents: Vec<Sent<BlockChange>> = Vec::new();
        for rt in [&mut *ann, &mut *heron] {
            rt.update(|a: &mut App, _| {
                texts.extend(a.text.outgoing());
                documents.extend(a.document.outgoing());
            });
        }
        if texts.is_empty() && documents.is_empty() {
            break;
        }
        for rt in [&mut *ann, &mut *heron] {
            let (texts, documents) = (texts.clone(), documents.clone());
            rt.update(move |a: &mut App, _| {
                for message in texts {
                    a.text.receive(message).unwrap();
                }
                for message in documents {
                    a.document.receive(message).unwrap();
                }
            });
        }
    }
    let spot = |rt: &Runtime<App>| {
        let state = &rt.state;
        if state.blocks {
            state.document.spot()
        } else {
            Some(state.text.spot())
        }
    };
    let spots = [spot(ann), spot(heron)];
    let [first, second] = spots;
    let tell = |rt: &mut Runtime<App>, who: &'static str, spot: Option<Spot>| {
        rt.update(move |a: &mut App, _| {
            let presence = if a.blocks {
                a.document.presence_mut()
            } else {
                a.text.presence_mut()
            };
            assert!(presence.set(&id(who), spot).unwrap());
        });
        settle(rt);
    };
    tell(heron, "ann", first);
    tell(ann, "heron", second);
}

fn command(rt: &mut Runtime<App>, letter: char, shift: bool) {
    let mods = Mods {
        cmd: true,
        shift,
        ..Mods::default()
    };
    press_with(rt, Key::Command(letter), mods);
}

/// Puts the caret behind these words of the Markdown.
fn at(rt: &mut Runtime<App>, words: &str) {
    click(rt, "text/source");
    rt.update(|a: &mut App, _| {
        let at = a.text.text().find(words).unwrap() + words.len();
        assert!(a.text.select(at..at));
    });
    settle(rt);
}

#[test]
fn coe032_two_windows_write_in_one_markdown_text() {
    let (mut ann, mut heron) = (run(app("ann", false)), run(app("heron", false)));
    at(&mut ann, "The ");
    at(&mut heron, "on Monday");
    type_text(&mut ann, "new ");
    type_text(&mut heron, " morning");
    exchange(&mut ann, &mut heron);
    let both = "The new parts arrive on Monday morning.";
    for rt in [&mut ann, &mut heron] {
        assert!(
            rt.state.text.text().contains(both),
            "{}",
            rt.state.text.text()
        );
    }
    // Each goes on writing where they were.
    type_text(&mut heron, " at 9");
    type_text(&mut ann, "steel ");
    exchange(&mut ann, &mut heron);
    assert!(
        has(&mut ann, "Blue Heron is editing"),
        "{:?}",
        names(&mut ann, "group")
    );
    assert!(has(&mut heron, "Ann Berg is editing"));
    // Undo takes back the own word, whatever the others wrote since.
    command(&mut ann, 'z', false);
    command(&mut ann, 'z', false);
    exchange(&mut ann, &mut heron);
    let now = "The parts arrive on Monday morning at 9.";
    assert!(
        heron.state.text.text().contains(now),
        "{}",
        heron.state.text.text()
    );
    command(&mut ann, 'z', true);
    exchange(&mut ann, &mut heron);
    assert!(heron.state.text.text().contains("The new parts"));
    assert_eq!(ann.state.text.text(), heron.state.text.text());
    // The button does the same as the keys.
    click(&mut heron, "text/tools/undo");
    exchange(&mut ann, &mut heron);
    assert!(
        !ann.state.text.text().contains("at 9"),
        "{}",
        ann.state.text.text()
    );
    // A press on the name leads to the caret.
    click(&mut ann, "text/name/heron");
}

/// Puts the caret behind these words of a block.
fn within(rt: &mut Runtime<App>, block: usize, words: &str) {
    let block = rt.state.document.document().blocks()[block].clone();
    click(rt, &format!("doc/text/{}", block.id.0));
    press(rt, Key::Home);
    let at = block.text.text().find(words).unwrap() + words.len();
    for _ in 0..block.text.text()[..at].chars().count() {
        rt.key(Key::Right.into());
    }
    settle(rt);
}

fn markdown(rt: &Runtime<App>) -> String {
    rt.state.document.document().to_markdown()
}

#[test]
fn coe033_two_windows_write_in_one_document_of_blocks() {
    let (mut ann, mut heron) = (run(app("ann", true)), run(app("heron", true)));
    within(&mut ann, 1, "The parts ");
    within(&mut heron, 1, "on Monday");
    // One presses Enter while the other writes behind that place.
    press(&mut ann, Key::Enter);
    type_text(&mut heron, " morning");
    exchange(&mut ann, &mut heron);
    let first = markdown(&heron);
    assert!(
        first.contains("The parts\n\narrive on Monday morning."),
        "{first}"
    );
    // The caret and the focus of the other one are in the new block now.
    let new = heron.state.document.document().blocks()[2].id;
    assert_eq!(focused(&heron), format!("doc/text/{}", new.0));
    type_text(&mut heron, " at 9");
    exchange(&mut ann, &mut heron);
    assert!(
        markdown(&ann).contains("\narrive on Monday morning at 9."),
        "{}",
        markdown(&ann)
    );
    // Joined again, the words of both stay.
    press(&mut ann, Key::Backspace);
    type_text(&mut heron, "!");
    exchange(&mut ann, &mut heron);
    let joined = "The parts arrive on Monday morning at 9!.";
    assert!(markdown(&ann).contains(joined), "{}", markdown(&ann));
    assert_eq!(markdown(&ann), markdown(&heron));
    assert!(has(&mut ann, "Blue Heron is editing"));
    // Undo is for the own steps only.
    command(&mut heron, 'z', false);
    command(&mut heron, 'z', false);
    command(&mut heron, 'z', false);
    command(&mut heron, 'z', false);
    exchange(&mut ann, &mut heron);
    assert!(
        markdown(&ann).contains("The parts arrive on Monday."),
        "{}",
        markdown(&ann)
    );
    command(&mut ann, 'z', false);
    exchange(&mut ann, &mut heron);
    assert!(
        markdown(&heron).contains("The parts\n\narrive"),
        "{}",
        markdown(&heron)
    );
    assert_eq!(markdown(&ann), markdown(&heron));
    click(&mut ann, "doc/name/heron");
}

#[test]
fn coe034_new_blocks_of_two_windows_never_have_the_same_identity() {
    let (mut ann, mut heron) = (run(app("ann", true)), run(app("heron", true)));
    for (rt, word) in [(&mut ann, "one"), (&mut heron, "two")] {
        within(rt, 4, "The end");
        press(rt, Key::Enter);
        type_text(rt, word);
    }
    exchange(&mut ann, &mut heron);
    let text = markdown(&ann);
    assert_eq!(text, markdown(&heron));
    assert!(text.contains("one") && text.contains("two"), "{text}");
    // Each caret is still in the own word.
    type_text(&mut ann, " more");
    type_text(&mut heron, " words");
    exchange(&mut ann, &mut heron);
    let text = markdown(&ann);
    assert!(
        text.contains("one more") && text.contains("two words"),
        "{text}"
    );
}

#[test]
#[ignore = "writes pictures for a person to look at"]
fn pictures() {
    for (look, dark, size) in [
        ("light", false, SIZE),
        ("dark", true, SIZE),
        ("phone", false, (360.0, 640.0)),
    ] {
        for blocks_too in [false, true] {
            let mut app = app("ann", blocks_too);
            app.kit = Kit::neutral(dark).with_touch_controls(look == "phone");
            app.size = size;
            if look != "phone" {
                app.text.set_layout(EditorLayout::Split);
            }
            let at = |words: &str| TEXT.find(words).unwrap();
            let all = app.document.document().blocks().to_vec();
            let block = |at: usize| Id::new(all[at].id.0.to_string());
            let spots = if blocks_too {
                let cell = Spot::at(block(3)).in_part(id("1/0")).in_text(2, 2);
                [Spot::at(block(1)).in_text(4, 9), cell]
            } else {
                let text = Spot::at(id("text"));
                let start = at("parts");
                [
                    text.clone().in_text(start, start + 5),
                    text.in_text(at("crane"), at("crane")),
                ]
            };
            let presence = if blocks_too {
                app.document.presence_mut()
            } else {
                app.text.presence_mut()
            };
            let [first, second] = spots;
            presence
                .set(&id("heron"), Some(first.writing(true)))
                .unwrap();
            presence.set(&id("theo"), Some(second)).unwrap();
            let mut rt = run(app);
            let name = format!("{}-{look}", if blocks_too { "blocks" } else { "markdown" });
            save(&mut rt, size, "co-editing", &name);
        }
    }
}

/// Someone writes before a formula while another one changes it in the box, and carets stand at the
/// words beside formulas that are set.
#[cfg(feature = "math")]
#[test]
fn coe027_a_formula_in_the_box_replaces_the_one_that_it_was_opened_for() {
    let formula = |me: &str, blocks: bool| {
        let mut app = app(me, blocks);
        let start = JointText::new("Then $a+b$ is large.\n", 10_000);
        app.text.share(Shared::new(id(me), start)).unwrap();
        let start = BlockDocument::new([
            (BlockKind::Paragraph, 0, "Then $a+b$ is large.".into()),
            (BlockKind::Paragraph, 0, "The end".into()),
        ]);
        let start = JointBlocks::new(start, BlockLimits::default());
        app.document.share(Shared::new(id(me), start)).unwrap();
        run(app)
    };
    for blocks in [false, true] {
        let (mut ann, mut heron) = (formula("ann", blocks), formula("heron", blocks));
        let (key, field) = if blocks {
            (
                "doc",
                format!(
                    "doc/text/{}",
                    ann.state.document.document().blocks()[0].id.0
                ),
            )
        } else {
            ("text", "text/source".to_owned())
        };
        let field = field.as_str();
        for rt in [&mut ann, &mut heron] {
            click(rt, field);
            press(rt, Key::Up);
            press(rt, Key::Home);
        }
        for _ in 0.."Then $a".len() {
            press(&mut ann, Key::Right);
        }
        click(&mut ann, &format!("{key}/tools/formula"));
        press(&mut ann, Key::End);
        type_text(&mut ann, "+c");
        type_text(&mut heron, "And ");
        exchange(&mut ann, &mut heron);
        click(&mut ann, &format!("{key}/formula-box/insert"));
        exchange(&mut ann, &mut heron);
        for rt in [&ann, &heron] {
            let text = if blocks {
                rt.state.document.document().blocks()[0].text.text()
            } else {
                rt.state.text.text().trim_end()
            };
            assert_eq!(text, "And Then $a+b+c$ is large.", "blocks: {blocks}");
        }
    }
}

/// Someone else fills the text up to its limit, so that own words go again: the editor says so, and
/// what still fits stays.
#[test]
fn coe028_own_words_that_go_because_of_a_limit_are_told() {
    let start = JointText::new("0123456789", 20);
    let mut ann = app("ann", false);
    ann.text
        .share(Shared::new(id("ann"), start.clone()))
        .unwrap();
    let change = |range, insert: &str| TextChange {
        range,
        insert: insert.into(),
        select: 0..0,
    };
    let mut heron = Shared::new(id("heron"), start);
    assert!(heron.change(
        TextDelta::of(&change(0..0, "BBBBBBBB"), "0123456789"),
        false
    ));
    let theirs = heron.outgoing().unwrap();
    assert!(ann.text.apply(&change(10..10, "mine")));
    assert!(ann.text.apply(&change(0..3, "")));
    let mut rt = run(ann);
    let refused = EditorMessages::default().too_long;
    assert!(!has(&mut rt, &refused));
    rt.update(|a: &mut App, _| {
        a.text.receive(theirs).unwrap();
    });
    settle(&mut rt);
    assert_eq!(rt.state.text.text(), "BBBBBBBB3456789");
    assert!(has(&mut rt, &refused));
    // The step that is left can be taken back, and there is no other one.
    click(&mut rt, "text/source");
    command(&mut rt, 'z', false);
    command(&mut rt, 'z', false);
    assert_eq!(rt.state.text.text(), "BBBBBBBB0123456789");
}

/// The block of the box for a formula goes while the user writes: the formula gets a block.
#[cfg(feature = "math")]
#[test]
fn coe033_a_formula_whose_block_goes_stays() {
    let mut rt = run(app("ann", true));
    let blocks = rt.state.document.document();
    let id_of = blocks.blocks()[1].id;
    click(&mut rt, &format!("doc/text/{}", id_of.0));
    click(&mut rt, "doc/tools/formula");
    type_text(&mut rt, "a+z");
    rt.update(|a: &mut App, _| {
        let start = a.document.shared().unwrap().snapshot();
        let mut other = Shared::join(id("heron"), start);
        let gone = BlockChange::Remove {
            block: id_of,
            after: None,
        };
        assert!(other.change(gone, false));
        a.document.receive(other.outgoing().unwrap()).unwrap();
    });
    settle(&mut rt);
    click(&mut rt, "doc/formula-box/insert");
    let text = rt.state.document.document().to_markdown();
    assert!(text.ends_with("The end\n\n$$\na+z\n$$\n"), "{text}");
}

/// Three editors with a text that is nearly full: words go and may fit again before they have
/// their place. The editor always shows what is shared, and all end alike.
#[test]
fn coe010_a_text_at_its_limit_stays_the_same_for_everyone() {
    let mut seed = 7_u64;
    let mut below = move |most: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 33).unwrap() % most.max(1)
    };
    for round in 0..600 {
        let mut windows = ["ann", "heron", "theo"].map(|site| {
            let mut state = MarkdownEditorState::new(site);
            let start = JointText::new("0123456789", 24);
            state.share(Shared::new(id(site), start)).unwrap();
            state
        });
        let mut order: Vec<Sent<TextDelta>> = Vec::new();
        let mut read = [0; 3];
        let shows_what_is_shared = |window: &MarkdownEditorState| {
            let shared = window.shared().unwrap().data().text();
            assert_eq!(window.text(), shared, "round {round}");
        };
        for _ in 0..50 {
            let at = below(3);
            let window = &mut windows[at];
            match below(6) {
                0 | 1 => {
                    let size = window.text().len();
                    let start = below(size + 1);
                    let end = (start + below(8) * below(2)).min(size);
                    let words = if end > start + 3 {
                        ""
                    } else {
                        ["aaaa", "bbb", "cc"][at]
                    };
                    window.apply(&TextChange {
                        range: start..end,
                        insert: words.into(),
                        select: 0..0,
                    });
                }
                2 | 3 => order.extend(window.outgoing()),
                4 => {
                    if let Some(message) = order.get(read[at]) {
                        read[at] += 1;
                        window.receive(message.clone());
                    }
                }
                _ => {
                    window.undo();
                }
            }
            shows_what_is_shared(window);
        }
        loop {
            for (window, read) in windows.iter_mut().zip(&mut read) {
                for message in &order[*read..] {
                    window.receive(message.clone());
                    shows_what_is_shared(window);
                }
                *read = order.len();
            }
            let sent = order.len();
            order.extend(windows.iter_mut().filter_map(MarkdownEditorState::outgoing));
            if order.len() == sent {
                break;
            }
        }
        assert_eq!(windows[0].text(), windows[1].text(), "round {round}");
        assert_eq!(windows[0].text(), windows[2].text(), "round {round}");
    }
}
