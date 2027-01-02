//! `markdown-editor@v1`, the editor in a window: `MDE-002`, `MDE-003`, `MDE-012` to `MDE-070`.

use rune_kit_extended::model::base::{Applied, RequestId};
use rune_kit_extended::model::editor::TextChange;
use rune_kit_extended::rune::{Color, Cx, El, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::editor::{
    EditorLayout, EditorLimits, MarkdownEditor, MarkdownEditorEvent, MarkdownEditorState,
};
use rune_kit_extended::view::messages::EditorMessages;
use rune_kit_extended::view::tokens::{Design, EditorTokens};

use crate::common::{
    WIDE, built, command, controls_have_names, drawn_in, enabled, focus_in, in_view, light, limit,
    magenta, name_of, picture, press_named, root, says, shows, shows_in, states, window,
};
use crate::support;

struct Host {
    ed: MarkdownEditorState,
    heard: Vec<MarkdownEditorEvent>,
    handler: bool,
    stacked: bool,
    kit: Kit,
}

fn host(text: &str) -> Host {
    let mut ed = MarkdownEditorState::new("ed");
    ed.open(text).expect("the text is within the limits");
    Host {
        ed,
        heard: Vec::new(),
        handler: true,
        stacked: false,
        kit: light(),
    }
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let mut editor = MarkdownEditor::new(|s: &Host| &s.ed, |s: &mut Host| &mut s.ed)
        .stacked(s.stacked)
        .save_button(true)
        .image_button(true);
    if s.handler {
        editor = editor.on_event(|s: &mut Host, event, _| s.heard.push(event));
    }
    let editor = editor.build(s, &s.kit, &mut layer);
    root(
        crate::common::page(vec![crate::common::rest(editor)]),
        layer,
    )
}

fn open(text: &str) -> Runtime<Host> {
    window(host(text), view)
}

/// The focus in the source with this selection.
fn write(text: &str, select: std::ops::Range<usize>) -> Runtime<Host> {
    let mut rt = open(text);
    to_source(&mut rt);
    assert!(rt.state.ed.select(select));
    support::settle(&mut rt);
    rt.state.heard.clear();
    rt
}

fn to_source(rt: &mut Runtime<Host>) {
    support::click(rt, "ed/source");
    assert!(focus_in(rt, "ed/source"));
}

fn words() -> EditorMessages {
    light().ext::<EditorMessages>().into_owned()
}

fn select(rt: &mut Runtime<Host>, words: &str) {
    let start = rt.state.ed.text().find(words).expect("the words are there");
    assert!(rt.state.ed.select(start..start + words.len()));
    support::settle(rt);
}

/// The request and the text of the last save.
fn saved(rt: &Runtime<Host>) -> (RequestId, String) {
    let found = rt.state.heard.iter().rev().find_map(|event| match event {
        MarkdownEditorEvent::Save { request, text } => Some((*request, text.to_string())),
        _ => None,
    });
    found.expect("the editor asked to save")
}

fn saves(rt: &Runtime<Host>) -> usize {
    let all = rt.state.heard.iter();
    all.filter(|e| matches!(e, MarkdownEditorEvent::Save { .. }))
        .count()
}

fn wanted_image(rt: &Runtime<Host>) -> RequestId {
    let found = rt.state.heard.iter().rev().find_map(|event| match event {
        MarkdownEditorEvent::ImageWanted(request) => Some(*request),
        _ => None,
    });
    found.expect("the editor asked for a picture")
}

/// `MDE-002`, MJ1.1: typing is reported, and the preview shows the words without their signs.
#[test]
fn mde002_the_preview_follows_the_text() {
    let mut rt = open("");
    to_source(&mut rt);
    support::type_text(&mut rt, "some *thin* words");
    assert_eq!(rt.state.ed.text(), "some *thin* words");
    let changed = rt.state.heard.iter();
    assert!(
        changed
            .filter(|e| matches!(e, MarkdownEditorEvent::Changed))
            .count()
            >= 1
    );
    assert!(shows_in(&rt, "ed/preview", "some thin words"));
    rt.state.heard.clear();
    rt.key(KeyEvent {
        key: Key::Text("!".into()),
        mods: Mods::default(),
    });
    for _ in 0..3 {
        if !rt.state.heard.is_empty() {
            break;
        }
        rt.frame(1.0 / 60.0);
    }
    assert!(!rt.state.heard.is_empty(), "the change is reported");
    rt.frame(1.0 / 60.0);
    assert!(
        shows_in(&rt, "ed/preview", "some thin words!"),
        "it shows in the next frame"
    );
}

/// `MDE-002`: above 100,000 bytes the preview follows at the latest when the caret leaves the line.
#[test]
fn mde002_in_a_long_text_the_preview_follows_after_the_line() {
    let text = "start\n\n".to_owned() + &"A line of text.\n\n".repeat(7_000);
    assert!(text.len() > 100_000);
    let mut rt = write(&text, 5..5);
    support::type_text(&mut rt, "ed");
    support::press(&mut rt, Key::Down);
    support::settle(&mut rt);
    assert!(shows_in(&rt, "ed/preview", "started"));
    assert!(!rt.state.ed.behind());
}

/// `MDE-003`: opening a text takes the steps of undo and the open requests away.
#[test]
fn mde003_opening_a_text_ends_undo_and_requests() {
    let mut rt = write("old", 3..3);
    support::type_text(&mut rt, "er");
    command(&mut rt, 's');
    let (save, _) = saved(&rt);
    support::click(&mut rt, "ed/tools/image");
    let image = wanted_image(&rt);
    rt.state.ed.open("new").unwrap();
    support::settle(&mut rt);
    rt.state.ed.undo();
    assert_eq!(rt.state.ed.text(), "new");
    rt.state.ed.redo();
    assert_eq!(rt.state.ed.text(), "new");
    assert_eq!(rt.state.ed.saved(save), Applied::Stale);
    assert_eq!(rt.state.ed.insert_image(image, "a", "b"), Applied::Stale);
    assert_eq!(rt.state.ed.text(), "new");
    assert!(!rt.state.ed.is_changed());
}

/// `MDE-003`: every kind of line break becomes a line feed.
#[test]
fn mde003_line_breaks_become_line_feeds() {
    let rt = open("a\r\nb\rc\nd\r\n\r\ne");
    assert_eq!(rt.state.ed.text(), "a\nb\nc\nd\n\ne");
}

/// `MDE-010`, `MDE-012`, `MDE-017`, `MDE-062`, MJ1.2: selected words become bold with the button and with the
/// key; one step of undo takes each back, and the focus is in the source again.
#[test]
fn mde012_a_format_is_one_step_of_undo() {
    for by_key in [false, true] {
        let mut rt = write("say hello now", 4..9);
        if by_key {
            command(&mut rt, 'b');
        } else {
            support::click(&mut rt, "ed/tools/bold");
        }
        let after = rt.state.ed.text().replace("__", "**");
        assert_eq!(after, "say **hello** now");
        assert!(rt.state.ed.text()[rt.state.ed.selection()].contains("hello"));
        assert!(focus_in(&rt, "ed/source"));
        command(&mut rt, 'z');
        assert_eq!(rt.state.ed.text(), "say hello now");
        support::click(&mut rt, "ed/tools/redo");
        assert_eq!(rt.state.ed.text().replace("__", "**"), after);
        support::click(&mut rt, "ed/tools/undo");
        assert_eq!(rt.state.ed.text(), "say hello now");
    }
}

/// `MDE-017`: the keys do the same as the buttons.
#[test]
fn mde017_the_keys_do_the_same_as_the_buttons() {
    for (letter, button) in [
        ('b', "bold"),
        ('i', "italic"),
        ('e', "code"),
        ('x', "strike"),
    ] {
        let mut by_key = write("say hello now", 4..9);
        let mods = if letter == 'x' {
            Mods::CMD.union(Mods::SHIFT)
        } else {
            Mods::CMD
        };
        support::press_with(&mut by_key, Key::Command(letter), mods);
        let mut by_button = write("say hello now", 4..9);
        support::click(&mut by_button, &format!("ed/tools/{button}"));
        assert_ne!(by_key.state.ed.text(), "say hello now", "{button}");
        assert_eq!(by_key.state.ed.text(), by_button.state.ed.text());
    }
    let mut rt = write("say hello now", 4..9);
    command(&mut rt, 'k');
    assert!(built(&rt, "ed/link-box/address"));
    let mut rt = write("say hello now", 4..4);
    support::type_text(&mut rt, "x");
    command(&mut rt, 's');
    assert_eq!(saves(&rt), 1);
}

/// `MDE-011`, `MDE-016`, MJ1.4: the menu of headings shows the level at the caret and sets another one.
#[test]
fn mde016_the_menu_of_headings_shows_and_sets_the_level() {
    let mut rt = write("## Title\n\nwords", 4..4);
    let on_heading =
        name_of(&rt, "ed/tools/headings") + &drawn_in(&rt, "ed/tools/headings").concat();
    select(&mut rt, "words");
    let on_words = name_of(&rt, "ed/tools/headings") + &drawn_in(&rt, "ed/tools/headings").concat();
    assert_ne!(on_heading, on_words, "the menu shows the level");
    select(&mut rt, "Title");
    support::click(&mut rt, "ed/tools/headings");
    support::click(&mut rt, "ed/heading-3");
    assert_eq!(rt.state.ed.text(), "### Title\n\nwords");
    assert!(focus_in(&rt, "ed/source"));
}

/// `MDE-016`: a button shows that its format is at the caret.
#[test]
fn mde016_a_button_shows_its_format_at_the_caret() {
    let text =
        "plain **bold** *thin* ~~gone~~ `code`\n\n- item\n\n1. first\n\n- [ ] task\n\n> quote";
    let mut rt = write(text, 1..1);
    for (button, words) in [
        ("bold", "bold"),
        ("italic", "thin"),
        ("strike", "gone"),
        ("code", "code"),
        ("bullets", "item"),
        ("numbers", "first"),
        ("tasks", "task"),
        ("quote", "quote"),
    ] {
        let key = format!("ed/tools/{button}");
        select(&mut rt, "plain");
        let off = states(&mut rt, &key);
        select(&mut rt, words);
        assert_ne!(states(&mut rt, &key), off, "{button} at {words}");
    }
}

/// `MDE-013`, `MDE-014`, MJ1.3: Enter continues a list, Tab indents its item, and in other text Tab and
/// Shift+Tab move the focus.
#[test]
fn mde014_tab_indents_items_and_leaves_other_text() {
    let mut rt = write("- one", 5..5);
    support::press(&mut rt, Key::Enter);
    support::type_text(&mut rt, "two");
    assert_eq!(rt.state.ed.text(), "- one\n- two");
    support::press(&mut rt, Key::Tab);
    let second = rt.state.ed.text().lines().nth(1).unwrap_or("").to_owned();
    assert!(second.starts_with(' ') || second.starts_with('\t'));
    assert_eq!(second.trim_start(), "- two");
    assert!(focus_in(&rt, "ed/source"));
    support::press_with(&mut rt, Key::Tab, Mods::SHIFT);
    assert_eq!(rt.state.ed.text(), "- one\n- two");
    for mods in [Mods::NONE, Mods::SHIFT] {
        let mut rt = write("plain", 2..2);
        support::press_with(&mut rt, Key::Tab, mods);
        assert!(!focus_in(&rt, "ed/source"));
        assert_eq!(rt.state.ed.text(), "plain");
    }
}

/// `MDE-015`: the buttons for a table and a dividing line put them where the preview reads them as such.
#[test]
fn mde015_the_buttons_insert_a_table_and_a_line() {
    for (button, role) in [("table", "table"), ("rule", "separator")] {
        let mut rt = write("above\nbelow", 5..5);
        let count = |rt: &Runtime<Host>| {
            let all = rt.elements();
            all.iter().filter(|e| e.role == role).count()
        };
        let before = count(&rt);
        support::click(&mut rt, &format!("ed/tools/{button}"));
        assert!(count(&rt) > before, "{button}: {}", rt.state.ed.text());
        assert!(shows_in(&rt, "ed/preview", "below"));
        rt.state.ed.undo();
        assert_eq!(rt.state.ed.text(), "above\nbelow");
    }
}

/// `MDE-020`, MJ2.1: a refused address is refused with words and leaves the text; an allowed one makes the
/// link.
#[test]
fn mde020_a_refused_address_leaves_the_text() {
    for address in ["javascript:alert(1)", "file:///etc"] {
        let mut rt = write("see page now", 4..8);
        support::click(&mut rt, "ed/tools/link");
        assert!(!says(&mut rt, &words().link_refused));
        support::click(&mut rt, "ed/link-box/address");
        support::type_text(&mut rt, address);
        support::click(&mut rt, "ed/link-box/insert");
        assert_eq!(rt.state.ed.text(), "see page now", "{address}");
        assert!(says(&mut rt, &words().link_refused), "{address}");
    }
    let mut rt = write("see page now", 4..8);
    support::click(&mut rt, "ed/tools/link");
    support::click(&mut rt, "ed/link-box/address");
    support::type_text(&mut rt, "https://x.org/");
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.ed.text(), "see [page](https://x.org/) now");
    assert!(!built(&rt, "ed/link-box/address"));
}

