//! The parts of the gallery that a browser loads one after the other (`examples/gallery/loading.rs`):
//! each page gets along with its own part, and says so while it waits for it.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
#[allow(dead_code)]
mod window;

use app::{Gallery, PAGES, Page, catalog, loading};
use rune::{Env, Runtime};
use window::{has, settle};

const SIZE: (f32, f32) = (1200.0, 800.0);

fn show(gallery: Gallery) -> Runtime<Gallery> {
    let mut rt = Runtime::new(gallery, app::view, SIZE, Env::new(false, 1.0));
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

/// The state of another part would be missing here, as in a browser that opens this page first.
fn alone(share: usize) {
    for (at, page) in PAGES.into_iter().enumerate() {
        if at % 4 != share {
            continue;
        }
        let mut gallery = Gallery::bare();
        gallery.set_page(page);
        loading::only_open_page(&mut gallery);
        let mut rt = show(gallery);
        let loading = format!("Loading {}", page.title());
        assert!(!has(&mut rt, &loading), "{}", page.id());
        if let Some(example) = catalog::examples(page).first() {
            rt.state.open(page, Some(example.id));
            settle(&mut rt);
            assert!(!has(&mut rt, &loading), "{}/{}", page.id(), example.id);
        }
    }
}

#[test]
fn every_page_needs_its_own_part_only_1() {
    alone(0);
}

#[test]
fn every_page_needs_its_own_part_only_2() {
    alone(1);
}

#[test]
fn every_page_needs_its_own_part_only_3() {
    alone(2);
}

#[test]
fn every_page_needs_its_own_part_only_4() {
    alone(3);
}

#[test]
fn the_start_page_needs_no_part() {
    let mut rt = show(Gallery::bare());
    assert!(has(&mut rt, "All components"));
}

#[test]
fn a_page_says_that_it_is_on_its_way_and_then_comes() {
    for id in ["data-grid", "charts", "rune-form"] {
        let page = Page::from_id(id).unwrap();
        let mut gallery = Gallery::bare();
        gallery.set_page(page);
        let mut rt = show(gallery);
        let loading = format!("Loading {}", page.title());
        assert!(has(&mut rt, &loading), "{id}");
        loading::only_open_page(&mut rt.state);
        settle(&mut rt);
        assert!(!has(&mut rt, &loading), "{id}");
    }
}

#[test]
fn the_standard_test_waits_for_its_part() {
    let mut gallery = Gallery::bare();
    gallery.start_recording(true, None);
    let mut rt = show(gallery);
    let recorded = |rt: &Runtime<Gallery>| rt.state.recording_text().unwrap_or_default();
    assert!(!recorded(&rt).contains("\"idle\""));
    loading::only_open_page(&mut rt.state);
    settle(&mut rt);
    assert!(recorded(&rt).contains("\"idle\""), "{}", recorded(&rt));
}
