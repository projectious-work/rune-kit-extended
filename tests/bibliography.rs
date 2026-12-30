//! A document with citations and its list of works (`bibliography@v1`), without a window.

#![allow(clippy::unwrap_used)]
#![cfg(feature = "bibliography")]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::bibliography::{
    Bibliography, BibliographyLimits, BibliographyReading, CitationStyle, CitationWords, Cited,
    Entry, EntryKind,
};
use rune_kit_extended::rune::{self, Cx, El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::bibliography::{CitedState, CitedView, CitedViewEvent, FaultList};
use rune_kit_extended::view::document::{DocumentLimits, LinkTarget};
use rune_kit_extended::view::messages::german;
use viewer::{click, focused, has, names, nodes, press, rect, run, settle, tab_to};

struct App {
    kit: Kit,
    size: (f32, f32),
    state: CitedState,
    reading: BibliographyReading,
    opened: Vec<LinkTarget>,
}

impl viewer::Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }
    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

const FILE: &str = r#"
@book{knuth84, author = {Donald E. Knuth}, title = {The {\TeX}book}, year = 1984}
@article{lamport78, author = {Leslie Lamport}, title = {Time, Clocks, and the Ordering of Events},
  journal = {Communications of the ACM}, volume = 21, year = 1978, doi = {10.1145/359545.359563}}
"#;

fn text() -> String {
    let filler = "A line that says nothing about anybody.\n\n".repeat(40);
    format!(
        "# Order\n\nClocks [@lamport78] and [a page](https://a.example).\n\n{filler}Books [@knuth84; @lamport78, p. 3].\n"
    )
}

fn app(source: &str, style: &CitationStyle) -> App {
    let reading = Bibliography::read(FILE, &BibliographyLimits::default()).unwrap();
    let mut state = CitedState::new("c");
    let (words, limits) = (CitationWords::default(), DocumentLimits::default());
    state
        .set_text(source, &reading.bibliography, style, &words, &limits)
        .unwrap();
    App {
        kit: Kit::neutral(false),
        size: (720.0, 480.0),
        state,
        reading,
        opened: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = CitedView::new(|a: &App| &a.state, |a: &mut App| &mut a.state).on_event(
        |a: &mut App, event, _| {
            if let CitedViewEvent::Link(target) = event {
                a.opened.push(target);
            }
        },
    );
    let faults = FaultList::new(&app.reading.faults).build(&app.kit);
    let content = rune::col()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .children(faults)
        .child(view.build(app, &app.kit));
    viewer::page(&app.kit, app.size, content, Vec::new())
}

fn is_seen(rt: &Runtime<App>, key: &str) -> bool {
    let [_, top, _, height] = rect(rt, key);
    top >= 0.0 && top + height <= rt.state.size.1
}

fn follow(rt: &mut Runtime<App>, target: &str) {
    assert!(rt.find(target).is_some(), "{target}");
    rt.click(target);
    settle(rt);
}

#[test]
fn bv1_a_citation_leads_to_its_work_and_back() {
    let mut rt = run(app(&text(), &CitationStyle::numbers()), view);
    assert!(!is_seen(&rt, "c/work/0"));
    follow(&mut rt, "#cite-0-0");
    assert_eq!(rt.state.state.chosen_key(), Some("lamport78"));
    assert!(is_seen(&rt, "c/work/0"));
    assert!(has(&mut rt, "Back to the text"));
    // The other citation of the same work has its number.
    assert!(has(&mut rt, "Go to citation 2 of 2"));
    click(&mut rt, "c/work/0/back/0");
    assert!(
        is_seen(&rt, "c/place/0"),
        "the citation is marked and in view"
    );
    assert!(!has(&mut rt, "Back to the text"));
    follow(&mut rt, "#cite-0-0");
    click(&mut rt, "c/work/0/back/1");
    assert!(is_seen(&rt, "c/place/1"));
    assert!(
        rt.state.opened.is_empty(),
        "a citation is no link for the host"
    );
}

#[test]
fn bv2_the_keyboard_is_enough() {
    let mut rt = run(app(&text(), &CitationStyle::numbers()), view);
    tab_to(&mut rt, "1");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&mut rt), "Back to the text");
    press(&mut rt, Key::Enter);
    assert!(is_seen(&rt, "c/place/0"));
    // From the document Tab goes on into the text.
    tab_to(&mut rt, "1");
}

