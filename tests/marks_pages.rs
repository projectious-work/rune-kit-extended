//! Marks on the pages of a document: words, drawn places, other sizes, and the text of a page.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "marks", feature = "viewers"))]

#[path = "support/editor_window.rs"]
mod window;

use std::ops::Range;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::marks::{MarkAnchor, MarkKind};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::model::viewers::{PageDocument, PageSize};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Pixels, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::marks::{MarkEvent, MarkLayer, MarkStanding, MarksState, PageMarks};
use rune_kit_extended::view::viewers::{PageContent, PageView, PageViewEvent, PageViewState};
use window::{save, settle};

const SIZE: (f32, f32) = (1000.0, 760.0);
const TEXT: &str =
    "The offer is good until May. The price is fixed for one year. Please sign here.";

struct Host {
    kit: Kit,
    marks: MarksState,
    pages: PageViewState,
}

/// Six words in a line, each as wide as its letters, from the top of the page.
fn places() -> Vec<(Range<usize>, [f32; 4])> {
    let (mut out, mut from) = (Vec::new(), 0);
    for (n, word) in TEXT.split(' ').enumerate() {
        let area = [
            0.1 + 0.13 * (n % 6) as f32,
            0.1 + 0.05 * (n / 6) as f32,
            word.len() as f32 * 0.014,
            0.025,
        ];
        out.push((from..from + word.len(), area));
        from += word.len() + 1;
    }
    out
}

/// A white page with a bar where each word is.
fn picture(words: &[(Range<usize>, [f32; 4])]) -> Pixels {
    let (w, h) = (300_u32, 424_u32);
    let mut rgba = vec![255; (w * h * 4) as usize];
    for (_, [x, y, c, d]) in words {
        for row in (y * h as f32) as u32..((y + d) * h as f32) as u32 {
            for at in (x * w as f32) as u32..((x + c) * w as f32) as u32 {
                let at = ((row * w + at) * 4) as usize;
                rgba[at..at + 3].fill(150);
            }
        }
    }
    Pixels::from_rgba(w, h, rgba)
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let pages = PageView::new("offer", "Offer.pdf", |s: &Host| &s.pages, |s| &mut s.pages)
        .on_event(|s, event, _| {
            let PageViewEvent::PagesNeeded { request, pages, .. } = event else {
                return;
            };
            for page in pages {
                // The second page is a scan.
                let words = if page == 1 { Vec::new() } else { places() };
                let text = if page == 1 { "" } else { TEXT };
                let content = PageContent::new(picture(&words), text).with_words(words);
                let _ = s.pages.set_page(request, page, Loadable::Ready(content));
            }
        });
    let map = PageMarks::new(&pages);
    let content = pages.build_in(s, &s.kit, &mut layer);
    let marks = MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks)
        .on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        })
        .map(map)
        .over(content)
        .build(s, &s.kit, &mut layer);
    col()
        .w_full()
        .h_full()
        .fill(s.kit.c.bg_base)
        .child(marks)
        .children(layer)
}

fn start() -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let document = PageDocument::new(vec![PageSize::new(595.0, 842.0); 12]).unwrap();
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        pages: PageViewState::new(document),
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}")).rect
}

/// The place of a share of a page in the window.
fn on(rt: &mut Runtime<Host>, page: usize, [x, y]: [f32; 2]) -> [f32; 2] {
    let [a, b, w, h] = rect(rt, &format!("offer/paper/{page}"));
    [a + x * w, b + y * h]
}

fn drag(rt: &mut Runtime<Host>, tool: MarkKind, from: [f32; 2], to: [f32; 2]) {
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(tool)));
    settle(rt);
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    rt.frame(0.02);
    rt.pointer_move(to[0], to[1]);
    rt.frame(0.02);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

fn go(rt: &mut Runtime<Host>, page: usize) {
    rt.update(|_: &mut Host, tx: &mut Tx| tx.focus("offer/pages", true));
    for _ in 0..page {
        window::press(rt, Key::Right);
    }
}

fn smaller(rt: &mut Runtime<Host>, steps: usize) {
    rt.update(|_: &mut Host, tx: &mut Tx| tx.focus("offer/pages", true));
    settle(rt);
    for _ in 0..steps {
        window::chord(rt, Key::Command('-'), window::COMMAND);
    }
}

