//! `markdown-editor@v1`, the actions on a text: `MDE-010` to `MDE-015`, `MDE-070`, and counts.
//!
//! Markdown has two ways to write some signs. The contract does not choose one, so `plain_signs`
//! makes them alike before a text is compared.

use std::ops::Range;

use rune_kit_extended::model::editor::{
    MarkdownFormat, SourceSign, TextChange, active_formats, apply_format, continue_line,
    count_text, indent_lines, insert_block, insert_image, insert_link, insert_table, source_signs,
};
use rune_kit_extended::rune::{Cx, El, Runtime};
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentState, DocumentView, LinkTarget,
};

use crate::common::{light, page, rest, shows, window};
use crate::support;

fn plain_signs(text: &str) -> String {
    let lines = text.lines().map(|line| {
        let blank = line.len() - line.trim_start().len();
        let (space, words) = line.split_at(blank);
        let listed = words.strip_prefix("* ").or(words.strip_prefix("+ "));
        listed.map_or_else(|| line.to_owned(), |item| format!("{space}- {item}"))
    });
    let text = lines.collect::<Vec<_>>().join("\n");
    text.replace('_', "*")
}

/// The place of `words` in `text`.
fn at(text: &str, words: &str) -> Range<usize> {
    let start = text
        .find(words)
        .unwrap_or_else(|| panic!("{words} in {text}"));
    start..start + words.len()
}

/// Applies the format to `words` and gives the new text and what is selected then.
fn format(text: &str, words: &str, format: MarkdownFormat) -> (String, String) {
    formatted(text, at(text, words), format)
}

fn formatted(text: &str, select: Range<usize>, format: MarkdownFormat) -> (String, String) {
    let change = apply_format(text, select, format).expect("the format applies");
    result(text, &change)
}

fn result(text: &str, change: &TextChange) -> (String, String) {
    let after = change.apply(text);
    let selected = after[change.select.clone()].to_owned();
    (after, selected)
}

/// `MDE-010`, `MDE-012`: the signs stand around the selected words, which stay selected.
#[test]
fn mde010_a_format_goes_around_the_selected_words() {
    for (kind, sign) in [
        (MarkdownFormat::Bold, "**"),
        (MarkdownFormat::Italic, "*"),
        (MarkdownFormat::Strikethrough, "~~"),
        (MarkdownFormat::Code, "`"),
    ] {
        let (after, selected) = format("say hello now", "hello", kind);
        assert_eq!(plain_signs(&after), format!("say {sign}hello{sign} now"));
        assert_eq!(selected.trim_matches(['*', '_', '~', '`']), "hello");
        let (back, selected) = format(&after, "hello", kind);
        assert_eq!(back, "say hello now", "the second time takes it away");
        assert_eq!(selected, "hello");
    }
}

/// `MDE-010`: without a selection the word at the caret gets the format.
#[test]
fn mde010_the_word_at_the_caret_gets_the_format() {
    for caret in [4, 6, 9] {
        let (after, _) = formatted("say hello now", caret..caret, MarkdownFormat::Bold);
        assert_eq!(plain_signs(&after), "say **hello** now", "caret at {caret}");
    }
}

/// `MDE-010`: each selected line gets the signs for itself.
#[test]
fn mde010_each_line_gets_its_own_signs() {
    let (after, _) = format(
        "one\ntwo\n\nthree",
        "one\ntwo\n\nthree",
        MarkdownFormat::Bold,
    );
    assert_eq!(plain_signs(&after), "**one**\n**two**\n\n**three**");
}

/// `MDE-010`: where the selected words have the format as a part of more words, the others keep it.
#[test]
fn mde010_a_part_loses_the_format_and_the_others_keep_it() {
    let (after, selected) = format("**one two three**", "two", MarkdownFormat::Bold);
    assert_eq!(plain_signs(&after), "**one** two **three**");
    assert_eq!(selected, "two");
}

