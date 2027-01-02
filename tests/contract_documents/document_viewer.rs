//! `document-viewer@v4`: `DOC-001` to `DOC-025`. The formulas stand in `document_formulas`.

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::rune::{Color, Cx, El, Key, Runtime, row, text};
use rune_kit_extended::rune_kit::markdown::MarkdownRenderers;
use rune_kit_extended::rune_kit::{FenceContext, Kit};
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentOutline, DocumentSearch, DocumentState, DocumentView,
    LINK_SCHEMES, LinkTarget,
};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::tokens::DocumentTokens;

use crate::common::{
    copied, copied_by, drawn, high, in_view, light, limit, magenta, page, picture, rest, says,
    select_text, shows, window, window_of,
};
use crate::support;

struct Host {
    doc: DocumentState,
    heard: Vec<DocumentEvent>,
    kit: Kit,
    data: Loadable<()>,
    schemes: Option<Vec<String>>,
    renderers: Option<MarkdownRenderers>,
}

fn host(source: &str) -> Host {
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default())
        .expect("the source is within the limits");
    Host {
        doc,
        heard: Vec::new(),
        kit: light(),
        data: Loadable::Ready(()),
        schemes: None,
        renderers: None,
    }
}

fn document(s: &Host) -> El {
    let mut view = DocumentView::new()
        .data(s.data.clone())
        .on_event(|s: &mut Host, event, _| s.heard.push(event));
    if let Some(schemes) = &s.schemes {
        view = view.link_schemes(schemes.clone());
    }
    if let Some(renderers) = &s.renderers {
        view = view.renderers(renderers.clone());
    }
    view.build(&s.doc, &s.kit)
}

/// The document alone, which fills the window.
fn alone(s: &Host, _: &mut Cx<Host>) -> El {
    page(vec![rest(document(s))])
}

/// The outline at the left, the search above the document.
fn reader(s: &Host, _: &mut Cx<Host>) -> El {
    let outline = DocumentOutline::new(|s: &mut Host| &mut s.doc).build(&s.doc, &s.kit);
    let search = DocumentSearch::new(|s: &mut Host| &mut s.doc).build(&s.doc, &s.kit);
    let left = page(vec![rest(outline)]).w(260.0);
    let right = page(vec![high(search, 56.0), rest(document(s))])
        .grow(1.0)
        .min_w(0.0);
    row().w_full().h_full().child(left).child(right)
}

fn words() -> Messages {
    light().ext::<Messages>().into_owned()
}

fn small(change: impl FnOnce(&mut DocumentLimits)) -> DocumentLimits {
    let mut limits = DocumentLimits::default();
    change(&mut limits);
    limits
}

/// A paragraph for each number, high enough together that the window shows only a part of them.
fn filler(count: usize) -> String {
    (0..count).fold(String::new(), |all, n| {
        all + &format!("Filler paragraph number {n}.\n\n")
    })
}

// --- State ---

/// `DOC-001`, J3.4: a source of exactly `document_bytes` is taken, one more byte is refused with the
/// name of the limit, and the old source stays.
#[test]
fn doc001_a_source_above_document_bytes_is_refused_and_the_old_one_stays() {
    let limits = small(|l| l.document_bytes = 10);
    let mut doc = DocumentState::new("doc");
    doc.set_source("# 90123456", &limits)
        .expect("ten bytes fit");
    assert_eq!(
        limit(doc.set_source("# 901234567", &limits)),
        "document_bytes"
    );
    assert_eq!(doc.source(), "# 90123456");
    assert_eq!(doc.outline().len(), 1);
    assert_eq!(doc.outline()[0].text, "90123456");
}

/// `DOC-001`: the limit counts bytes, not letters: six times two bytes are twelve.
#[test]
fn doc001_document_bytes_counts_bytes() {
    let limits = small(|l| l.document_bytes = 11);
    let mut doc = DocumentState::new("doc");
    assert_eq!(limit(doc.set_source("ääääää", &limits)), "document_bytes");
    doc.set_source("äääää", &limits).expect("ten bytes fit");
}

