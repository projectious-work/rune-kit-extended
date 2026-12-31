//! The Markdown editor (`markdown-editor@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "editors")]

use rune_kit_extended::model::base::{Applied, RequestId};
use rune_kit_extended::model::editor::insert_link;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::editor::{
    EditorLayout, EditorLimits, MarkdownEditor, MarkdownEditorEvent, MarkdownEditorState,
};
use rune_kit_extended::view::tokens::Design;

#[path = "support/spacing.rs"]
mod spacing;
#[path = "support/editor_window.rs"]
mod window;

use window::{COMMAND, chord, click, has, nodes, press, save, says, settle, write};

const TEXT: &str = "# Delivery\n\nThe parts arrive on **12 May**.\n\n- [x] Room booked\n- [ ] Papers signed\n\n> Ask [Ben](https://a.example/ben) for the key.\n";

struct App {
    kit: Kit,
    state: MarkdownEditorState,
    events: Vec<MarkdownEditorEvent>,
    listens: bool,
    pictures: bool,
    stacked: bool,
    size: (f32, f32),
}

fn app(text: &str) -> App {
    let mut state = MarkdownEditorState::new("e");
    state.open(text).unwrap();
    App {
        kit: Kit::neutral(false),
        state,
        events: Vec::new(),
        listens: true,
        pictures: true,
        stacked: false,
        size: (1000.0, 560.0),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut editor = MarkdownEditor::new(|app: &App| &app.state, |app: &mut App| &mut app.state)
        .stacked(app.stacked)
        .image_button(app.pictures);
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

/// Selects the first place of `words`, or puts the caret behind them.
fn select(rt: &mut Runtime<App>, words: &str, all: bool) {
    let at = rt.state.state.text().find(words).unwrap();
    let end = at + words.len();
    let range = if all { at..end } else { end..end };
    assert!(rt.state.state.select(range));
    settle(rt);
}

#[test]
fn mde002_the_preview_follows_what_the_user_types() {
    let mut rt = run(app(TEXT));
    select(&mut rt, "parts", false);
    click(&mut rt, "e/source");
    select(&mut rt, "parts", false);
    write(&mut rt, " and tools");
    assert!(rt.state.state.text().contains("The parts and tools arrive"));
    assert_eq!(rt.state.events, [MarkdownEditorEvent::Changed]);
    assert!(
        says(&mut rt, "The parts and tools arrive on 12 May."),
        "the preview has the words without their signs"
    );
    assert!(rt.state.state.is_changed());
}

#[test]
fn mde012_and_mde017_the_buttons_and_keys_do_the_same() {
    let bold = "The parts **arrive** on";
    for by_key in [false, true] {
        let mut rt = run(app(TEXT));
        click(&mut rt, "e/source");
        select(&mut rt, "arrive", true);
        if by_key {
            chord(&mut rt, Key::Command('b'), COMMAND);
        } else {
            click(&mut rt, "e/tools/bold");
        }
        assert!(rt.state.state.text().contains(bold), "{by_key}");
        // The next letter goes to the text: the button did not keep the focus.
        write(&mut rt, "come");
        assert!(rt.state.state.text().contains("The parts **come** on"));
        chord(&mut rt, Key::Command('z'), COMMAND);
        chord(&mut rt, Key::Command('z'), COMMAND);
        assert_eq!(rt.state.state.text(), TEXT, "each action is one step");
    }
}

#[test]
fn mde013_and_mde014_enter_and_tab_know_lists() {
    let mut rt = run(app(TEXT));
    click(&mut rt, "e/source");
    select(&mut rt, "Papers signed", false);
    press(&mut rt, Key::Enter);
    write(&mut rt, "Van");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    assert!(
        rt.state
            .state
            .text()
            .contains("- [ ] Papers signed\n- [ ] Van\n")
    );
    press(&mut rt, Key::Tab);
    assert!(rt.state.state.text().contains("\n  - [ ] Van\n"));
    chord(&mut rt, Key::Tab, shift);
    assert!(rt.state.state.text().contains("\n- [ ] Van\n"));
    // Elsewhere the key moves the focus on, so that no one is caught in the text.
    let text = rt.state.state.text().to_owned();
    select(&mut rt, "Delivery", false);
    press(&mut rt, Key::Tab);
    write(&mut rt, "x");
    assert_eq!(rt.state.state.text(), text);
}

#[test]
fn mde016_the_heading_menu_shows_and_sets_the_level() {
    let mut rt = run(app(TEXT));
    select(&mut rt, "Delivery", false);
    assert!(has(&mut rt, "button", "Text style: Heading 1"));
    click(&mut rt, "e/tools/headings");
    click(&mut rt, "e/heading-2");
    assert!(rt.state.state.text().starts_with("## Delivery\n"));
    click(&mut rt, "e/tools/headings");
    click(&mut rt, "e/heading-0");
    assert!(rt.state.state.text().starts_with("Delivery\n"));
    assert!(has(&mut rt, "button", "Text style: Text"));
}

#[test]
fn mde020_a_link_needs_an_allowed_address() {
    let mut rt = run(app(TEXT));
    click(&mut rt, "e/source");
    select(&mut rt, "parts", true);
    chord(&mut rt, Key::Command('k'), COMMAND);
    write(&mut rt, "javascript:alert(1)");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.text(), TEXT);
    assert!(has(
        &mut rt,
        "alert",
        "This address cannot be used for a link"
    ));
    chord(&mut rt, Key::Command('a'), COMMAND);
    write(&mut rt, "https://a.example/parts");
    press(&mut rt, Key::Enter);
    let text = rt.state.state.text();
    assert!(
        text.contains("The [parts](https://a.example/parts) arrive"),
        "{text}"
    );
    // Escape leaves the box and the text as they were.
    let text = text.to_owned();
    chord(&mut rt, Key::Command('k'), COMMAND);
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.state.text(), text);
    write(&mut rt, "s");
    assert_ne!(rt.state.state.text(), text, "the focus is back in the text");
}

