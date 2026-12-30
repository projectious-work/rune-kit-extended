//! Tests of the view of paged documents (`docs/specs/page-view`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

#[path = "support/viewer.rs"]
mod viewer;

use rune_kit_extended::model::base::{Applied, Loadable, RequestId};
use rune_kit_extended::model::viewers::{PageDocument, PageMatch, PagePart, PageSize, PageZoom};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Pixels, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};
use viewer::{
    Host, click, has, letters, names, no_control_is_too_close, page, pictures, press, press_with,
    rect, run, settle, tab_to,
};

struct App {
    kit: Kit,
    size: (f32, f32),
    offer: PageViewState,
    answers: bool,
    broken: Option<usize>,
    asked: Vec<(RequestId, Vec<usize>, f32)>,
    searched: Vec<(RequestId, String)>,
}

impl Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }

    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

/// Lines of gray on white, as a page of text looks from afar.
fn drawn(size: &PageSize, scale: f32) -> Pixels {
    let (w, h) = ((size.width * scale) as u32, (size.height * scale) as u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let line = (y as f32 / scale) as u32;
            let (inside, right) = (x * 10 > w && x * 10 < w * 9, x * 10 < w * 6);
            let text =
                line > 60 && line % 18 < 8 && inside && (!(line / 18).is_multiple_of(5) || right);
            let v = if text { 120 } else { 255 };
            rgba.extend([v, v, v, 255]);
        }
    }
    Pixels::from_rgba(w, h, rgba)
}

impl App {
    fn event(&mut self, event: PageViewEvent) {
        match event {
            PageViewEvent::PagesNeeded {
                request,
                pages,
                scale,
            } => {
                self.asked.push((request, pages.clone(), scale));
                if self.answers {
                    for page in pages {
                        self.answer(request, page, scale);
                    }
                }
            }
            PageViewEvent::Search { request, text } => {
                self.searched.push((request, text));
                let found = |page, y| PageMatch {
                    page,
                    area: [0.2, y, 0.2, 0.02],
                };
                let matches = vec![found(4, 0.5), found(0, 0.1), found(4, 0.8)];
                assert_eq!(
                    self.offer.set_matches(request, matches).unwrap(),
                    Applied::Accepted
                );
            }
            _ => {}
        }
    }

    fn answer(&mut self, request: RequestId, page: usize, scale: f32) {
        let content = if self.broken == Some(page) {
            Loadable::Failed("The page is damaged.".into())
        } else {
            let size = &self.offer.document().pages()[page];
            let text = format!("The text of page {}", page + 1);
            Loadable::Ready(PageContent::new(drawn(size, scale), text))
        };
        let applied = self.offer.set_page(request, page, content).unwrap();
        assert_eq!(applied, Applied::Accepted);
    }
}

fn document(pages: usize) -> PageDocument {
    let mut sizes = vec![PageSize::new(595.0, 842.0); pages];
    if let Some(wide) = sizes.get_mut(2) {
        *wide = PageSize::new(842.0, 595.0);
    }
    PageDocument::new(sizes).unwrap()
}

fn app() -> App {
    let parts = [("Letter", 0), ("Drawings", 2), ("Prices", 4)].map(|(name, first)| PagePart {
        name: name.into(),
        first,
    });
    App {
        kit: Kit::neutral(false),
        size: (900.0, 700.0),
        offer: PageViewState::new(document(12).with_parts(parts.into()).unwrap()),
        answers: true,
        broken: None,
        asked: vec![],
        searched: vec![],
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = PageView::new(
        "p",
        "Offer.pdf",
        |a: &App| &a.offer,
        |a: &mut App| &mut a.offer,
    )
    .on_event(|a, event, _| a.event(event))
    .searches()
    .notice("Converted from Offer.docx. Lines may break in other places.")
    .build(app, &app.kit);
    page(&app.kit, app.size, view, vec![])
}

fn shown(rt: &mut Runtime<App>) -> Vec<String> {
    let mut all = names(rt, "image");
    all.retain(|name| name.starts_with("Page "));
    all
}

#[test]
fn pj1_a_person_reads_on_and_goes_to_a_page() {
    let mut rt = run(app(), view);
    assert_eq!(shown(&mut rt)[0], "Page 1 of 12: The text of page 1");
    let (_, pages, scale) = rt.state.asked[0].clone();
    assert_eq!(pages[0], 0);
    assert!(pages.len() <= 3, "only the pages in view: {pages:?}");
    assert!(
        scale > 0.9 && scale < 1.1,
        "drawn as large as it shows: {scale}"
    );
    click(&mut rt, "p/next");
    assert_eq!(rt.state.offer.page(), 1);
    click(&mut rt, "p/go");
    letters(&mut rt, "9");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.offer.page(), 8);
    assert!(shown(&mut rt).contains(&"Page 9 of 12: The text of page 9".into()));
    click(&mut rt, "p/go");
    letters(&mut rt, "77");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.offer.page(), 8, "there is no page 77");
    click(&mut rt, "p/part/1");
    assert_eq!(rt.state.offer.page(), 2);
}