/// `DOC-001`: quotes and lists count together for `markdown_nesting`; its default is 32.
#[test]
fn doc001_a_source_nested_too_deeply_is_refused_and_the_old_one_stays() {
    let limits = DocumentLimits::default();
    assert_eq!(limits.markdown_nesting, 32);
    let mut doc = DocumentState::new("doc");
    let allowed = format!("{}deep", "> ".repeat(32));
    doc.set_source(allowed.clone(), &limits)
        .expect("32 quotes fit");
    let quotes = format!("{}deep", "> ".repeat(33));
    assert_eq!(limit(doc.set_source(quotes, &limits)), "markdown_nesting");
    let few = small(|l| l.markdown_nesting = 2);
    let lists = "- one\n  - two\n    - three\n";
    assert_eq!(limit(doc.set_source(lists, &few)), "markdown_nesting");
    let mixed = "> - one\n>   - two\n";
    assert_eq!(limit(doc.set_source(mixed, &few)), "markdown_nesting");
    assert_eq!(doc.source(), allowed);
}

/// `DOC-001`: the limits that the catalog names have the values of the architecture, `image_bytes`
/// the one of `[limits]`.
#[test]
fn doc001_the_limits_have_the_defaults_of_the_catalog() {
    let limits = DocumentLimits::default();
    assert_eq!(limits.document_bytes, 8_388_608);
    assert_eq!(limits.diagram_bytes, 262_144);
    assert_eq!(limits.image_bytes, 268_435_456);
    assert_eq!(limits.image_pixels, 40_000_000);
}

/// `DOC-002`, J1.1: three levels of headings are listed with level, plain text and a key of their
/// own; a heading in a quote or a list is not at the top level.
#[test]
fn doc002_the_outline_lists_the_headings_at_the_top_level() {
    let source =
        "# First *part*\n\n> # Quoted\n\n- # Listed\n\n## Second `code` [link](#a)\n\n### Third\n";
    let mut doc = DocumentState::new("doc");
    doc.set_source(source, &DocumentLimits::default()).unwrap();
    let found: Vec<(u8, &str)> = doc
        .outline()
        .iter()
        .map(|h| (h.level, h.text.as_str()))
        .collect();
    assert_eq!(
        found,
        [(1, "First part"), (2, "Second code link"), (3, "Third")]
    );
    let keys: std::collections::BTreeSet<&str> =
        doc.outline().iter().map(|h| h.key.as_str()).collect();
    assert_eq!(keys.len(), 3, "each heading has its own block key");
}

/// `DOC-003`, J2.1: neither case nor an accent that the query leaves out counts.
#[test]
fn doc003_search_ignores_case_and_accents_that_the_query_leaves_out() {
    let mut s = host("Müller met MÜLLER and Miller.");
    s.doc.set_query("muller");
    assert_eq!(s.doc.matches(), 2);
    assert!(s.doc.current().is_some());
}

/// `DOC-003`: an accent that the query has counts.
#[test]
fn doc003_an_accent_in_the_query_has_to_be_there() {
    let mut s = host("Muller met Müller.");
    s.doc.set_query("müller");
    assert_eq!(s.doc.matches(), 1);
}

/// `DOC-003`: the text is found as it is drawn: without the signs of Markdown, without the address of
/// a link, and only within one block.
#[test]
fn doc003_search_finds_what_is_drawn() {
    let mut s = host("A **bo**ld [word](https://example.org/hidden) ends\n\nhere.");
    s.doc.set_query("bold word");
    assert_eq!(s.doc.matches(), 1);
    s.doc.set_query("hidden");
    assert_eq!(s.doc.matches(), 0);
    s.doc.set_query("**");
    assert_eq!(s.doc.matches(), 0);
    s.doc.set_query("ends here");
    assert_eq!(s.doc.matches(), 0);
}

/// `DOC-003`: an empty query gives no match.
#[test]
fn doc003_an_empty_query_gives_none() {
    let mut s = host("one one");
    s.doc.set_query("one");
    assert_eq!(s.doc.matches(), 2);
    s.doc.set_query("");
    assert_eq!(s.doc.matches(), 0);
    assert_eq!(s.doc.current(), None);
}

/// `DOC-004`, J2.1: with two matches next and previous go to the other one and wrap at both ends.
#[test]
fn doc004_next_and_previous_move_and_wrap() {
    let mut s = host("one, one and one");
    s.doc.set_query("one");
    let mut rt = window(s, alone);
    let mut ahead = vec![rt.state.doc.current().unwrap()];
    for _ in 0..3 {
        rt.update(|s, tx| s.doc.next(tx));
        ahead.push(rt.state.doc.current().unwrap());
    }
    assert_eq!(ahead[3], ahead[0], "three steps lead once around");
    let different: std::collections::BTreeSet<usize> = ahead.iter().copied().collect();
    assert_eq!(different.len(), 3);
    let mut back = vec![ahead[3]];
    for _ in 0..3 {
        rt.update(|s, tx| s.doc.previous(tx));
        back.push(rt.state.doc.current().unwrap());
    }
    back.reverse();
    assert_eq!(back, ahead);
}