#[test]
fn mde020_an_address_cannot_become_another_one() {
    for given in [
        "java&#115;cript:alert(1)",
        "javascript&colon;alert(1)",
        "javascript\\:alert(1)",
        "https://a.example/?a=1&copy;=2&b=3\\",
    ] {
        let change = insert_link("word", 0..4, given).unwrap();
        let mut rt = run(app(&change.apply("word")));
        rt.state.state.set_layout(EditorLayout::Read);
        settle(&mut rt);
        assert!(has(&mut rt, "link", "word"), "{given}");
        rt.click_by_role("link", "word");
        settle(&mut rt);
        let [MarkdownEditorEvent::Link(target)] = &rt.state.events[..] else {
            panic!("{given} is no link");
        };
        let read = match target {
            LinkTarget::Address(to) | LinkTarget::Relative(to) => to,
            other => panic!("{given} became {other:?}"),
        };
        assert_eq!(read, given);
    }
}

#[test]
fn mde051_undo_at_the_limit_takes_back_one_step() {
    let mut rt = run(app(&"x".repeat(100)));
    rt.state.state.set_limits(EditorLimits {
        document_bytes: 100,
    });
    click(&mut rt, "e/source");
    chord(&mut rt, Key::End, COMMAND);
    write(&mut rt, "abcd");
    let full = rt.state.state.text().to_owned();
    assert_eq!(full.len(), 104);
    for with_key in [true, false] {
        chord(&mut rt, Key::Command('a'), COMMAND);
        press(&mut rt, Key::Backspace);
        assert_eq!(rt.state.state.text(), "");
        if with_key {
            chord(&mut rt, Key::Command('z'), COMMAND);
        } else {
            click(&mut rt, "e/tools/undo");
        }
        assert_eq!(rt.state.state.text(), full);
    }
}

#[test]
fn mde060_a_finger_finds_every_control() {
    let mut app = app(TEXT);
    app.kit = app.kit.with_touch_controls(true);
    (app.stacked, app.size) = (true, (390.0, 700.0));
    let mut rt = run(app);
    let mut found = 0;
    for node in nodes(&mut rt) {
        let role = node["role"].as_str().unwrap_or_default();
        if !matches!(role, "button" | "radio-button" | "menu-item") {
            continue;
        }
        found += 1;
        let height = node["bounds"][3].as_f64().unwrap();
        assert!(height >= 44.0, "{} is {height} points high", node["key"]);
    }
    assert!(found > 5);
}

