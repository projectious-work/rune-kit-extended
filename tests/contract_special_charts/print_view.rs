//! `print-view@v1`

use std::collections::BTreeSet;

use rune_kit_extended::model::base::{Applied, ModelError};
use rune_kit_extended::model::export::{
    PageSetup, Paper, PdfWriter, Picture, Sheet, SheetCell, SheetColumn,
};
use rune_kit_extended::model::plan::{Dependency, Plan, Task};
use rune_kit_extended::model::time::{Date, WorkCalendar, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::PrintMessages;
use rune_kit_extended::view::print::{
    PrintDocument, PrintEvent, PrintPart, PrintPlan, PrintState, PrintView,
};

use crate::archive::pdf;
use crate::harness::{close, heard, id, said, says};
use crate::support::{click, press, rect, settle, tab_to};

struct App {
    state: PrintState,
    events: Vec<PrintEvent>,
    kit: Kit,
    paper_kit: Option<Kit>,
}

type Rt = Runtime<App>;

const PAPERS: [Paper; 3] = [Paper::A4, Paper::Letter, Paper::A5];
const SIZE: (f32, f32) = (900.0, 1100.0);

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut view = PrintView::new(|a: &App| &a.state, |a: &mut App| &mut a.state)
        .papers(&PAPERS)
        .on_event(|a: &mut App, event, _| a.events.push(event));
    if let Some(kit) = &app.paper_kit {
        view = view.paper_kit(kit.clone());
    }
    let view = view.build(app, &app.kit, &mut layer);
    let page = col().w_full().h_full().child(view);
    layer.into_iter().fold(page, |page, part| page.child(part))
}

