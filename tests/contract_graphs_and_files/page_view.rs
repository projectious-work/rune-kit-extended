//! `page-view@v1`: documents of pages, and the view that asks the host for their pictures.

use std::sync::Arc;

use rune_kit_extended::model::base::{Applied, Loadable, RequestId};
use rune_kit_extended::model::viewers::{PageDocument, PageMatch, PagePart, PageSize, PageZoom};
use rune_kit_extended::rune::{ElementInfo, Pixels, Runtime};
use rune_kit_extended::view::messages::ViewerMessages;
use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};

use crate::support::{nodes, press, settle, type_text};
use crate::tools::*;

const WIDTH: u32 = 900;
const HEIGHT: u32 = 700;

fn part(name: &str, first: usize) -> PagePart {
    PagePart {
        name: name.into(),
        first,
    }
}

fn sized(width: f32, height: f32) -> String {
    let made = PageDocument::new(vec![
        PageSize::new(300.0, 300.0),
        PageSize::new(width, height),
    ]);
    code(made).to_owned()
}

/// `PGV-010`: no pages, too many of them and sides outside of 1 to 14,400 points are refused.
#[test]
fn pgv010_bad_pages_are_refused() {
    assert_ne!(code(PageDocument::new(vec![])), "accepted");
    let many = |count: usize| PageDocument::new(vec![PageSize::new(10.0, 10.0); count]);
    assert_eq!(code(many(20_000)), "accepted");
    assert_eq!(limit(many(20_001)), "pages");
    assert_eq!(sized(1.0, 14_400.0), "accepted");
    for (width, height) in [
        (0.9, 10.0),
        (10.0, 0.9),
        (14_401.0, 10.0),
        (10.0, 14_401.0),
        (-5.0, 10.0),
    ] {
        assert_ne!(sized(width, height), "accepted", "{width} by {height}");
    }
    assert_eq!(sized(f32::NAN, 10.0), "non_finite");
    assert_eq!(sized(10.0, f32::INFINITY), "non_finite");
}

/// `PGV-010`: more than 5,000 parts and parts that are not in order are refused.
#[test]
fn pgv010_bad_parts_are_refused() {
    let ten = || PageDocument::new(vec![PageSize::new(10.0, 10.0); 6_000]).unwrap();
    let many = |count: usize| ten().with_parts((0..count).map(|at| part("P", at)).collect());
    assert_eq!(code(many(5_000)), "accepted");
    assert_eq!(limit(many(5_001)), "page_parts");
    assert_eq!(
        code(ten().with_parts(vec![part("A", 3), part("B", 2)])),
        "out_of_order"
    );
    let document = ten().with_parts(vec![part("A", 2), part("B", 5)]).unwrap();
    assert_eq!(document.part_of(1), None);
    assert_eq!(
        (document.part_of(2), document.part_of(4)),
        (Some(0), Some(0))
    );
    assert_eq!(document.part_of(5_999), Some(1));
}

/// `PGV-002`: a page is found by its number or by the name that the document gives it.
#[test]
fn pgv002_pages_have_numbers_and_names() {
    let document = book();
    assert_eq!(document.label_of(1), "ii");
    assert_eq!(document.label_of(4), "5");
    assert_eq!(document.find("ii"), Some(1));
    assert_eq!(document.find("5"), Some(4));
    assert_eq!(document.find("30"), Some(29));
    for words in ["31", "0", "xx"] {
        assert_eq!(document.find(words), None, "{words:?}");
    }
}