#[test]
fn mde040_the_host_answers_when_it_has_saved() {
    let mut rt = run(app(TEXT));
    click(&mut rt, "e/source");
    select(&mut rt, "parts", false);
    write(&mut rt, "!");
    rt.state.events.clear();
    chord(&mut rt, Key::Command('s'), COMMAND);
    assert!(has(&mut rt, "status", "Saving…"));
    let first = RequestId(1);
    let MarkdownEditorEvent::Save { request, text } = rt.state.events.remove(0) else {
        panic!("no text to save");
    };
    assert_eq!((request, &*text), (first, rt.state.state.text()));
    // The same text is not sent twice; a newer one replaces the request.
    chord(&mut rt, Key::Command('s'), COMMAND);
    assert!(rt.state.events.is_empty());
    write(&mut rt, "?");
    rt.state.events.clear();
    click(&mut rt, "e/save");
    let events = std::mem::take(&mut rt.state.events);
    assert_eq!(events[0], MarkdownEditorEvent::Cancelled(first));
    let MarkdownEditorEvent::Save { request, .. } = &events[1] else {
        panic!("no second text to save");
    };
    assert_eq!(rt.state.state.saved(first), Applied::Stale);
    let failed = rt.state.state.save_failed(*request, "the disk is full");
    assert_eq!(failed, Applied::Accepted);
    settle(&mut rt);
    assert!(has(&mut rt, "alert", "Not saved: the disk is full"));
    assert!(rt.state.state.is_changed());
    chord(&mut rt, Key::Command('s'), COMMAND);
    write(&mut rt, "+");
    assert_eq!(rt.state.state.saved(RequestId(3)), Applied::Accepted);
    assert!(rt.state.state.is_changed(), "what was typed since then");
}

#[test]
fn mde021_a_picture_comes_from_the_host() {
    let mut rt = run(app(TEXT));
    select(&mut rt, "signed", false);
    click(&mut rt, "e/tools/image");
    let request = RequestId(1);
    assert_eq!(rt.state.events, [MarkdownEditorEvent::ImageWanted(request)]);
    let answer = |rt: &mut Runtime<App>, request| {
        rt.state.state.insert_image(request, "The room", "room.png")
    };
    assert_eq!(answer(&mut rt, RequestId(9)), Applied::Stale);
    assert_eq!(answer(&mut rt, request), Applied::Accepted);
    assert!(rt.state.state.text().contains("![The room](room.png)"));
    assert_eq!(answer(&mut rt, request), Applied::Stale);
    click(&mut rt, "e/tools/image");
    assert_eq!(rt.state.state.no_image(RequestId(2)), Applied::Accepted);
}

#[test]
fn mde050_and_mde051_no_text_stops_the_application() {
    let limits = EditorLimits {
        document_bytes: 200,
    };
    let mut rt = run(app(TEXT));
    rt.state.state.set_limits(limits);
    assert!(rt.state.state.open("x".repeat(201)).is_err());
    assert!(rt.state.state.open("\u{200D}".repeat(60)).is_ok());
    rt.state.state.set_limits(EditorLimits::default());
    let joined = "\u{200D}a".repeat(40_000);
    assert!(rt.state.state.open(joined.clone()).is_err());
    rt.state.state.open(TEXT).unwrap();
    settle(&mut rt);
    click(&mut rt, "e/source");
    rt.paste(joined);
    settle(&mut rt);
    assert_eq!(rt.state.state.text(), TEXT, "the paste is taken back");
    assert!(has(
        &mut rt,
        "alert",
        "This would be too much text. Nothing was changed."
    ));
    // The preview may refuse what the source can hold; the text stays and can be edited.
    let nested = "> ".repeat(60) + "deep";
    rt.state.state.open(nested.clone()).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.state.text(), nested);
    assert!(says(&mut rt, "The preview cannot show this text"));
}

