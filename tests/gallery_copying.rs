//! Which texts of the gallery the user can select and copy (`text-copying@v2`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(all(feature = "charts-core", feature = "math", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Gallery, PAGES, Page, loading};
use rune::{Cursor, Env, Key, KeyEvent, Runtime};
use window::settle;

/// Opens a page with its own part only, high enough for most examples.
fn open(page: Page) -> Runtime<Gallery> {
    let mut gallery = Gallery::bare();
    gallery.set_page(page);
    loading::only_open_page(&mut gallery);
    let size = (1200.0, if page.fills() { 900.0 } else { 3600.0 });
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(false, 1.0));
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

/// Presses three times at this place and copies.
fn copied(rt: &mut Runtime<Gallery>, [x, y]: [f32; 2]) -> String {
    for _ in 0..3 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    settle(rt);
    let mut keys = KeyEvent::from(Key::Command('c'));
    keys.mods.cmd = true;
    rt.key(keys);
    rt.frame(1.0 / 60.0);
    let copy = rt.take_copy_request();
    copy.map_or_else(String::new, |copy| copy.content().text().to_owned())
}

/// The title, the sentence below it and the names of the examples, on a quarter of the pages.
fn heads(share: usize) {
    for page in PAGES.into_iter().skip(share).step_by(4) {
        let mut rt = open(page);
        let all = rt.elements();
        let mut seen = 0;
        for element in &all {
            let key = element.key.as_deref().unwrap_or_default();
            let sentence = element.text.as_deref() == Some(page.lead());
            let [x, y, w, h] = element.visible;
            if h < 2.0 || !(key == "page-title" || key.starts_with("name/") || sentence) {
                continue;
            }
            // A heading may be wider than its words.
            let words = element.text_size.map_or(w, |[words, _]| words.min(w));
            rt.pointer_move(x + words / 2.0, y + h / 2.0);
            let id = page.id();
            assert_eq!(rt.cursor(), Cursor::Text, "{id}: {:?}", element.text);
            seen += 1;
        }
        assert!(seen > 0, "{}", page.id());
    }
}

#[test]
fn txc010_the_heads_of_all_pages_can_be_copied_1() {
    heads(0);
}

#[test]
fn txc010_the_heads_of_all_pages_can_be_copied_2() {
    heads(1);
}

#[test]
fn txc010_the_heads_of_all_pages_can_be_copied_3() {
    heads(2);
}

#[test]
fn txc010_the_heads_of_all_pages_can_be_copied_4() {
    heads(3);
}

#[test]
fn txc010_the_formulas_of_the_gallery_can_be_copied() {
    let mut rt = open(Page::from_id("formulas").unwrap());
    let all = rt.elements();
    let place = |key: &str| {
        let found = all.iter().find(|e| e.key.as_deref() == Some(key));
        let [x, y, w, h] = found.unwrap().rect;
        [x + w / 2.0, y + h / 2.0]
    };
    let tex = r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}";
    assert_eq!(copied(&mut rt, place("formulas/3")), tex);
    // The source below it is a text of its own.
    let source = all.iter().rfind(|e| e.text.as_deref() == Some(tex));
    let [x, y, _, h] = source.unwrap().rect;
    assert_eq!(copied(&mut rt, [x + 20.0, y + h / 2.0]), tex);
    let sentence = all.iter().find(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.starts_with("The area of a circle")
    });
    let [x, y, _, _] = sentence.unwrap().rect;
    let words = copied(&mut rt, [x + 20.0, y + 10.0]);
    assert!(
        words.starts_with(r"The area of a circle with the radius $r$ is $A = \pi r^2$, its"),
        "{words}"
    );
}

/// What the application and other people say, in views that hold buttons too.
#[test]
fn txc008_what_views_say_can_be_copied() {
    let pages: [(&str, &[&str]); 6] = [
        (
            "approvals",
            &[
                "Actions to approve: 3",
                "ada.park@example.org",
                "The file cannot be brought back.",
            ],
        ),
        (
            "states",
            &[
                "28 December",
                "Only owners may delete orders.",
                "Read and change all files in it",
                "All changes saved",
            ],
        ),
        (
            "versions",
            &["Dora · Customer called", "Amount", "1,240.00"],
        ),
        (
            "activity",
            &["From 3.90 to 4.20", "Theo Brandt added a recipe"],
        ),
        (
            "notifications",
            &["The mail server does not answer.", "Mail · 13:30"],
        ),
        ("delivery", &["Records counted: 22."]),
    ];
    for (id, all) in pages {
        let mut rt = open(Page::from_id(id).unwrap());
        for words in all {
            let all = rt.elements();
            let found = all.iter().rfind(|e| e.text.as_deref() == Some(words));
            let [x, y, _, h] = found.expect(words).rect;
            assert_eq!(copied(&mut rt, [x + 5.0, y + h / 2.0]), **words, "{id}");
        }
    }
}