/// `DOC-005`, J2.1: a shorter source is searched again, and the current match is one of those left.
#[test]
fn doc005_the_matches_follow_the_source() {
    let mut s = host("one\n\none\n\none");
    s.doc.set_query("one");
    let mut rt = window(s, alone);
    rt.update(|s, tx| {
        s.doc.next(tx);
        s.doc.next(tx);
    });
    let limits = DocumentLimits::default();
    rt.state.doc.set_source("one, one", &limits).unwrap();
    assert_eq!(rt.state.doc.matches(), 2);
    assert!(rt.state.doc.current().is_some_and(|at| at < 2));
    rt.state.doc.set_source("nothing", &limits).unwrap();
    assert_eq!(rt.state.doc.matches(), 0);
    assert_eq!(rt.state.doc.current(), None);
}

/// `DOC-006`: a search, the next match, an entry of the outline and the wheel report no event and
/// leave the source, the only committed state.
#[test]
fn doc006_search_outline_and_scrolling_report_nothing() {
    let source = format!("# Start\n\n{}# End\n\none one", filler(60));
    let mut rt = window(host(&source), reader);
    let field = search_field(&rt);
    rt.click_by_role("textbox", &field);
    support::type_text(&mut rt, "one");
    support::press(&mut rt, Key::Enter);
    rt.click_by_role("link", "End");
    rt.wheel(600.0, 400.0, -120.0);
    support::settle(&mut rt);
    assert!(rt.state.doc.matches() >= 2);
    assert!(rt.state.heard.is_empty());
    assert_eq!(rt.state.doc.source(), source);
}

/// `DOC-007`, J3.4: a Mermaid fence above `diagram_bytes` is refused, in a list and a quote too, and
/// the old document stays. `graph TD; A-->B` has 15 bytes.
#[cfg(feature = "diagrams")]
#[test]
fn doc007_a_large_diagram_is_refused_wherever_it_stands() {
    let mut doc = DocumentState::new("doc");
    let fence = "```mermaid\ngraph TD; A-->B\n```";
    let in_list = "- item\n\n  ```mermaid\n  graph TD; A-->B\n  ```";
    let in_quote = "> ```mermaid\n> graph TD; A-->B\n> ```";
    // A line end at the end of the diagram may count or not: 16 bytes have room for both.
    let enough = small(|l| l.diagram_bytes = 16);
    let few = small(|l| l.diagram_bytes = 14);
    for source in [fence, in_list, in_quote] {
        doc.set_source("old", &enough).unwrap();
        assert_eq!(limit(doc.set_source(source, &few)), "diagram_bytes");
        assert_eq!(doc.source(), "old");
        doc.set_source(source, &enough).expect("the diagram fits");
    }
}

/// `DOC-007`, J3.4: a longer block of other code is no diagram and is drawn.
#[test]
fn doc007_other_code_has_no_limit_of_diagrams() {
    let mut s = host("old");
    let few = small(|l| l.diagram_bytes = 4);
    s.doc
        .set_source("```text\na longer block of code\n```", &few)
        .expect("only diagrams are checked");
    let rt = window(s, alone);
    assert!(shows(&rt, "a longer block of code"));
}

/// `DOC-007`: without the feature a Mermaid fence is code and is not checked.
#[cfg(not(feature = "diagrams"))]
#[test]
fn doc007_without_the_feature_a_diagram_is_code() {
    let mut s = host("old");
    let few = small(|l| l.diagram_bytes = 4);
    s.doc
        .set_source("```mermaid\ngraph TD; A-->B\n```", &few)
        .expect("nothing is checked");
    let rt = window(s, alone);
    assert!(shows(&rt, "graph TD; A-->B"));
}

/// `DOC-008`, J3.5: about 490,000 English and 150,000 Chinese letters fit in one paragraph, so twice
/// as many of each are refused with `paragraph_effort`, and the old document stays.
#[test]
fn doc008_a_paragraph_that_costs_too_much_is_refused() {
    let limits = DocumentLimits::default();
    let mut doc = DocumentState::new("doc");
    doc.set_source("old", &limits).unwrap();
    let english = "word ".repeat(200_000);
    let chinese = "漢字".repeat(150_000);
    let heading = format!("# {english}");
    for source in [english, chinese, heading] {
        assert_eq!(limit(doc.set_source(source, &limits)), "paragraph_effort");
        assert_eq!(doc.source(), "old");
    }
}