/// `MDE-020`, MJ2.1: Escape closes the question and goes back to the text.
#[test]
fn mde020_escape_goes_back_to_the_text() {
    let mut rt = write("see page now", 4..8);
    command(&mut rt, 'k');
    support::type_text(&mut rt, "https://x.org/");
    support::press(&mut rt, Key::Escape);
    assert!(!built(&rt, "ed/link-box/address"));
    assert!(focus_in(&rt, "ed/source"));
    assert_eq!(rt.state.ed.text(), "see page now");
}

/// `MDE-021`, MJ2.2: the editor asks for a picture with a new request; its answer counts once, any other
/// one is stale.
#[test]
fn mde021_the_answer_with_a_picture_counts_once() {
    let mut rt = write("words", 5..5);
    support::click(&mut rt, "ed/tools/image");
    let first = wanted_image(&rt);
    let other = RequestId(first.0.wrapping_add(1_000));
    let ed = &mut rt.state.ed;
    assert_eq!(ed.insert_image(other, "A barn", "barn.png"), Applied::Stale);
    assert_eq!(ed.text(), "words");
    assert_eq!(
        ed.insert_image(first, "A barn", "barn.png"),
        Applied::Accepted
    );
    let text = ed.text().to_owned();
    assert!(text.contains("![A barn](barn.png)"), "{text}");
    assert_eq!(ed.insert_image(first, "A barn", "barn.png"), Applied::Stale);
    assert_eq!(ed.no_image(first), Applied::Stale);
    assert_eq!(ed.text(), text);
    support::settle(&mut rt);
    support::click(&mut rt, "ed/tools/image");
    let second = wanted_image(&rt);
    assert_ne!(first, second);
    assert_eq!(rt.state.ed.no_image(second), Applied::Accepted);
    assert_eq!(rt.state.ed.insert_image(second, "x", "y"), Applied::Stale);
    assert_eq!(rt.state.ed.text(), text);
}

