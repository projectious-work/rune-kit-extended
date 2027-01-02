//! `bibliography@v1`: the text with its list of works, for pointer and keyboard.

use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyFault, BibliographyLimits, CitationStyle, CitationWords, Entry,
    EntryKind, Person,
};
use rune_kit_extended::rune::{Cx, El, Key, Runtime, clipboard, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::bibliography::{CitedState, CitedView, CitedViewEvent, FaultList};
use rune_kit_extended::view::document::{DocumentLimits, LinkTarget};
use rune_kit_extended::view::messages::BibliographyMessages;
use rune_kit_extended::view::tokens::Design;

use crate::common::{Ink, SHARP, is_control, keyed, window};
use crate::support::{click, focused, has, names, nodes, press, settle};

const SIZE: (f32, f32) = (900.0, 700.0);

struct Page {
    kit: Kit,
    cited: CitedState,
    events: Vec<CitedViewEvent>,
}

fn view(s: &Page, _: &mut Cx<Page>) -> El {
    let cited = CitedView::new(|s: &Page| &s.cited, |s: &mut Page| &mut s.cited)
        .on_event(|s, event, _| s.events.push(event))
        .build(s, &s.kit);
    col().w_full().h_full().child(cited)
}

/// Works k0, k1 and so on with the titles "Work 0", "Work 1".
fn shelf(count: usize) -> Bibliography {
    let mut all = Bibliography::new();
    for i in 0..count {
        let entry = Entry::new(format!("k{i}"), EntryKind::Book)
            .author(Person::new("Ann", format!("Name{i}")))
            .date("2001")
            .with("title", format!("Work {i}."));
        all.add(entry).unwrap();
    }
    all
}

fn set(state: &mut CitedState, text: &str, works: &Bibliography, style: &CitationStyle) {
    let (words, limits) = (CitationWords::default(), DocumentLimits::default());
    state.set_text(text, works, style, &words, &limits).unwrap();
}

fn page_in(kit: Kit, size: (f32, f32), text: &str, works: &Bibliography) -> Runtime<Page> {
    let mut cited = CitedState::new("c");
    set(&mut cited, text, works, &CitationStyle::numbers());
    let events = Vec::new();
    window(Page { kit, cited, events }, view, size)
}

fn page(text: &str, works: &Bibliography) -> Runtime<Page> {
    page_in(Kit::neutral(false), SIZE, text, works)
}

/// A text that is far longer than the window, with three citations of two works.
fn long_text() -> String {
    let fill = "Some words that fill a line of the text.\n\n".repeat(40);
    format!("First [@k0] here.\n\n{fill}Then [@k1] and again [@k0] there.\n\n{fill}End.")
}

/// Whether an element stands within the window, at least with its upper edge.
fn in_view<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    let at = keyed(rt, key).rect;
    at[1] >= 0.0 && at[1] < rt.viewport().1
}

/// Presses the citation with this address in the text.
fn press_link(rt: &mut Runtime<Page>, address: &str) {
    let (x, y) = rt.core().find_link(address).expect(address);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// `BIB-050`, BJ1: a citation leads to its work, which is marked and announced, and back to this citation.
#[test]
fn bib050_a_citation_leads_to_its_work_and_back() {
    let mut rt = page(&long_text(), &shelf(2));
    assert_eq!(rt.state.cited.chosen_key(), None);
    let _ = rt.take_announcements();
    press_link(&mut rt, "#cite-0-0");
    assert_eq!(rt.state.cited.chosen_key(), Some("k0"));
    assert!(
        in_view(&rt, "c/work/0"),
        "{:?}",
        keyed(&rt, "c/work/0").rect
    );
    assert!(focused(&rt).starts_with("c/work/0"), "{}", focused(&rt));
    let said = rt.take_announcements();
    assert!(said.iter().any(|(text, _)| !text.trim().is_empty()));

    // The work is cited at the places 0 and 2, so there are two ways back, this one first.
    assert!(rt.find("c/work/0/back/0").is_some() && rt.find("c/work/0/back/1").is_some());
    click(&mut rt, "c/work/0/back/0");
    assert!(in_view(&rt, "c/place/0"));
    assert_eq!(focused(&rt), "c/place/0");
    assert!(
        rt.state.events.is_empty(),
        "a citation is no link for the host"
    );
}

/// `BIB-050`: whoever comes from the later citation goes back to that one first.
#[test]
fn bib050_the_first_way_back_is_the_one_that_was_taken() {
    let mut rt = page("First [@k0], then [@k1] and again [@k0].", &shelf(2));
    press_link(&mut rt, "#cite-2-0");
    assert_eq!(rt.state.cited.chosen_key(), Some("k0"));
    click(&mut rt, "c/work/0/back/0");
    assert_eq!(focused(&rt), "c/place/2");
    press_link(&mut rt, "#cite-2-0");
    click(&mut rt, "c/work/0/back/1");
    assert_eq!(focused(&rt), "c/place/0");
}

/// `BIB-051`, BJ2: Tab to a citation, Enter to its work, Enter back.
#[test]
fn bib051_the_keyboard_goes_there_and_back() {
    let mut rt = page(&long_text(), &shelf(2));
    for _ in 0..10 {
        press(&mut rt, Key::Tab);
        press(&mut rt, Key::Enter);
        if rt.state.cited.chosen_key().is_some() {
            break;
        }
    }
    assert_eq!(
        rt.state.cited.chosen_key(),
        Some("k0"),
        "the first citation"
    );
    assert!(focused(&rt).starts_with("c/work/0") && in_view(&rt, "c/work/0"));
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), "c/place/0");
    assert!(in_view(&rt, "c/place/0"));
}