/// `PGV-011`: more than 10,000 matches are refused, a place is cut to its page, and the matches stand
/// in the order of the document.
#[test]
fn pgv011_matches_are_checked() {
    let document = book();
    let one = |page: usize, area: [f32; 4]| PageMatch { page, area };
    let many = |count: usize| document.matches(vec![one(0, [0.1, 0.1, 0.1, 0.1]); count]);
    assert_eq!(code(many(10_000)), "accepted");
    assert_eq!(limit(many(10_001)), "page_matches");
    let all = document
        .matches(vec![
            one(4, [0.1, 0.5, 0.1, 0.1]),
            one(2, [0.9, 0.8, 0.5, 0.5]),
            one(4, [0.1, 0.2, 0.1, 0.1]),
        ])
        .unwrap();
    let pages: Vec<usize> = all.iter().map(|found| found.page).collect();
    assert_eq!(pages, [2, 4, 4]);
    let cut = all[0].area;
    assert!(
        close(cut[0] + cut[2], 1.0, 0.001) && close(cut[1] + cut[3], 1.0, 0.001),
        "{cut:?}"
    );
    assert!(all[1].area[1] < all[2].area[1], "from top to bottom");
}

// The view

/// Thirty pages; the first three have Roman numbers, and three parts have names.
fn book() -> PageDocument {
    let pages = (0..30).map(|at| {
        let page = PageSize::new(300.0, 400.0);
        match at {
            0 => page.label("i"),
            1 => page.label("ii"),
            2 => page.label("iii"),
            _ => page,
        }
    });
    let parts = vec![
        part("Opening", 0),
        part("Main matter", 9),
        part("Closing", 24),
    ];
    PageDocument::new(pages.collect())
        .unwrap()
        .with_parts(parts)
        .unwrap()
}

struct Desk {
    pages: PageViewState,
    events: Vec<PageViewEvent>,
    searches: bool,
    notice: Option<String>,
    touch: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let mut layer = Vec::new();
    let mut pages = PageView::new(
        "read",
        "Book",
        |s: &Desk| &s.pages,
        |s: &mut Desk| &mut s.pages,
    )
    .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if s.searches {
        pages = pages.searches();
    }
    if let Some(notice) = &s.notice {
        pages = pages.notice(notice.clone());
    }
    let main = pages.build_in(s, &kit, &mut layer);
    with_layers(main, layer)
}

fn desk(document: PageDocument, size: (f32, f32)) -> Runtime<Desk> {
    let pages = PageViewState::new(document);
    let desk = Desk {
        pages,
        events: Vec::new(),
        searches: true,
        notice: None,
        touch: false,
    };
    start(desk, view, size)
}

fn window() -> Runtime<Desk> {
    desk(book(), (WIDTH as f32, HEIGHT as f32))
}

fn text() -> ViewerMessages {
    ViewerMessages::default()
}

/// The requests for pages that have come: request, pages and scale.
fn asked(rt: &mut Runtime<Desk>) -> Vec<(RequestId, Vec<usize>, f32)> {
    let all = std::mem::take(&mut rt.state.events).into_iter();
    all.filter_map(|event| match event {
        PageViewEvent::PagesNeeded {
            request,
            pages,
            scale,
        } => Some((request, pages, scale)),
        _ => None,
    })
    .collect()
}

/// The color of a page: its red says which one it is, its green how far down a place lies.
fn page_picture(page: usize) -> Pixels {
    let rows = (0..200_u32).flat_map(|row| {
        let green = (row * 255 / 199) as u8;
        [20 + page as u8 * 7, green, 255, 255].repeat(150)
    });
    Pixels::from_rgba(150, 200, rows.collect())
}