/// `MDE-022`, MJ2.3: a link of the preview is only reported.
#[test]
fn mde022_a_link_of_the_preview_is_reported() {
    let mut rt = open("go [there](https://example.org/)");
    rt.click_by_role("link", "there");
    let links: Vec<&LinkTarget> = rt
        .state
        .heard
        .iter()
        .filter_map(|event| match event {
            MarkdownEditorEvent::Link(target) => Some(target),
            _ => None,
        })
        .collect();
    assert_eq!(links, [&LinkTarget::Address("https://example.org/".into())]);
    assert!(rt.take_url_requests().is_empty());
}

/// `MDE-030`: the user chooses between the source, both and the preview.
#[test]
fn mde030_the_user_chooses_what_shows() {
    let m = words();
    let mut rt = open("words");
    for (name, layout, source, preview) in [
        (&m.write, EditorLayout::Write, true, false),
        (&m.read, EditorLayout::Read, false, true),
        (&m.split, EditorLayout::Split, true, true),
    ] {
        press_named(&mut rt, "ed/layout", name);
        assert!(rt.state.ed.layout() == layout, "{name}");
        assert_eq!(in_view(&rt, "ed/source"), source, "{name}");
        assert_eq!(in_view(&rt, "ed/preview"), preview, "{name}");
    }
}