/// `BIB-052`: another link is told to the host.
#[test]
fn bib052_other_links_are_told_to_the_host() {
    let address = "https://example.org/page";
    let mut rt = page(&format!("See [the page]({address}) and [@k0]."), &shelf(1));
    press_link(&mut rt, address);
    let [CitedViewEvent::Link(LinkTarget::Address(told))] = &rt.state.events[..] else {
        panic!("{} events", rt.state.events.len());
    };
    assert_eq!(told, address);
    assert_eq!(rt.state.cited.chosen_key(), None);
}

fn faults() -> Vec<BibliographyFault> {
    let source =
        "@book{one, title = {X}, title = {Y}}\n@book{two, title = {T}}\n@book{two, title = {U}}";
    let read = Bibliography::read(source, &BibliographyLimits::default()).unwrap();
    assert_eq!(read.faults.len(), 2);
    read.faults
}

fn fault_page(s: &(Kit, Vec<BibliographyFault>), _: &mut Cx<(Kit, Vec<BibliographyFault>)>) -> El {
    let list = FaultList::new(&s.1).build(&s.0).expect("a list");
    col().w_full().h_full().child(list)
}

/// `BIB-053`, BJ4: a missing work is named above the list.
#[test]
fn bib053_missing_works_stand_above_the_list() {
    let mut rt = page("See [@k0; @nix].", &shelf(1));
    let (missing, work) = (keyed(&rt, "c/missing").rect, keyed(&rt, "c/work/0").rect);
    assert!(missing[1] + missing[3] <= work[1]);
    let says = |n: &serde_json::Value| n["name"].as_str().is_some_and(|t| t.contains("nix"));
    assert!(nodes(&mut rt).iter().any(says));
    let rt = page("See [@k0].", &shelf(1));
    assert!(rt.find("c/missing").is_none());
}

/// `BIB-053`, BJ4: the mistakes of a file stand in words with their lines.
#[test]
fn bib053_mistakes_stand_in_words_with_their_line() {
    let kit = Kit::neutral(false);
    assert!(FaultList::new(&[]).build(&kit).is_none());
    let faults = faults();
    let words: Vec<String> = faults.iter().map(|f| FaultList::words(f, &kit)).collect();
    for (fault, words) in faults.iter().zip(&words) {
        assert!(words.contains(&fault.line.to_string()), "{words}");
        assert!(
            words.contains(fault.key.as_deref().expect("a key")),
            "{words}"
        );
    }
    assert_ne!(words[0], words[1]);
    let german = kit.clone().with_ext(BibliographyMessages::german());
    assert_ne!(FaultList::words(&faults[0], &german), words[0]);
    let rt = window((kit, faults), fault_page, SIZE);
    let all: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    for words in words {
        assert!(all.iter().any(|t| t.contains(&words)), "{words}: {all:?}");
    }
}

/// `BIB-054`, BJ5: the list as text and the cited works as `BibTeX`.
#[test]
fn bib054_the_list_and_the_works_are_copied() {
    let mut rt = page("See [@k1].", &shelf(2));
    let memory = clipboard::memory();
    rt.use_clipboard(&memory);
    let copied = BibliographyMessages::default().copied;
    let list = rt.state.cited.cited().list();
    let bibtex = rt.state.cited.bibtex().to_owned();
    assert!(bibtex.contains("k1") && !bibtex.contains("k0"), "{bibtex}");
    for (key, expected) in [("c/copy", list), ("c/copy-bibtex", bibtex)] {
        let _ = rt.take_announcements();
        click(&mut rt, key);
        let content = memory.content().expect("something is copied");
        assert_eq!(content.text(), expected.as_str(), "{key}");
        let said = rt.take_announcements();
        assert!(
            said.iter().any(|(text, _)| text.contains(&copied)),
            "{said:?}"
        );
    }
}