/// Answers every request until no more come. Gives the pages that were asked for.
fn serve(rt: &mut Runtime<Desk>) -> Vec<usize> {
    let mut all = Vec::new();
    for _ in 0..10 {
        let requests = asked(rt);
        if requests.is_empty() {
            break;
        }
        for (request, pages, _) in requests {
            for page in pages {
                let content =
                    PageContent::new(page_picture(page), format!("Words of sheet {page}."));
                let _ = rt
                    .state
                    .pages
                    .set_page(request, page, Loadable::Ready(content))
                    .unwrap();
                all.push(page);
            }
        }
        settle(rt);
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// Left, top, right and bottom of what shows of a page.
fn sheet(rt: &mut Runtime<Desk>, page: usize) -> Option<[u32; 4]> {
    let red = 20 + page as u8 * 7;
    let all = picture(rt, WIDTH, HEIGHT);
    let places = all
        .iter()
        .enumerate()
        .filter(|(_, c)| c[0].abs_diff(red) <= 1 && c[2] > 250 && c[1] < 250);
    let bounds = places.fold([WIDTH, HEIGHT, 0, 0], |b, (at, _)| {
        let (x, y) = (at as u32 % WIDTH, at as u32 / WIDTH);
        [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
    });
    (bounds[2] > bounds[0]).then_some(bounds)
}

/// Gives the pages the focus and goes to one of them.
fn go_to(rt: &mut Runtime<Desk>, page: usize) {
    enter_pane(rt);
    press(rt, Key::Home);
    for _ in 0..page {
        press(rt, Key::Right);
        serve(rt);
    }
    assert_eq!(rt.state.pages.page(), page);
}

fn field(rt: &Runtime<Desk>, name: &str) -> ElementInfo {
    let all = live(rt)
        .into_iter()
        .filter(|e| e.role == "textbox" || e.role == "searchbox");
    let mut all = all.filter(|e| e.accessible_name.as_deref() == Some(name));
    all.next().unwrap_or_else(|| panic!("no field {name}"))
}

/// Writes into the field and ends with Enter.
fn write(rt: &mut Runtime<Desk>, name: &str, words: &str) {
    let at = middle(field(rt, name).rect);
    click_at(rt, at);
    command(rt, 'a', false);
    type_text(rt, words);
    press(rt, Key::Enter);
}

/// `PGV-001`: pages stand one below the other, centered, each with its own size.
#[test]
fn pgv001_pages_stand_below_each_other() {
    let sizes = [(300.0, 120.0), (150.0, 120.0), (240.0, 60.0)];
    let pages = sizes
        .iter()
        .map(|(width, height)| PageSize::new(*width, *height));
    let mut rt = desk(
        PageDocument::new(pages.collect()).unwrap(),
        (WIDTH as f32, HEIGHT as f32),
    );
    enter_pane(&mut rt);
    serve(&mut rt);
    // Another size than the width of the window gives all pages one share.
    command(&mut rt, '-', false);
    while rt.state.pages.share() > 1.6 {
        command(&mut rt, '-', false);
    }
    serve(&mut rt);
    let share = rt.state.pages.share();
    assert!(matches!(rt.state.pages.zoom(), PageZoom::Share(_)));
    let seen: Vec<[u32; 4]> = (0..3)
        .map(|page| sheet(&mut rt, page).expect("the page shows"))
        .collect();
    for (area, (width, height)) in seen.iter().zip(sizes) {
        assert!(
            close((area[2] - area[0] + 1) as f32, width * share, 3.0),
            "{area:?}"
        );
        assert!(
            close((area[3] - area[1] + 1) as f32, height * share, 6.0),
            "{area:?}"
        );
        let centre = |area: &[u32; 4]| (area[0] + area[2]) as f32 / 2.0;
        assert!(close(centre(area), centre(&seen[0]), 2.0));
    }
    assert!(seen[0][3] < seen[1][1] && seen[1][3] < seen[2][1]);
}

/// `PGV-001`, `PGV-002`, PJ1.1: the page that is read is told, and the user goes to a page by its
/// number, its name, a part, and one on or back.
#[test]
fn pgv002_the_user_goes_to_pages() {
    let mut rt = window();
    serve(&mut rt);
    assert_eq!(rt.state.pages.page(), 0);
    write(&mut rt, &text().page_field, "4");
    assert_eq!(rt.state.pages.page(), 3);
    serve(&mut rt);
    assert!(sheet(&mut rt, 3).is_some(), "the page shows");
    assert_eq!(rt.state.pages.document().label_of(3), "4");
    let told = live(&rt).into_iter().any(|e| {
        (e.role == "textbox" || e.text.is_some()) && e.text.as_deref().unwrap_or("").contains('4')
    });
    let told = told || nodes(&mut rt).iter().any(|n| n["value"] == "4");
    assert!(told, "the page is told");
    write(&mut rt, &text().page_field, "iii");
    assert_eq!(rt.state.pages.page(), 2);
    press_named(&mut rt, "button", &text().page_next);
    assert_eq!(rt.state.pages.page(), 3);
    press_named(&mut rt, "button", &text().page_previous);
    press_named(&mut rt, "button", &text().page_previous);
    assert_eq!(rt.state.pages.page(), 1);
    write(&mut rt, &text().page_field, "99");
    assert_eq!(rt.state.pages.page(), 1, "no such page");
    if text_of(&rt, "Main matter").is_none() {
        let parts = live(&rt).into_iter().find(|e| {
            e.focusable
                && e.accessible_name
                    .as_deref()
                    .is_some_and(|name| name.contains(&text().page_parts))
        });
        click_at(
            &mut rt,
            middle(parts.expect("a control for the parts").rect),
        );
    }
    let entry = text_of(&rt, "Main matter").expect("the name of the part");
    click_at(&mut rt, middle(entry.rect));
    assert_eq!(rt.state.pages.page(), 9);
}

/// `PGV-001`, PJ1.1: scrolling changes the page that is read.
#[test]
fn pgv001_scrolling_changes_the_page() {
    let mut rt = window();
    serve(&mut rt);
    let (x, y) = middle(pane(&rt).visible);
    rt.pointer_move(x, y);
    for _ in 0..200 {
        rt.wheel(x, y, -60.0);
        rt.frame(1.0 / 60.0);
        if rt.state.pages.page() > 2 {
            break;
        }
    }
    settle(&mut rt);
    assert!(rt.state.pages.page() > 2);
}

/// `PGV-003`: pages show at the width of the window, whole, or at a share from 10 to 800 percent.
#[test]
fn pgv003_pages_have_three_sizes() {
    let mut rt = window();
    enter_pane(&mut rt);
    serve(&mut rt);
    let area = pane(&rt).visible;
    let button = |rt: &mut Runtime<Desk>, name: &str| {
        let all = live(rt).into_iter().filter(|e| e.focusable);
        let found = all
            .into_iter()
            .find(|e| e.accessible_name.as_deref() == Some(name));
        let found = found.unwrap_or_else(|| panic!("no control {name}"));
        click_at(rt, middle(found.rect));
        serve(rt);
    };
    button(&mut rt, &text().page_fit);
    assert!(matches!(rt.state.pages.zoom(), PageZoom::Page));
    let page = rt.state.pages.page();
    let whole = sheet(&mut rt, page).unwrap();
    assert!((whole[3] - whole[1]) as f32 <= area[3] && (whole[2] - whole[0]) as f32 <= area[2]);
    button(&mut rt, &text().page_fit_width);
    assert!(matches!(rt.state.pages.zoom(), PageZoom::Width));
    let page = rt.state.pages.page();
    let wide = sheet(&mut rt, page).unwrap();
    assert!(
        (wide[2] - wide[0]) as f32 > area[2] * 0.85,
        "{wide:?} in {area:?}"
    );
    let before = rt.state.pages.share();
    button(&mut rt, &text().page_larger);
    assert!(rt.state.pages.share() > before);
    for (name, most) in [(&text().page_larger, 8.0), (&text().page_smaller, 0.1)] {
        for _ in 0..60 {
            let found = rt.find_all_by_role("button", name);
            if found.first().is_none_or(|e| e.disabled) {
                break;
            }
            button(&mut rt, name);
        }
        assert!(
            close(rt.state.pages.share(), most, 0.001),
            "{}",
            rt.state.pages.share()
        );
    }
}

/// The page and the share of its height at the top edge of the view, read from the picture.
fn top(rt: &mut Runtime<Desk>) -> (usize, f32) {
    let area = pane(rt).visible;
    let all = picture(rt, WIDTH, HEIGHT);
    let x = middle(area).0 as u32;
    let rows = area[1] as u32 + 4..(area[1] + area[3]) as u32;
    let found = rows
        .map(|y| all[(y * WIDTH + x) as usize])
        .find(|c| c[2] > 250 && c[0] >= 20 && (c[0] - 20) % 7 == 0);
    let color = found.expect("a page at the top");
    (
        usize::from((color[0] - 20) / 7),
        f32::from(color[1]) / 255.0,
    )
}

/// `PGV-003`, PJ3.1: a change of the size keeps the place that is read.
#[test]
fn pgv003_another_size_keeps_the_place() {
    let mut rt = window();
    go_to(&mut rt, 5);
    command(&mut rt, '+', false);
    serve(&mut rt);
    let (x, y) = middle(pane(&rt).visible);
    rt.pointer_move(x, y);
    for _ in 0..6 {
        rt.wheel(x, y, -40.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    serve(&mut rt);
    let before = top(&mut rt);
    let share = rt.state.pages.share();
    for _ in 0..2 {
        command(&mut rt, '+', false);
        serve(&mut rt);
    }
    assert!(rt.state.pages.share() > share * 1.05);
    let after = top(&mut rt);
    assert_eq!(before.0, after.0);
    // The height of a letter is about 3 percent of such a page.
    assert!(close(before.1, after.1, 0.03), "{before:?} {after:?}");
}

/// `PGV-011`, PJ4.1: the words go to the host; the first match from where the user reads comes into
/// view, and the others follow in the order of the document.
#[test]
fn pgv011_the_user_goes_from_match_to_match() {
    let mut rt = window();
    go_to(&mut rt, 4);
    rt.state.events.clear();
    write(&mut rt, &text().page_search, "sheet");
    let search = rt.state.events.iter().rev().find_map(|event| match event {
        PageViewEvent::Search { request, text } if text == "sheet" => Some(*request),
        _ => None,
    });
    let request = search.expect("the host gets the words");
    let one = |page: usize, y: f32| PageMatch {
        page,
        area: [0.2, y, 0.2, 0.05],
    };
    let late = RequestId(request.0 + 50);
    assert!(
        rt.state
            .pages
            .set_matches(late, vec![one(20, 0.1)])
            .unwrap()
            == Applied::Stale
    );
    assert_eq!(rt.state.pages.page(), 4);
    let found = vec![one(12, 0.3), one(1, 0.3), one(7, 0.4)];
    assert!(rt.state.pages.set_matches(request, found).unwrap() == Applied::Accepted);
    settle(&mut rt);
    serve(&mut rt);
    assert_eq!(rt.state.pages.page(), 7, "the first match after page 4");
    assert!(sheet(&mut rt, 7).is_some());
    let mut seen = Vec::new();
    for _ in 0..3 {
        next_match(&mut rt);
        serve(&mut rt);
        seen.push(rt.state.pages.page());
    }
    assert_eq!(seen, [12, 1, 7], "around the end of the document");
    let many = vec![one(1, 0.3); 10_001];
    assert_eq!(
        limit(rt.state.pages.set_matches(request, many)),
        "page_matches"
    );
}

/// Goes to the next match with the button for it, or with Enter in the field where there is none.
fn next_match(rt: &mut Runtime<Desk>) {
    if is_named(rt, "button", &text().data_next) {
        press_named(rt, "button", &text().data_next);
    } else {
        let at = middle(field(rt, &text().page_search).rect);
        click_at(rt, at);
        press(rt, Key::Enter);
    }
}

/// `PGV-012`, PJ5.1: each page is a document with its number and its text, and the text can stand in
/// place of the page.
#[test]
fn pgv012_pages_are_documents_with_a_text() {
    let mut rt = window();
    serve(&mut rt);
    write(&mut rt, &text().page_field, "4");
    serve(&mut rt);
    let all = nodes(&mut rt);
    let page = all.iter().find(|n| {
        n["role"] == "document" && n["name"].as_str().is_some_and(|name| name.contains('4'))
    });
    assert!(page.is_some(), "a document named with its number");
    assert!(says(&mut rt, "Words of sheet 3."), "its text");
    let found = live(&rt).into_iter().find(|e| {
        e.focusable && e.accessible_name.as_deref() == Some(text().page_layout_text.as_str())
    });
    click_at(&mut rt, middle(found.expect("a control for the text").rect));
    assert!(rt.state.pages.text_only());
    serve(&mut rt);
    let shown = live(&rt).into_iter().find(|e| {
        e.text
            .as_deref()
            .is_some_and(|text| text.contains("Words of sheet 3."))
    });
    assert!(
        shown.is_some_and(|e| e.visible[3] > 5.0),
        "the text can be read"
    );
    assert!(sheet(&mut rt, 3).is_none(), "in place of the page");
}

/// `PGV-020`: the view asks for the pages in view and one before and after them.
#[test]
fn pgv020_the_view_asks_for_pages_near_the_view() {
    let mut rt = window();
    let first = asked(&mut rt);
    assert!(!first.is_empty() && first[0].2 > 0.0);
    let pages: Vec<usize> = first
        .iter()
        .flat_map(|(_, pages, _)| pages.clone())
        .collect();
    assert!(pages.contains(&0) && pages.contains(&1), "{pages:?}");
    assert!(pages.iter().all(|page| *page <= 4), "{pages:?}");
    let mut rt = window();
    press_named(&mut rt, "button", &text().page_fit_width);
    serve(&mut rt);
    write(&mut rt, &text().page_field, "20");
    let pages = serve(&mut rt);
    for page in [18, 19, 20] {
        assert!(pages.contains(&page), "{page} in {pages:?}");
    }
    // At most two pages of this height show at once, so that 17 to 22 are all that is near.
    assert!(
        pages.iter().all(|page| (17..=22).contains(page)),
        "{pages:?}"
    );
}

/// `PGV-020`: a page that failed shows the reason, and the user asks again.
#[test]
fn pgv020_a_failed_page_is_asked_for_again() {
    let mut rt = window();
    for (request, pages, _) in asked(&mut rt) {
        for page in pages {
            let failed = Loadable::Failed("The sheet is torn".into());
            assert!(rt.state.pages.set_page(request, page, failed).unwrap() == Applied::Accepted);
        }
    }
    settle(&mut rt);
    assert!(
        asked(&mut rt).is_empty(),
        "nothing is asked for again on its own"
    );
    assert!(says(&mut rt, "The sheet is torn"));
    press_named(&mut rt, "button", &text().page_again);
    let again = serve(&mut rt);
    assert!(again.contains(&0), "{again:?}");
    assert!(sheet(&mut rt, 0).is_some());
}

/// `PGV-021`: an answer to another request is stale, and pictures and texts have limits.
#[test]
fn pgv021_answers_are_checked() {
    let mut rt = window();
    let (request, pages, _) = asked(&mut rt).remove(0);
    let page = pages[0];
    let content = |pixels: usize, bytes: usize| {
        let data: Arc<[u8]> = vec![0; pixels * 4].into();
        let picture = Pixels::from_shared(pixels as u32, 1, data);
        Loadable::Ready(PageContent::new(picture, "x".repeat(bytes)))
    };
    let other = RequestId(request.0 + 99);
    assert!(rt.state.pages.set_page(other, page, content(4, 4)).unwrap() == Applied::Stale);
    settle(&mut rt);
    assert!(!says(&mut rt, "xxxx"));
    assert_eq!(
        limit(
            rt.state
                .pages
                .set_page(request, page, content(40_000_001, 4))
        ),
        "page_pixels"
    );
    assert_eq!(
        limit(rt.state.pages.set_page(request, page, content(4, 200_001))),
        "page_text"
    );
    assert!(
        rt.state
            .pages
            .set_page(request, page, content(4, 200_000))
            .unwrap()
            == Applied::Accepted
    );
}

/// `PGV-021`: an answer for the document before does not reach the new one.
#[test]
fn pgv021_another_document_takes_no_old_answer() {
    let mut rt = window();
    serve(&mut rt);
    write(&mut rt, &text().page_field, "20");
    let (old, pages, _) = asked(&mut rt).remove(0);
    rt.state.pages = PageViewState::new(book());
    let content = PageContent::new(page_picture(pages[0]), "late words");
    let answer = rt
        .state
        .pages
        .set_page(old, pages[0], Loadable::Ready(content))
        .unwrap();
    assert!(answer == Applied::Stale);
}

/// `PGV-022`, PJ3.1: a page is asked for again when it has to be more than a fifth sharper, and the old
/// picture stays until then.
#[test]
fn pgv022_sharper_pages_are_asked_for() {
    let mut rt = window();
    enter_pane(&mut rt);
    let scale = asked(&mut rt)[0].2;
    rt = window();
    enter_pane(&mut rt);
    serve(&mut rt);
    let first = rt.state.pages.share();
    for _ in 0..20 {
        command(&mut rt, '+', false);
        let more = rt.state.pages.share() / first;
        let requests = asked(&mut rt);
        let sharper = requests.iter().filter(|(_, pages, _)| pages.contains(&0));
        if more <= 1.19 {
            assert_eq!(sharper.count(), 0, "at {more} times the size");
        } else if more > 1.21 {
            let sharpest = sharper.map(|(_, _, scale)| *scale).fold(0.0, f32::max);
            assert!(sharpest > scale * 1.2, "{sharpest} after {scale}");
            assert!(sheet(&mut rt, 0).is_some(), "the old picture stays");
            return;
        }
    }
    panic!("the size does not grow");
}

/// `PGV-030`: pictures of more than six pages before those in view are forgotten, nearer ones are kept.
#[test]
fn pgv030_far_pictures_are_forgotten() {
    let mut rt = window();
    enter_pane(&mut rt);
    serve(&mut rt);
    press_named(&mut rt, "button", &text().page_fit);
    serve(&mut rt);
    go_to(&mut rt, 15);
    write(&mut rt, &text().page_field, "12");
    let near = serve(&mut rt);
    assert!(near.is_empty(), "three pages back: {near:?}");
    write(&mut rt, &text().page_field, "i");
    let far = serve(&mut rt);
    assert!(far.contains(&0), "fifteen pages back: {far:?}");
}

/// `PGV-030`: the pictures of no more than six pages before those in view are kept. One page is in view
/// here, and a neighbour may show its edge, so that the page eight back is surely too far.
#[test]
fn pgv030_no_more_than_six_pages_before_are_kept() {
    let mut rt = window();
    enter_pane(&mut rt);
    serve(&mut rt);
    press_named(&mut rt, "button", &text().page_fit);
    serve(&mut rt);
    go_to(&mut rt, 15);
    // Places count from 0 and the field counts from 1, so that this is eight pages back.
    write(&mut rt, &text().page_field, "8");
    let far = serve(&mut rt);
    assert!(far.contains(&7), "eight pages back: {far:?}");
}

/// `PGV-030`: while all pictures have more than 160 million pixels, the farthest are forgotten.
#[test]
fn pgv030_pictures_have_a_limit_in_all() {
    let mut rt = window();
    enter_pane(&mut rt);
    press_named(&mut rt, "button", &text().page_fit);
    // 38 million pixels for each page: four of them have 152 million, five have 190 million.
    let data: Arc<[u8]> = vec![0; 38_000_000 * 4].into();
    let serve = |rt: &mut Runtime<Desk>| {
        let mut all = Vec::new();
        for _ in 0..4 {
            for (request, pages, _) in asked(rt) {
                for page in pages {
                    let picture = Pixels::from_shared(4_750, 8_000, data.clone());
                    let content = Loadable::Ready(PageContent::new(picture, "words"));
                    let _ = rt.state.pages.set_page(request, page, content).unwrap();
                    all.push(page);
                }
            }
            settle(rt);
        }
        all
    };
    serve(&mut rt);
    enter_pane(&mut rt);
    press(&mut rt, Key::Home);
    for _ in 0..8 {
        press(&mut rt, Key::Right);
        serve(&mut rt);
    }
    assert_eq!(rt.state.pages.page(), 8);
    // Page 4 is four pages back, but 4 to 9 have more than 160 million pixels together.
    write(&mut rt, &text().page_field, "5");
    assert!(serve(&mut rt).contains(&4));
}

/// `PGV-031`: everything fits into 360 points, with controls of 44 points for touch.
#[test]
fn pgv031_everything_fits_a_phone() {
    let pages = PageViewState::new(book());
    let notice = Some("This is a copy that the archive lends for a week only".to_owned());
    let desk = Desk {
        pages,
        events: Vec::new(),
        searches: true,
        notice,
        touch: true,
    };
    let mut rt = start(desk, view, (360.0, 700.0));
    serve(&mut rt);
    assert_fits(&rt, 360.0);
    assert_touch(&rt);
}

/// `PGV-032`: a notice of the host stands above the pages.
#[test]
fn pgv032_a_notice_stands_above_the_pages() {
    let mut rt = window();
    rt.state.notice = Some("Shown by a helper".into());
    settle(&mut rt);
    serve(&mut rt);
    let notice = text_of(&rt, "Shown by a helper").expect("the notice").rect;
    let first = sheet(&mut rt, 0).expect("the first page");
    assert!(notice[1] + notice[3] <= first[1] as f32 + 1.0);
}

/// `PGV-040`, PJ2.1: pages, sizes and the search work with the keyboard.
#[test]
fn pgv040_everything_works_with_the_keyboard() {
    let mut rt = window();
    enter_pane(&mut rt);
    serve(&mut rt);
    for (key, wanted) in [
        (Key::Right, 1),
        (Key::Right, 2),
        (Key::Left, 1),
        (Key::End, 29),
        (Key::Left, 28),
        (Key::Home, 0),
    ] {
        press(&mut rt, key);
        serve(&mut rt);
        assert_eq!(rt.state.pages.page(), wanted);
    }
    let before = rt.state.pages.share();
    command(&mut rt, '+', false);
    let larger = rt.state.pages.share();
    assert!(larger > before);
    command(&mut rt, '-', false);
    assert!(rt.state.pages.share() < larger);
    for _ in 0..4 {
        command(&mut rt, '-', false);
    }
    let small = rt.state.pages.share();
    command(&mut rt, '0', false);
    assert!(
        (rt.state.pages.share() - small).abs() > 0.01,
        "0 changes the size back"
    );
    for _ in 0..80 {
        press(&mut rt, Key::Tab);
        let now = live(&rt).into_iter().find(|e| e.focused);
        if now.is_some_and(|e| e.accessible_name.as_deref() == Some(text().page_search.as_str())) {
            type_text(&mut rt, "sheet");
            press(&mut rt, Key::Enter);
            let asks = |event: &PageViewEvent| matches!(event, PageViewEvent::Search { text, .. } if text == "sheet");
            assert!(rt.state.events.iter().any(asks));
            return;
        }
    }
    panic!("Tab does not reach the search");
}

/// `PGV-040`: the size changes with Ctrl as well as with Cmd.
#[test]
fn pgv040_both_keys_change_the_size() {
    for mac in [false, true] {
        let mut rt = window();
        enter_pane(&mut rt);
        serve(&mut rt);
        let first = rt.state.pages.share();
        command_on(&mut rt, mac, '+', false);
        let larger = rt.state.pages.share();
        assert!(larger > first, "on a Mac: {mac}");
        command_on(&mut rt, mac, '+', false);
        command_on(&mut rt, mac, '-', false);
        assert!(close(rt.state.pages.share(), larger, 0.01));
        command_on(&mut rt, mac, '0', false);
        assert!(!close(rt.state.pages.share(), larger, 0.01));
    }
}