/// `MDE-030`, MJ5.1: in the narrow form source and preview take turns, and the toolbar is one line that
/// scrolls.
#[test]
fn mde030_the_narrow_form_has_one_of_both_and_one_line_of_tools() {
    let size = (360.0, 640.0);
    let mut s = host("words");
    s.stacked = true;
    let mut rt = crate::common::window_of(s, view, size);
    for layout in [EditorLayout::Write, EditorLayout::Split, EditorLayout::Read] {
        rt.state.ed.set_layout(layout);
        support::settle(&mut rt);
        let both = in_view(&rt, "ed/source") && in_view(&rt, "ed/preview");
        let none = !in_view(&rt, "ed/source") && !in_view(&rt, "ed/preview");
        assert!(!both && !none);
    }
    rt.state.ed.set_layout(EditorLayout::Write);
    support::settle(&mut rt);
    let middle = |key: &str| {
        let r = support::rect(&rt, key);
        r[1] + r[3] / 2.0
    };
    let first = middle("ed/tools/undo");
    for key in ["bold", "link", "table", "rule"] {
        let at = middle(&format!("ed/tools/{key}"));
        assert!((at - first).abs() < 3.0, "{key} is in the same line");
    }
    let scrolls = rt
        .elements()
        .into_iter()
        .any(|e| e.scroll_axes[0] && e.rect[1] <= first && e.rect[1] + e.rect[3] >= first);
    assert!(scrolls, "the line scrolls");
}