fn open_in(size: (f32, f32), document: PrintDocument) -> Rt {
    let mut state = PrintState::new("view", document).unwrap();
    // Small pictures are enough for the tests.
    state.set_dots_per_inch(36.0);
    let app = App {
        state,
        events: Vec::new(),
        kit: Kit::neutral(false),
        paper_kit: None,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn open(document: PrintDocument) -> Rt {
    open_in(SIZE, document)
}

/// Three pages with a word each.
fn three() -> PrintDocument {
    PrintDocument::new("Report")
        .text("First")
        .part(PrintPart::PageBreak)
        .text("Second")
        .part(PrintPart::PageBreak)
        .text("Third")
}

fn pages(rt: &Rt) -> usize {
    rt.state.state.pages().expect("the document is laid out")
}

/// The words of every page.
fn all_pages(rt: &mut Rt) -> Vec<Vec<String>> {
    let first = rt.state.state.page();
    (0..pages(rt))
        .map(|at| {
            rt.state.state.show(first + at);
            settle(rt);
            said(rt)
        })
        .collect()
}

fn wait(rt: &mut Rt) {
    for _ in 0..40 {
        settle(rt);
        if rt.state.state.printing().is_none() {
            break;
        }
    }
    settle(rt);
}

fn table(columns: usize, rows: usize, width: f32) -> Sheet {
    Sheet {
        name: "T".into(),
        columns: (0..columns)
            .map(|at| SheetColumn {
                title: format!("Title{at}."),
                width,
            })
            .collect(),
        rows: (0..rows)
            .map(|row| {
                (0..columns)
                    .map(|at| SheetCell::Text(format!("r{row}c{at}.")))
                    .collect()
            })
            .collect(),
    }
}

fn day(month: i8, day: i8) -> Date {
    Date::new(2026, month, day).unwrap()
}

/// The pictures of all pages, as they are printed, with two dots for each point.
fn printed(document: PrintDocument) -> Vec<Picture> {
    let mut rt = open(document);
    rt.state.state.set_dots_per_inch(144.0);
    settle(&mut rt);
    click(&mut rt, "view/print");
    wait(&mut rt);
    let pages = rt.state.events.into_iter().filter_map(|e| match e {
        PrintEvent::Page { picture, .. } => Some(picture),
        _ => None,
    });
    let pages: Vec<_> = pages.collect();
    assert!(!pages.is_empty(), "nothing is printed");
    pages
}

/// The places of a page that are not blank, in points, without the lines at its foot.
fn ink(page: &Picture) -> Vec<(f64, f64)> {
    let width = page.width() as usize;
    let pixels = page.pixels().as_chunks::<4>().0;
    let ground = pixels[0];
    let body = pixels.len() / 10 * 8;
    (0..body)
        .filter(|at| (0..3).any(|part| pixels[*at][part].abs_diff(ground[part]) > 12))
        .map(|at| ((at % width) as f64 / 2.0, (at / width) as f64 / 2.0))
        .collect()
}

/// The ends of these values.
fn ends(all: impl Iterator<Item = f64>) -> [f64; 2] {
    let ends = all.fold([f64::MAX, f64::MIN], |[low, high], v| {
        [low.min(v), high.max(v)]
    });
    assert!(ends[0] <= ends[1], "the page is blank");
    ends
}

/// `PRT-030`: a formula of its own stands in the middle, and a wide one is made smaller: it is one
/// line within the margins. As a text its 160 signs would need more than one line.
#[test]
fn prt030_a_formula_of_its_own_is_centered_and_fits() {
    let margin = f64::from(PageSetup::default().margin) / 25.4 * 72.0;
    let (left, right) = (margin, 595.3 - margin);
    for (formula, wide) in [("a+b".to_owned(), false), (vec!["a"; 80].join("+"), true)] {
        let pages = printed(PrintDocument::new("R").formula(formula));
        assert_eq!(pages.len(), 1);
        let ink = ink(&pages[0]);
        let [from, to] = ends(ink.iter().map(|at| at.0));
        let [top, bottom] = ends(ink.iter().map(|at| at.1));
        close(f64::midpoint(from, to), f64::midpoint(left, right), 4.0);
        assert!(from >= left - 1.0 && to <= right + 1.0, "{from} to {to}");
        assert!(bottom - top < 20.0, "{} points high", bottom - top);
        if wide {
            assert!(to - from > (right - left) * 0.6, "no smaller than needed");
            assert!(bottom - top < 9.0, "the letters became smaller");
        }
    }
}

/// `PRT-002`: another document ends the print: no page follows.
#[test]
fn prt002_another_document_ends_the_print() {
    let mut rt = open(three());
    click_once(&mut rt, "view/print");
    assert!(rt.state.state.printing().is_some());
    rt.state
        .state
        .set_document(PrintDocument::new("Other"))
        .unwrap();
    assert!(rt.state.state.printing().is_none());
    rt.state.events.clear();
    wait(&mut rt);
    let printed = |e: &PrintEvent| matches!(e, PrintEvent::Page { .. } | PrintEvent::Finished);
    assert!(
        !rt.state.events.iter().any(printed),
        "{:?}",
        rt.state.events
    );
}

/// One frame after a press: a print goes on for more frames.
fn click_once(rt: &mut Rt, key: &str) {
    rt.click(key);
    rt.invalidate();
    rt.frame(1.0 / 60.0);
}

/// `PRT-010`, PJ1.1: the title and the number of the page at the foot of each page.
#[test]
fn prt010_each_page_has_the_title_and_its_number() {
    let mut rt = open(three());
    assert_eq!(pages(&rt), 3);
    for (at, words) in all_pages(&mut rt).iter().enumerate() {
        assert!(
            words
                .iter()
                .any(|t| t.contains(&format!("Page {} of 3", at + 1))),
            "{words:?}"
        );
        assert!(
            says(words, "Report") && says(words, ["First", "Second", "Third"][at]),
            "{words:?}"
        );
    }
}

/// `PRT-011`: in a dark window too, unless the host gives another look.
#[test]
fn prt011_pages_are_light_unless_the_host_says_so() {
    for (paper_kit, light) in [(None, true), (Some(Kit::neutral(true)), false)] {
        let mut rt = open(PrintDocument::new("R").text("a"));
        rt.state.kit = Kit::neutral(true);
        rt.state.paper_kit = paper_kit;
        settle(&mut rt);
        click(&mut rt, "view/print");
        wait(&mut rt);
        let page = rt.state.events.iter().find_map(|e| match e {
            PrintEvent::Page { picture, .. } => Some(picture.clone()),
            _ => None,
        });
        let middle = page.expect("a page");
        let at = (middle.height() / 2 * middle.width() + middle.width() / 2) as usize;
        let [r, g, b, _] = middle.pixels().as_chunks::<4>().0[at];
        assert_eq!(r.min(g).min(b) > 200, light, "{r} {g} {b}");
    }
}

/// `PRT-020`: a heading does not stay alone at the end of a page.
#[test]
fn prt020_a_heading_stands_with_what_follows() {
    for lines in 30..60 {
        let mut document = PrintDocument::new("R");
        for _ in 0..lines {
            document = document.text("Line");
        }
        let mut rt = open(document.heading(2, "The heading").text("What follows"));
        if pages(&rt) < 2 {
            continue;
        }
        for words in all_pages(&mut rt) {
            assert_eq!(
                says(&words, "The heading"),
                says(&words, "What follows"),
                "{lines} lines"
            );
        }
        return;
    }
    panic!("60 lines fit on one page");
}

/// `PRT-021`, PJ3.1: 80 rows in order, with the titles on every page.
#[test]
fn prt021_every_row_is_printed_under_the_titles() {
    let mut rt = open(PrintDocument::new("R").part(PrintPart::Table(table(3, 80, 10.0))));
    let all = all_pages(&mut rt);
    assert!(all.len() > 1);
    assert!(
        all.iter()
            .all(|words| says(words, "Title0.") && says(words, "Title2."))
    );
    let found: Vec<usize> = all
        .iter()
        .flatten()
        .filter_map(|text| text.strip_prefix('r')?.strip_suffix("c0.")?.parse().ok())
        .collect();
    let mut once = found.clone();
    once.dedup();
    assert_eq!(once, (0..80).collect::<Vec<_>>());
}

/// `PRT-022`, PJ3.1: twelve wide columns go on beside the first one.
#[test]
fn prt022_wide_columns_follow_beside_the_first_one() {
    let mut rt = open(PrintDocument::new("R").part(PrintPart::Table(table(12, 3, 30.0))));
    let all = all_pages(&mut rt);
    for column in 0..12 {
        for row in 0..3 {
            let words = format!("r{row}c{column}.");
            assert!(
                all.iter().any(|page| page.contains(&words)),
                "{words} is missing"
            );
        }
    }
    // The first column is there once more for each further part.
    let parts = all.iter().flatten().filter(|text| *text == "r0c0.").count();
    let whole = all.iter().flatten().filter(|text| *text == "r0c5.").count();
    assert!(
        parts > whole,
        "the first column: {parts} times, another one: {whole} times"
    );

    // Columns that fit do not repeat anything.
    let mut rt = open(PrintDocument::new("R").part(PrintPart::Table(table(3, 3, 10.0))));
    let all = all_pages(&mut rt);
    assert_eq!(all.len(), 1);
}

fn two_months() -> Plan {
    let tasks = vec![
        Task::days(id("a"), "Design", day(3, 2), day(3, 21)).progress(0.5),
        Task::days(id("b"), "Build", day(3, 23), day(4, 25)),
        Task::milestone(id("c"), "Release", day(4, 30)),
    ];
    Plan::new(tasks, vec![Dependency::new(id("l"), id("a"), id("b"))]).unwrap()
}

/// `PRT-023`, PJ3.2: two months fit on the width of a page; with 40 points for a day they go on.
#[test]
fn prt023_a_plan_takes_the_width_or_goes_on_beside_itself() {
    let plan = || {
        PrintPlan::new(two_months(), Zone::utc())
            .calendar(WorkCalendar::default())
            .today(day(3, 10))
    };
    let print =
        |plan: PrintPlan| open(PrintDocument::new("R").part(PrintPart::Plan(Box::new(plan))));
    let mut rt = print(plan().format_date(|date| format!("<{}.{}.>", date.day(), date.month())));
    let all = all_pages(&mut rt);
    assert_eq!(all.len(), 1);
    for words in [
        "Design", "Build", "Release", "<2.3.>", "<20.3.>", "<23.3.>", "<24.4.>", "<30.4.>",
    ] {
        assert!(says(&all[0], words), "{words} is missing in {:#?}", all[0]);
    }
    // 60 days of 40 points are 2,400 points, and a page is 595 points wide: the bars are at least
    // four times as long, on as many parts as they need.
    let bars = |width: Option<f32>| {
        let plan = PrintPlan::new(two_months(), Zone::utc());
        let plan = match width {
            Some(width) => plan.day_width(width),
            None => plan,
        };
        let pages = printed(PrintDocument::new("R").part(PrintPart::Plan(Box::new(plan))));
        pages.iter().map(|page| ink(page).len()).sum::<usize>()
    };
    let (narrow, wide) = (bars(None), bars(Some(40.0)));
    assert!(2 * wide > 3 * narrow, "{wide} and {narrow} pixels");
}

/// `PRT-023`: the plan is as wide as the page, and progress, links, calendar and today are in it.
#[test]
fn prt023_progress_links_calendar_and_today_are_drawn() {
    let tasks = |done: f32| {
        vec![
            Task::days(id("a"), "Design", day(3, 2), day(3, 21)).progress(done.into()),
            Task::days(id("b"), "Build", day(3, 23), day(4, 25)),
        ]
    };
    let link = || vec![Dependency::new(id("l"), id("a"), id("b"))];
    let plain = || PrintPlan::new(Plan::new(tasks(0.0), vec![]).unwrap(), Zone::utc());
    let page = |plan: PrintPlan| {
        let mut pages = printed(PrintDocument::new("R").part(PrintPart::Plan(Box::new(plan))));
        assert_eq!(pages.len(), 1);
        pages.remove(0)
    };
    let without = page(plain());
    let [_, right] = ends(ink(&without).iter().map(|at| at.0));
    assert!(right > 595.3 * 0.75, "the plan ends at {right} points");
    let half = Plan::new(tasks(0.5), vec![]).unwrap();
    let linked = Plan::new(tasks(0.0), link()).unwrap();
    for (what, plan) in [
        ("progress", PrintPlan::new(half, Zone::utc())),
        ("links", PrintPlan::new(linked, Zone::utc())),
        ("calendar", plain().calendar(WorkCalendar::default())),
        ("today", plain().today(day(3, 10))),
    ] {
        let with = page(plan);
        let (a, b) = (with.pixels().as_chunks::<4>().0, without.pixels());
        let changed = a
            .iter()
            .zip(b.as_chunks::<4>().0)
            .filter(|(a, b)| (0..3).any(|part| a[part].abs_diff(b[part]) > 6));
        assert!(changed.count() > 20, "{what} is not drawn");
    }
}

/// `PRT-024`: the words of a picture stand below it, also of one that is larger than a page.
#[test]
fn prt024_a_large_picture_fits_with_its_words() {
    let picture = Picture::new(40, 4000, vec![90; 40 * 4000 * 4]).unwrap();
    let mut rt = open(PrintDocument::new("R").part(PrintPart::figure(&picture, 1.0, "The label")));
    let all = all_pages(&mut rt);
    assert_eq!(all.len(), 1);
    assert!(says(&all[0], "The label"));
}

/// `PRT-030`, PJ4.1: dollar signs stay unless the host asks for formulas.
#[test]
fn prt030_formulas_in_texts_are_set_where_the_host_asks() {
    let document = || {
        PrintDocument::new("R")
            .heading(1, "Head $a+b$")
            .text("It costs $x^2$ today")
    };
    let plain = said(&mut open(document()));
    assert!(says(&plain, "$x^2$") && says(&plain, "$a+b$"), "{plain:?}");
    let set = said(&mut open(document().with_formulas(true)));
    assert!(!set.iter().any(|text| text.contains('$')), "{set:?}");
    assert!(says(&set, "costs") && says(&set, "today") && says(&set, "Head"));
}

/// `PRT-030`: what cannot be read or has no room in its line is printed as it is written.
#[test]
fn prt030_a_formula_that_cannot_be_set_is_printed_as_written() {
    let broken = r"\frac{a}{";
    let words = said(&mut open(PrintDocument::new("R").formula(broken)));
    assert!(says(&words, broken), "{words:?}");
    let words = said(&mut open(
        PrintDocument::new("R")
            .with_formulas(true)
            .text(format!("See ${broken}$ there")),
    ));
    assert!(says(&words, r"\frac{a}"), "{words:?}");
    let wide = vec!["a"; 400].join("+");
    let mut rt = open(
        PrintDocument::new("R")
            .with_formulas(true)
            .text(format!("${wide}$")),
    );
    let words = all_pages(&mut rt).concat();
    assert!(words.iter().any(|text| text.contains('$')), "{words:?}");
}

/// `PRT-031`, `limits.formulas`, PJ4.2: 2,000 formulas are set, those after them stay.
#[test]
fn prt031_formulas_after_the_limit_stay_as_written() {
    let many = |count: usize| {
        let mut document = PrintDocument::new("R").with_formulas(true);
        for at in (0..count).step_by(50) {
            document = document.text(vec!["$a$"; 50.min(count - at)].join(" "));
        }
        let mut rt = open(document);
        all_pages(&mut rt)
            .concat()
            .iter()
            .map(|text| text.matches("$a$").count())
            .sum::<usize>()
    };
    assert_eq!(many(2_000), 0);
    // A text may be there for the eye and for assistive technology.
    let left = many(2_010);
    assert!((10..=60).contains(&left), "{left} stay as written");
}

/// `PRT-031`: a tall formula in a text does not reach over the edge of its page.
#[test]
fn prt031_a_line_with_a_tall_formula_stays_on_its_page() {
    let tall = r"$\frac{\frac{\frac{a}{b}}{c}}{\frac{d}{\frac{e}{f}}}$";
    let count = |words: &str| {
        let mut document = PrintDocument::new("R").with_formulas(true);
        for _ in 0..60 {
            document = document.text(words);
        }
        pages(&open(document))
    };
    assert!(count(tall) > count("a"), "tall lines take more room");
}

/// `PRT-040`, PJ1.2: `Started`, each page once in order, `Finished`.
#[test]
fn prt040_each_page_comes_once_in_order() {
    let mut rt = open(three());
    click(&mut rt, "view/print");
    wait(&mut rt);
    let events = &rt.state.events;
    assert_eq!(events.len(), 5, "{events:?}");
    assert!(matches!(events[0], PrintEvent::Started { pages: 3 }));
    for at in 1..=3 {
        let PrintEvent::Page {
            number,
            pages: 3,
            picture,
            millimetres,
        } = &events[at]
        else {
            panic!("{events:?}")
        };
        assert_eq!((*number, *millimetres), (at, [210.0, 297.0]));
        // 36 dots for each inch of 25.4 millimetres.
        close(f64::from(picture.width()), 210.0 / 25.4 * 36.0, 1.5);
        close(f64::from(picture.height()), 297.0 / 25.4 * 36.0, 1.5);
        let dark = picture
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] < 160)
            .count();
        assert!(dark > 5, "page {at} is blank");
    }
    assert!(matches!(events[4], PrintEvent::Finished));
    assert!(rt.state.state.printing().is_none());
}