/// `DOC-008`: a table cell and the description of an image are measured too. A mark of `U+20D0` weighs
/// 12 and makes no room: 600 of them are 7,200 and above 6,000, 40 of them are 480.
#[test]
fn doc008_marks_without_room_are_refused_wherever_they_stand() {
    let limits = DocumentLimits::default();
    let mut doc = DocumentState::new("doc");
    doc.set_source("old", &limits).unwrap();
    let many = format!("a{}", "\u{20d0}".repeat(600));
    let few = format!("a{}", "\u{20d0}".repeat(40));
    let places = |words: &str| {
        [
            words.to_owned(),
            format!("# {words}"),
            format!("| A |\n|---|\n| {words} |"),
            format!("![{words}](picture.png)"),
        ]
    };
    for source in places(&many) {
        assert_eq!(limit(doc.set_source(source, &limits)), "paragraph_effort");
        assert_eq!(doc.source(), "old");
    }
    for source in places(&few) {
        doc.set_source(source, &limits).expect("few marks fit");
    }
}

/// `DOC-008`, J3.5: a paragraph of 5,000 characters in any script is drawn.
#[test]
fn doc008_five_thousand_characters_of_each_script_are_taken() {
    let limits = DocumentLimits::default();
    let scripts = [
        "The quick brown fox jumps. ",
        "Съешь ещё этих мягких булок. ",
        "السلام عليكم ورحمة الله ",
        "नमस्ते दुनिया कैसे हो ",
        "สวัสดีชาวโลกทุกคน ",
        "မင်္ဂလာပါ ကမ္ဘာလောက ",
        "བཀྲ་ཤིས་བདེ་ལེགས། ",
        "春眠暁を覚えず。",
        "안녕하세요 세계 여러분 ",
        "שָׁלוֹם עֲלֵיכֶם ",
    ];
    for words in scripts {
        let source: String = words.chars().cycle().take(5_000).collect();
        let mut doc = DocumentState::new("doc");
        assert!(
            doc.set_source(source, &limits).is_ok(),
            "{words} was refused"
        );
    }
}

/// `DOC-009`, J3.6: paragraphs that are each below the limit, but not together: a document of up to 64
/// blocks is laid out together and holds 1 million English letters. Four times 400,000 are 1.6 million.
#[test]
fn doc009_paragraphs_that_cost_too_much_together_are_refused() {
    let limits = DocumentLimits::default();
    let one = "word ".repeat(80_000);
    let mut doc = DocumentState::new("doc");
    doc.set_source(one.clone(), &limits)
        .expect("one of them fits");
    let all = [one.as_str(); 4].join("\n\n");
    assert_eq!(limit(doc.set_source(all, &limits)), "paragraph_effort");
    assert_eq!(doc.source(), one);
}

/// `DOC-009`, J3.6, `fixed_counts`: a document at each of the counts opens, and one above is refused. The lines are
/// blank, the 400,000 signs stand 100 by 100 in 4,000 short paragraphs, and a plain item of a list counts two, so each
/// text comes near to one of the counts only.
#[test]
fn doc009_a_document_above_one_of_the_fixed_counts_is_refused() {
    let limits = DocumentLimits::default();
    let mut doc = DocumentState::new("doc");
    let signs = format!("{}\n\n", "& ".repeat(100).trim_end()).repeat(4_000);
    for (what, full, more) in [
        (
            "lines",
            "\n".repeat(499_999) + "a",
            "\n".repeat(500_000) + "a",
        ),
        ("signs", signs.clone(), signs + "&"),
        ("elements", "a\n\n".repeat(100_000), "a\n\n".repeat(100_001)),
        ("items", "- a\n".repeat(20_000), "- a\n".repeat(20_001)),
    ] {
        doc.set_source("old", &limits).unwrap();
        match doc.set_source(more, &limits) {
            Err(error) => assert_eq!(limit::<()>(Err(error)), "paragraph_effort", "{what}"),
            Ok(()) => panic!("{what} were not refused"),
        }
        assert_eq!(doc.source(), "old", "{what}");
        let opened = doc.set_source(full, &limits);
        assert!(opened.is_ok(), "{what} at the count");
    }
}