/// `MDE-010`: where only some of the words have the format, all of them get it.
#[test]
fn mde010_mixed_words_all_get_the_format() {
    let text = "**one** two";
    let change = apply_format(text, 2..text.len(), MarkdownFormat::Bold).expect("it applies");
    let after = change.apply(text);
    for word in ["one", "two"] {
        let formats = active_formats(&after, at(&after, word));
        assert!(formats.has(MarkdownFormat::Bold), "{word} in {after}");
    }
    assert_eq!(after.replace(['*', '_'], ""), "one two");
}

/// `MDE-010`: between words the signs are written with the caret between them.
#[test]
fn mde010_between_words_the_caret_stands_between_the_signs() {
    let change = apply_format("a  b", 2..2, MarkdownFormat::Bold).expect("it applies");
    assert_eq!(plain_signs(&change.apply("a  b")), "a **** b");
    assert_eq!(change.select, 4..4);
}

/// `MDE-010`: in `a"b"c` two stars behind the `a` and before a quotation mark open nothing in
/// CommonMark and would be read as letters, so the text stays.
#[test]
fn mde010_signs_that_would_be_letters_are_not_written() {
    let text = "a\"b\"c";
    for kind in [MarkdownFormat::Bold, MarkdownFormat::Italic] {
        let change = apply_format(text, 1..4, kind);
        assert!(change.is_none_or(|c| c.apply(text) == text));
    }
}

/// `MDE-010`: the signs go around a link that the selection cuts, and no address changes.
#[test]
fn mde010_a_link_stays_whole() {
    let text = "see [the page](https://x.org/a_b) now";
    let (after, _) = formatted(text, 0..8, MarkdownFormat::Bold);
    let link = "[the page](https://x.org/a_b)";
    assert!(after.contains(link), "{after}");
    let around = after.replace(link, "LINK");
    assert_eq!(plain_signs(&around), "**see LINK** now");
    for kind in [
        MarkdownFormat::Bold,
        MarkdownFormat::Code,
        MarkdownFormat::Strikethrough,
    ] {
        for text in [text, "![a barn](pic_of_barn.png) here"] {
            for start in 0..text.len() {
                let Some(change) = apply_format(text, start..text.len() - 2, kind) else {
                    continue;
                };
                let after = change.apply(text);
                assert!(
                    after.contains("(https://x.org/a_b)") || after.contains("(pic_of_barn.png)"),
                    "{after}"
                );
            }
        }
    }
}

/// `MDE-011`: each format of lines applies to the selected lines.
#[test]
fn mde011_lines_get_their_sign() {
    for (kind, expected) in [
        (MarkdownFormat::Heading(2), "## one\n## two"),
        (MarkdownFormat::BulletList, "- one\n- two"),
        (MarkdownFormat::NumberedList, "1. one\n2. two"),
        (MarkdownFormat::TaskList, "- [ ] one\n- [ ] two"),
        (MarkdownFormat::Quote, "> one\n> two"),
        (MarkdownFormat::CodeBlock, "```\none\ntwo\n```"),
    ] {
        let (after, selected) = format("one\ntwo", "one\ntwo", kind);
        assert_eq!(plain_signs(after.trim()), expected);
        assert!(selected.contains("one") && selected.contains("two"));
    }
}

/// `MDE-011`: the new sign replaces the one that a line has.
#[test]
fn mde011_a_sign_is_replaced() {
    for before in ["- item", "3. item", "- [x] item", "# item", "> item"] {
        let (after, _) = format(before, "item", MarkdownFormat::Heading(3));
        assert_eq!(after, "### item", "from {before}");
    }
    let (after, _) = format("## item", "item", MarkdownFormat::BulletList);
    assert_eq!(plain_signs(&after), "- item");
}