#[test]
fn bv3_the_host_opens_addresses() {
    let mut rt = run(app(&text(), &CitationStyle::numbers()), view);
    follow(&mut rt, "https://a.example");
    follow(&mut rt, "#cite-0-0");
    follow(&mut rt, "https://doi.org/10.1145/359545.359563");
    let address = |a: &str| LinkTarget::Address(a.into());
    assert_eq!(
        rt.state.opened,
        [
            address("https://a.example"),
            address("https://doi.org/10.1145/359545.359563")
        ]
    );
}

#[test]
fn bv4_missing_works_and_mistakes_are_told() {
    let mut app = app("[@nobody] says [@knuth84].", &CitationStyle::numbers());
    let file = "@book{a, title = {A\n@book{b, title = {B}}";
    app.reading = Bibliography::read(file, &BibliographyLimits::default()).unwrap();
    let mut rt = run(app, view);
    assert!(has(&mut rt, "Not in the bibliography: nobody"));
    assert!(has(&mut rt, "Mistakes in the file: 1"));
    let line = "Line 1, a: A brace or quotation mark does not end, or a value is too long; the entry is left out.";
    assert!(has(&mut rt, line));
}

#[test]
fn bv5_the_works_can_be_copied() {
    let mut rt = run(app(&text(), &CitationStyle::author_year()), view);
    tab_to(&mut rt, "Copy list");
    press(&mut rt, Key::Enter);
    let copied = rt.take_copy_request().unwrap().content().text().to_owned();
    assert!(
        copied.starts_with("Knuth, Donald E. (1984). The TeXbook."),
        "{copied}"
    );
    tab_to(&mut rt, "Copy BibTeX");
    press(&mut rt, Key::Enter);
    let copied = rt.take_copy_request().unwrap().content().text().to_owned();
    assert!(copied.contains("@book{knuth84,"), "{copied}");
}

#[test]
fn bv6_a_change_keeps_the_chosen_work() {
    let mut rt = run(app(&text(), &CitationStyle::numbers()), view);
    follow(&mut rt, "#cite-0-0");
    let (words, limits) = (CitationWords::default(), DocumentLimits::default());
    let works = rt.state.reading.bibliography.clone();
    let style = CitationStyle::author_year();
    let state = &mut rt.state.state;
    state
        .set_text(&text(), &works, &style, &words, &limits)
        .unwrap();
    assert_eq!(state.chosen_key(), Some("lamport78"));
    let small = DocumentLimits {
        document_bytes: 10,
        ..limits
    };
    assert!(
        state
            .set_text(&text(), &works, &style, &words, &small)
            .is_err()
    );
    assert_eq!(state.cited().references().len(), 2, "nothing changed");
    settle(&mut rt);
    assert!(has(&mut rt, "Lamport 1978"));
}