/// `DOC-009`, `fixed_counts`: each `|` counts three times. 133,333 of them are 399,999 signs.
#[test]
fn doc009_a_stroke_counts_three_times() {
    let limits = DocumentLimits::default();
    let mut doc = DocumentState::new("doc");
    let row = format!("{}\n\n", "a | ".repeat(50).trim_end());
    let strokes = |count: usize| row.repeat(count / 50) + &"b | ".repeat(count % 50);
    doc.set_source(strokes(133_333), &limits)
        .expect("399,999 signs fit");
    assert_eq!(
        limit(doc.set_source(strokes(133_334), &limits)),
        "paragraph_effort"
    );
}

// --- View ---

/// `DOC-010`: the text is at most `content_width` wide, also in a wider window, and a heading has its
/// role.
#[test]
fn doc010_the_text_is_at_most_content_width_wide() {
    let source = format!("# Title\n\n{}", "many words in one line ".repeat(30));
    let mut s = host(&source);
    let mut tokens = s.kit.ext::<DocumentTokens>().into_owned();
    tokens.content_width = 320.0;
    s.kit = s.kit.with_ext(tokens);
    let rt = window(s, alone);
    assert_eq!(rt.find_all_by_role("heading", "Title").len(), 1);
    let all = rt.elements();
    let text = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains("many words")))
        .expect("the paragraph is drawn");
    assert!(text.rect[2] <= 320.5, "{} wide", text.rect[2]);
    assert!(text.rect[2] > 200.0, "the paragraph uses its width");
}

/// What tells the entry of the outline from the others: its color, ground and state. Neither the focus nor the pointer is
/// on it, so that only the mark makes a difference.
fn look(rt: &mut Runtime<Host>, entry: &str) -> String {
    rt.pointer_leave();
    rt.update(|_, tx| tx.blur());
    support::settle(rt);
    let all = rt.find_all_by_role("link", entry);
    let found = all.first().unwrap_or_else(|| panic!("no entry {entry}"));
    let inside = rt.elements().into_iter().find(|e| {
        e.text.as_deref() == Some(entry)
            && e.rect[0] >= found.rect[0] - 1.0
            && e.rect[1] >= found.rect[1] - 1.0
            && e.rect[1] < found.rect[1] + found.rect[3]
    });
    let node = support::node(rt, "link", entry);
    format!(
        "{:?} {:?} {:?} {}",
        inside.and_then(|e| e.text_color),
        found.effective_fill,
        found.border_color,
        node["current"]
    )
}

/// `DOC-011`, `DOC-013`, J1.1: the last entry of the outline is chosen by keyboard: the view shows its
/// heading, and the outline marks it.
#[test]
fn doc011_an_entry_of_the_outline_leads_to_its_heading_by_keyboard() {
    let source = format!(
        "# First\n\n{}# Last\n\nThe end.\n\n{}",
        filler(80),
        filler(40)
    );
    let mut rt = window(host(&source), reader);
    assert!(!shows(&rt, "The end."), "the heading starts far away");
    let before = look(&mut rt, "Last");
    rt.focus_by_role("link", "Last");
    support::press(&mut rt, Key::Enter);
    let end = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some("The end."))
        .expect("the part below the heading is drawn");
    assert!(end.visible[3] > 1.0, "it is in view");
    let after = look(&mut rt, "Last");
    assert_ne!(before, after, "the entry is marked");
    assert_ne!(after, look(&mut rt, "First"), "and the other one is not");
}

/// `DOC-011`: after the source changed, the mark stays with the heading of the same level and text, and
/// goes when there is none.
#[test]
fn doc011_the_mark_stays_with_its_heading() {
    let mut rt = window(host("# One\n\na\n\n# Two\n\nb\n\n# Three\n\nc"), reader);
    let plain = look(&mut rt, "Two");
    rt.click_by_role("link", "Two");
    support::settle(&mut rt);
    rt.pointer_leave();
    let limits = DocumentLimits::default();
    let source = "# New\n\nn\n\n# One\n\na\n\n# Two\n\nb\n\n# Three\n\nc";
    rt.state.doc.set_source(source, &limits).unwrap();
    support::settle(&mut rt);
    let (one, two) = (look(&mut rt, "One"), look(&mut rt, "Two"));
    assert_ne!(two, plain, "the same heading is marked");
    assert_ne!(one, two, "and not the one in its old place");
    let source = "# New\n\nn\n\n# One\n\na\n\n## Two\n\nb\n\n# Three\n\nc";
    rt.state.doc.set_source(source, &limits).unwrap();
    support::settle(&mut rt);
    let (one, three) = (look(&mut rt, "One"), look(&mut rt, "Three"));
    assert_eq!(one, three);
    assert_eq!(look(&mut rt, "New"), one, "no heading is marked");
}