/// `PRT-041`, `PRT-002`, PJ2.2: the button and other paper stop the print.
#[test]
fn prt041_a_print_that_is_stopped_is_cancelled() {
    for key in ["view/cancel", "view/landscape"] {
        let mut rt = open(three());
        click_once(&mut rt, "view/print");
        assert!(rt.find(key).is_some(), "{key}");
        click(&mut rt, key);
        wait(&mut rt);
        let events = &rt.state.events;
        let end = events
            .iter()
            .position(|e| matches!(e, PrintEvent::Cancelled));
        let end = end.unwrap_or_else(|| panic!("{key}: {events:?}"));
        let later = |e: &PrintEvent| {
            matches!(
                e,
                PrintEvent::Page { .. } | PrintEvent::Finished | PrintEvent::Cancelled
            )
        };
        assert!(!events[end + 1..].iter().any(later), "{key}: {events:?}");
        assert!(rt.state.state.printing().is_none());
    }
    let mut rt = open(three());
    assert!(matches!(rt.state.state.cancel(), Applied::Stale));
    assert!(matches!(
        rt.state.state.print(),
        Some(PrintEvent::Started { pages: 3 })
    ));
    assert!(matches!(rt.state.state.cancel(), Applied::Accepted));
}

/// `PRT-043`, PJ1.2: A4 is 595.28 by 841.89 points.
#[test]
fn prt043_the_pages_become_one_pdf_file() {
    let page = |shade: u8| Picture::new(21, 30, vec![shade; 21 * 30 * 4]).unwrap();
    let make = || {
        let mut writer = PdfWriter::new("My (report) \\ Ä");
        writer.add(&page(200), [210.0, 297.0]).unwrap();
        writer.add(&page(90), [297.0, 210.0]).unwrap();
        assert_eq!(writer.pages(), 2);
        writer.finish().unwrap()
    };
    let file = make();
    assert_eq!(file, make());
    let file = pdf(&file);
    let pages = file.pages();
    assert_eq!(pages.len(), 2);
    for (found, wanted) in pages.concat().iter().zip([595.28, 841.89, 841.89, 595.28]) {
        close(f64::from(*found), wanted, 0.5);
    }
    let whole = file.whole();
    for word in ["/CreationDate", "/ModDate", "/Author", "/home/", "/root/"] {
        assert!(!whole.contains(word), "{word}");
    }
    assert!(whole.contains("/Title"));
    assert!(PdfWriter::new("Empty").finish().is_none());
}