/// `BIB-055`, BJ3: the marked work stays marked as long as it is cited.
#[test]
fn bib055_the_mark_stays_while_the_work_is_cited() {
    let works = shelf(3);
    let mut rt = page("See [@k0] and [@k1].", &works);
    press_link(&mut rt, "#cite-1-0");
    assert_eq!(rt.state.cited.chosen_key(), Some("k1"));
    for (text, style) in [
        ("See [@k0] and [@k1].", CitationStyle::author_year()),
        ("See [@k1], [@k2] and [@k0].", CitationStyle::numbers()),
    ] {
        rt.update(|s, _| set(&mut s.cited, text, &works, &style));
        settle(&mut rt);
        assert_eq!(rt.state.cited.chosen_key(), Some("k1"), "{text}");
    }
    rt.update(|s, _| {
        set(
            &mut s.cited,
            "Only [@k0].",
            &works,
            &CitationStyle::numbers(),
        )
    });
    settle(&mut rt);
    assert_eq!(rt.state.cited.chosen_key(), None);
}

fn built(rt: &Runtime<Page>) -> usize {
    (0..450)
        .filter(|n| rt.find(&format!("c/work/{n}")).is_some())
        .count()
}

/// `BIB-056`, BJ6: of 450 works at most 200 are built, until the user asks or a citation leads further.
#[test]
fn bib056_a_long_list_comes_in_parts() {
    // All stand in the list; the last one is also cited in the first line.
    let text = r"Start [@k449]. \nocite{*}";
    let works = shelf(450);
    let mut rt = page(text, &works);
    assert_eq!(rt.state.cited.cited().references().len(), 450);
    assert!(built(&rt) > 0 && built(&rt) <= 200, "{}", built(&rt));
    assert!(rt.find("c/more").is_some());
    click(&mut rt, "c/more");
    assert!(
        rt.find("c/work/200").is_some(),
        "more works after the press"
    );

    let text = format!(
        "{} {}",
        "Last [@k449].",
        (0..449).map(|i| format!("[@k{i}]")).collect::<String>()
    );
    // In the order of names, Name99 is the last of all: the citation leads beyond the first 200.
    let mut rt = page(&text, &works);
    let mut style = CitationStyle::numbers();
    style.order = rune_kit_extended::model::bibliography::ReferenceOrder::Name;
    rt.update(|s, _| set(&mut s.cited, &text, &works, &style));
    settle(&mut rt);
    let all = rt.state.cited.cited().references();
    let at = all.iter().position(|r| r.key == "k449").unwrap();
    assert!(at >= 200, "Name449 is at {at}");
    assert!(rt.find(&format!("c/work/{at}")).is_none());
    press_link(&mut rt, "#cite-0-0");
    assert_eq!(rt.state.cited.chosen_key(), Some("k449"));
    assert!(in_view(&rt, &format!("c/work/{at}")));
}

/// `BIB-050`: the host can lead to a work too, and is told when it is not there.
#[test]
fn bib050_the_host_shows_a_work() {
    let mut rt = page(&long_text(), &shelf(2));
    let mut found = (false, true);
    rt.update(|s, tx| found = (s.cited.show("k1", tx), s.cited.show("nix", tx)));
    settle(&mut rt);
    assert_eq!(found, (true, false));
    assert_eq!(rt.state.cited.chosen_key(), Some("k1"));
    assert!(in_view(&rt, "c/work/1"));
}

/// `BIB-057`: sizes for touch, 360 points, and room between controls.
#[test]
fn bib057_controls_fit_a_phone() {
    let kit = Design::look(Kit::neutral(false)).with_touch_controls(true);
    let space = kit.ext::<Design>().space.related;
    let size = (360.0, 2000.0);
    let mut rt = page_in(
        kit,
        size,
        "See [@k0], [@k1] and again [@k0; @nix].",
        &shelf(2),
    );
    press_link(&mut rt, "#cite-0-0");
    let all = rt.elements();
    for e in &all {
        assert!(
            e.rect[0] >= 0.0 && e.rect[0] + e.rect[2] <= 360.5,
            "{:?} {:?}",
            e.key,
            e.rect
        );
    }
    let buttons: Vec<_> = all
        .iter()
        .filter(|e| is_control(e) && e.role == "button")
        // A citation is a word of its sentence.
        .filter(|e| !e.key.as_deref().is_some_and(|k| k.contains("/place/")))
        .collect();
    assert!(buttons.len() >= 4, "two to copy and two ways back");
    for (i, a) in buttons.iter().enumerate() {
        assert!(
            a.rect[2] >= 43.99 && a.rect[3] >= 43.99,
            "{:?} {:?}",
            a.key,
            a.rect
        );
        for b in &buttons[i + 1..] {
            let gap = |n: usize| {
                let (one, two) = (a.rect, b.rect);
                (two[n] - one[n] - one[n + 2]).max(one[n] - two[n] - two[n + 2])
            };
            assert!(
                gap(0).max(gap(1)) >= space - 0.01,
                "{:?} {:?}",
                a.key,
                b.key
            );
        }
    }
}