#[test]
fn bv7_a_long_list_is_built_in_parts() {
    let file: String = (0..450)
        .map(|at| format!("@book{{k{at}, title = {{Title {at}}}}}\n"))
        .collect();
    let works = Bibliography::read(&file, &BibliographyLimits::default()).unwrap();
    let filled = || {
        let mut app = app("", &CitationStyle::numbers());
        let (words, limits) = (CitationWords::default(), DocumentLimits::default());
        let source = r"[@k449] \nocite{*}";
        app.state
            .set_text(
                source,
                &works.bibliography,
                &CitationStyle::author_year(),
                &words,
                &limits,
            )
            .unwrap();
        app
    };
    let mut rt = run(filled(), view);
    let count = |rt: &Runtime<App>| {
        let all = rt.elements().into_iter();
        all.filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("c/work/") && k.matches('/').count() == 2)
        })
        .count()
    };
    assert_eq!(count(&rt), 200);
    tab_to(&mut rt, "Show more (250)");
    press(&mut rt, Key::Enter);
    assert_eq!(count(&rt), 400);
    // A citation of a work further down builds the list up to it.
    let mut rt = run(filled(), view);
    let at = rt
        .state
        .state
        .cited()
        .references()
        .iter()
        .position(|r| r.key == "k449");
    follow(&mut rt, &format!("#cite-0-{}", at.unwrap()));
    assert!(is_seen(&rt, &format!("c/work/{}", at.unwrap())));
}

#[test]
fn bv8_it_speaks_german_and_fits_a_phone() {
    let mut app = app(&text(), &CitationStyle::numbers());
    app.kit = german(Kit::neutral(false));
    let mut rt = run(app, view);
    assert!(has(&mut rt, "Literatur"));
    assert!(names(&mut rt, "button").contains(&"Zum Zitat 1 von 2".to_owned()));
    viewer::no_control_is_too_close(&mut rt);
}

/// The buttons are as large as a finger; a citation is a word of its sentence, which WCAG 2.5.8 leaves
/// out.
#[test]
fn bv9_the_buttons_are_large_enough_for_a_finger() {
    let mut app = app(&text(), &CitationStyle::numbers());
    app.kit = app.kit.with_touch_controls(true);
    app.size = (360.0, 720.0);
    let mut rt = run(app, view);
    let buttons = nodes(&mut rt).into_iter().filter(|n| n["role"] == "button");
    for node in buttons {
        let side = |at: usize| node["bounds"][at].as_f64().unwrap();
        assert!(side(2) > 43.9 && side(3) > 43.9, "{node}");
    }
    assert_eq!(viewer::past_the_edge(&rt, 360.0), Vec::<String>::new());
}

/// Brackets of a label and round years are no formulas, which start with a backslash and a bracket.
#[test]
fn bv10_the_signs_of_a_label_show_as_they_are() {
    let styles = [
        (CitationStyle::numbers(), "[1, p. 3]"),
        (CitationStyle::author_year(), "(Knuth 1984, p. 3)"),
    ];
    for (style, shown) in styles {
        let rt = run(app("Text [@knuth84, p. 3] and [@gone].", &style), view);
        let all = rt.accessibility_json().to_string();
        assert!(all.contains(shown), "{shown}");
        for wrong in ["\\\\(", "\\\\[", "**", "&#"] {
            assert!(!all.contains(wrong), "{wrong}");
        }
    }
}

/// `BIB-023`: what an entry holds is text, whatever its signs mean to Markdown. An address in it leads to
/// what it shows.
#[test]
fn bv11_a_title_cannot_change_the_document() {
    let title =
        "# A [b](https://c.example) ![d](e) <f> `g` *h* _i_ $j$ | ~~k~~ &amp; https://l.example";
    let mut works = Bibliography::new();
    let entry = Entry::new("a", EntryKind::Book).with("title", title);
    works.add(entry).unwrap();
    let mut state = CitedState::new("c");
    let (words, limits) = (CitationWords::default(), DocumentLimits::default());
    state
        .set_text("[@a]", &works, &CitationStyle::numbers(), &words, &limits)
        .unwrap();
    let mut own = app("", &CitationStyle::numbers());
    own.state = state;
    let mut rt = run(own, view);
    assert_eq!(names(&mut rt, "link"), ["1", "https://l.example"]);
    assert_eq!(names(&mut rt, "heading"), ["References"]);
    let all = rt.accessibility_json().to_string();
    assert!(all.contains(title), "{all}");
}