/// `MDE-031`: when the caret comes to another line, the preview scrolls to its block.
#[test]
fn mde031_the_preview_scrolls_to_the_line_of_the_caret() {
    let text = (0..200).fold(String::new(), |all, n| all + &format!("Paragraph {n}.\n\n"));
    let mut rt = write(&text, 0..0);
    let seen = |rt: &Runtime<Host>, words: &str| {
        let [_, top, _, height] = support::rect(rt, "ed/preview");
        rt.elements().into_iter().any(|e| {
            e.text.as_deref() == Some(words)
                && e.visible[3] > 1.0
                && e.rect[0] > 400.0
                && e.rect[1] >= top - 1.0
                && e.rect[1] <= top + height
        })
    };
    assert!(seen(&rt, "Paragraph 0."));
    assert!(!seen(&rt, "Paragraph 150."));
    let at = text.find("Paragraph 149.").unwrap();
    assert!(rt.state.ed.select(at..at));
    support::settle(&mut rt);
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Down);
    support::settle(&mut rt);
    assert!(seen(&rt, "Paragraph 150."));
}

/// `MDE-032`, MJ4.1: a text that the preview refuses, here 40 quotes in each other where 32 are allowed,
/// is editable, and the editor says so in place of the preview.
#[test]
fn mde032_a_text_that_the_preview_refuses_stays_editable() {
    let text = "> ".repeat(40) + "deep";
    let mut rt = write(&text, text.len()..text.len());
    assert!(built(&rt, "ed/no-preview"));
    assert!(says(&mut rt, &words().no_preview));
    support::type_text(&mut rt, "er");
    assert_eq!(rt.state.ed.text(), format!("{text}er"));
    rt.state.ed.open("fine").unwrap();
    support::settle(&mut rt);
    assert!(!built(&rt, "ed/no-preview"));
}

/// `MDE-033`: without a handler the text shows, without tools, and nothing changes it.
#[test]
fn mde033_without_a_handler_nothing_changes() {
    let mut s = host("the text");
    s.handler = false;
    let mut rt = window(s, view);
    assert!(shows(&rt, "the text"));
    for tool in ["bold", "undo", "link", "table", "image"] {
        assert!(!enabled(&rt, &format!("ed/tools/{tool}")), "{tool}");
    }
    if built(&rt, "ed/source") && in_view(&rt, "ed/source") {
        support::click(&mut rt, "ed/source");
    }
    support::type_text(&mut rt, "x");
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Backspace);
    command(&mut rt, 'b');
    assert_eq!(rt.state.ed.text(), "the text");
}

/// `MDE-040`, MJ3.1: saving reports the text with a new request; the same text is not saved twice, and a
/// newer one first cancels the open request.
#[test]
fn mde040_a_newer_text_cancels_the_open_request() {
    let mut rt = write("one", 3..3);
    support::type_text(&mut rt, "!");
    command(&mut rt, 's');
    let (first, text) = saved(&rt);
    assert_eq!(text, "one!");
    command(&mut rt, 's');
    assert_eq!(saves(&rt), 1, "the host has this text already");
    support::type_text(&mut rt, "?");
    rt.state.heard.clear();
    support::click(&mut rt, "ed/save");
    let (second, text) = saved(&rt);
    assert_eq!(text, "one!?");
    assert_ne!(first, second);
    let order: Vec<&MarkdownEditorEvent> = rt
        .state
        .heard
        .iter()
        .filter(|e| {
            matches!(
                e,
                MarkdownEditorEvent::Cancelled(_) | MarkdownEditorEvent::Save { .. }
            )
        })
        .collect();
    assert!(
        matches!(order.as_slice(), [MarkdownEditorEvent::Cancelled(id), MarkdownEditorEvent::Save { .. }] if *id == first)
    );
    assert_eq!(rt.state.ed.saved(first), Applied::Stale);
    assert_eq!(rt.state.ed.saved(second), Applied::Accepted);
    support::settle(&mut rt);
    command(&mut rt, 's');
    assert_eq!(saves(&rt), 1, "nothing is left to save");
}