#[test]
fn pj2_the_keyboard_is_enough() {
    let mut rt = run(app(), view);
    tab_to(&mut rt, "Offer.pdf");
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.offer.page(), 1);
    press(&mut rt, Key::End);
    assert_eq!(rt.state.offer.page(), 11);
    press(&mut rt, Key::PageUp);
    assert!(rt.state.offer.page() < 11, "PageUp scrolls");
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.offer.page(), 0);
    let before = rt.state.offer.share();
    press_with(&mut rt, Key::Command('+'), Mods::CMD);
    assert!(rt.state.offer.share() > before);
    press_with(&mut rt, Key::Command('0'), Mods::CMD);
    assert_eq!(rt.state.offer.zoom(), PageZoom::Width);
}

#[test]
fn pj3_the_size_changes_and_the_place_stays() {
    let mut rt = run(app(), view);
    click(&mut rt, "p/part/2");
    let asked = rt.state.asked.len();
    for _ in 0..3 {
        click(&mut rt, "p/larger");
    }
    assert_eq!(rt.state.offer.page(), 4);
    assert!(
        rt.state.asked.len() > asked,
        "a larger page is drawn sharper"
    );
    let last = rt.state.asked.last().unwrap();
    assert!(last.2 > 1.2, "{}", last.2);
    click(&mut rt, "p/fit/page");
    assert_eq!(rt.state.offer.page(), 4);
    let [_, _, _, window] = rect(&rt, "p/pages");
    let [_, _, _, row] = rect(&rt, "p/page/4");
    assert!(row <= window, "a whole page shows: {row} in {window}");
}

#[test]
fn pj4_a_search_goes_from_match_to_match() {
    let mut rt = run(app(), view);
    click(&mut rt, "p/search");
    letters(&mut rt, "roof");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.searched[0].1, "roof");
    assert!(has(&mut rt, "1 of 3"));
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "2 of 3"));
    assert_eq!(rt.state.offer.page(), 4);
    click(&mut rt, "p/match-previous");
    assert_eq!(rt.state.offer.page(), 0);
    assert_eq!(rt.state.searched.len(), 1);
    click(&mut rt, "p/search");
    letters(&mut rt, "s");
    press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.searched[1].1, "roofs",
        "another text is searched anew"
    );
}

#[test]
fn pj5_the_text_shows_instead_of_the_page() {
    let mut rt = run(app(), view);
    click(&mut rt, "p/layout/text");
    assert!(has(&mut rt, "The text of page 1"));
    click(&mut rt, "p/next");
    click(&mut rt, "p/next");
    click(&mut rt, "p/next");
    click(&mut rt, "p/next");
    assert!(has(&mut rt, "The text of page 5"));
    click(&mut rt, "p/layout/pages");
    assert_eq!(rt.state.offer.page(), 4);
    assert!(shown(&mut rt).contains(&"Page 5 of 12: The text of page 5".into()));
}

#[test]
fn pgv020_a_broken_page_says_so_and_can_be_asked_for_again() {
    let mut app = app();
    app.broken = Some(0);
    let mut rt = run(app, view);
    assert!(rt.find("p/failed/0").is_some());
    rt.state.broken = None;
    click(&mut rt, "p/failed/0/action");
    assert_eq!(shown(&mut rt)[0], "Page 1 of 12: The text of page 1");
}