/// `BIB-057`: the texts come from `BibliographyMessages`.
#[test]
fn bib057_texts_come_from_the_messages() {
    let german = BibliographyMessages::german();
    let kit = Kit::neutral(false).with_ext(german.clone());
    let mut rt = page_in(kit, SIZE, "See [@k0].", &shelf(1));
    for text in [&german.copy, &german.copy_bibtex, &german.title] {
        let shown = rt.elements().iter().any(|e| e.text.as_ref() == Some(text));
        assert!(shown || has(&mut rt, text), "{text}");
    }
    assert_ne!(german.title, BibliographyMessages::default().title);
}

/// `BIB-041`: what was shown stays when a new text is refused.
#[test]
fn bib041_a_refused_text_changes_nothing() {
    let works = shelf(1);
    let mut state = CitedState::new("c");
    set(&mut state, "See [@k0].", &works, &CitationStyle::numbers());
    let before = state.cited().markdown().to_owned();
    let text = "[@k0] ".repeat(50_001);
    let (style, words) = (CitationStyle::numbers(), CitationWords::default());
    let limits = DocumentLimits::default();
    assert!(
        state
            .set_text(&text, &works, &style, &words, &limits)
            .is_err()
    );
    assert_eq!(state.cited().markdown(), before);
}

/// `BIB-023`: the signs of Markdown in a title show as they are, without heading, picture or link.
#[test]
fn bib023_the_list_shows_a_title_as_text() {
    let title = "# Head ![a](http://e.org/x.png) [go](http://evil.org)";
    let mut works = Bibliography::new();
    works
        .add(Entry::new("a", EntryKind::Book).with("title", title))
        .unwrap();
    let mut rt = page("See [@a].", &works);
    let texts = rt.elements().into_iter().filter_map(|e| e.text);
    assert!(texts.into_iter().any(|t| t.contains(title)));
    assert!(rt.core().find_link("http://evil.org").is_none());
    for role in ["image", "img"] {
        assert!(names(&mut rt, role).is_empty());
    }
    assert!(
        names(&mut rt, "heading")
            .iter()
            .all(|n| !n.contains("Head "))
    );
}

/// The picture of one element.
fn look(rt: &mut Runtime<Page>, key: &str) -> Vec<[u8; 3]> {
    rt.pointer_move(1.0, 699.0);
    settle(rt);
    let [left, top, width, height] = keyed(rt, key).rect.map(|v| (v * SHARP).round() as usize);
    let ink = Ink::of(rt);
    let all = (top..top + height).flat_map(|y| (left..left + width).map(move |x| (x, y)));
    let all = all.filter(|(x, y)| *x < ink.width && *y < ink.height);
    all.map(|(x, y)| ink.at(x, y)).collect()
}

/// `BIB-050`, BJ1: the work that was led to looks different, and so does the citation after the way back.
#[test]
fn bib050_the_marks_can_be_seen() {
    let mut rt = page("First [@k0], then [@k1].", &shelf(2));
    let work = look(&mut rt, "c/work/0");
    press_link(&mut rt, "#cite-0-0");
    // The mark is more than the ring of the focus.
    for _ in 0..12 {
        if focused(&rt).starts_with("c/work/0") {
            press(&mut rt, Key::Tab);
        }
    }
    assert!(!focused(&rt).starts_with("c/work/0"), "{}", focused(&rt));
    assert!(look(&mut rt, "c/work/0") != work, "the work has no mark");

    let mut rt = page("First [@k0], then [@k1].", &shelf(2));
    let all = Ink::of(&mut rt);
    press_link(&mut rt, "#cite-0-0");
    click(&mut rt, "c/work/0/back/0");
    rt.pointer_move(1.0, 699.0);
    settle(&mut rt);
    let [left, top, width, height] = keyed(&rt, "c/place/0").rect;
    let now = Ink::of(&mut rt);
    let changed = now.edges(|x, y| {
        let (px, py) = (x as f32 / SHARP, y as f32 / SHARP);
        let near = px >= left - 4.0
            && px <= left + width + 4.0
            && py >= top - 4.0
            && py <= top + height + 4.0;
        near && now.at(x, y) != all.at(x, y)
    });
    assert!(changed.is_some(), "the citation has no mark");
}