/// `MDE-041`, `MDE-043`: `Saved` shows only if the present text is the saved one; another answer changes
/// nothing.
#[test]
fn mde041_saved_shows_only_for_the_present_text() {
    let m = words();
    let mut rt = write("one", 3..3);
    support::type_text(&mut rt, "!");
    command(&mut rt, 's');
    let (first, _) = saved(&rt);
    support::type_text(&mut rt, "?");
    let other = RequestId(first.0.wrapping_add(1_000));
    assert_eq!(rt.state.ed.saved(other), Applied::Stale);
    assert_eq!(rt.state.ed.save_failed(other, "no"), Applied::Stale);
    assert_eq!(rt.state.ed.saved(first), Applied::Accepted);
    support::settle(&mut rt);
    assert!(rt.state.ed.is_changed());
    assert!(!drawn_in(&rt, "ed/status").contains(&m.saved));
    support::press(&mut rt, Key::Backspace);
    assert!(!rt.state.ed.is_changed(), "it is the saved text again");
    support::type_text(&mut rt, ".");
    command(&mut rt, 's');
    let (second, _) = saved(&rt);
    assert_eq!(rt.state.ed.saved(second), Applied::Accepted);
    assert_eq!(rt.state.ed.saved(second), Applied::Stale);
    support::settle(&mut rt);
    assert!(!rt.state.ed.is_changed());
    assert!(drawn_in(&rt, "ed/status").contains(&m.saved));
}

/// `MDE-042`, MJ3.1: after a failure the reason of the host shows, and saving goes on.
#[test]
fn mde042_a_failure_shows_its_reason() {
    let mut rt = write("one", 3..3);
    support::type_text(&mut rt, "!");
    command(&mut rt, 's');
    let (first, _) = saved(&rt);
    let answer = rt.state.ed.save_failed(first, "The disk is full");
    assert_eq!(answer, Applied::Accepted);
    support::settle(&mut rt);
    assert!(built(&rt, "ed/save-failed"));
    assert!(says(&mut rt, "The disk is full"));
    assert!(rt.state.ed.is_changed());
    command(&mut rt, 's');
    assert_eq!(saves(&rt), 2);
    let (second, _) = saved(&rt);
    assert_eq!(rt.state.ed.saved(second), Applied::Accepted);
    support::settle(&mut rt);
    assert!(!says(&mut rt, "The disk is full"));
}

/// `MDE-050`, MJ4.1: a text of exactly `document_bytes` opens, one more byte is refused and changes
/// nothing.
#[test]
fn mde050_a_text_above_the_limit_is_refused() {
    assert_eq!(EditorLimits::default().document_bytes, 1_048_576);
    let mut ed = MarkdownEditorState::new("ed");
    let limits = EditorLimits { document_bytes: 8 };
    ed.set_limits(limits);
    ed.open("12345678").expect("eight bytes fit");
    assert_eq!(limit(ed.open("123456789")), "document_bytes");
    assert_eq!(ed.text(), "12345678");
}

/// `MDE-050`: a line that takes the layout too much work is refused by the rule for lines of code, which
/// take 75,000 letters. This one has 200,000.
#[test]
fn mde050_a_line_that_costs_too_much_is_refused() {
    let mut ed = MarkdownEditorState::new("ed");
    ed.open("old").unwrap();
    assert_eq!(limit(ed.open("a".repeat(200_000))), "paragraph_effort");
    let marks = "a".to_owned() + &"\u{20d0}".repeat(5_000);
    assert_eq!(limit(ed.open(marks)), "paragraph_effort");
    assert_eq!(ed.text(), "old");
}