/// `MDE-011`: within a code block no other format changes the text.
#[test]
fn mde011_code_takes_no_other_format() {
    let text = "```\nsome code\n```";
    for kind in [
        MarkdownFormat::Bold,
        MarkdownFormat::Italic,
        MarkdownFormat::Strikethrough,
        MarkdownFormat::Code,
        MarkdownFormat::Heading(1),
        MarkdownFormat::BulletList,
        MarkdownFormat::NumberedList,
        MarkdownFormat::TaskList,
        MarkdownFormat::Quote,
    ] {
        let change = apply_format(text, at(text, "code"), kind);
        assert!(change.is_none_or(|c| c.apply(text) == text), "{kind:?}");
    }
}

/// `MDE-013`: Enter begins the next item with its number or an empty box.
#[test]
fn mde013_enter_begins_the_next_item() {
    for (before, after) in [
        ("- one", "- one\n- "),
        ("3. one", "3. one\n4. "),
        ("- [x] one", "- [x] one\n- [ ] "),
        ("> one", "> one\n> "),
        ("  - one", "  - one\n  - "),
    ] {
        let change = continue_line(before, before.len()..before.len()).expect("it goes on");
        assert_eq!(change.apply(before), after);
        assert_eq!(change.select, after.len()..after.len());
    }
    assert!(continue_line("plain", 5..5).is_none());
}

/// `MDE-013`: in an item without words Enter ends the list: the line has no sign any more.
#[test]
fn mde013_enter_in_an_empty_item_ends_the_list() {
    for before in ["- one\n- ", "1. one\n2. ", "- [ ] one\n- [ ] ", "> one\n> "] {
        let end = before.len();
        let change = continue_line(before, end..end).expect("it ends the list");
        let after = change.apply(before);
        let (first, rest) = after.split_once('\n').expect("the first item stays");
        assert_eq!(first, before.lines().next().unwrap_or(""));
        assert_eq!(rest.trim(), "", "{after:?}");
    }
}

/// `MDE-014`: the items of a list in the selection go in and out; other text has nothing to indent.
#[test]
fn mde014_items_go_in_and_out() {
    let text = "- one\n- two\n- three";
    let select = at(text, "two\n- three");
    let change = indent_lines(text, select, false).expect("items go in");
    let after = change.apply(text);
    let lines: Vec<&str> = after.lines().collect();
    assert_eq!(lines[0], "- one");
    for (line, words) in [(lines[1], "- two"), (lines[2], "- three")] {
        assert_eq!(line.trim_start(), words);
        assert!(line.len() > words.len());
    }
    let change = indent_lines(&after, change.select.clone(), true).expect("and out");
    assert_eq!(change.apply(&after), text);
    assert!(indent_lines("plain text", 3..3, false).is_none());
}

// --- What Rune's reader makes of the inserted parts ---

struct Reader {
    doc: DocumentState,
    targets: Vec<LinkTarget>,
}

fn view(s: &Reader, _: &mut Cx<Reader>) -> El {
    let view = DocumentView::new().on_event(|s: &mut Reader, event, _| {
        if let DocumentEvent::Link(target) = event {
            s.targets.push(target);
        }
    });
    page(vec![rest(view.build(&s.doc, &light()))])
}

fn read(source: &str) -> Runtime<Reader> {
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default()).unwrap();
    let targets = Vec::new();
    window(Reader { doc, targets }, view)
}

/// `MDE-015`: a link is read as one, with the address that the user gave.
#[test]
fn mde015_a_link_leads_where_the_user_said() {
    for address in [
        "https://example.org/a",
        "https://example.org/a_(b)?c=(d",
        "https://example.org/a*b*c_d_",
        "https://example.org/a)b",
    ] {
        let text = "see page now";
        let change = insert_link(text, at(text, "page"), address).expect("it becomes a link");
        let mut rt = read(&change.apply(text));
        rt.click_by_role("link", "page");
        assert_eq!(rt.state.targets, [LinkTarget::Address(address.into())]);
        assert!(shows(&rt, "see page now"));
    }
}