/// Any input ends quickly; the limit is far above what a debug build needs.
fn quick(name: &str, run: impl FnOnce()) {
    #[allow(
        clippy::disallowed_methods,
        reason = "the rule protects the library; a test may measure its time"
    )]
    let start = std::time::Instant::now();
    run();
    let took = start.elapsed();
    assert!(took.as_secs() < 20, "{name}: {took:?}");
}

#[test]
fn bib040_files_of_strangers_end() {
    let limits = BibliographyLimits {
        bibliography_bytes: 1_000_000,
        ..BibliographyLimits::default()
    };
    let fill = |part: &str| part.repeat(990_000 / part.len());
    let mut doubled = String::from("@string{a0 = {xxxxxxxxxxxxxxxx}}");
    for at in 1..60 {
        let last = at - 1;
        doubled.push_str(&format!("@string{{a{at} = a{last} # a{last}}}\n"));
    }
    doubled.push_str(&"@misc{k, title = a10 # a10}\n".repeat(900));
    for (name, file) in [
        ("signs", fill("@")),
        ("open", fill("@a{b,c={")),
        ("comments", fill("@comment{")),
        ("lines", fill("@a{b,c={\n")),
        ("braces", format!("@a{{b,c={}", fill("{"))),
        ("joined", format!("@a{{b,c={}", fill("#"))),
        (
            "names",
            format!("@a{{b,author={{{}}}}}", "a and ".repeat(10_000)),
        ),
        ("commas", format!("@a{{b{}", fill(","))),
        (
            "accents",
            format!("@a{{b,title={{{}}}}}", "\\\"{".repeat(10_000)),
        ),
        (
            "dollars",
            format!("@a{{b,title={{{}}}}}", "$".repeat(60_000)),
        ),
        ("ä", fill("@ä{ö=ü,")),
        ("doubled", doubled),
    ] {
        quick(name, || {
            let read = Bibliography::read(&file, &limits);
            assert!(read.is_ok_and(|read| read.faults.len() <= 1_001));
        });
    }
    let file = "@misc{a}".repeat(200_000);
    assert!(Bibliography::read(&file, &limits).is_err(), "bytes");
    let many: String = (0..30_000).map(|at| format!("@misc{{k{at}}}\n")).collect();
    let refused = Bibliography::read(&many, &limits).unwrap_err();
    assert!(refused.to_string().contains("entries"));
}

#[test]
fn bib041_texts_of_strangers_end() {
    let works = Bibliography::read(FILE, &BibliographyLimits::default())
        .unwrap()
        .bibliography;
    let words = CitationWords::default();
    for part in [
        "[",
        "]",
        "@",
        "`",
        "``a`",
        "[@a",
        "[@a;",
        "\\cite[",
        "\\cite{",
        "@{",
        "\\",
        "    @a\n\n",
        "```\n",
        "- ",
        "@knuth84 [",
        "a`b``c```d````e`````",
        "[@knuth84\n",
    ] {
        let text = part.repeat(1_000_000 / part.len());
        quick(part, || {
            let _ = Cited::read(&text, &works, &CitationStyle::numbers(), &words);
        });
    }
    let text = "[@knuth84]".repeat(60_000);
    let refused = Cited::read(&text, &works, &CitationStyle::numbers(), &words);
    assert!(refused.unwrap_err().to_string().contains("citations"));
}

/// The German words have the same places to fill in as the English ones, and reach labels and list.
#[test]
fn bv12_labels_and_list_speak_german() {
    let works = Bibliography::read(FILE, &BibliographyLimits::default()).unwrap();
    let german = CitationWords::german();
    let count = |words: &CitationWords| format!("{words:?}").matches('{').count();
    assert_eq!(count(&german), count(&CitationWords::default()));
    let style = CitationStyle::numbers();
    let found = Cited::read("[@lamport78, p. 3]", &works.bibliography, &style, &german).unwrap();
    assert!(found.markdown().contains(", S. 3"), "{}", found.markdown());
    assert!(
        found
            .list()
            .contains("„Time, Clocks, and the Ordering of Events“")
    );
}