/// `DOC-011`: an outline of more than 200 headings builds only those in view.
#[test]
fn doc011_a_long_outline_builds_only_what_is_in_view() {
    let source = (0..1_000).fold(String::new(), |all, n| all + &format!("# Heading {n}\n\n"));
    let mut rt = window(host(&source), reader);
    assert_eq!(rt.state.doc.outline().len(), 1_000);
    let entries = support::names(&mut rt, "link").len();
    assert!(entries > 5, "the outline shows its entries");
    assert!(entries < 200, "{entries} entries are built");
}

/// A kit that draws all matches, the current one too, in magenta.
fn magenta_marks() -> Kit {
    let kit = light();
    let mut tokens = kit.ext::<DocumentTokens>().into_owned();
    tokens.search_match = Color::srgb(0x00FF_00FF);
    tokens.search_current = Color::srgb(0x00FF_00FF);
    kit.with_ext(tokens)
}

/// `DOC-012`: matches are marked in their color, and the current one differs also where both tokens
/// have the same color.
#[test]
fn doc012_the_current_match_is_marked_by_more_than_color() {
    let size = (600.0, 300.0);
    let mut s = host("one and one");
    s.kit = magenta_marks();
    let mut rt = window_of(s, alone, size);
    assert_eq!(magenta(&picture(&mut rt, size)), 0);
    rt.state.doc.set_query("one");
    support::settle(&mut rt);
    let first = picture(&mut rt, size);
    assert!(magenta(&first) > 50, "the matches are marked");
    rt.update(|s, tx| s.doc.next(tx));
    support::settle(&mut rt);
    let second = picture(&mut rt, size);
    assert!(first != second, "the current match looks different");
}

/// `DOC-012`, J2.1: the view scrolls to the current match, also when its block is far away.
#[test]
fn doc012_the_view_scrolls_to_a_match_far_away() {
    let source = format!("needle first\n\n{}needle last", filler(400));
    let mut s = host(&source);
    s.doc.set_query("needle");
    let mut rt = window(s, alone);
    for end in ["needle last", "needle first"] {
        rt.update(|s, tx| s.doc.next(tx));
        support::settle(&mut rt);
        support::settle(&mut rt);
        let all = rt.elements();
        let found = all.iter().find(|e| e.text.as_deref() == Some(end));
        assert!(
            found.is_some_and(|e| e.visible[3] > 1.0),
            "{end} is in view"
        );
    }
}

/// `DOC-012`: of 1,500 matches the 500 around the current one are marked. They are as wide as each
/// other, so 1,500 marks have three times the ground of 500 in a document that has only these.
#[test]
fn doc012_of_many_matches_five_hundred_are_marked() {
    let size = (1000.0, 1600.0);
    let ground = |count: usize| {
        let mut s = host(&"ab xy ".repeat(count));
        s.kit = magenta_marks();
        s.doc.set_query("ab");
        assert_eq!(s.doc.matches(), count);
        let mut rt = window_of(s, alone, size);
        magenta(&picture(&mut rt, size))
    };
    let (all, some) = (ground(500), ground(1_500));
    assert!(all > 1_000, "500 matches are marked");
    assert!(
        some * 10 < all * 12,
        "{some} pixels are marked, and 500 matches have {all}"
    );
    assert!(some > 1_000, "those around the current one are marked");
}

/// The name of the text field in the search.
fn search_field(rt: &Runtime<Host>) -> String {
    let all = rt.elements();
    let field = all
        .iter()
        .find(|e| e.role == "textbox" || e.role == "searchbox")
        .expect("the search has a text field");
    field.accessible_name.clone().unwrap_or_default()
}

/// `DOC-013`, J2.1: outline and search have the roles of `roles`; the user searches, goes on and reads
/// the count, by pointer and by keyboard.
#[test]
fn doc013_search_works_by_pointer_and_by_keyboard() {
    let mut rt = window(host("# Top\n\nMüller met MÜLLER."), reader);
    let m = words();
    for role in ["search", "navigation", "document"] {
        let all = rt.elements();
        assert!(all.iter().any(|e| e.role == role), "{role} is there");
    }
    let field = search_field(&rt);
    assert!(!field.is_empty());
    rt.click_by_role("textbox", &field);
    support::type_text(&mut rt, "muller");
    assert_eq!(rt.state.doc.matches(), 2);
    assert!(
        support::names(&mut rt, "status")
            .iter()
            .any(|n| n.contains('2'))
            || drawn(&rt).iter().any(|t| t.contains('2')),
        "the count is shown"
    );
    let first = rt.state.doc.current();
    rt.click_by_role("button", &m.document_next);
    assert_ne!(rt.state.doc.current(), first);
    rt.click_by_role("button", &m.document_previous);
    assert_eq!(rt.state.doc.current(), first);
    rt.focus_by_role("button", &m.document_next);
    support::press(&mut rt, Key::Enter);
    assert_ne!(rt.state.doc.current(), first);
    rt.focus_by_role("button", &m.document_previous);
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.doc.current(), first);
}