/// `PRT-050`, PJ1.1: to the last page and back, and not beyond.
#[test]
fn prt050_the_user_turns_the_pages() {
    let mut rt = open(three());
    let first = rt.state.state.page();
    for wanted in [1, 2] {
        click(&mut rt, "view/next");
        assert_eq!(rt.state.state.page(), first + wanted);
    }
    assert!(says(&said(&mut rt), "Third"));
    rt.click("view/next");
    settle(&mut rt);
    assert_eq!(rt.state.state.page(), first + 2);
    click(&mut rt, "view/previous");
    assert_eq!(rt.state.state.page(), first + 1);
    click(&mut rt, "view/previous");
    rt.click("view/previous");
    settle(&mut rt);
    assert_eq!(rt.state.state.page(), first);
    assert!(says(&said(&mut rt), "First"));
}

/// `PRT-050`, PJ2.1: paper and orientation, only what the host offers.
#[test]
fn prt050_the_user_chooses_paper_and_orientation() {
    let mut rt = open(three());
    assert_eq!(rt.state.state.setup().paper, Paper::A4);
    assert!(rt.find("view/paper/A3").is_none() && rt.find("view/paper/Legal").is_none());
    click(&mut rt, "view/paper/Letter");
    click(&mut rt, "view/landscape");
    let setup = rt.state.state.setup();
    assert!(setup.paper == Paper::Letter && setup.landscape);
    let all = std::mem::take(&mut rt.state.events);
    assert!(
        matches!(&all[..], [PrintEvent::SetupChanged(a), PrintEvent::SetupChanged(b)]
            if a.paper == Paper::Letter && !a.landscape && b.landscape),
        "{all:?}"
    );
    let [width, height] = setup.millimetres();
    close(f64::from(width), 279.4, 0.2);
    close(f64::from(height), 215.9, 0.2);
    click(&mut rt, "view/print");
    wait(&mut rt);
    let sizes: BTreeSet<String> = rt
        .state
        .events
        .iter()
        .filter_map(|e| match e {
            PrintEvent::Page { picture, .. } => {
                Some(format!("{}", picture.width() > picture.height()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        sizes,
        BTreeSet::from(["true".to_owned()]),
        "the pages follow"
    );
    click(&mut rt, "view/portrait");
    assert!(!rt.state.state.setup().landscape);
}

/// `PRT-050`: nothing is wider than a small room.
#[test]
fn prt050_the_preview_is_as_wide_as_its_room_at_most() {
    let mut rt = open_in((360.0, 700.0), three());
    settle(&mut rt);
    for element in rt.elements() {
        let [x, _, width, _] = element.rect;
        if element.text.is_some() && width > 0.0 {
            assert!(x >= -0.5 && x + width <= 360.5, "{element:?}");
        }
    }
    for key in ["view/next", "view/print", "view/landscape"] {
        let [x, _, width, _] = rect(&rt, key);
        assert!(x >= -0.5 && x + width <= 360.5, "{key}");
    }
}

/// `PRT-051`: by keyboard, and the number of the page is announced.
#[test]
fn prt051_the_controls_work_with_the_keyboard() {
    let mut rt = open(three());
    let first = rt.state.state.page();
    tab_to(&mut rt, "view/next");
    let _ = heard(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.page(), first + 1);
    let told = heard(&mut rt);
    assert!(told.iter().any(|text| text.contains('2')), "{told:?}");
    tab_to(&mut rt, "view/print");
    press(&mut rt, Key::Enter);
    wait(&mut rt);
    assert!(matches!(rt.state.events.last(), Some(PrintEvent::Finished)));
}

fn is_limit<T>(result: &Result<T, ModelError>) -> bool {
    matches!(result, Err(ModelError::LimitExceeded { .. }))
}

/// `PRT-060`, PJ3.3, `[limits]`: at each limit and one over; the document before stays.
#[test]
fn prt060_too_large_documents_are_refused() {
    let parts =
        |count: usize| (0..count).fold(PrintDocument::new("R"), |document, _| document.text("a"));
    let cells = |rows: usize| PrintDocument::new("R").part(PrintPart::Table(table(1, rows, 9.0)));
    let words = |bytes: usize| PrintDocument::new("R").text("a".repeat(bytes));
    let tasks = |count: usize| {
        let tasks = (0..count)
            .map(|i| Task::days(id(&format!("t{i}")), "T", day(1, 5), day(1, 6)))
            .collect();
        let plan = PrintPlan::new(Plan::new(tasks, vec![]).unwrap(), Zone::utc());
        PrintDocument::new("R").part(PrintPart::Plan(Box::new(plan)))
    };
    let new = |document| PrintState::new("p", document);
    assert!(new(parts(10_000)).is_ok());
    assert!(is_limit(&new(parts(10_001))));
    // Whether titles count is not said: both are a little away from the limit.
    assert!(new(cells(99_990)).is_ok());
    assert!(is_limit(&new(cells(100_001))));
    assert!(new(words(1_999_900)).is_ok());
    assert!(is_limit(&new(words(2_000_001))));
    assert!(new(tasks(10_000)).is_ok());
    assert!(is_limit(&new(tasks(10_001))));

    let mut state = new(three()).unwrap();
    assert!(is_limit(&state.set_document(parts(10_001))));
    assert_eq!(state.document().title(), "Report");
    assert_eq!(state.document().parts().len(), 5);
}

/// `PRT-060`: 2,001 pages are said in words and not printed.
#[test]
fn prt060_too_many_pages_are_not_printed() {
    let breaks = |count: usize| {
        (0..count).fold(PrintDocument::new("R").text("a"), |d, _| {
            d.part(PrintPart::PageBreak).text("a")
        })
    };
    let mut rt = open(breaks(2_000));
    let words = said(&mut rt);
    let sentence = PrintMessages::default().too_long;
    let sentence = sentence.split('{').next().unwrap();
    assert!(!sentence.is_empty(), "the message begins with words");
    assert!(
        words.iter().any(|text| text.starts_with(sentence)),
        "{words:?}"
    );
    assert!(rt.state.state.print().is_none());
    rt.click("view/print");
    wait(&mut rt);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

/// `PRT-061`.
#[test]
fn prt061_an_empty_document_has_one_page() {
    let mut rt = open(PrintDocument::new("Empty"));
    assert_eq!(rt.state.state.pages(), Some(1));
    assert!(
        said(&mut rt)
            .iter()
            .any(|text| text.contains("Page 1 of 1"))
    );
    click(&mut rt, "view/print");
    wait(&mut rt);
    assert!(matches!(
        &rt.state.events[..],
        [
            PrintEvent::Started { pages: 1 },
            PrintEvent::Page { number: 1, .. },
            PrintEvent::Finished
        ]
    ));
}

/// Security and data: a debug text holds nothing of the document.
#[test]
fn prt060_debug_texts_hold_no_content() {
    let document = PrintDocument::new("SECRET")
        .text("SECRET")
        .part(PrintPart::Table(table(1, 1, 9.0)));
    let state = PrintState::new("p", document.clone()).unwrap();
    for told in [format!("{document:?}"), format!("{state:?}")] {
        assert!(!told.contains("SECRET") && !told.contains("r0c0"), "{told}");
    }
    close(
        f64::from(PageSetup::default().millimetres()[0]),
        210.0,
        0.01,
    );
}