#[test]
fn pgv021_late_and_huge_answers_change_nothing() {
    let mut app = app();
    app.answers = false;
    let mut rt = run(app, view);
    let first = rt.state.asked[0].0;
    click(&mut rt, "p/larger");
    click(&mut rt, "p/larger");
    let now = rt.state.asked.last().unwrap().0;
    assert_ne!(first, now);
    let content = || Loadable::Ready(PageContent::new(Pixels::from_rgba(1, 1, vec![0; 4]), ""));
    let offer = &mut rt.state.offer;
    assert_eq!(offer.set_page(first, 0, content()).unwrap(), Applied::Stale);
    assert_eq!(offer.set_page(now, 99, content()).unwrap(), Applied::Stale);
    let text = "x".repeat(200_001);
    let long = PageContent::new(Pixels::from_rgba(1, 1, vec![0; 4]), text);
    let error = offer.set_page(now, 0, Loadable::Ready(long)).unwrap_err();
    assert_eq!(error.code(), "limit_exceeded");
    assert_eq!(
        offer.set_page(now, 0, content()).unwrap(),
        Applied::Accepted
    );
    assert_eq!(offer.set_matches(now, vec![]).unwrap(), Applied::Stale);
}

#[test]
fn pgv022_another_document_asks_for_its_own_pages() {
    let mut rt = run(app(), view);
    click(&mut rt, "p/part/2");
    rt.state.asked.clear();
    rt.state.offer = PageViewState::new(document(12));
    settle(&mut rt);
    assert_eq!(rt.state.offer.page(), 0);
    assert_eq!(rt.state.asked[0].1[0], 0);
    assert_eq!(shown(&mut rt)[0], "Page 1 of 12: The text of page 1");
}

#[test]
fn pgv030_a_long_document_keeps_few_pages() {
    let mut app = app();
    app.offer = PageViewState::new(document(20_000));
    app.answers = false;
    let mut rt = run(app, view);
    tab_to(&mut rt, "Offer.pdf");
    press(&mut rt, Key::End);
    assert_eq!(rt.state.offer.page(), 19_999);
    let asked: Vec<usize> = rt
        .state
        .asked
        .iter()
        .flat_map(|(_, p, _)| p.clone())
        .collect();
    assert!(asked.contains(&19_999) && asked.len() < 12, "{asked:?}");
    let built = rt.elements();
    let built = built
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("p/page/")));
    assert!(built.count() < 12);
}

#[test]
fn pgv031_controls_stand_apart() {
    let mut rt = run(app(), view);
    no_control_is_too_close(&mut rt);
}

#[test]
fn pgv031_the_search_on_a_phone_stays_in_the_view() {
    let mut own = app();
    own.size = (360.0, 760.0);
    own.kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = run(own, view);
    click(&mut rt, "p/find");
    letters(&mut rt, "roof");
    press(&mut rt, Key::Enter);
    settle(&mut rt);
    let [x, _, w, _] = rect(&rt, "p/found");
    assert!(w > 0.0 && x + w <= 360.0, "{x} {w}");
}

#[test]
fn pj6_pictures() {
    pictures("page-view", "search", app, view, |rt| {
        // On a phone a button of the line shows the field.
        if rt.find("p/search").is_none() {
            click(rt, "p/find");
        } else {
            click(rt, "p/search");
        }
        letters(rt, "roof");
        press(rt, Key::Enter);
    });
    pictures("page-view", "text", app, view, |rt| {
        if rt.find("p/layout/text").is_none() {
            click(rt, "p/tools/more");
            click(rt, "p/tools/menu/text");
        } else {
            click(rt, "p/layout/text");
        }
    });
}

#[test]
fn pgv031_a_finger_is_enough_on_a_phone() {
    viewer::a_finger_is_enough(app(), view);
}

#[test]
fn pgv011_the_first_match_comes_into_view_by_itself() {
    let mut rt = run(app(), view);
    click(&mut rt, "p/next");
    click(&mut rt, "p/next");
    click(&mut rt, "p/search");
    letters(&mut rt, "roof");
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "2 of 3"), "the first one after page 3");
    assert_eq!(rt.state.offer.page(), 4);
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "3 of 3"));
}