/// `DOC-014`, J1.2: a selected text arrives on the clipboard, and the button puts the source there, as
/// it is written and without an event.
#[test]
fn doc014_text_and_source_are_copied() {
    let source = "# Title\n\nSome **strong** words.\n";
    let mut rt = window(host(source), reader);
    select_text(&mut rt, "Some strong words.");
    let text = copied(&mut rt);
    assert!(text.contains("strong"), "{text:?}");
    let name = words().document_copy;
    let all = copied_by(&mut rt, |rt| rt.click_by_role("button", &name));
    assert_eq!(all, source);
    assert!(rt.state.heard.is_empty());
}

/// `DOC-015`, `DOC-010`, J4.1: loading, empty and failed show the presets of `navigation-and-states`,
/// in light and dark.
#[test]
fn doc015_loading_empty_and_failed_show_their_presets() {
    for dark in [false, true] {
        let m = words();
        for (data, role, title) in [
            (Loadable::Loading, "status", &m.loading),
            (Loadable::Empty, "status", &m.empty),
            (
                Loadable::Failed("The disk is gone".into()),
                "alert",
                &m.failed,
            ),
        ] {
            let mut s = host("The document");
            s.kit = Kit::neutral(dark);
            let failed = matches!(data, Loadable::Failed(_));
            s.data = data;
            let mut rt = window(s, alone);
            let found = support::nodes(&mut rt)
                .iter()
                .any(|n| n["role"] == role && n["name"] == title.as_str());
            assert!(found, "{title} as {role}");
            assert!(!shows(&rt, "The document"));
            assert_eq!(says(&mut rt, "The disk is gone"), failed);
        }
    }
}

// --- Links, images and blocks ---

/// `DOC-020`, J3.1: each link gives one event with its kind and its real target, and nothing is opened.
#[test]
fn doc020_a_link_gives_one_event_of_its_kind() {
    let source = "[web](https://example.org/a?b=1) [mail](mailto:a@example.org)\n\n[file](notes/day.md) [place](#part-two)";
    let mut rt = window(host(source), alone);
    for name in ["web", "mail", "file", "place"] {
        rt.click_by_role("link", name);
    }
    let expected = [
        LinkTarget::Address("https://example.org/a?b=1".into()),
        LinkTarget::Address("mailto:a@example.org".into()),
        LinkTarget::Relative("notes/day.md".into()),
        LinkTarget::Anchor("part-two".into()),
    ];
    let heard = &rt.state.heard;
    assert_eq!(heard.len(), 4);
    for (event, target) in heard.iter().zip(&expected) {
        assert!(matches!(event, DocumentEvent::Link(t) if t == target));
    }
    assert!(rt.take_url_requests().is_empty(), "the view opens nothing");
}

/// `DOC-021`, J3.1: another scheme, and a target with white space, a control character or one that is
/// drawn without a visible sign, is plain text.
#[test]
fn doc021_a_refused_target_is_plain_text() {
    assert_eq!(LINK_SCHEMES, ["https", "http", "mailto"]);
    let refused = [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,x",
        "vbscript:x",
        "<https://example.org/a b>",
        "<java\tscript:alert(1)>",
        "<https://example.org/\u{7}>",
        "https://example.org/\u{200b}x",
        "https://example.org/\u{202e}x",
        "https://example.org/\u{2060}x",
        "notes\u{200b}.md",
    ];
    for target in refused {
        let mut rt = window(host(&format!("before [words]({target}) after")), alone);
        assert!(shows(&rt, "words"), "{target:?} is still drawn");
        let links = support::names(&mut rt, "link");
        assert!(links.is_empty(), "{target:?} is a link: {links:?}");
        assert!(rt.state.heard.is_empty());
    }
}