/// `MDE-051`, MJ4.1: a paste and an action above the limit leave the text, and the editor says so; single
/// letters are allowed.
#[test]
fn mde051_a_paste_above_the_limit_is_taken_back() {
    let m = words();
    let mut rt = write("12345678", 8..8);
    let limits = EditorLimits { document_bytes: 10 };
    rt.state.ed.set_limits(limits);
    support::settle(&mut rt);
    assert!(!says(&mut rt, &m.too_large) && !built(&rt, "ed/refused"));
    rt.paste("a pasted text");
    support::settle(&mut rt);
    assert_eq!(rt.state.ed.text(), "12345678");
    assert!(built(&rt, "ed/refused"), "the editor says so");
    command(&mut rt, 'a');
    command(&mut rt, 'b');
    assert_eq!(rt.state.ed.text(), "12345678");
    assert!(built(&rt, "ed/refused"));
    let end = rt.state.ed.text().len();
    assert!(rt.state.ed.select(end..end));
    support::settle(&mut rt);
    support::type_text(&mut rt, "abcd");
    assert_eq!(rt.state.ed.text(), "12345678abcd");
}

/// `MDE-051`: a drop, undo and redo above the limit leave the text too, and the editor says so.
#[test]
fn mde051_a_drop_undo_and_redo_above_the_limit_change_nothing() {
    let limits = EditorLimits { document_bytes: 10 };
    let mut rt = write("12345678", 8..8);
    rt.state.ed.set_limits(limits);
    support::settle(&mut rt);
    let [left, top, width, height] = support::rect(&rt, "ed/source-scroll");
    let at = (left + width / 2.0, top + height.min(40.0) / 2.0);
    rt.drop_text("a dropped text", Some(at));
    support::settle(&mut rt);
    assert_eq!(rt.state.ed.text(), "12345678", "the drop");
    assert!(built(&rt, "ed/refused"), "the drop is refused");
    rt.drop_text("9", Some(at));
    support::settle(&mut rt);
    assert_eq!(rt.state.ed.text().len(), 9, "a drop that fits is taken");
    for by_redo in [false, true] {
        let mut rt = write("123456789012", 0..12);
        support::press(&mut rt, Key::Backspace);
        assert_eq!(rt.state.ed.text(), "");
        if by_redo {
            rt.paste("a pasted text");
            support::settle(&mut rt);
            rt.state.ed.undo();
            support::settle(&mut rt);
            assert_eq!(rt.state.ed.text(), "");
        }
        rt.state.ed.set_limits(limits);
        support::settle(&mut rt);
        assert!(!built(&rt, "ed/refused"));
        if by_redo {
            rt.state.ed.redo();
        } else {
            rt.state.ed.undo();
        }
        support::settle(&mut rt);
        assert_eq!(rt.state.ed.text(), "", "redo: {by_redo}");
        assert!(built(&rt, "ed/refused"), "redo: {by_redo}");
    }
}

/// `MDE-051`, MJ4.1: a paste of many joined characters is taken back, and a change of the host above the
/// limit too.
#[test]
fn mde051_a_paste_that_costs_too_much_is_taken_back() {
    let mut rt = write("ab", 1..1);
    rt.paste("\u{20d0}".repeat(5_000));
    support::settle(&mut rt);
    assert_eq!(rt.state.ed.text(), "ab");
    assert!(built(&rt, "ed/refused"));
    let change = TextChange {
        range: 0..0,
        insert: "a".repeat(2_000_000),
        select: 0..0,
    };
    assert!(!rt.state.ed.apply(&change));
    assert_eq!(rt.state.ed.text(), "ab");
}

/// `MDE-060`: headings, signs and code of the source have the colors of `EditorTokens`, and distances
/// follow the design layer.
#[test]
fn mde060_colors_and_distances_come_from_the_tokens() {
    let text = "# Heading\n\n- item `code`";
    let pink = Color::srgb(0x00FF_00FF);
    let shown = |change: fn(&mut EditorTokens, Color)| {
        let mut s = host(text);
        let mut tokens = s.kit.ext::<EditorTokens>().into_owned();
        change(&mut tokens, pink);
        s.kit = s.kit.with_ext(tokens);
        s.ed.set_layout(EditorLayout::Write);
        let mut rt = window(s, view);
        magenta(&picture(&mut rt, WIDE))
    };
    assert_eq!(shown(|_, _| ()), 0);
    assert!(shown(|t, c| t.source_heading = c) > 20);
    assert!(shown(|t, c| t.source_marker = c) > 5);
    assert!(shown(|t, c| t.source_code = c) > 20);
    let place = |by: f32| {
        let mut s = host(text);
        let mut design = s.kit.ext::<Design>().into_owned();
        design.space.related *= by;
        design.space.group *= by;
        design.space.control *= by;
        s.kit = s.kit.with_ext(design);
        support::rect(&window(s, view), "ed/source-scroll")
    };
    assert_ne!(place(1.0), place(4.0));
}