#[test]
fn mde022_links_of_the_preview_only_report() {
    let mut rt = run(app(TEXT));
    rt.state.state.set_layout(EditorLayout::Read);
    settle(&mut rt);
    rt.click_by_role("link", "Ben");
    settle(&mut rt);
    let target = LinkTarget::Address("https://a.example/ben".into());
    assert_eq!(rt.state.events, [MarkdownEditorEvent::Link(target)]);
    let said = format!("{:?} {:?}", rt.state.events, rt.state.state);
    assert!(!said.contains("example"), "{said}");
}

#[test]
fn mde031_the_preview_goes_to_the_line_of_the_caret() {
    let text: String = (0..80).map(|n| format!("Paragraph {n}\n\n")).collect();
    let mut rt = run(app(&text));
    let seen = |rt: &mut Runtime<App>, words: &str| {
        let all = rt.elements();
        all.iter().any(|e| {
            let there = e.visible[3] > 1.0 && e.visible[0] > 490.0;
            there && e.text.as_deref().is_some_and(|t| t.contains(words))
        })
    };
    assert!(!seen(&mut rt, "Paragraph 60"));
    click(&mut rt, "e/source");
    select(&mut rt, "Paragraph 60", false);
    write(&mut rt, "!");
    assert!(seen(&mut rt, "Paragraph 60!"));
}

#[test]
fn mde061_every_layout_can_be_used_with_keys_and_a_screen_reader() {
    let mut rt = run(app(TEXT));
    for (role, name) in [
        ("group", "Markdown editor"),
        ("toolbar", "Formatting"),
        ("button", "Bold"),
        ("multiline-text-input", "Markdown text"),
        ("document", "Preview"),
    ] {
        assert!(has(&mut rt, role, name), "{role} {name}");
    }
    // One stop of the Tab key for the whole toolbar.
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(!rt.state.events.is_empty() || has(&mut rt, "menu", "Text style"));
}

#[test]
fn mde060_the_pictures_and_the_distances() {
    let kits = [("light", Kit::neutral(false)), ("dark", Kit::neutral(true))];
    for (name, kit) in kits {
        for (width, stacked) in [(1000.0, false), (390.0, true)] {
            let mut app = app(TEXT);
            app.kit = kit.clone();
            app.stacked = stacked;
            app.size.0 = width;
            let mut rt = run(app);
            select(&mut rt, "12 May", false);
            let size = rt.state.size;
            save(
                &mut rt,
                "markdown-editor",
                &format!("{name}-{width}.png"),
                size,
            );
            let space = kit.ext::<Design>().spacing();
            let found = spacing::too_close(&rt, space, |_, _| false);
            assert!(found.is_empty(), "{name} {width}: {found:#?}");
        }
    }
}

#[test]
fn mde033_without_a_listener_the_text_is_only_read() {
    let mut app = app(TEXT);
    app.listens = false;
    let mut rt = run(app);
    click(&mut rt, "e/source");
    write(&mut rt, "x");
    assert_eq!(rt.state.state.text(), TEXT);
    assert!(!has(&mut rt, "toolbar", "Formatting"));
}

/// Without a limit on the time, which depends on the machine; `--nocapture` shows it.
#[test]
#[allow(clippy::disallowed_methods, reason = "it measures")]
fn a_key_in_a_large_document() {
    let part = "## Part\n\nThe parts arrive on **12 May**, says [Ben](https://a.example).\n\n- [ ] One\n- Two\n\n";
    for bytes in [100_000, 1_000_000] {
        let mut app = app(&part.repeat(bytes / part.len()));
        app.state.set_layout(EditorLayout::Split);
        let mut rt = run(app);
        click(&mut rt, "e/source");
        let start = std::time::Instant::now();
        for _ in 0..5 {
            rt.key(rune_kit_extended::rune::KeyEvent::from(Key::Text(
                "a".into(),
            )));
            rt.frame(1.0 / 60.0);
        }
        println!("{bytes} bytes: {:?} for a key", start.elapsed() / 5);
        assert!(rt.state.state.is_changed());
        // The preview has the text at the latest when the caret goes to another line.
        click(&mut rt, "e/source");
        press(&mut rt, Key::Down);
        assert!(!rt.state.state.behind(), "{bytes}");
    }
}