/// `DOC-021`, J3.1: a target with a line break is refused, and the comparison of schemes ignores case.
#[test]
fn doc021_a_line_break_is_refused_and_case_does_not_count() {
    let mut rt = window(host("[words](java&#10;script:alert(1))"), alone);
    assert!(support::names(&mut rt, "link").is_empty());
    let mut rt = window(host("[words](HTTPS://example.org/)"), alone);
    rt.click_by_role("link", "words");
    assert_eq!(rt.state.heard.len(), 1);
}

/// `DOC-021`: the host can replace the list of schemes.
#[test]
fn doc021_the_host_chooses_the_schemes() {
    let mut s = host("[web](https://example.org/) [own](notes:42)");
    s.schemes = Some(vec!["notes".into()]);
    let mut rt = window(s, alone);
    assert_eq!(support::names(&mut rt, "link"), ["own"]);
    rt.click_by_role("link", "own");
    let heard = &rt.state.heard;
    assert!(
        matches!(heard.as_slice(), [DocumentEvent::Link(LinkTarget::Address(a))] if a == "notes:42")
    );
}

/// `DOC-022`, J3.2: without a resolver an image is a placeholder that is named by its alternative text.
#[test]
fn doc022_without_a_resolver_an_image_is_a_placeholder() {
    let mut rt = window(host("![A red barn](https://example.org/barn.png)"), alone);
    assert_eq!(rt.find_all_by_role("image", "A red barn").len(), 1);
    assert!(rt.state.heard.is_empty());
    assert!(rt.take_url_requests().is_empty());
    support::settle(&mut rt);
    assert_eq!(rt.find_all_by_role("image", "A red barn").len(), 1);
}

/// `DOC-024`, J3.3: raw HTML is text.
#[test]
fn doc024_raw_html_is_drawn_as_text() {
    let source = "<script>alert(1)</script>\n\nA <b>bold</b> word and <img src=x onerror=y>.";
    let mut rt = window(host(source), alone);
    assert!(shows(&rt, "<script>alert(1)</script>"));
    assert!(shows(&rt, "<b>bold</b>"));
    assert!(shows(&rt, "<img src=x onerror=y>"));
    assert!(support::names(&mut rt, "image").is_empty());
}

/// `DOC-025`, J3.3: a renderer draws the blocks of its document only; without one a block is code.
#[test]
fn doc025_a_renderer_serves_one_document_only() {
    struct Two(Host, Host);
    fn both(s: &Two, _: &mut Cx<Two>) -> El {
        let view = |host: &Host| {
            let mut view: DocumentView<Two> = DocumentView::new();
            if let Some(renderers) = &host.renderers {
                view = view.renderers(renderers.clone());
            }
            view.build(&host.doc, &host.kit)
        };
        page(vec![rest(view(&s.0)), rest(view(&s.1))])
    }
    let source = "```own\nthe source\n```";
    let (mut first, mut second) = (host(source), host(source));
    first.doc = DocumentState::new("first");
    second.doc = DocumentState::new("second");
    let limits = DocumentLimits::default();
    first.doc.set_source(source, &limits).unwrap();
    second.doc.set_source(source, &limits).unwrap();
    let drawing =
        |source: &str, _: &FenceContext<'_>| Some(text(format!("drawn from {}", source.trim())));
    first.renderers = Some(MarkdownRenderers::new().with_fence("own", drawing));
    let rt = window(Two(first, second), both);
    let all = drawn(&rt);
    let count = |words: &str| all.iter().filter(|t| t.contains(words)).count();
    assert_eq!(count("drawn from the source"), 1);
    assert_eq!(count("the source"), 2, "the other document shows code");
}

/// J1 and J2 at a stretch: open, go to the last heading, search, and read the current match.
#[test]
fn j1_j2_a_reader_moves_and_searches() {
    let source = format!("# A\n\n{}\n\n## B\n\n### C\n\nMüller", filler(60));
    let mut rt = window(host(&source), reader);
    rt.focus_by_role("link", "C");
    support::press(&mut rt, Key::Enter);
    let key = rt.state.doc.outline()[2].key.clone();
    assert!(in_view(&rt, &key) || shows(&rt, "Müller"));
    let field = search_field(&rt);
    rt.click_by_role("textbox", &field);
    support::type_text(&mut rt, "number 3.");
    support::settle(&mut rt);
    assert_eq!(rt.state.doc.matches(), 1);
    let next = words().document_next;
    rt.click_by_role("button", &next);
    support::settle(&mut rt);
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.text.as_deref() == Some("Filler paragraph number 3."));
    assert!(found.is_some_and(|e| e.visible[3] > 1.0));
}

#[path = "document_images.rs"]
mod images;