#[test]
fn words_of_a_page_are_chosen_and_stay_marked_at_every_size() {
    let mut rt = start();
    let (from, to) = (on(&mut rt, 0, [0.24, 0.11]), on(&mut rt, 0, [0.28, 0.16]));
    drag(&mut rt, MarkKind::Highlight, from, to);
    let mark = rt.state.marks.marks().marks()[0].clone();
    let spot = &mark.spots[0];
    assert_eq!(spot.anchor, MarkAnchor::Page(0));
    assert_eq!(spot.about(), "offer is good until May. The price");
    assert_eq!(spot.areas.len(), 2);
    assert!((spot.areas[0][0] - 0.23).abs() < 0.001, "{:?}", spot.areas);

    let sign = format!("marks/mark/{}", mark.id.as_str());
    let before = rect(&mut rt, &sign);
    smaller(&mut rt, 5);
    let after = rect(&mut rt, &sign);
    let word = on(&mut rt, 0, [0.23, 0.1]);
    assert!(before != after);
    assert!((after[0] + after[2] / 2.0 - word[0]).abs() < 14.0);
    assert!((after[1] + after[3] / 2.0 - word[1]).abs() < 14.0);
    // So is the color on the words, as wide as they are.
    let [_, _, w, _] = rect(&mut rt, "offer/paper/0");
    let wide =
        |e: &ElementInfo| (e.rect[2] - 0.576 * w).abs() < 5.0 && (e.rect[0] - word[0]).abs() < 5.0;
    assert!(rt.elements().iter().any(wide));
    save(&mut rt, "marks", "page-words.png", SIZE);

    // In the text of the page the same words are marked.
    rt.update(|s: &mut Host, _: &mut Tx| s.pages.set_text_only(true));
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Here));
    assert!(rt.find(&sign).is_some());
    save(&mut rt, "marks", "page-text.png", SIZE);
}

#[test]
fn a_scan_gets_places_and_a_frame_for_a_signature() {
    let mut rt = start();
    smaller(&mut rt, 8);
    for (at, tool) in [MarkKind::Underline, MarkKind::Circle, MarkKind::Frame]
        .into_iter()
        .enumerate()
    {
        let top = 0.2 + 0.2 * at as f32;
        let from = on(&mut rt, 1, [0.2, top]);
        let to = on(&mut rt, 1, [0.6, top + 0.1]);
        drag(&mut rt, tool, from, to);
        let mark = rt.state.marks.marks().marks()[at].clone();
        assert_eq!(mark.kind, tool);
        assert_eq!(mark.spots.len(), 1);
        assert_eq!(mark.spots[0].anchor, MarkAnchor::Page(1));
        let [x, y, w, h] = mark.spots[0].areas[0];
        assert!((x - 0.2).abs() < 0.01 && (y - top).abs() < 0.01, "{x} {y}");
        assert!((w - 0.4).abs() < 0.01 && (h - 0.1).abs() < 0.01, "{w} {h}");
    }
    save(&mut rt, "marks", "page-scan.png", SIZE);
}

#[test]
fn a_mark_on_a_page_far_away_is_away_and_comes_into_view() {
    let mut rt = start();
    let at = on(&mut rt, 0, [0.5, 0.11]);
    drag(&mut rt, MarkKind::Circle, at, at);
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!(mark.spots[0].about(), "good");
    go(&mut rt, 9);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Away));
    let id = mark.id.clone();
    rt.update(move |s: &mut Host, _: &mut Tx| {
        s.marks.show(&id);
    });
    settle(&mut rt);
    assert_eq!(rt.state.pages.page(), 0);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Here));
}

#[test]
fn places_in_the_text_of_a_page_are_words() {
    let mut rt = start();
    rt.update(|s: &mut Host, _: &mut Tx| s.pages.set_text_only(true));
    settle(&mut rt);
    let [x, y, ..] = rect(&mut rt, "offer/article/0");
    drag(
        &mut rt,
        MarkKind::Pin,
        [x + 10.0, y + 8.0],
        [x + 10.0, y + 8.0],
    );
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!(mark.spots[0].anchor, MarkAnchor::Page(0));
    assert_eq!(mark.spots[0].about(), "The");
    assert!(mark.spots[0].areas.is_empty());
    drag(
        &mut rt,
        MarkKind::Frame,
        [x + 10.0, y + 4.0],
        [x + 90.0, y + 60.0],
    );
    assert_eq!(rt.state.marks.marks().marks().len(), 1);
}