/// `MDE-015`: words of several paragraphs or items of a list do not become a link.
#[test]
fn mde015_words_of_several_blocks_become_no_link() {
    for text in ["one\n\ntwo", "- one\n- two", "1. one\n2. two"] {
        let select = at(text, "one").start..at(text, "two").end;
        assert!(insert_link(text, select, "https://example.org").is_none());
    }
}

thread_local! {
    /// The addresses of the pictures that the view asked for.
    static ASKED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn with_pictures(s: &Reader, _: &mut Cx<Reader>) -> El {
    let view: DocumentView<Reader> = DocumentView::new().images(|address| {
        ASKED.with(|asked| asked.borrow_mut().push(address.to_owned()));
        None
    });
    page(vec![rest(view.build(&s.doc, &light()))])
}

/// `MDE-015`: a picture is read as one, also beside other text, with its description and address.
#[test]
fn mde015_a_picture_is_read_as_one() {
    let text = "before after";
    for description in ["A barn", "A [red] barn", "A *barn*"] {
        let change = insert_image(text, 7..7, description, "my pictures/a (1).png")
            .expect("a picture is inserted");
        let after = change.apply(text);
        let state = read(&after).state;
        ASKED.with(|asked| asked.borrow_mut().clear());
        let mut rt = window(state, with_pictures);
        let asked = ASKED.with(std::cell::RefCell::take);
        // Markdown may write the blank as `%20`; both are the same address.
        let is_right = |address: &String| address.replace("%20", " ") == "my pictures/a (1).png";
        assert!(
            !asked.is_empty() && asked.iter().all(is_right),
            "{after} asks for {asked:?}"
        );
        let images = support::names(&mut rt, "image");
        let named = rt.find_all_by_role("image", description).len();
        assert_eq!(named, 1, "{after} gives {images:?}");
        assert!(shows(&rt, "before") && shows(&rt, "after"));
    }
}

/// `MDE-015`: a dividing line between two lines of a paragraph is a line and makes no heading of the words
/// above it.
#[test]
fn mde015_a_dividing_line_stands_beside_other_text() {
    let text = "above\nbelow";
    let change = insert_block(text, 5, "---");
    let rt = read(&change.apply(text));
    assert!(rt.elements().iter().any(|e| e.role == "separator"));
    assert!(!rt.elements().iter().any(|e| e.role == "heading"));
    assert!(shows(&rt, "above") && shows(&rt, "below"));
}

/// `MDE-015`: a table is read as one with its columns and rows, also within a text.
#[test]
fn mde015_a_table_stands_beside_other_text() {
    let columns = ["Name".to_owned(), "a|b".to_owned()];
    let text = "above\nbelow";
    let change = insert_table(text, 5, &columns, 2);
    let rt = read(&change.apply(text));
    assert!(rt.elements().iter().any(|e| e.role == "table"));
    for words in ["above", "below", "Name", "a|b"] {
        assert!(shows(&rt, words), "{words} is drawn");
    }
}

/// `MDE-016`: the formats at the caret, on which the buttons rest.
#[test]
fn mde016_the_formats_at_the_caret_are_known() {
    let text = "## Say **bold *both*** and ~~gone~~ `code`\n\n- [ ] task\n\n> quote\n\n1. item";
    let has = |words: &str, kind| active_formats(text, at(text, words)).has(kind);
    assert_eq!(active_formats(text, at(text, "Say")).heading(), Some(2));
    assert!(has("bold", MarkdownFormat::Bold) && !has("bold", MarkdownFormat::Italic));
    assert!(has("both", MarkdownFormat::Bold) && has("both", MarkdownFormat::Italic));
    assert!(has("gone", MarkdownFormat::Strikethrough));
    assert!(has("code", MarkdownFormat::Code));
    assert!(has("task", MarkdownFormat::TaskList));
    assert!(has("quote", MarkdownFormat::Quote));
    assert!(has("item", MarkdownFormat::NumberedList));
    assert_eq!(active_formats(text, at(text, "item")).heading(), None);
}

/// `MDE-063`: words and characters, letters of several bytes counted once.
#[test]
fn mde063_words_and_characters_are_counted() {
    let counts = count_text("zwei größere Wörter");
    assert_eq!((counts.words, counts.characters), (3, 19));
    let counts = count_text("");
    assert_eq!((counts.words, counts.characters), (0, 0));
}

/// Catalog, `source`: headings, signs and code of the source are found within it.
#[test]
fn mde060_the_signs_of_the_source_are_marked() {
    let text = "# Head\n\n- item `code`";
    let all = source_signs(text);
    let has = |sign: SourceSign, words: &str| {
        let place = at(text, words);
        all.iter()
            .any(|m| m.sign == sign && m.range.start <= place.start && m.range.end >= place.end)
    };
    assert!(has(SourceSign::Heading, "Head"));
    assert!(has(SourceSign::Marker, "-"));
    assert!(has(SourceSign::Code, "code"));
    assert!(all.iter().all(|m| text.get(m.range.clone()).is_some()));
}

/// Catalog, `change`: what `between` finds leads from the one text to the other; equal texts have none.
/// A place before the change stays, one behind it moves by the difference.
#[test]
fn mde012_a_change_leads_from_one_text_to_the_other() {
    for (before, after) in [
        ("abc", "axxc"),
        ("", "new"),
        ("old", ""),
        ("grün", "grau"),
        ("ä", "ö"),
    ] {
        let change = TextChange::between(before, after).expect("they differ");
        assert_eq!(change.apply(before), after);
    }
    assert!(TextChange::between("same", "same").is_none());
    let change = TextChange {
        range: 2..4,
        insert: "12345".into(),
        select: 7..7,
    };
    assert_eq!((change.map(1, false), change.map(6, false)), (1, 9));
    let insert = TextChange {
        range: 2..2,
        insert: "xy".into(),
        select: 4..4,
    };
    assert_eq!((insert.map(2, false), insert.map(2, true)), (2, 4));
}

/// `MDE-070`: the debug output of a change holds no part of the text.
#[test]
fn mde070_a_change_shows_no_text_in_its_debug_output() {
    let change = TextChange {
        range: 0..1,
        insert: "topsecret".into(),
        select: 0..0,
    };
    assert!(!format!("{change:?}").contains("topsecret"));
}

/// `MDE-010` to `MDE-015` with many selections: every action gives a text with whole letters and a
/// selection within it, and takes no letter away.
#[test]
fn mde010_no_selection_breaks_a_text() {
    let text = "Grüße *an* **alle**\n- 1. ä\n> `ö` [ü](x)\n```\nß\n```\n| a | b |\n|---|---|\n";
    let places: Vec<usize> = (0..=text.len())
        .filter(|i| text.is_char_boundary(*i))
        .collect();
    let letters = |text: &str| -> String { text.chars().filter(|c| c.is_alphabetic()).collect() };
    let kinds = [
        MarkdownFormat::Bold,
        MarkdownFormat::Italic,
        MarkdownFormat::Strikethrough,
        MarkdownFormat::Code,
        MarkdownFormat::Heading(1),
        MarkdownFormat::BulletList,
        MarkdownFormat::NumberedList,
        MarkdownFormat::TaskList,
        MarkdownFormat::Quote,
        MarkdownFormat::CodeBlock,
    ];
    for (n, &start) in places.iter().enumerate() {
        for &end in places[n..].iter().step_by(5) {
            for kind in kinds {
                let Some(change) = apply_format(text, start..end, kind) else {
                    continue;
                };
                let after = change.apply(text);
                assert!(after.get(change.select.clone()).is_some());
                assert_eq!(letters(&after), letters(text), "{kind:?} at {start}..{end}");
            }
        }
    }
}