/// `MDE-061`: the toolbar is one stop of the Tab key, and the arrows go between its buttons.
#[test]
fn mde061_the_toolbar_is_one_stop_of_the_tab_key() {
    let mut rt = open("words");
    let mut stops = Vec::new();
    for _ in 0..12 {
        support::press(&mut rt, Key::Tab);
        let now = support::focused(&rt);
        if stops.contains(&now) {
            break;
        }
        stops.push(now);
    }
    let tools: Vec<&String> = stops
        .iter()
        .filter(|key| key.starts_with("ed/tools"))
        .collect();
    assert_eq!(tools.len(), 1, "{stops:?}");
    support::tab_to(&mut rt, tools[0]);
    for _ in 0..20 {
        support::press(&mut rt, Key::Left);
    }
    let mut reached = std::collections::BTreeSet::new();
    for _ in 0..20 {
        reached.insert(support::focused(&rt));
        support::press(&mut rt, Key::Right);
    }
    for button in [
        "headings", "bold", "italic", "strike", "code", "bullets", "numbers", "tasks", "quote",
        "block", "link", "image", "table", "rule",
    ] {
        let key = format!("ed/tools/{button}");
        assert!(reached.contains(&key), "{button} in {reached:?}");
    }
    controls_have_names(&rt);
}

/// `MDE-061`, MJ5.1: a quote and a heading with the keyboard alone, in the wide and the narrow form.
#[test]
fn mde061_each_action_works_with_the_keyboard_alone() {
    for stacked in [false, true] {
        let mut s = host("title");
        s.stacked = stacked;
        s.ed.set_layout(EditorLayout::Write);
        let mut rt = window(s, view);
        rt.state.ed.select(0..5);
        support::settle(&mut rt);
        to_tool(&mut rt, "ed/tools/quote");
        support::press(&mut rt, Key::Enter);
        assert_eq!(rt.state.ed.text(), "> title");
        to_tool(&mut rt, "ed/tools/headings");
        support::press(&mut rt, Key::Enter);
        for _ in 0..10 {
            if support::focused(&rt) == "ed/heading-1" {
                break;
            }
            support::press(&mut rt, Key::Down);
        }
        support::press(&mut rt, Key::Enter);
        assert_eq!(rt.state.ed.text(), "# title");
    }
}

fn to_tool(rt: &mut Runtime<Host>, key: &str) {
    for _ in 0..20 {
        support::press(rt, Key::Tab);
        if support::focused(rt).starts_with("ed/tools") {
            break;
        }
    }
    for _ in 0..20 {
        support::press(rt, Key::Left);
    }
    for _ in 0..20 {
        if support::focused(rt) == key {
            return;
        }
        support::press(rt, Key::Right);
    }
    panic!("{key} is not reached");
}

/// `MDE-063`: words and characters show and follow the text.
#[test]
fn mde063_the_counts_follow_the_text() {
    let mut rt = write("one two", 7..7);
    let counts = |rt: &Runtime<Host>| {
        let words = drawn_in(rt, "ed/counts").concat() + &name_of(rt, "ed/counts");
        words
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let now = counts(&rt);
    assert!(
        now.contains(&"2".into()) && now.contains(&"7".into()),
        "{now:?}"
    );
    support::type_text(&mut rt, " three");
    let now = counts(&rt);
    assert!(
        now.contains(&"3".into()) && now.contains(&"13".into()),
        "{now:?}"
    );
}

/// `MDE-070`: the debug output of state and events holds no text and no address.
#[test]
fn mde070_state_and_events_show_no_text_in_their_debug_output() {
    let mut rt = write("topsecret [topsecret](https://topsecret.org/)", 0..0);
    support::type_text(&mut rt, "x");
    command(&mut rt, 's');
    rt.click_by_role("link", "topsecret");
    assert!(rt.state.heard.len() >= 3);
    let said = format!("{:?} {:?}", rt.state.ed, rt.state.heard);
    assert!(!said.contains("topsecret"));
}
